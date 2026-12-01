use std::fmt;

/// The PHP language version that code is parsed or printed for.
///
/// When set in `php_rs_parser::ParseOptions`, the parser reports syntax that
/// requires a higher version.  The AST is still produced (the parser recovers),
/// so callers can always inspect what was parsed.
///
/// Ordering is meaningful: `Php82 > Php81`, etc.
///
/// Defaults to [`PhpVersion::Php86`], the latest supported version.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum PhpVersion {
    /// PHP 7.4 — arrow functions, typed properties, spread in array expressions, numeric literal separator.
    Php74,
    /// PHP 8.0 — match, named arguments, constructor promotion, union types, nullsafe `?->`, throw expression, `mixed`/`false`/`null` types.
    Php80,
    /// PHP 8.1 — enums, `readonly` properties/parameters, intersection types, first-class callables, `never` type.
    Php81,
    /// PHP 8.2 — `readonly class` (also `abstract readonly class`), DNF types, `true` type.
    Php82,
    /// PHP 8.3 — typed class/enum constants.
    Php83,
    /// PHP 8.4 — property hooks, asymmetric visibility.
    Php84,
    /// PHP 8.5 — pipe operator (`|>`), `clone` with property overrides, `final` promoted properties,
    ///           asymmetric visibility on static properties.
    Php85,
    /// PHP 8.6 — partial function application (`?`/`...` call-argument placeholders),
    ///           readonly property defaults, `#[\Override]` on class constants.
    #[default]
    Php86,
}

impl fmt::Display for PhpVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PhpVersion::Php74 => write!(f, "7.4"),
            PhpVersion::Php80 => write!(f, "8.0"),
            PhpVersion::Php81 => write!(f, "8.1"),
            PhpVersion::Php82 => write!(f, "8.2"),
            PhpVersion::Php83 => write!(f, "8.3"),
            PhpVersion::Php84 => write!(f, "8.4"),
            PhpVersion::Php85 => write!(f, "8.5"),
            PhpVersion::Php86 => write!(f, "8.6"),
        }
    }
}
