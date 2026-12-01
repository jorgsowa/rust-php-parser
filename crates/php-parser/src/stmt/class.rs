use php_ast::fold::Fold;
use php_ast::*;
use php_lexer::TokenKind;

use crate::attributes::{AttrSite, AttrTarget, ClassKind};
use crate::diagnostics::{ForbiddenRule, ParseError};
use crate::expr;
use crate::instrument;
use crate::parser::{ClassScope, Parser};
use crate::seen_names::SeenNames;
use crate::version::PhpVersion;

// =============================================================================
// Class declaration
// =============================================================================

/// Check if a name is a reserved special class name (self, parent, static, readonly)
/// Rank of a visibility for the asymmetric-visibility comparison.
/// Higher rank = wider audience (public > protected > private). Set
/// visibility may not be wider than get visibility — i.e. set_rank must be
/// >= get_rank.
pub(super) fn visibility_rank(v: php_ast::Visibility) -> u8 {
    match v {
        php_ast::Visibility::Private => 0,
        php_ast::Visibility::Protected => 1,
        _ => 2,
    }
}

pub(crate) fn is_reserved_class_name(name: &str, version: PhpVersion) -> bool {
    let name = name.to_ascii_lowercase();
    // `mixed` is a type from PHP 8.0 on, `readonly` a keyword and `never` a type from 8.1 on.
    (name == "mixed" && version >= PhpVersion::Php80)
        || (matches!(name.as_str(), "readonly" | "never") && version >= PhpVersion::Php81)
        || matches!(
            name.as_str(),
            // self / parent / static: meta-names that PHP rejects as
            // class identifiers in declarations and extends/implements lists.
            "self" | "parent" | "static"
            // PHP's reserved type names — invalid as class names anywhere
            // ("Cannot use 'string' as a class name as it is reserved").
            | "int" | "float" | "bool" | "string" | "true" | "false" | "null"
            | "void" | "iterable" | "object" | "array"
            // A keyword in PHP, lexed as a name here.
            | "callable"
        )
}

/// Report `self`, `parent` or `static` naming the class, interface or trait in `extends`,
/// `implements` or a trait `use`; `kind` is "class", "interface" or "trait".
pub(crate) fn validate_class_ref<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    name: &Name<'arena, 'src>,
    kind: &str,
) {
    let (rule, message) = if let Some(text) = super::fully_qualified_class_keyword(name) {
        (
            ForbiddenRule::QualifiedClassKeyword,
            format!("'\\{text}' is an invalid class name"),
        )
    } else if let Name::Simple { value, .. } = name {
        if super::class_keyword(value).is_none() {
            return;
        }
        // PHP lowercases `static`, a keyword token, but keeps the case of `self` and `parent`.
        let value = if value.eq_ignore_ascii_case("static") {
            "static"
        } else {
            value
        };
        (
            ForbiddenRule::ReservedClassReference,
            format!("Cannot use \"{value}\" as {kind} name, as it is reserved"),
        )
    } else {
        return;
    };
    parser.forbid(rule, message, name.span());
}

/// PHP's error for a class, interface, trait or enum declared with a reserved name.
pub(super) fn reserved_decl_name_message(name: &str, kind: &str) -> String {
    let article = if kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("Cannot use \"{name}\" as {article} {kind} name as it is reserved")
}

pub(super) fn parse_class<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    modifiers: ClassModifiers,
    attributes: ArenaVec<'arena, Attribute<'arena, 'src>>,
) -> Stmt<'arena, 'src> {
    instrument::record_parse_class();

    let start = parser.start_span();
    parser.advance(); // consume 'class'

    let name_is_reserved_kw = parser.is_reserved_keyword_as_decl_name();
    let (name, name_span) = if let Some((text, span)) = parser.eat_identifier_or_keyword() {
        (Ident::new(text, span), span)
    } else {
        parser.error(ParseError::Expected {
            expected: "class name".into(),
            found: parser.current_kind().description().into(),
            span: parser.current_span(),
        });
        // Without a name or a body this is no declaration, as in `class\Foo::x();` before 8.0.
        if !matches!(
            parser.current_kind(),
            TokenKind::LeftBrace | TokenKind::Extends | TokenKind::Implements
        ) {
            parser.synchronize();
            return Stmt {
                kind: StmtKind::Error,
                span: parser.span_from(start),
                doc_comment: None,
            };
        }
        (parser.missing_ident(), parser.current_span())
    };

    if let Some(text) = name.as_str() {
        if is_reserved_class_name(text, parser.version) {
            parser.forbid(
                ForbiddenRule::ReservedClassName,
                reserved_decl_name_message(text, "class"),
                name_span,
            );
        } else if name_is_reserved_kw {
            parser.forbid(
                ForbiddenRule::ReservedClassName,
                format!("Cannot use \"{}\" as a class name as it is reserved", text),
                name_span,
            );
        }
    }

    let extends = if parser.eat(TokenKind::Extends).is_some() {
        let n = parser.parse_class_ref_name();
        validate_class_ref(parser, &n, "class");
        Some(n)
    } else {
        None
    };

    let implements = if parser.eat(TokenKind::Implements).is_some() {
        let names = parse_name_list(parser);
        for n in names.iter() {
            validate_class_ref(parser, n, "interface");
        }
        names
    } else {
        parser.alloc_vec()
    };

    // Capture docblock before parsing body (members must not steal it)
    let doc_comment = parser.take_doc_comment(start);

    let brace_start = parser.start_span();
    let open = parser.expect(TokenKind::LeftBrace);
    parser.check_class_nesting(name.span);
    let scope = parser.class_scope_for(name.as_str(), extends.as_ref(), false);
    let kind = ClassKind::Class {
        is_abstract: modifiers.is_abstract,
        is_readonly: modifiers.is_readonly,
    };
    parser.check_attributes(&attributes, &AttrSite::class(kind, &scope.name));
    let class_name = scope.name.clone();
    let members = parse_class_members(parser, false, false, scope);
    if !modifiers.is_abstract {
        check_abstract_members(parser, &class_name, &members, false);
    }
    if extends.is_none() && implements.is_empty() {
        check_override_without_parent(parser, &class_name, &members);
    }
    if modifiers.is_readonly {
        check_readonly_class_members(parser, &class_name, &members);
    }
    parser.expect_body_close(open);
    let end = parser.previous_end();

    Stmt {
        kind: StmtKind::Class(parser.alloc({
            let mut built = ClassDecl::new(
                parser.arena,
                Some(name),
                ClassBody {
                    members,
                    span: parser.span_from(brace_start),
                },
            );
            built.modifiers = modifiers;
            built.extends = extends;
            built.implements = implements;
            built.attributes = attributes;
            built.doc_comment = doc_comment;
            built
        })),
        span: Span::new(start, end),
        doc_comment: None,
    }
}

pub fn parse_name_list<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
) -> ArenaVec<'arena, Name<'arena, 'src>> {
    let mut names = parser.alloc_vec();
    names.push(parser.parse_class_ref_name());
    while parser.eat(TokenKind::Comma).is_some() {
        if parser.check(TokenKind::LeftBrace) || parser.check(TokenKind::Semicolon) {
            parser.trailing_comma_error("class name");
            break;
        }
        names.push(parser.parse_class_ref_name());
    }
    names
}

/// Parse property hooks: `{ get { ... } set(Type $value) { ... } }` of the property
/// `property_name` with the declared `property_type`.
pub(super) fn parse_property_hooks<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    property_type: Option<&TypeHint<'arena, 'src>>,
    property_name: Option<&str>,
) -> ArenaVec<'arena, PropertyHook<'arena, 'src>> {
    let open = parser.expect(TokenKind::LeftBrace);
    let open_span = open.map(|t| t.span).unwrap_or(parser.current_span());

    let mut hooks = parser.alloc_vec();
    let mut seen_get = false;
    let mut seen_set = false;

    while !parser.check(TokenKind::RightBrace) && !parser.check(TokenKind::Eof) {
        let hook_start = parser.start_span();

        // Parse optional attributes
        let hook_attrs = parser.parse_attributes();

        // Parse optional modifiers
        let mut is_final = false;
        let mut by_ref = false;

        loop {
            match parser.current_kind() {
                TokenKind::Final => {
                    let span = parser.current_span();
                    parser.advance();
                    if is_final {
                        parser.forbid(
                            ForbiddenRule::DuplicateModifier,
                            "Multiple final modifiers are not allowed",
                            span,
                        );
                    }
                    is_final = true;
                }
                TokenKind::Ampersand => {
                    parser.advance();
                    by_ref = true;
                    break;
                }
                TokenKind::Public
                | TokenKind::Protected
                | TokenKind::Private
                | TokenKind::Abstract
                | TokenKind::Static
                | TokenKind::Readonly => {
                    let start = parser.start_span();
                    let keyword = parser.current_text().to_ascii_lowercase();
                    parser.advance();
                    let is_visibility =
                        matches!(keyword.as_str(), "public" | "protected" | "private");
                    let modifier =
                        if is_visibility && parser.set_visibility_follows(parser.previous_end()) {
                            parser.advance(); // consume (
                            parser.advance(); // consume "set"
                            parser.expect(TokenKind::RightParen);
                            format!("{keyword}(set)")
                        } else {
                            keyword
                        };
                    parser.forbid(
                        ForbiddenRule::ModifierNotAllowed,
                        format!("Cannot use the {modifier} modifier on a property hook"),
                        parser.span_from(start),
                    );
                }
                _ => break,
            }
        }

        // Expect "get" or "set" identifier (contextual keywords)
        let hook_name = parser.current_text();
        let name_span = parser.current_span();
        let kind = if parser.check(TokenKind::Identifier) {
            match hook_name {
                t if t.eq_ignore_ascii_case("get") => {
                    parser.advance();
                    PropertyHookKind::Get
                }
                t if t.eq_ignore_ascii_case("set") => {
                    parser.advance();
                    PropertyHookKind::Set
                }
                _ => {
                    // Invalid hook name - error recovery
                    let span = parser.current_span();
                    parser.error(ParseError::Expected {
                        expected: "'get' or 'set'".into(),
                        found: parser.current_kind().description().into(),
                        span,
                    });
                    // Skip until ; or } for recovery
                    while !parser.check(TokenKind::Semicolon)
                        && !parser.check(TokenKind::RightBrace)
                        && !parser.check(TokenKind::Eof)
                    {
                        parser.advance();
                    }
                    parser.eat(TokenKind::Semicolon);
                    continue;
                }
            }
        } else {
            // Not an identifier at all - error recovery
            let span = parser.current_span();
            parser.error(ParseError::Expected {
                expected: "'get' or 'set'".into(),
                found: parser.current_kind().description().into(),
                span,
            });
            // Skip until ; or } for recovery
            while !parser.check(TokenKind::Semicolon)
                && !parser.check(TokenKind::RightBrace)
                && !parser.check(TokenKind::Eof)
            {
                parser.advance();
            }
            parser.eat(TokenKind::Semicolon);
            continue;
        };

        // Parse optional (params) for set hooks
        let has_param_list = parser.check(TokenKind::LeftParen);
        let params = if has_param_list {
            let paren_span = parser.current_span();
            parser.advance();
            let p = super::parse_param_list(parser);
            parser.expect(TokenKind::RightParen);

            // Validate parameter counts against hook kind.
            // PHP rejects a parameter list on `get` regardless of contents —
            // `get()` is fatal — and requires exactly one parameter for `set`.
            let property = format!(
                "{}${}",
                parser.class_member_prefix(),
                property_name.unwrap_or_default()
            );
            match kind {
                PropertyHookKind::Get => {
                    parser.forbid(
                        ForbiddenRule::GetHookParameters,
                        format!("get hook of property {property} must not have a parameter list"),
                        paren_span,
                    );
                }
                PropertyHookKind::Set if p.len() != 1 => {
                    parser.forbid(
                        ForbiddenRule::SetHookParameterCount,
                        format!(
                            "set hook of property {property} must accept exactly one parameters"
                        ),
                        paren_span,
                    );
                }
                _ => {}
            }

            p
        } else {
            parser.alloc_vec()
        };

        // Parse body: { stmts } | => expr; | ;
        let saved_loop_depth = parser.loop_depth;
        parser.loop_depth = 0;
        let saved_finally_loop_depth = parser.finally_loop_depth.take();
        let saved_has_goto_or_label = std::mem::take(&mut parser.has_goto_or_label);
        parser.function_depth += 1;
        let saved_by_ref = std::mem::replace(&mut parser.by_ref_function, by_ref);
        let saved_static_vars = std::mem::take(&mut parser.static_vars);
        let saved_has_yield = std::mem::take(&mut parser.has_yield);
        let body = if parser.check(TokenKind::LeftBrace) {
            let open_brace = parser.expect(TokenKind::LeftBrace);
            let brace_span = open_brace.map(|t| t.span).unwrap_or(parser.current_span());
            let mut stmts = parser.alloc_vec_with_capacity(8);
            while !parser.check(TokenKind::RightBrace) && !parser.check(TokenKind::Eof) {
                let span_before = parser.current_span();
                super::push_stmt(parser, &mut stmts);
                if parser.current_span() == span_before {
                    parser.advance();
                }
            }
            if parser.has_goto_or_label {
                super::check_gotos(parser, &stmts);
            }
            parser.expect_body_close(open_brace);
            let block_end = parser.previous_end();
            PropertyHookBody::Block(parser.alloc(Block {
                stmts,
                span: Span::new(brace_span.start, block_end),
            }))
        } else if parser.eat(TokenKind::FatArrow).is_some() {
            let e = expr::parse_expr(parser);
            expr::check_reference_return(parser, &e);
            parser.expect_member_end();
            PropertyHookBody::Expression(e)
        } else {
            parser.expect_member_end();
            PropertyHookBody::Abstract
        };
        parser.function_depth -= 1;
        parser.by_ref_function = saved_by_ref;
        parser.static_vars = saved_static_vars;
        let is_generator = std::mem::replace(&mut parser.has_yield, saved_has_yield);
        parser.has_goto_or_label = saved_has_goto_or_label;
        parser.finally_loop_depth = saved_finally_loop_depth;
        parser.loop_depth = saved_loop_depth;

        // Check for duplicate hook kinds
        match kind {
            PropertyHookKind::Get => {
                if seen_get {
                    parser.forbid(
                        ForbiddenRule::DuplicateHook,
                        format!("Cannot redeclare property hook \"{hook_name}\""),
                        parser.span_from(hook_start),
                    );
                }
                seen_get = true;
            }
            PropertyHookKind::Set => {
                if seen_set {
                    parser.forbid(
                        ForbiddenRule::DuplicateHook,
                        format!("Cannot redeclare property hook \"{hook_name}\""),
                        parser.span_from(hook_start),
                    );
                }
                seen_set = true;
            }
            _ => {}
        }

        parser.check_attributes(&hook_attrs, &AttrSite::hook());
        let hook_span = parser.span_from(hook_start);
        check_hook_signature(
            parser,
            kind,
            &params,
            is_generator,
            hook_span,
            property_type,
            property_name,
        );
        if let (PropertyHookBody::Block(block), false) = (&body, is_generator) {
            match (kind, property_type) {
                (PropertyHookKind::Get, Some(ty)) => {
                    super::check_returns_against_type(parser, block, ty, false, true)
                }
                (PropertyHookKind::Set, _) => super::check_returns(
                    parser,
                    &block.stmts,
                    &super::ReturnRule::Void(super::function_kind_word(true)),
                ),
                _ => {}
            }
        }
        let mut hook_modifiers = Modifiers::new();
        hook_modifiers.is_final = is_final;
        hooks.push({
            let mut built = PropertyHook::new(parser.arena, kind, body, hook_span);
            built.modifiers = hook_modifiers;
            built.by_ref = by_ref;
            built.empty_param_list = has_param_list && params.is_empty();
            built.params = params;
            built.attributes = hook_attrs;
            built.name_span = name_span;
            built
        });
    }

    parser.expect_body_close(open);
    if hooks.is_empty() {
        parser.forbid(
            ForbiddenRule::EmptyHookList,
            "Property hook list must not be empty",
            open_span,
        );
    }
    hooks
}

