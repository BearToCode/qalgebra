use nalgebra::{Matrix2, Matrix3x2, RowVector2};
use qalgebra::{
    AngularAcceleration, Length, QMatrix, QVector, Ratio, Same, Time, UVector, Velocity,
    linalg::{
        Triangle, inverse, least_squares, minimum_norm_least_squares, pseudo_inverse, solve,
        solve_positive_definite, solve_right, solve_triangular,
    },
    qmatrix, qvector,
    si::{
        angular_acceleration::radian_per_second_squared, length::meter,
        moment_of_inertia::kilogram_square_meter, time::second, torque::newton_meter,
        velocity::meter_per_second,
    },
    uvector,
};

use crate::common::assert_matrix_close;

type Unknowns = (Length, Time);
type Motion = (Length, Velocity);

/// A symmetric positive definite matrix, in base units.
fn system() -> QMatrix<Motion, Unknowns, 2, 2> {
    QMatrix::from_base(Matrix2::new(4.0, 1.0, 1.0, 3.0))
}

fn solution() -> QVector<Unknowns, 2> {
    qvector![1.0 meter, 2.0 second]
}

#[test]
fn every_solver_finds_the_solution() {
    let (a, x) = (system(), solution());
    let b: QVector<Motion, 2> = a * x;
    assert_matrix_close(solve(&a, &b).unwrap(), x);
    assert_matrix_close(solve_positive_definite(&a, &b).unwrap(), x);
    assert_matrix_close(least_squares(&a, &b).unwrap(), x);
    assert_matrix_close(minimum_norm_least_squares(&a, &b), x);
    assert_matrix_close(inverse(&a).unwrap() * b, x);
    assert_matrix_close(pseudo_inverse(&a) * b, x);
}

#[test]
fn solving_from_the_right() {
    let a = system();
    let x = QMatrix::<Same<Ratio>, Motion, 1, 2>::from_base(RowVector2::new(1.0, 2.0));
    assert_matrix_close(solve_right(&a, &(x * a)).unwrap(), x);
}

#[test]
fn triangular_solvers_read_only_their_triangle() {
    let a = QMatrix::<Motion, Unknowns, 2, 2>::from_base(Matrix2::new(2.0, 1.0, 3.0, 4.0));
    let b = qvector![2.0 meter, 8.0 meter_per_second];
    let lower = solve_triangular(&a, &b, Triangle::Lower).unwrap();
    assert_matrix_close(lower, qvector![1.0 meter, 1.25 second]);
    let upper = solve_triangular(&a, &b, Triangle::Upper).unwrap();
    assert_matrix_close(upper, qvector![0.0 meter, 2.0 second]);
}

#[test]
fn singular_systems_have_no_solution() {
    let a = qmatrix![1.0, 2.0; 2.0, 4.0].acting_on::<Length>();
    let b = uvector![1.0 meter, 1.0 meter];
    assert!(solve(&a, &b).is_none());
    assert!(solve_right(&a, &a).is_none());
    assert!(solve_positive_definite(&-a, &b).is_none());
    assert!(inverse(&a).is_none());

    let zeros = a - a;
    assert!(solve_triangular(&zeros, &b, Triangle::Lower).is_none());
    assert!(least_squares(&zeros, &b).is_none());
}

#[test]
fn singular_systems_have_a_solution_of_minimum_norm() {
    // Both equations are x + 2y = 1, and the closest point of the line to the origin solves them
    let a = qmatrix![1.0, 2.0; 2.0, 4.0].acting_on::<Length>();
    let b = uvector![1.0 meter, 2.0 meter];
    let closest = uvector![0.2 meter, 0.4 meter];
    assert_matrix_close(minimum_norm_least_squares(&a, &b), closest);
    assert_matrix_close(pseudo_inverse(&a) * b, closest);
}

#[test]
fn least_squares_fits_a_line() {
    // The closest line to the points (0, 1), (1, 3) and (2, 8), of the time and the position
    let a = QMatrix::<Same<Length>, Motion, 3, 2>::from_base(Matrix3x2::new(
        1.0, 0.0, 1.0, 1.0, 1.0, 2.0,
    ));
    let positions = uvector![1.0 meter, 3.0 meter, 8.0 meter];
    let line: QVector<Motion, 2> = least_squares(&a, &positions).unwrap();
    assert_matrix_close(line, qvector![0.5 meter, 3.5 meter_per_second]);
}

#[test]
fn inverses_swap_rows_and_columns() {
    let a = QMatrix::<Motion, Unknowns, 2, 2>::from_base(Matrix2::new(1.0, 0.0, 0.0, 2.0));
    let inverted: QMatrix<Unknowns, Motion, 2, 2> = inverse(&a).unwrap();
    assert_eq!(inverted.to_base(), Matrix2::new(1.0, 0.0, 0.0, 0.5));
}

#[test]
fn solutions_keep_the_kind_of_angles() {
    let inertia = qmatrix![1.0 kilogram_square_meter, 0; 0, 4.0 kilogram_square_meter];
    let torque = uvector![0, 8.0 newton_meter];
    let acceleration: UVector<AngularAcceleration, 2> =
        solve(&inertia.acting_on(), &torque).unwrap();
    assert_eq!(acceleration, uvector![0, 2.0 radian_per_second_squared]);
}
