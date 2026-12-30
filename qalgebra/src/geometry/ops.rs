use std::ops::{
    Add, AddAssign, Div, DivAssign, Index, IndexMut, Mul, MulAssign, Neg, Sub, SubAssign,
};

use crate::{
    Q,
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

/// Implements a binary operator between matrices for each combination of owned and borrowed
/// operands, as [`nalgebra`] does, so that large matrices do not have to be copied.
macro_rules! matrix_by_matrix {
    (
        $(#[$doc:meta])*
        impl[$($generics:tt)*] $op:ident::$method:ident($lhs:ty, $rhs:ty) -> $output:ty
        $(where { $($bounds:tt)* })?
    ) => {
        $(#[$doc])*
        impl<$($generics)*> $op<$rhs> for $lhs $(where $($bounds)*)? {
            type Output = $output;
            #[inline]
            fn $method(self, rhs: $rhs) -> Self::Output {
                QMatrix::from_base($op::$method(self.0, rhs.0))
            }
        }

        $(#[$doc])*
        impl<$($generics)*> $op<&$rhs> for $lhs $(where $($bounds)*)? {
            type Output = $output;
            #[inline]
            fn $method(self, rhs: &$rhs) -> Self::Output {
                QMatrix::from_base($op::$method(self.0, &rhs.0))
            }
        }

        $(#[$doc])*
        impl<$($generics)*> $op<$rhs> for &$lhs $(where $($bounds)*)? {
            type Output = $output;
            #[inline]
            fn $method(self, rhs: $rhs) -> Self::Output {
                QMatrix::from_base($op::$method(&self.0, rhs.0))
            }
        }

        $(#[$doc])*
        impl<$($generics)*> $op<&$rhs> for &$lhs $(where $($bounds)*)? {
            type Output = $output;
            #[inline]
            fn $method(self, rhs: &$rhs) -> Self::Output {
                QMatrix::from_base($op::$method(&self.0, &rhs.0))
            }
        }
    };
}

/// Implements a binary operator between a matrix, owned or borrowed, and a scalar, whose value in
/// base units `$value` gives.
macro_rules! matrix_by_scalar {
    (
        $(#[$doc:meta])*
        impl[$($generics:tt)*] $op:ident::$method:ident($lhs:ty, $rhs:ty) -> $output:ty
        $(where { $($bounds:tt)* })?
        { |$k:ident| $value:expr }
    ) => {
        $(#[$doc])*
        impl<$($generics)*> $op<$rhs> for $lhs $(where $($bounds)*)? {
            type Output = $output;
            #[inline]
            fn $method(self, $k: $rhs) -> Self::Output {
                QMatrix::from_base($op::$method(self.0, $value))
            }
        }

        $(#[$doc])*
        impl<$($generics)*> $op<$rhs> for &$lhs $(where $($bounds)*)? {
            type Output = $output;
            #[inline]
            fn $method(self, $k: $rhs) -> Self::Output {
                QMatrix::from_base($op::$method(&self.0, $value))
            }
        }
    };
}

matrix_by_matrix! {
    impl[Rows, Cols, const R: usize, const C: usize]
    Add::add(QMatrix<Rows, Cols, R, C>, QMatrix<Rows, Cols, R, C>) -> QMatrix<Rows, Cols, R, C>
}

matrix_by_matrix! {
    impl[Rows, Cols, const R: usize, const C: usize]
    Sub::sub(QMatrix<Rows, Cols, R, C>, QMatrix<Rows, Cols, R, C>) -> QMatrix<Rows, Cols, R, C>
}

impl<Rows, Cols, const R: usize, const C: usize> Neg for QMatrix<Rows, Cols, R, C> {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::from_base(-self.0)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Neg for &QMatrix<Rows, Cols, R, C> {
    type Output = QMatrix<Rows, Cols, R, C>;
    #[inline]
    fn neg(self) -> Self::Output {
        QMatrix::from_base(-&self.0)
    }
}

impl<Rows, Cols, const R: usize, const C: usize> AddAssign for QMatrix<Rows, Cols, R, C> {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> AddAssign<&Self> for QMatrix<Rows, Cols, R, C> {
    #[inline]
    fn add_assign(&mut self, rhs: &Self) {
        self.0 += &rhs.0;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> SubAssign for QMatrix<Rows, Cols, R, C> {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.0 -= rhs.0;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> SubAssign<&Self> for QMatrix<Rows, Cols, R, C> {
    #[inline]
    fn sub_assign(&mut self, rhs: &Self) {
        self.0 -= &rhs.0;
    }
}

matrix_by_scalar! {
    impl[Rows, Cols, const R: usize, const C: usize]
    Mul::mul(QMatrix<Rows, Cols, R, C>, Scalar) -> QMatrix<Rows, Cols, R, C>
    { |k| k }
}

matrix_by_scalar! {
    impl[Rows, Cols, const R: usize, const C: usize]
    Div::div(QMatrix<Rows, Cols, R, C>, Scalar) -> QMatrix<Rows, Cols, R, C>
    { |k| k }
}

impl<Rows, Cols, const R: usize, const C: usize> Mul<QMatrix<Rows, Cols, R, C>> for Scalar {
    type Output = QMatrix<Rows, Cols, R, C>;
    #[inline]
    fn mul(self, m: QMatrix<Rows, Cols, R, C>) -> Self::Output {
        m * self
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Mul<&QMatrix<Rows, Cols, R, C>> for Scalar {
    type Output = QMatrix<Rows, Cols, R, C>;
    #[inline]
    fn mul(self, m: &QMatrix<Rows, Cols, R, C>) -> Self::Output {
        m * self
    }
}

impl<Rows, Cols, const R: usize, const C: usize> MulAssign<Scalar> for QMatrix<Rows, Cols, R, C> {
    #[inline]
    fn mul_assign(&mut self, k: Scalar) {
        self.0 *= k;
    }
}

impl<Rows, Cols, const R: usize, const C: usize> DivAssign<Scalar> for QMatrix<Rows, Cols, R, C> {
    #[inline]
    fn div_assign(&mut self, k: Scalar) {
        self.0 /= k;
    }
}

matrix_by_scalar! {
    /// Each entry is `Rows[i] / Cols[j]`, so multiplying it by a quantity multiplies the rows.
    impl[Rows, Cols, D, K, const R: usize, const C: usize]
    Mul::mul(QMatrix<Rows, Cols, R, C>, Q<D, K>) -> QMatrix<Rows::Output, Cols, R, C>
    where { Rows: MulBy<Q<D, K>> }
    { |k| k.value }
}

impl<Rows, Cols, D, K, const R: usize, const C: usize> Mul<QMatrix<Rows, Cols, R, C>> for Q<D, K>
where
    Rows: MulBy<Q<D, K>>,
{
    type Output = QMatrix<Rows::Output, Cols, R, C>;
    #[inline]
    fn mul(self, m: QMatrix<Rows, Cols, R, C>) -> Self::Output {
        m * self
    }
}

impl<Rows, Cols, D, K, const R: usize, const C: usize> Mul<&QMatrix<Rows, Cols, R, C>> for Q<D, K>
where
    Rows: MulBy<Q<D, K>>,
{
    type Output = QMatrix<Rows::Output, Cols, R, C>;
    #[inline]
    fn mul(self, m: &QMatrix<Rows, Cols, R, C>) -> Self::Output {
        m * self
    }
}

matrix_by_scalar! {
    /// Each entry is `Rows[i] / Cols[j]`, so dividing it by a quantity divides the rows.
    impl[Rows, Cols, D, K, const R: usize, const C: usize]
    Div::div(QMatrix<Rows, Cols, R, C>, Q<D, K>) -> QMatrix<Rows::Output, Cols, R, C>
    where { Rows: DivBy<Q<D, K>> }
    { |k| k.value }
}

matrix_by_matrix! {
    /// The columns of the left matrix must be the rows of the right one, which cancel out.
    impl[Rows, Inner, Cols, const R: usize, const K: usize, const C: usize]
    Mul::mul(QMatrix<Rows, Inner, R, K>, QMatrix<Inner, Cols, K, C>) -> QMatrix<Rows, Cols, R, C>
    where { Rows: Axis<R>, Inner: Axis<K>, Cols: Axis<C> }
}

matrix_by_matrix! {
    /// The quantities of uniform matrices multiply, whichever they are.
    impl[Q1, Q2, Q3, const R: usize, const K: usize, const C: usize]
    Mul::mul(Uniform<Q1, R, K>, Uniform<Q2, K, C>) -> Uniform<Q3, R, C>
    where { Q1: Mul<Q2, Output = Q3> }
}

impl<D, K, const R: usize, const C: usize> Index<(usize, usize)> for Uniform<Q<D, K>, R, C> {
    type Output = Q<D, K>;
    #[inline]
    fn index(&self, (i, j): (usize, usize)) -> &Self::Output {
        // Safety: `Q` is `repr(transparent)` over its value
        unsafe { &*(&raw const self.0[(i, j)]).cast() }
    }
}

impl<D, K, const R: usize, const C: usize> IndexMut<(usize, usize)> for Uniform<Q<D, K>, R, C> {
    #[inline]
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut Self::Output {
        // Safety: `Q` is `repr(transparent)` over its value
        unsafe { &mut *(&raw mut self.0[(i, j)]).cast() }
    }
}

impl<D, K, const N: usize> Index<usize> for UVector<Q<D, K>, N> {
    type Output = Q<D, K>;
    #[inline]
    fn index(&self, i: usize) -> &Self::Output {
        // Safety: `Q` is `repr(transparent)` over its value
        unsafe { &*(&raw const self.0[(i, 0)]).cast() }
    }
}

impl<D, K, const N: usize> IndexMut<usize> for UVector<Q<D, K>, N> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        // Safety: `Q` is `repr(transparent)` over its value
        unsafe { &mut *(&raw mut self.0[(i, 0)]).cast() }
    }
}
