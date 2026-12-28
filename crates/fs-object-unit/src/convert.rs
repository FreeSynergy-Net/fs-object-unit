//! Conversion, comparison and sum of amounts in units, over the catalog.
//!
//! Pattern: Strategy-free exact arithmetic - every number is a fraction of integers, the base value of an amount in a unit is
//! `amount * factor + offset`, and only the result is turned into an amount (the fewest exact digits, or rounded half to even at
//! the places the caller names). The unit is asked; the quantity (`fs-object-quantity`) pairs an amount with its unit and asks.

use std::cmp::Ordering;

use fs_object_amount::Amount;

use crate::rational::Fraction;
use crate::{Catalog, CatalogProblem, Unit, UnitRef};

/// The most digits after the point a rounded result keeps.
pub const PLACES_MAX: u8 = 12;

impl Catalog {
    fn found(&self, code: &UnitRef) -> Result<&Unit, CatalogProblem> {
        self.unit(code).ok_or(CatalogProblem::UnknownUnit)
    }

    /// The exact base value of an amount in a unit.
    fn base(&self, amount: Amount, code: &UnitRef) -> Result<(Fraction, &Unit), CatalogProblem> {
        let unit = self.found(code)?;
        let amount = Fraction::of_amount(amount).ok_or(CatalogProblem::Overflow)?;
        let base = amount
            .mul(unit.factor)
            .and_then(|scaled| scaled.add(unit.offset))
            .ok_or(CatalogProblem::Overflow)?;
        Ok((base, unit))
    }

    fn in_unit(base: Fraction, unit: &Unit) -> Result<Fraction, CatalogProblem> {
        base.add(unit.offset.negated().ok_or(CatalogProblem::Overflow)?)
            .and_then(|shifted| shifted.div(unit.factor))
            .ok_or(CatalogProblem::Overflow)
    }

    fn same_dimension(a: &Unit, b: &Unit) -> Result<(), CatalogProblem> {
        if a.dimension == b.dimension {
            Ok(())
        } else {
            Err(CatalogProblem::WrongDimension)
        }
    }

    /// The amount in `from` written in `to`, another unit of its dimension: the exact result with the fewest digits, or rounded half to
    /// even at `places` (at most [`PLACES_MAX`]) when it does not end.
    ///
    /// # Errors
    /// `UnknownUnit`, `WrongDimension`, or `Overflow` when the numbers do not fit.
    pub fn convert(
        &self,
        amount: Amount,
        from: &UnitRef,
        to: &UnitRef,
        places: u8,
    ) -> Result<Amount, CatalogProblem> {
        let (base, from) = self.base(amount, from)?;
        let target = self.found(to)?;
        Self::same_dimension(from, target)?;
        Self::in_unit(base, target)?
            .to_amount(places.min(PLACES_MAX))
            .ok_or(CatalogProblem::Overflow)
    }

    /// The order of two amounts in units of one dimension, compared exactly.
    ///
    /// # Errors
    /// `UnknownUnit`, `WrongDimension` or `Overflow`.
    pub fn compare(
        &self,
        a: (Amount, &UnitRef),
        b: (Amount, &UnitRef),
    ) -> Result<Ordering, CatalogProblem> {
        let ((left, unit_a), (right, unit_b)) = (self.base(a.0, a.1)?, self.base(b.0, b.1)?);
        Self::same_dimension(unit_a, unit_b)?;
        left.cmp(right).ok_or(CatalogProblem::Overflow)
    }

    /// The sum of two amounts in units of one dimension, written in the unit of the first. A temperature is a point on a scale and two
    /// points are not added: a unit with an offset is refused with `WrongDimension`.
    ///
    /// # Errors
    /// `UnknownUnit`, `WrongDimension` or `Overflow`.
    pub fn sum(
        &self,
        a: (Amount, &UnitRef),
        b: (Amount, &UnitRef),
        places: u8,
    ) -> Result<Amount, CatalogProblem> {
        let (unit_a, unit_b) = (self.found(a.1)?, self.found(b.1)?);
        Self::same_dimension(unit_a, unit_b)?;
        if unit_a.offset != Fraction::ZERO || unit_b.offset != Fraction::ZERO {
            return Err(CatalogProblem::WrongDimension);
        }
        let total = Fraction::of_amount(a.0)
            .and_then(|left| {
                let right = Fraction::of_amount(b.0)?
                    .mul(unit_b.factor)?
                    .div(unit_a.factor)?;
                left.add(right)
            })
            .ok_or(CatalogProblem::Overflow)?;
        total
            .to_amount(places.min(PLACES_MAX))
            .ok_or(CatalogProblem::Overflow)
    }
}
