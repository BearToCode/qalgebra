//! Operators implementation for [`Quantity`]

use std::{
    iter::Sum,
    ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Rem, RemAssign, Sub, SubAssign},
};

use crate::base::{
    dimension::{DimInv, DimMul},
    kind::{KindAdd, TemperatureKind},
    quantity::{Quantity, Scalar},
};

// Additions
impl<D, K: KindAdd> Add for Quantity<D, K> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::from_base(self.value + rhs.value)
    }
}

impl<D, K: KindAdd> Sub for Quantity<D, K> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::from_base(self.value - rhs.value)
    }
}

impl<D, K: KindAdd> Neg for Quantity<D, K> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::from_base(-self.value)
    }
}

impl<D, K: KindAdd> AddAssign for Quantity<D, K> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.value += rhs.value;
    }
}

impl<D, K: KindAdd> SubAssign for Quantity<D, K> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.value -= rhs.value;
    }
}

/// A thermodynamic temperature changes by a temperature interval, of no kind.
impl<D> Add<Quantity<D>> for Quantity<D, TemperatureKind> {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Quantity<D>) -> Self {
        Self::from_base(self.value + rhs.value)
    }
}

impl<D> Sub<Quantity<D>> for Quantity<D, TemperatureKind> {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Quantity<D>) -> Self {
        Self::from_base(self.value - rhs.value)
    }
}

/// Two thermodynamic temperatures differ by a temperature interval, of no kind.
impl<D> Sub for Quantity<D, TemperatureKind> {
    type Output = Quantity<D>;
    #[inline]
    fn sub(self, rhs: Self) -> Quantity<D> {
        Quantity::from_base(self.value - rhs.value)
    }
}

impl<D> AddAssign<Quantity<D>> for Quantity<D, TemperatureKind> {
    #[inline]
    fn add_assign(&mut self, rhs: Quantity<D>) {
        self.value += rhs.value;
    }
}

impl<D> SubAssign<Quantity<D>> for Quantity<D, TemperatureKind> {
    #[inline]
    fn sub_assign(&mut self, rhs: Quantity<D>) {
        self.value -= rhs.value;
    }
}

// Multiplication and division
impl<Dl: DimMul<Dr>, Dr, Kl, Kr> Mul<Quantity<Dr, Kr>> for Quantity<Dl, Kl> {
    type Output = Quantity<Dl::Out>;
    #[inline]
    fn mul(self, rhs: Quantity<Dr, Kr>) -> Self::Output {
        Quantity::from_base(self.value * rhs.value)
    }
}

impl<Dl: DimMul<Dr::Out>, Dr: DimInv, Kl, Kr> Div<Quantity<Dr, Kr>> for Quantity<Dl, Kl> {
    type Output = Quantity<Dl::Out>;
    #[inline]
    fn div(self, rhs: Quantity<Dr, Kr>) -> Self::Output {
        Quantity::from_base(self.value / rhs.value)
    }
}

impl<D, K> Mul<Scalar> for Quantity<D, K> {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Scalar) -> Self {
        Self::from_base(self.value * rhs)
    }
}

impl<D, K> Mul<Quantity<D, K>> for Scalar {
    type Output = Quantity<D, K>;
    #[inline]
    fn mul(self, rhs: Quantity<D, K>) -> Self::Output {
        Quantity::from_base(self * rhs.value)
    }
}

impl<D, K> Div<Scalar> for Quantity<D, K> {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Scalar) -> Self {
        Self::from_base(self.value / rhs)
    }
}

impl<D: DimInv, K> Div<Quantity<D, K>> for Scalar {
    type Output = Quantity<D::Out>;
    #[inline]
    fn div(self, rhs: Quantity<D, K>) -> Self::Output {
        Quantity::from_base(self / rhs.value)
    }
}

impl<D, K> MulAssign<Scalar> for Quantity<D, K> {
    #[inline]
    fn mul_assign(&mut self, rhs: Scalar) {
        self.value *= rhs;
    }
}

impl<D, K> DivAssign<Scalar> for Quantity<D, K> {
    #[inline]
    fn div_assign(&mut self, rhs: Scalar) {
        self.value /= rhs;
    }
}

/// By a dimensionless quantity, which leaves the dimension as it is.
impl<D, K, Kr> MulAssign<Quantity<(), Kr>> for Quantity<D, K> {
    #[inline]
    fn mul_assign(&mut self, rhs: Quantity<(), Kr>) {
        self.value *= rhs.value;
    }
}

impl<D, K, Kr> DivAssign<Quantity<(), Kr>> for Quantity<D, K> {
    #[inline]
    fn div_assign(&mut self, rhs: Quantity<(), Kr>) {
        self.value /= rhs.value;
    }
}

impl<D, K> Rem for Quantity<D, K> {
    type Output = Self;
    #[inline]
    fn rem(self, rhs: Self) -> Self {
        Self::from_base(self.value % rhs.value)
    }
}

impl<D, K> RemAssign for Quantity<D, K> {
    #[inline]
    fn rem_assign(&mut self, rhs: Self) {
        self.value %= rhs.value;
    }
}

impl<D, K: KindAdd> Sum for Quantity<D, K> {
    #[inline]
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        Self::from_base(iter.map(|quantity| quantity.value).sum())
    }
}

impl<'a, D, K: KindAdd> Sum<&'a Self> for Quantity<D, K> {
    #[inline]
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        Self::from_base(iter.map(|quantity| quantity.value).sum())
    }
}