/// Report a by-reference `get` hook of a backed property that also has a `set` hook.
pub(super) fn check_backed_by_ref_get(
    parser: &mut Parser<'_, '_>,
    name: &str,
    hooks: &[PropertyHook<'_, '_>],
) {
    let by_ref_get = hooks
        .iter()
        .find(|h| h.kind == PropertyHookKind::Get && h.by_ref);
    let has_set = hooks.iter().any(|h| h.kind == PropertyHookKind::Set);
    let Some(get) = by_ref_get.filter(|_| has_set && !is_virtual_property(name, hooks)) else {
        return;
    };
    let class = parser.class_scope.as_ref().map_or("", |scope| &scope.name);
    let message = format!(
        "Get hook of backed property {class}::{name} with set hook may not return by reference"
    );
    parser.forbid(ForbiddenRule::ByReferenceGetHookWithSet, message, get.span);
}

/// Whether no hook body accesses `$this->{name}`, which makes the property virtual (no backing store).
pub(super) fn is_virtual_property(name: &str, hooks: &[PropertyHook<'_, '_>]) -> bool {
    use php_ast::visitor::{walk_expr, walk_stmt, Visitor};
    use std::ops::ControlFlow;

    struct UsesProperty<'n> {
        name: &'n str,
    }
    // PHP folds constant names before looking for the property: `${"th" . "is"}->{("x")}`.
    fn folded_str(expr: &Expr<'_, '_>) -> Option<String> {
        match &expr.kind {
            ExprKind::String(s) => Some(s.to_string_lossy().into_owned()),
            ExprKind::Nowdoc { value, .. } => Some(value.to_string()),
            ExprKind::Heredoc { parts, .. } => {
                parts
                    .iter()
                    .try_fold(String::new(), |acc, part| match part {
                        StringPart::Literal(s) => Some(acc + &s.to_string_lossy()),
                        _ => None,
                    })
            }
            ExprKind::Parenthesized(inner) => folded_str(inner),
            ExprKind::Binary(b) if b.op == BinaryOp::Concat => {
                Some(folded_str(b.left)? + &folded_str(b.right)?)
            }
            _ => None,
        }
    }
    fn is_this(expr: &Expr<'_, '_>) -> bool {
        match &expr.kind {
            ExprKind::Variable(name) => name.as_str() == "this",
            ExprKind::Parenthesized(inner) => is_this(inner),
            ExprKind::VariableVariable(inner) => folded_str(inner).is_some_and(|s| s == "this"),
            _ => false,
        }
    }
    fn is_name(expr: &Expr<'_, '_>, name: &str) -> bool {
        match &expr.kind {
            ExprKind::Identifier(p) => p.as_str() == name,
            _ => folded_str(expr).is_some_and(|s| s == name),
        }
    }
    impl<'a, 's> Visitor<'a, 's> for UsesProperty<'_> {
        type Break = ();
        fn visit_stmt(&mut self, stmt: &Stmt<'a, 's>) -> ControlFlow<()> {
            match stmt.kind {
                StmtKind::Function(_)
                | StmtKind::Class(_)
                | StmtKind::Interface(_)
                | StmtKind::Trait(_)
                | StmtKind::Enum(_) => ControlFlow::Continue(()),
                _ => walk_stmt(self, stmt),
            }
        }

        fn visit_expr(&mut self, expr: &Expr<'a, 's>) -> ControlFlow<()> {
            match &expr.kind {
                // `$this` in a nested function or class is not the hooked object.
                ExprKind::Closure(_) | ExprKind::ArrowFunction(_) | ExprKind::AnonymousClass(_) => {
                    ControlFlow::Continue(())
                }
                ExprKind::PropertyAccess(access) | ExprKind::NullsafePropertyAccess(access)
                    if is_this(access.object) && is_name(access.property, self.name) =>
                {
                    ControlFlow::Break(())
                }
                _ => walk_expr(self, expr),
            }
        }
    }

    let mut visitor = UsesProperty { name };
    !hooks.iter().any(|hook| match &hook.body {
        PropertyHookBody::Block(block) => block
            .stmts
            .iter()
            .any(|stmt| visitor.visit_stmt(stmt).is_break()),
        // `set => expr` assigns the result to the backing property.
        PropertyHookBody::Expression(_) if hook.kind == PropertyHookKind::Set => true,
        PropertyHookBody::Expression(expr) => visitor.visit_expr(expr).is_break(),
        _ => false,
    })
}

/// Report a `final` hook of a private property.
pub(super) fn check_private_final_hooks(
    parser: &mut Parser<'_, '_>,
    visibility: Option<Visibility>,
    hooks: &[PropertyHook<'_, '_>],
) {
    if visibility != Some(Visibility::Private) {
        return;
    }
    for hook in hooks.iter().filter(|hook| hook.modifiers.is_final) {
        parser.forbid(
            ForbiddenRule::PrivateFinalPropertyHook,
            "Property hook cannot be both final and private",
            hook.span,
        );
    }
}

/// Report asymmetric visibility on a virtual property that lacks a `get` or `set` hook.
pub(super) fn check_virtual_set_visibility(
    parser: &mut Parser<'_, '_>,
    name: &str,
    hooks: &[PropertyHook<'_, '_>],
    span: Span,
) {
    let has = |kind| hooks.iter().any(|hook| hook.kind == kind);
    let access = if !has(PropertyHookKind::Get) {
        "set-only"
    } else if !has(PropertyHookKind::Set) {
        "get-only"
    } else {
        return;
    };
    let class = parser.class_member_prefix();
    parser.forbid(
        ForbiddenRule::VirtualPropertyAsymmetricVisibility,
        format!("{access} virtual property {class}${name} must not specify asymmetric visibility"),
        span,
    );
}

/// A member of a type, as compared between a set hook parameter and its property.
#[derive(Clone, Copy, PartialEq)]
enum HookTypeMember {
    /// A class type; only a single named class may be a `Closure`, which `callable` accepts.
    Class {
        named: bool,
    },
    Builtin(BuiltinType),
}

/// The members of a type for comparing a set hook parameter with its property: a union's
/// members, with `?T` as `T|null` and `iterable` as `Traversable|array`.
fn hook_type_members(ty: &TypeHint<'_, '_>) -> Vec<HookTypeMember> {
    let types = match &ty.kind {
        TypeHintKind::Nullable(inner) => {
            let mut members = hook_type_members(inner);
            members.push(HookTypeMember::Builtin(BuiltinType::Null));
            return members;
        }
        TypeHintKind::Union(types) => &types[..],
        _ => std::slice::from_ref(ty),
    };
    let mut members = Vec::new();
    for ty in types {
        match &ty.kind {
            TypeHintKind::Named(_) => members.push(HookTypeMember::Class { named: true }),
            TypeHintKind::Keyword(BuiltinType::Iterable, _) => {
                members.push(HookTypeMember::Class { named: false });
                members.push(HookTypeMember::Builtin(BuiltinType::Array));
            }
            TypeHintKind::Keyword(
                BuiltinType::Self_ | BuiltinType::Parent_ | BuiltinType::Static,
                _,
            )
            | TypeHintKind::Intersection(_) => members.push(HookTypeMember::Class { named: false }),
            TypeHintKind::Keyword(builtin, _) => members.push(HookTypeMember::Builtin(*builtin)),
            _ => members.extend(hook_type_members(ty)),
        }
    }
    members
}

/// Whether PHP can tell at compile time that `param` accepts every value of `property`. Class
/// types are assumed to be related, as PHP only checks them at inheritance.
fn hook_param_accepts(
    property: Option<&TypeHint<'_, '_>>,
    param: Option<&TypeHint<'_, '_>>,
    version: PhpVersion,
) -> bool {
    use HookTypeMember::{Builtin, Class};
    let (property, param) = match (property, param) {
        (None, None) => return true,
        (Some(property), Some(param)) => (property, param),
        _ => return false,
    };
    let accepted = hook_type_members(param);
    if accepted.contains(&Builtin(BuiltinType::Mixed)) {
        return true;
    }
    hook_type_members(property).iter().all(|p| {
        accepted.iter().any(|q| match (*p, *q) {
            (Class { .. }, Class { .. } | Builtin(BuiltinType::Object)) => true,
            (Class { named: true }, Builtin(BuiltinType::Callable)) => version >= PhpVersion::Php85,
            (Builtin(p), Builtin(q)) => {
                p == q
                    || q == BuiltinType::Bool && matches!(p, BuiltinType::True | BuiltinType::False)
            }
            _ => false,
        })
    })
}

