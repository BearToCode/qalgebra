use qalgebra::{
    Angle, AngularMomentum, AngularVelocity, Illuminance, KinematicViscosity, MomentOfInertia,
    Product, Q, Quotient, Ratio, SolidAngle, SurfaceTension, ThermodynamicTemperature, Time, q,
    scalar::{
        dimension::{K, cd, kg, m, s},
        kind::{
            AngleKind, ConstituentConcentrationKind, IlluminanceKind, InformationKind,
            KinematicViscosityKind, SolidAngleKind, SurfaceTensionKind,
        },
    },
    si::{angle::radian, angular_velocity::radian_per_second, time::second},
};

use crate::common::assert_same_type;

#[test]
fn angles_keep_their_kind_with_quantities_of_no_kind() {
    assert_same_type::<Product<MomentOfInertia, AngularVelocity>, AngularMomentum>();
    assert_same_type::<Product<AngularVelocity, Time>, Angle>();
    assert_same_type::<Quotient<Angle, Time>, AngularVelocity>();
}

#[test]
fn two_kinds_make_none() {
    assert_same_type::<Product<Angle, Angle>, Ratio>();
    assert_same_type::<Product<Angle, SolidAngle>, Ratio>();
    assert_same_type::<Quotient<Angle, Angle>, Ratio>();
    assert_same_type::<Quotient<Ratio, Angle>, Ratio>();
}

#[test]
fn other_kinds_are_dropped() {
    assert_same_type::<Product<SurfaceTension, Ratio>, Q<kg<1, s<-2>>>>();
    assert_same_type::<Product<Ratio, KinematicViscosity>, Q<m<2, s<-1>>>>();
    assert_same_type::<Quotient<Illuminance, Ratio>, Q<m<-2, cd>>>();
    assert_same_type::<Quotient<ThermodynamicTemperature, Time>, Q<s<-1, K>>>();
}

#[test]
fn operators_drop_every_kind() {
    let turned: Ratio = q!(3.0 radian_per_second) * q!(2.0 second);
    assert_eq!(turned.value, 6.0);
    // The kind is given back by converting
    assert_eq!(Angle::from(turned), q!(6.0 radian));
}

/// Checks that a quantity gets the kind `K` and loses it with `From`, keeping its value.
fn assert_converts_both_ways<K>()
where
    Q<m, K>: From<Q<m>>,
    Q<m>: From<Q<m, K>>,
{
    let quantity = Q::<m>::from_base(2.0);
    let with_kind = Q::<m, K>::from(quantity);
    assert_eq!(with_kind.value, 2.0);
    assert_eq!(Q::<m>::from(with_kind), quantity);
}

#[test]
fn kinds_convert_from_and_to_none() {
    assert_converts_both_ways::<AngleKind>();
    assert_converts_both_ways::<SolidAngleKind>();
    assert_converts_both_ways::<InformationKind>();
    assert_converts_both_ways::<ConstituentConcentrationKind>();
    assert_converts_both_ways::<SurfaceTensionKind>();
    assert_converts_both_ways::<KinematicViscosityKind>();
    assert_converts_both_ways::<IlluminanceKind>();
}
