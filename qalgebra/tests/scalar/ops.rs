use qalgebra::{
    Angle, Area, Frequency, Length, Ratio, TemperatureInterval, ThermodynamicTemperature, Velocity,
    q,
    si::{
        angle::radian, area::square_meter, frequency::hertz, length::meter, ratio::ratio,
        temperature_interval, thermodynamic_temperature::kelvin, time::second,
        velocity::meter_per_second,
    },
};

#[test]
fn quantities_compare_by_value() {
    assert!(q!(1.0 meter) < q!(2.0 meter));
    assert!(q!(1.0 meter) != q!(2.0 meter));
    assert_eq!(
        q!(1.0 meter).partial_cmp(&Length::from_base(f64::NAN as _)),
        None
    );
}

#[test]
fn quantities_add_up() {
    assert_eq!(q!(1.0 meter) + q!(2.0 meter), q!(3.0 meter));
    assert_eq!(q!(1.0 meter) - q!(2.0 meter), q!(-1.0 meter));
    assert_eq!(-q!(1.0 radian), q!(-1.0 radian));

    let mut length = q!(1.0 meter);
    length += q!(4.0 meter);
    length -= q!(2.0 meter);
    assert_eq!(length, q!(3.0 meter));
}

#[test]
fn iterators_of_quantities_sum() {
    let angles = [q!(1.0 radian), q!(2.0 radian), q!(3.0 radian)];
    assert_eq!(angles.iter().sum::<Angle>(), q!(6.0 radian));
    assert_eq!(angles.into_iter().sum::<Angle>(), q!(6.0 radian));
}

#[test]
fn temperatures_change_by_intervals() {
    let interval: TemperatureInterval = q!(10.0 kelvin) - q!(4.0 kelvin);
    assert_eq!(
        interval,
        TemperatureInterval::new::<temperature_interval::kelvin>(6.0)
    );
    assert_eq!(q!(1.0 kelvin) + interval, q!(7.0 kelvin));
    assert_eq!(q!(10.0 kelvin) - interval, q!(4.0 kelvin));

    let mut temperature: ThermodynamicTemperature = q!(1.0 kelvin);
    temperature += interval;
    temperature += interval;
    temperature -= interval;
    assert_eq!(temperature, q!(7.0 kelvin));
}

#[test]
fn products_and_quotients_change_the_dimension() {
    let area: Area = q!(2.0 meter) * q!(3.0 meter);
    assert_eq!(area, q!(6.0 square_meter));
    let speed: Velocity = q!(6.0 meter) / q!(2.0 second);
    assert_eq!(speed, q!(3.0 meter_per_second));
    let rate: Frequency = 1.0 / q!(2.0 second);
    assert_eq!(rate, q!(0.5 hertz));
}

#[test]
fn plain_numbers_scale() {
    assert_eq!(q!(2.0 meter) * 3.0, q!(6.0 meter));
    assert_eq!(3.0 * q!(2.0 meter), q!(6.0 meter));
    assert_eq!(q!(6.0 meter) / 3.0, q!(2.0 meter));

    let mut length = q!(2.0 meter);
    length *= 6.0;
    length /= 4.0;
    assert_eq!(length, q!(3.0 meter));
}

#[test]
fn ratios_scale_in_place() {
    let mut length = q!(2.0 meter);
    length *= q!(6.0 ratio);
    length /= q!(4.0 ratio);
    assert_eq!(length, q!(3.0 meter));
}

#[test]
fn remainders_keep_the_quantity() {
    assert_eq!(q!(7.0 meter) % q!(4.0 meter), q!(3.0 meter));

    let mut length = q!(7.0 meter);
    length %= q!(4.0 meter);
    assert_eq!(length, q!(3.0 meter));
}

#[test]
fn plain_numbers_are_ratios() {
    assert_eq!(Ratio::from(0.5), q!(0.5 ratio));
    assert_eq!(1.0 + q!(0.5 ratio), q!(1.5 ratio));
    assert_eq!(q!(0.5 ratio) + 1.0, q!(1.5 ratio));
    assert_eq!(1.0 - q!(0.25 ratio), q!(0.75 ratio));
    assert_eq!(q!(0.25 ratio) - 1.0, q!(-0.75 ratio));
}
