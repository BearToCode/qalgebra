//! Eigenvalues and singular values: of any square matrix, of symmetric ones with their
//! eigenvectors, the singular value decomposition, and the Schur and Hessenberg forms.
//!
//! The eigenvalues `K` of `y = A x` satisfy `A v = K v`, so the rows of `A` must be its columns
//! times `K`, while the columns can be mixed. They follow from the type of the result:
//!
//! ```
//! use nalgebra::{Complex, Matrix2};
//! use qalgebra::{Derivative, Frequency, Length, QMatrix, Velocity, linalg::eigenvalues};
//!
//! // The dynamics of an oscillator, of angular frequency 2 rad/s
//! type X = (Length, Velocity);
//! let a = QMatrix::<Derivative<X>, X, 2, 2>::from_base(Matrix2::new(0.0, 1.0, -4.0, 0.0));
//! let [first, _]: [Complex<Frequency>; 2] = eigenvalues(&a);
//! assert!((first.im.value.abs() - 2.0).abs() < 1e-6);
//! ```

use std::array;

use nalgebra::{Complex, Const, DimMin, DimSub, U1};

use crate::{FromBase, QMatrix, Ratio, UVector, Uniform, geometry::axis::arithmetic::MulBy};

/// The eigenvalues of the square matrix `a`, complex in general, of the quantity `K` that its
/// rows are of its columns.
#[inline]
pub fn eigenvalues<K, Rows, Cols, const N: usize, const N1: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
) -> [Complex<K>; N]
where
    Cols: MulBy<K, Output = Rows>,
    K: FromBase,
    Const<N>: DimSub<U1, Output = Const<N1>>,
{
    let values = a.0.complex_eigenvalues();
    array::from_fn(|i| Complex::new(K::from_base(values[i].re), K::from_base(values[i].im)))
}

/// The eigenvalues and eigenvectors of the symmetric matrix `a`, of which only the lower triangle
/// is read: the real eigenvalues, of the quantity `K` that its rows are of its columns, and the
/// eigenvectors as the orthonormal columns of a matrix, in base units. They are in no particular
/// order.
#[inline]
pub fn symmetric_eigen<K, Rows, Cols, const N: usize, const N1: usize>(
    a: &QMatrix<Rows, Cols, N, N>,
) -> (UVector<K, N>, Uniform<Ratio, N, N>)
where
    Cols: MulBy<K, Output = Rows>,
    Const<N>: DimSub<U1, Output = Const<N1>>,
{
    let eigen = a.0.symmetric_eigen();
    (
        UVector::from_base(eigen.eigenvalues),
        QMatrix::from_base(eigen.eigenvectors),
    )
}

/// The singular values of `a`, as many as the smaller of its sizes, in decreasing order.
#[inline]
pub fn singular_values<Q, const R: usize, const C: usize, const K: usize, const K1: usize>(
    a: &Uniform<Q, R, C>,
) -> UVector<Q, K>
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    UVector::from_base(a.0.singular_values())
}

/// The singular value decomposition `a = U S Vᵀ`, in its economy size: `U` and `V` with
/// orthonormal columns, and the singular values on the diagonal of `S` in decreasing order, as
/// `(U, singular values, V)`.
#[allow(clippy::type_complexity)]
#[inline]
pub fn singular_value_decomposition<
    Q,
    const R: usize,
    const C: usize,
    const K: usize,
    const K1: usize,
>(
    a: &Uniform<Q, R, C>,
) -> (Uniform<Ratio, R, K>, UVector<Q, K>, Uniform<Ratio, C, K>)
where
    Const<R>: DimMin<Const<C>, Output = Const<K>>,
    Const<K>: DimSub<U1, Output = Const<K1>>,
{
    let svd = a.0.svd(true, true);
    let (u, v_t) = (svd.u.expect("computed"), svd.v_t.expect("computed"));
    (
        QMatrix::from_base(u),
        UVector::from_base(svd.singular_values),
        QMatrix::from_base(v_t.transpose()),
    )
}

/// The real Schur decomposition `a = U T Uᵀ` of the square matrix `a`: the orthogonal `U`, and the
/// quasi-upper triangular `T`, with 2×2 blocks on its diagonal for the pairs of complex conjugate
/// eigenvalues, as `(U, T)`.
#[inline]
pub fn schur<Q, const N: usize, const N1: usize>(
    a: &Uniform<Q, N, N>,
) -> (Uniform<Ratio, N, N>, Uniform<Q, N, N>)
where
    Const<N>: DimSub<U1, Output = Const<N1>>,
{
    let (u, t) = a.0.schur().unpack();
    (QMatrix::from_base(u), QMatrix::from_base(t))
}

/// The Hessenberg decomposition `a = P H Pᵀ` of the square matrix `a`: the orthogonal `P`, and
/// `H` with zeros below its first subdiagonal, as `(P, H)`.
#[inline]
pub fn hessenberg<Q, const N: usize, const N1: usize>(
    a: &Uniform<Q, N, N>,
) -> (Uniform<Ratio, N, N>, Uniform<Q, N, N>)
where
    Const<N>: DimSub<U1, Output = Const<N1>>,
{
    let (p, h) = a.0.hessenberg().unpack();
    (QMatrix::from_base(p), QMatrix::from_base(h))
}

/// The eigenvalues of the quasi-upper triangular matrix `t`, as the `T` of [`schur`], in the order
/// of its diagonal: its 1×1 blocks, and the complex conjugate pairs of its 2×2 blocks.
pub fn quasitriangular_eigenvalues<Q: FromBase, const N: usize>(
    t: &Uniform<Q, N, N>,
) -> [Complex<Q>; N] {
    let t = &t.0;
    let mut values = [Complex::new(0.0, 0.0); N];
    let mut i = 0;
    while i < N {
        if i + 1 < N && t[(i + 1, i)] != 0.0 {
            // λ = (a + d)/2 ± √((a - d)²/4 + bc), complex for a 2×2 block of the Schur form
            let (a, b, c, d) = (t[(i, i)], t[(i, i + 1)], t[(i + 1, i)], t[(i + 1, i + 1)]);
            let mean = 0.5 * (a + d);
            let discriminant = 0.25 * (a - d) * (a - d) + b * c;
            let root = Complex::new(discriminant, 0.0).sqrt();
            values[i] = Complex::new(mean, 0.0) + root;
            values[i + 1] = Complex::new(mean, 0.0) - root;
            i += 2;
        } else {
            values[i] = Complex::new(t[(i, i)], 0.0);
            i += 1;
        }
    }
    values.map(|z| Complex::new(Q::from_base(z.re), Q::from_base(z.im)))
}
