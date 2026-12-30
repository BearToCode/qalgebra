//! `qmatrix!`, `qvector!` and `uvector!`.

use nalgebra::{Matrix2, Vector3};
use qalgebra::{
    Length, QMatrix, QVector, Ratio, Scalar, Time, UVector, Uniform, Velocity, q, qmatrix, qvector,
    si::{
        length::{kilometer, meter},
        ratio::ratio,
        time::second,
        velocity::meter_per_second,
    },
    uvector,
};

type Motion = (Length, Velocity);

#[test]
fn uniform_matrices_have_the_quantity_of_their_units() {
    let height = q!(5.0 meter);
    let a: Uniform<Length, 2, 2> = qmatrix![1.0 kilometer, 0; height, 0.0];
    assert_eq!(a.to_base(), Matrix2::new(1000.0, 0.0, 5.0, 0.0));
}

#[test]
fn matrices_without_units_are_of_ratios() {
    let (number, half): (Scalar, Ratio) = (3.0, q!(0.5 ratio));
    let a: Uniform<Ratio, 2, 2> = qmatrix![1.0, 0; number, half];
    assert_eq!(a.to_base(), Matrix2::new(1.0, 0.0, 3.0, 0.5));
}

#[test]
fn variables_are_not_read_as_axes() {
    let (a, b): (Scalar, Scalar) = (1.0, 2.0);
    assert_eq!(
        qmatrix![a, b; b, a].to_base(),
        Matrix2::new(1.0, 2.0, 2.0, 1.0)
    );
}

#[test]
fn matrices_of_different_quantities_start_with_their_axes() {
    let step: Time = q!(2.0 second);
    let a: QMatrix<Motion, Motion, 2, 2> = qmatrix![Motion, Motion; 1.0, step; 0, 0.5 + 0.5];
    assert_eq!(a.to_base(), Matrix2::new(1.0, 2.0, 0.0, 1.0));
    let b = qmatrix![(Length, Velocity), (Length, Velocity); 1.0, 2.0 second; 0, 1.0];
    assert_eq!(a.to_base(), b.to_base());
}

#[test]
fn vectors_have_the_quantity_of_each_entry() {
    let speed = q!(3.0 meter_per_second);
    let x: QVector<(Length, Velocity, Time), 3> = qvector![1.0 meter, speed, 0.0 second];
    assert_eq!(x.to_base(), Vector3::new(1.0, 3.0, 0.0));
}

#[test]
fn uniform_vectors_have_a_single_quantity() {
    let x: UVector<Length, 3> = uvector![1.0 meter, 0, 2.0 kilometer];
    assert_eq!(x.to_base(), Vector3::new(1.0, 0.0, 2000.0));
    let x: UVector<Ratio, 3> = uvector![1.0, 0, 0.5];
    assert_eq!(x.to_base(), Vector3::new(1.0, 0.0, 0.5));
}

#[test]
fn entries_can_use_variables_of_any_name() {
    let matrix = q!(2.0 second);
    let a = qmatrix![Motion, Motion; 1.0, matrix; 0, 1.0];
    assert_eq!(a.at::<0, 1>(), matrix);
}
