//! Why a catalog or a conversion is refused.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

/// Why a catalog text is no catalog or a conversion cannot be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CatalogProblem {
    /// The catalog text is not what the catalog format says (a field missing, a value that is no amount or unit code, a unit twice).
    Catalog,
    /// A unit code the catalog does not know.
    UnknownUnit,
    /// The two units are of different dimensions (`KGM` and `LTR`).
    WrongDimension,
    /// The numbers do not fit the exact computation or the amount.
    Overflow,
}

impl CatalogProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Catalog => "units-catalog",
            Self::UnknownUnit => "units-unknown-unit",
            Self::WrongDimension => "units-wrong-dimension",
            Self::Overflow => "units-overflow",
        }
    }
}

impl fmt::Display for CatalogProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for CatalogProblem {}
