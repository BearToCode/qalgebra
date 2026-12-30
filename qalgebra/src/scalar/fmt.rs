//! Implementation of [`Debug`] for [`Q`].

use std::fmt::{self, Write};

use crate::{
    Q,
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
        let count = |sign: i32| self.0.iter().filter(|e| e.signum() == sign).count();
        match (count(1), count(-1)) {
            (_, 0) => self.write_factors(f, 1),
            (numerator, denominator) => {
                match numerator {
                    0 => f.write_str("1")?,
                    _ => self.write_factors(f, 1)?,
                }
                f.write_str(if denominator > 1 { "/(" } else { "/" })?;
                self.write_factors(f, -1)?;
                f.write_str(if denominator > 1 { ")" } else { "" })
            }
        }
    }
}

impl BaseUnit {
    /// Writes the product of the base units whose exponent has the given `sign`, without it.
    fn write_factors(&self, f: &mut fmt::Formatter<'_>, sign: i32) -> fmt::Result {
        let factors = (Self::SYMBOLS.iter().zip(self.0)).filter(|(_, e)| e.signum() == sign);
        for (i, (symbol, exponent)) in factors.enumerate() {
            if i > 0 {
                f.write_str("·")?;
            }
            f.write_str(symbol)?;
            if exponent.abs() != 1 {
                write_superscript(f, exponent.unsigned_abs())?;
            }
        }
        Ok(())
    }
}

fn write_superscript(f: &mut fmt::Formatter<'_>, n: u32) -> fmt::Result {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    if n >= 10 {
        write_superscript(f, n / 10)?;
    }
    f.write_char(DIGITS[(n % 10) as usize])
}

/// A quantity, or a plain number, of a known unit.
pub trait HasUnit {
    const UNIT: BaseUnit;
}

impl HasUnit for Scalar {
    const UNIT: BaseUnit = BaseUnit([0; 7]);
}

impl<D: Dimension, K> HasUnit for Q<D, K> {
    const UNIT: BaseUnit = BaseUnit::of::<D>();
}

/// The value and its unit in the base units of the SI, as `9.81 m/s²`.
impl<D: Dimension, K> fmt::Debug for Q<D, K> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.value.fmt(f)?;
        let unit = BaseUnit::of::<D>();
        if unit != BaseUnit::default() {
            write!(f, " {unit}")?;
        }
        Ok(())
    }
}
