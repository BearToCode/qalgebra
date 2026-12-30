use std::num::FpCategory;

use qalgebra::{
    Angle, Area, Frequency, FromBase, Length, Ratio, Scalar, ToBase, Volume, q,
    si::{
        angle::{degree, radian},
        area::square_meter,
        frequency::hertz,
        length::{kilometer, meter},
        ratio::ratio,
        thermodynamic_temperature::{degree_celsius, degree_fahrenheit, kelvin},
        time::second,
        volume::cubic_meter,
    },
};

use crate::common::assert_close;

#[test]
fn units_scale_the_value() {
    let length = q!(2.5 kilometer);
    assert_eq!(length.value, 2500.0);
    assert_eq!(length.get::<kilometer>(), 2.5);
    assert_eq!(length.get::<meter>(), 2500.0);
}

#[test]
fn units_can_have_an_offset() {
    assert_close(q!(0.0 degree_celsius), q!(273.15 kelvin));
    assert_close(q!(212.0 degree_fahrenheit), q!(100.0 degree_celsius));
    let celsius = q!(300.0 kelvin).get::<degree_celsius>();
    assert_close(Ratio::from(celsius), q!(26.85 ratio));
}

#[test]
fn units_without_an_offset_keep_the_sign_of_zero() {
    // Which adding an offset of zero would lose, at the cost of an addition
    assert!(q!(-0.0 kilometer).is_sign_negative());
}

#[test]
fn quantities_are_laid_out_as_plain_numbers() {
    assert_eq!(size_of::<Length>(), size_of::<Scalar>());
    assert_eq!(align_of::<Length>(), align_of::<Scalar>());
}

#[test]
fn base_values_make_quantities_and_back() {
    /// As generic code does, which knows only the traits.
    fn round_trip<T: FromBase + ToBase>(value: Scalar) -> Scalar {
        T::from_base(value).to_base()
    }
    assert_eq!(round_trip::<Length>(3.0), 3.0);
}

#[test]
fn the_default_is_zero() {
    assert_eq!(Length::default(), Length::ZERO);
    assert_eq!(Length::ZERO, q!(0.0 meter));
}

#[test]
fn signs() {
    assert_eq!(q!(-2.0 meter).abs(), q!(2.0 meter));
    assert_eq!(q!(-2.0 meter).signum(), q!(-1.0 meter));
    assert!(q!(2.0 meter).is_sign_positive() && !q!(-2.0 meter).is_sign_positive());
    assert!(q!(-2.0 meter).is_sign_negative() && !q!(2.0 meter).is_sign_negative());
}

#[test]
fn classification() {
    let (one, zero) = (q!(1.0 meter), Length::ZERO);
    let (infinite, nan) = (one / 0.0, zero / 0.0);
    assert!(one.is_finite() && one.is_normal() && !zero.is_normal());
    assert!(infinite.is_infinite() && !infinite.is_finite());
    assert!(nan.is_nan() && !one.is_nan());
    assert_eq!(zero.classify(), FpCategory::Zero);
}

#[test]
fn bounds() {
    let (low, high) = (q!(1.0 meter), q!(3.0 meter));
    assert_eq!(low.min(high), low);
    assert_eq!(low.max(high), high);
    assert_eq!(q!(5.0 meter).clamp(low, high), high);
    assert_eq!(q!(2.0 meter).clamp(low, high), q!(2.0 meter));
}

#[test]
fn right_triangles() {
    assert_close(q!(3.0 meter).hypot(q!(4.0 meter)), q!(5.0 meter));
    let angle: Angle = q!(1.0 meter).atan2(q!(-1.0 meter));
    assert_close(angle, q!(135.0 degree));
}

#[test]
fn powers_and_roots_change_the_dimension() {
    let area: Area = q!(3.0 meter).powi::<2>();
    assert_eq!(area, q!(9.0 square_meter));
    let side: Length = area.sqrt();
    assert_close(side, q!(3.0 meter));
    let edge: Length = q!(27.0 cubic_meter).cbrt();
    assert_close(edge, q!(3.0 meter));
    let volume: Volume = edge.powi::<3>();
    assert_close(volume, q!(27.0 cubic_meter));
    let rate: Frequency = q!(4.0 second).recip();
    assert_eq!(rate, q!(0.25 hertz));
}

#[test]
fn trigonometric_functions_are_ratios() {
    assert_close(Angle::HALF_TURN, q!(180.0 degree));
    assert_close(Angle::FULL_TURN, q!(360.0 degree));

    let angle = q!(30.0 degree);
    assert_close(angle.sin(), q!(0.5 ratio));
    assert_close(q!(60.0 degree).cos(), q!(0.5 ratio));
    assert_close(q!(45.0 degree).tan(), q!(1.0 ratio));
    assert_eq!(angle.sin_cos(), (angle.sin(), angle.cos()));
}

#[test]
fn hyperbolic_functions_are_ratios() {
    let angle = q!(0.5 radian);
    let (growth, decay) = ((0.5 as Scalar).exp(), (-0.5 as Scalar).exp());
    assert_close(angle.sinh(), Ratio::from((growth - decay) / 2.0));
    assert_close(angle.cosh(), Ratio::from((growth + decay) / 2.0));
    assert_close(angle.tanh(), angle.sinh() / angle.cosh());
}

#[test]
fn quantities_of_any_dimension_clone() {
    fn duplicate<T: Clone>(value: &T) -> T {
        value.clone()
    }
    let length = q!(2.0 meter);
    assert_eq!(duplicate(&length), length);
}