/// Report a `set` hook parameter that is by-reference, variadic or of a type that does not
/// accept the property's values, and a generator hook.
fn check_hook_signature(
    parser: &mut Parser<'_, '_>,
    kind: PropertyHookKind,
    params: &[Param<'_, '_>],
    is_generator: bool,
    hook_span: Span,
    property_type: Option<&TypeHint<'_, '_>>,
    property_name: Option<&str>,
) {
    let class_name = parser.class_scope.as_ref().map_or("", |scope| &scope.name);
    let property = format!("{class_name}::${}", property_name.unwrap_or(""));
    let mut messages = Vec::new();
    if let (PropertyHookKind::Set, Some(param)) = (kind, params.first()) {
        let name = param.name.as_str().unwrap_or("");
        if param.by_ref {
            messages.push((
                ForbiddenRule::SetHookParameterByReference,
                format!("Parameter ${name} of set hook {property} must not be pass-by-reference"),
                param.span,
            ));
        }
        if param.variadic {
            messages.push((
                ForbiddenRule::SetHookParameterVariadic,
                format!("Parameter ${name} of set hook {property} must not be variadic"),
                param.span,
            ));
        }
        if param.default.is_some() {
            messages.push((
                ForbiddenRule::SetHookParameterDefault,
                format!("Parameter ${name} of set hook {property} must not have a default value"),
                param.span,
            ));
        }
        if !hook_param_accepts(property_type, param.type_hint.as_ref(), parser.version) {
            messages.push((
                ForbiddenRule::SetHookParameterType,
                format!("Type of parameter ${name} of hook {property}::set must be compatible with property type"),
                param.span,
            ));
        }
    }
    for (rule, message, span) in messages {
        parser.forbid(rule, message, span);
    }
    if is_generator {
        match (kind, property_type) {
            (PropertyHookKind::Get, Some(ty)) => super::check_generator_return_type(parser, ty),
            (PropertyHookKind::Set, _) => parser.forbid(
                ForbiddenRule::GeneratorReturnType,
                "Generator return type must be a supertype of Generator, void given",
                hook_span,
            ),
            _ => {}
        }
    }
}

/// Report hook bodies that don't match whether the property is abstract; every hook of an
/// interface property is abstract.
pub(super) fn check_hook_bodies(
    parser: &mut Parser<'_, '_>,
    hooks: &[PropertyHook<'_, '_>],
    abstract_property: bool,
    in_interface: bool,
    is_private: bool,
) {
    for hook in hooks {
        let has_body = !matches!(hook.body, PropertyHookBody::Abstract);
        let (rule, message) = if !has_body && !abstract_property {
            (
                ForbiddenRule::MissingHookBody,
                "Non-abstract property hook must have a body",
            )
        } else if has_body && in_interface {
            (
                ForbiddenRule::AbstractHookBody,
                "Abstract property hook cannot have body",
            )
        } else if has_body {
            continue;
        } else if hook.modifiers.is_final {
            (
                ForbiddenRule::AbstractFinalHook,
                "Property hook cannot be both abstract and final",
            )
        } else if is_private && !in_interface {
            (
                ForbiddenRule::PrivateAbstractHook,
                "Property hook cannot be both abstract and private",
            )
        } else {
            continue;
        };
        parser.forbid(rule, message, hook.span);
    }
}

/// Report abstract methods and property hooks in a class that is not declared abstract.
pub(crate) fn check_abstract_members(
    parser: &mut Parser<'_, '_>,
    class_name: &str,
    members: &[ClassMember<'_, '_>],
    is_anonymous: bool,
) {
    let mut first_method: Option<(&str, Span)> = None;
    let mut hooks: Vec<(String, Span)> = Vec::new();
    for member in members {
        match &member.kind {
            // An anonymous class reports each abstract method where it is declared.
            ClassMemberKind::Method(decl) if decl.modifiers.is_abstract && !is_anonymous => {
                if let (None, Some(name)) = (first_method, decl.name.as_str()) {
                    first_method = Some((name, member.span));
                }
            }
            ClassMemberKind::Property(prop) if prop.modifiers.is_abstract => {
                for hook in prop.hooks.iter() {
                    if matches!(hook.body, PropertyHookBody::Abstract) {
                        let kind = match hook.kind {
                            PropertyHookKind::Get => "get",
                            _ => "set",
                        };
                        hooks.push((format!("${}::{kind}", prop.name), member.span));
                    }
                }
            }
            _ => {}
        }
    }
    if let Some((first, span)) = first_method {
        let message = format!(
            "Class {class_name} declares abstract method {first}() and must therefore be declared abstract"
        );
        parser.forbid(ForbiddenRule::AbstractMemberInConcreteClass, message, span);
        return;
    }
    let Some(&(_, span)) = hooks.first() else {
        return;
    };
    let count = hooks.len();
    let plural = if count == 1 { "" } else { "s" };
    let names: Vec<String> = hooks
        .iter()
        .take(3)
        .map(|(name, _)| format!("{class_name}::{name}"))
        .collect();
    let more = if count > 3 { ", ..." } else { "" };
    let message = if is_anonymous {
        format!(
            "Class {class_name} must implement {count} abstract method{plural} ({}{more})",
            names.join(", ")
        )
    } else {
        format!(
        "Class {class_name} contains {count} abstract method{plural} and must therefore be declared abstract or implement the remaining method{plural} ({}{more})",
        names.join(", ")
    )
    };
    parser.forbid(ForbiddenRule::AbstractMemberInConcreteClass, message, span);
}

pub fn parse_class_members<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    in_interface: bool,
    in_trait: bool,
    scope: ClassScope,
) -> ArenaVec<'arena, ClassMember<'arena, 'src>> {
    let outer_scope = parser.class_scope.replace(scope);
    // March 2026: reduce from 16 to 4 for class members
    // Most classes have 3-10 members; larger classes grow efficiently
    let mut members = parser.alloc_vec_with_capacity(4);
    // Track method names (case-insensitive) to detect redeclarations.
    // PHP rejects with "Cannot redeclare A::f()".
    let mut seen_methods = SeenNames::case_insensitive();
    // Track property names (case-sensitive) for "Cannot redeclare A::$prop".
    let mut seen_properties = SeenNames::case_sensitive();
    while !parser.check(TokenKind::RightBrace) && !parser.check(TokenKind::Eof) {
        if parser.check(TokenKind::Semicolon) {
            parser.error_expected("class member");
            parser.advance();
            continue;
        }

        // A doc comment left over before an earlier member belongs to no later one.
        parser.mark_stmt_end(parser.previous_end());
        let member_start = parser.start_span();
        let member_attrs = parser.parse_attributes();

        if parser.check(TokenKind::Use) {
            if !member_attrs.is_empty() {
                parser.error_expected("'function' or 'const'");
            }
            let member = parse_trait_use_member(parser, member_start);
            if let (true, ClassMemberKind::TraitUse(decl)) = (in_interface, &member.kind) {
                if let Some(first) = decl.traits.first() {
                    let message = format!(
                        "Cannot use traits inside of interfaces. {} is used in {}",
                        parser.resolve_class_name(first),
                        parser.class_scope.as_ref().map_or("", |scope| &scope.name)
                    );
                    parser.forbid(ForbiddenRule::TraitInInterface, message, member.span);
                }
            }
            members.push(member);
            continue;
        }

        // PHP keeps the last doc comment before the declaration, so one after the attributes wins.
        let doc_comment = parser.take_doc_comment(parser.current_span().start);
        let mods = parse_class_member_modifiers(parser, member_start);

        // Detect unknown modifier: bare identifier before $variable with no modifiers set.
        if mods.visibility.is_none()
            && mods.set_visibility.is_none()
            && !mods.is_static
            && !mods.is_abstract
            && !mods.is_final
            && !mods.is_readonly
            && (parser.check(TokenKind::Identifier) || parser.check(TokenKind::Array))
            && parser.peek_kind() == Some(TokenKind::Variable)
        {
            let span = parser.current_span();
            parser.error(ParseError::Expected {
                expected: "modifier".into(),
                found: parser.current_kind().description().into(),
                span,
            });
        }

        if parser.check(TokenKind::Const) {
            if in_trait {
                // Constants in traits were introduced in PHP 8.2.
                parser.require_version(
                    PhpVersion::Php82,
                    "constants in traits",
                    parser.current_span(),
                );
            }
            parse_class_const_member(
                parser,
                &mut members,
                member_attrs,
                member_start,
                doc_comment,
                &mods,
                in_interface,
            );
            // Before PHP 8.2, "Traits cannot have constants" stops PHP before it compiles them.
            if in_trait && parser.version < PhpVersion::Php82 {
                let span = parser.span_from(member_start);
                parser.uncompiled_spans.push(span);
            }
            continue;
        }

        if parser.check(TokenKind::Function) {
            let member = parse_method_member(
                parser,
                member_attrs,
                member_start,
                doc_comment,
                &mods,
                in_interface,
                in_trait,
            );
            if let ClassMemberKind::Method(decl) = &member.kind {
                report_redeclared_method(parser, &mut seen_methods, decl, member.span);
                let is_constructor = decl
                    .name
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case("__construct"));
                // Promoted properties in a bodiless constructor are already rejected.
                if is_constructor && decl.body.is_some() {
                    // Repeated parameters are reported as parameter redefinitions instead.
                    let mut params_seen = std::collections::HashSet::new();
                    for param in decl.params.iter().filter(|p| is_promoted_param(p)) {
                        let Some(name) = param.name.as_str() else {
                            continue;
                        };
                        if params_seen.insert(name) && !seen_properties.insert(name) {
                            parser.forbid(
                                ForbiddenRule::DuplicateProperty,
                                format!("Cannot redeclare {}${name}", parser.class_member_prefix()),
                                param.span,
                            );
                        }
                    }
                }
            }
            members.push(member);
            continue;
        }

        let unknown_modifier =
            parser.check(TokenKind::Identifier) && parser.peek_kind() == Some(TokenKind::Variable);
        let starts_property = match parser.current_kind() {
            TokenKind::Variable
            | TokenKind::Question
            | TokenKind::LeftParen
            | TokenKind::Backslash => true,
            _ => {
                parser.could_be_type_hint()
                    && matches!(
                        parser.peek_kind(),
                        Some(TokenKind::Pipe | TokenKind::Ampersand | TokenKind::Backslash)
                    )
            }
        };
        if mods.is_empty() && !unknown_modifier && starts_property {
            // A property needs a modifier or `var`.
            parser.error_expected("'function' or 'const'");
        }

        let type_hint = if parser.could_be_type_hint() && !parser.check(TokenKind::Variable) {
            let type_hint = parser.parse_type_hint();
            parser.reject_static_type(&type_hint, "property");
            if parser.check(TokenKind::Variable) {
                let name = parser.current_text();
                parser.reject_member_type(&type_hint, "Property", name);
            }
            Some(type_hint)
        } else {
            None
        };

        if parser.check(TokenKind::Variable) {
            let before = members.len();
            parse_property_member(
                parser,
                &mut members,
                member_attrs,
                member_start,
                doc_comment,
                &mods,
                type_hint,
                in_interface,
            );
            // Comma-separated declarations may add multiple property members
            // (`public int $a, $b`); check each one.
            for m in members.iter().skip(before) {
                if let ClassMemberKind::Property(decl) = &m.kind {
                    if let Some(name) = decl.name.as_str() {
                        if !seen_properties.insert(name) {
                            parser.forbid(
                                ForbiddenRule::DuplicateProperty,
                                format!("Cannot redeclare {}${name}", parser.class_member_prefix()),
                                m.span,
                            );
                        }
                    }
                }
            }
            continue;
        }

        parser.error(ParseError::Expected {
            expected: "class member".into(),
            found: parser.current_kind().description().into(),
            span: parser.current_span(),
        });
        parser.synchronize_class_body();
    }
    let names = members.iter().filter_map(|m| match &m.kind {
        ClassMemberKind::ClassConst(c) => Some(&c.name),
        _ => None,
    });
    report_redefined_constants(parser, names);
    parser.class_scope = outer_scope;
    members
}

/// `Class::$name`, as PHP names a property in its errors.
pub(super) fn property_label(parser: &Parser<'_, '_>, name: &Ident<'_>) -> String {
    format!("{}${name}", parser.class_member_prefix())
}

fn report_readonly_default(parser: &mut Parser<'_, '_>, property: &str, span: Span) {
    // PHP 8.6 allows a default value on a readonly property.
    if parser.version >= PhpVersion::Php86 {
        return;
    }
    parser.forbid(
        ForbiddenRule::ReadonlyPropertyDefault,
        format!("Readonly property {property} cannot have default value"),
        span,
    );
}

