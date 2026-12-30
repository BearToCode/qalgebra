use qalgebra::{
    AngularVelocity, Area, Length, Ratio, Uniform, Volume,
    linalg::{
        Norm, condition_number, determinant, norm, norm_with, rank, reciprocal_condition_number,
        trace, vector_norms,
    },
    q, qmatrix,
    si::{
        angular_velocity::radian_per_second, area::square_meter, length::meter, volume::cubic_meter,
    },
    uvector,
};

use crate::common::{assert_close, assert_matrix_close};

fn lengths() -> Uniform<Length, 2, 2> {
    qmatrix![3.0 meter, 0; -4.0 meter, 5.0 meter]
}

#[test]
fn norms_of_a_matrix() {
    let a = lengths();
    assert_close(norm_with(&a, Norm::One), q!(7.0 meter));
    assert_close(norm_with(&a, Norm::Infinity), q!(9.0 meter));
    assert_close(
        norm_with(&a, Norm::Frobenius).powi::<2>(),
        q!(50.0 square_meter),
    );
    // The squares of the singular values are 45 and 5
    assert_close(norm_with(&a, Norm::Two).powi::<2>(), q!(45.0 square_meter));
    assert_eq!(norm(&a), norm_with(&a, Norm::Two));
}

#[test]
fn norms_of_a_vector() {
    let r = uvector![3.0 meter, -4.0 meter];
    assert_close(norm_with(&r, Norm::One), q!(7.0 meter));
    assert_close(norm_with(&r, Norm::Two), q!(5.0 meter));
    assert_close(norm_with(&r, Norm::Frobenius), q!(5.0 meter));
    assert_close(norm_with(&r, Norm::Infinity), q!(4.0 meter));
}

#[test]
fn norms_of_a_vector_keep_its_kind() {
    let speed: AngularVelocity = norm(&uvector![3.0 radian_per_second, 4.0 radian_per_second]);
    assert_close(speed, q!(5.0 radian_per_second));
}

#[test]
fn norms_of_each_column() {
    let a = lengths();
    assert_matrix_close(vector_norms(&a, Norm::One), uvector![7.0 meter, 5.0 meter]);
    assert_matrix_close(vector_norms(&a, Norm::Two), uvector![5.0 meter, 5.0 meter]);
    assert_matrix_close(
        vector_norms(&a, Norm::Infinity),
        uvector![4.0 meter, 5.0 meter],
    );
}

#[test]
fn condition_numbers() {
    let a = qmatrix![2.0 meter, 0; 0, 4.0 meter];
    assert_close(Ratio::from(condition_number(&a)), Ratio::from(2.0));
    assert_close(
        Ratio::from(reciprocal_condition_number(&a)),
        Ratio::from(0.5),
    );

    let singular = qmatrix![1.0 meter, 2.0 meter; 2.0 meter, 4.0 meter];
    assert_eq!(reciprocal_condition_number(&singular), 0.0);
}

#[test]
fn determinants_are_of_a_power_of_the_quantity() {
    let area: Area = determinant(&lengths());
    assert_close(area, q!(15.0 square_meter));

    let a = qmatrix![1.0 meter, 0, 0; 0, 2.0 meter, 0; 0, 0, 3.0 meter];
    let volume: Volume = determinant(&a);
    assert_close(volume, q!(6.0 cubic_meter));
}

#[test]
fn traces_keep_the_quantity() {
    assert_eq!(trace(&lengths()), q!(8.0 meter));
}

#[test]
fn ranks_count_the_independent_rows() {
    assert_eq!(rank(&qmatrix![1.0, 2.0; 2.0, 4.0]), 1);
    assert_eq!(rank(&qmatrix![1.0, 2.0, 3.0; 4.0, 5.0, 6.0]), 2);
    assert_eq!(
        rank(&qmatrix![1.0, 2.0, 3.0; 4.0, 5.0, 6.0; 7.0, 8.0, 9.0]),
        2
    );
}
