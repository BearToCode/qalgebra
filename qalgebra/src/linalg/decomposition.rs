//! Matrix decompositions into triangular and orthogonal factors: LU, Cholesky and QR. Their
//! factors are of a single quantity, so they take a [`Uniform`] matrix: the orthogonal and unit
//! triangular factors are dimensionless, and the other one carries the quantity.

use nalgebra::{Const, DimMin, SMatrix};

use crate::{
    Q, QMatrix, Ratio, Uniform,
    scalar::dimension::{DimRoot, E},
};

/// The LU decomposition `P a = L U` of the square matrix `a`, with partial pivoting: the lower
/// triangular `L` with ones on its diagonal, the upper triangular `U`, and the permutation `P`, as
/// `(L, U, P)`. It exists also for a singular `a`, whose `U` then has a zero on the diagonal.
#[allow(clippy::type_complexity)]
#[inline]
pub fn lu<Q, const N: usize>(
    a: &Uniform<Q, N, N>,
) -> (Uniform<Ratio, N, N>, Uniform<Q, N, N>, Uniform<Ratio, N, N>)
where
    Const<N>: DimMin<Const<N>, Output = Const<N>>,
{
    let (p, l, u) = a.0.lu().unpack();
    let mut permutation = SMatrix::identity();
    p.permute_rows(&mut permutation);
    (
        QMatrix::from_base(l),
        QMatrix::from_base(u),
        QMatrix::from_base(permutation),
    )
}

/// The Cholesky decomposition `a = Rᵀ R` of the symmetric positive definite matrix `a`: the upper
/// triangular `R`, of the square root of the quantity of `a`, or `None` if `a` is not positive
/// definite. Only the lower triangle of `a` is read.
///
/// As for [`Q::sqrt`], the dimension of `a` must have even exponents:
///
/// ```
/// use qalgebra::{Length, Uniform, linalg::cholesky, q, qmatrix, si::{area::square_meter, length::meter}};
///
/// let r: Uniform<Length, 2, 2> = cholesky(&qmatrix![4.0 square_meter, 0; 0, 9.0 square_meter]).unwrap();
/// assert_eq!(r[(1, 1)], q!(3.0 meter));
/// ```
///
/// ```compile_fail,E0277
/// use qalgebra::{linalg::cholesky, qmatrix, si::length::meter};
///
/// let _ = cholesky(&qmatrix![4.0 meter, 0; 0, 9.0 meter]);
/// ```
#[inline]
pub fn cholesky<D: DimRoot<E<2>>, K, const N: usize>(
    a: &Uniform<Q<D, K>, N, N>,
) -> Option<Uniform<Q<D::Out>, N, N>> {
    let lower = a.0.cholesky()?.unpack();
    Some(QMatrix::from_base(lower.transpose()))
}

/// The QR decomposition `a = Q R` of `a`, with at least as many rows as columns, in its economy
/// size: `Q` with orthonormal columns, and the upper triangular `R`, as `(Q, R)`.
#[inline]
pub fn qr<T, const R: usize, const C: usize>(
    a: &Uniform<T, R, C>,
) -> (Uniform<Ratio, R, C>, Uniform<T, C, C>)
where
    Const<R>: DimMin<Const<C>, Output = Const<C>>,
{
    let qr = a.0.qr();
    (
        QMatrix::from_base(qr.q()),
        QMatrix::from_base(qr.unpack_r()),
    )
}
