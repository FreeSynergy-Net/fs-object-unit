//! The exact fraction the conversions are computed in.
//!
//! Pattern: Value Object - a reduced fraction of two `i128` with a positive denominator; every operation is checked, so an
//! overflow is a refusal and never a wrong number.

use std::cmp::Ordering;

use fs_object_amount::Amount;

/// A fraction `numerator / denominator`, reduced, denominator above 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Fraction {
    numerator: i128,
    denominator: i128,
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

/// The most digits after the point an exact result may have.
const EXACT_SCALE_MAX: u8 = 12;

impl Fraction {
    pub(crate) const ZERO: Self = Self {
        numerator: 0,
        denominator: 1,
    };

    pub(crate) fn new(numerator: i128, denominator: i128) -> Option<Self> {
        // the most negative number has no positive twin: gcd (abs) and the sign flip would overflow, so it is a refusal
        if denominator == 0 || numerator == i128::MIN || denominator == i128::MIN {
            return None;
        }
        let sign = if denominator < 0 { -1 } else { 1 };
        let divisor = gcd(numerator, denominator).max(1);
        Some(Self {
            numerator: sign * numerator / divisor,
            denominator: sign * denominator / divisor,
        })
    }

    /// The amount as the fraction `mantissa / 10^scale`.
    pub(crate) fn of_amount(amount: Amount) -> Option<Self> {
        Self::new(
            i128::from(amount.mantissa()),
            10_i128.checked_pow(u32::from(amount.scale()))?,
        )
    }

    pub(crate) fn add(self, other: Self) -> Option<Self> {
        let denominator = self.denominator.checked_mul(other.denominator)?;
        let numerator = self
            .numerator
            .checked_mul(other.denominator)?
            .checked_add(other.numerator.checked_mul(self.denominator)?)?;
        Self::new(numerator, denominator)
    }

    pub(crate) fn negated(self) -> Option<Self> {
        Self::new(self.numerator.checked_neg()?, self.denominator)
    }

    pub(crate) fn mul(self, other: Self) -> Option<Self> {
        Self::new(
            self.numerator.checked_mul(other.numerator)?,
            self.denominator.checked_mul(other.denominator)?,
        )
    }

    pub(crate) fn div(self, other: Self) -> Option<Self> {
        Self::new(
            self.numerator.checked_mul(other.denominator)?,
            self.denominator.checked_mul(other.numerator)?,
        )
    }

    pub(crate) fn cmp(self, other: Self) -> Option<Ordering> {
        Some(
            self.numerator
                .checked_mul(other.denominator)?
                .cmp(&other.numerator.checked_mul(self.denominator)?),
        )
    }

    /// The fraction as an amount: the fewest digits after the point that are exact (up to 12 digits), otherwise rounded half to
    /// even at `places` digits. `None` when the digits do not fit an amount.
    pub(crate) fn to_amount(self, places: u8) -> Option<Amount> {
        let mut scale = 0_u8;
        let mut multiplied = self.numerator;
        loop {
            if multiplied % self.denominator == 0 {
                return Amount::from_parts(
                    i64::try_from(multiplied / self.denominator).ok()?,
                    scale,
                )
                .ok();
            }
            if scale == EXACT_SCALE_MAX {
                break;
            }
            scale += 1;
            multiplied = multiplied.checked_mul(10)?;
        }
        // No exact answer within the limit: round half to even at `places`.
        let mut scale = 0_u8;
        let mut multiplied = self.numerator;
        while scale < places {
            scale += 1;
            multiplied = multiplied.checked_mul(10)?;
        }
        let quotient = multiplied / self.denominator;
        let remainder = multiplied % self.denominator;
        let twice = remainder.abs().checked_mul(2)?;
        let step = if remainder < 0 { -1 } else { 1 };
        let rounded = match twice.cmp(&self.denominator) {
            Ordering::Greater => quotient + step,
            Ordering::Equal if quotient % 2 != 0 => quotient + step,
            _ => quotient,
        };
        Amount::from_parts(i64::try_from(rounded).ok()?, scale).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::Fraction;

    #[test]
    fn the_most_negative_number_is_refused_not_a_panic() {
        assert!(Fraction::new(i128::MIN, 1).is_none());
        assert!(Fraction::new(1, i128::MIN).is_none());
        assert!(Fraction::new(i128::MIN, -1).is_none());
        assert!(Fraction::new(1, 0).is_none());
        assert_eq!(Fraction::new(2, -4), Fraction::new(-1, 2));
    }
}
