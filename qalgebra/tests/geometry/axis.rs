//! The axes are only types, so these tests check the types that the traits give.

use qalgebra::{
    Acceleration, Angle, AngularAcceleration, AngularVelocity, Area, Axis, Derivative, Frequency,
    Inverse, Length, Product, Quotient, Ratio, ReciprocalLength, Same, Scalar, Time, Velocity,
    geometry::{
        axis::{
            diagonal::Diagonal,
            indexing::{At, Entry},
            list::Listed,
            marker::Free,
            relation::{Homogeneous, SameSpace},
        },
        vector::Unit,
    },
};

use crate::common::assert_same_type;

type Motion = (Length, Velocity);

#[test]
fn inverting_twice_gives_the_same_axis() {
    assert_same_type::<<Motion as Axis<2>>::Inv, Inverse<Motion>>();
    assert_same_type::<<Inverse<Motion> as Axis<2>>::Inv, Motion>();
    assert_same_type::<<Same<Length> as Axis<9>>::Inv, Inverse<Same<Length>>>();
}

#[test]
fn axes_are_indexed_by_type() {
    assert_same_type::<<Motion as At<1>>::Q, Velocity>();
    assert_same_type::<<Same<Length> as At<7>>::Q, Length>();
    assert_same_type::<<Inverse<Motion> as At<0>>::Q, ReciprocalLength>();
}

#[test]
fn entries_are_rows_over_columns() {
    assert_same_type::<<Motion as Entry<Motion, 0, 1>>::Q, Time>();
    assert_same_type::<<Motion as Entry<Motion, 1, 0>>::Q, Frequency>();
}

#[test]
fn single_quantities_are_listed_as_tuples() {
    assert_same_type::<<Same<Length> as Listed<3>>::List, (Length, Length, Length)>();
    assert_same_type::<<Motion as Listed<2>>::List, Motion>();
}

#[test]
fn diagonals_have_the_quantities_of_their_entries() {
    assert_same_type::<<Same<Length> as Diagonal<Free, 2>>::Axis, Same<Length>>();
    assert_same_type::<<Same<Length> as Diagonal<Same<Time>, 2>>::Axis, Same<Velocity>>();
    assert_same_type::<<Same<Length> as Diagonal<Inverse<Same<Length>>, 2>>::Axis, Same<Area>>();
    assert_same_type::<<Motion as Diagonal<Same<Time>, 2>>::Axis, (Velocity, Acceleration)>();
    assert_same_type::<<Inverse<Motion> as Diagonal<Inverse<Motion>, 2>>::Axis, (Ratio, Ratio)>();
}

#[test]
fn arithmetic_applies_to_each_quantity() {
    assert_same_type::<Quotient<Motion, Time>, (Velocity, Acceleration)>();
    assert_same_type::<Product<(Velocity, Acceleration), Time>, Motion>();
    assert_same_type::<Quotient<Same<Length>, Time>, Same<Velocity>>();
    assert_same_type::<Product<Same<Velocity>, Time>, Same<Length>>();
    assert_same_type::<Product<Free, Length>, Same<Length>>();
}

#[test]
fn arithmetic_on_reciprocals_is_the_opposite() {
    type Rates = (Velocity, Acceleration);
    assert_same_type::<Product<Inverse<Motion>, Time>, Inverse<Rates>>();
    assert_same_type::<Quotient<Inverse<Rates>, Time>, Inverse<Motion>>();
}

#[test]
fn plain_numbers_keep_the_quantity() {
    assert_same_type::<Quotient<Length, Scalar>, Length>();
    assert_same_type::<Product<Length, Scalar>, Length>();
    assert_same_type::<Product<Scalar, Length>, Length>();
    assert_same_type::<Quotient<Scalar, Time>, Frequency>();
}

#[test]
fn derivatives_keep_the_kind_of_angles() {
    type Attitude = (Angle, AngularVelocity);
    assert_same_type::<Derivative<Attitude>, (AngularVelocity, AngularAcceleration)>();
}

#[test]
fn homogeneous_matrices_have_a_single_quantity() {
    assert_same_type::<<Same<Length> as Homogeneous<Free>>::Q, Length>();
    assert_same_type::<<Same<Length> as Homogeneous<Same<Time>>>::Q, Velocity>();
    // A vector keeps its kind
    assert_same_type::<<Same<Angle> as Homogeneous<Unit>>::Q, Angle>();
}

#[test]
fn endomorphisms_map_a_space_to_itself() {
    fn assert_same_space<Rows: SameSpace<Cols>, Cols>() {}
    assert_same_space::<Motion, Motion>();
    assert_same_space::<Same<Ratio>, Free>();
}
