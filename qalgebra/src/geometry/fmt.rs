use std::fmt;

use nalgebra::SMatrix;

use crate::{
    geometry::{
        axis::marker::{Free, Inverse, Same},
        matrix::QMatrix,
    },
    scalar::{
        Scalar,
        fmt::{BaseUnit, HasUnit},
    },
};

/// An axis of a matrix whose quantities are of known units: the unit of an entry is the one of
/// its row over the one of its column.
pub trait AxisUnits {
    /// The unit of the quantity at `index`.
    fn unit(index: usize) -> BaseUnit;
}

impl<Q: HasUnit> AxisUnits for Same<Q> {
    fn unit(_: usize) -> BaseUnit {
        Q::UNIT
    }
}

impl<A: AxisUnits> AxisUnits for Inverse<A> {
    fn unit(index: usize) -> BaseUnit {
        BaseUnit::default().over(A::unit(index))
    }
}

impl AxisUnits for Free {
    fn unit(_: usize) -> BaseUnit {
        BaseUnit::default()
    }
}

/// Gives the units of the tuples of quantities.
macro_rules! tuple_units {
    ($n:literal: $($q:ident $value:ident $i:literal),+) => {
        impl<$($q: HasUnit),+> AxisUnits for ($($q,)+) {
            fn unit(index: usize) -> BaseUnit {
                [$($q::UNIT),+][index]
            }
        }
    };
}

for_each_tuple!(tuple_units);

/// A table of the entries, each with its unit in the base units of the SI, as a [`Quantity`] is
/// written. A precision applies to each entry, as in `{:.3}`.
impl<Rows: AxisUnits, Cols: AxisUnits, const R: usize, const C: usize> fmt::Display
    for QMatrix<Rows, Cols, R, C>
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_table(f, &self.0, |i, j| {
            match Rows::unit(i).over(Cols::unit(j)).to_string() {
                unit if unit.is_empty() => unit,
                unit => format!(" {unit}"),
            }
        })
    }
}

/// The same table as `Display`, but without the units, so that it asks nothing of the axes, and
/// generic types with a matrix can derive `Debug`.
impl<Rows, Cols, const R: usize, const C: usize> fmt::Debug for QMatrix<Rows, Cols, R, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_table(f, &self.0, |_, _| String::new())
    }
}

/// Writes the `values` as a table, each followed by what `unit` gives for its row and column.
fn write_table<const R: usize, const C: usize>(
    f: &mut fmt::Formatter<'_>,
    values: &SMatrix<Scalar, R, C>,
    unit: impl Fn(usize, usize) -> String,
) -> fmt::Result {
    // As `Debug` writes them, with an exponent if they are very large or small
    let values = values.map(|value| match f.precision() {
        Some(precision) => format!("{value:.precision$?}"),
        None => format!("{value:?}"),
    });
    let units = SMatrix::<String, R, C>::from_fn(unit);
    let widths = |cells: &SMatrix<String, R, C>| -> [usize; C] {
        std::array::from_fn(|j| {
            let column = cells.column(j);
            let widths = column.iter().map(|cell| cell.chars().count());
            widths.max().unwrap_or(0)
        })
    };
    let (value_widths, unit_widths) = (widths(&values), widths(&units));

    for i in 0..R {
        if i > 0 {
            writeln!(f)?;
        }
        f.write_str("[ ")?;
        for j in 0..C {
            let (value, unit) = (&values[(i, j)], &units[(i, j)]);
            let (value_width, unit_width) = (value_widths[j], unit_widths[j]);
            let gap = if j == 0 { "" } else { "  " };
            write!(f, "{gap}{value:>value_width$}{unit:<unit_width$}")?;
        }
        f.write_str(" ]")?;
    }
    Ok(())
}
