use nalgebra::Matrix2;
use qalgebra::{
    Area, Length, QMatrix, Ratio, Scalar, SpecificAngularMomentum, Time, UVector3, UVector4,
    Uniform, Velocity,
    linalg::{
        cross, dot, hamilton_product, kronecker_product, matrix_exponential, matrix_power,
        transpose,
    },
    q, qmatrix,
    si::{
        angle::radian, area::square_meter, length::meter,
        specific_angular_momentum::square_meter_per_second, time::second,
        velocity::meter_per_second,
    },
    uvector,
};

use crate::common::{assert_close, assert_matrix_close};

type Motion = (Length, Velocity);

/// The transition of a uniform motion, by one second.
fn transition() -> QMatrix<Motion, Motion, 2, 2> {
    qmatrix![Motion, Motion; 1.0, 1.0 second; 0, 1.0]
}

#[test]
fn transposes_of_uniform_matrices_keep_their_quantity() {
    let row = qmatrix![1.0 meter, 2.0 meter, 3.0 meter];
    let column: Uniform<Length, 3, 1> = transpose(&row);
    assert_eq!(column, qmatrix![1.0 meter; 2.0 meter; 3.0 meter]);
}

#[test]
fn transposing_twice_gives_the_same_type_back() {
    let flipped = transpose(&transition());
    // Length / velocity, written as the reciprocal of a velocity over that of a length
    let step: Time = flipped.at::<1, 0>();
    assert_eq!(step, q!(1.0 second));
    let back: QMatrix<Motion, Motion, 2, 2> = transpose(&flipped);
    assert_eq!(back, transition());
}

#[test]
fn powers_repeat_the_matrix() {
    let steps = |n| matrix_power(&transition(), n).unwrap().to_base();
    assert_eq!(steps(0), Matrix2::identity());
    for n in 1..=12 {
        assert_eq!(steps(n), Matrix2::new(1.0, n as Scalar, 0.0, 1.0));
    }
    assert_eq!(steps(5), Matrix2::new(1.0, 5.0, 0.0, 1.0));
    assert_eq!(steps(-2), Matrix2::new(1.0, -2.0, 0.0, 1.0));
}

#[test]
fn singular_matrices_have_no_negative_powers() {
    let a = qmatrix![1.0, 1.0; 1.0, 1.0];
    assert!(matrix_power(&a, -1).is_none());
    assert_eq!(matrix_power(&a, 2).unwrap(), qmatrix![2.0, 2.0; 2.0, 2.0]);
}

#[test]
fn exponentials_are_transitions() {
    // x' = v, for one second
    let a = qmatrix![Motion, Motion; 0, 1.0 second; 0, 0];
    assert_matrix_close(matrix_exponential(&a), transition());
}

#[test]
fn exponentials_of_skew_symmetric_matrices_are_rotations() {
    let (sin, cos) = q!(0.5 radian).sin_cos();
    let rotation = matrix_exponential(&qmatrix![0, -0.5; 0.5, 0]);
    assert_matrix_close(rotation, qmatrix![cos, -sin; sin, cos]);
}

#[test]
fn kronecker_products_are_made_of_blocks() {
    let a = qmatrix![1.0 meter, 2.0 meter];
    let b = qmatrix![3.0 meter; 4.0 meter];
    let blocks: Uniform<Area, 2, 2> = kronecker_product(&a, &b);
    let expected = qmatrix![
        3.0 square_meter, 6.0 square_meter;
        4.0 square_meter, 8.0 square_meter;
    ];
    assert_eq!(blocks, expected);
}

#[test]
fn hamilton_products_follow_the_rules_of_the_imaginary_units() {
    type Units = UVector4<Ratio>;
    let (i, j, k, one) = (Units::X, Units::Y, Units::Z, Units::W);
    assert_eq!(hamilton_product(&i, &j), k);
    assert_eq!(hamilton_product(&j, &k), i);
    assert_eq!(hamilton_product(&k, &i), j);
    assert_eq!(hamilton_product(&j, &i), -k);
    assert_eq!(hamilton_product(&i, &i), -one);
    assert_eq!(hamilton_product(&one, &k), k);
    assert_eq!(hamilton_product(&k, &one), k);
}

#[test]
fn hamilton_products_multiply_the_quantities() {
    let q = uvector![1.0 meter, 0, 0, 2.0 meter];
    let p = uvector![0, 3.0 meter, 0, 1.0 meter];
    let product: UVector4<Area> = hamilton_product(&q, &p);
    let expected = uvector![1.0 square_meter, 6.0 square_meter, 3.0 square_meter, 2.0 square_meter];
    assert_eq!(product, expected);
}

#[test]
fn dot_products_multiply_the_quantities() {
    let r = uvector![1.0 meter, 2.0 meter, 3.0 meter];
    let area: Area = dot(&r, &r);
    assert_close(area, q!(14.0 square_meter));
}

#[test]
fn cross_products_are_perpendicular() {
    let r = uvector![1.0 meter, 2.0 meter, 3.0 meter];
    let v = uvector![0, 1.0 meter_per_second, 4.0 meter_per_second];
    let h: UVector3<SpecificAngularMomentum> = cross(&r, &v);
    let expected = uvector![
        5.0 square_meter_per_second,
        -4.0 square_meter_per_second,
        1.0 square_meter_per_second,
    ];
    assert_matrix_close(h, expected);
    assert_eq!(dot(&h, &r).value, 0.0);
}
