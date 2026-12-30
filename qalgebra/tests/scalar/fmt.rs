use qalgebra::{
    Force, Q, Scalar, q,
    scalar::{
        dimension::{m, s},
        fmt::{BaseUnit, HasUnit},
    },
    si::{
        acceleration::meter_per_second_squared, force::newton, frequency::hertz, ratio::ratio,
        volume::cubic_meter,
    },
};

#[test]
fn quantities_are_written_with_their_base_units() {
    assert_eq!(
        format!("{:?}", q!(9.81 meter_per_second_squared)),
        "9.81 m/s²"
    );
    assert_eq!(format!("{:?}", q!(2.0 newton)), "2.0 kg·m/s²");
    assert_eq!(format!("{:?}", q!(1.5 cubic_meter)), "1.5 m³");
}

#[test]
fn units_without_a_numerator_are_reciprocals() {
    assert_eq!(format!("{:?}", q!(3.0 hertz)), "3.0 1/s");
    let quantity = Q::<m<-1, s<-12>>>::from_base(1.0);
    assert_eq!(format!("{quantity:?}"), "1.0 1/(m·s¹²)");
}

#[test]
fn ratios_are_plain_numbers() {
    assert_eq!(format!("{:?}", q!(0.5 ratio)), "0.5");
}

#[test]
fn the_precision_applies_to_the_value() {
    assert_eq!(
        format!("{:.1?}", q!(9.81 meter_per_second_squared)),
        "9.8 m/s²"
    );
}

#[test]
fn units_divide() {
    let newton_unit = <Force as HasUnit>::UNIT;
    assert_eq!(newton_unit.over(newton_unit), <Scalar as HasUnit>::UNIT);
    assert_eq!(
        BaseUnit::default().over(newton_unit).to_string(),
        "s²/(kg·m)"
    );
}
