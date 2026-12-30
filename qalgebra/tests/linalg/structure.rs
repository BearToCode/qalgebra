use qalgebra::{
    Length, Uniform,
    linalg::{
        bandwidth, is_banded, is_diagonal, is_lower_triangular, is_skew_symmetric, is_symmetric,
        is_upper_triangular, lower_triangle, upper_triangle,
    },
    qmatrix,
    si::length::meter,
};

/// A matrix with zeros in some places, but of no special structure.
fn matrix() -> Uniform<Length, 3, 3> {
    qmatrix![
        1.0 meter, 2.0 meter, 0;
        0, 3.0 meter, 4.0 meter;
        5.0 meter, 0, 6.0 meter;
    ]
}

#[test]
fn bandwidths_reach_the_farthest_entries() {
    let a = matrix();
    assert_eq!(bandwidth(&a), (2, 1));
    assert!(is_banded(&a, 2, 1));
    assert!(!is_banded(&a, 1, 1) && !is_banded(&a, 2, 0));
}

#[test]
fn triangles_are_cut_at_a_diagonal() {
    let lower = qmatrix![1.0 meter, 0, 0; 0, 3.0 meter, 0; 5.0 meter, 0, 6.0 meter];
    assert_eq!(lower_triangle(&matrix(), 0), lower);
    assert_eq!(lower_triangle(&matrix(), 1), matrix());
    let corner = qmatrix![0, 0, 0; 0, 0, 0; 5.0 meter, 0, 0];
    assert_eq!(lower_triangle(&matrix(), -2), corner);

    let upper = qmatrix![1.0 meter, 2.0 meter, 0; 0, 3.0 meter, 4.0 meter; 0, 0, 6.0 meter];
    assert_eq!(upper_triangle(&matrix(), 0), upper);
    assert_eq!(upper_triangle(&matrix(), -2), matrix());
    let above = qmatrix![0, 2.0 meter, 0; 0, 0, 4.0 meter; 0, 0, 0];
    assert_eq!(upper_triangle(&matrix(), 1), above);
}

#[test]
fn triangular_and_diagonal_matrices() {
    let a = matrix();
    let (lower, upper) = (lower_triangle(&a, 0), upper_triangle(&a, 0));
    assert!(is_lower_triangular(&lower) && !is_lower_triangular(&a));
    assert!(is_upper_triangular(&upper) && !is_upper_triangular(&a));
    assert!(is_diagonal(&lower_triangle(&upper, 0)) && !is_diagonal(&lower));
}

#[test]
fn symmetric_matrices() {
    let symmetric = qmatrix![1.0 meter, 2.0 meter; 2.0 meter, 1.0 meter];
    let skew_symmetric = qmatrix![0, 2.0 meter; -2.0 meter, 0];
    assert!(is_symmetric(&symmetric) && !is_symmetric(&skew_symmetric));
    assert!(is_skew_symmetric(&skew_symmetric) && !is_skew_symmetric(&symmetric));
}
