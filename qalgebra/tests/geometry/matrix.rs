use nalgebra::Matrix2;
use qalgebra::{
    AngularMomentum, AngularVelocity, Frequency, Length, MomentOfInertia, QMatrix, Scalar, Time,
    Torque, UVector, Uniform, Velocity, q, qmatrix,
    si::{
        angular_momentum::kilogram_square_meter_per_second, angular_velocity::radian_per_second,
        force::newton, frequency::hertz, length::meter, moment_of_inertia::kilogram_square_meter,
        time::second, torque::newton_meter,
    },
    uvector,
};

type Motion = (Length, Velocity);

#[test]
fn matrices_wrap_their_base_values() {
    let base = Matrix2::new(1.0, 2.0, 3.0, 4.0);
    assert_eq!(
        QMatrix::<Motion, Motion, 2, 2>::from_base(base).to_base(),
        base
    );
    assert_eq!(
        QMatrix::<Motion, Motion, 2, 2>::zeros().to_base(),
        Matrix2::zeros()
    );
}

#[test]
fn uniform_matrices_are_built_by_rows() {
    let a = Uniform::from_rows([
        [q!(1.0 meter), q!(2.0 meter)],
        [q!(3.0 meter), q!(4.0 meter)],
    ]);
    assert_eq!(a.to_base(), Matrix2::new(1.0, 2.0, 3.0, 4.0));
}

#[test]
fn entries_have_the_quantity_of_their_row_and_column() {
    let a = QMatrix::<Motion, Motion, 2, 2>::zeros()
        .with::<0, 1>(q!(2.0 second))
        .with::<1, 0>(q!(3.0 hertz));
    let step: Time = a.at::<0, 1>();
    let rate: Frequency = a.at::<1, 0>();
    assert_eq!((step, rate), (q!(2.0 second), q!(3.0 hertz)));
    assert_eq!(a.to_base(), Matrix2::new(0.0, 2.0, 3.0, 0.0));
}

#[test]
fn entries_are_set_in_place() {
    let mut a = QMatrix::<Motion, Motion, 2, 2>::zeros();
    a.set::<0, 1>(q!(2.0 second));
    assert_eq!(*a.as_base(), Matrix2::new(0.0, 2.0, 0.0, 0.0));
}

#[test]
fn matrices_are_laid_out_as_their_base_values() {
    type Matrix = QMatrix<Motion, Motion, 2, 2>;
    assert_eq!(size_of::<Matrix>(), size_of::<Matrix2<Scalar>>());
    assert_eq!(align_of::<Matrix>(), align_of::<Matrix2<Scalar>>());
}

#[test]
fn uniform_matrices_act_on_a_quantity() {
    let inertia: Uniform<MomentOfInertia, 2, 2> = qmatrix![
        1.0 kilogram_square_meter, 0;
        0, 4.0 kilogram_square_meter;
    ];
    let omega: UVector<AngularVelocity, 2> = uvector![3.0 radian_per_second, 2.0 radian_per_second];
    let momentum: UVector<AngularMomentum, 2> = inertia.acting_on() * omega;
    let expected = uvector![
        3.0 kilogram_square_meter_per_second,
        8.0 kilogram_square_meter_per_second,
    ];
    assert_eq!(momentum, expected);
}

#[test]
fn entries_convert_to_another_kind() {
    let torque: UVector<Torque, 2> = (q!(2.0 meter) * uvector![3.0 newton, 4.0 newton]).convert();
    assert_eq!(torque, uvector![6.0 newton_meter, 8.0 newton_meter]);
}

#[test]
fn matrices_of_any_axes_clone() {
    fn duplicate<T: Clone>(value: &T) -> T {
        value.clone()
    }
    let a = qmatrix![Motion, Motion; 1.0, 2.0 second; 0, 1.0];
    assert_eq!(duplicate(&a), a);
}

#[test]
fn matrices_are_equal_if_all_their_entries_are() {
    let a = qmatrix![1.0 meter, 2.0 meter];
    assert_eq!(a, qmatrix![1.0 meter, 2.0 meter]);
    assert_ne!(a, qmatrix![1.0 meter, 3.0 meter]);
}
