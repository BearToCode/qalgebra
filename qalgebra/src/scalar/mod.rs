//! Implementation of quantities for scalar quantities.

#[macro_use]
pub mod quantity;

pub mod dimension;
pub mod fmt;
pub mod kind;
pub mod ops;
pub mod si;

/// A floating point number.
#[cfg(not(feature = "f32"))]
pub type Scalar = f64;

/// A floating point number.
#[cfg(feature = "f32")]
pub type Scalar = f32;

/// Creates a quantity, given a value and a unit.
///
/// Example:
/// ```
/// use qalgebra::{q, si::length::{Length, kilometer, meter}};
///
/// const RUNWAY: Length = q!(2.0 kilometer);
/// assert_eq!(RUNWAY, q!(2000.0 meter));
/// ```
#[macro_export]
macro_rules! q {
    ($value:literal $unit:ident) => {
        $crate::scalar::quantity::Quantity::new::<$unit>($value)
    };
}
