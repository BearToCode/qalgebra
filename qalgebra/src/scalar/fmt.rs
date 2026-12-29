//! Implementation of [`Debug`] for [`Quantity`].

use std::fmt;

use crate::{
    Quantity,
    scalar::{Scalar, dimension::Dimension},
};

/// A unit of the SI, as the exponents of its base units, in the order of [`BaseUnit::SYMBOLS`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BaseUnit(pub [i32; 7]);

impl BaseUnit {
    pub const SYMBOLS: [&str; 7] = ["kg", "m", "s", "A", "K", "mol", "cd"];

    /// The unit of the quantities of the dimension `D`.
    pub const fn of<D: Dimension>() -> Self {
        // The dimensions start from the meter
        let [l, m, t, i, th, n, j] = D::EXPONENTS;
        Self([
            m as i32, l as i32, t as i32, i as i32, th as i32, n as i32, j as i32,
        ])
    }

    /// The unit of the quotient of a quantity of this unit by one of `other`.
    pub fn over(self, other: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] - other.0[i]))
    }
}

/// The base units with a positive exponent, then those with a negative one, as `kg·m/s²` or
/// `1/(m·s)`, and nothing for a plain number.
impl fmt::Display for BaseUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let factors = |sign: i32| -> Vec<String> {
            (BaseUnit::SYMBOLS.iter().zip(self.0))
                .filter(|(_, exponent)| exponent.signum() == sign)
                .map(|(symbol, exponent)| match exponent.abs() {
                    1 => symbol.to_string(),
                    n => format!("{symbol}{}", superscript(n)),
                })
                .collect()
        };
        let (numerator, denominator) = (factors(1).join("·"), factors(-1));
        let numerator = if numerator.is_empty() && !denominator.is_empty() {
            "1"
        } else {
            &numerator
        };
        match denominator.len() {
            0 => write!(f, "{numerator}"),
            1 => write!(f, "{numerator}/{}", denominator[0]),
            _ => write!(f, "{numerator}/({})", denominator.join("·")),
        }
    }
}

fn superscript(n: i32) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    (n.to_string().chars())
        .map(|digit| DIGITS[digit.to_digit(10).unwrap() as usize])
        .collect()
}

/// A quantity, or a plain number, of a known unit.
pub trait HasUnit {
    const UNIT: BaseUnit;
}

impl HasUnit for Scalar {
    const UNIT: BaseUnit = BaseUnit([0; 7]);
}

impl<D: Dimension, K> HasUnit for Quantity<D, K> {
    const UNIT: BaseUnit = BaseUnit::of::<D>();
}

/// The value and its unit in the base units of the SI, as `9.81 m/s²`.
impl<D: Dimension, K> fmt::Debug for Quantity<D, K> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)?;
        let unit = BaseUnit::of::<D>().to_string();
        if !unit.is_empty() {
            write!(f, " {unit}")?;
        }
        Ok(())
    }
}