pub(super) fn report_untyped_readonly(parser: &mut Parser<'_, '_>, property: &str, span: Span) {
    parser.forbid(
        ForbiddenRule::UntypedReadonlyProperty,
        format!("Readonly property {property} must have type"),
        span,
    );
}

fn report_static_readonly(parser: &mut Parser<'_, '_>, property: &str, span: Span) {
    parser.forbid(
        ForbiddenRule::StaticReadonlyProperty,
        format!("Static property {property} cannot be readonly"),
        span,
    );
}

/// Report a property of a `readonly` class, declared or promoted, that breaks a readonly
/// property rule; every property of such a class is readonly.
pub fn check_readonly_class_members(
    parser: &mut Parser<'_, '_>,
    class_name: &str,
    members: &[ClassMember<'_, '_>],
) {
    for member in members {
        match &member.kind {
            // An explicitly readonly property was already checked where it was declared.
            ClassMemberKind::Property(p) if !p.modifiers.is_readonly => {
                let property = format!("{class_name}::${}", p.name);
                if p.modifiers.is_static {
                    report_static_readonly(parser, &property, member.span);
                }
                if p.type_hint.is_none() {
                    report_untyped_readonly(parser, &property, member.span);
                }
                if let Some(hook) = p.hooks.first() {
                    parser.forbid(
                        ForbiddenRule::ReadonlyPropertyHooks,
                        "Hooked properties cannot be readonly",
                        hook.span,
                    );
                }
                if let Some(default) = &p.default {
                    report_readonly_default(parser, &property, default.span);
                }
            }
            ClassMemberKind::Method(m)
                if m.name
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case("__construct")) =>
            {
                for param in m.params.iter() {
                    if !is_promoted_param(param) || param.modifiers.is_readonly {
                        continue;
                    }
                    if param.type_hint.is_none() {
                        let property = format!("{class_name}::${}", param.name);
                        report_untyped_readonly(parser, &property, param.span);
                    }
                    if let Some(hook) = param.hooks.first() {
                        parser.forbid(
                            ForbiddenRule::ReadonlyPropertyHooks,
                            "Hooked properties cannot be readonly",
                            hook.span,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

/// Report a method named like an earlier one of the same class; method names are
/// case-insensitive.
pub(super) fn report_redeclared_method<'src>(
    parser: &mut Parser<'_, 'src>,
    seen_methods: &mut SeenNames<'src>,
    decl: &MethodDecl<'_, 'src>,
    span: Span,
) {
    if let Some(name) = decl.name.as_str() {
        if !seen_methods.insert(name) {
            parser.forbid(
                ForbiddenRule::DuplicateMethod,
                format!("Cannot redeclare {}{name}()", parser.class_member_prefix()),
                span,
            );
        }
    }
}

/// Report `#[\Override]` in a class with no parent, interface, trait or `__toString()`.
pub(crate) fn check_override_without_parent(
    parser: &mut Parser<'_, '_>,
    class_name: &str,
    members: &[ClassMember<'_, '_>],
) {
    if parser.version < PhpVersion::Php83 {
        return;
    }
    fn names_class(hint: &TypeHint<'_, '_>) -> bool {
        match &hint.kind {
            TypeHintKind::Named(_) => true,
            TypeHintKind::Keyword(builtin, _) => matches!(
                builtin,
                BuiltinType::Self_ | BuiltinType::Parent_ | BuiltinType::Static
            ),
            TypeHintKind::Nullable(inner) => names_class(inner),
            TypeHintKind::Union(types) | TypeHintKind::Intersection(types) => {
                types.iter().any(names_class)
            }
            _ => true,
        }
    }
    // A `set` hook typed with a class is checked against its property only when PHP links the class.
    let set_hook_with_class = |hooks: &[PropertyHook<'_, '_>]| {
        hooks.iter().any(|hook| {
            hook.kind == PropertyHookKind::Set
                && hook
                    .params
                    .iter()
                    .any(|p| p.type_hint.as_ref().is_some_and(|hint| names_class(hint)))
        })
    };
    let linked_later = members.iter().any(|member| match &member.kind {
        ClassMemberKind::TraitUse(_) => true,
        ClassMemberKind::Method(method) => {
            method
                .name
                .as_str()
                .is_some_and(|name| name.eq_ignore_ascii_case("__toString"))
                || method
                    .params
                    .iter()
                    .any(|p| is_promoted_param(p) && set_hook_with_class(&p.hooks))
        }
        ClassMemberKind::Property(property) => set_hook_with_class(&property.hooks),
        _ => false,
    });
    if linked_later {
        return;
    }
    // Each member as PHP names it, with the kind of parent member it lacks.
    let mut found: Vec<(String, &'static str, Span)> = Vec::new();
    for member in members {
        match &member.kind {
            ClassMemberKind::Method(method) => {
                if let Some(span) = parser.applied_override(&method.attributes, AttrTarget::Method)
                {
                    found.push((format!("{class_name}::{}()", method.name), "method", span));
                }
                for param in method.params.iter().filter(|p| is_promoted_param(p)) {
                    let property = format!("{class_name}::${}", param.name);
                    if let Some(span) =
                        parser.applied_override(&param.attributes, AttrTarget::Property)
                    {
                        found.push((property.clone(), "property", span));
                    }
                    push_hook_overrides(parser, &property, &param.hooks, &mut found);
                }
            }
            ClassMemberKind::Property(decl) => {
                let property = format!("{class_name}::${}", decl.name);
                if let Some(span) = parser.applied_override(&decl.attributes, AttrTarget::Property)
                {
                    found.push((property.clone(), "property", span));
                }
                push_hook_overrides(parser, &property, &decl.hooks, &mut found);
            }
            ClassMemberKind::ClassConst(constant) => {
                if let Some(span) =
                    parser.applied_override(&constant.attributes, AttrTarget::ClassConst)
                {
                    found.push((format!("{class_name}::{}", constant.name), "constant", span));
                }
            }
            _ => {}
        }
    }
    for (member, kind, span) in found {
        parser.forbid(
            ForbiddenRule::OverrideWithoutParent,
            format!("{member} has #[\\Override] attribute, but no matching parent {kind} exists"),
            span,
        );
    }
}

/// Add each hook of `property` that has `#[\Override]`, named as PHP names hook methods.
fn push_hook_overrides(
    parser: &Parser<'_, '_>,
    property: &str,
    hooks: &[PropertyHook<'_, '_>],
    found: &mut Vec<(String, &'static str, Span)>,
) {
    for hook in hooks {
        if let Some(span) = parser.applied_override(&hook.attributes, AttrTarget::Method) {
            let kind = if hook.kind == PropertyHookKind::Set {
                "set"
            } else {
                "get"
            };
            found.push((format!("{property}::{kind}()"), "method", span));
        }
    }
}

fn is_promoted_param(param: &Param<'_, '_>) -> bool {
    param.modifiers.visibility.is_some()
        || param.modifiers.set_visibility.is_some()
        || param.modifiers.is_readonly
        || param.modifiers.is_final
        || !param.hooks.is_empty()
}

/// Report a class constant or enum case named like an earlier one; constant names are
/// case-sensitive.
pub(super) fn report_redefined_constants<'a, 'src: 'a>(
    parser: &mut Parser<'_, 'src>,
    names: impl Iterator<Item = &'a Ident<'src>>,
) {
    let mut seen = std::collections::HashSet::new();
    for name in names {
        let Some(text) = name.as_str() else { continue };
        if !seen.insert(text) {
            let message = match &parser.class_scope {
                Some(scope) => format!("Cannot redefine class constant {}::{text}", scope.name),
                None => format!("Cannot redefine class constant {text}"),
            };
            parser.forbid(ForbiddenRule::DuplicateClassConstant, message, name.span);
        }
    }
}

/// Parse a `use Trait1, Trait2 { ... }` trait-use declaration, shared by class/interface/trait
/// bodies (via [`parse_trait_use_member`]) and enum bodies (`enum_decl.rs`).
pub(super) fn parse_trait_use_decl<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    member_start: u32,
) -> TraitUseDecl<'arena, 'src> {
    parser.advance(); // consume `use`
    let mut traits = parser.alloc_vec_with_capacity(2);
    traits.push(parser.parse_class_ref_name());
    while parser.eat(TokenKind::Comma).is_some() {
        if parser.check(TokenKind::Semicolon) || parser.check(TokenKind::LeftBrace) {
            parser.trailing_comma_error("trait name");
            break;
        }
        traits.push(parser.parse_class_ref_name());
    }
    for name in traits.iter() {
        validate_class_ref(parser, name, "trait");
    }
    // Capture the docblock before parsing adaptations: entering/leaving the
    // adaptations block's own `{ }` scope advances `last_scope_close` past the
    // comment, which would otherwise make it unreachable afterward.
    let doc_comment = parser.take_doc_comment(member_start);
    let (adaptations, adaptations_brace_span) = if parser.check(TokenKind::LeftBrace) {
        let brace = parser.advance().span;
        let adaptations = super::trait_use::parse_trait_adaptations(parser);
        (adaptations, Some(brace))
    } else {
        parser.expect_member_end();
        (parser.alloc_vec(), None)
    };
    {
        let mut built = TraitUseDecl::new(parser.arena, traits);
        built.adaptations = adaptations;
        built.adaptations_brace_span = adaptations_brace_span;
        built.doc_comment = doc_comment;
        built
    }
}

fn parse_trait_use_member<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    member_start: u32,
) -> ClassMember<'arena, 'src> {
    let decl = parse_trait_use_decl(parser, member_start);
    let span = parser.span_from(member_start);
    ClassMember {
        kind: ClassMemberKind::TraitUse(decl),
        span,
    }
}

pub(super) fn parse_class_member_modifiers<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    member_start: u32,
) -> Modifiers {
    let mut visibility = None;
    let mut set_visibility = None;
    let mut asym_vis_span: Option<Span> = None;
    let mut is_static = false;
    let mut is_abstract = false;
    let mut is_final = false;
    let mut is_readonly = false;
    let mut is_var = false;

    // Handle `var` keyword (PHP4 style, equivalent to public)
    if parser.check(TokenKind::Identifier) && parser.current_text().eq_ignore_ascii_case("var") {
        parser.advance();
        visibility = Some(Visibility::Public);
        is_var = true;
        // `var` takes no other modifier.
        if matches!(
            parser.current_kind(),
            TokenKind::Public
                | TokenKind::Protected
                | TokenKind::Private
                | TokenKind::Static
                | TokenKind::Abstract
                | TokenKind::Final
                | TokenKind::Readonly
        ) {
            parser.error_expected("variable");
        }
    }

    loop {
        match parser.current_kind() {
            TokenKind::Public | TokenKind::Protected | TokenKind::Private => {
                let vis_start = parser.start_span();
                let vis = match parser.current_kind() {
                    TokenKind::Public => Visibility::Public,
                    TokenKind::Protected => Visibility::Protected,
                    _ => Visibility::Private,
                };
                parser.advance();

                if visibility.is_none() {
                    if parser.set_visibility_follows(parser.previous_end()) {
                        // Single-keyword asymmetric visibility: e.g. private(set)
                        // Get visibility is implicitly public (visibility stays None).
                        if set_visibility.is_some() {
                            parser.forbid(
                                ForbiddenRule::MultipleSetVisibilityModifiers,
                                "Multiple access type modifiers are not allowed",
                                parser.span_from(member_start),
                            );
                        }
                        parser.advance(); // consume (
                        parser.advance(); // consume "set"
                        parser.expect(TokenKind::RightParen);
                        asym_vis_span = Some(parser.span_from(vis_start));
                        set_visibility = Some(vis);
                    } else {
                        visibility = Some(vis);
                        // Look ahead for two-keyword form: e.g. public private(set)
                        if matches!(
                            parser.current_kind(),
                            TokenKind::Public | TokenKind::Protected | TokenKind::Private
                        ) && parser.set_visibility_follows(parser.current_span().end)
                        {
                            let set_vis = match parser.current_kind() {
                                TokenKind::Public => Visibility::Public,
                                TokenKind::Protected => Visibility::Protected,
                                _ => Visibility::Private,
                            };
                            let set_start = parser.start_span();
                            parser.advance(); // consume second visibility
                            parser.advance(); // consume (
                            parser.advance(); // consume "set"
                            parser.expect(TokenKind::RightParen);
                            // Version check waits until after the loop, when is_static is known.
                            asym_vis_span = Some(parser.span_from(set_start));
                            set_visibility = Some(set_vis);
                        }
                    }
                } else if parser.set_visibility_follows(parser.previous_end()) {
                    // Two-keyword form where get-visibility was set in a prior iteration:
                    // e.g. the second modifier in `public private(set)` when the first
                    // iteration didn't consume it via the two-keyword lookahead.
                    if set_visibility.is_some() {
                        parser.forbid(
                            ForbiddenRule::MultipleSetVisibilityModifiers,
                            "Multiple access type modifiers are not allowed",
                            parser.span_from(member_start),
                        );
                    }
                    parser.advance(); // consume (
                    parser.advance(); // consume "set"
                    parser.expect(TokenKind::RightParen);
                    // Version check waits until after the loop, when is_static is known.
                    asym_vis_span = Some(parser.span_from(vis_start));
                    set_visibility = Some(vis);
                } else {
                    parser.forbid(
                        ForbiddenRule::MultipleVisibilityModifiers,
                        "Multiple access type modifiers are not allowed",
                        parser.span_from(member_start),
                    );
                }
            }
            TokenKind::Static => {
                if is_static {
                    parser.forbid(
                        ForbiddenRule::DuplicateModifier,
                        "Multiple static modifiers are not allowed",
                        parser.span_from(member_start),
                    );
                }
                parser.advance();
                is_static = true;
            }
            TokenKind::Abstract => {
                if is_abstract {
                    parser.forbid(
                        ForbiddenRule::DuplicateModifier,
                        "Multiple abstract modifiers are not allowed",
                        parser.span_from(member_start),
                    );
                }
                parser.advance();
                is_abstract = true;
            }
            TokenKind::Final => {
                if is_final {
                    parser.forbid(
                        ForbiddenRule::DuplicateModifier,
                        "Multiple final modifiers are not allowed",
                        parser.span_from(member_start),
                    );
                }
                parser.advance();
                is_final = true;
            }
            TokenKind::Readonly => {
                if is_readonly {
                    parser.forbid(
                        ForbiddenRule::DuplicateModifier,
                        "Multiple readonly modifiers are not allowed",
                        parser.span_from(member_start),
                    );
                }
                let span = parser.current_span();
                parser.require_version(PhpVersion::Php81, "readonly properties", span);
                parser.advance();
                is_readonly = true;
            }
            _ => break,
        }
    }
    // `var` is a keyword in PHP, so it cannot follow other modifiers as a type name.
    if parser.previous_end() > member_start
        && parser.check(TokenKind::Identifier)
        && parser.current_text().eq_ignore_ascii_case("var")
    {
        parser.error_expected("variable");
    }

    // Emit version check now that is_static is known.
    // Static asymmetric visibility requires PHP 8.5; instance requires PHP 8.4.
    if let Some(span) = asym_vis_span {
        if is_static {
            parser.require_version(
                PhpVersion::Php85,
                "asymmetric visibility on static properties",
                span,
            );
        } else {
            parser.require_version(PhpVersion::Php84, "asymmetric visibility", span);
        }
    }

    let mut modifiers = Modifiers::new();
    modifiers.visibility = visibility;
    modifiers.set_visibility = set_visibility;
    modifiers.is_static = is_static;
    modifiers.is_abstract = is_abstract;
    modifiers.is_final = is_final;
    modifiers.is_readonly = is_readonly;
    modifiers.is_var = is_var;
    modifiers
}

fn const_modifiers(mods: &Modifiers) -> Modifiers {
    const_modifiers_of(mods.visibility, mods.is_final)
}

/// Report `abstract` with `final` on a method or property.
fn reject_abstract_final(
    parser: &mut Parser<'_, '_>,
    mods: &Modifiers,
    member: &str,
    member_start: u32,
) {
    if !(mods.is_abstract && mods.is_final) {
        return;
    }
    // Before 8.4 a property cannot be abstract at all.
    let message = if member == "property" && parser.version < PhpVersion::Php84 {
        "Cannot use the abstract modifier on a property".to_string()
    } else {
        format!("Cannot use the final modifier on an abstract {member}")
    };
    parser.forbid(
        ForbiddenRule::AbstractFinalConflict,
        message,
        parser.span_from(member_start),
    );
}

/// Report asymmetric visibility, as in `private(set)`, on a member that is not a property.
fn reject_set_visibility(
    parser: &mut Parser<'_, '_>,
    mods: &Modifiers,
    member: &str,
    member_start: u32,
) {
    let Some(set_visibility) = mods.set_visibility else {
        return;
    };
    let keyword = match set_visibility {
        Visibility::Public => "public",
        Visibility::Protected => "protected",
        _ => "private",
    };
    parser.forbid(
        ForbiddenRule::ModifierNotAllowed,
        format!("Cannot use the {keyword}(set) modifier on {member}"),
        parser.span_from(member_start),
    );
}

pub(super) fn const_modifiers_of(visibility: Option<Visibility>, is_final: bool) -> Modifiers {
    let mut modifiers = Modifiers::new();
    modifiers.visibility = visibility;
    modifiers.is_final = is_final;
    modifiers
}

/// PHP's type name for a literal constant value; `None` for anything it evaluates later.
pub(super) fn literal_value_type(value: &Expr<'_, '_>) -> Option<&'static str> {
    match &value.kind {
        ExprKind::Int(_) => Some("int"),
        ExprKind::Float(_) => Some("float"),
        ExprKind::String(_) | ExprKind::Nowdoc { .. } => Some("string"),
        ExprKind::Bool(_) => Some("bool"),
        ExprKind::Null => Some("null"),
        ExprKind::UnaryPrefix(u) if matches!(u.op, UnaryPrefixOp::Negate | UnaryPrefixOp::Plus) => {
            literal_value_type(u.operand).filter(|t| matches!(*t, "int" | "float"))
        }
        ExprKind::Array(elements) => elements
            .iter()
            .all(|element| {
                element
                    .key
                    .as_ref()
                    .is_none_or(|k| literal_value_type(k).is_some())
                    && match &element.kind {
                        ArrayElementKind::Value(v) => literal_value_type(v).is_some(),
                        ArrayElementKind::Spread(v) => literal_value_type(v) == Some("array"),
                        _ => false,
                    }
            })
            .then_some("array"),
        _ => None,
    }
}

fn type_accepts_literal(ty: &TypeHint<'_, '_>, value: &Expr<'_, '_>, value_type: &str) -> bool {
    match &ty.kind {
        TypeHintKind::Nullable(inner) => {
            value_type == "null" || type_accepts_literal(inner, value, value_type)
        }
        TypeHintKind::Union(types) => types
            .iter()
            .any(|t| type_accepts_literal(t, value, value_type)),
        TypeHintKind::Keyword(builtin, _) => match builtin {
            BuiltinType::Mixed => true,
            BuiltinType::Int => value_type == "int",
            BuiltinType::Float => matches!(value_type, "int" | "float"),
            BuiltinType::String => value_type == "string",
            BuiltinType::Bool => value_type == "bool",
            BuiltinType::True => matches!(value.kind, ExprKind::Bool(true)),
            BuiltinType::False => matches!(value.kind, ExprKind::Bool(false)),
            BuiltinType::Null => value_type == "null",
            BuiltinType::Array | BuiltinType::Iterable => value_type == "array",
            _ => false,
        },
        _ => false,
    }
}

/// The declaration a typed default value belongs to: a parameter or a property, by name.
pub(super) enum DefaultOwner<'a> {
    Param(&'a str),
    /// A null default doesn't make a promoted parameter's type nullable.
    PromotedParam(&'a str),
    Property(&'a str),
}

/// Report a literal default value that a parameter's or property's type does not accept.
pub(super) fn check_typed_default(
    parser: &mut Parser<'_, '_>,
    ty: &TypeHint<'_, '_>,
    value: &Expr<'_, '_>,
    owner: DefaultOwner<'_>,
) {
    let Some(value_type) = literal_value_type(value) else {
        return;
    };
    // These types are reported on their own.
    if matches!(
        ty.kind,
        TypeHintKind::Keyword(
            BuiltinType::Void | BuiltinType::Never | BuiltinType::Static,
            _
        )
    ) {
        return;
    }
    let is_intersection = matches!(ty.kind, TypeHintKind::Intersection(_));
    let accepted = match (&owner, value_type) {
        // A null default makes a parameter's type nullable, except an intersection in PHP 8.1.
        (DefaultOwner::Param(_), "null") => {
            !(is_intersection && parser.version == PhpVersion::Php81)
        }
        _ => type_accepts_literal(ty, value, value_type),
    };
    if accepted {
        return;
    }
    let type_name = parser.type_display(ty);
    let message = match owner {
        DefaultOwner::Property(_) if value_type == "null" && !is_intersection => {
            let nullable = if type_name.contains('|') {
                format!("{type_name}|null")
            } else {
                format!("?{type_name}")
            };
            format!("Default value for property of type {type_name} may not be null. Use the nullable type {nullable} to allow null default value")
        }
        DefaultOwner::Param(name) | DefaultOwner::PromotedParam(name) => {
            format!("Cannot use {value_type} as default value for parameter ${name} of type {type_name}")
        }
        DefaultOwner::Property(name) => {
            let value_type = match &value.kind {
                ExprKind::Bool(b) => {
                    if *b {
                        "true"
                    } else {
                        "false"
                    }
                }
                _ => value_type,
            };
            let class = parser.class_member_prefix();
            format!("Cannot use {value_type} as default value for property {class}${name} of type {type_name}")
        }
    };
    parser.forbid(ForbiddenRule::DefaultValueType, message, value.span);
}

/// Report a literal value that a typed class constant's type does not accept.
pub(super) fn check_typed_const_value(
    parser: &mut Parser<'_, '_>,
    ty: &TypeHint<'_, '_>,
    name: &str,
    value: &Expr<'_, '_>,
) {
    let Some(value_type) = literal_value_type(value) else {
        return;
    };
    // These types are reported on their own; a class constant cannot have them.
    if matches!(
        ty.kind,
        TypeHintKind::Keyword(
            BuiltinType::Void | BuiltinType::Never | BuiltinType::Callable,
            _
        )
    ) {
        return;
    }
    if type_accepts_literal(ty, value, value_type) {
        return;
    }
    let class_name = parser.class_scope.as_ref().map_or("", |scope| &scope.name);
    let message = format!(
        "Cannot use {value_type} as value for class constant {class_name}::{name} of type {}",
        parser.type_display(ty)
    );
    parser.forbid(ForbiddenRule::ClassConstantValueType, message, value.span);
}

pub(super) fn parse_class_const_member<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    members: &mut ArenaVec<'arena, ClassMember<'arena, 'src>>,
    member_attrs: ArenaVec<'arena, Attribute<'arena, 'src>>,
    member_start: u32,
    doc_comment: Option<Comment<'src>>,
    mods: &Modifiers,
    in_interface: bool,
) {
    for (present, modifier) in [
        (mods.is_static, "static"),
        (mods.is_abstract, "abstract"),
        (mods.is_readonly, "readonly"),
    ] {
        if present {
            let message = format!("Cannot use the {modifier} modifier on a class constant");
            parser.forbid(
                ForbiddenRule::InvalidConstantModifier,
                message,
                parser.current_span(),
            );
        }
    }
    reject_set_visibility(parser, mods, "a class constant", member_start);
    if mods.is_final {
        let span = parser.span_from(member_start);
        parser.require_version(PhpVersion::Php81, "final class constants", span);
    }
    parser.advance(); // consume `const`

    // Check for typed constant: if what follows looks like a type hint
    // and is NOT immediately followed by `=`, it's a typed constant (PHP 8.3+)
    let const_type = if parser.could_be_type_hint()
        && !parser.check(TokenKind::Variable)
        && parser.peek_kind() != Some(TokenKind::Equals)
        && parser.peek_kind() != Some(TokenKind::Comma)
    {
        let span = parser.current_span();
        parser.require_version(PhpVersion::Php83, "typed class constants", span);
        Some(parser.parse_type_hint())
    } else {
        None
    };

    let mut const_items = parser.alloc_vec();
    loop {
        let item_start = parser.start_span();
        let const_name = if let Some((text, span)) = parser.eat_identifier_or_keyword() {
            Ident::new(text, span)
        } else {
            let span = parser.current_span();
            parser.error(ParseError::Expected {
                expected: "constant name".into(),
                found: parser.current_kind().description().into(),
                span,
            });
            parser.missing_ident()
        };
        if const_name
            .as_str()
            .is_some_and(|name| name.eq_ignore_ascii_case("class"))
        {
            parser.forbid(ForbiddenRule::ClassConstantNamedClass, "A class constant must not be called 'class'; it is reserved for class name fetching", const_name.span);
        }
        if let (Some(ty), Some(name), true) =
            (&const_type, const_name.as_str(), const_items.is_empty())
        {
            parser.reject_member_type(ty, "Class constant", name);
        }
        parser.expect(TokenKind::Equals);
        let value = parser.in_const_expr(expr::parse_expr);
        expr::check_const_expr(parser, &value, false);
        if let (Some(ty), Some(name)) = (&const_type, const_name.as_str()) {
            check_typed_const_value(parser, ty, name, &value);
        }
        const_items.push((
            const_name,
            value,
            Span::new(item_start, parser.previous_end()),
        ));
        if parser.eat(TokenKind::Comma).is_none() {
            break;
        }
        if parser.check(TokenKind::Semicolon) {
            parser.trailing_comma_error("constant name");
            break;
        }
    }
    parser.expect_member_end();
    let span = parser.span_from(member_start);
    if let (true, Some(Visibility::Private), Some((name, _, _))) =
        (mods.is_final, mods.visibility, const_items.first())
    {
        let class = parser.class_member_prefix();
        parser.forbid(ForbiddenRule::PrivateFinalConstant, format!(
                "Private constant {class}{name} cannot be final as it is not visible to other classes"
            ), span);
    }
    if let (true, Some(Visibility::Protected | Visibility::Private), Some((name, _, _))) =
        (in_interface, mods.visibility, const_items.first())
    {
        let class = parser.class_member_prefix();
        parser.forbid(
            ForbiddenRule::InvalidInterfaceConstantModifier,
            format!("Access type for interface constant {class}{name} must be public"),
            span,
        );
    }
    // Allocate the type hint into the arena so all items can share a reference
    let shared_type_hint: Option<&'arena _> = const_type.map(|th| parser.alloc(th));
    parser.check_attributes(&member_attrs, &AttrSite::new(AttrTarget::ClassConst));
    let last = const_items.len().saturating_sub(1);
    let mut const_iter = const_items.into_iter().enumerate();
    if let Some((_, (first_name, first_value, first_item))) = const_iter.next() {
        // Each constant of a group spans its own item; the first also its modifiers, the last the `;`.
        let item_span = |i: usize, item: Span| {
            Span::new(
                if i == 0 { member_start } else { item.start },
                if i == last { span.end } else { item.end },
            )
        };
        let mut prev_end = first_item.end;
        members.push(ClassMember {
            kind: ClassMemberKind::ClassConst({
                let mut built = ClassConstDecl::new(parser.arena, first_name, first_value);
                built.modifiers = const_modifiers(mods);
                built.type_hint = shared_type_hint;
                built.attributes = member_attrs;
                built.doc_comment = doc_comment;
                built
            }),
            span: item_span(0, first_item),
        });
        for (i, (rest_name, rest_value, item)) in const_iter {
            let ClassMemberKind::ClassConst(first) = &members[members.len() - 1].kind else {
                unreachable!()
            };
            let attributes = copy_attributes(parser, &first.attributes);
            members.push(ClassMember {
                kind: ClassMemberKind::ClassConst({
                    let mut built = ClassConstDecl::new(parser.arena, rest_name, rest_value);
                    built.modifiers = const_modifiers(mods);
                    built.type_hint = shared_type_hint;
                    built.attributes = attributes;
                    built.doc_comment = parser.take_doc_comment_from(item.start, prev_end);
                    built
                }),
                span: item_span(i, item),
            });
            prev_end = item.end;
        }
    }
}

pub(super) fn parse_method_member<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    member_attrs: ArenaVec<'arena, Attribute<'arena, 'src>>,
    member_start: u32,
    doc_comment: Option<Comment<'src>>,
    mods: &Modifiers,
    in_interface: bool,
    in_trait: bool,
) -> ClassMember<'arena, 'src> {
    reject_abstract_final(parser, mods, "method", member_start);
    parser.advance(); // consume `function`
    let by_ref = parser.eat(TokenKind::Ampersand).is_some();
    let method_name = if let Some((text, span)) = parser.eat_identifier_or_keyword() {
        Ident::new(text, span)
    } else {
        parser.error(ParseError::Expected {
            expected: "method name".into(),
            found: parser.current_kind().description().into(),
            span: parser.current_span(),
        });
        parser.missing_ident()
    };

    let open_paren = parser.expect(TokenKind::LeftParen);
    let was_in_constructor = parser.in_constructor;
    let is_constructor = method_name
        .as_str()
        .is_some_and(|n| n.eq_ignore_ascii_case("__construct"));
    parser.in_constructor = is_constructor;
    let params = if open_paren.is_some() {
        super::parse_param_list(parser)
    } else {
        parser.alloc_vec()
    };
    parser.in_constructor = was_in_constructor;
    if is_constructor && (mods.is_abstract || in_interface) {
        for param in params.iter().filter(|p| is_promoted_param(p)) {
            parser.forbid(
                ForbiddenRule::PromotedPropertyInAbstractConstructor,
                "Cannot declare promoted property in an abstract constructor",
                param.span,
            );
        }
    }
    if is_constructor {
        for param in params.iter().filter(|p| p.variadic && is_promoted_param(p)) {
            parser.forbid(
                ForbiddenRule::VariadicPromotedProperty,
                "Cannot declare variadic promoted property",
                param.span,
            );
        }
    }
    if open_paren.is_some() {
        parser.expect(TokenKind::RightParen);
    }

    let return_type = if parser.eat(TokenKind::Colon).is_some() {
        Some(parser.parse_type_hint())
    } else {
        None
    };

    let mut terminated_without_body = false;
    let mut is_generator = false;
    let body = if parser.check(TokenKind::LeftBrace) {
        let brace_start = parser.start_span();
        let open = parser.expect(TokenKind::LeftBrace);
        let mut stmts = parser.alloc_vec_with_capacity(16);
        let saved_loop_depth = parser.loop_depth;
        parser.loop_depth = 0;
        let saved_finally_loop_depth = parser.finally_loop_depth.take();
        let saved_has_goto_or_label = std::mem::take(&mut parser.has_goto_or_label);
        parser.function_depth += 1;
        let saved_by_ref = std::mem::replace(&mut parser.by_ref_function, by_ref);
        let saved_static_vars = std::mem::take(&mut parser.static_vars);
        let saved_has_yield = std::mem::take(&mut parser.has_yield);
        while !parser.check(TokenKind::RightBrace) && !parser.check(TokenKind::Eof) {
            let span_before = parser.current_span();
            super::push_stmt(parser, &mut stmts);
            if parser.current_span() == span_before {
                parser.advance();
            }
        }
        parser.function_depth -= 1;
        parser.by_ref_function = saved_by_ref;
        parser.static_vars = saved_static_vars;
        is_generator = std::mem::replace(&mut parser.has_yield, saved_has_yield);
        if parser.has_goto_or_label {
            super::check_gotos(parser, &stmts);
        }
        parser.has_goto_or_label = saved_has_goto_or_label;
        parser.finally_loop_depth = saved_finally_loop_depth;
        parser.loop_depth = saved_loop_depth;
        parser.expect_body_close(open);
        let block_end = parser.previous_end();
        Some(parser.alloc(Block {
            stmts,
            span: Span::new(brace_start, block_end),
        }))
    } else {
        terminated_without_body = parser.expect_member_end().is_some();
        None
    };

    let member_span = parser.span_from(member_start);
    let method_label =
        |parser: &Parser<'_, '_>| format!("{}{}()", parser.class_member_prefix(), method_name);
    if in_interface {
        if matches!(
            mods.visibility,
            Some(Visibility::Protected | Visibility::Private)
        ) {
            parser.forbid(
                ForbiddenRule::InvalidInterfaceMethodModifier,
                format!(
                    "Access type for interface method {} must be public",
                    method_label(parser)
                ),
                member_span,
            );
        }
        // `abstract final` is already reported by the modifier parser.
        if mods.is_final && !mods.is_abstract {
            parser.forbid(
                ForbiddenRule::InvalidInterfaceMethodModifier,
                format!(
                    "Interface method {} must not be final",
                    method_label(parser)
                ),
                member_span,
            );
        }
        if mods.is_abstract {
            parser.forbid(
                ForbiddenRule::InvalidInterfaceMethodModifier,
                format!(
                    "Interface method {} must not be abstract",
                    method_label(parser)
                ),
                member_span,
            );
        } else if body.is_some() {
            parser.forbid(
                ForbiddenRule::InterfaceMethodBody,
                format!(
                    "Interface function {} cannot contain body",
                    method_label(parser)
                ),
                member_span,
            );
        }
    } else if !mods.is_abstract && terminated_without_body {
        parser.forbid(
            ForbiddenRule::MissingMethodBody,
            format!(
                "Non-abstract method {} must contain body",
                method_label(parser)
            ),
            member_span,
        );
    } else if mods.is_abstract {
        let is_anonymous = parser.class_scope.as_ref().is_some_and(|s| s.is_anonymous);
        if is_anonymous {
            parser.forbid(
                ForbiddenRule::AbstractAnonymousClassMethod,
                format!("Anonymous class method {method_name}() must not be abstract"),
                member_span,
            );
        }
        // From PHP 8.0 traits may declare abstract private methods.
        if mods.visibility == Some(Visibility::Private)
            && (!in_trait || parser.version < PhpVersion::Php80)
        {
            parser.forbid(
                ForbiddenRule::PrivateAbstractMethod,
                format!(
                    "Abstract function {} cannot be declared private",
                    method_label(parser)
                ),
                member_span,
            );
        }
        if body.is_some() {
            parser.forbid(
                ForbiddenRule::AbstractMethodBody,
                format!(
                    "Abstract function {} cannot contain body",
                    method_label(parser)
                ),
                member_span,
            );
        }
    }
    if mods.is_readonly {
        parser.forbid(
            ForbiddenRule::ModifierNotAllowed,
            "Cannot use the readonly modifier on a method",
            parser.span_from(member_start),
        );
    }
    reject_set_visibility(parser, mods, "a method", member_start);

    if let (Some(rt), Some(b)) = (&return_type, body) {
        super::check_returns_against_type(parser, b, rt, is_generator, true);
    }

    if let Some(signature) = method_name
        .as_str()
        .filter(|name| name.starts_with("__"))
        .and_then(|name| magic_method_signature(&name.to_ascii_lowercase()))
    {
        let method_label = method_label(parser);
        check_magic_method(
            parser,
            &signature,
            &method_label,
            mods,
            &params,
            return_type.as_ref(),
            member_span,
            in_interface,
        );
    }

    if !member_attrs.is_empty() {
        let class_name = parser
            .class_scope
            .as_ref()
            .map_or_else(String::new, |scope| scope.name.clone());
        parser.check_attributes(
            &member_attrs,
            &AttrSite::new(AttrTarget::Method)
                .with_return_type(return_type.as_ref())
                .with_method_name(&class_name, method_name.as_str()),
        );
    }

    let span = parser.span_from(member_start);
    ClassMember {
        kind: ClassMemberKind::Method({
            let mut method = MethodDecl::new(parser.arena, method_name);
            method.modifiers.visibility = mods.visibility;
            method.modifiers.is_static = mods.is_static;
            method.modifiers.is_abstract = mods.is_abstract;
            method.modifiers.is_final = mods.is_final;
            method.by_ref = by_ref;
            method.params = params;
            method.missing_param_list = open_paren.is_none();
            method.return_type = return_type;
            method.body = body;
            method.attributes = member_attrs;
            method.doc_comment = doc_comment;
            method
        }),
        span,
    }
}

enum MagicReturn {
    Any,
    Forbidden,
    /// The builtin types a declared return type may contain; `Object` also admits class types.
    Within(&'static [BuiltinType], &'static str),
}

/// The signature PHP enforces on a magic method (`zend_check_magic_method_implementation`).
struct MagicSignature {
    arg_count: Option<usize>,
    is_static: bool,
    /// Builtin type each leading parameter's declared type must include.
    param_types: &'static [(BuiltinType, &'static str)],
    return_type: MagicReturn,
}

