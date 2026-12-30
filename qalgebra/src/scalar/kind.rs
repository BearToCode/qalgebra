//! A `Kind` is used to differentiate between quantities who share the same
//! dimensions, but have different meanings.
//! When not specified, the kind is `()`.

use super::quantity::Q;

/// Of angles, and of the quantities made of them, as angular velocities and torques.
pub struct AngleKind;
/// Of solid angles.
pub struct SolidAngleKind;
/// Of information.
pub struct InformationKind;
/// Of thermodynamic temperatures, which cannot be added together, but only to a temperature
/// interval, and which do not convert into any other kind.
pub struct TemperatureKind;
/// Of the concentrations of the constituents of a mixture, and of the densities of numbers.
pub struct ConstituentConcentrationKind;
/// Of surface tensions.
pub struct SurfaceTensionKind;
/// Of kinematic viscosities.
pub struct KinematicViscosityKind;
/// Of illuminances.
pub struct IlluminanceKind;

macro_rules! all_kinds {
    ($callback:ident, $($prefix:tt)*) => {
        $callback!(
            $($prefix)*
            AngleKind, SolidAngleKind, InformationKind, TemperatureKind,
            ConstituentConcentrationKind, SurfaceTensionKind, KinematicViscosityKind,
            IlluminanceKind
        );
    };
}

// Kind rules

/// Kinds that can be added together, subtracted and negated.
pub trait KindAdd {}

/// The kind of a quantity of the kind `Self` multiplied by one of the kind `K`.
pub trait KindMul<K> {
    type Output;
}

/// The kind of a quantity of the kind `Self` divided by one of the kind `K`.
pub trait KindDiv<K> {
    type Output;
}

// Addition

macro_rules! kinds_that_add {
    ($($kind:ident),+) => {
        $(impl KindAdd for $kind {})+
    };
}

impl KindAdd for () {}

kinds_that_add! {
    AngleKind, SolidAngleKind, InformationKind, ConstituentConcentrationKind,
    SurfaceTensionKind, KinematicViscosityKind, IlluminanceKind
}

// Multiplication

// () * () => ()
impl KindMul<()> for () {
    type Output = ();
}

macro_rules! kinds_kept_on_mul {
    (@with_all $kind:ident; $($any:ident),+) => {
        $(
            // any_kind * kind => ()
            impl KindMul<$any> for $kind {
                type Output = ();
            }
        )+
    };
    ($($kind:ident),+) => {
        $(
            // () * kind => kind
            impl KindMul<$kind> for () {
                type Output = $kind;
            }

            // kind * () => kind
            impl KindMul<()> for $kind {
                type Output = $kind;
            }


            all_kinds!(kinds_kept_on_mul, @with_all $kind;);
        )+
    };
}

macro_rules! kinds_dropped_on_mul {
    (@with_all $kind:ident; $($any:ident),+) => {
        $(
            // any_kind * kind => ()
            impl KindMul<$any> for $kind {
                type Output = ();
            }
        )+
    };
    ($($kind:ident),+) => {
        $(
            // () * kind => ()
            impl KindMul<$kind> for () {
                type Output = ();
            }

            // kind * () => ()
            impl KindMul<()> for $kind {
                type Output = ();
            }
            all_kinds!(kinds_dropped_on_mul, @with_all $kind;);
        )+
    };
}

kinds_kept_on_mul! { AngleKind, SolidAngleKind, InformationKind }
kinds_dropped_on_mul! {
    TemperatureKind, ConstituentConcentrationKind, SurfaceTensionKind,
    KinematicViscosityKind, IlluminanceKind
}

// Division

// () / () => ()
impl KindDiv<()> for () {
    type Output = ();
}

macro_rules! kinds_kept_on_div {
    (@with_all $kind:ident; $($any:ident),+) => {
        $(
            // any_kind / kind => ()
            impl KindDiv<$any> for $kind {
                type Output = ();
            }
        )+
    };
    ($($kind:ident),+) => {
        $(
            // () / kind => ()
            impl KindDiv<$kind> for () {
                type Output = ();
            }

            // kind / () => kind
            impl KindDiv<()> for $kind {
                type Output = $kind;
            }


            all_kinds!(kinds_kept_on_div, @with_all $kind;);
        )+
    };
}

macro_rules! kinds_dropped_on_div {
    (@with_all $kind:ident; $($any:ident),+) => {
        $(
            // any_kind / kind => ()
            impl KindDiv<$any> for $kind {
                type Output = ();
            }
        )+
    };
    ($($kind:ident),+) => {
        $(
            // () / kind => ()
            impl KindDiv<$kind> for () {
                type Output = ();
            }

            // kind / () => ()
            impl KindDiv<()> for $kind {
                type Output = ();
            }
            all_kinds!(kinds_dropped_on_div, @with_all $kind;);
        )+
    };
}

kinds_kept_on_div! { AngleKind, SolidAngleKind, InformationKind }
kinds_dropped_on_div! {
    TemperatureKind, ConstituentConcentrationKind, SurfaceTensionKind,
    KinematicViscosityKind, IlluminanceKind
}

// Conversions

macro_rules! convertible {
    ($($any:ident),+) => {
        $(
            impl<D> From<Q<D>> for Q<D, $any> {
                #[inline]
                fn from(quantity: Q<D>) -> Self {
                    Self::from_base(quantity.value)
                }
            }

            impl<D> From<Q<D, $any>> for Q<D> {
                #[inline]
                fn from(quantity: Q<D, $any>) -> Self {
                    Self::from_base(quantity.value)
                }
            }
        )+
    };
}

// All but `TemperatureKind`: a temperature and a temperature interval are not interchangeable, as
// 0 °C is 273.15 K, but an interval of 0 °C is one of 0 K
convertible! {
    AngleKind, SolidAngleKind, InformationKind, ConstituentConcentrationKind,
    SurfaceTensionKind, KinematicViscosityKind, IlluminanceKind
}
