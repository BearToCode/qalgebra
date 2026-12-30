//! Linear equations: solving `A x = b` and `x A = b`, by the decomposition that fits the matrix,
//! in the least-squares sense when there are more equations than unknowns, and the inverse and
//! pseudoinverse.
//!
//! A matrix that maps the quantities `Cols` to `Rows` solves right-hand sides of the quantities
//! `Rows` into unknowns of the quantities `Cols`:
//!
//! ```
//! use qalgebra::{
//!     Length, Velocity,
//!     linalg::solve,
//!     q, qmatrix, qvector,
//!     si::{length::meter, time::second, velocity::meter_per_second},
//! };
//!
//! // A position and a velocity from two positions, one second apart
//! type X = (Length, Velocity);
//! type Y = (Length, Length);
//! let a = qmatrix![Y, X; 1.0, 0; 1.0, 1.0 second];
//! let y = qvector![1.0 meter, 4.0 meter];
//! let x = solve(&a, &y).unwrap();
//! assert_eq!(x.get::<1>(), q!(3.0 meter_per_second));
//! ```
//!
//! The type of a [`Uniform`](crate::Uniform) matrix does not say which vectors it applies to, so
//! it is first made to act on a quantity, with [`acting_on`](crate::Uniform::acting_on):
//!
//! ```
//! use qalgebra::{
//!     AngularAcceleration, UVector,
//!     linalg::solve_positive_definite,
//!     q, qmatrix,
//!     si::{
//!         angular_acceleration::radian_per_second_squared,
//!         moment_of_inertia::kilogram_square_meter, torque::newton_meter,
//!     },
//!     uvector,
//! };
//!
//! let inertia = qmatrix![1.0 kilogram_square_meter, 0; 0, 4.0 kilogram_square_meter];
//! let torque = uvector![0, 8.0 newton_meter];
//! let alpha: UVector<AngularAcceleration, 2> =
//!     solve_positive_definite(&inertia.acting_on(), &torque).unwrap();
//! assert_eq!(alpha[1], q!(2.0 radian_per_second_squared));
//! ```

use nalgebra::{Const, DimMin, DimSub, U1};

use crate::{QMatrix, Scalar};

/// Solves `a x = b` for a square `a`, by an LU decomposition with partial pivoting: `None` if `a`
/// is singular.
#[inline]
pub fn solve<Rows, Cols, B, const N: usize, const L: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
    b: &QMatrix<Rows, B, N, L>,
) -> Option<QMatrix<Cols, B, N, L>>
where
    Const<N>: DimMin<Const<N>, Output = Const<N>>,
{
    let mut x = b.0;
    let solved = a.0.lu().solve_mut(&mut x);
    solved.then_some(QMatrix::from_base(x))
}

/// Solves `x a = b` for a square `a`, as `aᵀ xᵀ = bᵀ`: `None` if `a` is singular.
#[inline]
pub fn solve_right<Rows, Cols, M, const N: usize, const L: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
    b: &QMatrix<M, Cols, L, N>,
) -> Option<QMatrix<M, Rows, L, N>>
where
    Const<N>: DimMin<Const<N>, Output = Const<N>>,
{
    let mut x = b.0.transpose();
    let solved = a.0.transpose().lu().solve_mut(&mut x);
    solved.then(|| QMatrix::from_base(x.transpose()))
}

/// Solves `a x = b` for a symmetric positive definite `a`, by a Cholesky decomposition, the
/// cheapest one: its upper triangle is not read, and the result is `None` if it is not positive
/// definite.
#[inline]
pub fn solve_positive_definite<Rows, Cols, B, const N: usize, const L: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
    b: &QMatrix<Rows, B, N, L>,
) -> Option<QMatrix<Cols, B, N, L>> {
    let x = a.0.cholesky()?.solve(&b.0);
    Some(QMatrix::from_base(x))
}

