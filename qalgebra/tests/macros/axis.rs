use qalgebra::{Length, Time, Velocity, axis};

use crate::common::assert_same_type;

#[test]
fn runs_repeat_their_quantity() {
    assert_same_type::<axis![Length: 2, Time: 1], (Length, Length, Time)>();
}

#[test]
fn quantities_alone_are_runs_of_one() {
    assert_same_type::<axis![Length, Velocity: 2, Time], (Length, Velocity, Velocity, Time)>();
}
