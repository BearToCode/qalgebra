//! Matrix structure: bandwidth, triangular parts, and tests for diagonal, triangular, banded and
//! symmetric matrices. They look at where the entries are zero, or equal, whatever their
//! quantities.

use nalgebra::SMatrix;

use crate::QMatrix;

/// The lower and upper bandwidth of `m`: how far below and above the diagonal its farthest
/// nonzero entries are, as `(lower, upper)`.
pub fn bandwidth<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
) -> (usize, usize) {
    let m = &m.0;
    let (mut lower, mut upper) = (0, 0);
    for ((i, j), &value) in (0..C)
        .flat_map(|j| (0..R).map(move |i| (i, j)))
        .zip(m.iter())
    {
        if value != 0.0 {
            lower = lower.max(i.saturating_sub(j));
            upper = upper.max(j.saturating_sub(i));
        }
    }
    (lower, upper)
}

/// The entries of `m` on and below its `k`-th diagonal, and zeros above: the diagonal is `k = 0`,
/// those above it positive, and those below negative.
#[inline]
pub fn lower_triangle<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
    k: isize,
) -> QMatrix<Rows, Cols, R, C> {
    let m = &m.0;
    QMatrix::from_base(SMatrix::from_fn(|i, j| {
        if j as isize - i as isize <= k {
            m[(i, j)]
        } else {
            0.0
        }
    }))
}

/// The entries of `m` on and above its `k`-th diagonal, and zeros below: the diagonal is `k = 0`,
/// those above it positive, and those below negative.
#[inline]
pub fn upper_triangle<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
    k: isize,
) -> QMatrix<Rows, Cols, R, C> {
    let m = &m.0;
    QMatrix::from_base(SMatrix::from_fn(|i, j| {
        if j as isize - i as isize >= k {
            m[(i, j)]
        } else {
            0.0
        }
    }))
}

/// Whether all the nonzero entries of `m` are within `lower` diagonals below the diagonal and
/// `upper` above it.
#[inline]
pub fn is_banded<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
    lower: usize,
    upper: usize,
) -> bool {
    let (below, above) = bandwidth(m);
    below <= lower && above <= upper
}

/// Whether all the entries of `m` off its diagonal are zero.
#[inline]
pub fn is_diagonal<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
) -> bool {
    is_banded(m, 0, 0)
}

/// Whether all the entries of `m` above its diagonal are zero.
#[inline]
pub fn is_lower_triangular<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
) -> bool {
    bandwidth(m).1 == 0
}

/// Whether all the entries of `m` below its diagonal are zero.
#[inline]
pub fn is_upper_triangular<Rows, Cols, const R: usize, const C: usize>(
    m: &QMatrix<Rows, Cols, R, C>,
) -> bool {
    bandwidth(m).0 == 0
}

/// Whether the square matrix `m` equals its transpose, in base units.
#[inline]
pub fn is_symmetric<Rows, Cols, const N: usize>(m: &QMatrix<Rows, Cols, N, N>) -> bool {
    let m = &m.0;
    *m == m.transpose()
}

/// Whether the square matrix `m` equals the opposite of its transpose, in base units, so that its
/// diagonal is zero.
#[inline]
pub fn is_skew_symmetric<Rows, Cols, const N: usize>(m: &QMatrix<Rows, Cols, N, N>) -> bool {
    let m = &m.0;
    *m == -m.transpose()
}
