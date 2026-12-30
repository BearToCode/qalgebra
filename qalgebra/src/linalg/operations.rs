//! Matrix operations: the transpose, powers and the exponential of a matrix, and the Kronecker,
//! Hamilton, cross and dot products. The product of two matrices is the `*` operator.
//!
//! As the `*` operator between quantities, these products drop the
//! [kind](crate::scalar::kind) of their factors, which [`convert`](QMatrix::convert) gives back.

use std::ops::Mul;

use nalgebra::{Const, DimMin, DimMul, Quaternion, SMatrix};

use crate::{
    Axis, FromBase, QMatrix, UVector, UVector3, UVector4, Uniform,
    geometry::axis::relation::SameSpace,
};

/// What [`transpose`] applies to, with the type of the result.
pub trait Transpose {
    type Output;

    /// The transpose, as [`transpose`] gives it.
    fn transpose_of(&self) -> Self::Output;
}

/// The transpose of a matrix. That of a [`QMatrix`] maps the reciprocals of its rows to the
/// reciprocals of its columns, and that of a [`Uniform`] matrix has its quantity.
#[inline]
pub fn transpose<M: Transpose>(m: &M) -> M::Output {
    m.transpose_of()
}

impl<Rows: Axis<R>, Cols: Axis<C>, const R: usize, const C: usize> Transpose
    for QMatrix<Rows, Cols, R, C>
{
    type Output = QMatrix<Cols::Inv, Rows::Inv, C, R>;

    #[inline]
    fn transpose_of(&self) -> Self::Output {
        QMatrix::from_base(self.0.transpose())
    }
}

impl<Q, const R: usize, const C: usize> Transpose for Uniform<Q, R, C> {
    type Output = Uniform<Q, C, R>;

    #[inline]
    fn transpose_of(&self) -> Self::Output {
        QMatrix::from_base(self.0.transpose())
    }
}

/// The matrix `a` to the integer power `n`, by repeated squaring: for a negative `n`, that of its
/// inverse, so that the result is `None` if it is singular. It maps the space of `a` to itself, as
/// only such a matrix can be multiplied by itself. It can also be a [`Uniform`] matrix of ratios:
///
/// ```
/// use qalgebra::{linalg::matrix_power, qmatrix};
///
/// let a = qmatrix![1.0, 2.0; 0, 1.0];
/// let cube = matrix_power(&a, 3).unwrap();
/// assert_eq!(cube, qmatrix![1.0, 6.0; 0, 1.0]);
/// ```
pub fn matrix_power<Rows: SameSpace<Cols>, Cols, const N: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
    n: i32,
) -> Option<QMatrix<Rows, Cols, N, N>> {
    if n == 0 {
        return Some(QMatrix::from_base(SMatrix::identity()));
    }
    let mut base = if n < 0 { a.0.try_inverse()? } else { a.0 };
    let mut exponent = n.unsigned_abs();
    // Starts from the lowest power in the result, rather than from the identity, and squares only
    // up to the highest one, as every product counts
    while exponent & 1 == 0 {
        base *= base;
        exponent >>= 1;
    }
    let mut power = base;
    exponent >>= 1;
    while exponent > 0 {
        base *= base;
        if exponent & 1 == 1 {
            power *= base;
        }
        exponent >>= 1;
    }
    Some(QMatrix::from_base(power))
}

