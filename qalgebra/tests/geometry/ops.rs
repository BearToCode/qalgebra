use qalgebra::{
    Acceleration, Area, Length, QMatrix, QVector, Uniform, Velocity, q, qmatrix, qvector,
    si::{
        acceleration::meter_per_second_squared, area::square_meter, length::meter, time::second,
        velocity::meter_per_second,
    },
    uvector,
};

type Motion = (Length, Velocity);

fn lengths() -> Uniform<Length, 2, 2> {
    qmatrix![1.0 meter, 2.0 meter; 3.0 meter, 4.0 meter]
}

/// The transition of a uniform motion, by two seconds.
fn transition() -> QMatrix<Motion, Motion, 2, 2> {
    qmatrix![Motion, Motion; 1.0, 2.0 second; 0, 1.0]
}

#[test]
fn matrices_add_up() {
    let a = lengths();
    let doubled = qmatrix![2.0 meter, 4.0 meter; 6.0 meter, 8.0 meter];
    assert_eq!(a + a, doubled);
    assert_eq!(doubled - a, a);
    assert_eq!(a + -a, Uniform::zeros());

    let mut sum = a;
    sum += doubled;
    sum -= a;
    assert_eq!(sum, doubled);
}

#[test]
fn plain_numbers_scale() {
    let a = lengths();
    assert_eq!(a * 2.0, a + a);
    assert_eq!(2.0 * a, a + a);
    assert_eq!((a + a) / 2.0, a);

    let mut scaled = a;
    scaled *= 4.0;
    scaled /= 2.0;
    assert_eq!(scaled, a + a);
}

#[test]
fn quantities_scale_the_rows() {
    let rates = qvector![6.0 meter_per_second, 4.0 meter_per_second_squared];
    let step = q!(2.0 second);
    let change: QVector<Motion, 2> = rates * step;
    assert_eq!(change, qvector![12.0 meter, 8.0 meter_per_second]);
    assert_eq!(step * rates, change);
    let back: QVector<(Velocity, Acceleration), 2> = change / step;
    assert_eq!(back, rates);
}

#[test]
fn products_cancel_the_inner_quantities() {
    let x = qvector![1.0 meter, 3.0 meter_per_second];
    assert_eq!(transition() * x, qvector![7.0 meter, 3.0 meter_per_second]);
    let twice = qmatrix![Motion, Motion; 1.0, 4.0 second; 0, 1.0];
    assert_eq!(transition() * transition(), twice);
}

#[test]
fn products_of_uniform_matrices_multiply_their_quantities() {
    let areas: Uniform<Area, 2, 2> = lengths() * lengths();
    let expected = qmatrix![
        7.0 square_meter, 10.0 square_meter;
        15.0 square_meter, 22.0 square_meter;
    ];
    assert_eq!(areas, expected);
}

#[test]
fn uniform_matrices_are_indexed_by_row_and_column() {
    let mut a = lengths();
    assert_eq!(a[(0, 1)], q!(2.0 meter));
    a[(0, 1)] = q!(5.0 meter);
    assert_eq!(a, qmatrix![1.0 meter, 5.0 meter; 3.0 meter, 4.0 meter]);
}

#[test]
fn uniform_vectors_are_indexed_by_row() {
    let mut x = uvector![1.0 meter, 2.0 meter];
    assert_eq!(x[1], q!(2.0 meter));
    x[1] += q!(3.0 meter);
    assert_eq!(x, uvector![1.0 meter, 5.0 meter]);
}

#[test]
#[allow(clippy::op_ref)] // Borrowing is what it tests
fn borrowed_operands_give_the_same_results() {
    let (a, step) = (lengths(), q!(2.0 second));
    let doubled = a + a;
    assert_eq!([&a + &a, &a + a, a + &a], [doubled; 3]);
    assert_eq!([&doubled - &a, &doubled - a, doubled - &a], [a; 3]);
    assert_eq!([&a * 2.0, 2.0 * &a, -&(a * -2.0)], [doubled; 3]);
    assert_eq!(&doubled / 2.0, a);
    assert_eq!([&a * step, step * &a], [a * step; 2]);
    assert_eq!(&a / step, a / step);
    assert_eq!([&a * &a, &a * a, a * &a], [a * a; 3]);

    let (f, x) = (transition(), qvector![1.0 meter, 3.0 meter_per_second]);
    assert_eq!([&f * &x, &f * x, f * &x], [f * x; 3]);

    let mut sum = a;
    sum += &doubled;
    sum -= &a;
    assert_eq!(sum, doubled);
}
