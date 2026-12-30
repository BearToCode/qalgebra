use nalgebra::{Complex, Matrix2, SMatrix};
use qalgebra::{
    Angle, AngularVelocity, Derivative, Frequency, Length, QMatrix, Ratio, UVector, Uniform,
    linalg::{
        bandwidth, eigenvalues, hessenberg, quasitriangular_eigenvalues, schur,
        singular_value_decomposition, singular_values, symmetric_eigen, transpose,
    },
    q, qmatrix,
    si::{frequency::hertz, length::meter},
    uvector,
};

use crate::common::{assert_close, assert_matrix_close};

/// A matrix with the eigenvalue 2 Hz, and the pair of 1 ± 3i Hz.
fn spiral() -> Uniform<Frequency, 3, 3> {
    qmatrix![
        1.0 hertz, 3.0 hertz, 5.0 hertz;
        -3.0 hertz, 1.0 hertz, 4.0 hertz;
        0, 0, 2.0 hertz;
    ]
}

/// The square matrix with the entries of `diagonal`, and zeros off it.
fn diagonal_matrix<Q, const N: usize>(diagonal: UVector<Q, N>) -> Uniform<Q, N, N> {
    Uniform::from_base(SMatrix::from_diagonal(&diagonal.to_base()))
}

/// Checks that `q` has orthonormal columns.
#[track_caller]
fn assert_orthonormal<const R: usize, const C: usize>(q: Uniform<Ratio, R, C>) {
    let identity = Uniform::from_base(SMatrix::identity());
    assert_matrix_close(transpose(&q) * q, identity);
}

/// Checks that `values` are the eigenvalues of [`spiral`], in any order.
#[track_caller]
fn assert_eigenvalues_of_spiral(mut values: [Complex<Frequency>; 3]) {
    values.sort_by(|a, b| a.im.partial_cmp(&b.im).unwrap());
    let expected = [
        (q!(1.0 hertz), q!(-3.0 hertz)),
        (q!(2.0 hertz), q!(0.0 hertz)),
        (q!(1.0 hertz), q!(3.0 hertz)),
    ];
    for (value, (re, im)) in values.into_iter().zip(expected) {
        assert_close(value.re, re);
        assert_close(value.im, im);
    }
}

#[test]
fn eigenvalues_can_be_real_or_complex() {
    assert_eigenvalues_of_spiral(eigenvalues(&spiral()));
}

#[test]
fn eigenvalues_of_the_dynamics_of_a_state_are_frequencies() {
    // An oscillation of 3 rad/s, of an angle, whose kind they do not have
    type State = (Angle, AngularVelocity);
    let a = QMatrix::<Derivative<State>, State, 2, 2>::from_base(Matrix2::new(0.0, 1.0, -9.0, 0.0));
    for value in eigenvalues::<Frequency, _, _, 2, 1>(&a) {
        assert_close(value.re, q!(0.0 hertz));
        assert_close(value.im.abs(), q!(3.0 hertz));
    }
}

#[test]
fn symmetric_eigenvectors_are_orthonormal() {
    let a: Uniform<Length, 3, 3> = qmatrix![
        2.0 meter, 1.0 meter, 0;
        1.0 meter, 3.0 meter, 1.0 meter;
        0, 1.0 meter, 4.0 meter;
    ];
    let (values, vectors) = symmetric_eigen(&a);
    assert_orthonormal(vectors);
    assert_matrix_close(vectors * diagonal_matrix(values) * transpose(&vectors), a);
}

#[test]
fn singular_values_are_in_decreasing_order() {
    let a = qmatrix![0, -3.0 meter; 2.0 meter, 0; 0, 0];
    assert_matrix_close(singular_values(&a), uvector![3.0 meter, 2.0 meter]);
}

#[test]
fn singular_value_factors_multiply_back() {
    let a = qmatrix![1.0 meter, 2.0 meter, 3.0 meter; 4.0 meter, 5.0 meter, 6.0 meter];
    let (u, values, v) = singular_value_decomposition(&a);
    assert_orthonormal(u);
    assert_orthonormal(v);
    assert_matrix_close(values, singular_values(&a));
    assert_matrix_close(u * diagonal_matrix(values) * transpose(&v), a);
}

#[test]
fn schur_factors_multiply_back() {
    let (u, t) = schur(&spiral());
    assert_orthonormal(u);
    assert_matrix_close(u * t * transpose(&u), spiral());
    assert_eigenvalues_of_spiral(quasitriangular_eigenvalues(&t));
}

#[test]
fn hessenberg_factors_multiply_back() {
    let a = qmatrix![
        1.0 meter, 2.0 meter, 3.0 meter;
        4.0 meter, 5.0 meter, 6.0 meter;
        7.0 meter, 8.0 meter, 10.0 meter;
    ];
    let (p, h) = hessenberg(&a);
    assert_orthonormal(p);
    assert_matrix_close(p * h * transpose(&p), a);
    let (lower, _) = bandwidth(&h);
    assert_eq!(lower, 1);
}
