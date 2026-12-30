//! Matrix properties: norms, condition numbers, the determinant, the rank and the trace.
//!
//! A norm adds the entries up, so they must all be of one quantity, which it keeps:
//!
//! ```
//! use qalgebra::{Length, linalg::norm, q, si::length::meter, uvector};
//!
//! let distance: Length = norm(&uvector![3.0 meter, 4.0 meter]);
//! assert_eq!(distance, q!(5.0 meter));
//! ```
//!
//! ```compile_fail,E0277
//! use qalgebra::{linalg::norm, qvector, si::{length::meter, velocity::meter_per_second}};
//!
//! let _ = norm(&qvector![3.0 meter, 4.0 meter_per_second]);
//! ```

use nalgebra::{Const, DimMin, DimSub, SMatrix, SVector, U1};

use super::equations::tolerance;
use crate::{
    FromBase, Q, QMatrix, Scalar, UVector, Uniform,
    geometry::axis::relation::Homogeneous,
    scalar::dimension::{Count, DimPow, Exponent},
};

/// The kind of a norm. Of a vector, they are the sum of the absolute values of its entries, the
/// Euclidean length, and the largest absolute value, the Frobenius norm being the Euclidean one.
/// Of a matrix, they are the largest of the sums of the absolute values of its columns, its
/// largest singular value, the largest of the sums along its rows, and the Euclidean length of
/// all its entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Norm {
    One,
    Two,
    Infinity,
    Frobenius,
}

/// The norm of the given `kind` of the values of `m`.
fn base_norm<const R: usize, const C: usize, const K: usize, const K1: usize>(
    m: &SMatrix<Scalar, R, C>,
    kind: Norm,
) -> Scalar
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    let vector = R == 1 || C == 1;
    let column_sums = || {
        m.column_iter()
            .map(|c| c.abs().sum())
            .fold(0.0, Scalar::max)
    };
    let row_sums = || m.row_iter().map(|r| r.abs().sum()).fold(0.0, Scalar::max);
    match kind {
        Norm::Frobenius => m.norm(),
        Norm::Two if vector => m.norm(),
        Norm::Two => m.singular_values().max(),
        Norm::One if vector => m.abs().sum(),
        Norm::One => column_sums(),
        Norm::Infinity if vector => m.amax(),
        Norm::Infinity => row_sums(),
    }
}

/// The 2-norm of `m`: the Euclidean length of a vector, or the largest singular value of a
/// matrix. Its entries are of a single quantity, which the norm keeps.
pub fn norm<Rows, Cols, const R: usize, const C: usize, const K: usize, const K1: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
) -> Rows::Q
where
    Rows: Homogeneous<Cols, Q: FromBase>,
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    norm_with(m, Norm::Two)
}

/// The norm of `m` of the given `kind`, see [`Norm`]. Its entries are of a single quantity, which
/// the norm keeps.
pub fn norm_with<Rows, Cols, const R: usize, const C: usize, const K: usize, const K1: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
    kind: Norm,
) -> Rows::Q
where
    Rows: Homogeneous<Cols, Q: FromBase>,
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    FromBase::from_base(base_norm(&m.to_base(), kind))
}

/// The norms of the given `kind` of each column of `m`, as vectors, see [`Norm`].
pub fn vector_norms<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
    kind: Norm,
) -> UVector<Rows::Q, C>
where
    Rows: Homogeneous<Cols>,
{
    let m = m.to_base();
    UVector::from_base(SVector::from_fn(|j, _| {
        let column = m.column(j);
        match kind {
            Norm::One => column.abs().sum(),
            Norm::Two | Norm::Frobenius => column.norm(),
            Norm::Infinity => column.amax(),
        }
    }))
}

/// The condition number of `m` for inversion in the 2-norm, the ratio of its largest to its
/// smallest singular value: how much it amplifies relative errors when solving with it. Infinite
/// if `m` is singular.
pub fn condition_number<Q, const R: usize, const C: usize, const K: usize, const K1: usize>(
    m: &Uniform<Q, R, C>,
) -> Scalar
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    let values = m.to_base().singular_values();
    values.max() / values.min()
}

/// The reciprocal of the condition number of the square matrix `m` in the 1-norm,
/// `1 / (‖m‖₁ ‖m⁻¹‖₁)`, from its inverse: between 0 for a singular matrix and 1 for a well
/// conditioned one.
pub fn reciprocal_condition_number<Q, const N: usize>(m: &Uniform<Q, N, N>) -> Scalar {
    let one = |m: &SMatrix<Scalar, N, N>| {
        m.column_iter()
            .map(|c| c.abs().sum())
            .fold(0.0, Scalar::max)
    };
    match m.to_base().try_inverse() {
        Some(inverse) => 1.0 / (one(&m.to_base()) * one(&inverse)),
        None => 0.0,
    }
}

/// The determinant of the square matrix `m`, whose quantity is that of its entries to the power
/// `N`: the determinant of a matrix of lengths in space is a volume. As [`Q::powi`], it drops the
/// kind of the entries, and the exponents of its dimension must stay in their range.
pub fn determinant<D, K, const N: usize>(
    m: &Uniform<Q<D, K>, N, N>,
) -> Q<<D as DimPow<<Count<N> as Exponent>::E>>::Out>
where
    Count<N>: Exponent,
    D: DimPow<<Count<N> as Exponent>::E>,
    Const<N>: DimMin<Const<N>, Output = Const<N>>,
{
    Q::from_base(m.to_base().determinant())
}

/// The rank of `m`, the number of its singular values above `max(R, C) ε σ₁`.
pub fn rank<Rows, Cols, const R: usize, const C: usize, const K: usize, const K1: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
) -> usize
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    let values = m.to_base().singular_values();
    let threshold = tolerance(values.max(), R, C);
    values.iter().filter(|&&value| value > threshold).count()
}

/// The trace of the square matrix `m`, the sum of its diagonal entries, of their quantity.
pub fn trace<Q: FromBase, const N: usize>(m: &Uniform<Q, N, N>) -> Q {
    Q::from_base(m.to_base().trace())
}
