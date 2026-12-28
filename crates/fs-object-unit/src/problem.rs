//! Why a text is no unit code.
//!
//! Pattern: Value Object - a closed list of faults with a stable kebab word each.

use std::fmt;

/// Why a text is no unit code of UN/ECE Recommendation 20 (by shape).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum UnitProblem {
    /// Nothing typed.
    Empty,
    /// More than three characters.
    TooLong,
    /// A character other than `A-Z` and `0-9`.
    Character,
    /// Fewer than two characters.
    TooShort,
}

impl UnitProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Empty => "unit-empty",
            Self::TooLong => "unit-too-long",
            Self::Character => "unit-character",
            Self::TooShort => "unit-too-short",
        }
    }
}

impl fmt::Display for UnitProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for UnitProblem {}
