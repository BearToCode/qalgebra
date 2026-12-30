use qalgebra::{
    Length, QMatrix, Velocity,
    linalg::transpose,
    qmatrix, qvector,
    si::{
        length::{kilometer, meter},
        time::second,
        velocity::meter_per_second,
    },
};

type Motion = (Length, Velocity);

#[test]
fn uniform_matrices_repeat_their_unit() {
    let a = qmatrix![1.0 meter, 2.5 meter; 3.0 kilometer, -4.0 meter];
    let table = [
        "[    1.0 m   2.5 m ]", //
        "[ 3000.0 m  -4.0 m ]",
    ];
    assert_eq!(a.to_string(), table.join("\n"));
}

#[test]
fn entries_have_their_own_unit() {
    let a = qmatrix![Motion, Motion; 1.0, 2.0 second; 0, 1.0];
    let table = [
        "[ 1.00      2.00 s ]", //
        "[ 0.00 1/s  1.00   ]",
    ];
    assert_eq!(format!("{a:.2}"), table.join("\n"));
}

#[test]
fn transposing_moves_the_units() {
    let a = transpose(&qmatrix![Motion, Motion; 1.0, 2.0 second; 0, 1.0]);
    let table = [
        "[ 1.0    0.0 1/s ]", //
        "[ 2.0 s  1.0     ]",
    ];
    assert_eq!(a.to_string(), table.join("\n"));
}

#[test]
fn vectors_are_columns() {
    let x = qvector![1.0 meter, 20.0 meter_per_second];
    let table = [
        "[  1.0 m   ]", //
        "[ 20.0 m/s ]",
    ];
    assert_eq!(x.to_string(), table.join("\n"));
}

#[test]
fn debug_leaves_the_units_out() {
    let a = qmatrix![1.0 meter, 2.5 meter];
    assert_eq!(format!("{a:?}"), "[ 1.0  2.5 ]");
}

#[test]
fn generic_types_with_a_matrix_derive_debug() {
    #[derive(Debug)]
    #[allow(dead_code)]
    struct Gain<Y, X, const M: usize, const N: usize>(QMatrix<Y, X, M, N>);

    let uniform = Gain(qmatrix![1.0 meter, 2.5 meter]);
    assert_eq!(format!("{uniform:?}"), "Gain([ 1.0  2.5 ])");
    let reciprocal = Gain(transpose(&qmatrix![(Length,), (Velocity,); 2.0 second]));
    assert_eq!(format!("{reciprocal:?}"), "Gain([ 2.0 ])");
}