/// The exponential `e^a = I + a + a²/2! + ...` of the matrix `a`, which maps its space to itself,
/// as the transition matrix `e^(A t)` of `x' = A x`. It can also be a [`Uniform`] matrix of ratios:
///
/// ```
/// use qalgebra::{linalg::matrix_exponential, qmatrix};
///
/// let a = qmatrix![0, 2.0; 0, 0];
/// assert_eq!(matrix_exponential(&a), qmatrix![1.0, 2.0; 0, 1.0]);
/// ```
///
/// But not of any other quantity, whose powers cannot be added up:
///
/// ```compile_fail,E0277
/// use qalgebra::{linalg::matrix_exponential, qmatrix, si::length::meter};
///
/// let a = qmatrix![1.0 meter, 2.0 meter; 3.0 meter, 4.0 meter];
/// let _ = matrix_exponential(&a);
/// ```
#[inline]
pub fn matrix_exponential<Rows: SameSpace<Cols>, Cols, const N: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
) -> QMatrix<Rows, Cols, N, N>
where
    Const<N>: DimMin<Const<N>, Output = Const<N>>,
{
    QMatrix::from_base(a.0.exp())
}

/// The Kronecker product of `a` and `b`: the matrix of the blocks `a[(i, j)] * b`, of the product
/// of their quantities.
#[inline]
pub fn kronecker_product<
    A: Mul<B>,
    B,
    const R1: usize,
    const C1: usize,
    const R2: usize,
    const C2: usize,
    const R: usize,
    const C: usize,
>(
    a: &Uniform<A, R1, C1>,
    b: &Uniform<B, R2, C2>,
) -> Uniform<A::Output, R, C>
where
    Const<R1>: DimMul<Const<R2>, Output = Const<R>>,
    Const<C1>: DimMul<Const<C2>, Output = Const<C>>,
{
    QMatrix::from_base(a.0.kronecker(&b.0))
}

/// The Hamilton product `q p` of two quaternions, of the product of their quantities. Their
/// coordinates are in the order x, y, z, w, as those of the [`Quaternion`]s of [`nalgebra`], which
/// can be [converted](crate::geometry::conversions) from and to vectors of ratios:
///
/// ```
/// use nalgebra::{UnitQuaternion, Vector3};
/// use qalgebra::{
///     Frequency, UVector4, linalg::hamilton_product, q, si::frequency::hertz, uvector,
/// };
///
/// // The rate of an attitude, half its product by the angular velocity in body axes
/// let attitude = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.0);
/// let omega: UVector4<Frequency> = uvector![0, 0, 3.0 hertz, 0];
/// let rate: UVector4<Frequency> = 0.5 * hamilton_product(&attitude.into(), &omega);
/// assert_eq!(rate.z(), q!(1.5 hertz));
/// ```
#[inline]
pub fn hamilton_product<A: Mul<B>, B>(q: &UVector4<A>, p: &UVector4<B>) -> UVector4<A::Output> {
    let (q, p) = (Quaternion::from(q.0), Quaternion::from(p.0));
    UVector4::from_base((q * p).coords)
}

/// The dot product of two vectors, of the product of their quantities.
#[inline]
pub fn dot<A, B, const N: usize>(a: &UVector<A, N>, b: &UVector<B, N>) -> A::Output
where
    A: Mul<B, Output: FromBase>,
{
    FromBase::from_base(a.0.dot(&b.0))
}

/// The cross product of two vectors in space, of the product of their quantities:
///
/// ```
/// use qalgebra::{
///     AngularMomentum, AngularVelocity, Torque, UVector3, linalg::cross, q,
///     si::{
///         angular_momentum::kilogram_square_meter_per_second,
///         angular_velocity::radian_per_second, torque::newton_meter,
///     },
///     uvector,
/// };
///
/// let omega: UVector3<AngularVelocity> = uvector![2.0 radian_per_second, 0, 0];
/// let momentum: UVector3<AngularMomentum> = uvector![0, 3.0 kilogram_square_meter_per_second, 0];
/// let gyroscopic: UVector3<Torque> = cross(&omega, &momentum).convert();
/// assert_eq!(gyroscopic.z(), q!(6.0 newton_meter));
/// ```
#[inline]
pub fn cross<A: Mul<B>, B>(a: &UVector3<A>, b: &UVector3<B>) -> UVector3<A::Output> {
    UVector::from_base(a.0.cross(&b.0))
}
