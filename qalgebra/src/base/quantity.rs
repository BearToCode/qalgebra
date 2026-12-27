//! The base [`Quantity`] struct, together with its corresponding [`Unit`] it is
//! written is.

use std::marker::PhantomData;

/// A floating point number.
#[cfg(not(feature = "f32"))]
pub type Scalar = f64;

/// A floating point number.
#[cfg(feature = "f32")]
pub type Scalar = f32;

pub struct Quantity<D = (), K = ()> {
    /// The value in the base units.
    pub value: Scalar,
    /// The dimension and kind of the quantity.
    dimension: PhantomData<(D, K)>,
}

/// A unit of a quantity, which values of it are written in.
pub trait Unit {
    /// The quantity it measures.
    type Quantity;
    /// The base units of the SI in one of it, once [`CONSTANT`](Self::CONSTANT) is added.
    const COEFFICIENT: Scalar;
    /// The base offset of the reference value, as in Celsius.
    const CONSTANT: Scalar;
    /// The abbreviation of the unit.
    const ABBREVIATION: &'static str;
    /// The full singular name.
    const SINGULAR: &'static str;
    /// The full plural name.
    const PLURAL: &'static str;
}
