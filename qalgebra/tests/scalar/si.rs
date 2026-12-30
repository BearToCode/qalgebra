use qalgebra::{
    Unit, q,
    si::{
        force::{kilonewton, newton},
        information::{byte, kibibyte},
        length::{centimeter, foot, inch, kilometer, meter, millimeter},
        mass::{gram, kilogram},
        pressure::{bar, pascal},
        time::{day, hour, minute, second},
        velocity::{kilometer_per_hour, meter_per_second},
    },
};

use crate::common::assert_close;

#[test]
fn prefixes_scale_the_base_unit() {
    assert_close(q!(1.0 kilometer), q!(1000.0 meter));
    assert_close(q!(1.0 meter), q!(100.0 centimeter));
    assert_close(q!(1.0 centimeter), q!(10.0 millimeter));
    assert_close(q!(1.0 kilogram), q!(1000.0 gram));
    assert_close(q!(1.0 kibibyte), q!(1024.0 byte));
}

#[test]
fn other_units_convert_too() {
    assert_close(q!(1.0 foot), q!(12.0 inch));
    assert_close(q!(1.0 day), q!(24.0 hour));
    assert_close(q!(1.0 hour), q!(60.0 minute));
    assert_close(q!(1.0 bar), q!(100000.0 pascal));
    assert_close(q!(36.0 kilometer_per_hour), q!(10.0 meter_per_second));
}

#[test]
fn derived_units_are_products_of_the_base_ones() {
    let force = q!(2.0 kilogram) * q!(6.0 meter) / q!(2.0 second) / q!(2.0 second);
    assert_eq!(force, q!(3.0 newton));
    assert_close(q!(0.003 kilonewton), force);
}

#[test]
fn units_have_names() {
    assert_eq!(kilometer::ABBREVIATION, "km");
    assert_eq!(foot::SINGULAR, "foot");
    assert_eq!(foot::PLURAL, "feet");
}
