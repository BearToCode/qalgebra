//! The base [`Quantity`] struct, together with its corresponding [`Unit`] it is
//! written is.

use std::{marker::PhantomData, num::FpCategory};

use crate::base::{
    dimension::{DimInv, DimPow, DimRoot, E},
    kind::AngleKind,
};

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

impl<D, K> Quantity<D, K> {
    pub const ZERO: Self = Self::from_base(0.0);

    /// The quantity of `value` in the base units of the SI.
    #[inline]
    pub const fn from_base(value: Scalar) -> Self {
        Self {
            value,
            dimension: PhantomData,
        }
    }

    /// The quantity of `value` in the unit `U`.
    #[inline]
    pub const fn new<U: Unit<Quantity = Self>>(value: Scalar) -> Self {
        Self::from_base((value + U::CONSTANT) * U::COEFFICIENT)
    }

    /// The value in the unit `U`.
    #[inline]
    pub const fn get<U: Unit<Quantity = Self>>(self) -> Scalar {
        self.value / U::COEFFICIENT - U::CONSTANT
    }

    #[inline]
    pub fn abs(self) -> Self {
        Self::from_base(self.value.abs())
    }

    /// The sign, of the same quantity: 1 for a positive one, -1 for a negative one.
    #[inline]
    pub fn signum(self) -> Self {
        Self::from_base(self.value.signum())
    }

    #[inline]
    pub fn is_sign_positive(self) -> bool {
        self.value.is_sign_positive()
    }

    #[inline]
    pub fn is_sign_negative(self) -> bool {
        self.value.is_sign_negative()
    }

    #[inline]
    pub fn is_nan(self) -> bool {
        self.value.is_nan()
    }

    #[inline]
    pub fn is_infinite(self) -> bool {
        self.value.is_infinite()
    }

    #[inline]
    pub fn is_finite(self) -> bool {
        self.value.is_finite()
    }

    #[inline]
    pub fn is_normal(self) -> bool {
        self.value.is_normal()
    }

    #[inline]
    pub fn classify(self) -> FpCategory {
        self.value.classify()
    }

    #[inline]
    pub fn min(self, other: Self) -> Self {
        Self::from_base(self.value.min(other.value))
    }

    #[inline]
    pub fn max(self, other: Self) -> Self {
        Self::from_base(self.value.max(other.value))
    }

    #[inline]
    pub fn clamp(self, min: Self, max: Self) -> Self {
        Self::from_base(self.value.clamp(min.value, max.value))
    }

    /// The length of the hypotenuse of the right triangle of sides `self` and `other`.
    #[inline]
    pub fn hypot(self, other: Self) -> Self {
        Self::from_base(self.value.hypot(other.value))
    }

    /// The four quadrant arctangent of `self`, as `y`, and `other`, as `x`.
    #[inline]
    pub fn atan2(self, other: Self) -> Quantity<(), AngleKind> {
        Quantity::from_base(self.value.atan2(other.value))
    }

    /// The reciprocal, of the reciprocal dimension.
    #[inline]
    pub fn recip(self) -> Quantity<D::Out>
    where
        D: DimInv,
    {
        Quantity::from_base(self.value.recip())
    }

    /// The power `N`, of the dimension to the power `N`, as `powi::<2>` of a length is an area.
    #[inline]
    pub fn powi<const N: i8>(self) -> Quantity<<D as DimPow<E<N>>>::Out>
    where
        D: DimPow<E<N>>,
    {
        Quantity::from_base(self.value.powi(N as i32))
    }

    /// The square root, of half the dimension: that of an area is a length. Only quantities
    /// whose dimension has even exponents have one.
    #[inline]
    pub fn sqrt(self) -> Quantity<<D as DimRoot<E<2>>>::Out>
    where
        D: DimRoot<E<2>>,
    {
        Quantity::from_base(self.value.sqrt())
    }

    /// The cube root, of a third of the dimension.
    #[inline]
    pub fn cbrt(self) -> Quantity<<D as DimRoot<E<3>>>::Out>
    where
        D: DimRoot<E<3>>,
    {
        Quantity::from_base(self.value.cbrt())
    }
}

/// Angles, whose trigonometric functions are ratios.
impl Quantity<(), AngleKind> {
    pub const HALF_TURN: Self = Self::from_base(std::f64::consts::PI as Scalar);
    pub const FULL_TURN: Self = Self::from_base(2.0 * std::f64::consts::PI as Scalar);

    #[inline]
    pub fn sin(self) -> Quantity {
        Quantity::from_base(self.value.sin())
    }

    #[inline]
    pub fn cos(self) -> Quantity {
        Quantity::from_base(self.value.cos())
    }

    #[inline]
    pub fn tan(self) -> Quantity {
        Quantity::from_base(self.value.tan())
    }

    #[inline]
    pub fn sin_cos(self) -> (Quantity, Quantity) {
        let (sin, cos) = self.value.sin_cos();
        (Quantity::from_base(sin), Quantity::from_base(cos))
    }

    #[inline]
    pub fn sinh(self) -> Quantity {
        Quantity::from_base(self.value.sinh())
    }

    #[inline]
    pub fn cosh(self) -> Quantity {
        Quantity::from_base(self.value.cosh())
    }

    #[inline]
    pub fn tanh(self) -> Quantity {
        Quantity::from_base(self.value.tanh())
    }
}
