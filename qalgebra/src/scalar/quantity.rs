//! The base [`Quantity`] struct, together with its corresponding [`Unit`] it is
//! written is.

use std::{marker::PhantomData, num::FpCategory};

use crate::{
    scalar::{
        Scalar,
        dimension::{DimInv, DimPow, DimRoot, E},
        kind::AngleKind,
    },
    si::angle::Angle,
};

/// A value of the [dimension](super::dimension) `D` and of the [kind](super::kind) `K`,
/// stored in the base units of the SI. Its quantities have names, such as
/// [`Length`](crate::si::length::Length) for `Quantity<m>`, and are written in their units
/// with [`q!`](crate::q):
///
/// ```
/// use qalgebra::{q, si::length::{Length, kilometer, meter}};
///
/// const RUNWAY: Length = q!(2.0 kilometer);
/// assert_eq!(RUNWAY, q!(2000.0 meter));
/// ```
#[repr(transparent)]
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

/// Generic trait for quantities which can be built from the SI base scalar value.
pub trait FromBase {
    fn from_base(si: Scalar) -> Self;
}
/// Generic trait for quantities that can provide the SI base scalar value.
pub trait ToBase {
    fn to_base(self) -> Scalar;
}

impl<D, K> FromBase for Quantity<D, K> {
    fn from_base(si: Scalar) -> Self {
        Self::from_base(si)
    }
}

impl<D, K> ToBase for Quantity<D, K> {
    fn to_base(self) -> Scalar {
        self.value
    }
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
impl Angle {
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

impl<D, K> Clone for Quantity<D, K> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<D, K> Copy for Quantity<D, K> {}

impl<D, K> Default for Quantity<D, K> {
    #[inline]
    fn default() -> Self {
        Self::ZERO
    }
}

/// Defines a quantity in a module of its own, with its units: each with its coefficient, and its
/// constant if it has one, then its abbreviation, its singular and its plural.
macro_rules! quantity {
    (
        $(#[$doc:meta])*
        $module:ident: $name:ident = $type:ty;
        $(
            $unit:ident: $coefficient:expr $(, $constant:expr)?;
            $abbreviation:literal, $singular:literal, $plural:literal;
        )+
    ) => {
        $(#[$doc])*
        pub mod $module {
            #[allow(unused_imports)]
            use super::*;
            use super::super::Scalar;

            $(#[$doc])*
            pub type $name = $type;

            $(
                #[doc = concat!("The ", $singular, ", ", $abbreviation, ".")]
                // With no derives, which thousands of units would take long to compile
                #[allow(non_camel_case_types)]
                pub struct $unit;

                impl Unit for $unit {
                    type Quantity = $name;
                    const COEFFICIENT: Scalar = $coefficient;
                    const CONSTANT: Scalar = quantity!(@constant $($constant)?);
                    const ABBREVIATION: &'static str = $abbreviation;
                    const SINGULAR: &'static str = $singular;
                    const PLURAL: &'static str = $plural;
                }
            )+
        }
    };
    (@constant) => { 0.0 };
    (@constant $constant:expr) => { $constant };
}

/// The factor of a prefix of a unit.
#[rustfmt::skip]
macro_rules! prefix {
    (yotta) => { 1.0_E24 };
    (zetta) => { 1.0_E21 };
    (exa) => { 1.0_E18 };
    (peta) => { 1.0_E15 };
    (tera) => { 1.0_E12 };
    (giga) => { 1.0_E9 };
    (mega) => { 1.0_E6 };
    (kilo) => { 1.0_E3 };
    (hecto) => { 1.0_E2 };
    (deca) => { 1.0_E1 };
    (none) => { 1.0_E0 };
    (deci) => { 1.0_E-1 };
    (centi) => { 1.0_E-2 };
    (milli) => { 1.0_E-3 };
    (micro) => { 1.0_E-6 };
    (nano) => { 1.0_E-9 };
    (pico) => { 1.0_E-12 };
    (femto) => { 1.0_E-15 };
    (atto) => { 1.0_E-18 };
    (zepto) => { 1.0_E-21 };
    (yocto) => { 1.0_E-24 };
    (yobi) => { 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 };
    (zebi) => { 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 };
    (exbi) => { 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 };
    (pebi) => { 1024.0 * 1024.0 * 1024.0 * 1024.0 * 1024.0 };
    (tebi) => { 1024.0 * 1024.0 * 1024.0 * 1024.0 };
    (gibi) => { 1024.0 * 1024.0 * 1024.0 };
    (mebi) => { 1024.0 * 1024.0 };
    (kibi) => { 1024.0 };
}
