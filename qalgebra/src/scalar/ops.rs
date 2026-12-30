//! Operators implementation for [`Q`]

use std::{
    cmp::Ordering,
    iter::Sum,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign},
};

use crate::{
    scalar::{
        Scalar,
        dimension::{DimInv, DimMul},
        kind::{KindAdd, TemperatureKind},
        quantity::Q,
    },
    si::ratio::Ratio,
};

// Comparisons
impl<D, K> PartialEq for Q<D, K> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

impl<D, K> PartialOrd for Q<D, K> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

// Additions
impl<D, K: KindAdd> Add for Q<D, K> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_base(self.value + rhs.value)
    }
}

impl<D, K: KindAdd> Sub for Q<D, K> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_base(self.value - rhs.value)
    }
}

impl<D, K: KindAdd> Neg for Q<D, K> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::from_base(-self.value)
    }
}

impl<D, K: KindAdd> AddAssign for Q<D, K> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.value += rhs.value;
    }
}

impl<D, K: KindAdd> SubAssign for Q<D, K> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.value -= rhs.value;
    }
}

/// A thermodynamic temperature changes by a temperature interval, of no kind.
impl<D> Add<Q<D>> for Q<D, TemperatureKind> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Q<D>) -> Self {
        Self::from_base(self.value + rhs.value)
    }
}

impl<D> Sub<Q<D>> for Q<D, TemperatureKind> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Q<D>) -> Self {
        Self::from_base(self.value - rhs.value)
    }
}

/// Two thermodynamic temperatures differ by a temperature interval, of no kind.
impl<D> Sub for Q<D, TemperatureKind> {
    type Output = Q<D>;
    #[inline]
    fn sub(self, rhs: Self) -> Q<D> {
        Q::from_base(self.value - rhs.value)
    }
}

impl<D> AddAssign<Q<D>> for Q<D, TemperatureKind> {
    #[inline]
    fn add_assign(&mut self, rhs: Q<D>) {
        self.value += rhs.value;
    }
}

impl<D> SubAssign<Q<D>> for Q<D, TemperatureKind> {
    #[inline]
    fn sub_assign(&mut self, rhs: Q<D>) {
        self.value -= rhs.value;
    }
}

// Multiplication and division
impl<Dl: DimMul<Dr>, Dr, Kl, Kr> Mul<Q<Dr, Kr>> for Q<Dl, Kl> {
    type Output = Q<Dl::Out>;
    #[inline]
    fn mul(self, rhs: Q<Dr, Kr>) -> Self::Output {
        Q::from_base(self.value * rhs.value)
    }
}

impl<Dl: DimMul<Dr::Out>, Dr: DimInv, Kl, Kr> Div<Q<Dr, Kr>> for Q<Dl, Kl> {
    type Output = Q<Dl::Out>;
    #[inline]
    fn div(self, rhs: Q<Dr, Kr>) -> Self::Output {
        Q::from_base(self.value / rhs.value)
    }
}

impl<D, K> Mul<Scalar> for Q<D, K> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Scalar) -> Self {
        Self::from_base(self.value * rhs)
    }
}

impl<D, K> Mul<Q<D, K>> for Scalar {
    type Output = Q<D, K>;
    #[inline]
    fn mul(self, rhs: Q<D, K>) -> Self::Output {
        Q::from_base(self * rhs.value)
    }
}

impl<D, K> Div<Scalar> for Q<D, K> {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Scalar) -> Self {
        Self::from_base(self.value / rhs)
    }
}

impl<D: DimInv, K> Div<Q<D, K>> for Scalar {
    type Output = Q<D::Out>;
    #[inline]
    fn div(self, rhs: Q<D, K>) -> Self::Output {
        Q::from_base(self / rhs.value)
    }
}

impl<D, K> MulAssign<Scalar> for Q<D, K> {
    #[inline]
    fn mul_assign(&mut self, rhs: Scalar) {
        self.value *= rhs;
    }
}

impl<D, K> DivAssign<Scalar> for Q<D, K> {
    #[inline]
    fn div_assign(&mut self, rhs: Scalar) {
        self.value /= rhs;
    }
}

/// By a dimensionless quantity, which leaves the dimension as it is.
impl<D, K, Kr> MulAssign<Q<(), Kr>> for Q<D, K> {
    #[inline]
    fn mul_assign(&mut self, rhs: Q<(), Kr>) {
        self.value *= rhs.value;
    }
}

impl<D, K, Kr> DivAssign<Q<(), Kr>> for Q<D, K> {
    #[inline]
    fn div_assign(&mut self, rhs: Q<(), Kr>) {
        self.value /= rhs.value;
    }
}

impl<D, K> Rem for Q<D, K> {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Self::from_base(self.value % rhs.value)
    }
}

impl<D, K> RemAssign for Q<D, K> {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        self.value %= rhs.value;
    }
}

impl<D, K: KindAdd> Sum for Q<D, K> {
    #[inline]
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self::from_base(iter.map(|quantity| quantity.value).sum())
    }
}

impl<'a, D, K: KindAdd> Sum<&'a Self> for Q<D, K> {
    #[inline]
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        Self::from_base(iter.map(|quantity| quantity.value).sum())
    }
}

/// A plain number is a ratio.
impl From<Scalar> for Ratio {
    #[inline]
    fn from(value: Scalar) -> Self {
        Self::from_base(value)
    }
}

/// Implicit conversions of scalars to ratios in operations
impl Add<Ratio> for Scalar {
    type Output = Ratio;
    #[inline]
    fn add(self, rhs: Ratio) -> Self::Output {
        Ratio::from_base(self + rhs.value)
    }
}

impl Add<Scalar> for Ratio {
    type Output = Ratio;
    #[inline]
    fn add(self, rhs: Scalar) -> Self::Output {
        Ratio::from_base(self.value + rhs)
    }
}

impl Sub<Ratio> for Scalar {
    type Output = Ratio;
    #[inline]
    fn sub(self, rhs: Ratio) -> Self::Output {
        Ratio::from_base(self - rhs.value)
    }
}

impl Sub<Scalar> for Ratio {
    type Output = Ratio;
    #[inline]
    fn sub(self, rhs: Scalar) -> Self::Output {
        Ratio::from_base(self.value - rhs)
    }
}
