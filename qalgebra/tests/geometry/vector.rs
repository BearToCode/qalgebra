use qalgebra::{
    Angle, Length, Mass, QVector, QVector1, QVector2, QVector3, QVector4, Ratio, Same, Time,
    UVector, UVector1, UVector2, UVector3, UVector4, Uniform, Velocity,
    geometry::vector::{appends::Append, slice::Slice},
    q, qmatrix, qvector,
    si::{angle::radian, length::meter, mass::kilogram, time::second, velocity::meter_per_second},
    uvector,
};

use crate::common::assert_same_type;

#[test]
fn entries_keep_their_kind() {
    let x = qvector![1.0 radian, 2.0 meter];
    let angle: Angle = x.get::<0>();
    assert_eq!(angle, q!(1.0 radian));
}

#[test]
fn sized_vectors_name_their_entries() {
    let (a, b) = (q!(1.0 meter), q!(2.0 meter_per_second));
    let (c, d) = (q!(3.0 second), q!(4.0 kilogram));

    assert_eq!(QVector1::<(Length,)>::new(a).x(), a);
    let v = QVector2::<(Length, Velocity)>::new(a, b);
    assert_eq!((v.x(), v.y()), (a, b));
    let v = QVector3::<(Length, Velocity, Time)>::new(a, b, c);
    assert_eq!((v.x(), v.y(), v.z()), (a, b, c));
    let v = QVector4::<(Length, Velocity, Time, Mass)>::new(a, b, c, d);
    assert_eq!((v.x(), v.y(), v.z(), v.w()), (a, b, c, d));
}

#[test]
fn unit_vectors_are_along_their_axis() {
    assert_eq!(UVector1::<Ratio>::X, uvector![1.0]);
    assert_eq!(UVector2::<Ratio>::Y, uvector![0, 1.0]);
    assert_eq!(UVector3::<Ratio>::Z, uvector![0, 0, 1.0]);
    assert_eq!(UVector4::<Ratio>::W, uvector![0, 0, 0, 1.0]);
}

#[test]
fn vectors_are_built_from_arrays_and_tuples() {
    let (a, b) = (q!(1.0 meter), q!(2.0 meter));
    assert_eq!(UVector::from([a, b]), UVector2::<Length>::new(a, b));

    let v = q!(3.0 meter_per_second);
    assert_eq!(
        QVector::from((a, v)),
        QVector2::<(Length, Velocity)>::new(a, v),
    );
}

#[test]
fn tuples_of_a_single_quantity_become_uniform() {
    let mixed: QVector<(Length, Length), 2> = qvector![1.0 meter, 2.0 meter];
    assert_eq!(UVector::from(mixed), uvector![1.0 meter, 2.0 meter]);
}

#[test]
fn uniform_vectors_are_uniform_columns() {
    let vector: UVector<Length, 2> = uvector![1.0 meter, 2.0 meter];
    let column: Uniform<Length, 2, 1> = qmatrix![1.0 meter; 2.0 meter];
    assert_eq!(Uniform::from(vector), column);
    assert_eq!(UVector::from(column), vector);
}

#[test]
fn slices_have_a_run_of_the_quantities() {
    type State = (Length, Velocity, Time);
    assert_same_type::<<State as Slice<1, 2>>::Vector, QVector<(Velocity, Time), 2>>();
    assert_same_type::<<Same<Length> as Slice<4, 3>>::Vector, UVector<Length, 3>>();
}

#[test]
fn appending_joins_the_quantities() {
    type Joined = <(Length, Velocity) as Append<(Time,)>>::Vector;
    assert_same_type::<Joined, QVector<(Length, Velocity, Time), 3>>();
}