/// The triangle of a matrix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Triangle {
    /// On and below the diagonal
    Lower,
    /// On and above the diagonal
    Upper,
}

/// Solves `a x = b` for a triangular `a`, by substitution, reading only its `triangle`: `None` if
/// a diagonal entry is zero.
#[inline]
pub fn solve_triangular<Rows, Cols, B, const N: usize, const L: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
    b: &QMatrix<Rows, B, N, L>,
    triangle: Triangle,
) -> Option<QMatrix<Cols, B, N, L>> {
    let x = match triangle {
        Triangle::Lower => a.0.solve_lower_triangular(&b.0),
        Triangle::Upper => a.0.solve_upper_triangular(&b.0),
    }?;
    Some(QMatrix::from_base(x))
}

/// The least-squares solution of `a x = b`, with at least as many equations as unknowns, by a QR
/// decomposition: the `x` that minimizes the norm of `a x - b`, `None` if the columns of `a` are
/// dependent.
#[inline]
pub fn least_squares<Rows, Cols, B, const R: usize, const C: usize, const L: usize>(
    a: &QMatrix<Rows, Cols, R, C>,
    b: &QMatrix<Rows, B, R, L>,
) -> Option<QMatrix<Cols, B, C, L>>
where
    Const<R>: DimMin<Const<C>, Output = Const<C>>,
{
    // a = QR, so a x = b becomes R x = Qᵀ b, of which only the first C rows are not zero
    let qr = a.0.qr();
    let mut rhs = b.0;
    qr.q_tr_mul(&mut rhs);
    let x = qr
        .unpack_r()
        .solve_upper_triangular(&rhs.fixed_rows::<C>(0))?;
    Some(QMatrix::from_base(x))
}

/// The tolerance below which singular values count as zero, relative to the largest one.
pub(super) fn tolerance(largest: Scalar, rows: usize, columns: usize) -> Scalar {
    rows.max(columns) as Scalar * Scalar::EPSILON * largest
}

/// The minimum-norm least-squares solution of `a x = b`, of any shape and rank: of the `x` that
/// minimize the norm of `a x - b`, the one of the smallest norm, by the singular value
/// decomposition. Singular values below `max(R, C) ε σ₁` count as zero.
#[inline]
pub fn minimum_norm_least_squares<
    Rows,
    Cols,
    B,
    const R: usize,
    const C: usize,
    const L: usize,
    const K: usize,
    const K1: usize,
>(
    a: &QMatrix<Rows, Cols, R, C>,
    b: &QMatrix<Rows, B, R, L>,
) -> QMatrix<Cols, B, C, L>
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    let svd = a.0.svd_unordered(true, true);
    let threshold = tolerance(svd.singular_values.max(), R, C);
    let x = svd
        .solve(&b.0, threshold)
        .expect("The SVD was computed with its vectors");
    QMatrix::from_base(x)
}

/// The inverse of the square matrix `a`, mapping its rows back to its columns: `None` if it is
/// singular.
#[inline]
pub fn inverse<Rows, Cols, const N: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
) -> Option<QMatrix<Cols, Rows, N, N>> {
    a.0.try_inverse().map(QMatrix::from_base)
}

/// The Moore-Penrose pseudoinverse of `a`, of any shape and rank, by the singular value
/// decomposition: `pseudo_inverse(a) * b` is the minimum-norm least-squares solution of
/// `a x = b`. Singular values below `max(R, C) ε σ₁` count as zero.
#[inline]
pub fn pseudo_inverse<Rows, Cols, const R: usize, const C: usize, const K: usize, const K1: usize>(
    a: &QMatrix<Rows, Cols, R, C>,
) -> QMatrix<Cols, Rows, C, R>
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    let svd = a.0.svd_unordered(true, true);
    let threshold = tolerance(svd.singular_values.max(), R, C);
    let inverse = svd
        .pseudo_inverse(threshold)
        .expect("The SVD was computed with its vectors");
    QMatrix::from_base(inverse)
}
