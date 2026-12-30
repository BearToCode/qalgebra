//! Assertions shared by the tests. Both sides of each have the same type, so they check the
//! dimension and the kind of a result too, when it compiles.

use qalgebra::{Q, QMatrix, Scalar, scalar::dimension::Dimension};

/// The rounding error allowed to a result, relative to its magnitude if it is above one.
pub const TOLERANCE: Scalar = 1e3 * Scalar::EPSILON;

/// Checks that two quantities are the same, up to rounding.
#[track_caller]
pub fn assert_close<D: Dimension, K>(actual: Q<D, K>, expected: Q<D, K>) {
    let allowed = TOLERANCE * expected.value.abs().max(1.0);
    assert!(
        (actual.value - expected.value).abs() <= allowed,
        "{actual:?} is not close to {expected:?}"
    );
}

/// Checks that two matrices have the same entries, up to rounding.
#[track_caller]
pub fn assert_matrix_close<Rows, Cols, const R: usize, const C: usize>(
    actual: QMatrix<Rows, Cols, R, C>,
    expected: QMatrix<Rows, Cols, R, C>,
) {
    let allowed = TOLERANCE * expected.to_base().norm().max(1.0);
    assert!(
        (actual - expected).to_base().norm() <= allowed,
        "\n{actual:?}\nis not close to\n{expected:?}"
    );
}

/// Implemented by each type only for itself.
pub trait Is<T> {}

impl<T> Is<T> for T {}

/// Compiles only if `A` and `B` are the same type.
pub fn assert_same_type<A: Is<B>, B>() {}
