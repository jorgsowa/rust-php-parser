use php_ast::*;

use super::folded_value;
use crate::parser::Parser;
use crate::seen_names::CaseInsensitive;
use crate::version::PhpVersion;

/// Functions PHP 8.6 calls without a frame, with the argument counts it does so for.
const FRAMELESS_86: &[(&str, &[usize])] = &[
    ("clamp", &[3]),
    ("class_exists", &[1, 2]),
    ("dechex", &[1]),
    ("dirname", &[1, 2]),
    ("implode", &[1, 2]),
    ("in_array", &[2, 3]),
    ("is_numeric", &[1]),
    ("ltrim", &[1, 2]),
    ("max", &[2]),
    ("min", &[2]),
    ("preg_match", &[2]),
    ("preg_replace", &[3]),
    ("property_exists", &[2]),
    ("rtrim", &[1, 2]),
    ("str_contains", &[2]),
    ("str_ends_with", &[2]),
    ("str_replace", &[3]),
    ("str_starts_with", &[2]),
    ("strpos", &[2, 3]),
    ("strstr", &[2, 3]),
    ("strtolower", &[1]),
    ("strtoupper", &[1]),
    ("strtr", &[2, 3]),
    ("substr", &[2, 3]),
    ("trim", &[1, 2]),
];

/// Functions in [`FRAMELESS_86`] that PHP 8.4 and 8.5 still call with a frame.
const FRAMELESS_FROM_86: &[&str] = &[
    "clamp",
    "ltrim",
    "rtrim",
    "str_ends_with",
    "strtolower",
    "strtoupper",
];

/// Lowercase global function name of `call`, if it passes only positional arguments.
fn global_builtin_name(parser: &Parser<'_, '_>, call: &FunctionCallExpr<'_, '_>) -> Option<String> {
    let ExprKind::Name(name) = &call.name.kind else {
        return None;
    };
    let word = match (name.kind(), name.parts_slice()) {
        (NameKind::FullyQualified, [word]) => *word,
        (NameKind::Unqualified, [word]) => {
            match parser.function_imports.get(&CaseInsensitive(word)) {
                // An import of a namespaced function names no built-in.
                Some([target]) => *target,
                Some(_) => return None,
                None if parser.namespace.is_none() => *word,
                None => return None,
            }
        }
        _ => return None,
    };
    // An import of a namespaced function names no built-in.
    if word.contains('\\')
        || call
            .args
            .iter()
            .any(|arg| arg.name.is_some() || !matches!(arg.kind, ArgKind::Value(_)))
    {
        return None;
    }
    Some(word.to_ascii_lowercase())
}

/// True if PHP calls `call` without a frame, which it does from PHP 8.4.
pub(super) fn is_frameless_call(parser: &Parser<'_, '_>, call: &FunctionCallExpr<'_, '_>) -> bool {
    if parser.version < PhpVersion::Php84 {
        return false;
    }
    let Some(lower) = global_builtin_name(parser, call) else {
        return false;
    };
    let args = call.args.len();
    FRAMELESS_86
        .iter()
        .any(|(name, counts)| *name == lower && counts.contains(&args))
        && (parser.version >= PhpVersion::Php86 || !FRAMELESS_FROM_86.contains(&lower.as_str()))
}

/// True if PHP compiles `call` to an instruction whose result it cannot write to, which it
/// does for some internal functions called by their global name.
pub(super) fn is_special_builtin_call(
    parser: &Parser<'_, '_>,
    call: &FunctionCallExpr<'_, '_>,
) -> bool {
    let Some(lower) = global_builtin_name(parser, call) else {
        return false;
    };
    let version = parser.version;
    let args = call.args.len();
    if version >= PhpVersion::Php86 && is_frameless_call(parser, call) {
        return true;
    }
    match lower.as_str() {
        "strlen" | "is_null" | "is_bool" | "is_int" | "is_float" | "is_string" | "is_array"
        | "is_object" | "is_resource" | "boolval" | "intval" | "floatval" | "strval"
        | "gettype" | "get_class" | "count" | "sizeof" => args == 1,
        "is_scalar" => args == 1 && version >= PhpVersion::Php80,
        // PHP 8.6 compiles these aliases as ordinary calls.
        "doubleval" | "is_double" | "is_integer" | "is_long" => {
            args == 1 && version < PhpVersion::Php86
        }
        "array_key_exists" => args == 2,
        "func_num_args" | "func_get_args" => args == 0 && parser.function_depth > 0,
        "defined" => {
            args == 1
                && match call.args[0].value().map(|value| &value.kind) {
                    Some(ExprKind::String(s)) => {
                        !s.as_bytes().iter().any(|b| matches!(b, b'\\' | b':'))
                    }
                    Some(ExprKind::Int(_) | ExprKind::Float(_)) => true,
                    _ => false,
                }
        }
        "sprintf" => version >= PhpVersion::Php84 && compiled_format(parser, call),
        "printf" => version >= PhpVersion::Php86 && compiled_format(parser, call),
        _ => false,
    }
}

/// A format PHP formats at compile time: a constant string under 256 bytes whose only
/// conversions are `%s`, `%d` and `%%`, with one argument per conversion.
fn compiled_format(parser: &Parser<'_, '_>, call: &FunctionCallExpr<'_, '_>) -> bool {
    let Some(first) = call.args.first().and_then(Arg::value) else {
        return false;
    };
    let Some(format) = folded_value::folded_string(parser, first) else {
        return false;
    };
    if format.len() >= 256 {
        return false;
    }
    let mut placeholders = 0;
    let mut bytes = format.iter();
    while let Some(&b) = bytes.next() {
        if b != b'%' {
            continue;
        }
        match bytes.next() {
            Some(b's' | b'd') => placeholders += 1,
            Some(b'%') => {}
            _ => return false,
        }
    }
    placeholders == call.args.len() - 1
}
