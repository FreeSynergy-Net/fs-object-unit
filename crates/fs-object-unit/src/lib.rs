//! Pattern: Value kind of the object contract + Registry as DATA - the unit as a kind of object (`UnitKind`) with its code [`UnitRef`]
//! (UN/ECE Recommendation 20 shape: `KGM`, `GRM`, `LTR`, `C62`), and the unit catalog as the data of this object.
//!
//! * [`Catalog`] reads the data (`Catalog::standard()` is the one shipped: code, English and German name, symbol, dimension, an exact factor and
//!   offset to the base unit of the dimension) and answers what a unit is and how it relates to others. A new unit is a new entry in the data.
//! * [`Catalog::convert`], [`Catalog::compare`] and [`Catalog::sum`] compute exactly over amounts in units (fractions of integers, never a float);
//!   a result that does not end is rounded half to even at the places the caller names.
//! * Refusals are [`UnitProblem`] (a text that is no code) and [`CatalogProblem`] (a catalog or a conversion).
//!
//! Not here: the amount (`fs-object-amount`), an amount in a unit (`fs-object-quantity`, which asks the catalog), durations (a span of
//! `fs-core-time`; a catalog with the dimension `time` is refused), money (its own value).

#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod catalog;
mod catalog_problem;
mod convert;
mod kind;
mod problem;
mod rational;
#[cfg(feature = "serde")]
mod serde_text;
mod unit_ref;

pub use catalog::{Catalog, Unit};
pub use catalog_problem::CatalogProblem;
pub use convert::PLACES_MAX;
pub use kind::UnitKind;
pub use problem::UnitProblem;
pub use unit_ref::{UNIT_REF_MAX, UNIT_REF_MIN, UnitRef};