fn magic_method_signature(lower_name: &str) -> Option<MagicSignature> {
    const STRING: (BuiltinType, &str) = (BuiltinType::String, "string");
    const ARRAY: (BuiltinType, &str) = (BuiltinType::Array, "array");
    const VOID: MagicReturn = MagicReturn::Within(&[BuiltinType::Void], "void");
    const RETURN_ARRAY: MagicReturn = MagicReturn::Within(&[BuiltinType::Array], "array");
    let (arg_count, is_static, param_types, return_type): (_, _, &'static [_], _) = match lower_name
    {
        "__construct" => (None, false, &[], MagicReturn::Forbidden),
        "__destruct" => (Some(0), false, &[], MagicReturn::Forbidden),
        "__clone" => (Some(0), false, &[], VOID),
        "__get" => (Some(1), false, &[STRING], MagicReturn::Any),
        "__set" => (Some(2), false, &[STRING], VOID),
        "__unset" => (Some(1), false, &[STRING], VOID),
        "__isset" => (
            Some(1),
            false,
            &[STRING],
            MagicReturn::Within(
                &[BuiltinType::Bool, BuiltinType::True, BuiltinType::False],
                "bool",
            ),
        ),
        "__call" => (Some(2), false, &[STRING, ARRAY], MagicReturn::Any),
        "__callstatic" => (Some(2), true, &[STRING, ARRAY], MagicReturn::Any),
        "__tostring" => (
            Some(0),
            false,
            &[],
            MagicReturn::Within(&[BuiltinType::String], "string"),
        ),
        "__debuginfo" => (
            Some(0),
            false,
            &[],
            MagicReturn::Within(&[BuiltinType::Array, BuiltinType::Null], "?array"),
        ),
        "__serialize" | "__sleep" => (Some(0), false, &[], RETURN_ARRAY),
        "__unserialize" => (Some(1), false, &[ARRAY], VOID),
        "__set_state" => (
            Some(1),
            true,
            &[ARRAY],
            MagicReturn::Within(&[BuiltinType::Object], "object"),
        ),
        "__invoke" => (None, false, &[], MagicReturn::Any),
        "__wakeup" => (Some(0), false, &[], VOID),
        _ => return None,
    };
    Some(MagicSignature {
        arg_count,
        is_static,
        param_types,
        return_type,
    })
}

/// Builtin types a declared type admits, and whether it also names a class (or `static`).
fn type_members(
    ty: &TypeHint<'_, '_>,
    version: PhpVersion,
    builtins: &mut Vec<BuiltinType>,
) -> bool {
    match &ty.kind {
        TypeHintKind::Keyword(
            BuiltinType::Self_ | BuiltinType::Parent_ | BuiltinType::Static,
            _,
        )
        | TypeHintKind::Named(_)
        | TypeHintKind::Intersection(_) => true,
        // `iterable` is `array|Traversable` only from PHP 8.2.
        TypeHintKind::Keyword(BuiltinType::Iterable, _) => {
            builtins.push(if version >= PhpVersion::Php82 {
                BuiltinType::Array
            } else {
                BuiltinType::Iterable
            });
            true
        }
        TypeHintKind::Keyword(builtin, _) => {
            builtins.push(*builtin);
            false
        }
        TypeHintKind::Nullable(inner) => {
            builtins.push(BuiltinType::Null);
            type_members(inner, version, builtins)
        }
        TypeHintKind::Union(types) => types.iter().fold(false, |has_class, t| {
            type_members(t, version, builtins) | has_class
        }),
        _ => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn check_magic_method(
    parser: &mut Parser<'_, '_>,
    signature: &MagicSignature,
    method_label: &str,
    mods: &Modifiers,
    params: &[Param<'_, '_>],
    return_type: Option<&TypeHint<'_, '_>>,
    member_span: Span,
    in_interface: bool,
) {
    // PHP leaves a variadic parameter out of the argument count.
    let fixed_params: Vec<&Param> = params.iter().filter(|p| !p.variadic).collect();
    if parser.version < PhpVersion::Php80 {
        check_magic_method_74(
            parser,
            method_label,
            mods,
            &fixed_params,
            return_type,
            member_span,
            in_interface,
        );
        return;
    }
    if let Some(expected) = signature.arg_count {
        if fixed_params.len() != expected {
            let message = match expected {
                0 => format!("Method {method_label} cannot take arguments"),
                1 => format!("Method {method_label} must take exactly 1 argument"),
                n => format!("Method {method_label} must take exactly {n} arguments"),
            };
            parser.forbid(
                ForbiddenRule::MagicMethodArgumentCount,
                message,
                member_span,
            );
        } else if let Some(param) = fixed_params.iter().find(|p| p.by_ref) {
            parser.forbid(
                ForbiddenRule::MagicMethodByReference,
                format!("Method {method_label} cannot take arguments by reference"),
                param.span,
            );
        }
    }

    let lower_label = method_label.to_ascii_lowercase();
    if mods.is_static != signature.is_static {
        let requirement = if signature.is_static {
            "must be static"
        } else {
            "cannot be static"
        };
        parser.forbid(
            ForbiddenRule::MagicMethodStatic,
            format!("Method {method_label} {requirement}"),
            member_span,
        );
    }

    for (i, ((required, required_name), param)) in
        signature.param_types.iter().zip(&fixed_params).enumerate()
    {
        let Some(ty) = &param.type_hint else {
            continue;
        };
        let mut builtins = Vec::new();
        type_members(ty, parser.version, &mut builtins);
        if !builtins.contains(required) && !builtins.contains(&BuiltinType::Mixed) {
            parser.forbid(ForbiddenRule::MagicMethodParameterType, format!(
                    "{method_label}: Parameter #{} (${}) must be of type {required_name} when declared",
                    i + 1,
                    param.name
                ), ty.span);
        }
    }

    let Some(rt) = return_type else {
        return;
    };
    match signature.return_type {
        MagicReturn::Any => {}
        MagicReturn::Forbidden => parser.forbid(
            ForbiddenRule::MagicMethodReturnType,
            format!("Method {method_label} cannot declare a return type"),
            rt.span,
        ),
        MagicReturn::Within(allowed, allowed_name) => {
            let mut builtins = Vec::new();
            let has_class = type_members(rt, parser.version, &mut builtins);
            let fits = builtins.contains(&BuiltinType::Never)
                || builtins.iter().all(|b| allowed.contains(b))
                    && (!has_class || allowed == [BuiltinType::Object]);
            if !fits {
                let rule = if lower_label.ends_with("::__tostring()") {
                    ForbiddenRule::ToStringReturnType
                } else {
                    ForbiddenRule::MagicMethodReturnType
                };
                parser.forbid(
                    rule,
                    format!("{method_label}: Return type must be {allowed_name} when declared"),
                    rt.span,
                );
            }
        }
    }
}

/// PHP 7.4's magic method checks: argument counts, and no `static` or return type on lifecycle methods outside interfaces.
fn check_magic_method_74(
    parser: &mut Parser<'_, '_>,
    method_label: &str,
    mods: &Modifiers,
    fixed_params: &[&Param<'_, '_>],
    return_type: Option<&TypeHint<'_, '_>>,
    member_span: Span,
    in_interface: bool,
) {
    let label = method_label.trim_end_matches("()");
    let (class, method) = label.rsplit_once("::").unwrap_or(("", label));
    let lower = method.to_ascii_lowercase();
    let role = match lower.as_str() {
        "__construct" => "Constructor",
        "__destruct" => "Destructor",
        "__clone" => "Clone method",
        _ => "",
    };
    if !role.is_empty() && !in_interface {
        if mods.is_static {
            parser.forbid(
                ForbiddenRule::MagicMethodStatic,
                format!("{role} {class}::{method}() cannot be static"),
                member_span,
            );
        }
        if let Some(rt) = return_type {
            parser.forbid(
                ForbiddenRule::MagicMethodReturnType,
                format!("{role} {class}::{method}() cannot declare a return type"),
                rt.span,
            );
        }
    }
    // PHP 7.4 names these methods in lowercase, except `__callStatic`.
    let shown = if lower == "__callstatic" {
        "__callStatic"
    } else {
        lower.as_str()
    };
    let (expected, message) = match shown {
        "__destruct" => (
            0,
            format!("Destructor {class}::__destruct() cannot take arguments"),
        ),
        "__clone" => (
            0,
            format!("Method {class}::__clone() cannot accept any arguments"),
        ),
        "__tostring" | "__debuginfo" => (
            0,
            format!("Method {class}::{shown}() cannot take arguments"),
        ),
        "__get" | "__unset" | "__isset" => (
            1,
            format!("Method {class}::{shown}() must take exactly 1 argument"),
        ),
        "__set" | "__call" | "__callStatic" => (
            2,
            format!("Method {class}::{shown}() must take exactly 2 arguments"),
        ),
        _ => return,
    };
    if fixed_params.len() != expected {
        parser.forbid(
            ForbiddenRule::MagicMethodArgumentCount,
            message,
            member_span,
        );
    } else if let Some(param) = fixed_params.iter().find(|p| p.by_ref) {
        parser.forbid(
            ForbiddenRule::MagicMethodByReference,
            format!("Method {class}::{shown}() cannot take arguments by reference"),
            param.span,
        );
    }
}

struct AstCopy;
impl<'src> Fold<'src> for AstCopy {}

pub(super) fn copy_attributes<'arena, 'src>(
    parser: &Parser<'arena, 'src>,
    attrs: &[Attribute<'arena, 'src>],
) -> ArenaVec<'arena, Attribute<'arena, 'src>> {
    let mut out = parser.alloc_vec();
    for attr in attrs {
        out.push(AstCopy.fold_attribute(parser.arena, attr));
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub(super) fn parse_property_member<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    members: &mut ArenaVec<'arena, ClassMember<'arena, 'src>>,
    member_attrs: ArenaVec<'arena, Attribute<'arena, 'src>>,
    member_start: u32,
    doc_comment: Option<Comment<'src>>,
    mods: &Modifiers,
    type_hint: Option<TypeHint<'arena, 'src>>,
    in_interface: bool,
) {
    reject_abstract_final(parser, mods, "property", member_start);
    let var_token = parser.advance();
    let prop_name = parser.variable_ident(var_token);

    let default = if parser.eat(TokenKind::Equals).is_some() {
        // Suppress `{` subscript so a following hook block `{ get => ...; }`
        // is not consumed as part of the default expression.
        let e = parser.in_const_expr(|p| p.with_no_brace_subscript(expr::parse_expr));
        expr::check_const_expr(parser, &e, false);
        if let (Some(ty), Some(name)) = (&type_hint, prop_name.as_str()) {
            check_typed_default(parser, ty, &e, DefaultOwner::Property(name));
        }
        Some(e)
    } else {
        None
    };

    // Property hooks: { get { ... } set { ... } } — PHP 8.4+
    let had_hooks_block = parser.check(TokenKind::LeftBrace);
    if in_interface {
        let span = parser.span_from(member_start);
        let mut report = |message: &'static str| {
            parser.forbid(
                ForbiddenRule::InvalidInterfacePropertyModifier,
                message,
                span,
            )
        };
        if mods.is_abstract {
            report("Property in interface cannot be explicitly abstract. All interface members are implicitly abstract");
        }
        if matches!(
            mods.visibility,
            Some(Visibility::Protected | Visibility::Private)
        ) {
            report("Property in interface cannot be protected or private");
        }
        if mods.is_final {
            report("Property in interface cannot be final");
        }
    } else if mods.is_abstract && !had_hooks_block {
        // abstract is only valid on properties with hooks (abstract property hooks, PHP 8.4+)
        parser.forbid(
            ForbiddenRule::AbstractPropertyWithoutAbstractHook,
            match parser.version {
                v if v >= PhpVersion::Php84 => "Only hooked properties may be declared abstract",
                _ => "Cannot use the abstract modifier on a property",
            },
            parser.span_from(member_start),
        );
    }
    let hooks = if had_hooks_block {
        let span = parser.current_span();
        parser.require_version(PhpVersion::Php84, "property hooks", span);
        let hooks = parse_property_hooks(parser, type_hint.as_ref(), prop_name.as_str());
        check_private_final_hooks(parser, mods.visibility, &hooks);
        hooks
    } else {
        parser.alloc_vec()
    };
    check_hook_bodies(
        parser,
        &hooks,
        mods.is_abstract || in_interface,
        in_interface,
        mods.visibility == Some(Visibility::Private),
    );
    if let (true, false, Some(name)) = (
        mods.is_abstract && !in_interface,
        hooks.is_empty()
            || hooks
                .iter()
                .any(|h| matches!(h.body, PropertyHookBody::Abstract)),
        prop_name.as_str(),
    ) {
        let class = parser.class_member_prefix();
        parser.forbid(
            ForbiddenRule::AbstractPropertyWithoutAbstractHook,
            format!("Abstract property {class}${name} must specify at least one abstract hook"),
            parser.span_from(member_start),
        );
    }
    if mods.set_visibility.is_some() && type_hint.is_none() {
        let class = parser.class_member_prefix();
        parser.forbid(
            ForbiddenRule::UntypedAsymmetricProperty,
            format!("Property with asymmetric visibility {class}${prop_name} must have type"),
            parser.span_from(member_start),
        );
    }
    if let Some(name) = prop_name.as_str() {
        check_backed_by_ref_get(parser, name, &hooks);
    }
    if let Some(name) = prop_name
        .as_str()
        .filter(|name| !hooks.is_empty() && is_virtual_property(name, &hooks))
    {
        let span = parser.span_from(member_start);
        let has_parent = parser
            .class_scope
            .as_ref()
            .is_some_and(|scope| scope.parent_name.is_some());
        // With a parent, PHP defers the check to inheritance.
        if default.is_some() && !has_parent {
            let class = parser.class_member_prefix();
            parser.forbid(
                ForbiddenRule::VirtualPropertyDefault,
                format!("Cannot specify default value for virtual hooked property {class}${name}"),
                span,
            );
        }
        if mods.set_visibility.is_some() {
            check_virtual_set_visibility(parser, name, &hooks, span);
        }
    }
    // PHP rule: set visibility must be EQUAL OR NARROWER than get visibility.
    // `private public(set)` is invalid because public-set widens beyond private-get.
    if let (Some(get_vis), Some(set_vis)) = (mods.visibility, mods.set_visibility) {
        if visibility_rank(set_vis) > visibility_rank(get_vis) {
            let property = property_label(parser, &prop_name);
            parser.forbid(
                ForbiddenRule::SetVisibilityWiderThanVisibility,
                format!("Visibility of property {property} must not be weaker than set visibility"),
                parser.span_from(member_start),
            );
        }
    }
    // Set-hook parameter type must be compatible with property type.
    // If the property has no type, the set-hook parameter must also have no type.
    if type_hint.is_none() {
        for hook in hooks.iter() {
            if hook.kind == PropertyHookKind::Set {
                if let Some(param) = hook.params.first() {
                    if param.type_hint.is_some() {
                        let class = parser.class_member_prefix();
                        parser.forbid(ForbiddenRule::SetHookParameterType, format!(
                                "Type of parameter ${} of hook {class}${}::set must be compatible with property type",
                                param.name, prop_name
                            ), hook.span);
                    }
                }
            }
        }
    }
    if mods.is_static && !hooks.is_empty() {
        parser.forbid(
            ForbiddenRule::StaticPropertyHooks,
            "Cannot declare hooks for static property",
            parser.span_from(member_start),
        );
    }
    if in_interface && hooks.is_empty() {
        parser.forbid(
            ForbiddenRule::InterfacePropertyWithoutHooks,
            match parser.version {
                v if v >= PhpVersion::Php84 => "Interfaces may only include hooked properties",
                _ => "Interfaces may not include properties",
            },
            parser.span_from(member_start),
        );
    }
    if mods.is_final && mods.visibility == Some(Visibility::Private) {
        parser.forbid(
            ForbiddenRule::PrivateFinalProperty,
            "Property cannot be both final and private",
            parser.span_from(member_start),
        );
    }
    if mods.is_final {
        // `final` properties became valid in PHP 8.4; older targets reject them.
        parser.require_version(
            PhpVersion::Php84,
            "final properties",
            parser.span_from(member_start),
        );
    }
    if mods.is_readonly {
        let property = property_label(parser, &prop_name);
        if mods.is_static {
            report_static_readonly(parser, &property, parser.span_from(member_start));
        }
        if type_hint.is_none() {
            report_untyped_readonly(parser, &property, parser.span_from(member_start));
        }
        if let Some(hook) = hooks.first() {
            parser.forbid(
                ForbiddenRule::ReadonlyPropertyHooks,
                "Hooked properties cannot be readonly",
                hook.span,
            );
        }
        if let Some(default) = &default {
            report_readonly_default(parser, &property, default.span);
        }
    }
    parser.check_attributes(&member_attrs, &AttrSite::new(AttrTarget::Property));
    let span = parser.span_from(member_start);
    let first_index = members.len();
    members.push(ClassMember {
        kind: ClassMemberKind::Property({
            let mut built = PropertyDecl::new(parser.arena, prop_name);
            built.modifiers = *mods;
            built.type_hint = type_hint;
            built.default = default;
            built.attributes = member_attrs;
            built.empty_hook_list = had_hooks_block && hooks.is_empty();
            built.hooks = hooks;
            built.doc_comment = doc_comment;
            built
        }),
        span,
    });

    if had_hooks_block {
        // Property with hooks block — no comma separation or semicolon needed
    } else if parser.eat(TokenKind::Comma).is_some() {
        let mut prev_end = span.end;
        loop {
            if !parser.check(TokenKind::Variable) {
                parser.trailing_comma_error("variable");
                break;
            }
            let item_start = parser.start_span();
            let var_token = parser.advance();
            let pname = parser.variable_ident(var_token);

            let pdefault = if parser.eat(TokenKind::Equals).is_some() {
                let e = parser.in_const_expr(expr::parse_expr);
                expr::check_const_expr(parser, &e, false);
                if let (ClassMemberKind::Property(first), Some(name)) =
                    (&members[first_index].kind, pname.as_str())
                {
                    if let Some(ty) = &first.type_hint {
                        check_typed_default(parser, ty, &e, DefaultOwner::Property(name));
                    }
                }
                Some(e)
            } else {
                None
            };
            if let Some(default) = pdefault.as_ref().filter(|_| mods.is_readonly) {
                report_readonly_default(parser, &property_label(parser, &pname), default.span);
            }

            let phas_hooks_block = parser.check(TokenKind::LeftBrace);
            let phooks = if phas_hooks_block {
                parser.forbid(
                    ForbiddenRule::HooksOnPropertyList,
                    "cannot have hooks on comma-separated property",
                    parser.current_span(),
                );
                parse_property_hooks(parser, None, pname.as_str())
            } else {
                parser.alloc_vec()
            };
            // Each property of a group spans its own item; the first also the modifiers.
            let pspan = parser.span_from(item_start);
            let pdoc_comment = parser.take_doc_comment_from(item_start, prev_end);
            prev_end = pspan.end;
            // Every item of `public int $a, $b;` gets its own copy of the shared type and attributes.
            let ClassMemberKind::Property(first) = &members[first_index].kind else {
                unreachable!()
            };
            let ptype_hint = first
                .type_hint
                .as_ref()
                .map(|t| AstCopy.fold_type_hint(parser.arena, t));
            let pattributes = copy_attributes(parser, &first.attributes);
            members.push(ClassMember {
                kind: ClassMemberKind::Property({
                    let mut built = PropertyDecl::new(parser.arena, pname);
                    built.modifiers = *mods;
                    built.type_hint = ptype_hint;
                    built.default = pdefault;
                    built.attributes = pattributes;
                    built.empty_hook_list = phas_hooks_block && phooks.is_empty();
                    built.hooks = phooks;
                    built.doc_comment = pdoc_comment;
                    built
                }),
                span: pspan,
            });

            if parser.eat(TokenKind::Comma).is_none() {
                break;
            }
        }
        if !parser.check(TokenKind::RightBrace) {
            parser.expect_member_end();
        }
    } else {
        parser.expect_member_end();
    }
}

// =============================================================================
// Interface / Trait
// =============================================================================

pub(super) fn parse_interface<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    attributes: ArenaVec<'arena, Attribute<'arena, 'src>>,
) -> Stmt<'arena, 'src> {
    instrument::record_parse_class();

    let start = parser.start_span();
    parser.advance();
    let name_is_reserved_kw = parser.is_reserved_keyword_as_decl_name();
    let (name, name_span) = if let Some((text, span)) = parser.eat_identifier_or_keyword() {
        (Ident::new(text, span), span)
    } else {
        parser.error(ParseError::Expected {
            expected: "interface name".into(),
            found: parser.current_kind().description().into(),
            span: parser.current_span(),
        });
        (parser.missing_ident(), parser.current_span())
    };

    if let Some(text) = name.as_str() {
        if is_reserved_class_name(text, parser.version) {
            parser.forbid(
                ForbiddenRule::KeywordAsDeclarationName,
                reserved_decl_name_message(text, "interface"),
                name_span,
            );
        } else if name_is_reserved_kw {
            parser.forbid(
                ForbiddenRule::KeywordAsDeclarationName,
                format!("cannot use '{}' as interface name", text),
                name_span,
            );
        }
    }

    let extends = if parser.eat(TokenKind::Extends).is_some() {
        let names = parse_name_list(parser);
        for n in names.iter() {
            validate_class_ref(parser, n, "interface");
        }
        names
    } else {
        parser.alloc_vec()
    };

    // Capture docblock before parsing body (members must not steal it)
    let doc_comment = parser.take_doc_comment(start);

    let brace_start = parser.start_span();
    let open = parser.expect(TokenKind::LeftBrace);
    parser.check_class_nesting(name.span);
    let scope = parser.class_scope_for(name.as_str(), None, false);
    parser.check_attributes(
        &attributes,
        &AttrSite::class(ClassKind::Interface, &scope.name),
    );
    let interface_name = scope.name.clone();
    let members = parse_class_members(parser, true, false, scope);
    if extends.is_empty() {
        check_override_without_parent(parser, &interface_name, &members);
    }
    parser.expect_body_close(open);
    let end = parser.previous_end();

    Stmt {
        kind: StmtKind::Interface(parser.alloc({
            let mut built = InterfaceDecl::new(
                parser.arena,
                name,
                ClassBody {
                    members,
                    span: parser.span_from(brace_start),
                },
            );
            built.extends = extends;
            built.attributes = attributes;
            built.doc_comment = doc_comment;
            built
        })),
        span: Span::new(start, end),
        doc_comment: None,
    }
}

pub(super) fn parse_trait<'arena, 'src>(
    parser: &'_ mut Parser<'arena, 'src>,
    attributes: ArenaVec<'arena, Attribute<'arena, 'src>>,
) -> Stmt<'arena, 'src> {
    instrument::record_parse_class();

    let start = parser.start_span();
    parser.advance();
    let name_is_reserved_kw = parser.is_reserved_keyword_as_decl_name();
    let name = if let Some((text, span)) = parser.eat_identifier_or_keyword() {
        if is_reserved_class_name(text, parser.version) {
            parser.forbid(
                ForbiddenRule::KeywordAsDeclarationName,
                reserved_decl_name_message(text, "trait"),
                span,
            );
        } else if name_is_reserved_kw {
            parser.forbid(
                ForbiddenRule::KeywordAsDeclarationName,
                format!("cannot use '{}' as trait name", text),
                span,
            );
        }
        Ident::new(text, span)
    } else {
        parser.error(ParseError::Expected {
            expected: "trait name".into(),
            found: parser.current_kind().description().into(),
            span: parser.current_span(),
        });
        parser.missing_ident()
    };

    // Capture docblock before parsing body (members must not steal it)
    let doc_comment = parser.take_doc_comment(start);

    let brace_start = parser.start_span();
    let open = parser.expect(TokenKind::LeftBrace);
    parser.check_class_nesting(name.span);
    let scope = parser.class_scope_for(name.as_str(), None, true);
    parser.check_attributes(&attributes, &AttrSite::class(ClassKind::Trait, &scope.name));
    let members = parse_class_members(parser, false, true, scope);
    parser.expect_body_close(open);
    let end = parser.previous_end();

    Stmt {
        kind: StmtKind::Trait(parser.alloc({
            let mut built = TraitDecl::new(
                parser.arena,
                name,
                ClassBody {
                    members,
                    span: parser.span_from(brace_start),
                },
            );
            built.attributes = attributes;
            built.doc_comment = doc_comment;
            built
        })),
        span: Span::new(start, end),
        doc_comment: None,
    }
}
