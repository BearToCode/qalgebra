use qalgebra::{
    Length, Uniform,
    linalg::{cholesky, is_lower_triangular, is_upper_triangular, lu, qr, transpose},
    qmatrix,
    si::{area::square_meter, length::meter},
};

use crate::common::assert_matrix_close;

#[test]
fn lu_factors_multiply_back() {
    let a = qmatrix![2.0 square_meter, 3.0 square_meter; 4.0 square_meter, 2.0 square_meter];
    let (l, u, p) = lu(&a);
    assert_matrix_close(l * u, p * a);
    assert!(is_lower_triangular(&l) && is_upper_triangular(&u));
    // The largest pivot of the first column is on the second row
    assert_eq!(p, qmatrix![0, 1.0; 1.0, 0]);
}

#[test]
fn cholesky_factor_multiplies_back() {
    let a = qmatrix![4.0 square_meter, 2.0 square_meter; 2.0 square_meter, 3.0 square_meter];
    let r: Uniform<Length, 2, 2> = cholesky(&a).unwrap();
    assert_matrix_close(transpose(&r) * r, a);
    assert!(is_upper_triangular(&r));
}

#[test]
fn cholesky_needs_a_positive_definite_matrix() {
    let a = qmatrix![1.0 square_meter, 2.0 square_meter; 2.0 square_meter, 1.0 square_meter];
    assert!(cholesky(&a).is_none());
}

#[test]
fn qr_factors_multiply_back() {
    let a = qmatrix![1.0 meter, 2.0 meter; 3.0 meter, 4.0 meter; 5.0 meter, 6.0 meter];
    let (q, r) = qr(&a);
    assert_matrix_close(q * r, a);
    assert_matrix_close(transpose(&q) * q, qmatrix![1.0, 0; 0, 1.0]);
    assert!(is_upper_triangular(&r));
}
