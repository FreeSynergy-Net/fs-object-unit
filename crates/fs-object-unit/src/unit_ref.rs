//! `UnitRef`: the code of a unit of measure, in the shape of UN/ECE Recommendation 20 (`KGM`, `GRM`, `LTR`, `C62`).
//!
//! Pattern: Value Object - the shape is checked here; whether a code is a unit of the catalog is the catalog's answer (the
//! converter crate), never this type's. There is one spelling: the Rec 20 code in upper case.

use std::fmt;
use std::str::FromStr;

use crate::UnitProblem;

/// The fewest characters of a unit code.
pub const UNIT_REF_MIN: usize = 2;
/// The most characters of a unit code.
pub const UNIT_REF_MAX: usize = 3;

/// A unit code of UN/ECE Recommendation 20, shape only: two or three characters, upper-case letters and digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitRef(String);

impl UnitRef {
    /// The unit written as `text`.
    ///
    /// # Errors
    /// `Empty` for no text, `TooLong` for more than [`UNIT_REF_MAX`] characters, `Character` for a character other than
    /// `A-Z` and `0-9`, `TooShort` for fewer than [`UNIT_REF_MIN`] characters.
    pub fn parse(text: &str) -> Result<Self, UnitProblem> {
        if text.is_empty() {
            return Err(UnitProblem::Empty);
        }
        if text.len() > UNIT_REF_MAX {
            return Err(UnitProblem::TooLong);
        }
        if !text
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            return Err(UnitProblem::Character);
        }
        if text.len() < UNIT_REF_MIN {
            return Err(UnitProblem::TooShort);
        }
        Ok(Self(text.to_owned()))
    }

    /// The code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for UnitRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for UnitRef {
    type Err = UnitProblem;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text)
    }
}
