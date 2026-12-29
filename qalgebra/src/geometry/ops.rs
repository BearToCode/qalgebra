use std::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign,
};

use crate::{
    Quantity,
    geometry::{
        axis::{
            Axis,
            arithmetic::{DivBy, MulBy},
        },
        matrix::{QMatrix, Uniform},
        vector::UVector,
    },
    scalar::Scalar,
};

impl<Rows, Cols, const R: usize, const C: usize> Add for QMatrix<Rows, Cols, R, C> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::from_base(self.0 + rhs.0)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Sub for QMatrix<Rows, Cols, R, C> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self::from_base(self.0 - rhs.0)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Neg for QMatrix<Rows, Cols, R, C> {
    type Output = Self;
    fn neg(self) -> Self {
        Self::from_base(-self.0)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> AddAssign for QMatrix<Rows, Cols, R, C> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> SubAssign for QMatrix<Rows, Cols, R, C> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Mul<Scalar> for QMatrix<Rows, Cols, R, C> {
    type Output = Self;
    fn mul(self, k: Scalar) -> Self {
        Self::from_base(self.0 * k)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Mul<QMatrix<Rows, Cols, R, C>> for Scalar {
    type Output = QMatrix<Rows, Cols, R, C>;
    fn mul(self, m: QMatrix<Rows, Cols, R, C>) -> Self::Output {
        m * self
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Div<Scalar> for QMatrix<Rows, Cols, R, C> {
    type Output = Self;
    fn div(self, k: Scalar) -> Self {
        Self::from_base(self.0 / k)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> MulAssign<Scalar> for QMatrix<Rows, Cols, R, C> {
    fn mul_assign(&mut self, k: Scalar) {
        *self = *self * k;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> DivAssign<Scalar> for QMatrix<Rows, Cols, R, C> {
    fn div_assign(&mut self, k: Scalar) {
        *self = *self / k;
    }
}

/// Each entry is `Rows[i] / Cols[j]`, so multiplying it by a quantity multiplies the rows.
impl<Rows, Cols, D, K, const R: usize, const C: usize> Mul<Quantity<D, K>>
    for QMatrix<Rows, Cols, R, C>
where
    Rows: MulBy<Quantity<D, K>>,
{
    type Output = QMatrix<Rows::Output, Cols, R, C>;
    fn mul(self, k: Quantity<D, K>) -> Self::Output {
        QMatrix::from_base(self.0 * k.value)
    }
}

impl<Rows, Cols, D, K, const R: usize, const C: usize> Mul<QMatrix<Rows, Cols, R, C>>
    for Quantity<D, K>
where
    Rows: MulBy<Quantity<D, K>>,
{
    type Output = QMatrix<Rows::Output, Cols, R, C>;
    fn mul(self, m: QMatrix<Rows, Cols, R, C>) -> Self::Output {
        QMatrix::from_base(m.0 * self.value)
    }
}

/// Each entry is `Rows[i] / Cols[j]`, so dividing it by a quantity divides the rows.
impl<Rows, Cols, D, K, const R: usize, const C: usize> Div<Quantity<D, K>>
    for QMatrix<Rows, Cols, R, C>
where
    Rows: DivBy<Quantity<D, K>>,
{
    type Output = QMatrix<Rows::Output, Cols, R, C>;
    fn div(self, k: Quantity<D, K>) -> Self::Output {
        QMatrix::from_base(self.0 / k.value)
    }
}

/// The columns of the left matrix must be the rows of the right one, which cancel out.
impl<Rows, Inner, Cols, const R: usize, const K: usize, const C: usize>
    Mul<QMatrix<Inner, Cols, K, C>> for QMatrix<Rows, Inner, R, K>
where
    Rows: Axis<R>,
    Inner: Axis<K>,
    Cols: Axis<C>,
{
    type Output = QMatrix<Rows, Cols, R, C>;
    fn mul(self, rhs: QMatrix<Inner, Cols, K, C>) -> Self::Output {
        QMatrix::from_base(self.0 * rhs.0)
    }
}

/// The quantities of uniform matrices multiply, whichever they are.
impl<Q1, Q2, Q3, const R: usize, const K: usize, const C: usize> Mul<Uniform<Q2, K, C>>
    for Uniform<Q1, R, K>
where
    Q1: Mul<Q2, Output = Q3>,
{
    type Output = Uniform<Q3, R, C>;
    fn mul(self, rhs: Uniform<Q2, K, C>) -> Self::Output {
        QMatrix::from_base(self.0 * rhs.0)
    }
}

impl<D, K, const R: usize, const C: usize> Index<(usize, usize)> for Uniform<Quantity<D, K>, R, C> {
    type Output = Quantity<D, K>;
    fn index(&self, (i, j): (usize, usize)) -> &Self::Output {
        // Safety: `Quantity` is `repr(transparent)` over its value
        unsafe { &*(&raw const self.0[(i, j)]).cast() }
    }
}

impl<D, K, const R: usize, const C: usize> IndexMut<(usize, usize)>
    for Uniform<Quantity<D, K>, R, C>
{
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut Self::Output {
        // Safety: `Quantity` is `repr(transparent)` over its value
        unsafe { &mut *(&raw mut self.0[(i, j)]).cast() }
    }
}

impl<D, K, const N: usize> Index<usize> for UVector<Quantity<D, K>, N> {
    type Output = Quantity<D, K>;
    fn index(&self, i: usize) -> &Self::Output {
        // Safety: `Quantity` is `repr(transparent)` over its value
        unsafe { &*(&raw const self.0[(i, 0)]).cast() }
    }
}

impl<D, K, const N: usize> IndexMut<usize> for UVector<Quantity<D, K>, N> {
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        // Safety: `Quantity` is `repr(transparent)` over its value
        unsafe { &mut *(&raw mut self.0[(i, 0)]).cast() }
    }
}
