//! The quantities of the SI, each in a module with its units.
//!
//! Generated from the definitions of [`uom`](https://github.com/iliekturtles/uom) 0.38,
//! under the MIT or Apache-2.0 licenses, with their names, conversion factors and
//! abbreviations.

#![allow(
    clippy::approx_constant,
    clippy::eq_op,
    clippy::excessive_precision,
    clippy::unreadable_literal
)]

use super::dimension::{A, K, cd, kg, m, mol, s};
use super::kind::*;
use super::quantity::{Quantity, Unit};

quantity! {
    /// Absement (base unit meter second, m · s).
    absement: Absement = Quantity<m<1, s>>;
    yottameter_second: prefix!(yotta); "Ym · s", "yottameter second", "yottameter seconds";
    zettameter_second: prefix!(zetta); "Zm · s", "zettameter second", "zettameter seconds";
    exameter_second: prefix!(exa); "Em · s", "exameter second", "exameter seconds";
    petameter_second: prefix!(peta); "Pm · s", "petameter second", "petameter seconds";
    terameter_second: prefix!(tera); "Tm · s", "terameter second", "terameter seconds";
    gigameter_second: prefix!(giga); "Gm · s", "gigameter second", "gigameter seconds";
    megameter_second: prefix!(mega); "Mm · s", "megameter second", "megameter seconds";
    kilometer_second: prefix!(kilo); "km · s", "kilometer second", "kilometer seconds";
    hectometer_second: prefix!(hecto); "hm · s", "hectometer second", "hectometer seconds";
    decameter_second: prefix!(deca); "dam · s", "decameter second", "decameter seconds";
    meter_second: prefix!(none); "m · s", "meter second", "meter seconds";
    decimeter_second: prefix!(deci); "dm · s", "decimeter second", "decimeter seconds";
    centimeter_second: prefix!(centi); "cm · s", "centimeter second", "centimeter seconds";
    millimeter_second: prefix!(milli); "mm · s", "millimeter second", "millimeter seconds";
    micrometer_second: prefix!(micro); "µm · s", "micrometer second", "micrometer seconds";
    nanometer_second: prefix!(nano); "nm · s", "nanometer second", "nanometer seconds";
    picometer_second: prefix!(pico); "pm · s", "picometer second", "picometer seconds";
    femtometer_second: prefix!(femto); "fm · s", "femtometer second", "femtometer seconds";
    attometer_second: prefix!(atto); "am · s", "attometer second", "attometer seconds";
    zeptometer_second: prefix!(zepto); "zm · s", "zeptometer second", "zeptometer seconds";
    yoctometer_second: prefix!(yocto); "ym · s", "yoctometer second", "yoctometer seconds";
    foot_second: 3.048_E-1; "ft · s", "foot second", "foot seconds";
    inch_second: 2.54_E-2; "in · s", "inch second", "inch seconds";
    kilometer_hour: 3.6_E6; "km · h", "kilometer hour", "kilometer hours";
}

quantity! {
    /// Acceleration (base unit meter per second squared, m · s⁻²).
    acceleration: Acceleration = Quantity<m<1, s<-2>>>;
    yottameter_per_second_squared: prefix!(yotta); "Ym/s²", "yottameter per second squared", "yottameters per second squared";
    zettameter_per_second_squared: prefix!(zetta); "Zm/s²", "zettameter per second squared", "zettameters per second squared";
    exameter_per_second_squared: prefix!(exa); "Em/s²", "exameter per second squared", "exameters per second squared";
    petameter_per_second_squared: prefix!(peta); "Pm/s²", "petameter per second squared", "petameters per second squared";
    terameter_per_second_squared: prefix!(tera); "Tm/s²", "terameter per second squared", "terameters per second squared";
    gigameter_per_second_squared: prefix!(giga); "Gm/s²", "gigameter per second squared", "gigameters per second squared";
    megameter_per_second_squared: prefix!(mega); "Mm/s²", "megameter per second squared", "megameters per second squared";
    kilometer_per_second_squared: prefix!(kilo); "km/s²", "kilometer per second squared", "kilometers per second squared";
    hectometer_per_second_squared: prefix!(hecto); "hm/s²", "hectometer per second squared", "hectometers per second squared";
    decameter_per_second_squared: prefix!(deca); "dam/s²", "decameter per second squared", "decameters per second squared";
    meter_per_second_squared: prefix!(none); "m/s²", "meter per second squared", "meters per second squared";
    decimeter_per_second_squared: prefix!(deci); "dm/s²", "decimeter per second squared", "decimeters per second squared";
    centimeter_per_second_squared: prefix!(centi); "cm/s²", "centimeter per second squared", "centimeters per second squared";
    millimeter_per_second_squared: prefix!(milli); "mm/s²", "millimeter per second squared", "millimeters per second squared";
    micrometer_per_second_squared: prefix!(micro); "µm/s²", "micrometer per second squared", "micrometers per second squared";
    nanometer_per_second_squared: prefix!(nano); "nm/s²", "nanometer per second squared", "nanometers per second squared";
    picometer_per_second_squared: prefix!(pico); "pm/s²", "picometer per second squared", "picometers per second squared";
    femtometer_per_second_squared: prefix!(femto); "fm/s²", "femtometer per second squared", "femtometers per second squared";
    attometer_per_second_squared: prefix!(atto); "am/s²", "attometer per second squared", "attometers per second squared";
    zeptometer_per_second_squared: prefix!(zepto); "zm/s²", "zeptometer per second squared", "zeptometers per second squared";
    yoctometer_per_second_squared: prefix!(yocto); "ym/s²", "yoctometer per second squared", "yoctometers per second squared";
    foot_per_second_squared: 3.048_E-1; "ft/s²", "foot per second squared", "feet per second squared";
    galileo: 1.0_E-2; "Gal", "galileo", "galileos";
    inch_per_second_squared: 2.54_E-2; "in/s²", "inch per second squared", "inches per second squared";
    millimeter_per_minute_squared: 2.777_777_777_777_777_8_E-7; "mm/min²", "millimeter per minute squared", "millimeters per minute squared";
    standard_gravity: 9.806_65_E0; "g₀", "standard acceleration of gravity", "standard accelerations of gravity";
}

quantity! {
    /// Action (base unit joule second, kg ⋅ m² ⋅ s⁻¹).
    action: Action = Quantity<m<2, kg<1, s<-1>>>>;
    joule_second: prefix!(none); "J · s", "joule second", "joule seconds";
    atomic_unit_of_action: 1.054_571_817_E-34; "ħ", "atomic unit of action", "atomic units of action";
    reduced_planck_constant: 1.054_571_817_E-34; "ħ", "reduced planck constant", "reduced planck constants";
    planck_constant: 6.626_070_15_E-34; "h", "planck constant", "planck constants";
    erg_second: 1.0_E-7; "erg · s", "erg second", "erg seconds";
    electronvolt_second: 1.602_176_634_E-19; "eV · s", "electronvolt second", "electronvolt seconds";
}

quantity! {
    /// Amount of substance (base unit mole, mol).
    amount_of_substance: AmountOfSubstance = Quantity<mol>;
    yottamole: prefix!(yotta); "Ymol", "yottamole", "yottamoles";
    zettamole: prefix!(zetta); "Zmol", "zettamole", "zettamoles";
    examole: prefix!(exa); "Emol", "examole", "examoles";
    petamole: prefix!(peta); "Pmol", "petamole", "petamoles";
    teramole: prefix!(tera); "Tmol", "teramole", "teramoles";
    gigamole: prefix!(giga); "Gmol", "gigamole", "gigamoles";
    megamole: prefix!(mega); "Mmol", "megamole", "megamoles";
    kilomole: prefix!(kilo); "kmol", "kilomole", "kilomoles";
    hectomole: prefix!(hecto); "hmol", "hectomole", "hectomoles";
    decamole: prefix!(deca); "damol", "decamole", "decamoles";
    mole: prefix!(none); "mol", "mole", "moles";
    decimole: prefix!(deci); "dmol", "decimole", "decimoles";
    centimole: prefix!(centi); "cmol", "centimole", "centimoles";
    millimole: prefix!(milli); "mmol", "millimole", "millimoles";
    micromole: prefix!(micro); "µmol", "micromole", "micromoles";
    nanomole: prefix!(nano); "nmol", "nanomole", "nanomoles";
    picomole: prefix!(pico); "pmol", "picomole", "picomoles";
    femtomole: prefix!(femto); "fmol", "femtomole", "femtomoles";
    attomole: prefix!(atto); "amol", "attomole", "attomoles";
    zeptomole: prefix!(zepto); "zmol", "zeptomole", "zeptomoles";
    yoctomole: prefix!(yocto); "ymol", "yoctomole", "yoctomoles";
    particle: 1.0_E0 / 6.022_140_76_E23; "particle", "particle", "particles";
    standard_cubic_meter: 1_E5 * prefix!(none) / 8.314_462_618 / 273.15; "m³(STP)", "standard cubic meter", "standard cubic meters";
    standard_liter: 1_E5 * prefix!(milli) / 8.314_462_618 / 273.15; "L(STP)", "standard liter", "standard liters";
    standard_centimeter: 1_E5 * prefix!(micro) / 8.314_462_618 / 273.15; "cm³(STP)", "standard cubic centimeter", "standard cubic centimeters";
    standard_cubic_foot: 1_E5 * 2.831_685_E-2 / 8.314_462_618 / 273.15; "scf", "standard cubic foot", "standard cubic feet";
}

quantity! {
    /// Angle (dimensionless quantity).
    angle: Angle = Quantity<(), AngleKind>;
    radian: 1.0_E0; "rad", "radian", "radians";
    revolution: 6.283_185_307_179_586_E0; "r", "revolution", "revolutions";
    degree: 1.745_329_251_994_329_5_E-2; "°", "degree", "degrees";
    gon: 1.570_796_326_794_896_7_E-2; "gon", "gon", "gons";
    mil: 9.817_477_E-4; "mil", "mil", "mils";
    minute: 2.908_882_086_657_216_E-4; "′", "minute", "minutes";
    second: 4.848_136_811_095_36_E-6; "″", "second", "seconds";
}

quantity! {
    /// Angular Absement (base unit radian second, s).
    angular_absement: AngularAbsement = Quantity<s, AngleKind>;
    radian_second: prefix!(none); "rad · s", "radian second", "radian seconds";
    degree_second: 1.745_329_251_994_329_5_E-2; "° · s", "degree second", "degree seconds";
}

quantity! {
    /// Angular acceleration (base unit radian per second squared, s⁻²).
    angular_acceleration: AngularAcceleration = Quantity<s<-2>, AngleKind>;
    radian_per_second_squared: 1.0; "rad/s²", "radian per second squared", "radians per second squared";
    degree_per_second_squared: 1.745_329_251_994_329_5_E-2; "°/s²", "degree per second squared", "degrees per second squared";
}

quantity! {
    /// Angular jerk (base unit radian per second cubed, s⁻³).
    angular_jerk: AngularJerk = Quantity<s<-3>, AngleKind>;
    radian_per_second_cubed: 1.0; "rad/s³", "radian per second cubed", "radians per second cubed";
    degree_per_second_cubed: 1.745_329_251_994_329_5_E-2; "°/s³", "degree per second cubed", "degrees per second cubed";
}

quantity! {
    /// Angular momentum (base unit kilogram square meter per second, kg · m² · s⁻¹).
    angular_momentum: AngularMomentum = Quantity<m<2, kg<1, s<-1>>>, AngleKind>;
    kilogram_square_meter_per_second: prefix!(kilo) / prefix!(kilo); "kg · m²/s", "kilogram square meter per second", "kilogram square meters per second";
    yottanewton_meter_second: prefix!(yotta); "YN · m · s", "yottanewton meter second", "yottanewton meter seconds";
    zettanewton_meter_second: prefix!(zetta); "ZN · m · s", "zettanewton meter second", "zettanewton meter seconds";
    exanewton_meter_second: prefix!(exa); "EN · m · s", "exanewton meter second", "exanewton meter seconds";
    petanewton_meter_second: prefix!(peta); "PN · m · s", "petanewton meter second", "petanewton meter seconds";
    teranewton_meter_second: prefix!(tera); "TN · m · s", "teranewton meter second", "teranewton meter seconds";
    giganewton_meter_second: prefix!(giga); "GN · m · s", "giganewton meter second", "giganewton meter seconds";
    meganewton_meter_second: prefix!(mega); "MN · m · s", "meganewton meter second", "meganewton meter seconds";
    kilonewton_meter_second: prefix!(kilo); "kN · m · s", "kilonewton meter second", "kilonewton meter seconds";
    hectonewton_meter_second: prefix!(hecto); "hN · m · s", "hectonewton meter second", "hectonewton meter seconds";
    decanewton_meter_second: prefix!(deca); "daN · m · s", "decanewton meter second", "decanewton meter seconds";
    newton_meter_second: prefix!(none); "N · m · s", "newton meter second", "newton meter seconds";
    decinewton_meter_second: prefix!(deci); "dN · m · s", "decinewton meter second", "decinewton meter seconds";
    centinewton_meter_second: prefix!(centi); "cN · m · s", "centinewton meter second", "centinewton meter seconds";
    millinewton_meter_second: prefix!(milli); "mN · m · s", "millinewton meter second", "millinewton meter seconds";
    micronewton_meter_second: prefix!(micro); "µN · m · s", "micronewton meter second", "micronewton meter seconds";
    nanonewton_meter_second: prefix!(nano); "nN · m · s", "nanonewton meter second", "nanonewton meter seconds";
    piconewton_meter_second: prefix!(pico); "pN · m · s", "piconewton meter second", "piconewton meter seconds";
    femtonewton_meter_second: prefix!(femto); "fN · m · s", "femtonewton meter second", "femtonewton meter seconds";
    attonewton_meter_second: prefix!(atto); "aN · m · s", "attonewton meter second", "attonewton meter seconds";
    zeptonewton_meter_second: prefix!(zepto); "zN · m · s", "zeptonewton meter second", "zeptonewton meter seconds";
    yoctonewton_meter_second: prefix!(yocto); "yN · m · s", "yoctonewton meter second", "yoctonewton meter seconds";
    newton_yottameter_second: prefix!(yotta); "N · Ym · s", "newton yottameter second", "newton yottameter seconds";
    newton_zettameter_second: prefix!(zetta); "N · Zm · s", "newton zettameter second", "newton zettameter seconds";
    newton_exameter_second: prefix!(exa); "N · Em · s", "newton exameter second", "newton exameter seconds";
    newton_petameter_second: prefix!(peta); "N · Pm · s", "newton petameter second", "newton petameter seconds";
    newton_terameter_second: prefix!(tera); "N · Tm · s", "newton terameter second", "newton terameter seconds";
    newton_gigameter_second: prefix!(giga); "N · Gm · s", "newton gigameter second", "newton gigameter seconds";
    newton_megameter_second: prefix!(mega); "N · Mm · s", "newton megameter second", "newton megameter seconds";
    newton_kilometer_second: prefix!(kilo); "N · km · s", "newton kilometer second", "newton kilometer seconds";
    newton_hectometer_second: prefix!(hecto); "N · hm · s", "newton hectometer second", "newton hectometer seconds";
    newton_decameter_second: prefix!(deca); "N · dam · s", "newton decameter second", "newton decameter seconds";
    newton_decimeter_second: prefix!(deci); "N · dm · s", "newton decimeter second", "newton decimeter seconds";
    newton_centimeter_second: prefix!(centi); "N · cm · s", "newton centimeter second", "newton centimeter seconds";
    newton_millimeter_second: prefix!(milli); "N · mm · s", "newton millimeter second", "newton millimeter seconds";
    newton_micrometer_second: prefix!(micro); "N · µm · s", "newton micrometer second", "newton micrometer seconds";
    newton_nanometer_second: prefix!(nano); "N · nm · s", "newton nanometer second", "newton nanometer seconds";
    newton_picometer_second: prefix!(pico); "N · pm · s", "newton picometer second", "newton picometer seconds";
    newton_femtometer_second: prefix!(femto); "N · fm · s", "newton femtometer second", "newton femtometer seconds";
    newton_attometer_second: prefix!(atto); "N · am · s", "newton attometer second", "newton attometer seconds";
    newton_zeptometer_second: prefix!(zepto); "N · zm · s", "newton zeptometer second", "newton zeptometer seconds";
    newton_yoctometer_second: prefix!(yocto); "N · ym · s", "newton yoctometer second", "newton yoctometer seconds";
}

quantity! {
    /// Angular velocity (base unit radian per second, s⁻¹).
    angular_velocity: AngularVelocity = Quantity<s<-1>, AngleKind>;
    radian_per_second: 1.0_E0; "rad/s", "radian per second", "radians per second";
    degree_per_second: 1.745_329_251_994_329_5_E-2; "°/s", "degree per second", "degrees per second";
    revolution_per_second: 6.283_185_307_179_586_E0; "rps", "revolution per second", "revolutions per second";
    revolution_per_minute: 1.047_197_551_196_597_7_E-1; "rpm", "revolution per minute", "revolutions per minute";
    revolution_per_hour: 1.745_329_251_994_329_6_E-3; "rph", "revolution per hour", "revolutions per hour";
}

quantity! {
    /// Area (base unit square meter, m²).
    area: Area = Quantity<m<2>>;
    square_yottameter: prefix!(yotta) * prefix!(yotta); "Ym²", "square yottameter", "square yottameters";
    square_zettameter: prefix!(zetta) * prefix!(zetta); "Zm²", "square zettameter", "square zettameters";
    square_exameter: prefix!(exa) * prefix!(exa); "Em²", "square exameter", "square exameters";
    square_petameter: prefix!(peta) * prefix!(peta); "Pm²", "square petameter", "square petameters";
    square_terameter: prefix!(tera) * prefix!(tera); "Tm²", "square terameter", "square terameters";
    square_gigameter: prefix!(giga) * prefix!(giga); "Gm²", "square gigameter", "square gigameters";
    square_megameter: prefix!(mega) * prefix!(mega); "Mm²", "square megameter", "square megameters";
    square_kilometer: prefix!(kilo) * prefix!(kilo); "km²", "square kilometer", "square kilometers";
    square_hectometer: prefix!(hecto) * prefix!(hecto); "hm²", "square hectometer", "square hectometers";
    square_decameter: prefix!(deca) * prefix!(deca); "dam²", "square decameter", "square decameters";
    square_meter: prefix!(none); "m²", "square meter", "square meters";
    square_decimeter: prefix!(deci) * prefix!(deci); "dm²", "square decimeter", "square decimeters";
    square_centimeter: prefix!(centi) * prefix!(centi); "cm²", "square centimeter", "square centimeters";
    square_millimeter: prefix!(milli) * prefix!(milli); "mm²", "square millimeter", "square millimeters";
    square_micrometer: prefix!(micro) * prefix!(micro); "µm²", "square micrometer", "square micrometers";
    square_nanometer: prefix!(nano) * prefix!(nano); "nm²", "square nanometer", "square nanometers";
    square_picometer: prefix!(pico) * prefix!(pico); "pm²", "square picometer", "square picometers";
    square_femtometer: prefix!(femto) * prefix!(femto); "fm²", "square femtometer", "square femtometers";
    square_attometer: prefix!(atto) * prefix!(atto); "am²", "square attometer", "square attometers";
    square_zeptometer: prefix!(zepto) * prefix!(zepto); "zm²", "square zeptometer", "square zeptometers";
    square_yoctometer: prefix!(yocto) * prefix!(yocto); "ym²", "square yoctometer", "square yoctometers";
    acre: 4.046_873_E3; "ac", "acre", "acres";
    are: 1.0_E2; "a", "are", "ares";
    barn: 1.0_E-28; "b", "barn", "barns";
    circular_mil: 5.067_075_E-10; "cmil", "circular mil", "circular mils";
    hectare: 1.0_E4; "ha", "hectare", "hectares";
    square_foot: 9.290_304_E-2; "ft²", "square foot", "square feet";
    square_inch: 6.451_6_E-4; "in²", "square inch", "square inches";
    square_mile: 2.589_988_110_336_E6; "mi²", "square mile", "square miles";
    square_yard: 8.361_273_6_E-1; "yd²", "square yard", "square yards";
    saltus: 2.018_672_64_E6; "saltus", "saltus", "saltus";
    centuria: 5.046_681_6_E5; "centuria", "centuria", "centuriae";
    heredium: 5.046_681_6_E3; "heredium", "heredium", "heredia";
    jugerum: 2.523_340_8_E3; "jugerum", "jugerum", "jugera";
    deunx: 2.313_062_4_E3; "deunx", "deunx", "deunces";
    dextans: 2.102_784_E3; "dextans", "dextans", "dextantes";
    dodrans: 1.892_505_6_E3; "dodrans", "dodrans", "dodrantes";
    bes: 1.682_227_2_E3; "bes", "bes", "besses";
    septunx: 1.471_948_8_E3; "septunx", "septunx", "septunces";
    semis: 1.261_670_4_E3; "semis", "semis", "semisses";
    actus_quadratus: 1.261_670_4_E3; "actus quadratus", "actus quadratus", "acta quadratus";
    quincunx: 1.051_392_E3; "quincunx", "quincunx", "quincunces";
    triens: 8.411_136_E2; "triens", "triens", "trientes";
    quadrans: 6.308_352_E2; "quadrans", "quadrans", "quadrantes";
    sextans: 4.205_568_E2; "sextans", "sextans", "sextantes";
    clima: 3.154_176_E2; "clima", "clima", "climata";
    uncia: 2.102_784_E2; "uncia", "uncia", "unciae";
    semiuncia: 1.051_392_E2; "semiuncia", "semiuncia", "semiunciae";
    sicilicus: 5.256_96_E1; "sicilicus", "sicilicus", "siculi";
    actus_simplex: 4.205_568_E1; "actus simplex", "actus simplex", "acta simplex";
    sextula: 3.504_64_E1; "sextula", "sextula", "sextulae";
    duo_scrupulum: 1.752_32_E1; "duo scrupulum", "duo scrupulum", "duo scrupula";
    scrupulum: 8.761_6_E0; "scrupulum", "scrupulum", "scrupula";
    dimidium_scrupulum: 4.380_8_E0; "dimidium scrupulum", "dimidium scrupulum", "dimidium scrupula";
    pes_quadratus: 8.761_6_E-2; "pes quadratus", "pes quadratus", "pedes quadratus";
}

quantity! {
    /// Areal density of states (base unit 1 / square meter joule, kg⁻¹ · m⁻⁴ · s²).
    areal_density_of_states: ArealDensityOfStates = Quantity<m<-4, kg<-1, s<2>>>, ConstituentConcentrationKind>;
    state_per_square_meter_joule: prefix!(none); "1/(m² · J)", "state per square meter joule", "states per square meter joule";
    state_per_square_centimeter_joule: prefix!(none) / prefix!(centi) / prefix!(centi); "1/(cm² · J)", "state per square centimeter joule", "states per square centimeter joule";
    state_per_square_centimeter_electronvolt: prefix!(none) / prefix!(centi) / prefix!(centi) / 1.602_176_634_E-19; "1/(cm² · eV)", "state per square centimeter electronvolt", "states per square centimeter electronvolt";
}

quantity! {
    /// Areal heat capacity (base unit joule per square meter kelvin, kg · s⁻² · K⁻¹).
    areal_heat_capacity: ArealHeatCapacity = Quantity<kg<1, s<-2, K<-1>>>>;
    joule_per_square_meter_kelvin: prefix!(none); "J/(m² · K)", "joule per square meter kelvin", "joules per square meter kelvin";
}

quantity! {
    /// Areal mass density (base unit kilogram per square meter, m⁻² · kg).
    areal_mass_density: ArealMassDensity = Quantity<m<-2, kg>>;
    kilogram_per_square_meter: prefix!(none); "kg/m²", "kilogram per square meter", "kilograms per square meter";
    gram_per_square_meter: prefix!(milli); "g/m²", "gram per square meter", "grams per square meter";
    gram_per_square_centimeter: prefix!(milli) / prefix!(centi) / prefix!(centi); "g/cm²", "gram per square centimeter", "grams per square centimeter";
    ounce_per_square_foot: 2.834_952_E-2 / 9.290_304_E-2; "oz/ft²", "ounce per square foot", "ounces per square foot";
}

quantity! {
    /// Areal number density (base unit 1 per square meter, m⁻²).
    areal_number_density: ArealNumberDensity = Quantity<m<-2>, ConstituentConcentrationKind>;
    per_square_kilometer: prefix!(none) / prefix!(kilo) / prefix!(kilo); "km⁻²", "per square kilometer", "per square kilometer";
    per_square_meter: prefix!(none); "m⁻²", "per square meter", "per square meter";
    per_square_decimeter: prefix!(none) / prefix!(deci) / prefix!(deci); "dm⁻²", "per square decimeter", "per square decimeter";
    per_square_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi); "cm⁻²", "per square centimeter", "per square centimeter";
    per_square_millimeter: prefix!(none) / prefix!(milli) / prefix!(milli); "mm⁻²", "per square millimeter", "per square millimeter";
    per_square_micrometer: prefix!(none) / prefix!(micro) / prefix!(micro); "µm⁻²", "per square micrometer", "per square micrometer";
    per_acre: prefix!(none) / 4.046_873_E3; "ac⁻¹", "per acre", "per acre";
    per_are: prefix!(none) / 1.0_E2; "a⁻¹", "per are", "per are";
    per_barn: prefix!(none) / 1.0_E-28; "b⁻¹", "per barn", "per barn";
    per_circular_mil: prefix!(none) / 5.067_075_E-10; "cmil⁻¹", "per circular mil", "per circular mil";
    per_hectare: prefix!(none) / 1.0_E4; "ha⁻¹", "per hectare", "per hectare";
    per_square_foot: prefix!(none) / 9.290_304_E-2; "ft⁻²", "per square foot", "per square foot";
    per_square_inch: prefix!(none) / 6.451_6_E-4; "in⁻²", "per square inch", "per square inch";
    per_square_mile: prefix!(none) / 2.589_988_110_336_E6; "mi⁻²", "per square mile", "per square mile";
    per_square_yard: prefix!(none) / 8.361_273_6_E-1; "yd⁻²", "per square yard", "per square yard";
}

quantity! {
    /// Areal number rate (base unit 1 per square meter second, m⁻² · s⁻¹).
    areal_number_rate: ArealNumberRate = Quantity<m<-2, s<-1>>, ConstituentConcentrationKind>;
    per_square_meter_second: prefix!(none); "m⁻² · s⁻¹", "per square meter second", "per square meter second";
    per_square_centimeter_second: prefix!(none) / prefix!(centi) / prefix!(centi); "cm⁻² · s⁻¹", "per square centimeter second", "per square centimeter second";
    per_acre_second: prefix!(none) / 4.046_873_E3; "ac⁻¹ · s⁻¹", "per acre second", "per acre second";
    per_are_second: prefix!(none) / 1.0_E2; "a⁻¹ · s⁻¹", "per are second", "per are second";
    per_barn_second: prefix!(none) / 1.0_E-28; "b⁻¹ · s⁻¹", "per barn second", "per barn second";
    per_circular_mil_second: prefix!(none) / 5.067_075_E-10; "cmil⁻¹ · s⁻¹", "per circular mil second", "per circular mil second";
    per_hectare_second: prefix!(none) / 1.0_E4; "ha⁻¹ · s⁻¹", "per hectare second", "per hectare second";
    per_square_foot_second: prefix!(none) / 9.290_304_E-2; "ft⁻² · s⁻¹", "per square foot second", "per square foot second";
    per_square_inch_second: prefix!(none) / 6.451_6_E-4; "in⁻² · s⁻¹", "per square inch second", "per square inch second";
    per_square_mile_second: prefix!(none) / 2.589_988_110_336_E6; "mi⁻² · s⁻¹", "per square mile second", "per square mile second";
    per_square_yard_second: prefix!(none) / 8.361_273_6_E-1; "yd⁻² · s⁻¹", "per square yard second", "per square yard second";
}

quantity! {
    /// Available energy (base unit joule per kilogram, m² · s⁻²).
    available_energy: AvailableEnergy = Quantity<m<2, s<-2>>>;
    yottajoule_per_kilogram: prefix!(yotta); "YJ/kg", "yottajoule per kilogram", "yottajoules per kilogram";
    zettajoule_per_kilogram: prefix!(zetta); "ZJ/kg", "zettajoule per kilogram", "zettajoules per kilogram";
    exajoule_per_kilogram: prefix!(exa); "EJ/kg", "exajoule per kilogram", "exajoules per kilogram";
    petajoule_per_kilogram: prefix!(peta); "PJ/kg", "petajoule per kilogram", "petajoules per kilogram";
    terajoule_per_kilogram: prefix!(tera); "TJ/kg", "terajoule per kilogram", "terajoules per kilogram";
    gigajoule_per_kilogram: prefix!(giga); "GJ/kg", "gigajoule per kilogram", "gigajoules per kilogram";
    megajoule_per_kilogram: prefix!(mega); "MJ/kg", "megajoule per kilogram", "megajoules per kilogram";
    kilojoule_per_kilogram: prefix!(kilo); "kJ/kg", "kilojoule per kilogram", "kilojoules per kilogram";
    hectojoule_per_kilogram: prefix!(hecto); "hJ/kg", "hectojoule per kilogram", "hectojoules per kilogram";
    decajoule_per_kilogram: prefix!(deca); "daJ/kg", "decajoule per kilogram", "decajoules per kilogram";
    joule_per_kilogram: prefix!(none); "J/kg", "joule per kilogram", "joules per kilogram";
    decijoule_per_kilogram: prefix!(deci); "dJ/kg", "decijoule per kilogram", "decijoules per kilogram";
    centijoule_per_kilogram: prefix!(centi); "cJ/kg", "centijoule per kilogram", "centijoules per kilogram";
    millijoule_per_kilogram: prefix!(milli); "mJ/kg", "millijoule per kilogram", "millijoules per kilogram";
    microjoule_per_kilogram: prefix!(micro); "µJ/kg", "microjoule per kilogram", "microjoules per kilogram";
    nanojoule_per_kilogram: prefix!(nano); "nJ/kg", "nanojoule per kilogram", "nanojoules per kilogram";
    picojoule_per_kilogram: prefix!(pico); "pJ/kg", "picojoule per kilogram", "picojoules per kilogram";
    femtojoule_per_kilogram: prefix!(femto); "fJ/kg", "femtojoule per kilogram", "femtojoules per kilogram";
    attojoule_per_kilogram: prefix!(atto); "aJ/kg", "attojoule per kilogram", "attojoules per kilogram";
    zeptojoule_per_kilogram: prefix!(zepto); "zJ/kg", "zeptojoule per kilogram", "zeptojoules per kilogram";
    yoctojoule_per_kilogram: prefix!(yocto); "yJ/kg", "yoctojoule per kilogram", "yoctojoules per kilogram";
    joule_per_zeptogram: prefix!(yotta); "J/zg", "joule per zeptogram", "joules per zeptogram";
    joule_per_attogram: prefix!(zetta); "J/ag", "joule per attogram", "joules per attogram";
    joule_per_femtogram: prefix!(exa); "J/fg", "joule per femtogram", "joules per femtogram";
    joule_per_picogram: prefix!(peta); "J/pg", "joule per picogram", "joules per picogram";
    joule_per_nanogram: prefix!(tera); "J/ng", "joule per nanogram", "joules per nanogram";
    joule_per_microgram: prefix!(giga); "J/µg", "joule per microgram", "joules per microgram";
    joule_per_milligram: prefix!(mega); "J/mg", "joule per milligram", "joules per milligram";
    joule_per_gram: prefix!(kilo); "J/g", "joule per gram", "joules per gram";
    joule_per_megagram: prefix!(milli); "J/Mg", "joule per megagram", "joules per megagram";
    joule_per_gigagram: prefix!(micro); "J/Gg", "joule per gigagram", "joules per gigagram";
    joule_per_teragram: prefix!(nano); "J/Tg", "joule per teragram", "joules per teragram";
    joule_per_petagram: prefix!(pico); "J/Pg", "joule per petagram", "joules per petagram";
    joule_per_exagram: prefix!(femto); "J/Eg", "joule per exagram", "joules per exagram";
    joule_per_zettagram: prefix!(atto); "J/Zg", "joule per zettagram", "joules per zettagram";
    joule_per_yottagram: prefix!(zepto); "J/Yg", "joule per yottagram", "joules per yottagram";
    btu_it_per_pound: 2.326_000_171_078_704_E3; "Btu (IT)/lb", "British thermal unit (IT) per pound", "British thermal units (IT) per pound";
    btu_per_pound: 2.324_443_707_610_621_E3; "Btu/lb", "British thermal unit per pound", "British thermal units per pound";
    calorie_it_per_gram: 4.186_8_E3; "cal (IT)/g", "calorie (IT) per gram", "calories (IT) per gram";
    calorie_per_gram: 4.184_E3; "cal/g", "calorie per gram", "calories per gram";
}

quantity! {
    /// Capacitance (base unit farad, m⁻² · kg⁻¹ · s⁴ · A²).
    capacitance: Capacitance = Quantity<m<-2, kg<-1, s<4, A<2>>>>>;
    yottafarad: prefix!(yotta); "YF", "yottafarad", "yottafarads";
    zettafarad: prefix!(zetta); "ZF", "zettafarad", "zettafarads";
    exafarad: prefix!(exa); "EF", "exafarad", "exafarads";
    petafarad: prefix!(peta); "PF", "petafarad", "petafarads";
    terafarad: prefix!(tera); "TF", "terafarad", "terafarads";
    gigafarad: prefix!(giga); "GF", "gigafarad", "gigafarads";
    megafarad: prefix!(mega); "MF", "megafarad", "megafarads";
    kilofarad: prefix!(kilo); "kF", "kilofarad", "kilofarads";
    hectofarad: prefix!(hecto); "hF", "hectofarad", "hectofarads";
    decafarad: prefix!(deca); "daF", "decafarad", "decafarads";
    farad: prefix!(none); "F", "farad", "farads";
    decifarad: prefix!(deci); "dF", "decifarad", "decifarads";
    centifarad: prefix!(centi); "cF", "centifarad", "centifarads";
    millifarad: prefix!(milli); "mF", "millifarad", "millifarads";
    microfarad: prefix!(micro); "µF", "microfarad", "microfarads";
    nanofarad: prefix!(nano); "nF", "nanofarad", "nanofarads";
    picofarad: prefix!(pico); "pF", "picofarad", "picofarads";
    femtofarad: prefix!(femto); "fF", "femtofarad", "femtofarads";
    attofarad: prefix!(atto); "aF", "attofarad", "attofarads";
    zeptofarad: prefix!(zepto); "zF", "zeptofarad", "zeptofarads";
    yoctofarad: prefix!(yocto); "yF", "yoctofarad", "yoctofarads";
    abfarad: 1.0_E9; "abF", "abfarad", "abfarads";
    statfarad: 1.112_650_E-12; "statF", "statfarad", "statfarads";
}

quantity! {
    /// Catalytic activity (base unit katal, mol · s⁻¹).
    catalytic_activity: CatalyticActivity = Quantity<s<-1, mol>>;
    yottakatal: prefix!(yotta); "Ykat", "yottakatal", "yottakatals";
    zettakatal: prefix!(zetta); "Zkat", "zettakatal", "zettakatals";
    exakatal: prefix!(exa); "Ekat", "exakatal", "exakatals";
    petakatal: prefix!(peta); "Pkat", "petakatal", "petakatals";
    terakatal: prefix!(tera); "Tkat", "terakatal", "terakatals";
    gigakatal: prefix!(giga); "Gkat", "gigakatal", "gigakatals";
    megakatal: prefix!(mega); "Mkat", "megakatal", "megakatals";
    kilokatal: prefix!(kilo); "kkat", "kilokatal", "kilokatals";
    hectokatal: prefix!(hecto); "hkat", "hectokatal", "hectokatals";
    decakatal: prefix!(deca); "dakat", "decakatal", "decakatals";
    katal: prefix!(none); "kat", "katal", "katals";
    decikatal: prefix!(deci); "dkat", "decikatal", "decikatals";
    centikatal: prefix!(centi); "ckat", "centikatal", "centikatals";
    millikatal: prefix!(milli); "mkat", "millikatal", "millikatals";
    microkatal: prefix!(micro); "µkat", "microkatal", "microkatals";
    nanokatal: prefix!(nano); "nkat", "nanokatal", "nanokatals";
    picokatal: prefix!(pico); "pkat", "picokatal", "picokatals";
    femtokatal: prefix!(femto); "fkat", "femtokatal", "femtokatals";
    attokatal: prefix!(atto); "akat", "attokatal", "attokatals";
    zeptokatal: prefix!(zepto); "zkat", "zeptokatal", "zeptokatals";
    yoctokatal: prefix!(yocto); "ykat", "yoctokatal", "yoctokatals";
    yotta_enzyme_unit: prefix!(yotta) * prefix!(micro) / 6.0_E1; "YU", "yotta enzyme unit", "yotta enzyme units";
    zetta_enzyme_unit: prefix!(zetta) * prefix!(micro) / 6.0_E1; "ZU", "zetta enzyme unit", "zetta enzyme units";
    exa_enzyme_unit: prefix!(exa) * prefix!(micro) / 6.0_E1; "EU", "exa enzyme unit", "exa enzyme units";
    peta_enzyme_unit: prefix!(peta) * prefix!(micro) / 6.0_E1; "PU", "peta enzyme unit", "peta enzyme units";
    tera_enzyme_unit: prefix!(tera) * prefix!(micro) / 6.0_E1; "TU", "tera enzyme unit", "tera enzyme units";
    giga_enzyme_unit: prefix!(giga) * prefix!(micro) / 6.0_E1; "GU", "giga enzyme unit", "giga enzyme units";
    mega_enzyme_unit: prefix!(mega) * prefix!(micro) / 6.0_E1; "MU", "mega enzyme unit", "mega enzyme units";
    kilo_enzyme_unit: prefix!(kilo) * prefix!(micro) / 6.0_E1; "kU", "kilo enzyme unit", "kilo enzyme units";
    hecto_enzyme_unit: prefix!(hecto) * prefix!(micro) / 6.0_E1; "hU", "hecto enzyme unit", "hecto enzyme units";
    deca_enzyme_unit: prefix!(deca) * prefix!(micro) / 6.0_E1; "daU", "deca enzyme unit", "deca enzyme units";
    enzyme_unit: prefix!(none) * prefix!(micro) / 6.0_E1; "U", "enzyme unit", "enzyme units";
    deci_enzyme_unit: prefix!(deci) * prefix!(micro) / 6.0_E1; "dU", "deci enzyme unit", "deci enzyme units";
    centi_enzyme_unit: prefix!(centi) * prefix!(micro) / 6.0_E1; "cU", "centi enzyme unit", "centi enzyme units";
    milli_enzyme_unit: prefix!(milli) * prefix!(micro) / 6.0_E1; "mU", "milli enzyme unit", "milli enzyme units";
    micro_enzyme_unit: prefix!(micro) * prefix!(micro) / 6.0_E1; "μU", "micro enzyme unit", "micro enzyme units";
    nano_enzyme_unit: prefix!(nano) * prefix!(micro) / 6.0_E1; "nU", "nano enzyme unit", "nano enzyme units";
    pico_enzyme_unit: prefix!(pico) * prefix!(micro) / 6.0_E1; "pU", "pico enzyme unit", "pico enzyme units";
    femto_enzyme_unit: prefix!(femto) * prefix!(micro) / 6.0_E1; "fU", "femto enzyme unit", "femto enzyme units";
    atto_enzyme_unit: prefix!(atto) * prefix!(micro) / 6.0_E1; "aU", "atto enzyme unit", "atto enzyme units";
    zepto_enzyme_unit: prefix!(zepto) * prefix!(micro) / 6.0_E1; "zU", "zepto enzyme unit", "zepto enzyme units";
    yocto_enzyme_unit: prefix!(yocto) * prefix!(micro) / 6.0_E1; "yU", "yocto enzyme unit", "yocto enzyme units";
    particle_per_second: 1.0_E0 / 6.022_140_76_E23; "particle/s", "particle per second", "particles per second";
    mole_per_second: prefix!(none); "mol/s", "mole per second", "moles per second";
    standard_centimeter_per_minute: 1_E5 * prefix!(micro) / 8.314_462_618 / 273.15 / 60.0; "sccm", "standard centimeter per minute", "standard centimeters per minute";
    standard_liter_per_minute: 1_E5 * prefix!(milli) / 8.314_462_618 / 273.15 / 60.0; "slm", "standard liter per minute", "standard liters per minute";
    standard_cubic_meter_per_minute: 1_E5 * prefix!(none) / 8.314_462_618 / 273.15 / 60.0; "m³(STP)/min", "standard cubic meter per minute", "standard cubic meters per minute";
    standard_cubic_foot_per_minute: 1_E5 * 2.831_685_E-2 / 8.314_462_618 / 273.15 / 60.0; "scfm", "standard cubic foot per minute", "standard cubic feet per minute";
}

quantity! {
    /// Catalytic activity concentration (base unit katal per cubic meter, mol · s⁻¹ · m⁻³).
    catalytic_activity_concentration: CatalyticActivityConcentration = Quantity<m<-3, s<-1, mol>>, ConstituentConcentrationKind>;
    yottakatal_per_cubic_meter: prefix!(yotta); "Ykat/m³", "yottakatal per cubic meter", "yottakatals per cubic meter";
    zettakatal_per_cubic_meter: prefix!(zetta); "Zkat/m³", "zettakatal per cubic meter", "zettakatals per cubic meter";
    exakatal_per_cubic_meter: prefix!(exa); "Ekat/m³", "exakatal per cubic meter", "exakatals per cubic meter";
    petakatal_per_cubic_meter: prefix!(peta); "Pkat/m³", "petakatal per cubic meter", "petakatals per cubic meter";
    terakatal_per_cubic_meter: prefix!(tera); "Tkat/m³", "terakatal per cubic meter", "terakatals per cubic meter";
    gigakatal_per_cubic_meter: prefix!(giga); "Gkat/m³", "gigakatal per cubic meter", "gigakatals per cubic meter";
    megakatal_per_cubic_meter: prefix!(mega); "Mkat/m³", "megakatal per cubic meter", "megakatals per cubic meter";
    kilokatal_per_cubic_meter: prefix!(kilo); "kkat/m³", "kilokatal per cubic meter", "kilokatals per cubic meter";
    hectokatal_per_cubic_meter: prefix!(hecto); "hkat/m³", "hectokatal per cubic meter", "hectokatals per cubic meter";
    decakatal_per_cubic_meter: prefix!(deca); "dakat/m³", "decakatal per cubic meter", "decakatals per cubic meter";
    katal_per_cubic_meter: prefix!(none); "kat/m³", "katal per cubic meter", "katals per cubic meter";
    decikatal_per_cubic_meter: prefix!(deci); "dkat/m³", "decikatal per cubic meter", "decikatals per cubic meter";
    centikatal_per_cubic_meter: prefix!(centi); "ckat/m³", "centikatal per cubic meter", "centikatals per cubic meter";
    millikatal_per_cubic_meter: prefix!(milli); "mkat/m³", "millikatal per cubic meter", "millikatals per cubic meter";
    microkatal_per_cubic_meter: prefix!(micro); "µkat/m³", "microkatal per cubic meter", "microkatals per cubic meter";
    nanokatal_per_cubic_meter: prefix!(nano); "nkat/m³", "nanokatal per cubic meter", "nanokatals per cubic meter";
    picokatal_per_cubic_meter: prefix!(pico); "pkat/m³", "picokatal per cubic meter", "picokatals per cubic meter";
    femtokatal_per_cubic_meter: prefix!(femto); "fkat/m³", "femtokatal per cubic meter", "femtokatals per cubic meter";
    attokatal_per_cubic_meter: prefix!(atto); "akat/m³", "attokatal per cubic meter", "attokatals per cubic meter";
    zeptokatal_per_cubic_meter: prefix!(zepto); "zkat/m³", "zeptokatal per cubic meter", "zeptokatals per cubic meter";
    yoctokatal_per_cubic_meter: prefix!(yocto); "ykat/m³", "yoctokatal per cubic meter", "yoctokatals per cubic meter";
    kilokatal_per_cubic_decimeter: prefix!(kilo) / prefix!(deci) / prefix!(deci) / prefix!(deci); "kkat/dm³", "kilokatal per cubic decimeter", "kilokatals per cubic decimeter";
    kilokatal_per_liter: prefix!(kilo) / prefix!(milli); "kkat/L", "kilokatal per liter", "kilokatals per liter";
    katal_per_cubic_decimeter: prefix!(none) / prefix!(deci) / prefix!(deci) / prefix!(deci); "kat/dm³", "katal per cubic decimeter", "katals per cubic decimeter";
    katal_per_liter: prefix!(none) / prefix!(milli); "kat/L", "katal per liter", "katals per liter";
    millikatal_per_cubic_decimeter: prefix!(milli) / prefix!(deci) / prefix!(deci) / prefix!(deci); "mkat/dm³", "millikatal per cubic decimeter", "millikatals per cubic decimeter";
    millikatal_per_liter: prefix!(milli) / prefix!(milli); "mkat/L", "millikatal per liter", "millikatals per liter";
    microkatal_per_cubic_decimeter: prefix!(micro) / prefix!(deci) / prefix!(deci) / prefix!(deci); "μkat/dm³", "microkatal per cubic decimeter", "microkatals per cubic decimeter";
    microkatal_per_liter: prefix!(micro) / prefix!(milli); "μkat/L", "microkatal per liter", "microkatals per liter";
    nanokatal_per_cubic_decimeter: prefix!(nano) / prefix!(deci) / prefix!(deci) / prefix!(deci); "nkat/dm³", "nanokatal per cubic decimeter", "nanokatals per cubic decimeter";
    nanokatal_per_liter: prefix!(nano) / prefix!(milli); "nkat/L", "nanokatal per liter", "nanokatals per liter";
    picokatal_per_cubic_decimeter: prefix!(pico) / prefix!(deci) / prefix!(deci) / prefix!(deci); "pkat/dm³", "picokatal per cubic decimeter", "picokatals per cubic decimeter";
    picokatal_per_liter: prefix!(pico) / prefix!(milli); "pkat/L", "picokatal per liter", "picokatals per liter";
    femtokatal_per_cubic_decimeter: prefix!(femto) / prefix!(deci) / prefix!(deci) / prefix!(deci); "fkat/dm³", "femtokatal per cubic decimeter", "femtokatals per cubic decimeter";
    femtokatal_per_liter: prefix!(femto) / prefix!(milli); "fkat/L", "femtokatal per liter", "femtokatals per liter";
    kilokatal_per_deciliter: prefix!(kilo) / prefix!(deci) / prefix!(milli); "kkat/dL", "kilokatal per deciliter", "kilokatals per deciliter";
    katal_per_deciliter: prefix!(none) / prefix!(deci) / prefix!(milli); "kat/dL", "katal per deciliter", "katals per deciliter";
    millikatal_per_deciliter: prefix!(milli) / prefix!(deci) / prefix!(milli); "mkat/dL", "millikatal per deciliter", "millikatals per deciliter";
    microkatal_per_deciliter: prefix!(micro) / prefix!(deci) / prefix!(milli); "μkat/dL", "microkatal per deciliter", "microkatals per deciliter";
    nanokatal_per_deciliter: prefix!(nano) / prefix!(deci) / prefix!(milli); "nkat/dL", "nanokatal per deciliter", "nanokatals per deciliter";
    picokatal_per_deciliter: prefix!(pico) / prefix!(deci) / prefix!(milli); "pkat/dL", "picokatal per deciliter", "picokatals per deciliter";
    femtokatal_per_deciliter: prefix!(femto) / prefix!(deci) / prefix!(milli); "fkat/dL", "femtokatal per deciliter", "femtokatals per deciliter";
    kilokatal_per_milliliter: prefix!(kilo) / prefix!(milli) / prefix!(milli); "kkat/mL", "kilokatal per milliliter", "kilokatals per milliliter";
    katal_per_milliliter: prefix!(none) / prefix!(milli) / prefix!(milli); "kat/mL", "katal per milliliter", "katals per milliliter";
    millikatal_per_milliliter: prefix!(milli) / prefix!(milli) / prefix!(milli); "mkat/mL", "millikatal per milliliter", "millikatals per milliliter";
    microkatal_per_milliliter: prefix!(micro) / prefix!(milli) / prefix!(milli); "μkat/mL", "microkatal per milliliter", "microkatals per milliliter";
    nanokatal_per_milliliter: prefix!(nano) / prefix!(milli) / prefix!(milli); "nkat/mL", "nanokatal per milliliter", "nanokatals per milliliter";
    picokatal_per_milliliter: prefix!(pico) / prefix!(milli) / prefix!(milli); "pkat/mL", "picokatal per milliliter", "picokatals per milliliter";
    femtokatal_per_milliliter: prefix!(femto) / prefix!(milli) / prefix!(milli); "fkat/mL", "femtokatal per milliliter", "femtokatals per milliliter";
    yotta_enzyme_unit_per_cubic_meter: prefix!(yotta) * prefix!(micro) / 6.0_E1; "YU/m³", "yotta enzyme unit per cubic meter", "yotta enzyme units per cubic meter";
    zetta_enzyme_unit_per_cubic_meter: prefix!(zetta) * prefix!(micro) / 6.0_E1; "ZU/m³", "zetta enzyme unit per cubic meter", "zetta enzyme units per cubic meter";
    exa_enzyme_unit_per_cubic_meter: prefix!(exa) * prefix!(micro) / 6.0_E1; "EU/m³", "exa enzyme unit per cubic meter", "exa enzyme units per cubic meter";
    peta_enzyme_unit_per_cubic_meter: prefix!(peta) * prefix!(micro) / 6.0_E1; "PU/m³", "peta enzyme unit per cubic meter", "peta enzyme units per cubic meter";
    tera_enzyme_unit_per_cubic_meter: prefix!(tera) * prefix!(micro) / 6.0_E1; "TU/m³", "tera enzyme unit per cubic meter", "tera enzyme units per cubic meter";
    giga_enzyme_unit_per_cubic_meter: prefix!(giga) * prefix!(micro) / 6.0_E1; "GU/m³", "giga enzyme unit per cubic meter", "giga enzyme units per cubic meter";
    mega_enzyme_unit_per_cubic_meter: prefix!(mega) * prefix!(micro) / 6.0_E1; "MU/m³", "mega enzyme unit per cubic meter", "mega enzyme units per cubic meter";
    kilo_enzyme_unit_per_cubic_meter: prefix!(kilo) * prefix!(micro) / 6.0_E1; "kU/m³", "kilo enzyme unit per cubic meter", "kilo enzyme units per cubic meter";
    hecto_enzyme_unit_per_cubic_meter: prefix!(hecto) * prefix!(micro) / 6.0_E1; "hU/m³", "hecto enzyme unit per cubic meter", "hecto enzyme units per cubic meter";
    deca_enzyme_unit_per_cubic_meter: prefix!(deca) * prefix!(micro) / 6.0_E1; "daU/m³", "deca enzyme unit per cubic meter", "deca enzyme units per cubic meter";
    enzyme_unit_per_cubic_meter: prefix!(none) * prefix!(micro) / 6.0_E1; "U/m³", "enzyme unit per cubic meter", "enzyme units per cubic meter";
    deci_enzyme_unit_per_cubic_meter: prefix!(deci) * prefix!(micro) / 6.0_E1; "dU/m³", "deci enzyme unit per cubic meter", "deci enzyme units per cubic meter";
    centi_enzyme_unit_per_cubic_meter: prefix!(centi) * prefix!(micro) / 6.0_E1; "cU/m³", "centi enzyme unit per cubic meter", "centi enzyme units per cubic meter";
    milli_enzyme_unit_per_cubic_meter: prefix!(milli) * prefix!(micro) / 6.0_E1; "mU/m³", "milli enzyme unit per cubic meter", "milli enzyme units per cubic meter";
    micro_enzyme_unit_per_cubic_meter: prefix!(micro) * prefix!(micro) / 6.0_E1; "µU/m³", "micro enzyme unit per cubic meter", "micro enzyme units per cubic meter";
    nano_enzyme_unit_per_cubic_meter: prefix!(nano) * prefix!(micro) / 6.0_E1; "nU/m³", "nano enzyme unit per cubic meter", "nano enzyme units per cubic meter";
    pico_enzyme_unit_per_cubic_meter: prefix!(pico) * prefix!(micro) / 6.0_E1; "pU/m³", "pico enzyme unit per cubic meter", "pico enzyme units per cubic meter";
    femto_enzyme_unit_per_cubic_meter: prefix!(femto) * prefix!(micro) / 6.0_E1; "fU/m³", "femto enzyme unit per cubic meter", "femto enzyme units per cubic meter";
    atto_enzyme_unit_per_cubic_meter: prefix!(atto) * prefix!(micro) / 6.0_E1; "aU/m³", "atto enzyme unit per cubic meter", "atto enzyme units per cubic meter";
    zepto_enzyme_unit_per_cubic_meter: prefix!(zepto) * prefix!(micro) / 6.0_E1; "zU/m³", "zepto enzyme unit per cubic meter", "zepto enzyme units per cubic meter";
    yocto_enzyme_unit_per_cubic_meter: prefix!(yocto) * prefix!(micro) / 6.0_E1; "yU/m³", "yocto enzyme unit per cubic meter", "yocto enzyme units per cubic meter";
    kilo_enzyme_unit_per_cubic_decimeter: prefix!(kilo) * prefix!(micro) / 6.0_E1 / prefix!(milli); "kU/dm³", "kilo enzyme unit per cubic decimeter", "kilo enzyme units per cubic decimeter";
    kilo_enzyme_unit_per_liter: prefix!(kilo) * prefix!(micro) / 6.0_E1 / prefix!(milli); "kU/L", "kilo enzyme unit per liter", "kilo enzyme units per liter";
    enzyme_unit_per_cubic_decimeter: prefix!(none) * prefix!(micro) / 6.0_E1 / prefix!(milli); "U/dm³", "enzyme unit per cubic decimeter", "enzyme units per cubic decimeter";
    enzyme_unit_per_liter: prefix!(none) * prefix!(micro) / 6.0_E1 / prefix!(milli); "U/L", "enzyme unit per liter", "enzyme units per liter";
    milli_enzyme_unit_per_cubic_decimeter: prefix!(milli) * prefix!(micro) / 6.0_E1 / prefix!(milli); "mU/dm³", "milli enzyme unit per cubic decimeter", "milli enzyme units per cubic decimeter";
    milli_enzyme_unit_per_liter: prefix!(milli) * prefix!(micro) / 6.0_E1 / prefix!(milli); "mU/L", "milli enzyme unit per liter", "milli enzyme units per liter";
    micro_enzyme_unit_per_cubic_decimeter: prefix!(micro) * prefix!(micro) / 6.0_E1 / prefix!(milli); "μU/dm³", "micro enzyme unit per cubic decimeter", "micro enzyme units per cubic decimeter";
    micro_enzyme_unit_per_liter: prefix!(micro) * prefix!(micro) / 6.0_E1 / prefix!(milli); "μU/L", "micro enzyme unit per liter", "micro enzyme units per liter";
    nano_enzyme_unit_per_cubic_decimeter: prefix!(nano) * prefix!(micro) / 6.0_E1 / prefix!(milli); "nU/dm³", "nano enzyme unit per cubic decimeter", "nano enzyme units per cubic decimeter";
    nano_enzyme_unit_per_liter: prefix!(nano) * prefix!(micro) / 6.0_E1 / prefix!(milli); "nU/L", "nano enzyme unit per liter", "nano enzyme units per liter";
    pico_enzyme_unit_per_cubic_decimeter: prefix!(pico) * prefix!(micro) / 6.0_E1 / prefix!(milli); "pU/dm³", "pico enzyme unit per cubic decimeter", "pico enzyme units per cubic decimeter";
    pico_enzyme_unit_per_liter: prefix!(pico) * prefix!(micro) / 6.0_E1 / prefix!(milli); "pU/L", "pico enzyme unit per liter", "pico enzyme units per liter";
    femto_enzyme_unit_per_cubic_decimeter: prefix!(femto) * prefix!(micro) / 6.0_E1 / prefix!(milli); "fU/dm³", "femto enzyme unit per cubic decimeter", "femto enzyme units per cubic decimeter";
    femto_enzyme_unit_per_liter: prefix!(femto) * prefix!(micro) / 6.0_E1 / prefix!(milli); "fU/L", "femto enzyme unit per liter", "femto enzyme units per liter";
    kilo_enzyme_unit_per_deciliter: prefix!(kilo) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "kU/dL", "kilo enzyme unit per deciliter", "kilo enzyme units per deciliter";
    enzyme_unit_per_deciliter: prefix!(none) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "U/dL", "enzyme unit per deciliter", "enzyme units per deciliter";
    milli_enzyme_unit_per_deciliter: prefix!(milli) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "mU/dL", "milli enzyme unit per deciliter", "milli enzyme units per deciliter";
    micro_enzyme_unit_per_deciliter: prefix!(micro) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "μU/dL", "micro enzyme unit per deciliter", "micro enzyme units per deciliter";
    nano_enzyme_unit_per_deciliter: prefix!(nano) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "nU/dL", "nano enzyme unit per deciliter", "nano enzyme units per deciliter";
    pico_enzyme_unit_per_deciliter: prefix!(pico) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "pU/dL", "pico enzyme unit per deciliter", "pico enzyme units per deciliter";
    femto_enzyme_unit_per_deciliter: prefix!(femto) * prefix!(micro) / 6.0_E1 / prefix!(deci) / prefix!(milli); "fU/dL", "femto enzyme unit per deciliter", "femto enzyme units per deciliter";
    kilo_enzyme_unit_per_milliliter: prefix!(kilo) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "kU/mL", "kilo enzyme unit per milliliter", "kilo enzyme units per milliliter";
    enzyme_unit_per_milliliter: prefix!(none) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "U/mL", "enzyme unit per milliliter", "enzyme units per milliliter";
    milli_enzyme_unit_per_milliliter: prefix!(milli) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "mU/mL", "milli enzyme unit per milliliter", "milli enzyme units per milliliter";
    micro_enzyme_unit_per_milliliter: prefix!(micro) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "μU/mL", "micro enzyme unit per milliliter", "micro enzyme units per milliliter";
    nano_enzyme_unit_per_milliliter: prefix!(nano) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "nU/mL", "nano enzyme unit per milliliter", "nano enzyme units per milliliter";
    pico_enzyme_unit_per_milliliter: prefix!(pico) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "pU/mL", "pico enzyme unit per milliliter", "pico enzyme units per milliliter";
    femto_enzyme_unit_per_milliliter: prefix!(femto) * prefix!(micro) / 6.0_E1 / prefix!(milli) / prefix!(milli); "fU/mL", "femto enzyme unit per milliliter", "femto enzyme units per milliliter";
    particle_per_second_cubic_meter: 1.0_E0 / 6.022_140_76_E23; "particle · s⁻¹ · m⁻³", "particle per second cubic meter", "particles per second cubic meter";
}

quantity! {
    /// Compressibility coefficient (base unit 1 / pascal, kg⁻¹ · m · s²).
    compressibility_coefficient: CompressibilityCoefficient = Quantity<m<1, kg<-1, s<2>>>>;
    per_yottapascal: prefix!(none) / prefix!(yotta); "YPa⁻¹", "per yottapascal", "per yottapascal";
    per_zettapascal: prefix!(none) / prefix!(zetta); "ZPa⁻¹", "per zettapascal", "per zettapascal";
    per_exapascal: prefix!(none) / prefix!(exa); "EPa⁻¹", "per exapascal", "per exapascal";
    per_petapascal: prefix!(none) / prefix!(peta); "PPa⁻¹", "per petapascal", "per petapascal";
    per_terapascal: prefix!(none) / prefix!(tera); "TPa⁻¹", "per terapascal", "per terapascal";
    per_gigapascal: prefix!(none) / prefix!(giga); "GPa⁻¹", "per gigapascal", "per gigapascal";
    per_megapascal: prefix!(none) / prefix!(mega); "MPa⁻¹", "per megapascal", "per megapascal";
    per_kilopascal: prefix!(none) / prefix!(kilo); "kPa⁻¹", "per kilopascal", "per kilopascal";
    per_hectopascal: prefix!(none) / prefix!(hecto); "hPa⁻¹", "per hectopascal", "per hectopascal";
    per_decapascal: prefix!(none) / prefix!(deca); "daPa⁻¹", "per decapascal", "per decapascal";
    per_pascal: prefix!(none); "Pa⁻¹", "per pascal", "per pascal";
    per_decipascal: prefix!(none) / prefix!(deci); "dPa⁻¹", "per decipascal", "per decipascal";
    per_centipascal: prefix!(none) / prefix!(centi); "cPa⁻¹", "per centipascal", "per centipascal";
    per_millipascal: prefix!(none) / prefix!(milli); "mPa⁻¹", "per millipascal", "per millipascal";
    per_micropascal: prefix!(none) / prefix!(micro); "µPa⁻¹", "per micropascal", "per micropascal";
    per_nanopascal: prefix!(none) / prefix!(nano); "nPa⁻¹", "per nanopascal", "per nanopascal";
    per_picopascal: prefix!(none) / prefix!(pico); "pPa⁻¹", "per picopascal", "per picopascal";
    per_femtopascal: prefix!(none) / prefix!(femto); "fPa⁻¹", "per femtopascal", "per femtopascal";
    per_attopascal: prefix!(none) / prefix!(atto); "aPa⁻¹", "per attopascal", "per attopascal";
    per_zeptopascal: prefix!(none) / prefix!(zepto); "zPa⁻¹", "per zeptopascal", "per zeptopascal";
    per_yoctopascal: prefix!(none) / prefix!(yocto); "yPa⁻¹", "per yoctopascal", "per yoctopascal";
    per_atmosphere: prefix!(none) / 1.013_25_E5; "atm⁻¹", "per atmosphere", "per atmosphere";
    per_atmosphere_technical: prefix!(none) / 9.806_65_E4; "at⁻¹", "per atmosphere (technical)", "per atmosphere (technical)";
    per_bar: prefix!(none) / 1.0_E5; "bar⁻¹", "per bar", "per bar";
    per_millibar: prefix!(none) / 1.0_E2; "mbar⁻¹", "per millibar", "per millibar";
}

quantity! {
    /// Curvature (base unit radian per meter, m⁻¹).
    curvature: Curvature = Quantity<m<-1>, AngleKind>;
    radian_per_meter: 1.0_E0; "rad/m", "radian per meter", "radians per meter";
    degree_per_meter: 1.745_329_251_994_329_5_E-2; "°/m", "degree per meter", "degrees per meter";
    radian_per_millimeter: 1000.0; "rad/mm", "radian per millimeter", "radians per millimeter";
    degree_per_millimeter: 1.745_329_251_994_329_5_E1; "°/mm", "degree per millimeter", "degrees per millimeter";
}

quantity! {
    /// Diffusion coefficient (base unit square meter per second, m² · s⁻¹).
    diffusion_coefficient: DiffusionCoefficient = Quantity<m<2, s<-1>>>;
    square_meter_per_second: prefix!(none); "m²/s", "square meter per second", "square meters per second";
    square_centimeter_per_second: prefix!(centi) * prefix!(centi); "cm²/s", "square centimeter per second", "square centimeters per second";
    square_millimeter_per_second: prefix!(milli) * prefix!(milli); "mm²/s", "square millimeter per second", "square millimeters per second";
    square_micrometer_per_second: prefix!(micro) * prefix!(micro); "µm²/s", "square micrometer per second", "square micrometers per second";
    square_nanometer_per_second: prefix!(nano) * prefix!(nano); "nm²/s", "square nanometer per second", "square nanometers per second";
    stokes: prefix!(centi) * prefix!(centi); "St", "Stokes", "Stokes";
    centistokes: prefix!(centi) * prefix!(centi) * prefix!(centi); "cSt", "centistokes", "centistokes";
}

quantity! {
    /// Dynamic viscosity (base unit pascal second, kg · m⁻¹ · s⁻¹).
    dynamic_viscosity: DynamicViscosity = Quantity<m<-1, kg<1, s<-1>>>>;
    pascal_second: prefix!(none); "Pa · s", "pascal second", "pascal seconds";
    millipascal_second: prefix!(milli); "mPa · s", "millipascal second", "millipascal seconds";
    micropascal_second: prefix!(micro); "µPa · s", "micropascal second", "micropascal seconds";
    poise: 1.0_E-1; "P", "poise", "poises";
    centipoise: prefix!(centi) * 1.0_E-1; "cP", "centipoise", "centipoises";
    pound_force_second_per_square_foot: 4.448_222_E0 / 3.048_E-1 / 3.048_E-1; "lbf · s/ft²", "pound-force second per square foot", "pound-force seconds per square foot";
    pound_force_second_per_square_inch: 4.448_222_E0 / 2.54_E-2 / 2.54_E-2; "lbf · s/in²", "pound-force second per square inch", "pound-force seconds per square inch";
    reyn: 4.448_222_E0 / 2.54_E-2 / 2.54_E-2; "reyn", "reyn", "reyns";
    pound_per_foot_second: 4.535_924_E-1 / 3.048_E-1; "lb/(ft · s)", "pound per foot second", "pounds per foot second";
    pound_per_foot_hour: 4.535_924_E-1 / 3.048_E-1 / 3.6_E3; "lb/(ft · h)", "pound per foot hour", "pounds per foot hour";
    slug_per_foot_second: 1.459_390_E1 / 3.048_E-1; "slug/(ft · s)", "slug per foot second", "slugs per foot second";
    gram_per_centimeter_second: prefix!(milli) / prefix!(centi); "g/(cm · s)", "gram per centimeter second", "grams per centimeter second";
}

quantity! {
    /// Electric charge (base unit coulomb, A · s).
    electric_charge: ElectricCharge = Quantity<s<1, A>>;
    yottacoulomb: prefix!(yotta); "YC", "yottacoulomb", "yottacoulombs";
    zettacoulomb: prefix!(zetta); "ZC", "zettacoulomb", "zettacoulombs";
    exacoulomb: prefix!(exa); "EC", "exacoulomb", "exacoulombs";
    petacoulomb: prefix!(peta); "PC", "petacoulomb", "petacoulombs";
    teracoulomb: prefix!(tera); "TC", "teracoulomb", "teracoulombs";
    gigacoulomb: prefix!(giga); "GC", "gigacoulomb", "gigacoulombs";
    megacoulomb: prefix!(mega); "MC", "megacoulomb", "megacoulombs";
    kilocoulomb: prefix!(kilo); "kC", "kilocoulomb", "kilocoulombs";
    hectocoulomb: prefix!(hecto); "hC", "hectocoulomb", "hectocoulombs";
    decacoulomb: prefix!(deca); "daC", "decacoulomb", "decacoulombs";
    coulomb: prefix!(none); "C", "coulomb", "coulombs";
    decicoulomb: prefix!(deci); "dC", "decicoulomb", "decicoulombs";
    centicoulomb: prefix!(centi); "cC", "centicoulomb", "centicoulombs";
    millicoulomb: prefix!(milli); "mC", "millicoulomb", "millicoulombs";
    microcoulomb: prefix!(micro); "µC", "microcoulomb", "microcoulombs";
    nanocoulomb: prefix!(nano); "nC", "nanocoulomb", "nanocoulombs";
    picocoulomb: prefix!(pico); "pC", "picocoulomb", "picocoulombs";
    femtocoulomb: prefix!(femto); "fC", "femtocoulomb", "femtocoulombs";
    attocoulomb: prefix!(atto); "aC", "attocoulomb", "attocoulombs";
    zeptocoulomb: prefix!(zepto); "zC", "zeptocoulomb", "zeptocoulombs";
    yoctocoulomb: prefix!(yocto); "yC", "yoctocoulomb", "yoctocoulombs";
    petaampere_hour: 3.6_E18; "PA · h", "petaampere hour", "petaampere hours";
    teraampere_hour: 3.6_E15; "TA · h", "teraampere hour", "teraampere hours";
    gigaampere_hour: 3.6_E12; "GA · h", "gigaampere hour", "gigaampere hours";
    megaampere_hour: 3.6_E9; "MA · h", "megaampere hour", "megaampere hours";
    kiloampere_hour: 3.6_E6; "kA · h", "kiloampere hour", "kiloampere hours";
    hectoampere_hour: 3.6_E5; "hA · h", "hectoampere hour", "hectoampere hours";
    decaampere_hour: 3.6_E4; "daA · h", "decaampere hour", "decaampere hours";
    ampere_hour: 3.6_E3; "A · h", "ampere hour", "ampere hours";
    milliampere_hour: 3.6_E0; "mA · h", "milliampere hour", "milliampere hours";
    microampere_hour: 3.6_E-3; "µA · h", "microampere hour", "microampere hours";
    elementary_charge: 1.602_176_634_E-19; "e", "elementary charge", "elementary charges";
    atomic_unit_of_charge: 1.602_176_634_E-19; "a.u. of charge", "atomic unit of charge", "atomic units of charge";
    abcoulomb: 1.0_E1; "abC", "abcoulomb", "abcoulombs";
    faraday: 9.648_531_E4; "F", "faraday", "faradays";
    franklin: 3.335_641_E-10; "Fr", "franklin", "franklins";
    statcoulomb: 3.335_641_E-10; "statC", "statcoulomb", "statcoulombs";
}

quantity! {
    /// Electric charge areal density (base unit coulomb per square meter, m⁻² · A · s).
    electric_charge_areal_density: ElectricChargeArealDensity = Quantity<m<-2, s<1, A>>, ConstituentConcentrationKind>;
    coulomb_per_square_meter: prefix!(none); "C/m²", "coulomb per square meter", "coulombs per square meter";
    coulomb_per_square_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi); "C/cm²", "coulomb per square centimeter", "coulombs per square centimeter";
}

quantity! {
    /// Electric charge linear density (base unit coulomb per meter, m⁻¹ · A · s).
    electric_charge_linear_density: ElectricChargeLinearDensity = Quantity<m<-1, s<1, A>>, ConstituentConcentrationKind>;
    coulomb_per_meter: prefix!(none); "C/m", "coulomb per meter", "coulombs per meter";
    coulomb_per_centimeter: prefix!(none) / prefix!(centi); "C/cm", "coulomb per centimeter", "coulombs per centimeter";
}

quantity! {
    /// Electric charge volumetric density (base unit coulomb per cubic meter, m⁻³ · A · s).
    electric_charge_volumetric_density: ElectricChargeVolumetricDensity = Quantity<m<-3, s<1, A>>, ConstituentConcentrationKind>;
    coulomb_per_cubic_meter: prefix!(none); "C/m³", "coulomb per cubic meter", "coulombs per cubic meter";
    coulomb_per_cubic_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi) / prefix!(centi); "C/cm³", "coulomb per cubic centimeter", "coulombs per cubic centimeter";
}

quantity! {
    /// Electric current (base unit ampere, A).
    electric_current: ElectricCurrent = Quantity<A>;
    yottaampere: prefix!(yotta); "YA", "yottaampere", "yottaamperes";
    zettaampere: prefix!(zetta); "ZA", "zettaampere", "zettaamperes";
    exaampere: prefix!(exa); "EA", "exaampere", "exaamperes";
    petaampere: prefix!(peta); "PA", "petaampere", "petaamperes";
    teraampere: prefix!(tera); "TA", "teraampere", "teraamperes";
    gigaampere: prefix!(giga); "GA", "gigaampere", "gigaamperes";
    megaampere: prefix!(mega); "MA", "megaampere", "megaamperes";
    kiloampere: prefix!(kilo); "kA", "kiloampere", "kiloamperes";
    hectoampere: prefix!(hecto); "hA", "hectoampere", "hectoamperes";
    decaampere: prefix!(deca); "daA", "decaampere", "decaamperes";
    ampere: prefix!(none); "A", "ampere", "amperes";
    deciampere: prefix!(deci); "dA", "deciampere", "deciamperes";
    centiampere: prefix!(centi); "cA", "centiampere", "centiamperes";
    milliampere: prefix!(milli); "mA", "milliampere", "milliamperes";
    microampere: prefix!(micro); "µA", "microampere", "microamperes";
    nanoampere: prefix!(nano); "nA", "nanoampere", "nanoamperes";
    picoampere: prefix!(pico); "pA", "picoampere", "picoamperes";
    femtoampere: prefix!(femto); "fA", "femtoampere", "femtoamperes";
    attoampere: prefix!(atto); "aA", "attoampere", "attoamperes";
    zeptoampere: prefix!(zepto); "zA", "zeptoampere", "zeptoamperes";
    yoctoampere: prefix!(yocto); "yA", "yoctoampere", "yoctoamperes";
    elementary_charge_per_second: 1.602_176_634_E-19; "e/s", "elementary charge per second", "elementary charges per second";
    atomic_unit_of_charge_per_second: 1.602_176_634_E-19; "a.u. of charge/s", "atomic unit of charge per second", "atomic units of charge per second";
    abampere: 1.0_E1; "abA", "abampere", "abamperes";
    gilbert: 7.957_747_E-1; "Gi", "gilbert", "gilberts";
    statampere: 3.335_641_E-10; "statA", "statampere", "statamperes";
}

quantity! {
    /// Electric current density (base unit ampere per square meter, m⁻² · A).
    electric_current_density: ElectricCurrentDensity = Quantity<m<-2, A>, ConstituentConcentrationKind>;
    ampere_per_square_meter: prefix!(none); "A/m²", "ampere per square meter", "amperes per square meter";
    ampere_per_square_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi); "A/cm²", "ampere per square centimeter", "amperes per square centimeter";
    ampere_per_square_millimeter: prefix!(none) / prefix!(milli) / prefix!(milli); "A/mm²", "ampere per square millimeter", "amperes per square millimeter";
}

quantity! {
    /// Electric dipole moment (base unit coulomb meter, m · s · A).
    electric_dipole_moment: ElectricDipoleMoment = Quantity<m<1, s<1, A>>>;
    coulomb_meter: prefix!(none); "C · m", "coulomb meter", "coulomb meters";
    atomic_unit_of_charge_centimeter: 1.602_176_634_E-19 * prefix!(centi); "a.u. of charge · cm", "atomic unit of charge centimeter", "atomic unit of charge centimeters";
    elementary_charge_centimeter: 1.602_176_634_E-19 * prefix!(centi); "e · cm", "elementary charge centimeter", "elementary charge centimeters";
    debye: 1.0 / 299_792_458.0 * 1.0_E-21; "D", "debye", "debyes";
    atomic_unit_of_electric_dipole_moment: 8.478_353_625_540_766_E-30; "e · a₀", "atomic unit of electric dipole moment", "atomic units of electric dipole moment";
}

quantity! {
    /// Electric displacement field (base unit coulomb per square meter, m⁻² · A · s).
    electric_displacement_field: ElectricDisplacementField = Quantity<m<-2, s<1, A>>>;
    coulomb_per_square_meter: prefix!(none); "C/m²", "coulomb per square meter", "coulombs per square meter";
    coulomb_per_square_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi); "C/cm²", "coulomb per square centimeter", "coulombs per square centimeter";
}

quantity! {
    /// Electric field (base unit volt per meter, m ⋅ kg ⋅ s⁻³ ⋅ A⁻¹).
    electric_field: ElectricField = Quantity<m<1, kg<1, s<-3, A<-1>>>>>;
    volt_per_meter: prefix!(none); "V/m", "volt per meter", "volts per meter";
    volt_per_centimeter: prefix!(none) / prefix!(centi); "V/cm", "volt per centimeter", "volts per centimeter";
    volt_per_millimeter: prefix!(none) / prefix!(milli); "V/mm", "volt per millimeter", "volts per millimeter";
    volt_per_micrometer: prefix!(none) / prefix!(micro); "V/μm", "volt per micrometer", "volts per micrometer";
    kilovolt_per_millimeter: prefix!(kilo) / prefix!(milli); "kV/mm", "kilovolt per millimeter", "kilovolts per millimeter";
    megavolt_per_meter: prefix!(mega); "MV/m", "megavolt per meter", "megavolts per meter";
    megavolt_per_centimeter: prefix!(mega) / prefix!(centi); "MV/cm", "megavolt per centimeter", "megavolts per centimeter";
    volt_per_mil: prefix!(none) / 2.54_E-5; "V/mil", "volt per mil", "volts per mil";
    atomic_unit_of_electric_field: 5.142_206_747_632_595_E11; "a.u. of electric field", "atomic unit of electric field", "atomic units of electric field";
}

quantity! {
    /// Electric Flux (base unit volt meter, m³ ⋅ kg ⋅ s⁻³ ⋅ A⁻¹).
    electric_flux: ElectricFlux = Quantity<m<3, kg<1, s<-3, A<-1>>>>>;
    volt_meter: prefix!(none); "V ⋅ m", "volt meter", "volt meters";
    volt_centimeter: prefix!(none) * prefix!(centi); "V ⋅ cm", "volt centimeter", "volt centimeters";
}

quantity! {
    /// Electric permittivity (base unit farad per meter, m⁻³ · kg⁻¹ · s⁴ · A²).
    electric_permittivity: ElectricPermittivity = Quantity<m<-3, kg<-1, s<4, A<2>>>>>;
    farad_per_meter: prefix!(none); "F/m", "farad per meter", "farads per meter";
    vacuum_electric_permittivity: 8.854_187_812_8_E-12; "ε₀", "vacuum electric permittivity", "vacuum electric permittivity";
}

quantity! {
    /// Electric potential (base unit volt, m² · kg · s⁻³ · A⁻¹).
    electric_potential: ElectricPotential = Quantity<m<2, kg<1, s<-3, A<-1>>>>>;
    yottavolt: prefix!(yotta); "YV", "yottavolt", "yottavolts";
    zettavolt: prefix!(zetta); "ZV", "zettavolt", "zettavolts";
    exavolt: prefix!(exa); "EV", "exavolt", "exavolts";
    petavolt: prefix!(peta); "PV", "petavolt", "petavolts";
    teravolt: prefix!(tera); "TV", "teravolt", "teravolts";
    gigavolt: prefix!(giga); "GV", "gigavolt", "gigavolts";
    megavolt: prefix!(mega); "MV", "megavolt", "megavolts";
    kilovolt: prefix!(kilo); "kV", "kilovolt", "kilovolts";
    hectovolt: prefix!(hecto); "hV", "hectovolt", "hectovolts";
    decavolt: prefix!(deca); "daV", "decavolt", "decavolts";
    volt: prefix!(none); "V", "volt", "volts";
    decivolt: prefix!(deci); "dV", "decivolt", "decivolts";
    centivolt: prefix!(centi); "cV", "centivolt", "centivolts";
    millivolt: prefix!(milli); "mV", "millivolt", "millivolts";
    microvolt: prefix!(micro); "µV", "microvolt", "microvolts";
    nanovolt: prefix!(nano); "nV", "nanovolt", "nanovolts";
    picovolt: prefix!(pico); "pV", "picovolt", "picovolts";
    femtovolt: prefix!(femto); "fV", "femtovolt", "femtovolts";
    attovolt: prefix!(atto); "aV", "attovolt", "attovolts";
    zeptovolt: prefix!(zepto); "zV", "zeptovolt", "zeptovolts";
    yoctovolt: prefix!(yocto); "yV", "yoctovolt", "yoctovolts";
    abvolt: 1.0_E-8; "abV", "abvolt", "abvolts";
    statvolt: 2.997_925_E2; "statV", "statvolt", "statvolts";
}

quantity! {
    /// Electric quadrupole moment (base unit coulomb square meter, m² · s · A).
    electric_quadrupole_moment: ElectricQuadrupoleMoment = Quantity<m<2, s<1, A>>>;
    coulomb_square_meter: prefix!(none); "C · m²", "coulomb square meter", "coulomb square meters";
    elementary_charge_barn: 1.602_176_634_E-19 * 1.0_E-28; "e · b", "elementary charge barn", "elementary charge barns";
    atomic_unit_of_electric_quadrupole_moment: 4.486_551_524_613_E-40; "e · a₀²", "atomic unit of electric quadrupole moment", "atomic units of electric quadrupole moment";
}

quantity! {
    /// Electrical conductance (base unit siemens, m⁻² · kg⁻¹ · s³ · A²).
    electrical_conductance: ElectricalConductance = Quantity<m<-2, kg<-1, s<3, A<2>>>>>;
    yottasiemens: prefix!(yotta); "YS", "yottasiemens", "yottasiemens";
    zettasiemens: prefix!(zetta); "ZS", "zettasiemens", "zettasiemens";
    exasiemens: prefix!(exa); "ES", "exasiemens", "exasiemens";
    petasiemens: prefix!(peta); "PS", "petasiemens", "petasiemens";
    terasiemens: prefix!(tera); "TS", "terasiemens", "terasiemens";
    gigasiemens: prefix!(giga); "GS", "gigasiemens", "gigasiemens";
    megasiemens: prefix!(mega); "MS", "megasiemens", "megasiemens";
    kilosiemens: prefix!(kilo); "kS", "kilosiemens", "kilosiemens";
    hectosiemens: prefix!(hecto); "hS", "hectosiemens", "hectosiemens";
    decasiemens: prefix!(deca); "daS", "decasiemens", "decasiemens";
    siemens: prefix!(none); "S", "siemens", "siemens";
    mho: prefix!(none); "℧", "mho", "mhos";
    decisiemens: prefix!(deci); "dS", "decisiemens", "decisiemens";
    centisiemens: prefix!(centi); "cS", "centisiemens", "centisiemens";
    millisiemens: prefix!(milli); "mS", "millisiemens", "millisiemens";
    microsiemens: prefix!(micro); "µS", "microsiemens", "microsiemens";
    nanosiemens: prefix!(nano); "nS", "nanosiemens", "nanosiemens";
    picosiemens: prefix!(pico); "pS", "picosiemens", "picosiemens";
    femtosiemens: prefix!(femto); "fS", "femtosiemens", "femtosiemens";
    attosiemens: prefix!(atto); "aS", "attosiemens", "attosiemens";
    zeptosiemens: prefix!(zepto); "zS", "zeptosiemens", "zeptosiemens";
    yoctosiemens: prefix!(yocto); "yS", "yoctosiemens", "yoctosiemens";
    abmho: 1.0_E9; "abmho", "abmho", "abmhos";
    absiemens: 1.0_E9; "abS", "absiemens", "absiemens";
    statsiemens: 1.112_650_E-12; "statS", "statsiemens", "statsiemens";
    statmho: 1.112_650_E-12; "statmho", "statmho", "statmhos";
}

quantity! {
    /// Electrical conductivity (base unit siemens per meter, m⁻³ · kg⁻¹ · s³ · A²).
    electrical_conductivity: ElectricalConductivity = Quantity<m<-3, kg<-1, s<3, A<2>>>>>;
    siemens_per_meter: prefix!(none); "S/m", "siemens per meter", "siemens per meter";
    siemens_per_centimeter: prefix!(none) / prefix!(centi); "S/cm", "siemens per centimeter", "siemens per centimeter";
}

quantity! {
    /// Electrical mobility (base unit square meter per volt second, kg⁻¹ · s² · A).
    electrical_mobility: ElectricalMobility = Quantity<kg<-1, s<2, A>>>;
    square_meter_per_volt_second: prefix!(none); "m²/(V · s)", "square meter per volt second", "square meters per volt second";
    square_centimeter_per_volt_second: prefix!(centi) * prefix!(centi); "cm²/(V · s)", "square centimeter per volt second", "square centimeters per volt second";
}

quantity! {
    /// Electrical resistance (base unit ohm, m² · kg · s⁻³ · A⁻²).
    electrical_resistance: ElectricalResistance = Quantity<m<2, kg<1, s<-3, A<-2>>>>>;
    yottaohm: prefix!(yotta); "YΩ", "yottaohm", "yottaohms";
    zettaohm: prefix!(zetta); "ZΩ", "zettaohm", "zettaohms";
    exaohm: prefix!(exa); "EΩ", "exaohm", "exaohms";
    petaohm: prefix!(peta); "PΩ", "petaohm", "petaohms";
    teraohm: prefix!(tera); "TΩ", "teraohm", "teraohms";
    gigaohm: prefix!(giga); "GΩ", "gigaohm", "gigaohms";
    megaohm: prefix!(mega); "MΩ", "megaohm", "megaohms";
    kiloohm: prefix!(kilo); "kΩ", "kiloohm", "kiloohms";
    hectoohm: prefix!(hecto); "hΩ", "hectoohm", "hectoohms";
    decaohm: prefix!(deca); "daΩ", "decaohm", "decaohms";
    ohm: prefix!(none); "Ω", "ohm", "ohms";
    deciohm: prefix!(deci); "dΩ", "deciohm", "deciohms";
    centiohm: prefix!(centi); "cΩ", "centiohm", "centiohms";
    milliohm: prefix!(milli); "mΩ", "milliohm", "milliohms";
    microohm: prefix!(micro); "µΩ", "microohm", "microohms";
    nanoohm: prefix!(nano); "nΩ", "nanoohm", "nanoohms";
    picoohm: prefix!(pico); "pΩ", "picoohm", "picoohms";
    femtoohm: prefix!(femto); "fΩ", "femtoohm", "femtoohms";
    attoohm: prefix!(atto); "aΩ", "attoohm", "attoohms";
    zeptoohm: prefix!(zepto); "zΩ", "zeptoohm", "zeptoohms";
    yoctoohm: prefix!(yocto); "yΩ", "yoctoohm", "yoctoohms";
    abohm: 1.0_E-9; "abΩ", "abohm", "abohms";
    statohm: 8.987_552_917_115_481_E11; "statΩ", "statohm", "statohms";
}

quantity! {
    /// Electrical resistivity (base unit ohm meter, m³ · kg · s⁻³ · A⁻²).
    electrical_resistivity: ElectricalResistivity = Quantity<m<3, kg<1, s<-3, A<-2>>>>>;
    yottaohm_meter: prefix!(yotta); "YΩ · m", "yottaohm meter", "yottaohm meters";
    zettaohm_meter: prefix!(zetta); "ZΩ · m", "zettaohm meter", "zettaohm meters";
    exaohm_meter: prefix!(exa); "EΩ · m", "exaohm meter", "exaohm meters";
    petaohm_meter: prefix!(peta); "PΩ · m", "petaohm meter", "petaohm meters";
    teraohm_meter: prefix!(tera); "TΩ · m", "teraohm meter", "teraohm meters";
    gigaohm_meter: prefix!(giga); "GΩ · m", "gigaohm meter", "gigaohm meters";
    megaohm_meter: prefix!(mega); "MΩ · m", "megaohm meter", "megaohm meters";
    kiloohm_meter: prefix!(kilo); "kΩ · m", "kiloohm meter", "kiloohm meters";
    hectoohm_meter: prefix!(hecto); "hΩ · m", "hectoohm meter", "hectoohm meters";
    decaohm_meter: prefix!(deca); "daΩ · m", "decaohm meter", "decaohm meters";
    ohm_meter: prefix!(none); "Ω · m", "ohm meter", "ohm meters";
    deciohm_meter: prefix!(deci); "dΩ · m", "deciohm meter", "deciohm meters";
    centiohm_meter: prefix!(centi); "cΩ · m", "centiohm meter", "centiohm meters";
    milliohm_meter: prefix!(milli); "mΩ · m", "milliohm meter", "milliohm meters";
    microohm_meter: prefix!(micro); "µΩ · m", "microohm meter", "microohm meters";
    nanoohm_meter: prefix!(nano); "nΩ · m", "nanoohm meter", "nanoohm meters";
    picoohm_meter: prefix!(pico); "pΩ · m", "picoohm meter", "picoohm meters";
    femtoohm_meter: prefix!(femto); "fΩ · m", "femtoohm meter", "femtoohm meters";
    attoohm_meter: prefix!(atto); "aΩ · m", "attoohm meter", "attoohm meters";
    zeptoohm_meter: prefix!(zepto); "zΩ · m", "zeptoohm meter", "zeptoohm meters";
    yoctoohm_meter: prefix!(yocto); "yΩ · m", "yoctoohm meter", "yoctoohm meters";
    abohm_meter: 1.0_E-9; "abΩ · m", "abohm meter", "abohm meters";
    statohm_meter: 8.987_552_917_115_481_E11; "statΩ · m", "statohm meter", "statohm meters";
    ohm_centimeter: prefix!(none) * prefix!(centi); "Ω · cm", "ohm centimeter", "ohm centimeters";
    abohm_centimeter: 1.0_E-9 * prefix!(centi); "abΩ · cm", "abohm centimeter", "abohm centimeters";
    statohm_centimeter: 8.987_552_917_115_481_E11 * prefix!(centi); "statΩ · cm", "statohm centimeter", "statohm centimeters";
    ohm_inch: 2.54_E-2; "Ω · in", "ohm inch", "ohm inches";
    ohm_foot: 3.048_E-1; "Ω · ft", "ohm foot", "ohm feet";
    ohm_yard: 9.144_E-1; "Ω · yd", "ohm yard", "ohm yards";
    ohm_square_millimeter_per_meter: prefix!(milli) * prefix!(milli); "Ω · mm²/m", "ohm square millimeter per meter", "ohm square millimeters per meter";
}

quantity! {
    /// Energy (base unit joule, kg · m² · s⁻²).
    energy: Energy = Quantity<m<2, kg<1, s<-2>>>>;
    yottajoule: prefix!(yotta); "YJ", "yottajoule", "yottajoules";
    zettajoule: prefix!(zetta); "ZJ", "zettajoule", "zettajoules";
    exajoule: prefix!(exa); "EJ", "exajoule", "exajoules";
    petajoule: prefix!(peta); "PJ", "petajoule", "petajoules";
    terajoule: prefix!(tera); "TJ", "terajoule", "terajoules";
    gigajoule: prefix!(giga); "GJ", "gigajoule", "gigajoules";
    megajoule: prefix!(mega); "MJ", "megajoule", "megajoules";
    kilojoule: prefix!(kilo); "kJ", "kilojoule", "kilojoules";
    hectojoule: prefix!(hecto); "hJ", "hectojoule", "hectojoules";
    decajoule: prefix!(deca); "daJ", "decajoule", "decajoules";
    joule: prefix!(none); "J", "joule", "joules";
    decijoule: prefix!(deci); "dJ", "decijoule", "decijoules";
    centijoule: prefix!(centi); "cJ", "centijoule", "centijoules";
    millijoule: prefix!(milli); "mJ", "millijoule", "millijoules";
    microjoule: prefix!(micro); "µJ", "microjoule", "microjoules";
    nanojoule: prefix!(nano); "nJ", "nanojoule", "nanojoules";
    picojoule: prefix!(pico); "pJ", "picojoule", "picojoules";
    femtojoule: prefix!(femto); "fJ", "femtojoule", "femtojoules";
    attojoule: prefix!(atto); "aJ", "attojoule", "attojoules";
    zeptojoule: prefix!(zepto); "zJ", "zeptojoule", "zeptojoules";
    yoctojoule: prefix!(yocto); "yJ", "yoctojoule", "yoctojoules";
    petawatt_hour: 3.6_E18; "PW · h", "petawatt hour", "petawatt hours";
    terawatt_hour: 3.6_E15; "TW · h", "terawatt hour", "terawatt hours";
    gigawatt_hour: 3.6_E12; "GW · h", "gigawatt hour", "gigawatt hours";
    megawatt_hour: 3.6_E9; "MW · h", "megawatt hour", "megawatt hours";
    kilowatt_hour: 3.6_E6; "kW · h", "kilowatt hour", "kilowatt hours";
    hectowatt_hour: 3.6_E5; "hW · h", "hectowatt hour", "hectowatt hours";
    decawatt_hour: 3.6_E4; "daW · h", "decawatt hour", "decawatt hours";
    watt_hour: 3.6_E3; "W · h", "watt hour", "watt hours";
    milliwatt_hour: 3.6_E0; "mW · h", "milliwatt hour", "milliwatt hours";
    microwatt_hour: 3.6_E-3; "µW · h", "microwatt hour", "microwatt hours";
    petaelectronvolt: 1.602_176_634_E-4; "PeV", "petaelectronvolt", "petaelectronvolts";
    teraelectronvolt: 1.602_176_634_E-7; "TeV", "teraelectronvolt", "teraelectronvolts";
    gigaelectronvolt: 1.602_176_634_E-10; "GeV", "gigaelectronvolt", "gigaelectronvolts";
    megaelectronvolt: 1.602_176_634_E-13; "MeV", "megaelectronvolt", "megaelectronvolts";
    kiloelectronvolt: 1.602_176_634_E-16; "keV", "kiloelectronvolt", "kiloelectronvolts";
    hectoelectronvolt: 1.602_176_634_E-17; "heV", "hectoelectronvolt", "hectoelectronvolts";
    decaelectronvolt: 1.602_176_634_E-18; "daeV", "decaelectronvolt", "decaelectronvolts";
    electronvolt: 1.602_176_634_E-19; "eV", "electronvolt", "electronvolts";
    hartree: 4.359_744_722_207_1_E-18; "Eₕ", "hartree", "hartrees";
    btu_it: 1.055_056_E3; "Btu (IT)", "British thermal unit (IT)", "British thermal units (IT)";
    btu: 1.054_350_E3; "Btu", "British thermal unit", "British thermal units";
    btu_39: 1.059_67_E3; "Btu₃₉", "British thermal unit (39 °F)", "British thermal units (39 °F)";
    btu_59: 1.054_80_E3; "Btu₅₉", "British thermal unit (59 °F)", "British thermal units (59 °F)";
    btu_60: 1.054_68_E3; "Btu₆₀", "British thermal unit (60 °F)", "British thermal units (60 °F)";
    calorie_it: 4.186_8_E0; "cal (IT)", "calorie (IT)", "calories (IT)";
    calorie: 4.184_E0; "cal", "calorie", "calories";
    calorie_15: 4.185_80_E0; "cal₁₅", "calorie (15 °C)", "calories (15 °C)";
    calorie_20: 4.181_90_E0; "cal₂₀", "calorie (20 °C)", "calories (20 °C)";
    calorie_it_nutrition: 4.186_8_E3; "Cal (IT)", "Calorie (IT)", "Calories (IT)";
    calorie_nutrition: 4.184_E3; "Cal", "Calorie", "Calories";
    erg: 1.0_E-7; "erg", "erg", "ergs";
    foot_poundal: 4.214_011_E-2; "ft · pdl", "foot poundal", "foot poundals";
    foot_pound: 1.355_818_E0; "ft · lbf", "foot pound-force", "foot pounds-force";
    kilocalorie_it: 4.186_8_E3; "kcal (IT)", "kilocalorie (IT)", "kilocalories (IT)";
    kilocalorie: 4.184_E3; "kcal", "kilocalorie", "kilocalories";
    quad: 1.055_056_E18; "10¹⁵ Btu (IT)", "quad", "quads";
    therm_ec: 1.055_06_E8; "thm (EC)", "therm (EC)", "therms (EC)";
    therm_us: 1.054_804_E8; "thm", "therm", "therms";
    ton_tnt: 4.184_E9; "t of TNT", "ton of TNT", "tons of TNT";
    watt_second: 1.0_E0; "W · s", "watt second", "watt seconds";
}

quantity! {
    /// Force (base unit newton, kg · m · s⁻²).
    force: Force = Quantity<m<1, kg<1, s<-2>>>>;
    yottanewton: prefix!(yotta); "YN", "yottanewton", "yottanewtons";
    zettanewton: prefix!(zetta); "ZN", "zettanewton", "zettanewtons";
    exanewton: prefix!(exa); "EN", "exanewton", "exanewtons";
    petanewton: prefix!(peta); "PN", "petanewton", "petanewtons";
    teranewton: prefix!(tera); "TN", "teranewton", "teranewtons";
    giganewton: prefix!(giga); "GN", "giganewton", "giganewtons";
    meganewton: prefix!(mega); "MN", "meganewton", "meganewtons";
    kilonewton: prefix!(kilo); "kN", "kilonewton", "kilonewtons";
    hectonewton: prefix!(hecto); "hN", "hectonewton", "hectonewtons";
    decanewton: prefix!(deca); "daN", "decanewton", "decanewtons";
    newton: prefix!(none); "N", "newton", "newtons";
    decinewton: prefix!(deci); "dN", "decinewton", "decinewtons";
    centinewton: prefix!(centi); "cN", "centinewton", "centinewtons";
    millinewton: prefix!(milli); "mN", "millinewton", "millinewtons";
    micronewton: prefix!(micro); "µN", "micronewton", "micronewtons";
    nanonewton: prefix!(nano); "nN", "nanonewton", "nanonewtons";
    piconewton: prefix!(pico); "pN", "piconewton", "piconewtons";
    femtonewton: prefix!(femto); "fN", "femtonewton", "femtonewtons";
    attonewton: prefix!(atto); "aN", "attonewton", "attonewtons";
    zeptonewton: prefix!(zepto); "zN", "zeptonewton", "zeptonewtons";
    yoctonewton: prefix!(yocto); "yN", "yoctonewton", "yoctonewtons";
    dyne: 1.0_E-5; "dyn", "dyne", "dynes";
    kilogram_force: 9.806_65_E0; "kgf", "kilogram-force", "kilograms-force";
    gram_force: prefix!(none) / prefix!(kilo) * 9.806_65_E0; "gf", "gram-force", "grams-force";
    kip: 4.448_222_E3; "kip", "kip", "kips";
    ounce_force: 2.780_139_E-1; "ozf", "ounce-force", "ounces-force";
    poundal: 1.382_550_E-1; "pdl", "poundal", "poundals";
    pound_force: 4.448_222_E0; "lbf", "pound-force", "pounds-force";
    ton_force: 8.896_443_E3; "2000 lbf", "ton-force", "tons-force";
}

quantity! {
    /// Frequency (base unit hertz, s⁻¹).
    frequency: Frequency = Quantity<s<-1>>;
    yottahertz: prefix!(yotta); "YHz", "yottahertz", "yottahertz";
    zettahertz: prefix!(zetta); "ZHz", "zettahertz", "zettahertz";
    exahertz: prefix!(exa); "EHz", "exahertz", "exahertz";
    petahertz: prefix!(peta); "PHz", "petahertz", "petahertz";
    terahertz: prefix!(tera); "THz", "terahertz", "terahertz";
    gigahertz: prefix!(giga); "GHz", "gigahertz", "gigahertz";
    megahertz: prefix!(mega); "MHz", "megahertz", "megahertz";
    kilohertz: prefix!(kilo); "kHz", "kilohertz", "kilohertz";
    hectohertz: prefix!(hecto); "hHz", "hectohertz", "hectohertz";
    decahertz: prefix!(deca); "daHz", "decahertz", "decahertz";
    hertz: prefix!(none); "Hz", "hertz", "hertz";
    decihertz: prefix!(deci); "dHz", "decihertz", "decihertz";
    centihertz: prefix!(centi); "cHz", "centihertz", "centihertz";
    millihertz: prefix!(milli); "mHz", "millihertz", "millihertz";
    microhertz: prefix!(micro); "µHz", "microhertz", "microhertz";
    nanohertz: prefix!(nano); "nHz", "nanohertz", "nanohertz";
    picohertz: prefix!(pico); "pHz", "picohertz", "picohertz";
    femtohertz: prefix!(femto); "fHz", "femtohertz", "femtohertz";
    attohertz: prefix!(atto); "aHz", "attohertz", "attohertz";
    zeptohertz: prefix!(zepto); "zHz", "zeptohertz", "zeptohertz";
    yoctohertz: prefix!(yocto); "yHz", "yoctohertz", "yoctohertz";
    cycle_per_day: 1.157_407_407_407_407_4_E-5; "1/d", "cycle per day", "cycles per day";
    cycle_per_hour: 2.777_777_777_777_777_E-4; "1/h", "cycle per hour", "cycles per hour";
    cycle_per_minute: 1.666_666_666_666_666_6E-2; "1/min", "cycle per minute", "cycles per minute";
    cycle_per_shake: 1.0_E8; "100 MHz", "cycle per shake", "cycles per shake";
    cycle_per_year: 3.170_979_198_376_458_E-8; "1/a", "cycle per year", "cycles per year";
}

quantity! {
    /// Frequency drift (base unit hertz per second, s⁻²).
    frequency_drift: FrequencyDrift = Quantity<s<-2>>;
    terahertz_per_second: prefix!(tera) / prefix!(none); "THz/s", "terahertz per second", "terahertz per second";
    gigahertz_per_second: prefix!(giga) / prefix!(none); "GHz/s", "gigahertz per second", "gigahertz per second";
    megahertz_per_second: prefix!(mega) / prefix!(none); "MHz/s", "megahertz per second", "megahertz per second";
    kilohertz_per_second: prefix!(kilo) / prefix!(none); "kHz/s", "kilohertz per second", "kilohertz per second";
    hertz_per_second: prefix!(none) / prefix!(none); "Hz/s", "hertz per second", "hertz per second";
}

quantity! {
    /// Standard gravitational parameter μ = GM (base unit cubic meter per second squared, m³ · s⁻²).
    gravitational_parameter: GravitationalParameter = Quantity<m<3, s<-2>>>;
    cubic_meter_per_second_squared: prefix!(none); "m³/s²", "cubic meter per second squared", "cubic meters per second squared";
    cubic_kilometer_per_second_squared: prefix!(kilo) * prefix!(kilo) * prefix!(kilo); "km³/s²", "cubic kilometer per second squared", "cubic kilometers per second squared";
}

quantity! {
    /// Heat capacity (base unit joule per kelvin, kg · m² · s⁻² · K⁻¹).
    heat_capacity: HeatCapacity = Quantity<m<2, kg<1, s<-2, K<-1>>>>>;
    yottagram_square_meter_per_second_squared_kelvin: prefix!(yotta) / prefix!(kilo); "Yg · m²/(s² · K)", "yottagram square meter per second squared kelvin", "yottagram square meters per second squared kelvin";
    zettagram_square_meter_per_second_squared_kelvin: prefix!(zetta) / prefix!(kilo); "Zg · m²/(s² · K)", "zettagram square meter per second squared kelvin", "zettagram square meters per second squared kelvin";
    exagram_square_meter_per_second_squared_kelvin: prefix!(exa) / prefix!(kilo); "Eg · m²/(s² · K)", "exagram square meter per second squared kelvin", "exagram square meters per second squared kelvin";
    petagram_square_meter_per_second_squared_kelvin: prefix!(peta) / prefix!(kilo); "Pg · m²/(s² · K)", "petagram square meter per second squared kelvin", "petagram square meters per second squared kelvin";
    teragram_square_meter_per_second_squared_kelvin: prefix!(tera) / prefix!(kilo); "Tg · m²/(s² · K)", "teragram square meter per second squared kelvin", "teragram square meters per second squared kelvin";
    gigagram_square_meter_per_second_squared_kelvin: prefix!(giga) / prefix!(kilo); "Gg · m²/(s² · K)", "gigagram square meter per second squared kelvin", "gigagram square meters per second squared kelvin";
    megagram_square_meter_per_second_squared_kelvin: prefix!(mega) / prefix!(kilo); "Mg · m²/(s² · K)", "megagram square meter per second squared kelvin", "megagram square meters per second squared kelvin";
    kilogram_square_meter_per_second_squared_kelvin: prefix!(kilo) / prefix!(kilo); "kg · m²/(s² · K)", "kilogram square meter per second squared kelvin", "kilogram square meters per second squared kelvin";
    hectogram_square_meter_per_second_squared_kelvin: prefix!(hecto) / prefix!(kilo); "hg · m²/(s² · K)", "hectogram square meter per second squared kelvin", "hectogram square meters per second squared kelvin";
    decagram_square_meter_per_second_squared_kelvin: prefix!(deca) / prefix!(kilo); "dag · m²/(s² · K)", "decagram square meter per second squared kelvin", "decagram square meters per second squared kelvin";
    gram_square_meter_per_second_squared_kelvin: prefix!(none) / prefix!(kilo); "g · m²/(s² · K)", "gram square meter per second squared kelvin", "gram square meters per second squared kelvin";
    decigram_square_meter_per_second_squared_kelvin: prefix!(deci) / prefix!(kilo); "dg · m²/(s² · K)", "decigram square meter per second squared kelvin", "decigram square meters per second squared kelvin";
    centigram_square_meter_per_second_squared_kelvin: prefix!(centi) / prefix!(kilo); "cg · m²/(s² · K)", "centigram square meter per second squared kelvin", "centigram square meters per second squared kelvin";
    milligram_square_meter_per_second_squared_kelvin: prefix!(milli) / prefix!(kilo); "mg · m²/(s² · K)", "milligram square meter per second squared kelvin", "milligram square meters per second squared kelvin";
    microgram_square_meter_per_second_squared_kelvin: prefix!(micro) / prefix!(kilo); "µg · m²/(s² · K)", "microgram square meter per second squared kelvin", "microgram square meters per second squared kelvin";
    nanogram_square_meter_per_second_squared_kelvin: prefix!(nano) / prefix!(kilo); "ng · m²/(s² · K)", "nanogram square meter per second squared kelvin", "nanogram square meters per second squared kelvin";
    picogram_square_meter_per_second_squared_kelvin: prefix!(pico) / prefix!(kilo); "pg · m²/(s² · K)", "picogram square meter per second squared kelvin", "picogram square meters per second squared kelvin";
    femtogram_square_meter_per_second_squared_kelvin: prefix!(femto) / prefix!(kilo); "fg · m²/(s² · K)", "femtogram square meter per second squared kelvin", "femtogram square meters per second squared kelvin";
    attogram_square_meter_per_second_squared_kelvin: prefix!(atto) / prefix!(kilo); "ag · m²/(s² · K)", "attogram square meter per second squared kelvin", "attogram square meters per second squared kelvin";
    zeptogram_square_meter_per_second_squared_kelvin: prefix!(zepto) / prefix!(kilo); "zg · m²/(s² · K)", "zeptogram square meter per second squared kelvin", "zeptogram square meters per second squared kelvin";
    yoctogram_square_meter_per_second_squared_kelvin: prefix!(yocto) / prefix!(kilo); "yg · m²/(s² · K)", "yoctogram square meter per second squared kelvin", "yoctogram square meters per second squared kelvin";
    yottajoule_per_kelvin: prefix!(yotta); "YJ/K", "yottajoule per kelvin", "yottajoules per kelvin";
    zettajoule_per_kelvin: prefix!(zetta); "ZJ/K", "zettajoule per kelvin", "zettajoules per kelvin";
    exajoule_per_kelvin: prefix!(exa); "EJ/K", "exajoule per kelvin", "exajoules per kelvin";
    petajoule_per_kelvin: prefix!(peta); "PJ/K", "petajoule per kelvin", "petajoules per kelvin";
    terajoule_per_kelvin: prefix!(tera); "TJ/K", "terajoule per kelvin", "terajoules per kelvin";
    gigajoule_per_kelvin: prefix!(giga); "GJ/K", "gigajoule per kelvin", "gigajoules per kelvin";
    megajoule_per_kelvin: prefix!(mega); "MJ/K", "megajoule per kelvin", "megajoules per kelvin";
    kilojoule_per_kelvin: prefix!(kilo); "kJ/K", "kilojoule per kelvin", "kilojoules per kelvin";
    hectojoule_per_kelvin: prefix!(hecto); "hJ/K", "hectojoule per kelvin", "hectojoules per kelvin";
    decajoule_per_kelvin: prefix!(deca); "daJ/K", "decajoule per kelvin", "decajoules per kelvin";
    joule_per_kelvin: prefix!(none); "J/K", "joule per kelvin", "joules per kelvin";
    decijoule_per_kelvin: prefix!(deci); "dJ/K", "decijoule per kelvin", "decijoules per kelvin";
    centijoule_per_kelvin: prefix!(centi); "cJ/K", "centijoule per kelvin", "centijoules per kelvin";
    millijoule_per_kelvin: prefix!(milli); "mJ/K", "millijoule per kelvin", "millijoules per kelvin";
    microjoule_per_kelvin: prefix!(micro); "µJ/K", "microjoule per kelvin", "microjoules per kelvin";
    nanojoule_per_kelvin: prefix!(nano); "nJ/K", "nanojoule per kelvin", "nanojoules per kelvin";
    picojoule_per_kelvin: prefix!(pico); "pJ/K", "picojoule per kelvin", "picojoules per kelvin";
    femtojoule_per_kelvin: prefix!(femto); "fJ/K", "femtojoule per kelvin", "femtojoules per kelvin";
    attojoule_per_kelvin: prefix!(atto); "aJ/K", "attojoule per kelvin", "attojoules per kelvin";
    zeptojoule_per_kelvin: prefix!(zepto); "zJ/K", "zeptojoule per kelvin", "zeptojoules per kelvin";
    yoctojoule_per_kelvin: prefix!(yocto); "yJ/K", "yoctojoule per kelvin", "yoctojoules per kelvin";
    kilojoule_per_degree_celsius: 1.0_E3; "kJ/°C", "kilojoule per degree celsius", "kilojoules per degree celsius";
    joule_per_degree_celsius: 1.0_E0; "J/°C", "joule per degree celsius", "joules per degree celsius";
    millijoule_per_degree_celsius: 1.0_E-3; "mJ/°C", "millijoule per degree celsius", "millijoules per degree celsius";
    btu_per_degree_fahrenheit: 1.897_830_E3; "Btu/°F", "British thermal unit per degree Fahrenheit", "British thermal units per degree Fahrenheit";
    btu_it_per_degree_fahrenheit: 1.899_100_8_E3; "Btu (IT)/°F", "British thermal unit (IT) per degree Fahrenheit", "British thermal units (IT) per degree Fahrenheit";
    boltzmann_constant: 1.380_649_E-23; "k", "Boltzmann constant", "Boltzmann constants";
    calorie_per_kelvin: 4.184_E0; "cal/K", "calorie per kelvin", "calories per kelvin";
}

quantity! {
    /// Heat flux density (base unit watt per square meter, kg · s⁻³).
    heat_flux_density: HeatFluxDensity = Quantity<kg<1, s<-3>>>;
    yottawatt_per_square_meter: prefix!(yotta); "YW/m²", "yottawatt per square meter", "yottawatts per square meter";
    zettawatt_per_square_meter: prefix!(zetta); "ZW/m²", "zettawatt per square meter", "zettawatts per square meter";
    exawatt_per_square_meter: prefix!(exa); "EW/m²", "exawatt per square meter", "exawatts per square meter";
    petawatt_per_square_meter: prefix!(peta); "PW/m²", "petawatt per square meter", "petawatts per square meter";
    terawatt_per_square_meter: prefix!(tera); "TW/m²", "terawatt per square meter", "terawatts per square meter";
    gigawatt_per_square_meter: prefix!(giga); "GW/m²", "gigawatt per square meter", "gigawatts per square meter";
    megawatt_per_square_meter: prefix!(mega); "MW/m²", "megawatt per square meter", "megawatts per square meter";
    kilowatt_per_square_meter: prefix!(kilo); "kW/m²", "kilowatt per square meter", "kilowatts per square meter";
    hectowatt_per_square_meter: prefix!(hecto); "hW/m²", "hectowatt per square meter", "hectowatts per square meter";
    decawatt_per_square_meter: prefix!(deca); "daW/m²", "decawatt per square meter", "decawatts per square meter";
    watt_per_square_meter: prefix!(none); "W/m²", "watt per square meter", "watts per square meter";
    deciwatt_per_square_meter: prefix!(deci); "dW/m²", "deciwatt per square meter", "deciwatts per square meter";
    centiwatt_per_square_meter: prefix!(centi); "cW/m²", "centiwatt per square meter", "centiwatts per square meter";
    milliwatt_per_square_meter: prefix!(milli); "mW/m²", "milliwatt per square meter", "milliwatts per square meter";
    microwatt_per_square_meter: prefix!(micro); "µW/m²", "microwatt per square meter", "microwatts per square meter";
    nanowatt_per_square_meter: prefix!(nano); "nW/m²", "nanowatt per square meter", "nanowatts per square meter";
    picowatt_per_square_meter: prefix!(pico); "pW/m²", "picowatt per square meter", "picowatts per square meter";
    femtowatt_per_square_meter: prefix!(femto); "fW/m²", "femtowatt per square meter", "femtowatts per square meter";
    attowatt_per_square_meter: prefix!(atto); "aW/m²", "attowatt per square meter", "attowatts per square meter";
    zeptowatt_per_square_meter: prefix!(zepto); "zW/m²", "zeptowatt per square meter", "zeptowatts per square meter";
    yoctowatt_per_square_meter: prefix!(yocto); "yW/m²", "yoctowatt per square meter", "yoctowatts per square meter";
    watt_per_square_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi); "W/cm²", "watt per square centimeter", "watts per square centimeter";
    watt_per_square_millimeter: prefix!(none) / prefix!(milli) / prefix!(milli); "W/mm²", "watt per square millimeter", "watts per square millimeter";
}

quantity! {
    /// Heat transfer (base unit watt per square meter kelvin, kg · s⁻³ · K⁻¹).
    heat_transfer: HeatTransfer = Quantity<kg<1, s<-3, K<-1>>>>;
    yottagram_per_second_cubed_kelvin: prefix!(yotta) / prefix!(kilo); "Yg/(s³ · K)", "yottagram per second cubed kelvin", "yottagrams per second cubed kelvin";
    zettagram_per_second_cubed_kelvin: prefix!(zetta) / prefix!(kilo); "Zg/(s³ · K)", "zettagram per second cubed kelvin", "zettagrams per second cubed kelvin";
    exagram_per_second_cubed_kelvin: prefix!(exa) / prefix!(kilo); "Eg/(s³ · K)", "exagram per second cubed kelvin", "exagrams per second cubed kelvin";
    petagram_per_second_cubed_kelvin: prefix!(peta) / prefix!(kilo); "Pg/(s³ · K)", "petagram per second cubed kelvin", "petagrams per second cubed kelvin";
    teragram_per_second_cubed_kelvin: prefix!(tera) / prefix!(kilo); "Tg/(s³ · K)", "teragram per second cubed kelvin", "teragrams per second cubed kelvin";
    gigagram_per_second_cubed_kelvin: prefix!(giga) / prefix!(kilo); "Gg/(s³ · K)", "gigagram per second cubed kelvin", "gigagrams per second cubed kelvin";
    megagram_per_second_cubed_kelvin: prefix!(mega) / prefix!(kilo); "Mg/(s³ · K)", "megagram per second cubed kelvin", "megagrams per second cubed kelvin";
    kilogram_per_second_cubed_kelvin: prefix!(kilo) / prefix!(kilo); "kg/(s³ · K)", "kilogram per second cubed kelvin", "kilograms per second cubed kelvin";
    hectogram_per_second_cubed_kelvin: prefix!(hecto) / prefix!(kilo); "hg/(s³ · K)", "hectogram per second cubed kelvin", "hectograms per second cubed kelvin";
    decagram_per_second_cubed_kelvin: prefix!(deca) / prefix!(kilo); "dag/(s³ · K)", "decagram per second cubed kelvin", "decagrams per second cubed kelvin";
    gram_per_second_cubed_kelvin: prefix!(none) / prefix!(kilo); "g/(s³ · K)", "gram per second cubed kelvin", "grams per second cubed kelvin";
    decigram_per_second_cubed_kelvin: prefix!(deci) / prefix!(kilo); "dg/(s³ · K)", "decigram per second cubed kelvin", "decigrams per second cubed kelvin";
    centigram_per_second_cubed_kelvin: prefix!(centi) / prefix!(kilo); "cg/(s³ · K)", "centigram per second cubed kelvin", "centigrams per second cubed kelvin";
    milligram_per_second_cubed_kelvin: prefix!(milli) / prefix!(kilo); "mg/(s³ · K)", "milligram per second cubed kelvin", "milligrams per second cubed kelvin";
    microgram_per_second_cubed_kelvin: prefix!(micro) / prefix!(kilo); "µg/(s³ · K)", "microgram per second cubed kelvin", "micrograms per second cubed kelvin";
    nanogram_per_second_cubed_kelvin: prefix!(nano) / prefix!(kilo); "ng/(s³ · K)", "nanogram per second cubed kelvin", "nanograms per second cubed kelvin";
    picogram_per_second_cubed_kelvin: prefix!(pico) / prefix!(kilo); "pg/(s³ · K)", "picogram per second cubed kelvin", "picograms per second cubed kelvin";
    femtogram_per_second_cubed_kelvin: prefix!(femto) / prefix!(kilo); "fg/(s³ · K)", "femtogram per second cubed kelvin", "femtograms per second cubed kelvin";
    attogram_per_second_cubed_kelvin: prefix!(atto) / prefix!(kilo); "ag/(s³ · K)", "attogram per second cubed kelvin", "attograms per second cubed kelvin";
    zeptogram_per_second_cubed_kelvin: prefix!(zepto) / prefix!(kilo); "zg/(s³ · K)", "zeptogram per second cubed kelvin", "zeptograms per second cubed kelvin";
    yoctogram_per_second_cubed_kelvin: prefix!(yocto) / prefix!(kilo); "yg/(s³ · K)", "yoctogram per second cubed kelvin", "yoctograms per second cubed kelvin";
    kilogram_per_second_cubed_degree_celsius: prefix!(kilo) / prefix!(kilo); "kg/(s³ · °C)", "kilogram per second cubed degree celsius", "kilograms per second cubed degree celsius";
    yottawatt_per_square_meter_kelvin: prefix!(yotta); "YW/(m² · K)", "yottawatt per square meter kelvin", "yottawatts per square meter kelvin";
    zettawatt_per_square_meter_kelvin: prefix!(zetta); "ZW/(m² · K)", "zettawatt per square meter kelvin", "zettawatts per square meter kelvin";
    exawatt_per_square_meter_kelvin: prefix!(exa); "EW/(m² · K)", "exawatt per square meter kelvin", "exawatts per square meter kelvin";
    petawatt_per_square_meter_kelvin: prefix!(peta); "PW/(m² · K)", "petawatt per square meter kelvin", "petawatts per square meter kelvin";
    terawatt_per_square_meter_kelvin: prefix!(tera); "TW/(m² · K)", "terawatt per square meter kelvin", "terawatts per square meter kelvin";
    gigawatt_per_square_meter_kelvin: prefix!(giga); "GW/(m² · K)", "gigawatt per square meter kelvin", "gigawatts per square meter kelvin";
    megawatt_per_square_meter_kelvin: prefix!(mega); "MW/(m² · K)", "megawatt per square meter kelvin", "megawatts per square meter kelvin";
    kilowatt_per_square_meter_kelvin: prefix!(kilo); "kW/(m² · K)", "kilowatt per square meter kelvin", "kilowatts per square meter kelvin";
    hectowatt_per_square_meter_kelvin: prefix!(hecto); "hW/(m² · K)", "hectowatt per square meter kelvin", "hectowatts per square meter kelvin";
    decawatt_per_square_meter_kelvin: prefix!(deca); "daW/(m² · K)", "decawatt per square meter kelvin", "decawatts per square meter kelvin";
    watt_per_square_meter_kelvin: prefix!(none); "W/(m² · K)", "watt per square meter kelvin", "watts per square meter kelvin";
    deciwatt_per_square_meter_kelvin: prefix!(deci); "dW/(m² · K)", "deciwatt per square meter kelvin", "deciwatts per square meter kelvin";
    centiwatt_per_square_meter_kelvin: prefix!(centi); "cW/(m² · K)", "centiwatt per square meter kelvin", "centiwatts per square meter kelvin";
    milliwatt_per_square_meter_kelvin: prefix!(milli); "mW/(m² · K)", "milliwatt per square meter kelvin", "milliwatts per square meter kelvin";
    microwatt_per_square_meter_kelvin: prefix!(micro); "µW/(m² · K)", "microwatt per square meter kelvin", "microwatts per square meter kelvin";
    nanowatt_per_square_meter_kelvin: prefix!(nano); "nW/(m² · K)", "nanowatt per square meter kelvin", "nanowatts per square meter kelvin";
    picowatt_per_square_meter_kelvin: prefix!(pico); "pW/(m² · K)", "picowatt per square meter kelvin", "picowatts per square meter kelvin";
    femtowatt_per_square_meter_kelvin: prefix!(femto); "fW/(m² · K)", "femtowatt per square meter kelvin", "femtowatts per square meter kelvin";
    attowatt_per_square_meter_kelvin: prefix!(atto); "aW/(m² · K)", "attowatt per square meter kelvin", "attowatts per square meter kelvin";
    zeptowatt_per_square_meter_kelvin: prefix!(zepto); "zW/(m² · K)", "zeptowatt per square meter kelvin", "zeptowatts per square meter kelvin";
    yoctowatt_per_square_meter_kelvin: prefix!(yocto); "yW/(m² · K)", "yoctowatt per square meter kelvin", "yoctowatts per square meter kelvin";
    watt_per_square_kilometer_degree_celsius: prefix!(none) / (prefix!(kilo) * prefix!(kilo)); "W/(km² · °C)", "watt per square kilometer degree celsius", "watts per square kilometer degree celsius";
    watt_per_square_meter_degree_celsius: prefix!(none); "W/(m² · °C)", "watt per square meter degree celsius", "watts per square meter degree celsius";
    watt_per_square_centimeter_degree_celsius: prefix!(none) / (prefix!(centi) * prefix!(centi)); "W/(cm² · °C)", "watt per square centimeter degree celsius", "watts per square centimeter degree celsius";
    watt_per_square_millimeter_degree_celsius: prefix!(none) / (prefix!(milli) * prefix!(milli)); "W/(mm² · °C)", "watt per square millimeter degree celsius", "watts per square millimeter degree celsius";
    joule_per_second_square_meter_kelvin: prefix!(none); "J/(s · m² · K)", "joule per second square meter kelvin", "joules per second square meter kelvin";
    joule_per_second_square_meter_degree_celsius: prefix!(none); "J/(s · m² · °C)", "joule per second square meter degree celsius", "joules per second square meter degree celsius";
    btu_it_per_hour_square_foot_degree_fahrenheit: 5.678_264_134_306_046; "Btu (IT)/(hr · ft² · °F)", "British thermal unit (IT) per hour square foot degree Fahrenheit", "British thermal units (IT) per hour square foot degree Fahrenheit";
    btu_it_per_hour_square_inch_degree_fahrenheit: 8.176_700_353_400_707_E2; "Btu (IT)/(hr · in² · °F)", "British thermal unit (IT) per hour square inch degree Fahrenheit", "British thermal units (IT) per hour square inch degree Fahrenheit";
    btu_it_per_minute_square_foot_degree_fahrenheit: 3.406_958_480_583_627_4_E2; "Btu (IT)/(min · ft² · °F)", "British thermal unit (IT) per minute square foot degree Fahrenheit", "British thermal units (IT) per minute square foot degree Fahrenheit";
    btu_it_per_minute_square_inch_degree_fahrenheit: 4.906_020_212_040_425_E4; "Btu (IT)/(min · in² · °F)", "British thermal unit (IT) per minute square inch degree Fahrenheit", "British thermal units (IT) per minute square inch degree Fahrenheit";
    btu_it_per_second_square_foot_degree_fahrenheit: 2.044_175_088_350_176_5_E4; "Btu (IT)/(s · ft² · °F)", "British thermal unit (IT) per second square foot degree Fahrenheit", "British thermal units (IT) per second square foot degree Fahrenheit";
    btu_it_per_second_square_inch_degree_fahrenheit: 2.943_612_127_224_254_4_E6; "Btu (IT)/(s · in² · °F)", "British thermal unit (IT) per second square inch degree Fahrenheit", "British thermal units (IT) per second square inch degree Fahrenheit";
    btu_per_hour_square_foot_degree_fahrenheit: 5.674_464_473_928_946; "Btu/(hr · ft² · °F)", "British thermal unit per hour square foot degree Fahrenheit", "British thermal units per hour square foot degree Fahrenheit";
    btu_per_hour_square_inch_degree_fahrenheit: 8.171_228_842_457_684_E2; "Btu/(hr · in² · °F)", "British thermal unit per hour square inch degree Fahrenheit", "British thermal units per hour square inch degree Fahrenheit";
    btu_per_minute_square_foot_degree_fahrenheit: 3.404_678_684_357_368_E2; "Btu/(min · ft² · °F)", "British thermal unit per minute square foot degree Fahrenheit", "British thermal units per minute square foot degree Fahrenheit";
    btu_per_minute_square_inch_degree_fahrenheit: 4.902_737_305_474_611_E4; "Btu/(min · in² · °F)", "British thermal unit per minute square inch degree Fahrenheit", "British thermal units per minute square inch degree Fahrenheit";
    btu_per_second_square_foot_degree_fahrenheit: 2.042_807_210_614_421_E4; "Btu/(s · ft² · °F)", "British thermal unit per second square foot degree Fahrenheit", "British thermal units per second square foot degree Fahrenheit";
    btu_per_second_square_inch_degree_fahrenheit: 2.941_642_383_284_766_E6; "Btu/(s · in² · °F)", "British thermal unit per second square inch degree Fahrenheit", "British thermal units per second square inch degree Fahrenheit";
}

quantity! {
    /// Illuminance (base unit lux, cd · sr · m⁻²).
    illuminance: Illuminance = Quantity<m<-2, cd>, IlluminanceKind>;
    yottalux: prefix!(yotta); "Ylx", "yottalux", "yottalux";
    zettalux: prefix!(zetta); "Zlx", "zettalux", "zettalux";
    exalux: prefix!(exa); "Elx", "exalux", "exalux";
    petalux: prefix!(peta); "Plx", "petalux", "petalux";
    teralux: prefix!(tera); "Tlx", "teralux", "teralux";
    gigalux: prefix!(giga); "Glx", "gigalux", "gigalux";
    megalux: prefix!(mega); "Mlx", "megalux", "megalux";
    kilolux: prefix!(kilo); "klx", "kilolux", "kilolux";
    hectolux: prefix!(hecto); "hlx", "hectolux", "hectolux";
    decalux: prefix!(deca); "dalx", "decalux", "decalux";
    lux: prefix!(none); "lx", "lux", "lux";
    decilux: prefix!(deci); "dlx", "decilux", "decilux";
    centilux: prefix!(centi); "clx", "centilux", "centilux";
    millilux: prefix!(milli); "mlx", "millilux", "millilux";
    microlux: prefix!(micro); "µlx", "microlux", "microlux";
    nanolux: prefix!(nano); "nlx", "nanolux", "nanolux";
    picolux: prefix!(pico); "plx", "picolux", "picolux";
    femtolux: prefix!(femto); "flx", "femtolux", "femtolux";
    attolux: prefix!(atto); "alx", "attolux", "attolux";
    zeptolux: prefix!(zepto); "zlx", "zeptolux", "zeptolux";
    yoctolux: prefix!(yocto); "ylx", "yoctolux", "yoctolux";
    phot: 1.0_E4; "ph", "phot", "phot";
    footcandle: 1.076_391_E1; "fc", "footcandle", "footcandles";
}

quantity! {
    /// Inductance (base unit henry, m² · kg · s⁻² · A⁻²).
    inductance: Inductance = Quantity<m<2, kg<1, s<-2, A<-2>>>>>;
    yottahenry: prefix!(yotta); "YH", "yottahenry", "yottahenries";
    zettahenry: prefix!(zetta); "ZH", "zettahenry", "zettahenries";
    exahenry: prefix!(exa); "EH", "exahenry", "exahenries";
    petahenry: prefix!(peta); "PH", "petahenry", "petahenries";
    terahenry: prefix!(tera); "TH", "terahenry", "terahenries";
    gigahenry: prefix!(giga); "GH", "gigahenry", "gigahenries";
    megahenry: prefix!(mega); "MH", "megahenry", "megahenries";
    kilohenry: prefix!(kilo); "kH", "kilohenry", "kilohenries";
    hectohenry: prefix!(hecto); "hH", "hectohenry", "hectohenries";
    decahenry: prefix!(deca); "daH", "decahenry", "decahenries";
    henry: prefix!(none); "H", "henry", "henries";
    decihenry: prefix!(deci); "dH", "decihenry", "decihenries";
    centihenry: prefix!(centi); "cH", "centihenry", "centihenries";
    millihenry: prefix!(milli); "mH", "millihenry", "millihenries";
    microhenry: prefix!(micro); "µH", "microhenry", "microhenries";
    nanohenry: prefix!(nano); "nH", "nanohenry", "nanohenries";
    picohenry: prefix!(pico); "pH", "picohenry", "picohenries";
    femtohenry: prefix!(femto); "fH", "femtohenry", "femtohenries";
    attohenry: prefix!(atto); "aH", "attohenry", "attohenries";
    zeptohenry: prefix!(zepto); "zH", "zeptohenry", "zeptohenries";
    yoctohenry: prefix!(yocto); "yH", "yoctohenry", "yoctohenries";
    abhenry: 1.0_E-9; "abH", "abhenry", "abhenries";
    stathenry: 8.987_552_917_115_481_E11; "statH", "stathenry", "stathenries";
}

quantity! {
    /// Information (dimensionless quantity).
    information: Information = Quantity<(), InformationKind>;
    yobibit: prefix!(yobi) / 8.0; "Yib", "yobibit", "yobibits";
    yottabit: prefix!(yotta) / 8.0; "Yb", "yottabit", "yottabits";
    zebibit: prefix!(zebi) / 8.0; "Zib", "zebibit", "zebibits";
    zettabit: prefix!(zetta) / 8.0; "Zb", "zettabit", "zettabits";
    exbibit: prefix!(exbi) / 8.0; "Eib", "exbibit", "exbibits";
    exabit: prefix!(exa) / 8.0; "Eb", "exabit", "exabits";
    pebibit: prefix!(pebi) / 8.0; "Pib", "pebibit", "pebibits";
    petabit: prefix!(peta) / 8.0; "Pb", "petabit", "petabits";
    tebibit: prefix!(tebi) / 8.0; "Tib", "tebibit", "tebibits";
    terabit: prefix!(tera) / 8.0; "Tb", "terabit", "terabits";
    gibibit: prefix!(gibi) / 8.0; "Gib", "gibibit", "gibibits";
    gigabit: prefix!(giga) / 8.0; "Gb", "gigabit", "gigabits";
    mebibit: prefix!(mebi) / 8.0; "Mib", "mebibit", "mebibits";
    megabit: prefix!(mega) / 8.0; "Mb", "megabit", "megabits";
    kibibit: prefix!(kibi) / 8.0; "Kib", "kibibit", "kibibits";
    kilobit: prefix!(kilo) / 8.0; "kb", "kilobit", "kilobits";
    bit: prefix!(none) / 8.0; "b", "bit", "bits";
    yobibyte: prefix!(yobi); "YiB", "yobibyte", "yobibytes";
    yottabyte: prefix!(yotta); "YB", "yottabyte", "yottabytes";
    zebibyte: prefix!(zebi); "ZiB", "zebibyte", "zebibytes";
    zettabyte: prefix!(zetta); "ZB", "zettabyte", "zettabytes";
    exbibyte: prefix!(exbi); "EiB", "exbibyte", "exbibytes";
    exabyte: prefix!(exa); "EB", "exabyte", "exabytes";
    pebibyte: prefix!(pebi); "PiB", "pebibyte", "pebibytes";
    petabyte: prefix!(peta); "PB", "petabyte", "petabytes";
    tebibyte: prefix!(tebi); "TiB", "tebibyte", "tebibytes";
    terabyte: prefix!(tera); "TB", "terabyte", "terabytes";
    gibibyte: prefix!(gibi); "GiB", "gibibyte", "gibibytes";
    gigabyte: prefix!(giga); "GB", "gigabyte", "gigabytes";
    mebibyte: prefix!(mebi); "MiB", "mebibyte", "mebibytes";
    megabyte: prefix!(mega); "MB", "megabyte", "megabytes";
    kibibyte: prefix!(kibi); "KiB", "kibibyte", "kibibytes";
    kilobyte: prefix!(kilo); "kB", "kilobyte", "kilobytes";
    byte: prefix!(none); "B", "byte", "bytes";
    octet: prefix!(none); "o", "octet", "octets";
    nibble: prefix!(none) / 2.0; "nibble", "nibble", "nibbles";
    crumb: prefix!(none) / 4.0; "crumb", "crumb", "crumbs";
    shannon: prefix!(none) / 8.0; "Sh", "shannon", "shannons";
    natural_unit_of_information: 1.442_695_040_888_963_E0 * prefix!(none) / 8.0; "nat", "natural unit of information", "natural units of information";
    trit: 1.584_962_500_721_156_E0 * prefix!(none) / 8.0; "trit", "trit", "trits";
    hartley: 3.321_928_094_887_363_E0 * prefix!(none) / 8.0; "Hart", "hartley", "hartleys";
    deciban: 3.321_928_094_887_363_E0 * prefix!(deci) / 8.0; "deciban", "deciban", "decibans";
}

quantity! {
    /// Information rate (base unit byte per second, s⁻¹).
    information_rate: InformationRate = Quantity<s<-1>, InformationKind>;
    yobibit_per_second: prefix!(yobi) * prefix!(none) / 8.0; "Yib/s", "yobibit per second", "yobibits per second";
    yottabit_per_second: prefix!(yotta) * prefix!(none) / 8.0; "Yb/s", "yottabit per second", "yottabits per second";
    zebibit_per_second: prefix!(zebi) * prefix!(none) / 8.0; "Zib/s", "zebibit per second", "zebibits per second";
    zettabit_per_second: prefix!(zetta) * prefix!(none) / 8.0; "Zb/s", "zettabit per second", "zettabits per second";
    exbibit_per_second: prefix!(exbi) * prefix!(none) / 8.0; "Eib/s", "exbibit per second", "exbibits per second";
    exabit_per_second: prefix!(exa) * prefix!(none) / 8.0; "Eb/s", "exabit per second", "exabits per second";
    pebibit_per_second: prefix!(pebi) * prefix!(none) / 8.0; "Pib/s", "pebibit per second", "pebibits per second";
    petabit_per_second: prefix!(peta) * prefix!(none) / 8.0; "Pb/s", "petabit per second", "petabits per second";
    tebibit_per_second: prefix!(tebi) * prefix!(none) / 8.0; "Tib/s", "tebibit per second", "tebibits per second";
    terabit_per_second: prefix!(tera) * prefix!(none) / 8.0; "Tb/s", "terabit per second", "terabits per second";
    gibibit_per_second: prefix!(gibi) * prefix!(none) / 8.0; "Gib/s", "gibibit per second", "gibibits per second";
    gigabit_per_second: prefix!(giga) * prefix!(none) / 8.0; "Gb/s", "gigabit per second", "gigabits per second";
    mebibit_per_second: prefix!(mebi) * prefix!(none) / 8.0; "Mib/s", "mebibit per second", "mebibits per second";
    megabit_per_second: prefix!(mega) * prefix!(none) / 8.0; "Mb/s", "megabit per second", "megabits per second";
    kibibit_per_second: prefix!(kibi) * prefix!(none) / 8.0; "Kib/s", "kibibit per second", "kibibits per second";
    kilobit_per_second: prefix!(kilo) * prefix!(none) / 8.0; "kb/s", "kilobit per second", "kilobits per second";
    bit_per_second: prefix!(none) / 8.0; "b/s", "bit per second", "bits per second";
    yobibyte_per_second: prefix!(yobi); "YiB/s", "yobibyte per second", "yobibytes per second";
    yottabyte_per_second: prefix!(yotta); "YB/s", "yottabyte per second", "yottabytes per second";
    zebibyte_per_second: prefix!(zebi); "ZiB/s", "zebibyte per second", "zebibytes per second";
    zettabyte_per_second: prefix!(zetta); "ZB/s", "zettabyte per second", "zettabytes per second";
    exbibyte_per_second: prefix!(exbi); "EiB/s", "exbibyte per second", "exbibytes per second";
    exabyte_per_second: prefix!(exa); "EB/s", "exabyte per second", "exabytes per second";
    pebibyte_per_second: prefix!(pebi); "PiB/s", "pebibyte per second", "pebibytes per second";
    petabyte_per_second: prefix!(peta); "PB/s", "petabyte per second", "petabytes per second";
    tebibyte_per_second: prefix!(tebi); "TiB/s", "tebibyte per second", "tebibytes per second";
    terabyte_per_second: prefix!(tera); "TB/s", "terabyte per second", "terabytes per second";
    gibibyte_per_second: prefix!(gibi); "GiB/s", "gibibyte per second", "gibibytes per second";
    gigabyte_per_second: prefix!(giga); "GB/s", "gigabyte per second", "gigabytes per second";
    mebibyte_per_second: prefix!(mebi); "MiB/s", "mebibyte per second", "mebibytes per second";
    megabyte_per_second: prefix!(mega); "MB/s", "megabyte per second", "megabytes per second";
    kibibyte_per_second: prefix!(kibi); "KiB/s", "kibibyte per second", "kibibytes per second";
    kilobyte_per_second: prefix!(kilo); "kB/s", "kilobyte per second", "kilobytes per second";
    byte_per_second: prefix!(none); "B/s", "byte per second", "bytes per second";
    octet_per_second: prefix!(none); "o/s", "octet per second", "octets per second";
}

quantity! {
    /// Inverse velocity (base unit second per meter, s · m⁻¹).
    inverse_velocity: InverseVelocity = Quantity<m<-1, s>>;
    yottasecond_per_meter: prefix!(yotta); "Ys/m", "yottasecond per meter", "yottaseconds per meter";
    zettasecond_per_meter: prefix!(zetta); "Zs/m", "zettasecond per meter", "zettaseconds per meter";
    exasecond_per_meter: prefix!(exa); "Es/m", "exasecond per meter", "exaseconds per meter";
    petasecond_per_meter: prefix!(peta); "Ps/m", "petasecond per meter", "petaseconds per meter";
    terasecond_per_meter: prefix!(tera); "Ts/m", "terasecond per meter", "teraseconds per meter";
    gigasecond_per_meter: prefix!(giga); "Gs/m", "gigasecond per meter", "gigaseconds per meter";
    megasecond_per_meter: prefix!(mega); "Ms/m", "megasecond per meter", "megaseconds per meter";
    kilosecond_per_meter: prefix!(kilo); "ks/m", "kilosecond per meter", "kiloseconds per meter";
    hectosecond_per_meter: prefix!(hecto); "hs/m", "hectosecond per meter", "hectoseconds per meter";
    decasecond_per_meter: prefix!(deca); "das/m", "decasecond per meter", "decaseconds per meter";
    second_per_meter: prefix!(none); "s/m", "second per meter", "seconds per meter";
    decisecond_per_meter: prefix!(deci); "ds/m", "decisecond per meter", "deciseconds per meter";
    centisecond_per_meter: prefix!(centi); "cs/m", "centisecond per meter", "centiseconds per meter";
    millisecond_per_meter: prefix!(milli); "ms/m", "millisecond per meter", "milliseconds per meter";
    microsecond_per_meter: prefix!(micro); "µs/m", "microsecond per meter", "microseconds per meter";
    nanosecond_per_meter: prefix!(nano); "ns/m", "nanosecond per meter", "nanoseconds per meter";
    picosecond_per_meter: prefix!(pico); "ps/m", "picosecond per meter", "picoseconds per meter";
    femtosecond_per_meter: prefix!(femto); "fs/m", "femtosecond per meter", "femtoseconds per meter";
    attosecond_per_meter: prefix!(atto); "as/m", "attosecond per meter", "attoseconds per meter";
    zeptosecond_per_meter: prefix!(zepto); "zs/m", "zeptosecond per meter", "zeptoseconds per meter";
    yoctosecond_per_meter: prefix!(yocto); "ys/m", "yoctosecond per meter", "yoctoseconds per meter";
    hour_per_foot: 1.181_102_362_204_724_3_E4; "h/ft", "hour per foot", "hours per foot";
    minute_per_foot: 1.968_503_937_007_873_8_E2; "min/ft", "minute per foot", "minutes per foot";
    second_per_foot: 3.280_839_895_013_123; "s/ft", "second per foot", "seconds per foot";
    second_per_inch: 3.937_007_874_015_748_E1; "s/in", "second per inch", "seconds per inch";
    minute_per_kilometer: 6_E-2; "min/km", "minute per kilometer", "minutes per kilometer";
    hour_per_kilometer: 3.6; "h/km", "hour per kilometer", "hours per kilometer";
    hour_per_mile: 2.236_936_292_054_402; "h/mi", "hour per mile", "hours per mile";
    minute_per_mile: 3.728_227_153_E-2; "min/mi", "minute per mile", "minutes per mile";
    second_per_mile: 6.213_711_922_373_339_E-4; "s/mi", "second per mile", "seconds per mile";
}

quantity! {
    /// Jerk (base unit meter per second cubed, m · s⁻³).
    jerk: Jerk = Quantity<m<1, s<-3>>>;
    yottameter_per_second_cubed: prefix!(yotta); "Ym/s³", "yottameter per second cubed", "yottameters per second cubed";
    zettameter_per_second_cubed: prefix!(zetta); "Zm/s³", "zettameter per second cubed", "zettameters per second cubed";
    exameter_per_second_cubed: prefix!(exa); "Em/s³", "exameter per second cubed", "exameters per second cubed";
    petameter_per_second_cubed: prefix!(peta); "Pm/s³", "petameter per second cubed", "petameters per second cubed";
    terameter_per_second_cubed: prefix!(tera); "Tm/s³", "terameter per second cubed", "terameters per second cubed";
    gigameter_per_second_cubed: prefix!(giga); "Gm/s³", "gigameter per second cubed", "gigameters per second cubed";
    megameter_per_second_cubed: prefix!(mega); "Mm/s³", "megameter per second cubed", "megameters per second cubed";
    kilometer_per_second_cubed: prefix!(kilo); "km/s³", "kilometer per second cubed", "kilometers per second cubed";
    hectometer_per_second_cubed: prefix!(hecto); "hm/s³", "hectometer per second cubed", "hectometers per second cubed";
    decameter_per_second_cubed: prefix!(deca); "dam/s³", "decameter per second cubed", "decameters per second cubed";
    meter_per_second_cubed: prefix!(none); "m/s³", "meter per second cubed", "meters per second cubed";
    decimeter_per_second_cubed: prefix!(deci); "dm/s³", "decimeter per second cubed", "decimeters per second cubed";
    centimeter_per_second_cubed: prefix!(centi); "cm/s³", "centimeter per second cubed", "centimeters per second cubed";
    millimeter_per_second_cubed: prefix!(milli); "mm/s³", "millimeter per second cubed", "millimeters per second cubed";
    micrometer_per_second_cubed: prefix!(micro); "µm/s³", "micrometer per second cubed", "micrometers per second cubed";
    nanometer_per_second_cubed: prefix!(nano); "nm/s³", "nanometer per second cubed", "nanometers per second cubed";
    picometer_per_second_cubed: prefix!(pico); "pm/s³", "picometer per second cubed", "picometers per second cubed";
    femtometer_per_second_cubed: prefix!(femto); "fm/s³", "femtometer per second cubed", "femtometers per second cubed";
    attometer_per_second_cubed: prefix!(atto); "am/s³", "attometer per second cubed", "attometers per second cubed";
    zeptometer_per_second_cubed: prefix!(zepto); "zm/s³", "zeptometer per second cubed", "zeptometers per second cubed";
    yoctometer_per_second_cubed: prefix!(yocto); "ym/s³", "yoctometer per second cubed", "yoctometers per second cubed";
    foot_per_second_cubed: 3.048_E-1; "ft/s³", "foot per second cubed", "feet per second cubed";
    inch_per_second_cubed: 2.54_E-2; "in/s³", "inch per second cubed", "inches per second cubed";
    kilometer_per_minute_cubed: 4.629_629_629_629_629_E-3; "km/min³", "kilometer per minute cubed", "kilometers per minute cubed";
}

quantity! {
    /// Kinematic viscosity (base unit square meter per second, m² · s⁻¹).
    kinematic_viscosity: KinematicViscosity = Quantity<m<2, s<-1>>, KinematicViscosityKind>;
    square_meter_per_second: prefix!(none); "m²/s", "square meter per second", "square meters per second";
    square_centimeter_per_second: prefix!(centi) * prefix!(centi); "cm²/s", "square centimeter per second", "square centimeters per second";
    square_millimeter_per_second: prefix!(milli) * prefix!(milli); "mm²/s", "square millimeter per second", "square millimeters per second";
    square_micrometer_per_second: prefix!(micro) * prefix!(micro); "µm²/s", "square micrometer per second", "square micrometers per second";
    square_nanometer_per_second: prefix!(nano) * prefix!(nano); "nm²/s", "square nanometer per second", "square nanometers per second";
    kilostokes: prefix!(kilo) * prefix!(centi) * prefix!(centi); "kSt", "kilostokes", "kilostokes";
    stokes: prefix!(centi) * prefix!(centi); "St", "stokes", "stokes";
    decistokes: prefix!(deci) * prefix!(centi) * prefix!(centi); "dSt", "decistokes", "decistokes";
    centistokes: prefix!(centi) * prefix!(centi) * prefix!(centi); "cSt", "centistokes", "centistokes";
    millistokes: prefix!(milli) * prefix!(centi) * prefix!(centi); "mSt", "millistokes", "millistokes";
    microstokes: prefix!(micro) * prefix!(centi) * prefix!(centi); "µSt", "microstokes", "microstokes";
    nanostokes: prefix!(nano) * prefix!(centi) * prefix!(centi); "nSt", "nanostokes", "nanostokes";
}

quantity! {
    /// Length (base unit meter, m).
    length: Length = Quantity<m>;
    yottameter: prefix!(yotta); "Ym", "yottameter", "yottameters";
    zettameter: prefix!(zetta); "Zm", "zettameter", "zettameters";
    exameter: prefix!(exa); "Em", "exameter", "exameters";
    petameter: prefix!(peta); "Pm", "petameter", "petameters";
    terameter: prefix!(tera); "Tm", "terameter", "terameters";
    gigameter: prefix!(giga); "Gm", "gigameter", "gigameters";
    megameter: prefix!(mega); "Mm", "megameter", "megameters";
    kilometer: prefix!(kilo); "km", "kilometer", "kilometers";
    hectometer: prefix!(hecto); "hm", "hectometer", "hectometers";
    decameter: prefix!(deca); "dam", "decameter", "decameters";
    meter: prefix!(none); "m", "meter", "meters";
    decimeter: prefix!(deci); "dm", "decimeter", "decimeters";
    centimeter: prefix!(centi); "cm", "centimeter", "centimeters";
    millimeter: prefix!(milli); "mm", "millimeter", "millimeters";
    micrometer: prefix!(micro); "µm", "micrometer", "micrometers";
    nanometer: prefix!(nano); "nm", "nanometer", "nanometers";
    picometer: prefix!(pico); "pm", "picometer", "picometers";
    femtometer: prefix!(femto); "fm", "femtometer", "femtometers";
    attometer: prefix!(atto); "am", "attometer", "attometers";
    zeptometer: prefix!(zepto); "zm", "zeptometer", "zeptometers";
    yoctometer: prefix!(yocto); "ym", "yoctometer", "yoctometers";
    angstrom: 1.0_E-10; "Å", "ångström", "ångströms";
    bohr_radius: 5.291_772_109_03_E-11; "a₀", "bohr radius", "bohr radiuses";
    atomic_unit_of_length: 5.291_772_109_03_E-11; "a.u. of length", "atomic unit of length", "atomic units of length";
    astronomical_unit: 1.495_978_707_E11; "ua", "astronomical unit", "astronomical units";
    chain: 2.011_684_E1; "ch", "chain", "chains";
    data_mile: 1.828_8_E3; "DM", "data mile", "data miles";
    fathom: 1.828_804_E0; "fathom", "fathom", "fathoms";
    fermi: 1.0_E-15; "fermi", "fermi", "fermis";
    foot: 3.048_E-1; "ft", "foot", "feet";
    foot_survey: 3.048_006_E-1; "ft (U.S. survey)", "foot (U.S. survey)", "feet (U.S. survey)";
    inch: 2.54_E-2; "in", "inch", "inches";
    light_year: 9.460_73_E15; "l. y.", "light year", "light years";
    microinch: 2.54_E-8; "μin", "microinch", "microinches";
    micron: 1.0_E-6; "μ", "micron", "microns";
    mil: 2.54_E-5; "0.001 in", "mil", "mils";
    mile: 1.609_344_E3; "mi", "mile", "miles";
    mile_survey: 1.609_347_E3; "mi (U.S. survey)", "mile (U.S. survey)", "miles (U.S. survey)";
    nautical_mile: 1.852_E3; "M", "nautical mile", "nautical miles";
    parsec: 3.085_678_E16; "pc", "parsec", "parsecs";
    pica_computer: 4.233_333_333_333_333_E-3; "1/6 in (computer)", "pica (computer)", "picas (computer)";
    pica_printers: 4.217_518_E-3; "1/6 in", "pica (printer's)", "picas (printer's)";
    point_computer: 3.527_778_E-4; "1/72 in (computer)", "point (computer)", "points (computer)";
    point_printers: 3.514_598_E-4; "1/72 in", "point (printer's)", "points (printer's)";
    rod: 5.029_21_E0; "rd", "rod", "rods";
    yard: 9.144_E-1; "yd", "yard", "yards";
    leuga: 2.22_E3; "leuga", "leuga", "leugae";
    mille_passus: 1.48_E3; "mille passus", "mille passus", "mille passa";
    stadium: 1.85_E2; "stadium", "stadium", "stadia";
    actus: 3.552_E1; "actus", "actus", "acta";
    decempeda: 2.96_E0; "decempeda", "decempeda", "decempedae";
    passus: 1.48_E0; "passus", "passus", "passa";
    gradus: 7.4_E-1; "gradus", "gradus", "gradus";
    cubitum: 4.44_E-1; "cubitum", "cubitum", "cubita";
    palmipes: 3.7_E-1; "palmipes", "palmipes", "palmipedes";
    pes: 2.96_E-1; "pes", "pes", "pedes";
    palmus_maior: 2.22_E-1; "palmus maior", "palmus maior", "palmas maior";
    palmus: 7.4_E-2; "palmus", "palmus", "palmas";
    uncia: 2.466_666_666_666_666_3_E-2; "uncia", "uncia", "unciae";
    digitus: 1.85_E-2; "digitus", "digitus", "digiti";
}

quantity! {
    /// Linear density of states (base unit 1 / meter joule, kg⁻¹ · m⁻³ · s²).
    linear_density_of_states: LinearDensityOfStates = Quantity<m<-3, kg<-1, s<2>>>, ConstituentConcentrationKind>;
    state_per_meter_joule: prefix!(none); "1/(m · J)", "state per meter joule", "states per meter joule";
    state_per_centimeter_joule: prefix!(none) / prefix!(centi); "1/(cm · J)", "state per centimeter joule", "states per centimeter joule";
    state_per_centimeter_electronvolt: prefix!(none) / prefix!(centi) / 1.602_176_634_E-19; "1/(cm · eV)", "state per centimeter electronvolt", "states per centimeter electronvolt";
}

quantity! {
    /// Linear mass density (base unit kilogram per meter, m⁻¹ · kg).
    linear_mass_density: LinearMassDensity = Quantity<m<-1, kg>>;
    kilogram_per_meter: prefix!(none); "kg/m", "kilogram per meter", "kilograms per meter";
    gram_per_kilometer: prefix!(milli) / prefix!(kilo); "g/km", "gram per kilometer", "grams per kilometer";
    gram_per_centimeter: prefix!(milli) / prefix!(centi); "g/cm", "gram per centimeter", "grams per centimeter";
    ounce_per_foot: 2.834_952_E-2 / 3.048_E-1; "oz/ft", "ounce per foot", "ounces per foot";
    ounce_per_inch: 2.834_952_E-2 / 2.54_E-2; "oz/in", "ounce per inch", "ounces per inch";
    pound_per_yard: 4.535_924_E-1 / 9.144_E-1; "lb/yd", "pound per yard", "pounds per yard";
    pound_per_foot: 4.535_924_E-1 / 3.048_E-1; "lb/ft", "pound per foot", "pounds per foot";
    pound_per_inch: 4.535_924_E-1 / 2.54_E-2; "lb/in", "pound per inch", "pounds per inch";
}

quantity! {
    /// Linear number density (base unit 1 per meter, m⁻¹).
    linear_number_density: LinearNumberDensity = Quantity<m<-1>, ConstituentConcentrationKind>;
    per_kilometer: prefix!(none) / prefix!(kilo); "km⁻¹", "per kilometer", "per kilometer";
    per_meter: prefix!(none); "m⁻¹", "per meter", "per meter";
    per_decimeter: prefix!(none) / prefix!(deci); "dm⁻¹", "per decimeter", "per decimeter";
    per_centimeter: prefix!(none) / prefix!(centi); "cm⁻¹", "per centimeter", "per centimeter";
    per_millimeter: prefix!(none) / prefix!(milli); "mm⁻¹", "per millimeter", "per millimeter";
    per_foot: prefix!(none) / 3.048_E-1; "ft⁻¹", "per foot", "per foot";
    per_foot_survey: prefix!(none) / 3.048_006_E-1; "ft⁻¹ (U.S. survey)", "per foot (U.S. survey)", "per foot (U.S. survey)";
    per_inch: prefix!(none) / 2.54_E-2; "in⁻¹", "per inch", "per inch";
    per_mile: prefix!(none) / 1.609_344_E3; "mi⁻¹", "per mile", "per mile";
    per_mile_survey: prefix!(none) / 1.609_347_E3; "mi⁻¹ (U.S. survey)", "per mile (U.S. survey)", "per mile (U.S. survey)";
    per_nautical_mile: prefix!(none) / 1.852_E3; "M⁻¹", "per nautical mile", "per nautical mile";
    per_yard: prefix!(none) / 9.144_E-1; "yd⁻¹", "per yard", "per yard";
}

quantity! {
    /// Linear number rate (base unit 1 per meter second, m⁻¹ · s⁻¹).
    linear_number_rate: LinearNumberRate = Quantity<m<-1, s<-1>>, ConstituentConcentrationKind>;
    per_kilometer_second: prefix!(none) / prefix!(kilo); "km⁻¹ · s⁻¹", "per kilometer second", "per kilometer second";
    per_meter_second: prefix!(none); "m⁻¹ · s⁻¹", "per meter second", "per meter second";
    per_centimeter_second: prefix!(none) / prefix!(centi); "cm⁻¹ · s⁻¹", "per centimeter second", "per centimeter second";
    per_millimeter_second: prefix!(none) / prefix!(milli); "mm⁻¹ · s⁻¹", "per millimeter second", "per millimeter second";
    per_foot_second: prefix!(none) / 3.048_E-1; "ft⁻¹ · s⁻¹", "per foot second", "per foot second";
    per_foot_survey_second: prefix!(none) / 3.048_006_E-1; "ft⁻¹ (U.S. survey) · s⁻¹", "per foot (U.S. survey) second", "per foot (U.S. survey) second";
    per_inch_second: prefix!(none) / 2.54_E-2; "in⁻¹ · s⁻¹", "per inch second", "per inch second";
    per_mile_second: prefix!(none) / 1.609_344_E3; "mi⁻¹ · s⁻¹", "per mile second", "per mile second";
    per_mile_survey_second: prefix!(none) / 1.609_347_E3; "mi⁻¹ (U.S. survey) · s⁻¹", "per mile (U.S. survey) second", "per mile (U.S. survey) second";
    per_yard_second: prefix!(none) / 9.144_E-1; "yd⁻¹ · s⁻¹", "per yard second", "per yard second";
}

quantity! {
    /// Linear power density (base unit watt per meter, m · kg · s⁻³).
    linear_power_density: LinearPowerDensity = Quantity<m<1, kg<1, s<-3>>>>;
    watt_per_meter: prefix!(none); "W/m", "watt per meter", "watts per meter";
    watt_per_centimeter: prefix!(none) / prefix!(centi); "W/cm", "watt per centimeter", "watts per centimeter";
    watt_per_millimeter: prefix!(none) / prefix!(milli); "W/mm", "watt per millimeter", "watts per millimeter";
}

quantity! {
    /// Luminance (base unit candela per square meter, cd · m⁻²).
    luminance: Luminance = Quantity<m<-2, cd>>;
    yottacandela_per_square_meter: prefix!(yotta); "Ycd/m²", "yottacandela per square meter", "yottacandelas per square meter";
    zettacandela_per_square_meter: prefix!(zetta); "Zcd/m²", "zettacandela per square meter", "zettacandelas per square meter";
    exacandela_per_square_meter: prefix!(exa); "Ecd/m²", "exacandela per square meter", "exacandelas per square meter";
    petacandela_per_square_meter: prefix!(peta); "Pcd/m²", "petacandela per square meter", "petacandelas per square meter";
    teracandela_per_square_meter: prefix!(tera); "Tcd/m²", "teracandela per square meter", "teracandelas per square meter";
    gigacandela_per_square_meter: prefix!(giga); "Gcd/m²", "gigacandela per square meter", "gigacandelas per square meter";
    megacandela_per_square_meter: prefix!(mega); "Mcd/m²", "megacandela per square meter", "megacandelas per square meter";
    kilocandela_per_square_meter: prefix!(kilo); "kcd/m²", "kilocandela per square meter", "kilocandelas per square meter";
    hectocandela_per_square_meter: prefix!(hecto); "hcd/m²", "hectocandela per square meter", "hectocandelas per square meter";
    decacandela_per_square_meter: prefix!(deca); "dacd/m²", "decacandela per square meter", "decacandelas per square meter";
    candela_per_square_meter: prefix!(none); "cd/m²", "candela per square meter", "candelas per square meter";
    decicandela_per_square_meter: prefix!(deci); "dcd/m²", "decicandela per square meter", "decicandelas per square meter";
    centicandela_per_square_meter: prefix!(centi); "ccd/m²", "centicandela per square meter", "centicandelas per square meter";
    millicandela_per_square_meter: prefix!(milli); "mcd/m²", "millicandela per square meter", "millicandelas per square meter";
    microcandela_per_square_meter: prefix!(micro); "µcd/m²", "microcandela per square meter", "microcandelas per square meter";
    nanocandela_per_square_meter: prefix!(nano); "ncd/m²", "nanocandela per square meter", "nanocandelas per square meter";
    picocandela_per_square_meter: prefix!(pico); "pcd/m²", "picocandela per square meter", "picocandelas per square meter";
    femtocandela_per_square_meter: prefix!(femto); "fcd/m²", "femtocandela per square meter", "femtocandelas per square meter";
    attocandela_per_square_meter: prefix!(atto); "acd/m²", "attocandela per square meter", "attocandelas per square meter";
    zeptocandela_per_square_meter: prefix!(zepto); "zcd/m²", "zeptocandela per square meter", "zeptocandelas per square meter";
    yoctocandela_per_square_meter: prefix!(yocto); "ycd/m²", "yoctocandela per square meter", "yoctocandelas per square meter";
    candela_per_square_picometer: prefix!(yotta); "cd/pm²", "candela per square picometer", "candelas per square picometer";
    candela_per_square_nanometer: prefix!(exa); "cd/nm²", "candela per square nanometer", "candelas per square nanometer";
    candela_per_square_micrometer: prefix!(tera); "cd/µm²", "candela per square micrometer", "candelas per square micrometer";
    candela_per_square_millimeter: prefix!(mega); "cd/mm²", "candela per square millimeter", "candelas per square millimeter";
    candela_per_square_centimeter: 1.0_E4; "cd/cm²", "candela per square centimeter", "candelas per square centimeter";
    candela_per_square_kilometer: prefix!(micro); "cd/km²", "candela per square kilometer", "candelas per square kilometer";
    candela_per_square_megameter: prefix!(pico); "cd/Mm²", "candela per square megameter", "candelas per square megameter";
    candela_per_square_gigameter: prefix!(atto); "cd/Gm²", "candela per square gigameter", "candelas per square gigameter";
    candela_per_square_terameter: prefix!(yocto); "cd/Tm²", "candela per square terameter", "candelas per square terameter";
    candela_per_square_inch: 1.550_003_100_006_200_2_E3; "cd/in²", "candela per square inch", "candelas per square inch";
    candela_per_square_foot: 1.076_391_041_670_972_2_E1; "cd/ft²", "candela per square foot", "candelas per square foot";
    footlambert: 3.426_259_099_635_390_5_E0; "fl", "footlambert", "footlamberts";
    lambert: 3.183_098_861_837_906_7_E3; "la", "lambert", "lamberts";
    stilb: 1.0_E4; "sb", "stilb", "stilbs";
}

quantity! {
    /// Luminous intensity (base unit candela, cd).
    luminous_intensity: LuminousIntensity = Quantity<cd>;
    yottacandela: prefix!(yotta); "Ycd", "yottacandela", "yottacandelas";
    zettacandela: prefix!(zetta); "Zcd", "zettacandela", "zettacandelas";
    exacandela: prefix!(exa); "Ecd", "exacandela", "exacandelas";
    petacandela: prefix!(peta); "Pcd", "petacandela", "petacandelas";
    teracandela: prefix!(tera); "Tcd", "teracandela", "teracandelas";
    gigacandela: prefix!(giga); "Gcd", "gigacandela", "gigacandelas";
    megacandela: prefix!(mega); "Mcd", "megacandela", "megacandelas";
    kilocandela: prefix!(kilo); "kcd", "kilocandela", "kilocandelas";
    hectocandela: prefix!(hecto); "hcd", "hectocandela", "hectocandelas";
    decacandela: prefix!(deca); "dacd", "decacandela", "decacandelas";
    candela: prefix!(none); "cd", "candela", "candelas";
    decicandela: prefix!(deci); "dcd", "decicandela", "decicandelas";
    centicandela: prefix!(centi); "ccd", "centicandela", "centicandelas";
    millicandela: prefix!(milli); "mcd", "millicandela", "millicandelas";
    microcandela: prefix!(micro); "µcd", "microcandela", "microcandelas";
    nanocandela: prefix!(nano); "ncd", "nanocandela", "nanocandelas";
    picocandela: prefix!(pico); "pcd", "picocandela", "picocandelas";
    femtocandela: prefix!(femto); "fcd", "femtocandela", "femtocandelas";
    attocandela: prefix!(atto); "acd", "attocandela", "attocandelas";
    zeptocandela: prefix!(zepto); "zcd", "zeptocandela", "zeptocandelas";
    yoctocandela: prefix!(yocto); "ycd", "yoctocandela", "yoctocandelas";
}

quantity! {
    /// Magnetic field strength (H field) (base unit ampere per meter, m⁻¹ · A).
    magnetic_field_strength: MagneticFieldStrength = Quantity<m<-1, A>>;
    ampere_per_meter: prefix!(none); "A/m", "ampere per meter", "amperes per meter";
    ampere_per_centimeter: prefix!(none) / prefix!(centi); "A/cm", "ampere per centimeter", "amperes per centimeter";
    ampere_per_millimeter: prefix!(none) / prefix!(milli); "A/mm", "ampere per millimeter", "amperes per millimeter";
    ampere_per_micrometer: prefix!(none) / prefix!(micro); "A/μm", "ampere per micrometer", "amperes per micrometer";
    oersted: 79.577_471_545_947_67; "Oe", "oersted", "oersteds";
}

quantity! {
    /// Magnetic flux (base unit weber, m² · kg · s⁻² · A⁻¹).
    magnetic_flux: MagneticFlux = Quantity<m<2, kg<1, s<-2, A<-1>>>>>;
    yottaweber: prefix!(yotta); "YWb", "yottaweber", "yottawebers";
    zettaweber: prefix!(zetta); "ZWb", "zettaweber", "zettawebers";
    exaweber: prefix!(exa); "EWb", "exaweber", "exawebers";
    petaweber: prefix!(peta); "PWb", "petaweber", "petawebers";
    teraweber: prefix!(tera); "TWb", "teraweber", "terawebers";
    gigaweber: prefix!(giga); "GWb", "gigaweber", "gigawebers";
    megaweber: prefix!(mega); "MWb", "megaweber", "megawebers";
    kiloweber: prefix!(kilo); "kWb", "kiloweber", "kilowebers";
    hectoweber: prefix!(hecto); "hWb", "hectoweber", "hectowebers";
    decaweber: prefix!(deca); "daWb", "decaweber", "decawebers";
    weber: prefix!(none); "Wb", "weber", "webers";
    deciweber: prefix!(deci); "dWb", "deciweber", "deciwebers";
    centiweber: prefix!(centi); "cWb", "centiweber", "centiwebers";
    milliweber: prefix!(milli); "mWb", "milliweber", "milliwebers";
    microweber: prefix!(micro); "µWb", "microweber", "microwebers";
    nanoweber: prefix!(nano); "nWb", "nanoweber", "nanowebers";
    picoweber: prefix!(pico); "pWb", "picoweber", "picowebers";
    femtoweber: prefix!(femto); "fWb", "femtoweber", "femtowebers";
    attoweber: prefix!(atto); "aWb", "attoweber", "attowebers";
    zeptoweber: prefix!(zepto); "zWb", "zeptoweber", "zeptowebers";
    yoctoweber: prefix!(yocto); "yWb", "yoctoweber", "yoctowebers";
    maxwell: 1.0_E-8; "Mx", "maxwell", "maxwells";
}

quantity! {
    /// Magnetic flux density (base unit tesla, kg · s⁻² · A⁻¹).
    magnetic_flux_density: MagneticFluxDensity = Quantity<kg<1, s<-2, A<-1>>>>;
    yottatesla: prefix!(yotta); "YT", "yottatesla", "yottateslas";
    zettatesla: prefix!(zetta); "ZT", "zettatesla", "zettateslas";
    exatesla: prefix!(exa); "ET", "exatesla", "exateslas";
    petatesla: prefix!(peta); "PT", "petatesla", "petateslas";
    teratesla: prefix!(tera); "TT", "teratesla", "terateslas";
    gigatesla: prefix!(giga); "GT", "gigatesla", "gigateslas";
    megatesla: prefix!(mega); "MT", "megatesla", "megateslas";
    kilotesla: prefix!(kilo); "kT", "kilotesla", "kiloteslas";
    hectotesla: prefix!(hecto); "hT", "hectotesla", "hectoteslas";
    decatesla: prefix!(deca); "daT", "decatesla", "decateslas";
    tesla: prefix!(none); "T", "tesla", "teslas";
    decitesla: prefix!(deci); "dT", "decitesla", "deciteslas";
    centitesla: prefix!(centi); "cT", "centitesla", "centiteslas";
    millitesla: prefix!(milli); "mT", "millitesla", "milliteslas";
    microtesla: prefix!(micro); "µT", "microtesla", "microteslas";
    nanotesla: prefix!(nano); "nT", "nanotesla", "nanoteslas";
    picotesla: prefix!(pico); "pT", "picotesla", "picoteslas";
    femtotesla: prefix!(femto); "fT", "femtotesla", "femtoteslas";
    attotesla: prefix!(atto); "aT", "attotesla", "attoteslas";
    zeptotesla: prefix!(zepto); "zT", "zeptotesla", "zeptoteslas";
    yoctotesla: prefix!(yocto); "yT", "yoctotesla", "yoctoteslas";
    gamma: 1.0_E-9; "γ", "gamma", "gammas";
    gauss: 1.0_E-4; "G", "gauss", "gauss";
}

quantity! {
    /// Magnetic moment (base unit ampere square meter A · m²).
    magnetic_moment: MagneticMoment = Quantity<m<2, A>>;
    ampere_square_meter: prefix!(none); "A · m²", "ampere square meter", "ampere square meters";
    joule_per_tesla: prefix!(none); "J/T", "joule per tesla", "joules per tesla";
    newton_meter_per_tesla: prefix!(none); "N · m/T", "newton meter per tesla", "newton meters per tesla";
    ampere_square_centimeter: prefix!(none) * prefix!(centi) * prefix!(centi); "A · cm²", "ampere square centimeter", "ampere square centimeters";
    statampere_square_centimeter: 3.335_641_E-10 * prefix!(centi) * prefix!(centi); "statA · cm²", "statampere square centimeter", "statampere square centimeters";
    erg_per_gauss: 1.0_E-7 / 1.0_E-4; "erg/G", "erg per gauss", "ergs per gauss";
    bohr_magneton: 9.274_010_078_3_E-24; "µ(Bohr)", "Bohr magneton", "Bohr magnetons";
    nuclear_magneton: 5.050_783_746_1_E-27; "μ(Nuclear)", "nuclear magneton", "nuclear magnetons";
    atomic_unit_of_magnetic_dipole_moment: 1.854_802_015_66_E-23; "ħ · e/mₑ", "atomic unit of magnetic dipole moment", " atomic units of magnetic dipole moment";
    deuteron_magnetic_moment: 4.330_735_094_E-27; "μ(deuteron)", "deuteron magnetic moment", "deuteron magnetic moments";
    electron_magnetic_moment: -9.284_764_704_3_E-24; "μₑ", "electron magnetic moment", "electron magnetic moments";
    helion_magnetic_moment: -1.074_617_532_E-26; "μ(helion)", "helion magnetic moment", "helion magnetic moments";
    muon_magnetic_moment: -4.490_448_30_E-26; "μ(muon)", "muon magnetic moment", "muon magnetic moments";
    neutron_magnetic_moment: -9.662_365_1_E-27; "μ(neutron)", "neutron magnetic moment", "neutron magnetic moments";
    proton_magnetic_moment: 1.410_606_797_36_E-26; "μ(proton)", "proton magnetic moment", "proton magnetic moments";
    shielded_helion_magnetic_moment: -1.074_553_090_E-26; "μ’(helion)", "shielded helion magnetic moment", "shielded helion magnetic moments";
    shielded_proton_magnetic_moment: 1.410_570_560_E-26; "μ’(proton)", "shielded proton magnetic moment", "shielded proton magnetic moments";
    triton_magnetic_moment: 1.504_609_520_2_E-26; "μ(triton)", "triton magnetic moment", "triton magnetic moments";
}

quantity! {
    /// Magnetic permeability (base unit henry per meter, m · kg · s⁻² · A⁻²).
    magnetic_permeability: MagneticPermeability = Quantity<m<1, kg<1, s<-2, A<-2>>>>>;
    henry_per_meter: prefix!(none); "H/m", "henry per meter", "henrys per meter";
    vacuum_magnetic_permeability: 1.256_637_062_12_E-6; "µ₀", "vacuum magnetic permeability", "vacuum magnetic permeability";
}

quantity! {
    /// Mass (base unit kilogram, kg).
    mass: Mass = Quantity<kg>;
    yottagram: prefix!(yotta) / prefix!(kilo); "Yg", "yottagram", "yottagrams";
    zettagram: prefix!(zetta) / prefix!(kilo); "Zg", "zettagram", "zettagrams";
    exagram: prefix!(exa) / prefix!(kilo); "Eg", "exagram", "exagrams";
    petagram: prefix!(peta) / prefix!(kilo); "Pg", "petagram", "petagrams";
    teragram: prefix!(tera) / prefix!(kilo); "Tg", "teragram", "teragrams";
    gigagram: prefix!(giga) / prefix!(kilo); "Gg", "gigagram", "gigagrams";
    megagram: prefix!(mega) / prefix!(kilo); "Mg", "megagram", "megagrams";
    kilogram: prefix!(kilo) / prefix!(kilo); "kg", "kilogram", "kilograms";
    hectogram: prefix!(hecto) / prefix!(kilo); "hg", "hectogram", "hectograms";
    decagram: prefix!(deca) / prefix!(kilo); "dag", "decagram", "decagrams";
    gram: prefix!(none) / prefix!(kilo); "g", "gram", "grams";
    decigram: prefix!(deci) / prefix!(kilo); "dg", "decigram", "decigrams";
    centigram: prefix!(centi) / prefix!(kilo); "cg", "centigram", "centigrams";
    milligram: prefix!(milli) / prefix!(kilo); "mg", "milligram", "milligrams";
    microgram: prefix!(micro) / prefix!(kilo); "µg", "microgram", "micrograms";
    nanogram: prefix!(nano) / prefix!(kilo); "ng", "nanogram", "nanograms";
    picogram: prefix!(pico) / prefix!(kilo); "pg", "picogram", "picograms";
    femtogram: prefix!(femto) / prefix!(kilo); "fg", "femtogram", "femtograms";
    attogram: prefix!(atto) / prefix!(kilo); "ag", "attogram", "attograms";
    zeptogram: prefix!(zepto) / prefix!(kilo); "zg", "zeptogram", "zeptograms";
    yoctogram: prefix!(yocto) / prefix!(kilo); "yg", "yoctogram", "yoctograms";
    carat: 2.0_E-4; "ct", "carat", "carats";
    dalton: 1.660_539_066_60_E-27; "Da", "dalton", "daltons";
    grain: 6.479_891_E-5; "gr", "grain", "grains";
    hundredweight_long: 5.080_235_E1; "cwt long", "hundredweight (long)", "hundredweight (long)";
    hundredweight_short: 4.535_924_E1; "cwt short", "hundredweight (short)", "hundredweight (short)";
    ounce: 2.834_952_E-2; "oz", "ounce", "ounces";
    ounce_troy: 3.110_348_E-2; "oz t", "troy ounce", "troy ounces";
    pennyweight: 1.555_174_E-3; "dwt", "pennyweight", "pennyweight";
    pound: 4.535_924_E-1; "lb", "pound", "pounds";
    pound_troy: 3.732_417_E-1; "lb t", "troy pound", "troy pounds";
    slug: 1.459_390_E1; "slug", "slug", "slugs";
    ton_assay: 2.916_667_E-2; "AT", "assay ton", "assay tons";
    ton_long: 1.016_047_E3; "2240 lb", "long ton", "long tons";
    ton_short: 9.071_847_E2; "2000 lb", "short ton", "short tons";
    ton: 1.0_E3; "t", "ton", "tons";
    libra: 3.289_E-1; "libra", "libra", "librae";
    deunx: 3.014_916_666_666_666_6_E-1; "deunx", "deunx", "deunces";
    dextans: 2.740_833_333_333_333_5_E-1; "dextans", "dextans", "dextantes";
    dodrans: 2.466_75_E-1; "dodrans", "dodrans", "dodrantes";
    bes: 2.192_666_666_666_666_7_E-1; "bes", "bes", "bessis";
    septunx: 1.918_583_333_333_333_5_E-1; "septunx", "septunx", "septunces";
    semis: 1.644_5_E-1; "semis", "semis", "semisses";
    quincunx: 1.370_416_666_666_666_7_E-1; "quincunx", "quincunx", "quincunx";
    triens: 1.096_333_333_333_333_3_E-1; "triens", "triens", "trientes";
    quadrans_teruncius: 8.222_5_E-2; "quadrans teruncius", "quadrans teruncius", "quadrantes teruncius";
    sextans: 5.481_666_666_666_67_E-2; "sextans", "sextans", "sextantes";
    sescuncia: 4.111_25_E-2; "sescuncia", "sescuncia", "sescunciae";
    uncia: 2.740_833_333_333_333_7_E-2; "uncia", "uncia", "unciae";
    semuncia: 1.370_416_666_666_67_E-2; "semuncia", "semuncia", "semunciae";
    duella: 9.136_111_111_111_11_E-3; "duella", "duella", "duella";
    sicilicus: 6.852_083_333_333_33_E-3; "sicilicus", "sicilicus", "scilici";
    sextula: 4.568_055_555_555_56_E-3; "sextula", "sextula", "sextulae";
    semisextula: 2.284_027_777_777_78_E-3; "semisextula", "semisextula", "semisextulae";
    scrupulum: 1.142_013_888_888_89_E-3; "scrupulum", "scrupulum", "scrupula";
    obolus: 5.710_069_444_444_44_E-4; "obolus", "obolus", "oboli";
    siliqua: 1.903_356_481_481_48_E-4; "siliqua", "siliqua", "siliquae";
}

quantity! {
    /// Mass concentration (base unit kilogram per cubic meter, kg · m⁻³).
    mass_concentration: MassConcentration = Quantity<m<-3, kg>, ConstituentConcentrationKind>;
    yottagram_per_cubic_meter: prefix!(yotta) / prefix!(kilo); "Yg/m³", "yottagram per cubic meter", "yottagrams per cubic meter";
    zettagram_per_cubic_meter: prefix!(zetta) / prefix!(kilo); "Zg/m³", "zettagram per cubic meter", "zettagrams per cubic meter";
    exagram_per_cubic_meter: prefix!(exa) / prefix!(kilo); "Eg/m³", "exagram per cubic meter", "exagrams per cubic meter";
    petagram_per_cubic_meter: prefix!(peta) / prefix!(kilo); "Pg/m³", "petagram per cubic meter", "petagrams per cubic meter";
    teragram_per_cubic_meter: prefix!(tera) / prefix!(kilo); "Tg/m³", "teragram per cubic meter", "teragrams per cubic meter";
    gigagram_per_cubic_meter: prefix!(giga) / prefix!(kilo); "Gg/m³", "gigagram per cubic meter", "gigagrams per cubic meter";
    megagram_per_cubic_meter: prefix!(mega) / prefix!(kilo); "Mg/m³", "megagram per cubic meter", "megagrams per cubic meter";
    kilogram_per_cubic_meter: prefix!(kilo) / prefix!(kilo); "kg/m³", "kilogram per cubic meter", "kilograms per cubic meter";
    hectogram_per_cubic_meter: prefix!(hecto) / prefix!(kilo); "hg/m³", "hectogram per cubic meter", "hectograms per cubic meter";
    decagram_per_cubic_meter: prefix!(deca) / prefix!(kilo); "dag/m³", "decagram per cubic meter", "decagrams per cubic meter";
    gram_per_cubic_meter: prefix!(none) / prefix!(kilo); "g/m³", "gram per cubic meter", "grams per cubic meter";
    decigram_per_cubic_meter: prefix!(deci) / prefix!(kilo); "dg/m³", "decigram per cubic meter", "decigrams per cubic meter";
    centigram_per_cubic_meter: prefix!(centi) / prefix!(kilo); "cg/m³", "centigram per cubic meter", "centigrams per cubic meter";
    milligram_per_cubic_meter: prefix!(milli) / prefix!(kilo); "mg/m³", "milligram per cubic meter", "milligrams per cubic meter";
    microgram_per_cubic_meter: prefix!(micro) / prefix!(kilo); "µg/m³", "microgram per cubic meter", "micrograms per cubic meter";
    nanogram_per_cubic_meter: prefix!(nano) / prefix!(kilo); "ng/m³", "nanogram per cubic meter", "nanograms per cubic meter";
    picogram_per_cubic_meter: prefix!(pico) / prefix!(kilo); "pg/m³", "picogram per cubic meter", "picograms per cubic meter";
    femtogram_per_cubic_meter: prefix!(femto) / prefix!(kilo); "fg/m³", "femtogram per cubic meter", "femtograms per cubic meter";
    attogram_per_cubic_meter: prefix!(atto) / prefix!(kilo); "ag/m³", "attogram per cubic meter", "attograms per cubic meter";
    zeptogram_per_cubic_meter: prefix!(zepto) / prefix!(kilo); "zg/m³", "zeptogram per cubic meter", "zeptograms per cubic meter";
    yoctogram_per_cubic_meter: prefix!(yocto) / prefix!(kilo); "yg/m³", "yoctogram per cubic meter", "yoctograms per cubic meter";
    kilogram_per_cubic_decimeter: (prefix!(kilo) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "kg/dm³", "kilogram per cubic decimeter", "kilograms per cubic decimeter";
    kilogram_per_liter: (prefix!(kilo) / prefix!(kilo)) / prefix!(milli); "kg/L", "kilogram per liter", "kilograms per liter";
    gram_per_cubic_decimeter: (prefix!(none) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "g/dm³", "gram per cubic decimeter", "grams per cubic decimeter";
    gram_per_liter: (prefix!(none) / prefix!(kilo)) / prefix!(milli); "g/L", "gram per liter", "grams per liter";
    milligram_per_cubic_decimeter: (prefix!(milli) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "mg/dm³", "milligram per cubic decimeter", "milligrams per cubic decimeter";
    milligram_per_liter: (prefix!(milli) / prefix!(kilo)) / prefix!(milli); "mg/L", "milligram per liter", "milligrams per liter";
    microgram_per_cubic_decimeter: (prefix!(micro) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "μg/dm³", "microgram per cubic decimeter", "micrograms per cubic decimeter";
    microgram_per_liter: (prefix!(micro) / prefix!(kilo)) / prefix!(milli); "μg/L", "microgram per liter", "micrograms per liter";
    nanogram_per_cubic_decimeter: (prefix!(nano) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "ng/dm³", "nanogram per cubic decimeter", "nanograms per cubic decimeter";
    nanogram_per_liter: (prefix!(nano) / prefix!(kilo)) / prefix!(milli); "ng/L", "nanogram per liter", "nanograms per liter";
    picogram_per_cubic_decimeter: (prefix!(pico) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "pg/dm³", "picogram per cubic decimeter", "picograms per cubic decimeter";
    picogram_per_liter: (prefix!(pico) / prefix!(kilo)) / prefix!(milli); "pg/L", "picogram per liter", "picograms per liter";
    femtogram_per_cubic_decimeter: (prefix!(femto) / prefix!(kilo)) / prefix!(deci) / prefix!(deci) / prefix!(deci); "fg/dm³", "femtogram per cubic decimeter", "femtograms per cubic decimeter";
    femtogram_per_liter: (prefix!(femto) / prefix!(kilo)) / prefix!(milli); "fg/L", "femtogram per liter", "femtograms per liter";
    kilogram_per_deciliter: (prefix!(kilo) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "kg/dL", "kilogram per deciliter", "kilograms per deciliter";
    gram_per_deciliter: (prefix!(none) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "g/dL", "gram per deciliter", "grams per deciliter";
    milligram_per_deciliter: (prefix!(milli) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "mg/dL", "milligram per deciliter", "milligrams per deciliter";
    microgram_per_deciliter: (prefix!(micro) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "μg/dL", "microgram per deciliter", "micrograms per deciliter";
    nanogram_per_deciliter: (prefix!(nano) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "ng/dL", "nanogram per deciliter", "nanograms per deciliter";
    picogram_per_deciliter: (prefix!(pico) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "pg/dL", "picogram per deciliter", "picograms per deciliter";
    femtogram_per_deciliter: (prefix!(femto) / prefix!(kilo)) / prefix!(deci) / prefix!(milli); "fg/dL", "femtogram per deciliter", "femtograms per deciliter";
    kilogram_per_milliliter: (prefix!(kilo) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "kg/mL", "kilogram per milliliter", "kilograms per milliliter";
    gram_per_milliliter: (prefix!(none) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "g/mL", "gram per milliliter", "grams per milliliter";
    milligram_per_milliliter: (prefix!(milli) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "mg/mL", "milligram per milliliter", "milligrams per milliliter";
    microgram_per_milliliter: (prefix!(micro) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "μg/mL", "microgram per milliliter", "micrograms per milliliter";
    nanogram_per_milliliter: (prefix!(nano) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "ng/mL", "nanogram per milliliter", "nanograms per milliliter";
    picogram_per_milliliter: (prefix!(pico) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "pg/mL", "picogram per milliliter", "picograms per milliliter";
    femtogram_per_milliliter: (prefix!(femto) / prefix!(kilo)) / prefix!(milli) / prefix!(milli); "fg/mL", "femtogram per milliliter", "femtograms per milliliter";
}

quantity! {
    /// Mass density (base unit kilogram per cubic meter, kg · m⁻³).
    mass_density: MassDensity = Quantity<m<-3, kg>>;
    yottagram_per_cubic_meter: prefix!(yotta) / prefix!(kilo); "Yg/m³", "yottagram per cubic meter", "yottagrams per cubic meter";
    zettagram_per_cubic_meter: prefix!(zetta) / prefix!(kilo); "Zg/m³", "zettagram per cubic meter", "zettagrams per cubic meter";
    exagram_per_cubic_meter: prefix!(exa) / prefix!(kilo); "Eg/m³", "exagram per cubic meter", "exagrams per cubic meter";
    petagram_per_cubic_meter: prefix!(peta) / prefix!(kilo); "Pg/m³", "petagram per cubic meter", "petagrams per cubic meter";
    teragram_per_cubic_meter: prefix!(tera) / prefix!(kilo); "Tg/m³", "teragram per cubic meter", "teragrams per cubic meter";
    gigagram_per_cubic_meter: prefix!(giga) / prefix!(kilo); "Gg/m³", "gigagram per cubic meter", "gigagrams per cubic meter";
    megagram_per_cubic_meter: prefix!(mega) / prefix!(kilo); "Mg/m³", "megagram per cubic meter", "megagrams per cubic meter";
    kilogram_per_cubic_meter: prefix!(kilo) / prefix!(kilo); "kg/m³", "kilogram per cubic meter", "kilograms per cubic meter";
    hectogram_per_cubic_meter: prefix!(hecto) / prefix!(kilo); "hg/m³", "hectogram per cubic meter", "hectograms per cubic meter";
    decagram_per_cubic_meter: prefix!(deca) / prefix!(kilo); "dag/m³", "decagram per cubic meter", "decagrams per cubic meter";
    gram_per_cubic_meter: prefix!(none) / prefix!(kilo); "g/m³", "gram per cubic meter", "grams per cubic meter";
    decigram_per_cubic_meter: prefix!(deci) / prefix!(kilo); "dg/m³", "decigram per cubic meter", "decigrams per cubic meter";
    centigram_per_cubic_meter: prefix!(centi) / prefix!(kilo); "cg/m³", "centigram per cubic meter", "centigrams per cubic meter";
    milligram_per_cubic_meter: prefix!(milli) / prefix!(kilo); "mg/m³", "milligram per cubic meter", "milligrams per cubic meter";
    microgram_per_cubic_meter: prefix!(micro) / prefix!(kilo); "µg/m³", "microgram per cubic meter", "micrograms per cubic meter";
    nanogram_per_cubic_meter: prefix!(nano) / prefix!(kilo); "ng/m³", "nanogram per cubic meter", "nanograms per cubic meter";
    picogram_per_cubic_meter: prefix!(pico) / prefix!(kilo); "pg/m³", "picogram per cubic meter", "picograms per cubic meter";
    femtogram_per_cubic_meter: prefix!(femto) / prefix!(kilo); "fg/m³", "femtogram per cubic meter", "femtograms per cubic meter";
    attogram_per_cubic_meter: prefix!(atto) / prefix!(kilo); "ag/m³", "attogram per cubic meter", "attograms per cubic meter";
    zeptogram_per_cubic_meter: prefix!(zepto) / prefix!(kilo); "zg/m³", "zeptogram per cubic meter", "zeptograms per cubic meter";
    yoctogram_per_cubic_meter: prefix!(yocto) / prefix!(kilo); "yg/m³", "yoctogram per cubic meter", "yoctograms per cubic meter";
    carat_per_cubic_meter: 2.0_E-4; "ct/m³", "carat per cubic meter", "carats per cubic meter";
    grain_per_cubic_meter: 6.479_891_E-5; "gr/m³", "grain per cubic meter", "grains per cubic meter";
    hundredweight_long_per_cubic_meter: 5.080_235_E1; "cwt long/m³", "hundredweight (long) per cubic meter", "hundredweight (long) per cubic meter";
    hundredweight_short_per_cubic_meter: 4.535_924_E1; "cwt short/m³", "hundredweight (short) per cubic meter", "hundredweight (short) per cubic meter";
    ounce_per_cubic_meter: 2.834_952_E-2; "oz/m³", "ounce per cubic meter", "ounces per cubic meter";
    ounce_troy_per_cubic_meter: 3.110_348_E-2; "oz t/m³", "troy ounce per cubic meter", "troy ounces per cubic meter";
    pennyweight_per_cubic_meter: 1.555_174_E-3; "dwt/m³", "pennyweight per cubic meter", "pennyweight per cubic meter";
    pound_per_cubic_meter: 4.535_924_E-1; "lb/m³", "pound per cubic meter", "pounds per cubic meter";
    pound_troy_per_cubic_meter: 3.732_417_E-1; "lb t/m³", "troy pound per cubic meter", "troy pounds per cubic meter";
    slug_per_cubic_meter: 1.459_390_E1; "slug/m³", "slug per cubic meter", "slugs per cubic meter";
    ton_assay_per_cubic_meter: 2.916_667_E-2; "AT/m³", "assay ton per cubic meter", "assay tons per cubic meter";
    ton_long_per_cubic_meter: 1.016_047_E3; "2240 lb/m³", "long ton per cubic meter", "long tons per cubic meter";
    ton_short_per_cubic_meter: 9.071_847_E2; "2000 lb/m³", "short ton per cubic meter", "short tons per cubic meter";
    ton_per_cubic_meter: 1.0_E3; "t/m³", "ton per cubic meter", "tons per cubic meter";
    grain_per_gallon: 1.711_806_006_849_452_E-2; "gr/gal", "grain per gallon", "grains per gallon";
    gram_per_cubic_centimeter: 1.0_E3; "g/cm³", "gram per cubic centimeter", "grams per cubic centimeter";
    ounce_per_cubic_inch: 1.729_994_275_971_406_5_E3; "oz/in³", "ounce per cubic inch", "ounces per cubic inch";
    ounce_per_gallon_imperial: 6.236_022_604_039_955_E0; "oz/gal (UK)", "ounce per Imperial gallon", "ounces per Imperial gallon";
    ounce_per_gallon: 7.489_150_454_428_738_E0; "oz/gal", "ounce per gallon", "ounces per gallon";
    pound_per_cubic_foot: 1.601_846_250_553_998_6_E1; "lb/ft³", "pound per cubic foot", "pounds per cubic foot";
    pound_per_cubic_inch: 2.767_991_329_744_322_5_E4; "lb/in³", "pound per cubic inch", "pounds per cubic inch";
    pound_per_cubic_yard: 5.932_764_278_928_825_E-1; "lb/yd³", "pound per cubic yard", "pounds per cubic yard";
    pound_per_gallon_imperial: 9.977_637_926_217_915_E1; "lb/gal (UK)", "pound per Imperial gallon", "pounds per Imperial gallon";
    pound_per_gallon: 1.198_264_284_046_228_E2; "lb/gal", "pound per gallon", "pounds per gallon";
    slug_per_cubic_foot: 5.153_786_526_396_827_E2; "slug/ft³", "slug per cubic foot", "slugs per cubic foot";
    ton_long_per_cubic_yard: 1.328_939_229_870_87_E3; "2240 lb/yd³", "long ton per cubic yard", "long tons per cubic yard";
    ton_short_per_cubic_yard: 1.186_552_724_990_710_2_E3; "2000 lb/yd³", "short ton per cubic yard", "short tons per cubic yard";
    ton_long_per_cubic_foot: 3.588_135_685_996_147_4E4; "2240 lb/ft³", "long ton per cubic foot", "long tons per cubic foot";
    ton_short_per_cubic_foot: 3.203_692_147_961_372_8E4; "2000 lb/ft³", "short ton per cubic foot", "short tons per cubic foot";
}

quantity! {
    ///  Mass flux (base unit kilogram per square meter second, m⁻² · kg ·  s⁻¹).
    mass_flux: MassFlux = Quantity<m<-2, kg<1, s<-1>>>>;
    kilogram_per_square_meter_second: prefix!(none); "kg/(m² · s)", "kilogram per square meter second", "kilograms per square meter second";
    gram_per_square_centimeter_second: prefix!(milli) / prefix!(centi) / prefix!(centi); "g/(cm² · s)", "gram per square centimeter second", "grams per square centimeter second";
}

quantity! {
    /// Mass per energy (base unit kilogram per joule, m⁻² · s²).
    mass_per_energy: MassPerEnergy = Quantity<m<-2, s<2>>>;
    teragram_per_joule: prefix!(tera) / prefix!(kilo); "Tg/J", "teragram per joule", "teragrams per joule";
    gigagram_per_joule: prefix!(giga) / prefix!(kilo); "Gg/J", "gigagram per joule", "gigagrams per joule";
    megagram_per_joule: prefix!(mega) / prefix!(kilo); "Mg/J", "megagram per joule", "megagrams per joule";
    kilogram_per_joule: prefix!(kilo) / prefix!(kilo); "kg/J", "kilogram per joule", "kilograms per joule";
    hectogram_per_joule: prefix!(hecto) / prefix!(kilo); "hg/J", "hectogram per joule", "hectograms per joule";
    decagram_per_joule: prefix!(deca) / prefix!(kilo); "dag/J", "decagram per joule", "decagrams per joule";
    gram_per_joule: prefix!(none) / prefix!(kilo); "g/J", "gram per joule", "grams per joule";
    decigram_per_joule: prefix!(deci) / prefix!(kilo); "dg/J", "decigram per joule", "decigrams per joule";
    centigram_per_joule: prefix!(centi) / prefix!(kilo); "cg/J", "centigram per joule", "centigrams per joule";
    milligram_per_joule: prefix!(milli) / prefix!(kilo); "mg/J", "milligram per joule", "milligrams per joule";
    microgram_per_joule: prefix!(micro) / prefix!(kilo); "µg/J", "microgram per joule", "micrograms per joule";
    pound_per_joule: 4.535_924_E-1; "lb/J", "pound per joule", "pounds per joule";
    pound_per_gigawatt_hour: 4.535_924_E-1 / 3.6_E12; "lb/GWh", "pound per gigawatt hour", "pounds per gigawatt hour";
    pound_per_megawatt_hour: 4.535_924_E-1 / 3.6_E9; "lb/MWh", "pound per megawatt hour", "pounds per megawatt hour";
    pound_per_kilowatt_hour: 4.535_924_E-1 / 3.6_E6; "lb/kWh", "pound per kilowatt hour", "pounds per kilowatt hour";
    pound_per_watt_hour: 4.535_924_E-1 / 3.6_E3; "lb/Wh", "pound per watt hour", "pounds per watt hour";
    kilogram_per_gigawatt_hour: prefix!(none) / 3.6_E12; "kg/GWh", "kilogram per gigawatt hour", "kilograms per gigawatt hour";
    kilogram_per_megawatt_hour: prefix!(none) / 3.6_E9; "kg/MWh", "kilogram per megawatt hour", "kilograms per megawatt hour";
    kilogram_per_kilowatt_hour: prefix!(none) / 3.6_E6; "kg/kWh", "kilogram per kilowatt hour", "kilograms per kilowatt hour";
    kilogram_per_watt_hour: prefix!(none) / 3.6_E3; "kg/Wh", "kilogram per watt hour", "kilograms per watt hour";
    gram_per_gigawatt_hour: 1_E-3 / 3.6_E12; "g/GWh", "gram per gigawatt hour", "grams per gigawatt hour";
    gram_per_megawatt_hour: 1_E-3 / 3.6_E9; "g/MWh", "gram per megawatt hour", "grams per megawatt hour";
    gram_per_kilowatt_hour: 1_E-3 / 3.6_E6; "g/kWh", "gram per kilowatt hour", "grams per kilowatt hour";
    gram_per_watt_hour: 1_E-3 / 3.6_E3; "g/Wh", "gram per watt hour", "grams per watt hour";
}

quantity! {
    /// Mass rate (base unit kilogram per second, kg · s⁻¹).
    mass_rate: MassRate = Quantity<kg<1, s<-1>>>;
    yottagram_per_second: prefix!(yotta) / prefix!(kilo); "Yg/s", "yottagram per second", "yottagrams per second";
    zettagram_per_second: prefix!(zetta) / prefix!(kilo); "Zg/s", "zettagram per second", "zettagrams per second";
    exagram_per_second: prefix!(exa) / prefix!(kilo); "Eg/s", "exagram per second", "exagrams per second";
    petagram_per_second: prefix!(peta) / prefix!(kilo); "Pg/s", "petagram per second", "petagrams per second";
    teragram_per_second: prefix!(tera) / prefix!(kilo); "Tg/s", "teragram per second", "teragrams per second";
    gigagram_per_second: prefix!(giga) / prefix!(kilo); "Gg/s", "gigagram per second", "gigagrams per second";
    megagram_per_second: prefix!(mega) / prefix!(kilo); "Mg/s", "megagram per second", "megagrams per second";
    kilogram_per_second: prefix!(kilo) / prefix!(kilo); "kg/s", "kilogram per second", "kilograms per second";
    hectogram_per_second: prefix!(hecto) / prefix!(kilo); "hg/s", "hectogram per second", "hectograms per second";
    decagram_per_second: prefix!(deca) / prefix!(kilo); "dag/s", "decagram per second", "decagrams per second";
    gram_per_second: prefix!(none) / prefix!(kilo); "g/s", "gram per second", "grams per second";
    decigram_per_second: prefix!(deci) / prefix!(kilo); "dg/s", "decigram per second", "decigrams per second";
    centigram_per_second: prefix!(centi) / prefix!(kilo); "cg/s", "centigram per second", "centigrams per second";
    milligram_per_second: prefix!(milli) / prefix!(kilo); "mg/s", "milligram per second", "milligrams per second";
    microgram_per_second: prefix!(micro) / prefix!(kilo); "µg/s", "microgram per second", "micrograms per second";
    nanogram_per_second: prefix!(nano) / prefix!(kilo); "ng/s", "nanogram per second", "nanograms per second";
    picogram_per_second: prefix!(pico) / prefix!(kilo); "pg/s", "picogram per second", "picograms per second";
    femtogram_per_second: prefix!(femto) / prefix!(kilo); "fg/s", "femtogram per second", "femtograms per second";
    attogram_per_second: prefix!(atto) / prefix!(kilo); "ag/s", "attogram per second", "attograms per second";
    zeptogram_per_second: prefix!(zepto) / prefix!(kilo); "zg/s", "zeptogram per second", "zeptograms per second";
    yoctogram_per_second: prefix!(yocto) / prefix!(kilo); "yg/s", "yoctogram per second", "yoctograms per second";
    kilogram_per_minute: 1.666_666_666_666_666_6_E-2; "kg/min", "kilogram per minute", "kilograms per minute";
    kilogram_per_hour: 2.777_777_777_777_777_7_E-4; "kg/h", "kilogram per hour", "kilograms per hour";
    kilogram_per_day: 1.157_407_407_407_407_4_E-5; "kg/d", "kilogram per day", "kilograms per day";
    gram_per_minute: 1.666_666_666_666_666_6_E-5; "g/min", "gram per minute", "grams per minute";
    gram_per_hour: 2.777_777_777_777_777_7_E-7; "g/h", "gram per hour", "grams per hour";
    gram_per_day: 1.157_407_407_407_407_4_E-8; "g/d", "gram per day", "grams per day";
    carat_per_second: 2.0_E-4; "ct/s", "carat per second", "carats per second";
    grain_per_second: 6.479_891_E-5; "gr/s", "grain per second", "grains per second";
    hundredweight_long_per_second: 5.080_235_E1; "cwt long/s", "hundredweight (long) per second", "hundredweight (long) per second";
    hundredweight_short_per_second: 4.535_924_E1; "cwt short/s", "hundredweight (short) per second", "hundredweight (short) per second";
    ounce_per_second: 2.834_952_E-2; "oz/s", "ounce per second", "ounces per second";
    ounce_troy_per_second: 3.110_348_E-2; "oz t/s", "troy ounce per second", "troy ounces per second";
    pennyweight_per_second: 1.555_174_E-3; "dwt/s", "pennyweight per second", "pennyweight per second";
    pound_per_second: 4.535_924_E-1; "lb/s", "pound per second", "pounds per second";
    pound_per_minute: 7.559_873_333_333_333_E-3; "lb/min", "pound per minute", "pounds per minute";
    pound_per_hour: 1.259_978_888_888_888_8_E-4; "lb/h", "pound per hour", "pounds per hour";
    pound_per_day: 5.249_912_037_037_037_0_E-6; "lb/d", "pound per day", "pounds per day";
    pound_troy_per_second: 3.732_417_E-1; "lb t/s", "troy pound per second", "troy pounds per second";
    slug_per_second: 1.459_390_E1; "slug/s", "slug per second", "slugs per second";
    ton_assay_per_second: 2.916_667_E-2; "AT/s", "assay ton per second", "assay tons per second";
    ton_long_per_second: 1.016_047_E3; "2240 lb/s", "long ton per second", "long tons per second";
    ton_short_per_second: 9.071_847_E2; "2000 lb/s", "short ton per second", "short tons per second";
    ton_short_per_hour: 2.519_957_5_E-1; "2000 lb/h", "short ton per hour", "short tons per hour";
    ton_per_second: 1.0_E3; "t/s", "ton per second", "tons per second";
    ton_per_minute: 1.666_666_666_666_666_6_E1; "t/min", "ton per minute", "tons per minute";
    ton_per_hour: 2.777_777_777_777_778_E-1; "t/h", "ton per hour", "tons per hour";
    ton_per_day: 1.157_407_407_407_407_4_E-2; "t/d", "ton per day", "tons per day";
}

quantity! {
    /// Molality (base unit mole per kilogram, kg⁻¹ · mol).
    molality: Molality = Quantity<kg<-1, mol>, ConstituentConcentrationKind>;
    mole_per_kilogram: prefix!(none); "mol/kg", "mole per kilogram", "moles per kilogram";
}

quantity! {
    /// Molar concentration (base unit mole per cubic meter, mol · m⁻³).
    molar_concentration: MolarConcentration = Quantity<m<-3, mol>, ConstituentConcentrationKind>;
    yottamole_per_cubic_meter: prefix!(yotta); "Ymol/m³", "yottamole per cubic meter", "yottamoles per cubic meter";
    zettamole_per_cubic_meter: prefix!(zetta); "Zmol/m³", "zettamole per cubic meter", "zettamoles per cubic meter";
    examole_per_cubic_meter: prefix!(exa); "Emol/m³", "examole per cubic meter", "examoles per cubic meter";
    petamole_per_cubic_meter: prefix!(peta); "Pmol/m³", "petamole per cubic meter", "petamoles per cubic meter";
    teramole_per_cubic_meter: prefix!(tera); "Tmol/m³", "teramole per cubic meter", "teramoles per cubic meter";
    gigamole_per_cubic_meter: prefix!(giga); "Gmol/m³", "gigamole per cubic meter", "gigamoles per cubic meter";
    megamole_per_cubic_meter: prefix!(mega); "Mmol/m³", "megamole per cubic meter", "megamoles per cubic meter";
    kilomole_per_cubic_meter: prefix!(kilo); "kmol/m³", "kilomole per cubic meter", "kilomoles per cubic meter";
    hectomole_per_cubic_meter: prefix!(hecto); "hmol/m³", "hectomole per cubic meter", "hectomoles per cubic meter";
    decamole_per_cubic_meter: prefix!(deca); "damol/m³", "decamole per cubic meter", "decamoles per cubic meter";
    mole_per_cubic_meter: prefix!(none); "mol/m³", "mole per cubic meter", "moles per cubic meter";
    decimole_per_cubic_meter: prefix!(deci); "dmol/m³", "decimole per cubic meter", "decimoles per cubic meter";
    centimole_per_cubic_meter: prefix!(centi); "cmol/m³", "centimole per cubic meter", "centimoles per cubic meter";
    millimole_per_cubic_meter: prefix!(milli); "mmol/m³", "millimole per cubic meter", "millimoles per cubic meter";
    micromole_per_cubic_meter: prefix!(micro); "µmol/m³", "micromole per cubic meter", "micromoles per cubic meter";
    nanomole_per_cubic_meter: prefix!(nano); "nmol/m³", "nanomole per cubic meter", "nanomoles per cubic meter";
    picomole_per_cubic_meter: prefix!(pico); "pmol/m³", "picomole per cubic meter", "picomoles per cubic meter";
    femtomole_per_cubic_meter: prefix!(femto); "fmol/m³", "femtomole per cubic meter", "femtomoles per cubic meter";
    attomole_per_cubic_meter: prefix!(atto); "amol/m³", "attomole per cubic meter", "attomoles per cubic meter";
    zeptomole_per_cubic_meter: prefix!(zepto); "zmol/m³", "zeptomole per cubic meter", "zeptomoles per cubic meter";
    yoctomole_per_cubic_meter: prefix!(yocto); "ymol/m³", "yoctomole per cubic meter", "yoctomoles per cubic meter";
    kilomole_per_cubic_decimeter: prefix!(kilo) / prefix!(deci) / prefix!(deci) / prefix!(deci); "kmol/dm³", "kilomole per cubic decimeter", "kilomoles per cubic decimeter";
    kilomole_per_liter: prefix!(kilo) / prefix!(milli); "kmol/L", "kilomole per liter", "kilomoles per liter";
    mole_per_cubic_decimeter: prefix!(none) / prefix!(deci) / prefix!(deci) / prefix!(deci); "mol/dm³", "mole per cubic decimeter", "moles per cubic decimeter";
    mole_per_liter: prefix!(none) / prefix!(milli); "mol/L", "mole per liter", "moles per liter";
    millimole_per_cubic_decimeter: prefix!(milli) / prefix!(deci) / prefix!(deci) / prefix!(deci); "mmol/dm³", "millimole per cubic decimeter", "millimoles per cubic decimeter";
    millimole_per_liter: prefix!(milli) / prefix!(milli); "mmol/L", "millimole per liter", "millimoles per liter";
    micromole_per_cubic_decimeter: prefix!(micro) / prefix!(deci) / prefix!(deci) / prefix!(deci); "μmol/dm³", "micromole per cubic decimeter", "micromoles per cubic decimeter";
    micromole_per_liter: prefix!(micro) / prefix!(milli); "μmol/L", "micromole per liter", "micromoles per liter";
    nanomole_per_cubic_decimeter: prefix!(nano) / prefix!(deci) / prefix!(deci) / prefix!(deci); "nmol/dm³", "nanomole per cubic decimeter", "nanomoles per cubic decimeter";
    nanomole_per_liter: prefix!(nano) / prefix!(milli); "nmol/L", "nanomole per liter", "nanomoles per liter";
    picomole_per_cubic_decimeter: prefix!(pico) / prefix!(deci) / prefix!(deci) / prefix!(deci); "pmol/dm³", "picomole per cubic decimeter", "picomoles per cubic decimeter";
    picomole_per_liter: prefix!(pico) / prefix!(milli); "pmol/L", "picomole per liter", "picomoles per liter";
    femtomole_per_cubic_decimeter: prefix!(femto) / prefix!(deci) / prefix!(deci) / prefix!(deci); "fmol/dm³", "femtomole per cubic decimeter", "femtomoles per cubic decimeter";
    femtomole_per_liter: prefix!(femto) / prefix!(milli); "fmol/L", "femtomole per liter", "femtomoles per liter";
    kilomole_per_deciliter: prefix!(kilo) / prefix!(deci) / prefix!(milli); "kmol/dL", "kilomole per deciliter", "kilomoles per deciliter";
    mole_per_deciliter: prefix!(none) / prefix!(deci) / prefix!(milli); "mol/dL", "mole per deciliter", "moles per deciliter";
    millimole_per_deciliter: prefix!(milli) / prefix!(deci) / prefix!(milli); "mmol/dL", "millimole per deciliter", "millimoles per deciliter";
    micromole_per_deciliter: prefix!(micro) / prefix!(deci) / prefix!(milli); "μmol/dL", "micromole per deciliter", "micromoles per deciliter";
    nanomole_per_deciliter: prefix!(nano) / prefix!(deci) / prefix!(milli); "nmol/dL", "nanomole per deciliter", "nanomoles per deciliter";
    picomole_per_deciliter: prefix!(pico) / prefix!(deci) / prefix!(milli); "pmol/dL", "picomole per deciliter", "picomoles per deciliter";
    femtomole_per_deciliter: prefix!(femto) / prefix!(deci) / prefix!(milli); "fmol/dL", "femtomole per deciliter", "femtomoles per deciliter";
    kilomole_per_milliliter: prefix!(kilo) / prefix!(milli) / prefix!(milli); "kmol/mL", "kilomole per milliliter", "kilomoles per milliliter";
    mole_per_milliliter: prefix!(none) / prefix!(milli) / prefix!(milli); "mol/mL", "mole per milliliter", "moles per milliliter";
    millimole_per_milliliter: prefix!(milli) / prefix!(milli) / prefix!(milli); "mmol/mL", "millimole per milliliter", "millimoles per milliliter";
    micromole_per_milliliter: prefix!(micro) / prefix!(milli) / prefix!(milli); "μmol/mL", "micromole per milliliter", "micromoles per milliliter";
    nanomole_per_milliliter: prefix!(nano) / prefix!(milli) / prefix!(milli); "nmol/mL", "nanomole per milliliter", "nanomoles per milliliter";
    picomole_per_milliliter: prefix!(pico) / prefix!(milli) / prefix!(milli); "pmol/mL", "picomole per milliliter", "picomoles per milliliter";
    femtomole_per_milliliter: prefix!(femto) / prefix!(milli) / prefix!(milli); "fmol/mL", "femtomole per milliliter", "femtomoles per milliliter";
    particle_per_cubic_meter: 1.0_E0 / 6.022_140_76_E23; "particle/m³", "particle per cubic meter", "particles per cubic meter";
    particle_per_cubic_decimeter: 1.0_E0 / 6.022_140_76_E23 / prefix!(deci) / prefix!(deci) / prefix!(deci); "particle/dm³", "particle per cubic decimeter", "particles per cubic decimeter";
    particle_per_liter: 1.0_E0 / 6.022_140_76_E23 / prefix!(milli); "particle/L", "particle per liter", "particles per liter";
    particle_per_deciliter: 1.0_E0 / 6.022_140_76_E23 / prefix!(deci) / prefix!(milli); "particle/dL", "particle per deciliter", "particles per deciliter";
    particle_per_milliliter: 1.0_E0 / 6.022_140_76_E23 / prefix!(milli) / prefix!(milli); "particle/mL", "particle per milliliter", "particles per milliliter";
}

quantity! {
    /// Molar energy (base unit joule per mole, kg · m² · s⁻² · mol⁻¹).
    molar_energy: MolarEnergy = Quantity<m<2, kg<1, s<-2, mol<-1>>>>>;
    kilogram_square_meter_per_second_squared_mole: prefix!(kilo) / prefix!(kilo); "kg · m²/(s² · mol)", "kilogram square meter per second squared mole", "kilograms square meter per second squared mole";
    yottajoule_per_mole: prefix!(yotta); "YJ/mol", "yottajoule per mole", "yottajoules per mole";
    zettajoule_per_mole: prefix!(zetta); "ZJ/mol", "zettajoule per mole", "zettajoules per mole";
    exajoule_per_mole: prefix!(exa); "EJ/mol", "exajoule per mole", "exajoules per mole";
    petajoule_per_mole: prefix!(peta); "PJ/mol", "petajoule per mole", "petajoules per mole";
    terajoule_per_mole: prefix!(tera); "TJ/mol", "terajoule per mole", "terajoules per mole";
    gigajoule_per_mole: prefix!(giga); "GJ/mol", "gigajoule per mole", "gigajoules per mole";
    megajoule_per_mole: prefix!(mega); "MJ/mol", "megajoule per mole", "megajoules per mole";
    kilojoule_per_mole: prefix!(kilo); "kJ/mol", "kilojoule per mole", "kilojoules per mole";
    hectojoule_per_mole: prefix!(hecto); "hJ/mol", "hectojoule per mole", "hectojoules per mole";
    decajoule_per_mole: prefix!(deca); "daJ/mol", "decajoule per mole", "decajoules per mole";
    joule_per_mole: prefix!(none); "J/mol", "joule per mole", "joules per mole";
    decijoule_per_mole: prefix!(deci); "dJ/mol", "decijoule per mole", "decijoules per mole";
    centijoule_per_mole: prefix!(centi); "cJ/mol", "centijoule per mole", "centijoules per mole";
    millijoule_per_mole: prefix!(milli); "mJ/mol", "millijoule per mole", "millijoules per mole";
    microjoule_per_mole: prefix!(micro); "µJ/mol", "microjoule per mole", "microjoules per mole";
    nanojoule_per_mole: prefix!(nano); "nJ/mol", "nanojoule per mole", "nanojoules per mole";
    picojoule_per_mole: prefix!(pico); "pJ/mol", "picojoule per mole", "picojoules per mole";
    femtojoule_per_mole: prefix!(femto); "fJ/mol", "femtojoule per mole", "femtojoules per mole";
    attojoule_per_mole: prefix!(atto); "aJ/mol", "attojoule per mole", "attojoules per mole";
    zeptojoule_per_mole: prefix!(zepto); "zJ/mol", "zeptojoule per mole", "zeptojoules per mole";
    yoctojoule_per_mole: prefix!(yocto); "yJ/mol", "yoctojoule per mole", "yoctojoules per mole";
    petawatt_hour_per_mole: 3.6_E18; "PW · h/mol", "petawatt hour per mole", "petawatt hours per mole";
    terawatt_hour_per_mole: 3.6_E15; "TW · h/mol", "terawatt hour per mole", "terawatt hours per mole";
    gigawatt_hour_per_mole: 3.6_E12; "GW · h/mol", "gigawatt hour per mole", "gigawatt hours per mole";
    megawatt_hour_per_mole: 3.6_E9; "MW · h/mol", "megawatt hour per mole", "megawatt hours per mole";
    kilowatt_hour_per_mole: 3.6_E6; "kW · h/mol", "kilowatt hour per mole", "kilowatt hours per mole";
    hectowatt_hour_per_mole: 3.6_E5; "hW · h/mol", "hectowatt hour per mole", "hectowatt hours per mole";
    decawatt_hour_per_mole: 3.6_E4; "daW · h/mol", "decawatt hour per mole", "decawatt hours per mole";
    watt_hour_per_mole: 3.6_E3; "W · h/mol", "watt hour per mole", "watt hours per mole";
    milliwatt_hour_per_mole: 3.6_E0; "mW · h/mol", "milliwatt hour per mole", "milliwatt hours per mole";
    microwatt_hour_per_mole: 3.6_E-3; "µW · h/mol", "microwatt hour per mole", "microwatt hours per mole";
    btu_it_per_mole: 1.055_056_E3; "Btu (IT)/mol", "British thermal unit (IT) per mole", "British thermal units (IT) per mole";
    btu_per_mole: 1.054_350_E3; "Btu/mol", "British thermal unit per mole", "British thermal units per mole";
    btu_39_per_mole: 1.059_67_E3; "Btu₃₉/mol", "British thermal unit (39 °F) per mole", "British thermal units (39 °F) per mole";
    btu_59_per_mole: 1.054_80_E3; "Btu₅₉/mol", "British thermal unit (59 °F) per mole", "British thermal units (59 °F) per mole";
    btu_60_per_mole: 1.054_68_E3; "Btu₆₀/mol", "British thermal unit (60 °F) per mole", "British thermal units (60 °F) per mole";
    calorie_it_per_mole: 4.186_8_E0; "cal (IT)/mol", "calorie (IT) per mole", "calories (IT) per mole";
    calorie_per_mole: 4.184_E0; "cal/mol", "calorie per mole", "calories per mole";
    calorie_15_per_mole: 4.185_80_E0; "cal₁₅/mol", "calorie (15 °C) per mole", "calories (15 °C) per mole";
    calorie_20_per_mole: 4.181_90_E0; "cal₂₀/mol", "calorie (20 °C) per mole", "calories (20 °C) per mole";
    calorie_it_nutrition_per_mole: 4.186_8_E3; "Cal (IT)/mol", "Calorie (IT) per mole", "Calories (IT) per mole";
    calorie_nutrition_per_mole: 4.184_E3; "Cal/mol", "Calorie per mole", "Calories per mole";
    electronvolt_per_mole: 1.602_176_634_E-19; "eV/mol", "electronvolt per mole", "electronvolts per mole";
    erg_per_mole: 1.0_E-7; "erg/mol", "erg per mole", "ergs per mole";
    foot_poundal_per_mole: 4.214_011_E-2; "ft · pdl/mol", "foot poundal per mole", "foot poundals per mole";
    foot_pound_force_per_mole: 1.355_818_E0; "ft · lbf/mol", "foot pound-force per mole", "foot pounds-force per mole";
    kilocalorie_it_per_mole: 4.186_8_E3; "kcal (IT)/mol", "kilocalorie (IT) per mole", "kilocalories (IT) per mole";
    kilocalorie_per_mole: 4.184_E3; "kcal/mol", "kilocalorie per mole", "kilocalories per mole";
    quad_per_mole: 1.055_056_E18; "10¹⁵ Btu (IT)/mol", "quad per mole", "quads per mole";
    therm_ec_per_mole: 1.055_06_E8; "thm (EC)/mol", "therm (EC) per mole", "therms (EC) per mole";
    therm_us_per_mole: 1.054_804_E8; "thm/mol", "therm per mole", "therms per mole";
    ton_tnt_per_mole: 4.184_E9; "t of TNT/mol", "ton of TNT per mole", "tons of TNT per mole";
    watt_second_per_mole: 1.0_E0; "W · s/mol", "watt second per mole", "watt seconds per mole";
    joule_per_particle: 6.022_140_76_E23; "J/particle", "joule per particle", "joules per particle";
    electronvolt_per_particle: 1.602_176_634_E-19 * 6.022_140_76_E23; "eV/particle", "electronvolt per particle", "electronvolts per particle";
}

quantity! {
    /// Molar flux (base unit mole per square meter second, m⁻² · s⁻¹ · mol).
    molar_flux: MolarFlux = Quantity<m<-2, s<-1, mol>>>;
    mole_per_square_meter_second: prefix!(none); "mol/(m² · s)", "mole per square meter second", "moles per square meter second";
}

quantity! {
    /// Molar heat capacity (base unit joule per kelvin mole, m² · kg · s⁻² · K⁻¹ · mol⁻¹).
    molar_heat_capacity: MolarHeatCapacity = Quantity<m<2, kg<1, s<-2, K<-1, mol<-1>>>>>>;
    yottajoule_per_kelvin_mole: prefix!(yotta); "YJ/(K · mol)", "yottajoule per kelvin mole", "yottajoules per kelvin mole";
    zettajoule_per_kelvin_mole: prefix!(zetta); "ZJ/(K · mol)", "zettajoule per kelvin mole", "zettajoules per kelvin mole";
    exajoule_per_kelvin_mole: prefix!(exa); "EJ/(K · mol)", "exajoule per kelvin mole", "exajoules per kelvin mole";
    petajoule_per_kelvin_mole: prefix!(peta); "PJ/(K · mol)", "petajoule per kelvin mole", "petajoules per kelvin mole";
    terajoule_per_kelvin_mole: prefix!(tera); "TJ/(K · mol)", "terajoule per kelvin mole", "terajoules per kelvin mole";
    gigajoule_per_kelvin_mole: prefix!(giga); "GJ/(K · mol)", "gigajoule per kelvin mole", "gigajoules per kelvin mole";
    megajoule_per_kelvin_mole: prefix!(mega); "MJ/(K · mol)", "megajoule per kelvin mole", "megajoules per kelvin mole";
    kilojoule_per_kelvin_mole: prefix!(kilo); "kJ/(K · mol)", "kilojoule per kelvin mole", "kilojoules per kelvin mole";
    hectojoule_per_kelvin_mole: prefix!(hecto); "hJ/(K · mol)", "hectojoule per kelvin mole", "hectojoules per kelvin mole";
    decajoule_per_kelvin_mole: prefix!(deca); "daJ/(K · mol)", "decajoule per kelvin mole", "decajoules per kelvin mole";
    joule_per_kelvin_mole: prefix!(none); "J/(K · mol)", "joule per kelvin mole", "joules per kelvin mole";
    decijoule_per_kelvin_mole: prefix!(deci); "dJ/(K · mol)", "decijoule per kelvin mole", "decijoules per kelvin mole";
    centijoule_per_kelvin_mole: prefix!(centi); "cJ/(K · mol)", "centijoule per kelvin mole", "centijoules per kelvin mole";
    millijoule_per_kelvin_mole: prefix!(milli); "mJ/(K · mol)", "millijoule per kelvin mole", "millijoules per kelvin mole";
    microjoule_per_kelvin_mole: prefix!(micro); "µJ/(K · mol)", "microjoule per kelvin mole", "microjoules per kelvin mole";
    nanojoule_per_kelvin_mole: prefix!(nano); "nJ/(K · mol)", "nanojoule per kelvin mole", "nanojoules per kelvin mole";
    picojoule_per_kelvin_mole: prefix!(pico); "pJ/(K · mol)", "picojoule per kelvin mole", "picojoules per kelvin mole";
    femtojoule_per_kelvin_mole: prefix!(femto); "fJ/(K · mol)", "femtojoule per kelvin mole", "femtojoules per kelvin mole";
    attojoule_per_kelvin_mole: prefix!(atto); "aJ/(K · mol)", "attojoule per kelvin mole", "attojoules per kelvin mole";
    zeptojoule_per_kelvin_mole: prefix!(zepto); "zJ/(K · mol)", "zeptojoule per kelvin mole", "zeptojoules per kelvin mole";
    yoctojoule_per_kelvin_mole: prefix!(yocto); "yJ/(K · mol)", "yoctojoule per kelvin mole", "yoctojoules per kelvin mole";
    btu_it_per_kelvin_mole: 1.055_056_E3; "Btu (IT)/(K · mol)", "British thermal unit (IT) per kelvin mole", "British thermal units (IT) per kelvin mole";
    btu_per_kelvin_mole: 1.054_350_E3; "Btu/(K · mol)", "British thermal unit per kelvin mole", "British thermal units per kelvin mole";
    btu_39_per_kelvin_mole: 1.059_67_E3; "Btu₃₉/(K · mol)", "British thermal unit (39 °F) per kelvin mole", "British thermal units (39 °F) per kelvin mole";
    btu_59_per_kelvin_mole: 1.054_80_E3; "Btu₅₉/(K · mol)", "British thermal unit (59 °F) per kelvin mole", "British thermal units (59 °F) per kelvin mole";
    btu_60_per_kelvin_mole: 1.054_68_E3; "Btu₆₀/(K · mol)", "British thermal unit (60 °F) per kelvin mole", "British thermal units (60 °F) per kelvin mole";
    calorie_it_per_kelvin_mole: 4.186_8_E0; "cal (IT)/(K · mol)", "calorie (IT) per kelvin mole", "calories (IT) per kelvin mole";
    calorie_per_kelvin_mole: 4.184_E0; "cal/(K · mol)", "calorie per kelvin mole", "calories per kelvin mole";
    calorie_15_per_kelvin_mole: 4.185_80_E0; "cal₁₅/(K · mol)", "calorie (15 °C) per kelvin mole", "calories (15 °C) per kelvin mole";
    calorie_20_per_kelvin_mole: 4.181_90_E0; "cal₂₀/(K · mol)", "calorie (20 °C) per kelvin mole", "calories (20 °C) per kelvin mole";
    calorie_it_nutrition_per_kelvin_mole: 4.186_8_E3; "Cal (IT)/(K · mol)", "Calorie (IT) per kelvin mole", "Calories (IT) per kelvin mole";
    calorie_nutrition_per_kelvin_mole: 4.184_E3; "Cal/(K · mol)", "Calorie per kelvin mole", "Calories per kelvin mole";
    kilocalorie_it_per_kelvin_mole: 4.186_8_E3; "kcal (IT)/(K · mol)", "kilocalorie (IT) per kelvin mole", "kilocalories (IT) per kelvin mole";
    kilocalorie_per_kelvin_mole: 4.184_E3; "kcal/(K · mol)", "kilocalorie per kelvin mole", "kilocalories per kelvin mole";
    joule_per_kelvin_particle: 6.022_140_76_E23; "J/(K · particle)", "joule per kelvin particle", "joules per kelvin particle";
    electronvolt_per_kelvin_particle: 6.022_140_76_E23 * 1.602_176_634_E-19; "eV/(K · particle)", "electronvolt per kelvin particle", "electronvolts per kelvin particle";
    molar_gas_constant: 8.314_462_618_E0; "R", "molar gas constant", "molar gas constants";
}

quantity! {
    /// Molar mass (base unit kilogram per mole, kg · mol⁻¹).
    molar_mass: MolarMass = Quantity<kg<1, mol<-1>>>;
    yottagram_per_mole: prefix!(yotta) / prefix!(kilo); "Yg/mol", "yottagram per mole", "yottagrams per mole";
    zettagram_per_mole: prefix!(zetta) / prefix!(kilo); "Zg/mol", "zettagram per mole", "zettagrams per mole";
    exagram_per_mole: prefix!(exa) / prefix!(kilo); "Eg/mol", "exagram per mole", "exagrams per mole";
    petagram_per_mole: prefix!(peta) / prefix!(kilo); "Pg/mol", "petagram per mole", "petagrams per mole";
    teragram_per_mole: prefix!(tera) / prefix!(kilo); "Tg/mol", "teragram per mole", "teragrams per mole";
    gigagram_per_mole: prefix!(giga) / prefix!(kilo); "Gg/mol", "gigagram per mole", "gigagrams per mole";
    megagram_per_mole: prefix!(mega) / prefix!(kilo); "Mg/mol", "megagram per mole", "megagrams per mole";
    kilogram_per_mole: prefix!(kilo) / prefix!(kilo); "kg/mol", "kilogram per mole", "kilograms per mole";
    hectogram_per_mole: prefix!(hecto) / prefix!(kilo); "hg/mol", "hectogram per mole", "hectograms per mole";
    decagram_per_mole: prefix!(deca) / prefix!(kilo); "dag/mol", "decagram per mole", "decagrams per mole";
    gram_per_mole: prefix!(none) / prefix!(kilo); "g/mol", "gram per mole", "grams per mole";
    decigram_per_mole: prefix!(deci) / prefix!(kilo); "dg/mol", "decigram per mole", "decigrams per mole";
    centigram_per_mole: prefix!(centi) / prefix!(kilo); "cg/mol", "centigram per mole", "centigrams per mole";
    milligram_per_mole: prefix!(milli) / prefix!(kilo); "mg/mol", "milligram per mole", "milligrams per mole";
    microgram_per_mole: prefix!(micro) / prefix!(kilo); "µg/mol", "microgram per mole", "micrograms per mole";
    nanogram_per_mole: prefix!(nano) / prefix!(kilo); "ng/mol", "nanogram per mole", "nanograms per mole";
    picogram_per_mole: prefix!(pico) / prefix!(kilo); "pg/mol", "picogram per mole", "picograms per mole";
    femtogram_per_mole: prefix!(femto) / prefix!(kilo); "fg/mol", "femtogram per mole", "femtograms per mole";
    attogram_per_mole: prefix!(atto) / prefix!(kilo); "ag/mol", "attogram per mole", "attograms per mole";
    zeptogram_per_mole: prefix!(zepto) / prefix!(kilo); "zg/mol", "zeptogram per mole", "zeptograms per mole";
    yoctogram_per_mole: prefix!(yocto) / prefix!(kilo); "yg/mol", "yoctogram per mole", "yoctograms per mole";
}

quantity! {
    /// Molar radioactivity (base unit becquerel per mole, s⁻¹ · mol⁻¹).
    molar_radioactivity: MolarRadioactivity = Quantity<s<-1, mol<-1>>, ConstituentConcentrationKind>;
    becquerel_per_mole: prefix!(none); "Bq/mol", "becquerel per mole", "becquerels per mole";
    curie_per_mole: 3.7_E10; "Ci/mol", "curie per mole", "curies per mole";
    disintegrations_per_minute_per_mole: 1.0 / 6.0_E1; "dpm/mol", "disintegration per minute per mole", "disintegrations per minute per mole";
}

quantity! {
    /// Molar volume (base unit cubic meter per mole, m³ · mol⁻¹).
    molar_volume: MolarVolume = Quantity<m<3, mol<-1>>>;
    cubic_meter_per_mole: prefix!(none); "m³/mol", "cubic meter per mole", "cubic meters per mole";
    cubic_decimeter_per_mole: prefix!(deci) * prefix!(deci) * prefix!(deci); "dm³/mol", "cubic decimeter per mole", "cubic decimeters per mole";
    cubic_centimeter_per_mole: prefix!(centi) * prefix!(centi) * prefix!(centi); "cm³/mol", "cubic centimeter per mole", "cubic centimeters per mole";
    cubic_meter_per_particle: 6.022_140_76_E23; "m³/particle", "cubic meter per particle", "cubic meters per particle";
    cubic_micrometer_per_particle: prefix!(micro) * prefix!(micro) * prefix!(micro) * 6.022_140_76_E23; "µm³/particle", "cubic micrometer per particle", "cubic micrometers per particle";
    cubic_nanometer_per_particle: prefix!(nano) * prefix!(nano) * prefix!(nano) * 6.022_140_76_E23; "nm³/particle", "cubic nanometer per particle", "cubic nanometers per particle";
}

quantity! {
    /// Moment of inertia (base unit kilogram square meter, kg · m² ).
    moment_of_inertia: MomentOfInertia = Quantity<m<2, kg>>;
    kilogram_square_meter: prefix!(none); "kg · m²", "kilogram square meter", "kilogram square meters";
    dalton_square_angstrom: 1.660_539_066_60_E-27 * 1_E-20; "Da · Å²", "dalton square ångström", "dalton square ångströms";
}

quantity! {
    /// Momentum (base unit kilogram meter per second, kg · m · s⁻¹).
    momentum: Momentum = Quantity<m<1, kg<1, s<-1>>>>;
    yottagram_meter_per_second: prefix!(yotta) / prefix!(kilo); "Yg · m/s", "yottagram meter per second", "yottagram meters per second";
    zettagram_meter_per_second: prefix!(zetta) / prefix!(kilo); "Zg · m/s", "zettagram meter per second", "zettagram meters per second";
    exagram_meter_per_second: prefix!(exa) / prefix!(kilo); "Eg · m/s", "exagram meter per second", "exagram meters per second";
    petagram_meter_per_second: prefix!(peta) / prefix!(kilo); "Pg · m/s", "petagram meter per second", "petagram meters per second";
    teragram_meter_per_second: prefix!(tera) / prefix!(kilo); "Tg · m/s", "teragram meter per second", "teragram meters per second";
    gigagram_meter_per_second: prefix!(giga) / prefix!(kilo); "Gg · m/s", "gigagram meter per second", "gigagram meters per second";
    megagram_meter_per_second: prefix!(mega) / prefix!(kilo); "Mg · m/s", "megagram meter per second", "megagram meters per second";
    kilogram_meter_per_second: prefix!(kilo) / prefix!(kilo); "kg · m/s", "kilogram meter per second", "kilogram meters per second";
    hectogram_meter_per_second: prefix!(hecto) / prefix!(kilo); "hg · m/s", "hectogram meter per second", "hectogram meters per second";
    decagram_meter_per_second: prefix!(deca) / prefix!(kilo); "dag · m/s", "decagram meter per second", "decagram meters per second";
    gram_meter_per_second: prefix!(none) / prefix!(kilo); "g · m/s", "gram meter per second", "gram meters per second";
    decigram_meter_per_second: prefix!(deci) / prefix!(kilo); "dg · m/s", "decigram meter per second", "decigram meters per second";
    centigram_meter_per_second: prefix!(centi) / prefix!(kilo); "cg · m/s", "centigram meter per second", "centigram meters per second";
    milligram_meter_per_second: prefix!(milli) / prefix!(kilo); "mg · m/s", "milligram meter per second", "milligram meters per second";
    microgram_meter_per_second: prefix!(micro) / prefix!(kilo); "µg · m/s", "microgram meter per second", "microgram meters per second";
    nanogram_meter_per_second: prefix!(nano) / prefix!(kilo); "ng · m/s", "nanogram meter per second", "nanogram meters per second";
    picogram_meter_per_second: prefix!(pico) / prefix!(kilo); "pg · m/s", "picogram meter per second", "picogram meters per second";
    femtogram_meter_per_second: prefix!(femto) / prefix!(kilo); "fg · m/s", "femtogram meter per second", "femtogram meters per second";
    attogram_meter_per_second: prefix!(atto) / prefix!(kilo); "ag · m/s", "attogram meter per second", "attogram meters per second";
    zeptogram_meter_per_second: prefix!(zepto) / prefix!(kilo); "zg · m/s", "zeptogram meter per second", "zeptogram meters per second";
    yoctogram_meter_per_second: prefix!(yocto) / prefix!(kilo); "yg · m/s", "yoctogram meter per second", "yoctogram meters per second";
    kilogram_yottameter_per_second: prefix!(yotta); "kg · Ym/s", "kilogram yottameter per second", "kilogram yottameters per second";
    kilogram_zettameter_per_second: prefix!(zetta); "kg · Zm/s", "kilogram zettameter per second", "kilogram zettameters per second";
    kilogram_exameter_per_second: prefix!(exa); "kg · Em/s", "kilogram exameter per second", "kilogram exameters per second";
    kilogram_petameter_per_second: prefix!(peta); "kg · Pm/s", "kilogram petameter per second", "kilogram petameters per second";
    kilogram_terameter_per_second: prefix!(tera); "kg · Tm/s", "kilogram terameter per second", "kilogram terameters per second";
    kilogram_gigameter_per_second: prefix!(giga); "kg · Gm/s", "kilogram gigameter per second", "kilogram gigameters per second";
    kilogram_megameter_per_second: prefix!(mega); "kg · Mm/s", "kilogram megameter per second", "kilogram megameters per second";
    kilogram_kilometer_per_second: prefix!(kilo); "kg · km/s", "kilogram kilometer per second", "kilogram kilometers per second";
    kilogram_hectometer_per_second: prefix!(hecto); "kg · hm/s", "kilogram hectometer per second", "kilogram hectometers per second";
    kilogram_decameter_per_second: prefix!(deca); "kg · dam/s", "kilogram decameter per second", "kilogram decameters per second";
    kilogram_decimeter_per_second: prefix!(deci); "kg · dm/s", "kilogram decimeter per second", "kilogram decimeters per second";
    kilogram_centimeter_per_second: prefix!(centi); "kg · cm/s", "kilogram centimeter per second", "kilogram centimeters per second";
    kilogram_millimeter_per_second: prefix!(milli); "kg · mm/s", "kilogram millimeter per second", "kilogram millimeters per second";
    kilogram_micrometer_per_second: prefix!(micro); "kg · µm/s", "kilogram micrometer per second", "kilogram micrometers per second";
    kilogram_nanometer_per_second: prefix!(nano); "kg · nm/s", "kilogram nanometer per second", "kilogram nanometers per second";
    kilogram_picometer_per_second: prefix!(pico); "kg · pm/s", "kilogram picometer per second", "kilogram picometers per second";
    kilogram_femtometer_per_second: prefix!(femto); "kg · fm/s", "kilogram femtometer per second", "kilogram femtometers per second";
    kilogram_attometer_per_second: prefix!(atto); "kg · am/s", "kilogram attometer per second", "kilogram attometers per second";
    kilogram_zeptometer_per_second: prefix!(zepto); "kg · zm/s", "kilogram zeptometer per second", "kilogram zeptometers per second";
    kilogram_yoctometer_per_second: prefix!(yocto); "kg · ym/s", "kilogram yoctometer per second", "kilogram yoctometers per second";
    ton_meter_per_second: prefix!(mega) / prefix!(kilo); "t · m/s", "ton meter per second", "ton meters per second";
    kilogram_meter_per_minute: 1.666_666_666_666_666_6_E-2; "kg · m/min", "kilogram meter per minute", "kilogram meters per minute";
    kilogram_meter_per_hour: 2.777_777_777_777_777_7_E-4; "kg · m/h", "kilogram meter per hour", "kilogram meters per hour";
    kilogram_meter_per_day: 1.157_407_407_407_407_4_E-5; "kg · m/d", "kilogram meter per day", "kilogram meters per day";
    slug_foot_per_second: 4.448_220_72_E0; "slug · ft/s", "slug foot per second", "slug feet per second";
    slug_inch_per_second: 3.706_850_6_E-1; "slug · in/s", "slug inch per second", "slug inches per second";
    pound_foot_per_second: 1.382_549_635_2_E-1; "lb · ft/s", "pound foot per second", "pound feet per second";
    pound_inch_per_second: 1.152_124_696_E-2; "lb · in/s", "pound inch per second", "pound inches per second";
}

quantity! {
    /// Power (base unit watt, m² · kg · s⁻³).
    power: Power = Quantity<m<2, kg<1, s<-3>>>>;
    yottawatt: prefix!(yotta); "YW", "yottawatt", "yottawatts";
    zettawatt: prefix!(zetta); "ZW", "zettawatt", "zettawatts";
    exawatt: prefix!(exa); "EW", "exawatt", "exawatts";
    petawatt: prefix!(peta); "PW", "petawatt", "petawatts";
    terawatt: prefix!(tera); "TW", "terawatt", "terawatts";
    gigawatt: prefix!(giga); "GW", "gigawatt", "gigawatts";
    megawatt: prefix!(mega); "MW", "megawatt", "megawatts";
    kilowatt: prefix!(kilo); "kW", "kilowatt", "kilowatts";
    hectowatt: prefix!(hecto); "hW", "hectowatt", "hectowatts";
    decawatt: prefix!(deca); "daW", "decawatt", "decawatts";
    watt: prefix!(none); "W", "watt", "watts";
    deciwatt: prefix!(deci); "dW", "deciwatt", "deciwatts";
    centiwatt: prefix!(centi); "cW", "centiwatt", "centiwatts";
    milliwatt: prefix!(milli); "mW", "milliwatt", "milliwatts";
    microwatt: prefix!(micro); "µW", "microwatt", "microwatts";
    nanowatt: prefix!(nano); "nW", "nanowatt", "nanowatts";
    picowatt: prefix!(pico); "pW", "picowatt", "picowatts";
    femtowatt: prefix!(femto); "fW", "femtowatt", "femtowatts";
    attowatt: prefix!(atto); "aW", "attowatt", "attowatts";
    zeptowatt: prefix!(zepto); "zW", "zeptowatt", "zeptowatts";
    yoctowatt: prefix!(yocto); "yW", "yoctowatt", "yoctowatts";
    erg_per_second: 1.0_E-7; "erg/s", "erg per second", "ergs per second";
    foot_pound_per_hour: 3.766_161_111_111_111_E-4; "ft · lbf/h", "foot pound-force per hour", "foot pounds-force per hour";
    foot_pound_per_minute: 2.259_696_666_666_666_6_E-2; "ft · lbf/min", "foot pound-force per minute", "foot pounds-force per minute";
    foot_pound_per_second: 1.355_818; "ft · lbf/s", "foot pound-force per second", "foot pounds-force per second";
    horsepower: 7.456_999_E2; "hp", "horsepower", "horsepower";
    horsepower_boiler: 9.809_50_E3; "hp (S)", "horsepower (boiler)", "horsepower (boiler)";
    horsepower_electric: 7.46_E2; "hp (E)", "horsepower (electric)", "horsepower (electric)";
    horsepower_metric: 7.354_988_E2; "hp (M)", "metric horsepower", "metric horsepower";
    horsepower_imperial: 7.457_0_E2; "hp (I)", "horsepower (Imperial)", "horsepower (Imperial)";
    hydraulic_horsepower: 7.460_43_E2; "hp (hydraulic)", "hydraulic horsepower", "hydraulic horsepower";
}

quantity! {
    /// Power rate (base unit watt per second, m² · kg · s⁻⁴).
    power_rate: PowerRate = Quantity<m<2, kg<1, s<-4>>>>;
    yottawatt_per_second: prefix!(yotta); "YW/s", "yottawatt per second", "yottawatts per second";
    zettawatt_per_second: prefix!(zetta); "ZW/s", "zettawatt per second", "zettawatts per second";
    exawatt_per_second: prefix!(exa); "EW/s", "exawatt per second", "exawatts per second";
    petawatt_per_second: prefix!(peta); "PW/s", "petawatt per second", "petawatts per second";
    terawatt_per_second: prefix!(tera); "TW/s", "terawatt per second", "terawatts per second";
    gigawatt_per_second: prefix!(giga); "GW/s", "gigawatt per second", "gigawatts per second";
    megawatt_per_second: prefix!(mega); "MW/s", "megawatt per second", "megawatts per second";
    kilowatt_per_second: prefix!(kilo); "kW/s", "kilowatt per second", "kilowatts per second";
    hectowatt_per_second: prefix!(hecto); "hW/s", "hectowatt per second", "hectowatts per second";
    decawatt_per_second: prefix!(deca); "daW/s", "decawatt per second", "decawatts per second";
    watt_per_second: prefix!(none); "W/s", "watt per second", "watts per second";
    deciwatt_per_second: prefix!(deci); "dW/s", "deciwatt per second", "deciwatts per second";
    centiwatt_per_second: prefix!(centi); "cW/s", "centiwatt per second", "centiwatts per second";
    milliwatt_per_second: prefix!(milli); "mW/s", "milliwatt per second", "milliwatts per second";
    microwatt_per_second: prefix!(micro); "µW/s", "microwatt per second", "microwatts per second";
    nanowatt_per_second: prefix!(nano); "nW/s", "nanowatt per second", "nanowatts per second";
    picowatt_per_second: prefix!(pico); "pW/s", "picowatt per second", "picowatts per second";
    femtowatt_per_second: prefix!(femto); "fW/s", "femtowatt per second", "femtowatts per second";
    attowatt_per_second: prefix!(atto); "aW/s", "attowatt per second", "attowatts per second";
    zeptowatt_per_second: prefix!(zepto); "zW/s", "zeptowatt per second", "zeptowatts per second";
    yoctowatt_per_second: prefix!(yocto); "yW/s", "yoctowatt per second", "yoctowatts per second";
    erg_per_second_squared: 1.0_E-7; "erg/s²", "erg per second squared", "ergs per second squared";
    foot_pound_per_second_squared: 1.355_818; "ft · lbf/s²", "foot pound-force per second squared", "foot pounds-force per second squared";
    horsepower_per_second: 7.456_999_E2; "hp/s", "horsepower per second", "horsepower per second";
    horsepower_per_second_boiler: 9.809_50_E3; "hp/s (S)", "horsepower per second (boiler)", "horsepower per second (boiler)";
    horsepower_per_second_electric: 7.46_E2; "hp/s (E)", "horsepower per second (electric)", "horsepower per second (electric)";
    horsepower_per_second_metric: 7.354_988_E2; "hp/s (M)", "metric horsepower per second", "metric horsepower per second";
    horsepower_per_second_imperial: 7.457_0_E2; "hp/s (I)", "horsepower per second (Imperial)", "horsepower per second (Imperial)";
    hydraulic_horsepower_per_second: 7.460_43_E2; "hp/s (hydraulic)", "hydraulic horsepower per second", "hydraulic horsepower per second";
}

quantity! {
    /// Pressure (base unit pascal, kg · m⁻¹ · s⁻²).
    pressure: Pressure = Quantity<m<-1, kg<1, s<-2>>>>;
    yottapascal: prefix!(yotta); "YPa", "yottapascal", "yottapascals";
    zettapascal: prefix!(zetta); "ZPa", "zettapascal", "zettapascals";
    exapascal: prefix!(exa); "EPa", "exapascal", "exapascals";
    petapascal: prefix!(peta); "PPa", "petapascal", "petapascals";
    terapascal: prefix!(tera); "TPa", "terapascal", "terapascals";
    gigapascal: prefix!(giga); "GPa", "gigapascal", "gigapascals";
    megapascal: prefix!(mega); "MPa", "megapascal", "megapascals";
    kilopascal: prefix!(kilo); "kPa", "kilopascal", "kilopascals";
    hectopascal: prefix!(hecto); "hPa", "hectopascal", "hectopascals";
    decapascal: prefix!(deca); "daPa", "decapascal", "decapascals";
    pascal: prefix!(none); "Pa", "pascal", "pascals";
    decipascal: prefix!(deci); "dPa", "decipascal", "decipascals";
    centipascal: prefix!(centi); "cPa", "centipascal", "centipascals";
    millipascal: prefix!(milli); "mPa", "millipascal", "millipascals";
    micropascal: prefix!(micro); "µPa", "micropascal", "micropascals";
    nanopascal: prefix!(nano); "nPa", "nanopascal", "nanopascals";
    picopascal: prefix!(pico); "pPa", "picopascal", "picopascals";
    femtopascal: prefix!(femto); "fPa", "femtopascal", "femtopascals";
    attopascal: prefix!(atto); "aPa", "attopascal", "attopascals";
    zeptopascal: prefix!(zepto); "zPa", "zeptopascal", "zeptopascals";
    yoctopascal: prefix!(yocto); "yPa", "yoctopascal", "yoctopascals";
    kilogram_force_per_square_meter: prefix!(none) / prefix!(none) * 9.806_65_E0; "kgf/m²", "kilogram-force per square meter", "kilograms-force per square meter";
    kilogram_force_per_square_centimeter: prefix!(none) / (prefix!(centi) * prefix!(centi)) * 9.806_65_E0; "kgf/cm²", "kilogram-force per square centimeter", "kilograms-force per square centimeter";
    gram_force_per_square_centimeter: prefix!(none) / prefix!(kilo) / (prefix!(centi) * prefix!(centi)) * 9.806_65_E0; "gf/cm²", "gram-force per square centimeter", "grams-force per square centimeter";
    kilogram_force_per_square_millimeter: prefix!(none) / (prefix!(milli) * prefix!(milli)) * 9.806_65_E0; "kgf/mm²", "kilogram-force per square millimeter", "kilograms-force per square millimeter";
    atmosphere: 1.013_25_E5; "atm", "atmosphere", "atmospheres";
    atmosphere_technical: 9.806_65_E4; "at", "atmosphere (technical)", "atmospheres (technical)";
    bar: 1.0_E5; "bar", "bar", "bar";
    centimeter_of_mercury_0: 1.333_22_E3; "cm Hg (0 °C)", "centimeter of mercury (0 °C)", "centimeters of mercury (0 °C)";
    centimeter_of_mercury: 1.333_224_E3; "cm Hg", "centimeter of mercury", "centimeters of mercury";
    centimeter_of_water_4: 9.806_38_E1; "cm H₂O (4 °C)", "centimeter of water (4 °C)", "centimeters of water (4 °C)";
    centimeter_of_water: 9.806_65_E1; "cm H₂O", "centimeter of water", "centimeters of water";
    dyne_per_square_centimeter: 1.0_E-1; "dyn/cm²", "dyne per square centimeter", "dynes per square centimeter";
    foot_of_mercury: 4.063_666_E4; "ft Hg", "foot of mercury", "feet of mercury";
    foot_of_water_39_2: 2.988_98_E3; "ft H₂O (39.2 °F)", "foot of water (39.2 °F)", "feet of water (39.2 °F)";
    foot_of_water: 2.989_067_E3; "ft H₂O", "foot of water", "feet of water";
    inch_of_mercury_32: 3.386_38_E3; "in Hg (32 °F)", "inch of mercury (32 °F)", "inches of mercury (32 °F)";
    inch_of_mercury_60: 3.376_85_E3; "in Hg (60 °F)", "inch of mercury (60 °F)", "inches of mercury (60 °F)";
    inch_of_mercury: 3.386_389_E3; "in Hg", "inch of mercury", "inches of mercury";
    inch_of_water_39_2: 2.490_82_E2; "in H₂O (39.2 °F)", "inch of water (39.2 °F)", "inches of water (39.2 °F)";
    inch_of_water_60: 2.488_4_E2; "in H₂O (60 °F)", "inch of water (60 °F)", "inches of water (60 °F)";
    inch_of_water: 2.490_889_E2; "in H₂O", "inch of water", "inches of water";
    newton_per_square_millimeter: 1.0_E6; "N/mm²", "newton per square millimeter", "newtons per square millimeter";
    kip_per_square_inch: 6.894_757_889_515_779_E6; "kip/in²", "kip per square inch", "kips per square inch";
    millibar: 1.0_E2; "mbar", "millibar", "millibar";
    millimeter_of_mercury: 1.333_224_E2; "mm Hg", "millimeter of mercury", "millimeters of mercury";
    millimeter_of_water: 9.806_65_E0; "mm H₂O", "millimeter of water", "millimeters of water";
    millitorr: 1.333_224_E-1; "mTorr", "millitorr", "millitorr";
    poundal_per_square_foot: 1.488_164_434_662_202_5_E0; "pdl/ft²", "poundal per square foot", "poundals per square foot";
    pound_force_per_square_foot: 4.788_026_312_163_735_6_E1; "lbf/ft²", "pound-force per square foot", "pounds-force per square foot";
    pound_force_per_square_inch: 6.894_757_889_515_779_E3; "lbf/in²", "pound-force per square inch", "pounds-force per square inch";
    psi: 6.894_757_E3; "psi", "pound-force per square inch", "pounds-force per square inch";
    torr: 1.333_224_E2; "Torr", "torr", "torr";
}

quantity! {
    /// Radiant exposure (base unit joule per square meter, kg · s⁻²).
    radiant_exposure: RadiantExposure = Quantity<kg<1, s<-2>>>;
    yottajoule_per_square_meter: prefix!(yotta); "YJ/m²", "yottajoule per square meter", "yottajoules per square meter";
    zettajoule_per_square_meter: prefix!(zetta); "ZJ/m²", "zettajoule per square meter", "zettajoules per square meter";
    exajoule_per_square_meter: prefix!(exa); "EJ/m²", "exajoule per square meter", "exajoules per square meter";
    petajoule_per_square_meter: prefix!(peta); "PJ/m²", "petajoule per square meter", "petajoules per square meter";
    terajoule_per_square_meter: prefix!(tera); "TJ/m²", "terajoule per square meter", "terajoules per square meter";
    gigajoule_per_square_meter: prefix!(giga); "GJ/m²", "gigajoule per square meter", "gigajoules per square meter";
    megajoule_per_square_meter: prefix!(mega); "MJ/m²", "megajoule per square meter", "megajoules per square meter";
    kilojoule_per_square_meter: prefix!(kilo); "kJ/m²", "kilojoule per square meter", "kilojoules per square meter";
    hectojoule_per_square_meter: prefix!(hecto); "hJ/m²", "hectojoule per square meter", "hectojoules per square meter";
    decajoule_per_square_meter: prefix!(deca); "daJ/m²", "decajoule per square meter", "decajoules per square meter";
    joule_per_square_meter: prefix!(none); "J/m²", "joule per square meter", "joules per square meter";
    decijoule_per_square_meter: prefix!(deci); "dJ/m²", "decijoule per square meter", "decijoules per square meter";
    centijoule_per_square_meter: prefix!(centi); "cJ/m²", "centijoule per square meter", "centijoules per square meter";
    millijoule_per_square_meter: prefix!(milli); "mJ/m²", "millijoule per square meter", "millijoules per square meter";
    microjoule_per_square_meter: prefix!(micro); "µJ/m²", "microjoule per square meter", "microjoules per square meter";
    nanojoule_per_square_meter: prefix!(nano); "nJ/m²", "nanojoule per square meter", "nanojoules per square meter";
    picojoule_per_square_meter: prefix!(pico); "pJ/m²", "picojoule per square meter", "picojoules per square meter";
    femtojoule_per_square_meter: prefix!(femto); "fJ/m²", "femtojoule per square meter", "femtojoules per square meter";
    attojoule_per_square_meter: prefix!(atto); "aJ/m²", "attojoule per square meter", "attojoules per square meter";
    zeptojoule_per_square_meter: prefix!(zepto); "zJ/m²", "zeptojoule per square meter", "zeptojoules per square meter";
    yoctojoule_per_square_meter: prefix!(yocto); "yJ/m²", "yoctojoule per square meter", "yoctojoules per square meter";
    watt_hour_per_square_meter: 3.6_E3; "W · h/m²", "watt hour per square meter", "watt hours per square meter";
    gigajoule_per_square_centimeter: 1.0E13; "GJ/cm²", "gigajoule per square centimeter", "gigajoules per square centimeter";
    megajoule_per_square_centimeter: 1.0E10; "MJ/cm²", "megajoule per square centimeter", "megajoules per square centimeter";
    kilojoule_per_square_centimeter: 1.0E7; "kJ/cm²", "kilojoule per square centimeter", "kilojoules per square centimeter";
    hectojoule_per_square_centimeter: 1.0E6; "hJ/cm²", "hectojoule per square centimeter", "hectojoules per square centimeter";
    decajoule_per_square_centimeter: 1.0E5; "daJ/cm²", "decajoule per square centimeter", "decajoules per square centimeter";
    joule_per_square_centimeter: 1.0E4; "J/cm²", "joule per square centimeter", "joules per square centimeter";
    decijoule_per_square_centimeter: 1.0E3; "dJ/cm²", "decijoule per square centimeter", "decijoules per square centimeter";
    centijoule_per_square_centimeter: 1.0E2; "cJ/cm²", "centijoule per square centimeter", "centijoules per square centimeter";
    millijoule_per_square_centimeter: 1.0E1; "mJ/cm²", "millijoule per square centimeter", "millijoules per square centimeter";
    microjoule_per_square_centimeter: 1.0E-2; "µJ/cm²", "microjoule per square centimeter", "microjoules per square centimeter";
    nanojoule_per_square_centimeter: 1.0E-5; "nJ/cm²", "nanojoule per square centimeter", "nanojoules per square centimeter";
    gigajoule_per_square_millimeter: 1.0E15; "GJ/mm²", "gigajoule per square millimeter", "gigajoules per square millimeter";
    megajoule_per_square_millimeter: 1.0E12; "MJ/mm²", "megajoule per square millimeter", "megajoules per square millimeter";
    kilojoule_per_square_millimeter: 1.0E9; "kJ/mm²", "kilojoule per square millimeter", "kilojoules per square millimeter";
    hectojoule_per_square_millimeter: 1.0E8; "hJ/mm²", "hectojoule per square millimeter", "hectojoules per square millimeter";
    decajoule_per_square_millimeter: 1.0E7; "daJ/mm²", "decajoule per square millimeter", "decajoules per square millimeter";
    joule_per_square_millimeter: 1.0E6; "J/mm²", "joule per square millimeter", "joules per square millimeter";
    decijoule_per_square_millimeter: 1.0E5; "dJ/mm²", "decijoule per square millimeter", "decijoules per square millimeter";
    centijoule_per_square_millimeter: 1.0E4; "cJ/mm²", "centijoule per square millimeter", "centijoules per square millimeter";
    millijoule_per_square_millimeter: 1.0E3; "mJ/mm²", "millijoule per square millimeter", "millijoules per square millimeter";
    microjoule_per_square_millimeter: 1.0E0; "µJ/mm²", "microjoule per square millimeter", "microjoules per square millimeter";
    nanojoule_per_square_millimeter: 1.0E-3; "nJ/mm²", "nanojoule per square millimeter", "nanojoules per square millimeter";
}

quantity! {
    /// Radioactivity (base unit becquerel, s⁻¹).
    radioactivity: Radioactivity = Quantity<s<-1>, ConstituentConcentrationKind>;
    yottabecquerel: prefix!(yotta); "YBq", "yottabecquerel", "yottabecquerels";
    zettabecquerel: prefix!(zetta); "ZBq", "zettabecquerel", "zettabecquerels";
    exabecquerel: prefix!(exa); "EBq", "exabecquerel", "exabecquerels";
    petabecquerel: prefix!(peta); "PBq", "petabecquerel", "petabecquerels";
    terabecquerel: prefix!(tera); "TBq", "terabecquerel", "terabecquerels";
    gigabecquerel: prefix!(giga); "GBq", "gigabecquerel", "gigabecquerels";
    megabecquerel: prefix!(mega); "MBq", "megabecquerel", "megabecquerels";
    kilobecquerel: prefix!(kilo); "kBq", "kilobecquerel", "kilobecquerels";
    hectobecquerel: prefix!(hecto); "hBq", "hectobecquerel", "hectobecquerels";
    decabecquerel: prefix!(deca); "daBq", "decabecquerel", "decabecquerels";
    becquerel: prefix!(none); "Bq", "becquerel", "becquerels";
    millibecquerel: prefix!(milli); "mBq", "millibecquerel", "millibecquerels";
    microbecquerel: prefix!(micro); "µBq", "microbecquerel", "microbecquerels";
    nanobecquerel: prefix!(nano); "nBq", "nanobecquerel", "nanobecquerels";
    gigacurie: prefix!(giga) * 3.7_E10; "GCi", "gigacurie", "gigacuries";
    megacurie: prefix!(mega) * 3.7_E10; "MCi", "megacurie", "megacuries";
    kilocurie: prefix!(kilo) * 3.7_E10; "kCi", "kilocurie", "kilocuries";
    curie: 3.7_E10; "Ci", "curie", "curies";
    millicurie: prefix!(milli) * 3.7_E10; "mCi", "millicurie", "millicuries";
    microcurie: prefix!(micro) * 3.7_E10; "µCi", "microcurie", "microcuries";
    nanocurie: prefix!(nano) * 3.7_E10; "nCi", "nanocurie", "nanocuries";
    disintegrations_per_minute: 1.0 / 6.0_E1; "dpm", "disintegration per minute", "disintegrations per minute";
}

quantity! {
    /// Ratio (dimensionless quantity).
    ratio: Ratio = Quantity;
    ratio: 1.0; "", "", "";
    part_per_hundred: 1.0_E-2; "parts per hundred", "part per hundred", "parts per hundred";
    percent: 1.0_E-2; "%", "percent", "percent";
    part_per_thousand: 1.0_E-3; "parts per thousand", "part per thousand", "parts per thousand";
    per_mille: 1.0_E-3; "‰", "per mille", "per mille";
    part_per_ten_thousand: 1.0_E-4; "parts per ten thousand", "part per ten thousand", "parts per ten thousand";
    basis_point: 1.0_E-4; "bp", "basis point", "basis points";
    part_per_million: 1.0_E-6; "ppm", "part per million", "parts per million";
    part_per_billion: 1.0_E-9; "ppb", "part per billion", "parts per billion";
    part_per_trillion: 1.0_E-12; "ppt", "part per trillion", "parts per trillion";
    part_per_quadrillion: 1.0_E-15; "ppq", "part per quadrillion", "parts per quadrillion";
}

quantity! {
    /// Reciprocal length (base unit reciprocal meter, m⁻¹).
    reciprocal_length: ReciprocalLength = Quantity<m<-1>>;
    reciprocal_kilometer: prefix!(none) / prefix!(kilo); "km⁻¹", "reciprocal kilometer", "reciprocal kilometers";
    reciprocal_meter: prefix!(none); "m⁻¹", "reciprocal meter", "reciprocal meters";
    reciprocal_decimeter: prefix!(none) / prefix!(deci); "dm⁻¹", "reciprocal decimeter", "reciprocal decimeters";
    reciprocal_centimeter: prefix!(none) / prefix!(centi); "cm⁻¹", "reciprocal centimeter", "reciprocal centimeters";
    reciprocal_millimeter: prefix!(none) / prefix!(milli); "mm⁻¹", "reciprocal millimeter", "reciprocal millimeters";
    reciprocal_micrometer: prefix!(none) / prefix!(micro); "µm⁻¹", "reciprocal micrometer", "reciprocal micrometers";
    reciprocal_nanometer: prefix!(none) / prefix!(nano); "nm⁻¹", "reciprocal nanometer", "reciprocal nanometers";
    reciprocal_angstrom: prefix!(none) / 1.0_E-10; "Å⁻¹", "reciprocal ångström", "reciprocal ångströms";
    diopter: prefix!(none); "dpt", "diopter", "diopters";
    rydberg_constant: 10_973_731.568_160; "R∞", "Rydberg constant", "Rydberg constants";
}

quantity! {
    /// Solid angle (dimensionless quantity).
    solid_angle: SolidAngle = Quantity<(), SolidAngleKind>;
    steradian: 1.0_E0; "sr", "steradian", "steradians";
    spat: 1.256_637_061_435_917_3_E1; "sp", "spat", "spats";
    square_degree: 3.046_174_197_867_086_E-4; "°²", "square degree", "square degrees";
    square_minute: 8.461_594_994_075_238_9_E-8; "′²", "square minute", "square minutes";
    square_second: 2.350_443_053_909_788_6_E-11; "″²", "square second", "square seconds";
}

quantity! {
    /// Specific angular momentum h = r × v (base unit square meter per second, m² · s⁻¹).
    specific_angular_momentum: SpecificAngularMomentum = Quantity<m<2, s<-1>>>;
    square_meter_per_second: prefix!(none); "m²/s", "square meter per second", "square meters per second";
    square_kilometer_per_second: prefix!(kilo) * prefix!(kilo); "km²/s", "square kilometer per second", "square kilometers per second";
}

quantity! {
    /// Specific area (base unit square meter per kilogram, m² · kg⁻¹).
    specific_area: SpecificArea = Quantity<m<2, kg<-1>>>;
    square_meter_per_kilogram: prefix!(none); "m²/kg", "square meter per kilogram", "square meters per kilogram";
    square_centimeter_per_kilogram: prefix!(centi) * prefix!(centi); "cm²/kg", "square centimeter per kilogram", "square centimeters per kilogram";
    square_meter_per_gram: prefix!(none) / prefix!(milli); "m²/g", "square meter per gram", "square meters per gram";
    square_centimeter_per_gram: prefix!(centi) * prefix!(centi) / prefix!(milli); "cm²/g", "square centimeter per gram", "square centimeters per gram";
}

quantity! {
    /// Specific heat capacity (base unit joule per kilogram kelvin, m² · s⁻² · K⁻¹).
    specific_heat_capacity: SpecificHeatCapacity = Quantity<m<2, s<-2, K<-1>>>>;
    square_kilometer_per_second_squared_kelvin: prefix!(kilo) * prefix!(kilo); "km²/(s² · K)", "square kilometer per second squared kelvin", "square kilometers per second squared kelvin";
    square_meter_per_second_squared_kelvin: prefix!(none); "m²/(s² · K)", "square meter per second squared kelvin", "square meters per second squared kelvin";
    square_centimeter_per_second_squared_kelvin: prefix!(centi) * prefix!(centi); "cm²/(s² · K)", "square centimeter per second squared kelvin", "square centimeters per second squared kelvin";
    square_millimeter_per_second_squared_kelvin: prefix!(milli) * prefix!(milli); "mm²/(s² · K)", "square millimeter per second squared kelvin", "square millimeters per second squared kelvin";
    square_micrometer_per_second_squared_kelvin: prefix!(micro) * prefix!(micro); "µm²/(s² · K)", "square micrometer per second squared kelvin", "square micrometers per second squared kelvin";
    yottajoule_per_kilogram_kelvin: prefix!(yotta); "YJ/(kg · K)", "yottajoule per kilogram kelvin", "yottajoules per kilogram kelvin";
    zettajoule_per_kilogram_kelvin: prefix!(zetta); "ZJ/(kg · K)", "zettajoule per kilogram kelvin", "zettajoules per kilogram kelvin";
    exajoule_per_kilogram_kelvin: prefix!(exa); "EJ/(kg · K)", "exajoule per kilogram kelvin", "exajoules per kilogram kelvin";
    petajoule_per_kilogram_kelvin: prefix!(peta); "PJ/(kg · K)", "petajoule per kilogram kelvin", "petajoules per kilogram kelvin";
    terajoule_per_kilogram_kelvin: prefix!(tera); "TJ/(kg · K)", "terajoule per kilogram kelvin", "terajoules per kilogram kelvin";
    gigajoule_per_kilogram_kelvin: prefix!(giga); "GJ/(kg · K)", "gigajoule per kilogram kelvin", "gigajoules per kilogram kelvin";
    megajoule_per_kilogram_kelvin: prefix!(mega); "MJ/(kg · K)", "megajoule per kilogram kelvin", "megajoules per kilogram kelvin";
    kilojoule_per_kilogram_kelvin: prefix!(kilo); "kJ/(kg · K)", "kilojoule per kilogram kelvin", "kilojoules per kilogram kelvin";
    hectojoule_per_kilogram_kelvin: prefix!(hecto); "hJ/(kg · K)", "hectojoule per kilogram kelvin", "hectojoules per kilogram kelvin";
    decajoule_per_kilogram_kelvin: prefix!(deca); "daJ/(kg · K)", "decajoule per kilogram kelvin", "decajoules per kilogram kelvin";
    joule_per_kilogram_kelvin: prefix!(none); "J/(kg · K)", "joule per kilogram kelvin", "joules per kilogram kelvin";
    decijoule_per_kilogram_kelvin: prefix!(deci); "dJ/(kg · K)", "decijoule per kilogram kelvin", "decijoules per kilogram kelvin";
    centijoule_per_kilogram_kelvin: prefix!(centi); "cJ/(kg · K)", "centijoule per kilogram kelvin", "centijoules per kilogram kelvin";
    millijoule_per_kilogram_kelvin: prefix!(milli); "mJ/(kg · K)", "millijoule per kilogram kelvin", "millijoules per kilogram kelvin";
    microjoule_per_kilogram_kelvin: prefix!(micro); "µJ/(kg · K)", "microjoule per kilogram kelvin", "microjoules per kilogram kelvin";
    nanojoule_per_kilogram_kelvin: prefix!(nano); "nJ/(kg · K)", "nanojoule per kilogram kelvin", "nanojoules per kilogram kelvin";
    picojoule_per_kilogram_kelvin: prefix!(pico); "pJ/(kg · K)", "picojoule per kilogram kelvin", "picojoules per kilogram kelvin";
    femtojoule_per_kilogram_kelvin: prefix!(femto); "fJ/(kg · K)", "femtojoule per kilogram kelvin", "femtojoules per kilogram kelvin";
    attojoule_per_kilogram_kelvin: prefix!(atto); "aJ/(kg · K)", "attojoule per kilogram kelvin", "attojoules per kilogram kelvin";
    zeptojoule_per_kilogram_kelvin: prefix!(zepto); "zJ/(kg · K)", "zeptojoule per kilogram kelvin", "zeptojoules per kilogram kelvin";
    yoctojoule_per_kilogram_kelvin: prefix!(yocto); "yJ/(kg · K)", "yoctojoule per kilogram kelvin", "yoctojoules per kilogram kelvin";
    kilojoule_per_kilogram_degree_celsius: 1.0_E3; "kJ/(kg · °C)", "kilojoule per kilogram degree celsius", "kilojoules per kilogram degree celsius";
    kilojoule_per_gram_degree_celsius: 1.0_E6; "kJ/(g · °C)", "kilojoule per gram degree celsius", "kilojoules per gram degree celsius";
    joule_per_kilogram_degree_celsius: 1.0_E0; "J/(kg · °C)", "joule per kilogram degree celsius", "joules per kilogram degree celsius";
    joule_per_gram_degree_celsius: 1.0_E3; "J/(g · °C)", "joule per gram degree celsius", "joules per gram degree celsius";
    millijoule_per_kilogram_degree_celsius: 1.0_E-3; "mJ/(kg · °C)", "millijoule per kilogram degree celsius", "millijoules per kilogram degree celsius";
    millijoule_per_gram_degree_celsius: 1.0_E0; "mJ/(g · °C)", "millijoule per gram degree celsius", "millijoules per gram degree celsius";
    btu_per_ounce_degree_fahrenheit: 6.694_399_058_608_398_E4; "Btu/(oz · °F)", "British thermal unit per ounce degree Fahrenheit", "British thermal units per ounce degree Fahrenheit";
    btu_it_per_ounce_degree_fahrenheit: 6.698_881_674_187_076_E4; "Btu (IT)/(oz · °F)", "British thermal unit (IT) per ounce degree Fahrenheit", "British thermal units (IT) per ounce degree Fahrenheit";
    btu_per_pound_degree_fahrenheit: 4.183_998_673_699_118_E3; "Btu/(lb · °F)", "British thermal unit per pound degree Fahrenheit", "British thermal units per pound degree Fahrenheit";
    btu_it_per_pound_degree_fahrenheit: 4.186_800_307_941_667_E3; "Btu (IT)/(lb · °F)", "British thermal unit (IT) per pound degree Fahrenheit", "British thermal units (IT) per pound degree Fahrenheit";
    btu_per_ton_degree_fahrenheit: 1.897_829_999_999_999_999_E0; "Btu/(t · °F)", "British thermal unit per ton degree Fahrenheit", "British thermal units per ton degree Fahrenheit";
    btu_it_per_ton_degree_fahrenheit: 1.899_100_799_999_999_999_E0; "Btu (IT)/(t · °F)", "British thermal unit (IT) per ton degree Fahrenheit", "British thermal units (IT) per ton degree Fahrenheit";
    calorie_per_kilogram_kelvin: 4.184_E0; "cal/(kg · K)", "calorie per kilogram kelvin", "calories per kilogram kelvin";
    calorie_per_gram_kelvin: prefix!(kilo) * 4.184_E0; "cal/(g · K)", "calorie per gram kelvin", "calories per gram kelvin";
}

quantity! {
    /// Specific power (base unit watt per kilogram, m² · s⁻³).
    specific_power: SpecificPower = Quantity<m<2, s<-3>>>;
    yottawatt_per_kilogram: prefix!(yotta); "YW/kg", "yottawatt per kilogram", "yottawatts per kilogram";
    zettawatt_per_kilogram: prefix!(zetta); "ZW/kg", "zettawatt per kilogram", "zettawatts per kilogram";
    exawatt_per_kilogram: prefix!(exa); "EW/kg", "exawatt per kilogram", "exawatts per kilogram";
    petawatt_per_kilogram: prefix!(peta); "PW/kg", "petawatt per kilogram", "petawatts per kilogram";
    terawatt_per_kilogram: prefix!(tera); "TW/kg", "terawatt per kilogram", "terawatts per kilogram";
    gigawatt_per_kilogram: prefix!(giga); "GW/kg", "gigawatt per kilogram", "gigawatts per kilogram";
    megawatt_per_kilogram: prefix!(mega); "MW/kg", "megawatt per kilogram", "megawatts per kilogram";
    kilowatt_per_kilogram: prefix!(kilo); "kW/kg", "kilowatt per kilogram", "kilowatts per kilogram";
    hectowatt_per_kilogram: prefix!(hecto); "hW/kg", "hectowatt per kilogram", "hectowatts per kilogram";
    decawatt_per_kilogram: prefix!(deca); "daW/kg", "decawatt per kilogram", "decawatts per kilogram";
    watt_per_kilogram: prefix!(none); "W/kg", "watt per kilogram", "watts per kilogram";
    deciwatt_per_kilogram: prefix!(deci); "dW/kg", "deciwatt per kilogram", "deciwatts per kilogram";
    centiwatt_per_kilogram: prefix!(centi); "cW/kg", "centiwatt per kilogram", "centiwatts per kilogram";
    milliwatt_per_kilogram: prefix!(milli); "mW/kg", "milliwatt per kilogram", "milliwatts per kilogram";
    microwatt_per_kilogram: prefix!(micro); "µW/kg", "microwatt per kilogram", "microwatts per kilogram";
    nanowatt_per_kilogram: prefix!(nano); "nW/kg", "nanowatt per kilogram", "nanowatts per kilogram";
    picowatt_per_kilogram: prefix!(pico); "pW/kg", "picowatt per kilogram", "picowatts per kilogram";
    femtowatt_per_kilogram: prefix!(femto); "fW/kg", "femtowatt per kilogram", "femtowatts per kilogram";
    attowatt_per_kilogram: prefix!(atto); "aW/kg", "attowatt per kilogram", "attowatts per kilogram";
    zeptowatt_per_kilogram: prefix!(zepto); "zW/kg", "zeptowatt per kilogram", "zeptowatts per kilogram";
    yoctowatt_per_kilogram: prefix!(yocto); "yW/kg", "yoctowatt per kilogram", "yoctowatts per kilogram";
    square_meter_per_cubic_second: 1.0_E0; "m² · s⁻³", "square meter per cubic second", "square meters per cubic second";
    erg_per_second_per_kilogram: 1.0_E-7; "(erg/s)/kg", "erg per second per kilogram", "ergs per second per kilogram";
    foot_pound_per_hour_per_pound: 3.766_161_111_111_111_E-4 / 4.535_924_E-1; "(ft · lbf/h)/lb", "foot pound-force per hour per pound", "foot pounds-force per hour per pound";
    foot_pound_per_minute_per_pound: 2.259_696_666_666_666_6_E-2 / 4.535_924_E-1; "(ft · lbf/min)/lb", "foot pound-force per minute per pound", "foot pounds-force per minute per pound";
    foot_pound_per_second_per_pound: 1.355_818 / 4.535_924_E-1; "(ft · lbf/s)/lb", "foot pound-force per second per pound", "foot pounds-force per second per pound";
    horsepower_per_pound: 7.456_999_E2 / 4.535_924_E-1; "hp/lb", "horsepower per pound", "horsepower per pound";
    horsepower_boiler_per_pound: 9.809_50_E3 / 4.535_924_E-1; "(hp (S))/lb", "horsepower (boiler) per pound", "horsepower (boiler) per pound";
    horsepower_electric_per_pound: 7.46_E2 / 4.535_924_E-1; "(hp (E))/lb", "horsepower (electric) per pound", "horsepower (electric) per pound";
    horsepower_metric_per_pound: 7.354_988_E2 / 4.535_924_E-1; "(hp (M))/lb", "metric horsepower per pound", "metric horsepower per pound";
    horsepower_imperial_per_pound: 7.457_0_E2 / 4.535_924_E-1; "(hp (I))/lb", "horsepower (Imperial) per pound", "horsepower (Imperial) per pound";
    hydraulic_horsepower_per_pound: 7.460_43_E2 / 4.535_924_E-1; "(hp (hydraulic))/lb", "hydraulic horsepower per pound", "hydraulic horsepower per pound";
}

quantity! {
    /// Specific radioactivity (base unit becquerel per kilogram, kg⁻¹ · s⁻¹).
    specific_radioactivity: SpecificRadioactivity = Quantity<kg<-1, s<-1>>, ConstituentConcentrationKind>;
    becquerel_per_kilogram: prefix!(none); "Bq/kg", "becquerel per kilogram", "becquerels per kilogram";
    curie_per_kilogram: 3.7_E10; "Ci/kg", "curie per kilogram", "curie per kilogram";
    disintegrations_per_minute_per_kilogram: 1.0 / 6.0_E1; "dpm/kg", "disintegration per minute per kilogram", "disintegrations per minute per kilogram";
}

quantity! {
    /// Specific volume (base unit cubic meter per kilogram, m³ · kg⁻¹).
    specific_volume: SpecificVolume = Quantity<m<3, kg<-1>>>;
    cubic_meter_per_yottagram: prefix!(kilo) / prefix!(yotta); "m³/Yg", "cubic meter per yottagram", "cubic meters per yottagram";
    cubic_meter_per_zettagram: prefix!(kilo) / prefix!(zetta); "m³/Zg", "cubic meter per zettagram", "cubic meters per zettagram";
    cubic_meter_per_exagram: prefix!(kilo) / prefix!(exa); "m³/Eg", "cubic meter per exagram", "cubic meters per exagram";
    cubic_meter_per_petagram: prefix!(kilo) / prefix!(peta); "m³/Pg", "cubic meter per petagram", "cubic meters per petagram";
    cubic_meter_per_teragram: prefix!(kilo) / prefix!(tera); "m³/Tg", "cubic meter per teragram", "cubic meters per teragram";
    cubic_meter_per_gigagram: prefix!(kilo) / prefix!(giga); "m³/Gg", "cubic meter per gigagram", "cubic meters per gigagram";
    cubic_meter_per_megagram: prefix!(kilo) / prefix!(mega); "m³/Mg", "cubic meter per megagram", "cubic meters per megagram";
    cubic_meter_per_kilogram: prefix!(kilo) / prefix!(kilo); "m³/kg", "cubic meter per kilogram", "cubic meters per kilogram";
    cubic_meter_per_hectogram: prefix!(kilo) / prefix!(hecto); "m³/hg", "cubic meter per hectogram", "cubic meters per hectogram";
    cubic_meter_per_decagram: prefix!(kilo) / prefix!(deca); "m³/dag", "cubic meter per decagram", "cubic meters per decagram";
    cubic_meter_per_gram: prefix!(kilo) / prefix!(none); "m³/g", "cubic meter per gram", "cubic meters per gram";
    cubic_meter_per_decigram: prefix!(kilo) / prefix!(deci); "m³/dg", "cubic meter per decigram", "cubic meters per decigram";
    cubic_meter_per_centigram: prefix!(kilo) / prefix!(centi); "m³/cg", "cubic meter per centigram", "cubic meters per centigram";
    cubic_meter_per_milligram: prefix!(kilo) / prefix!(milli); "m³/mg", "cubic meter per milligram", "cubic meters per milligram";
    cubic_meter_per_microgram: prefix!(kilo) / prefix!(micro); "m³/µg", "cubic meter per microgram", "cubic meters per microgram";
    cubic_meter_per_nanogram: prefix!(kilo) / prefix!(nano); "m³/ng", "cubic meter per nanogram", "cubic meters per nanogram";
    cubic_meter_per_picogram: prefix!(kilo) / prefix!(pico); "m³/pg", "cubic meter per picogram", "cubic meters per picogram";
    cubic_meter_per_femtogram: prefix!(kilo) / prefix!(femto); "m³/fg", "cubic meter per femtogram", "cubic meters per femtogram";
    cubic_meter_per_attogram: prefix!(kilo) / prefix!(atto); "m³/ag", "cubic meter per attogram", "cubic meters per attogram";
    cubic_meter_per_zeptogram: prefix!(kilo) / prefix!(zepto); "m³/zg", "cubic meter per zeptogram", "cubic meters per zeptogram";
    cubic_meter_per_yoctogram: prefix!(kilo) / prefix!(yocto); "m³/yg", "cubic meter per yoctogram", "cubic meters per yoctogram";
    cubic_meter_per_carat: 5.0_E3; "m³/ct", "cubic meter per carat", "cubic meters per carat";
    cubic_meter_per_grain: 1.543_235_835_294_143_2_E4; "m³/gr", "cubic meter per grain", "cubic meters per grain";
    cubic_meter_per_hundredweight_long: 1.968_412_878_538_099_E-2; "m³/cwt long", "cubic meter per hundredweight (long)", "cubic meters per hundredweight (long)";
    cubic_meter_per_hundredweight_short: 2.204_622_476_037_958_2_E-2; "m³/cwt short", "cubic meter per hundredweight (short)", "cubic meters per hundredweight (short)";
    cubic_meter_per_ounce: 3.527_396_583_786_957_E1; "m³/oz", "cubic meter per ounce", "cubic meters per ounce";
    cubic_meter_per_ounce_troy: 3.215_074_326_088_270_6_E1; "m³/oz t", "cubic meter per troy ounce", "cubic meters per troy ounce";
    cubic_meter_per_pennyweight: 6.430_148_652_176_54_E2; "m³/dwt", "cubic meter per pennyweight", "cubic meters per pennyweight";
    cubic_meter_per_pound: 2.204_622_476_037_958_5_E0; "m³/lb", "cubic meter per pound", "cubic meters per pound";
    cubic_meter_per_pound_troy: 2.679_229_035_769_583_E0; "m³/lb t", "cubic meter per troy pound", "cubic meters per troy pound";
    cubic_meter_per_slug: 6.852_177_964_766_101_E-2; "m³/slug", "cubic meter per slug", "cubic meters per slug";
    cubic_meter_per_ton_assay: 3.428_571_036_734_739_E1; "m³/AT", "cubic meter per assay ton", "cubic meters per assay ton";
    cubic_meter_per_ton_long: 9.842_064_392_690_496_E-4; "m³/2240 lb", "cubic meter per long ton", "cubic meters per long ton";
    cubic_meter_per_ton_short: 1.102_311_359_527_999_E-3; "m³/2000 lb", "cubic meter per short ton", "cubic meters per short ton";
    cubic_meter_per_ton: 1.0_E-3; "m³/t", "cubic meter per ton", "cubic meters per ton";
    gallon_per_grain: 5.841_783_449_752_474_E1; "gal/gr", "gallon per grain", "gallons per grain";
    cubic_centimeter_per_gram: prefix!(centi) * prefix!(centi) * prefix!(centi) * prefix!(kilo); "cm³/g", "cubic centimeter per gram", "cubic centimeters per gram";
    cubic_centimeter_per_kilogram: prefix!(centi) * prefix!(centi) * prefix!(centi); "cm³/kg", "cubic centimeter per kilogram", "cubic centimeters per kilogram";
    cubic_inch_per_ounce: 5.780_365_946_231_19_E-4; "in³/oz", "cubic inch per ounce", "cubic inches per ounce";
    gallon_imperial_per_ounce: 1.603_586_233_558_804_4_E-1; "gal (UK)/oz", "Imperial gallon per ounce", "Imperial gallons per ounce";
    gallon_per_ounce: 1.335_264_935_702_615_E-1; "gal/oz", "gallon per ounce", "gallons per ounce";
    cubic_foot_per_pound: 6.242_796_396_059_546_E-2; "ft³/lb", "cubic foot per pound", "cubic feet per pound";
    cubic_inch_per_pound: 3.612_728_079_218_259_E-5; "in³/lb", "cubic inch per pound", "cubic inches per pound";
    cubic_yard_per_pound: 1.685_554_916_704_953_7_E0; "yd³/lb", "cubic yard per pound", "cubic yards per pound";
    gallon_imperial_per_pound: 1.002_241_219_209_140_1_E-2; "gal (UK)/lb", "Imperial gallon per pound", "Imperial gallons per pound";
    gallon_per_pound: 8.345_404_376_263_8_E-3; "gal/lb", "gallon per pound", "gallons per pound";
    cubic_foot_per_slug: 1.940_320_956_015_869_7_E-3; "ft³/slug", "cubic foot per slug", "cubic feett per slug";
    cubic_yard_per_ton_long: 7.524_798_557_547_043_E-4; "yd³/2240 lb", "cubic yard per long ton", "cubic yards per long ton";
    cubic_yard_per_ton_short: 8.427_775_512_527_934_E-4; "yd³/2000 lb", "cubic yard per short ton", "cubic yards per short ton";
    cubic_foot_per_ton_long: 2.786_962_610_981_578_5_E-5; "ft³/2240 lb", "cubic foot per long ton", "cubic feet per long ton";
    cubic_foot_per_ton_short: 3.121_398_542_105_042_4E-5; "ft³/2000 lb", "cubic foot per short ton", "cubic feet per short ton";
}

quantity! {
    /// Surface electric current density (base unit ampere per meter, m⁻¹ · A).
    surface_electric_current_density: SurfaceElectricCurrentDensity = Quantity<m<-1, A>, ConstituentConcentrationKind>;
    ampere_per_meter: prefix!(none); "A/m", "ampere per meter", "amperes per meter";
    ampere_per_centimeter: prefix!(none) / prefix!(centi); "A/cm", "ampere per centimeter", "amperes per centimeter";
    ampere_per_millimeter: prefix!(none) / prefix!(milli); "A/mm", "ampere per millimeter", "amperes per millimeter";
    ampere_per_micrometer: prefix!(none) / prefix!(micro); "A/μm", "ampere per micrometer", "amperes per micrometer";
}

quantity! {
    /// Surface tension (base unit newton per meter, kg · s⁻²).
    surface_tension: SurfaceTension = Quantity<kg<1, s<-2>>, SurfaceTensionKind>;
    yottanewton_per_meter: prefix!(yotta); "YN/m", "yottanewton per meter", "yottanewtons per meter";
    zettanewton_per_meter: prefix!(zetta); "ZN/m", "zettanewton per meter", "zettanewtons per meter";
    exanewton_per_meter: prefix!(exa); "EN/m", "exanewton per meter", "exanewtons per meter";
    petanewton_per_meter: prefix!(peta); "PN/m", "petanewton per meter", "petanewtons per meter";
    teranewton_per_meter: prefix!(tera); "TN/m", "teranewton per meter", "teranewtons per meter";
    giganewton_per_meter: prefix!(giga); "GN/m", "giganewton per meter", "giganewtons per meter";
    meganewton_per_meter: prefix!(mega); "MN/m", "meganewton per meter", "meganewtons per meter";
    kilonewton_per_meter: prefix!(kilo); "kN/m", "kilonewton per meter", "kilonewtons per meter";
    hectonewton_per_meter: prefix!(hecto); "hN/m", "hectonewton per meter", "hectonewtons per meter";
    decanewton_per_meter: prefix!(deca); "daN/m", "decanewton per meter", "decanewtons per meter";
    newton_per_meter: prefix!(none); "N/m", "newton per meter", "newtons per meter";
    decinewton_per_meter: prefix!(deci); "dN/m", "decinewton per meter", "decinewtons per meter";
    centinewton_per_meter: prefix!(centi); "cN/m", "centinewton per meter", "centinewtons per meter";
    millinewton_per_meter: prefix!(milli); "mN/m", "millinewton per meter", "millinewtons per meter";
    micronewton_per_meter: prefix!(micro); "µN/m", "micronewton per meter", "micronewtons per meter";
    nanonewton_per_meter: prefix!(nano); "nN/m", "nanonewton per meter", "nanonewtons per meter";
    piconewton_per_meter: prefix!(pico); "pN/m", "piconewton per meter", "piconewtons per meter";
    femtonewton_per_meter: prefix!(femto); "fN/m", "femtonewton per meter", "femtonewtons per meter";
    attonewton_per_meter: prefix!(atto); "aN/m", "attonewton per meter", "attonewtons per meter";
    zeptonewton_per_meter: prefix!(zepto); "zN/m", "zeptonewton per meter", "zeptonewtons per meter";
    yoctonewton_per_meter: prefix!(yocto); "yN/m", "yoctonewton per meter", "yoctonewtons per meter";
    dyne_per_centimeter: prefix!(none) / prefix!(centi) * 1.0_E-5; "dyn/cm", "dyne per centimeter", "dynes per centimeter";
    kilogram_force_per_meter: 9.806_65_E0; "kgf/m", "kilogram-force per meter", "kilograms-force per meter";
    gram_force_per_centimeter: prefix!(none) / prefix!(kilo) / prefix!(centi) * 9.806_65_E0; "gf/cm", "gram-force per centimeter", "grams-force per centimeter";
    ounce_force_per_inch: 2.780_139_E-1 / 2.54_E-2; "ozf/in", "ounce-force per inch", "ounces-force per inch";
    poundal_per_inch: 1.382_550_E-1 / 2.54_E-2; "pdl/in", "poundal per inch", "poundals per inch";
    pound_force_per_inch: 4.448_222_E0 / 2.54_E-2; "lbf/in", "pound-force per inch", "pounds-force per inch";
    joule_per_square_meter: prefix!(none); "J/m²", "joule per square meter", "joules per square meter";
    joule_per_square_centimeter: prefix!(none) / (prefix!(centi) * prefix!(centi)); "J/cm²", "joule per square centimeter", "joules per square centimeter";
}

quantity! {
    /// Temperature coefficient (base unit 1 / kelvin, K⁻¹).
    temperature_coefficient: TemperatureCoefficient = Quantity<K<-1>>;
    per_kelvin: prefix!(none); "K⁻¹", "per kelvin", "per kelvin";
    ppm_per_kelvin: 1E-6; "ppm/K", "ppm per kelvin", "ppm per kelvin";
    ppm_per_degree_celsius: 1E-6; "ppm/°C", "ppm per degree Celsius", "ppm per degree Celsius";
}

quantity! {
    /// Temperature gradient (base unit kelvin per meter, m⁻¹ · K).
    temperature_gradient: TemperatureGradient = Quantity<m<-1, K>>;
    kelvin_per_kilometer: prefix!(none) / prefix!(kilo); "K/km", "kelvin per kilometer", "kelvins per kilometer";
    kelvin_per_hectometer: prefix!(none) / prefix!(hecto); "K/hm", "kelvin per hectometer", "kelvins per hectometer";
    kelvin_per_meter: prefix!(none); "K/m", "kelvin per meter", "kelvins per meter";
    kelvin_per_centimeter: prefix!(none) / prefix!(centi); "K/cm", "kelvin per centimeter", "kelvins per centimeter";
    kelvin_per_millimeter: prefix!(none) / prefix!(milli); "K/mm", "kelvin per millimeter", "kelvins per millimeter";
    kelvin_per_micrometer: prefix!(none) / prefix!(micro); "K/µm", "kelvin per micrometer", "kelvins per micrometer";
}

quantity! {
    /// Temperature interval (base unit kelvin, K).
    temperature_interval: TemperatureInterval = Quantity<K>;
    yottakelvin: prefix!(yotta); "YK", "yottakelvin", "yottakelvins";
    zettakelvin: prefix!(zetta); "ZK", "zettakelvin", "zettakelvins";
    exakelvin: prefix!(exa); "EK", "exakelvin", "exakelvins";
    petakelvin: prefix!(peta); "PK", "petakelvin", "petakelvins";
    terakelvin: prefix!(tera); "TK", "terakelvin", "terakelvins";
    gigakelvin: prefix!(giga); "GK", "gigakelvin", "gigakelvins";
    megakelvin: prefix!(mega); "MK", "megakelvin", "megakelvins";
    kilokelvin: prefix!(kilo); "kK", "kilokelvin", "kilokelvins";
    hectokelvin: prefix!(hecto); "hK", "hectokelvin", "hectokelvins";
    decakelvin: prefix!(deca); "daK", "decakelvin", "decakelvins";
    kelvin: prefix!(none); "K", "kelvin", "kelvins";
    decikelvin: prefix!(deci); "dK", "decikelvin", "decikelvins";
    centikelvin: prefix!(centi); "cK", "centikelvin", "centikelvins";
    millikelvin: prefix!(milli); "mK", "millikelvin", "millikelvins";
    microkelvin: prefix!(micro); "µK", "microkelvin", "microkelvins";
    nanokelvin: prefix!(nano); "nK", "nanokelvin", "nanokelvins";
    picokelvin: prefix!(pico); "pK", "picokelvin", "picokelvins";
    femtokelvin: prefix!(femto); "fK", "femtokelvin", "femtokelvins";
    attokelvin: prefix!(atto); "aK", "attokelvin", "attokelvins";
    zeptokelvin: prefix!(zepto); "zK", "zeptokelvin", "zeptokelvins";
    yoctokelvin: prefix!(yocto); "yK", "yoctokelvin", "yoctokelvins";
    degree_celsius: 1.0_E0; "°C", "degree Celsius", "degrees Celsius";
    degree_fahrenheit: 5.0_E0 / 9.0_E0; "°F", "degree Fahrenheit", "degrees Fahrenheit";
    degree_rankine: 5.0_E0 / 9.0_E0; "°R", "degree Rankine", "degrees Rankine";
}

quantity! {
    /// Thermal conductance (base unit watt per kelvin, kg · m² · s⁻³ · K⁻¹).
    thermal_conductance: ThermalConductance = Quantity<m<2, kg<1, s<-3, K<-1>>>>>;
    yottagram_meter_squared_per_second_cubed_kelvin: prefix!(yotta) / prefix!(kilo); "Yg · m²/(s³ · K)", "yottagram meter squared per second cubed kelvin", "yottagrams meter squared per second cubed kelvin";
    zettagram_meter_squared_per_second_cubed_kelvin: prefix!(zetta) / prefix!(kilo); "Zg · m²/(s³ · K)", "zettagram meter squared per second cubed kelvin", "zettagrams meter squared per second cubed kelvin";
    exagram_meter_squared_per_second_cubed_kelvin: prefix!(exa) / prefix!(kilo); "Eg · m²/(s³ · K)", "exagram meter squared per second cubed kelvin", "exagrams meter squared per second cubed kelvin";
    petagram_meter_squared_per_second_cubed_kelvin: prefix!(peta) / prefix!(kilo); "Pg · m²/(s³ · K)", "petagram meter squared per second cubed kelvin", "petagrams meter squared per second cubed kelvin";
    teragram_meter_squared_per_second_cubed_kelvin: prefix!(tera) / prefix!(kilo); "Tg · m²/(s³ · K)", "teragram meter squared per second cubed kelvin", "teragrams meter squared per second cubed kelvin";
    gigagram_meter_squared_per_second_cubed_kelvin: prefix!(giga) / prefix!(kilo); "Gg · m²/(s³ · K)", "gigagram meter squared per second cubed kelvin", "gigagrams meter squared per second cubed kelvin";
    megagram_meter_squared_per_second_cubed_kelvin: prefix!(mega) / prefix!(kilo); "Mg · m²/(s³ · K)", "megagram meter squared per second cubed kelvin", "megagrams meter squared per second cubed kelvin";
    kilogram_meter_squared_per_second_cubed_kelvin: prefix!(kilo) / prefix!(kilo); "kg · m²/(s³ · K)", "kilogram meter squared per second cubed kelvin", "kilograms meter squared per second cubed kelvin";
    hectogram_meter_squared_per_second_cubed_kelvin: prefix!(hecto) / prefix!(kilo); "hg · m²/(s³ · K)", "hectogram meter squared per second cubed kelvin", "hectograms meter squared per second cubed kelvin";
    decagram_meter_squared_per_second_cubed_kelvin: prefix!(deca) / prefix!(kilo); "dag · m²/(s³ · K)", "decagram meter squared per second cubed kelvin", "decagrams meter squared per second cubed kelvin";
    gram_meter_squared_per_second_cubed_kelvin: prefix!(none) / prefix!(kilo); "g · m²/(s³ · K)", "gram meter squared per second cubed kelvin", "grams meter squared per second cubed kelvin";
    decigram_meter_squared_per_second_cubed_kelvin: prefix!(deci) / prefix!(kilo); "dg · m²/(s³ · K)", "decigram meter squared per second cubed kelvin", "decigrams meter squared per second cubed kelvin";
    centigram_meter_squared_per_second_cubed_kelvin: prefix!(centi) / prefix!(kilo); "cg · m²/(s³ · K)", "centigram meter squared per second cubed kelvin", "centigrams meter squared per second cubed kelvin";
    milligram_meter_squared_per_second_cubed_kelvin: prefix!(milli) / prefix!(kilo); "mg · m²/(s³ · K)", "milligram meter squared per second cubed kelvin", "milligrams meter squared per second cubed kelvin";
    microgram_meter_squared_per_second_cubed_kelvin: prefix!(micro) / prefix!(kilo); "µg · m²/(s³ · K)", "microgram meter squared per second cubed kelvin", "micrograms meter squared per second cubed kelvin";
    nanogram_meter_squared_per_second_cubed_kelvin: prefix!(nano) / prefix!(kilo); "ng · m²/(s³ · K)", "nanogram meter squared per second cubed kelvin", "nanograms meter squared per second cubed kelvin";
    picogram_meter_squared_per_second_cubed_kelvin: prefix!(pico) / prefix!(kilo); "pg · m²/(s³ · K)", "picogram meter squared per second cubed kelvin", "picograms meter squared per second cubed kelvin";
    femtogram_meter_squared_per_second_cubed_kelvin: prefix!(femto) / prefix!(kilo); "fg · m²/(s³ · K)", "femtogram meter squared per second cubed kelvin", "femtograms meter squared per second cubed kelvin";
    attogram_meter_squared_per_second_cubed_kelvin: prefix!(atto) / prefix!(kilo); "ag · m²/(s³ · K)", "attogram meter squared per second cubed kelvin", "attograms meter squared per second cubed kelvin";
    zeptogram_meter_squared_per_second_cubed_kelvin: prefix!(zepto) / prefix!(kilo); "zg · m²/(s³ · K)", "zeptogram meter squared per second cubed kelvin", "zeptograms meter squared per second cubed kelvin";
    yoctogram_meter_squared_per_second_cubed_kelvin: prefix!(yocto) / prefix!(kilo); "yg · m²/(s³ · K)", "yoctogram meter squared per second cubed kelvin", "yoctograms meter squared per second cubed kelvin";
    yottawatt_per_kelvin: prefix!(yotta); "YW/K", "yottawatt per kelvin", "yottawatts per kelvin";
    zettawatt_per_kelvin: prefix!(zetta); "ZW/K", "zettawatt per kelvin", "zettawatts per kelvin";
    exawatt_per_kelvin: prefix!(exa); "EW/K", "exawatt per kelvin", "exawatts per kelvin";
    petawatt_per_kelvin: prefix!(peta); "PW/K", "petawatt per kelvin", "petawatts per kelvin";
    terawatt_per_kelvin: prefix!(tera); "TW/K", "terawatt per kelvin", "terawatts per kelvin";
    gigawatt_per_kelvin: prefix!(giga); "GW/K", "gigawatt per kelvin", "gigawatts per kelvin";
    megawatt_per_kelvin: prefix!(mega); "MW/K", "megawatt per kelvin", "megawatts per kelvin";
    kilowatt_per_kelvin: prefix!(kilo); "kW/K", "kilowatt per kelvin", "kilowatts per kelvin";
    hectowatt_per_kelvin: prefix!(hecto); "hW/K", "hectowatt per kelvin", "hectowatts per kelvin";
    decawatt_per_kelvin: prefix!(deca); "daW/K", "decawatt per kelvin", "decawatts per kelvin";
    watt_per_kelvin: prefix!(none); "W/K", "watt per kelvin", "watts per kelvin";
    deciwatt_per_kelvin: prefix!(deci); "dW/K", "deciwatt per kelvin", "deciwatts per kelvin";
    centiwatt_per_kelvin: prefix!(centi); "cW/K", "centiwatt per kelvin", "centiwatts per kelvin";
    milliwatt_per_kelvin: prefix!(milli); "mW/K", "milliwatt per kelvin", "milliwatts per kelvin";
    microwatt_per_kelvin: prefix!(micro); "µW/K", "microwatt per kelvin", "microwatts per kelvin";
    nanowatt_per_kelvin: prefix!(nano); "nW/K", "nanowatt per kelvin", "nanowatts per kelvin";
    picowatt_per_kelvin: prefix!(pico); "pW/K", "picowatt per kelvin", "picowatts per kelvin";
    femtowatt_per_kelvin: prefix!(femto); "fW/K", "femtowatt per kelvin", "femtowatts per kelvin";
    attowatt_per_kelvin: prefix!(atto); "aW/K", "attowatt per kelvin", "attowatts per kelvin";
    zeptowatt_per_kelvin: prefix!(zepto); "zW/K", "zeptowatt per kelvin", "zeptowatts per kelvin";
    yoctowatt_per_kelvin: prefix!(yocto); "yW/K", "yoctowatt per kelvin", "yoctowatts per kelvin";
    kilogram_meter_squared_per_second_cubed_degree_celsius: prefix!(kilo) / prefix!(kilo); "kg · m²/(s³ · °C)", "kilogram meter squared per second cubed degree Celsius", "kilograms meter squared per second cubed degree Celsius";
    kilowatt_per_degree_celsius: prefix!(kilo); "kW/°C", "kilowatt per degree Celsius", "kilowatts per degree Celsius";
    watt_per_degree_celsius: prefix!(none); "W/°C", "watt per degree Celsius", "watts per degree Celsius";
    milliwatt_per_degree_celsius: prefix!(milli); "mW/°C", "milliwatt per degree Celsius", "milliwatts per degree Celsius";
}

quantity! {
    /// Thermal conductivity (base unit watt per meter kelvin, kg · m · s⁻³ · K⁻¹).
    thermal_conductivity: ThermalConductivity = Quantity<m<1, kg<1, s<-3, K<-1>>>>>;
    yottagram_meter_per_second_cubed_kelvin: prefix!(yotta) / prefix!(kilo); "Yg · m/(s³ · K)", "yottagram meter per second cubed kelvin", "yottagrams meter per second cubed kelvin";
    zettagram_meter_per_second_cubed_kelvin: prefix!(zetta) / prefix!(kilo); "Zg · m/(s³ · K)", "zettagram meter per second cubed kelvin", "zettagrams meter per second cubed kelvin";
    exagram_meter_per_second_cubed_kelvin: prefix!(exa) / prefix!(kilo); "Eg · m/(s³ · K)", "exagram meter per second cubed kelvin", "exagrams meter per second cubed kelvin";
    petagram_meter_per_second_cubed_kelvin: prefix!(peta) / prefix!(kilo); "Pg · m/(s³ · K)", "petagram meter per second cubed kelvin", "petagrams meter per second cubed kelvin";
    teragram_meter_per_second_cubed_kelvin: prefix!(tera) / prefix!(kilo); "Tg · m/(s³ · K)", "teragram meter per second cubed kelvin", "teragrams meter per second cubed kelvin";
    gigagram_meter_per_second_cubed_kelvin: prefix!(giga) / prefix!(kilo); "Gg · m/(s³ · K)", "gigagram meter per second cubed kelvin", "gigagrams meter per second cubed kelvin";
    megagram_meter_per_second_cubed_kelvin: prefix!(mega) / prefix!(kilo); "Mg · m/(s³ · K)", "megagram meter per second cubed kelvin", "megagrams meter per second cubed kelvin";
    kilogram_meter_per_second_cubed_kelvin: prefix!(kilo) / prefix!(kilo); "kg · m/(s³ · K)", "kilogram meter per second cubed kelvin", "kilograms meter per second cubed kelvin";
    hectogram_meter_per_second_cubed_kelvin: prefix!(hecto) / prefix!(kilo); "hg · m/(s³ · K)", "hectogram meter per second cubed kelvin", "hectograms meter per second cubed kelvin";
    decagram_meter_per_second_cubed_kelvin: prefix!(deca) / prefix!(kilo); "dag · m/(s³ · K)", "decagram meter per second cubed kelvin", "decagrams meter per second cubed kelvin";
    gram_meter_per_second_cubed_kelvin: prefix!(none) / prefix!(kilo); "g · m/(s³ · K)", "gram meter per second cubed kelvin", "grams meter per second cubed kelvin";
    decigram_meter_per_second_cubed_kelvin: prefix!(deci) / prefix!(kilo); "dg · m/(s³ · K)", "decigram meter per second cubed kelvin", "decigrams meter per second cubed kelvin";
    centigram_meter_per_second_cubed_kelvin: prefix!(centi) / prefix!(kilo); "cg · m/(s³ · K)", "centigram meter per second cubed kelvin", "centigrams meter per second cubed kelvin";
    milligram_meter_per_second_cubed_kelvin: prefix!(milli) / prefix!(kilo); "mg · m/(s³ · K)", "milligram meter per second cubed kelvin", "milligrams meter per second cubed kelvin";
    microgram_meter_per_second_cubed_kelvin: prefix!(micro) / prefix!(kilo); "µg · m/(s³ · K)", "microgram meter per second cubed kelvin", "micrograms meter per second cubed kelvin";
    nanogram_meter_per_second_cubed_kelvin: prefix!(nano) / prefix!(kilo); "ng · m/(s³ · K)", "nanogram meter per second cubed kelvin", "nanograms meter per second cubed kelvin";
    picogram_meter_per_second_cubed_kelvin: prefix!(pico) / prefix!(kilo); "pg · m/(s³ · K)", "picogram meter per second cubed kelvin", "picograms meter per second cubed kelvin";
    femtogram_meter_per_second_cubed_kelvin: prefix!(femto) / prefix!(kilo); "fg · m/(s³ · K)", "femtogram meter per second cubed kelvin", "femtograms meter per second cubed kelvin";
    attogram_meter_per_second_cubed_kelvin: prefix!(atto) / prefix!(kilo); "ag · m/(s³ · K)", "attogram meter per second cubed kelvin", "attograms meter per second cubed kelvin";
    zeptogram_meter_per_second_cubed_kelvin: prefix!(zepto) / prefix!(kilo); "zg · m/(s³ · K)", "zeptogram meter per second cubed kelvin", "zeptograms meter per second cubed kelvin";
    yoctogram_meter_per_second_cubed_kelvin: prefix!(yocto) / prefix!(kilo); "yg · m/(s³ · K)", "yoctogram meter per second cubed kelvin", "yoctograms meter per second cubed kelvin";
    yottawatt_per_meter_kelvin: prefix!(yotta); "YW/(m · K)", "yottawatt per meter kelvin", "yottawatts per meter kelvin";
    zettawatt_per_meter_kelvin: prefix!(zetta); "ZW/(m · K)", "zettawatt per meter kelvin", "zettawatts per meter kelvin";
    exawatt_per_meter_kelvin: prefix!(exa); "EW/(m · K)", "exawatt per meter kelvin", "exawatts per meter kelvin";
    petawatt_per_meter_kelvin: prefix!(peta); "PW/(m · K)", "petawatt per meter kelvin", "petawatts per meter kelvin";
    terawatt_per_meter_kelvin: prefix!(tera); "TW/(m · K)", "terawatt per meter kelvin", "terawatts per meter kelvin";
    gigawatt_per_meter_kelvin: prefix!(giga); "GW/(m · K)", "gigawatt per meter kelvin", "gigawatts per meter kelvin";
    megawatt_per_meter_kelvin: prefix!(mega); "MW/(m · K)", "megawatt per meter kelvin", "megawatts per meter kelvin";
    kilowatt_per_meter_kelvin: prefix!(kilo); "kW/(m · K)", "kilowatt per meter kelvin", "kilowatts per meter kelvin";
    hectowatt_per_meter_kelvin: prefix!(hecto); "hW/(m · K)", "hectowatt per meter kelvin", "hectowatts per meter kelvin";
    decawatt_per_meter_kelvin: prefix!(deca); "daW/(m · K)", "decawatt per meter kelvin", "decawatts per meter kelvin";
    watt_per_meter_kelvin: prefix!(none); "W/(m · K)", "watt per meter kelvin", "watts per meter kelvin";
    deciwatt_per_meter_kelvin: prefix!(deci); "dW/(m · K)", "deciwatt per meter kelvin", "deciwatts per meter kelvin";
    centiwatt_per_meter_kelvin: prefix!(centi); "cW/(m · K)", "centiwatt per meter kelvin", "centiwatts per meter kelvin";
    milliwatt_per_meter_kelvin: prefix!(milli); "mW/(m · K)", "milliwatt per meter kelvin", "milliwatts per meter kelvin";
    microwatt_per_meter_kelvin: prefix!(micro); "µW/(m · K)", "microwatt per meter kelvin", "microwatts per meter kelvin";
    nanowatt_per_meter_kelvin: prefix!(nano); "nW/(m · K)", "nanowatt per meter kelvin", "nanowatts per meter kelvin";
    picowatt_per_meter_kelvin: prefix!(pico); "pW/(m · K)", "picowatt per meter kelvin", "picowatts per meter kelvin";
    femtowatt_per_meter_kelvin: prefix!(femto); "fW/(m · K)", "femtowatt per meter kelvin", "femtowatts per meter kelvin";
    attowatt_per_meter_kelvin: prefix!(atto); "aW/(m · K)", "attowatt per meter kelvin", "attowatts per meter kelvin";
    zeptowatt_per_meter_kelvin: prefix!(zepto); "zW/(m · K)", "zeptowatt per meter kelvin", "zeptowatts per meter kelvin";
    yoctowatt_per_meter_kelvin: prefix!(yocto); "yW/(m · K)", "yoctowatt per meter kelvin", "yoctowatts per meter kelvin";
    kilogram_meter_per_second_cubed_degree_celsius: prefix!(kilo) / prefix!(kilo); "kg · m/(s³ · °C)", "kilogram meter per second cubed degree celsius", "kilograms meter per second cubed degree celsius";
    kilowatt_per_meter_degree_celsius: prefix!(kilo); "kW/(m · °C)", "kilowatt per meter degree celsius", "kilowatts per meter degree celsius";
    watt_per_meter_degree_celsius: prefix!(none); "W/(m · °C)", "watt per meter degree celsius", "watts per meter degree celsius";
    milliwatt_per_meter_degree_celsius: prefix!(milli); "mW/(m · °C)", "milliwatt per meter degree celsius", "milliwatts per meter degree celsius";
}

quantity! {
    /// Thermal resistance (base unit kelvin per watt, kg⁻¹ · m⁻² · s³ · K).
    thermal_resistance: ThermalResistance = Quantity<m<-2, kg<-1, s<3, K>>>>;
    kelvin_per_yottawatt: prefix!(none) / prefix!(yotta); "K/YW", "kelvin per yottawatt", "kelvins per yottawatt";
    kelvin_per_zettawatt: prefix!(none) / prefix!(zetta); "K/ZW", "kelvin per zettawatt", "kelvins per zettawatt";
    kelvin_per_exawatt: prefix!(none) / prefix!(exa); "K/EW", "kelvin per exawatt", "kelvins per exawatt";
    kelvin_per_petawatt: prefix!(none) / prefix!(peta); "K/PW", "kelvin per petawatt", "kelvins per petawatt";
    kelvin_per_terawatt: prefix!(none) / prefix!(tera); "K/TW", "kelvin per terawatt", "kelvins per terawatt";
    kelvin_per_gigawatt: prefix!(none) / prefix!(giga); "K/GW", "kelvin per gigawatt", "kelvins per gigawatt";
    kelvin_per_megawatt: prefix!(none) / prefix!(mega); "K/MW", "kelvin per megawatt", "kelvins per megawatt";
    kelvin_per_kilowatt: prefix!(none) / prefix!(kilo); "K/kW", "kelvin per kilowatt", "kelvins per kilowatt";
    kelvin_per_hectowatt: prefix!(none) / prefix!(hecto); "K/hW", "kelvin per hectowatt", "kelvins per hectowatt";
    kelvin_per_decawatt: prefix!(none) / prefix!(deca); "K/daW", "kelvin per decawatt", "kelvins per decawatt";
    kelvin_per_watt: prefix!(none) / prefix!(none); "K/W", "kelvin per watt", "kelvins per watt";
    kelvin_per_deciwatt: prefix!(none) / prefix!(deci); "K/dW", "kelvin per deciwatt", "kelvins per deciwatt";
    kelvin_per_centiwatt: prefix!(none) / prefix!(centi); "K/cW", "kelvin per centiwatt", "kelvins per centiwatt";
    kelvin_per_milliwatt: prefix!(none) / prefix!(milli); "K/mW", "kelvin per milliwatt", "kelvins per milliwatt";
    kelvin_per_microwatt: prefix!(none) / prefix!(micro); "K/µW", "kelvin per microwatt", "kelvins per microwatt";
    kelvin_per_nanowatt: prefix!(none) / prefix!(nano); "K/nW", "kelvin per nanowatt", "kelvins per nanowatt";
    kelvin_per_picowatt: prefix!(none) / prefix!(pico); "K/pW", "kelvin per picowatt", "kelvins per picowatt";
    kelvin_per_femtowatt: prefix!(none) / prefix!(femto); "K/fW", "kelvin per femtowatt", "kelvins per femtowatt";
    kelvin_per_attowatt: prefix!(none) / prefix!(atto); "K/aW", "kelvin per attowatt", "kelvins per attowatt";
    kelvin_per_zeptowatt: prefix!(none) / prefix!(zepto); "K/zW", "kelvin per zeptowatt", "kelvins per zeptowatt";
    kelvin_per_yoctowatt: prefix!(none) / prefix!(yocto); "K/yW", "kelvin per yoctowatt", "kelvins per yoctowatt";
}

quantity! {
    /// Thermodynamic temperature (base unit kelvin, K).
    thermodynamic_temperature: ThermodynamicTemperature = Quantity<K, TemperatureKind>;
    yottakelvin: prefix!(yotta); "YK", "yottakelvin", "yottakelvins";
    zettakelvin: prefix!(zetta); "ZK", "zettakelvin", "zettakelvins";
    exakelvin: prefix!(exa); "EK", "exakelvin", "exakelvins";
    petakelvin: prefix!(peta); "PK", "petakelvin", "petakelvins";
    terakelvin: prefix!(tera); "TK", "terakelvin", "terakelvins";
    gigakelvin: prefix!(giga); "GK", "gigakelvin", "gigakelvins";
    megakelvin: prefix!(mega); "MK", "megakelvin", "megakelvins";
    kilokelvin: prefix!(kilo); "kK", "kilokelvin", "kilokelvins";
    hectokelvin: prefix!(hecto); "hK", "hectokelvin", "hectokelvins";
    decakelvin: prefix!(deca); "daK", "decakelvin", "decakelvins";
    kelvin: prefix!(none); "K", "kelvin", "kelvins";
    decikelvin: prefix!(deci); "dK", "decikelvin", "decikelvins";
    centikelvin: prefix!(centi); "cK", "centikelvin", "centikelvins";
    millikelvin: prefix!(milli); "mK", "millikelvin", "millikelvins";
    microkelvin: prefix!(micro); "µK", "microkelvin", "microkelvins";
    nanokelvin: prefix!(nano); "nK", "nanokelvin", "nanokelvins";
    picokelvin: prefix!(pico); "pK", "picokelvin", "picokelvins";
    femtokelvin: prefix!(femto); "fK", "femtokelvin", "femtokelvins";
    attokelvin: prefix!(atto); "aK", "attokelvin", "attokelvins";
    zeptokelvin: prefix!(zepto); "zK", "zeptokelvin", "zeptokelvins";
    yoctokelvin: prefix!(yocto); "yK", "yoctokelvin", "yoctokelvins";
    degree_celsius: 1.0_E0, 273.15_E0; "°C", "degree Celsius", "degrees Celsius";
    degree_fahrenheit: 5.0_E0 / 9.0_E0, 459.67_E0; "°F", "degree Fahrenheit", "degrees Fahrenheit";
    degree_rankine: 5.0_E0 / 9.0_E0; "°R", "degree Rankine", "degrees Rankine";
}

quantity! {
    /// Time (base unit second, s).
    time: Time = Quantity<s>;
    yottasecond: prefix!(yotta); "Ys", "yottasecond", "yottaseconds";
    zettasecond: prefix!(zetta); "Zs", "zettasecond", "zettaseconds";
    exasecond: prefix!(exa); "Es", "exasecond", "exaseconds";
    petasecond: prefix!(peta); "Ps", "petasecond", "petaseconds";
    terasecond: prefix!(tera); "Ts", "terasecond", "teraseconds";
    gigasecond: prefix!(giga); "Gs", "gigasecond", "gigaseconds";
    megasecond: prefix!(mega); "Ms", "megasecond", "megaseconds";
    kilosecond: prefix!(kilo); "ks", "kilosecond", "kiloseconds";
    hectosecond: prefix!(hecto); "hs", "hectosecond", "hectoseconds";
    decasecond: prefix!(deca); "das", "decasecond", "decaseconds";
    second: prefix!(none); "s", "second", "seconds";
    decisecond: prefix!(deci); "ds", "decisecond", "deciseconds";
    centisecond: prefix!(centi); "cs", "centisecond", "centiseconds";
    millisecond: prefix!(milli); "ms", "millisecond", "milliseconds";
    microsecond: prefix!(micro); "µs", "microsecond", "microseconds";
    nanosecond: prefix!(nano); "ns", "nanosecond", "nanoseconds";
    picosecond: prefix!(pico); "ps", "picosecond", "picoseconds";
    femtosecond: prefix!(femto); "fs", "femtosecond", "femtoseconds";
    attosecond: prefix!(atto); "as", "attosecond", "attoseconds";
    zeptosecond: prefix!(zepto); "zs", "zeptosecond", "zeptoseconds";
    yoctosecond: prefix!(yocto); "ys", "yoctosecond", "yoctoseconds";
    second_sidereal: 9.972_696_E-1; "s (sidereal)", "second (sidereal)", "seconds (sidereal)";
    day: 8.64_E4; "d", "day", "days";
    day_sidereal: 8.616_409_E4; "d (sidereal)", "day (sidereal)", "days (sidereal)";
    hour: 3.6_E3; "h", "hour", "hours";
    hour_sidereal: 3.590_170_E3; "h (sidereal)", "hour (sidereal)", "hours (sidereal)";
    minute: 6.0_E1; "min", "minute", "minutes";
    shake: 1.0_E-8; "10.0 ns", "shake", "shakes";
    year: 3.1536_E7; "a", "year", "years";
    year_sidereal: 3.155_815_E7; "a (sidereal)", "year (sidereal)", "years (sidereal)";
    year_tropical: 3.155_693_E7; "a (tropical)", "year (tropical)", "years (tropical)";
}

quantity! {
    /// Torque (aka moment of force) (base unit newton meter, kg · m² · s⁻²).
    ///     /// Torque is a moment, the product of distance and force. Moments are inherently dependent on
    /// the distance from a fixed reference point. This library does not capture this dependency.
    /// As a consequence, there are *no compile time guarantees that only moments of the same frame
    /// can be combined*.
    torque: Torque = Quantity<m<2, kg<1, s<-2>>>, AngleKind>;
    yottanewton_meter: prefix!(yotta); "YN · m", "yottanewton meter", "yottanewton meters";
    zettanewton_meter: prefix!(zetta); "ZN · m", "zettanewton meter", "zettanewton meters";
    exanewton_meter: prefix!(exa); "EN · m", "exanewton meter", "exanewton meters";
    petanewton_meter: prefix!(peta); "PN · m", "petanewton meter", "petanewton meters";
    teranewton_meter: prefix!(tera); "TN · m", "teranewton meter", "teranewton meters";
    giganewton_meter: prefix!(giga); "GN · m", "giganewton meter", "giganewton meters";
    meganewton_meter: prefix!(mega); "MN · m", "meganewton meter", "meganewton meters";
    kilonewton_meter: prefix!(kilo); "kN · m", "kilonewton meter", "kilonewton meters";
    hectonewton_meter: prefix!(hecto); "hN · m", "hectonewton meter", "hectonewton meters";
    decanewton_meter: prefix!(deca); "daN · m", "decanewton meter", "decanewton meters";
    newton_meter: prefix!(none); "N · m", "newton meter", "newton meters";
    decinewton_meter: prefix!(deci); "dN · m", "decinewton meter", "decinewton meters";
    centinewton_meter: prefix!(centi); "cN · m", "centinewton meter", "centinewton meters";
    millinewton_meter: prefix!(milli); "mN · m", "millinewton meter", "millinewton meters";
    micronewton_meter: prefix!(micro); "µN · m", "micronewton meter", "micronewton meters";
    nanonewton_meter: prefix!(nano); "nN · m", "nanonewton meter", "nanonewton meters";
    piconewton_meter: prefix!(pico); "pN · m", "piconewton meter", "piconewton meters";
    femtonewton_meter: prefix!(femto); "fN · m", "femtonewton meter", "femtonewton meters";
    attonewton_meter: prefix!(atto); "aN · m", "attonewton meter", "attonewton meters";
    zeptonewton_meter: prefix!(zepto); "zN · m", "zeptonewton meter", "zeptonewton meters";
    yoctonewton_meter: prefix!(yocto); "yN · m", "yoctonewton meter", "yoctonewton meters";
    newton_yottameter: prefix!(yotta); "N · Ym", "newton yottameter", "newton yottameters";
    newton_zettameter: prefix!(zetta); "N · Zm", "newton zettameter", "newton zettameters";
    newton_exameter: prefix!(exa); "N · Em", "newton exameter", "newton exameters";
    newton_petameter: prefix!(peta); "N · Pm", "newton petameter", "newton petameters";
    newton_terameter: prefix!(tera); "N · Tm", "newton terameter", "newton terameters";
    newton_gigameter: prefix!(giga); "N · Gm", "newton gigameter", "newton gigameters";
    newton_megameter: prefix!(mega); "N · Mm", "newton megameter", "newton megameters";
    newton_kilometer: prefix!(kilo); "N · km", "newton kilometer", "newton kilometers";
    newton_hectometer: prefix!(hecto); "N · hm", "newton hectometer", "newton hectometers";
    newton_decameter: prefix!(deca); "N · dam", "newton decameter", "newton decameters";
    newton_decimeter: prefix!(deci); "N · dm", "newton decimeter", "newton decimeters";
    newton_centimeter: prefix!(centi); "N · cm", "newton centimeter", "newton centimeters";
    newton_millimeter: prefix!(milli); "N · mm", "newton millimeter", "newton millimeters";
    newton_micrometer: prefix!(micro); "N · µm", "newton micrometer", "newton micrometers";
    newton_nanometer: prefix!(nano); "N · nm", "newton nanometer", "newton nanometers";
    newton_picometer: prefix!(pico); "N · pm", "newton picometer", "newton picometers";
    newton_femtometer: prefix!(femto); "N · fm", "newton femtometer", "newton femtometers";
    newton_attometer: prefix!(atto); "N · am", "newton attometer", "newton attometers";
    newton_zeptometer: prefix!(zepto); "N · zm", "newton zeptometer", "newton zeptometers";
    newton_yoctometer: prefix!(yocto); "N · ym", "newton yoctometer", "newton yoctometers";
    dyne_meter: 1.0_E-5; "dyn · m", "dyne meter", "dyne meters";
    dyne_centimeter: 1.0_E-7; "dyn · cm", "dyne centimeter", "dyne centimeters";
    kilogram_force_meter: 9.806_65_E0; "kgf · m", "kilogram-force meter", "kilogram-force meters";
    ounce_force_inch: 7.061_553_06_E-3; "ozf · in", "ounce-force inch", "ounces-force inches";
    pound_force_foot: 1.355_818_065_6_E0; "lbf · ft", "pound-force foot", "pounds-force feet";
    pound_force_inch: 1.129_848_388_E-1; "lbf · in", "pound-force inch", "pounds-force inches";
}

quantity! {
    /// Velocity (base unit meter per second, m · s⁻¹).
    velocity: Velocity = Quantity<m<1, s<-1>>>;
    yottameter_per_second: prefix!(yotta); "Ym/s", "yottameter per second", "yottameters per second";
    zettameter_per_second: prefix!(zetta); "Zm/s", "zettameter per second", "zettameters per second";
    exameter_per_second: prefix!(exa); "Em/s", "exameter per second", "exameters per second";
    petameter_per_second: prefix!(peta); "Pm/s", "petameter per second", "petameters per second";
    terameter_per_second: prefix!(tera); "Tm/s", "terameter per second", "terameters per second";
    gigameter_per_second: prefix!(giga); "Gm/s", "gigameter per second", "gigameters per second";
    megameter_per_second: prefix!(mega); "Mm/s", "megameter per second", "megameters per second";
    kilometer_per_second: prefix!(kilo); "km/s", "kilometer per second", "kilometers per second";
    hectometer_per_second: prefix!(hecto); "hm/s", "hectometer per second", "hectometers per second";
    decameter_per_second: prefix!(deca); "dam/s", "decameter per second", "decameters per second";
    meter_per_second: prefix!(none); "m/s", "meter per second", "meters per second";
    decimeter_per_second: prefix!(deci); "dm/s", "decimeter per second", "decimeters per second";
    centimeter_per_second: prefix!(centi); "cm/s", "centimeter per second", "centimeters per second";
    millimeter_per_second: prefix!(milli); "mm/s", "millimeter per second", "millimeters per second";
    micrometer_per_second: prefix!(micro); "µm/s", "micrometer per second", "micrometers per second";
    nanometer_per_second: prefix!(nano); "nm/s", "nanometer per second", "nanometers per second";
    picometer_per_second: prefix!(pico); "pm/s", "picometer per second", "picometers per second";
    femtometer_per_second: prefix!(femto); "fm/s", "femtometer per second", "femtometers per second";
    attometer_per_second: prefix!(atto); "am/s", "attometer per second", "attometers per second";
    zeptometer_per_second: prefix!(zepto); "zm/s", "zeptometer per second", "zeptometers per second";
    yoctometer_per_second: prefix!(yocto); "ym/s", "yoctometer per second", "yoctometers per second";
    foot_per_hour: 8.466_666_666_666_667_E-5; "ft/h", "foot per hour", "feet per hour";
    foot_per_minute: 5.08_E-3; "ft/min", "foot per minute", "feet per minute";
    foot_per_second: 3.048_E-1; "ft/s", "foot per second", "feet per second";
    inch_per_second: 2.54_E-2; "in/s", "inch per second", "inches per second";
    inch_per_minute: 4.233_333_333_333_333_334_E-4; "in/min", "inch per minute", "inches per minute";
    kilometer_per_hour: 2.777_777_777_777_778_E-1; "km/h", "kilometer per hour", "kilometers per hour";
    knot: 5.144_444_444_444_445_E-1; "kn", "knot", "knots";
    mile_per_hour: 4.470_4_E-1; "mi/h", "mile per hour", "miles per hour";
    mile_per_minute: 2.682_24_E1; "mi/min", "mile per minute", "miles per minute";
    mile_per_second: 1.609_344_E3; "mi/s", "mile per second", "miles per second";
    millimeter_per_minute: 1.666_666_666_666_666_667_E-5; "mm/min", "millimeter per minute", "millimeters per minute";
    atomic_unit_of_velocity: 2.187_691_263_64_E6; "a₀ · Eₕ/ħ", "atomic unit of velocity", "atomic units of velocity";
    natural_unit_of_velocity: 299_792_458.0; "c", "natural unit of velocity", "natural units of velocity";
    speed_of_light_in_vacuum: 299_792_458.0; "c", "speed of light in vacuum", "speeds of light in vacuum";
}

quantity! {
    /// Volume (base unit cubic meter, m³).
    volume: Volume = Quantity<m<3>>;
    cubic_yottameter: prefix!(yotta) * prefix!(yotta) * prefix!(yotta); "Ym³", "cubic yottameter", "cubic yottameters";
    cubic_zettameter: prefix!(zetta) * prefix!(zetta) * prefix!(zetta); "Zm³", "cubic zettameter", "cubic zettameters";
    cubic_exameter: prefix!(exa) * prefix!(exa) * prefix!(exa); "Em³", "cubic exameter", "cubic exameters";
    cubic_petameter: prefix!(peta) * prefix!(peta) * prefix!(peta); "Pm³", "cubic petameter", "cubic petameters";
    cubic_terameter: prefix!(tera) * prefix!(tera) * prefix!(tera); "Tm³", "cubic terameter", "cubic terameters";
    cubic_gigameter: prefix!(giga) * prefix!(giga) * prefix!(giga); "Gm³", "cubic gigameter", "cubic gigameters";
    cubic_megameter: prefix!(mega) * prefix!(mega) * prefix!(mega); "Mm³", "cubic megameter", "cubic megameters";
    cubic_kilometer: prefix!(kilo) * prefix!(kilo) * prefix!(kilo); "km³", "cubic kilometer", "cubic kilometers";
    cubic_hectometer: prefix!(hecto) * prefix!(hecto) * prefix!(hecto); "hm³", "cubic hectometer", "cubic hectometers";
    cubic_decameter: prefix!(deca) * prefix!(deca) * prefix!(deca); "dam³", "cubic decameter", "cubic decameters";
    cubic_meter: prefix!(none); "m³", "cubic meter", "cubic meters";
    cubic_decimeter: prefix!(deci) * prefix!(deci) * prefix!(deci); "dm³", "cubic decimeter", "cubic decimeters";
    cubic_centimeter: prefix!(centi) * prefix!(centi) * prefix!(centi); "cm³", "cubic centimeter", "cubic centimeters";
    cubic_millimeter: prefix!(milli) * prefix!(milli) * prefix!(milli); "mm³", "cubic millimeter", "cubic millimeters";
    cubic_micrometer: prefix!(micro) * prefix!(micro) * prefix!(micro); "µm³", "cubic micrometer", "cubic micrometers";
    cubic_nanometer: prefix!(nano) * prefix!(nano) * prefix!(nano); "nm³", "cubic nanometer", "cubic nanometers";
    cubic_picometer: prefix!(pico) * prefix!(pico) * prefix!(pico); "pm³", "cubic picometer", "cubic picometers";
    cubic_femtometer: prefix!(femto) * prefix!(femto) * prefix!(femto); "fm³", "cubic femtometer", "cubic femtometers";
    cubic_attometer: prefix!(atto) * prefix!(atto) * prefix!(atto); "am³", "cubic attometer", "cubic attometers";
    cubic_zeptometer: prefix!(zepto) * prefix!(zepto) * prefix!(zepto); "zm³", "cubic zeptometer", "cubic zeptometers";
    cubic_yoctometer: prefix!(yocto) * prefix!(yocto) * prefix!(yocto); "ym³", "cubic yoctometer", "cubic yoctometers";
    acre_foot: 1.233_489_E3; "ac · ft", "acre-foot", "acre-feet";
    barrel: 1.589_873_E-1; "bbl", "barrel", "barrels";
    bushel: 3.523_907_E-2; "bu", "bushel", "bushels";
    cord: 3.624_556_E0; "cords", "cord", "cords";
    cubic_foot: 2.831_685_E-2; "ft³", "cubic foot", "cubic feet";
    cubic_inch: 1.638_706_E-5; "in³", "cubic inch", "cubic inches";
    cubic_mile: 4.168_182_E9; "mi³", "cubic mile", "cubic miles";
    cubic_yard: 7.645_549_E-1; "yd³", "cubic yard", "cubic yards";
    cup: 2.365_882_E-4; "cup", "cup", "cups";
    fluid_ounce: 2.957_353_E-5; "fl oz", "fluid ounce", "fluid ounces";
    fluid_ounce_imperial: 2.841_306_E-5; "fl oz (UK)", "Imperial fluid ounce", "Imperial fluid ounces";
    gallon_imperial: 4.546_09_E-3; "gal (UK)", "Imperial gallon", "Imperial gallons";
    gallon: 3.785_412_E-3; "gal", "gallon", "gallons";
    gill_imperial: 1.420_653_E-4; "gi (UK)", "Imperial gill", "Imperial gills";
    gill: 1.182_941_E-4; "gi", "gill", "gills";
    yottaliter: prefix!(milli) * prefix!(yotta); "YL", "yottaliter", "yottaliters";
    zettaliter: prefix!(milli) * prefix!(zetta); "ZL", "zettaliter", "zettaliters";
    exaliter: prefix!(milli) * prefix!(exa); "EL", "exaliter", "exaliters";
    petaliter: prefix!(milli) * prefix!(peta); "PL", "petaliter", "petaliters";
    teraliter: prefix!(milli) * prefix!(tera); "TL", "teraliter", "teraliters";
    gigaliter: prefix!(milli) * prefix!(giga); "GL", "gigaliter", "gigaliters";
    megaliter: prefix!(milli) * prefix!(mega); "ML", "megaliter", "megaliters";
    kiloliter: prefix!(milli) * prefix!(kilo); "kL", "kiloliter", "kiloliters";
    hectoliter: prefix!(milli) * prefix!(hecto); "hL", "hectoliter", "hectoliters";
    decaliter: prefix!(milli) * prefix!(deca); "daL", "decaliter", "decaliters";
    liter: prefix!(milli); "L", "liter", "liters";
    deciliter: prefix!(milli) * prefix!(deci); "dL", "deciliter", "deciliters";
    centiliter: prefix!(milli) * prefix!(centi); "cL", "centiliter", "centiliters";
    milliliter: prefix!(milli) * prefix!(milli); "mL", "milliliter", "milliliters";
    microliter: prefix!(milli) * prefix!(micro); "µL", "microliter", "microliters";
    nanoliter: prefix!(milli) * prefix!(nano); "nL", "nanoliter", "nanoliters";
    picoliter: prefix!(milli) * prefix!(pico); "pL", "picoliter", "picoliters";
    femtoliter: prefix!(milli) * prefix!(femto); "fL", "femtoliter", "femtoliters";
    attoliter: prefix!(milli) * prefix!(atto); "aL", "attoliter", "attoliters";
    zeptoliter: prefix!(milli) * prefix!(zepto); "zL", "zeptoliter", "zeptoliters";
    yoctoliter: prefix!(milli) * prefix!(yocto); "yL", "yoctoliter", "yoctoliters";
    peck: 8.809_768_E-3; "pk", "peck", "pecks";
    pint_dry: 5.506_105_E-4; "dry pt", "dry pint", "dry pints";
    pint_liquid: 4.731_765_E-4; "liq pt", "liquid pint", "liquid pints";
    quart_dry: 1.101_221_E-3; "dry qt", "dry quart", "dry quarts";
    quart_liquid: 9.463_529_E-4; "liq qt", "liquid quart", "liquid quarts";
    stere: 1.0_E0; "st", "stere", "steres";
    tablespoon: 1.478_676_E-5; "tbsp", "tablespoon", "tablespoons";
    teaspoon: 4.928_922_E-6; "tsp", "teaspoon", "teaspoons";
    register_ton: 2.831_685_E0; "RT", "register ton", "register tons";
    culeus: 5.186_867_2_E-1; "culeus", "culeus", "culei";
    amphora_quadrantal: 2.593_433_6_E-2; "amphora quadrantal", "amphora quadrantal", "amphorae quadrantal";
    urna: 1.296_716_8_E-2; "urna", "urna", "urnae";
    modius_castrensis: 1.296_716_8_E-2; "modius castrensis", "modius castrensis", "modii castrensis";
    modius: 8.644_778_666_666_66_E-3; "modius", "modius", "modii";
    semimodius: 4.322_389_333_333_33_E-3; "semimodius", "semimodius", "semimodii";
    congius: 3.241_792_E-3; "congius", "congius", "congii";
    sextarius: 5.402_986_666_666_67_E-4; "sextarius", "sextarius", "sextarii";
    hemina: 2.701_493_333_333_33_E-4; "hemina", "hemina", "heminae";
    quartarius: 1.350_746_666_666_67_E-4; "quartarius", "quartarius", "quartarii";
    acetabulum: 6.753_733_333_333_33_E-5; "acetabulum", "acetabulum", "acetabula";
    cyathus: 4.502_488_888_888_89_E-5; "cyathus", "cyathus", "cyathi";
    ligula: 1.125_622_222_222_222_2_E-5; "ligula", "ligula", "ligula";
}

quantity! {
    /// Volume rate (base unit cubic meter per second, m³ · s⁻¹).
    volume_rate: VolumeRate = Quantity<m<3, s<-1>>>;
    cubic_yottameter_per_second: prefix!(yotta) * prefix!(yotta) * prefix!(yotta); "Ym³/s", "cubic yottameter per second", "cubic yottameters per second";
    cubic_zettameter_per_second: prefix!(zetta) * prefix!(zetta) * prefix!(zetta); "Zm³/s", "cubic zettameter per second", "cubic zettameters per second";
    cubic_exameter_per_second: prefix!(exa) * prefix!(exa) * prefix!(exa); "Em³/s", "cubic exameter per second", "cubic exameters per second";
    cubic_petameter_per_second: prefix!(peta) * prefix!(peta) * prefix!(peta); "Pm³/s", "cubic petameter per second", "cubic petameters per second";
    cubic_terameter_per_second: prefix!(tera) * prefix!(tera) * prefix!(tera); "Tm³/s", "cubic terameter per second", "cubic terameters per second";
    cubic_gigameter_per_second: prefix!(giga) * prefix!(giga) * prefix!(giga); "Gm³/s", "cubic gigameter per second", "cubic gigameters per second";
    cubic_megameter_per_second: prefix!(mega) * prefix!(mega) * prefix!(mega); "Mm³/s", "cubic megameter per second", "cubic megameters per second";
    cubic_kilometer_per_second: prefix!(kilo) * prefix!(kilo) * prefix!(kilo); "km³/s", "cubic kilometer per second", "cubic kilometers per second";
    cubic_hectometer_per_second: prefix!(hecto) * prefix!(hecto) * prefix!(hecto); "hm³/s", "cubic hectometer per second", "cubic hectometers per second";
    cubic_decameter_per_second: prefix!(deca) * prefix!(deca) * prefix!(deca); "dam³/s", "cubic decameter per second", "cubic decameters per second";
    cubic_meter_per_second: prefix!(none); "m³/s", "cubic meter per second", "cubic meters per second";
    cubic_meter_per_minute: 1.0_E0 / 6.0_E1; "m³/min", "cubic meter per minute", "cubic meters per minute";
    cubic_meter_per_hour: 1.0_E0 / 3.6_E3; "m³/h", "cubic meter per hour", "cubic meters per hour";
    cubic_decimeter_per_second: prefix!(deci) * prefix!(deci) * prefix!(deci); "dm³/s", "cubic decimeter per second", "cubic decimeters per second";
    cubic_centimeter_per_second: prefix!(centi) * prefix!(centi) * prefix!(centi); "cm³/s", "cubic centimeter per second", "cubic centimeters per second";
    cubic_millimeter_per_second: prefix!(milli) * prefix!(milli) * prefix!(milli); "mm³/s", "cubic millimeter per second", "cubic millimeters per second";
    cubic_micrometer_per_second: prefix!(micro) * prefix!(micro) * prefix!(micro); "µm³/s", "cubic micrometer per second", "cubic micrometers per second";
    cubic_nanometer_per_second: prefix!(nano) * prefix!(nano) * prefix!(nano); "nm³/s", "cubic nanometer per second", "cubic nanometers per second";
    cubic_picometer_per_second: prefix!(pico) * prefix!(pico) * prefix!(pico); "pm³/s", "cubic picometer per second", "cubic picometers per second";
    cubic_femtometer_per_second: prefix!(femto) * prefix!(femto) * prefix!(femto); "fm³/s", "cubic femtometer per second", "cubic femtometers per second";
    cubic_attometer_per_second: prefix!(atto) * prefix!(atto) * prefix!(atto); "am³/s", "cubic attometer per second", "cubic attometers per second";
    cubic_zeptometer_per_second: prefix!(zepto) * prefix!(zepto) * prefix!(zepto); "zm³/s", "cubic zeptometer per second", "cubic zeptometers per second";
    cubic_yoctometer_per_second: prefix!(yocto) * prefix!(yocto) * prefix!(yocto); "ym³/s", "cubic yoctometer per second", "cubic yoctometers per second";
    yottaliter_per_second: prefix!(milli) * prefix!(yotta); "YL/s", "yottaliter per second", "yottaliters per second";
    zettaliter_per_second: prefix!(milli) * prefix!(zetta); "ZL/s", "zettaliter per second", "zettaliters per second";
    exaliter_per_second: prefix!(milli) * prefix!(exa); "EL/s", "exaliter per second", "exaliters per second";
    petaliter_per_second: prefix!(milli) * prefix!(peta); "PL/s", "petaliter per second", "petaliters per second";
    teraliter_per_second: prefix!(milli) * prefix!(tera); "TL/s", "teraliter per second", "teraliters per second";
    gigaliter_per_second: prefix!(milli) * prefix!(giga); "GL/s", "gigaliter per second", "gigaliters per second";
    megaliter_per_second: prefix!(milli) * prefix!(mega); "ML/s", "megaliter per second", "megaliters per second";
    kiloliter_per_second: prefix!(milli) * prefix!(kilo); "kL/s", "kiloliter per second", "kiloliters per second";
    hectoliter_per_second: prefix!(milli) * prefix!(hecto); "hL/s", "hectoliter per second", "hectoliters per second";
    decaliter_per_second: prefix!(milli) * prefix!(deca); "daL/s", "decaliter per second", "decaliters per second";
    liter_per_second: prefix!(milli); "L/s", "liter per second", "liters per second";
    deciliter_per_second: prefix!(milli) * prefix!(deci); "dL/s", "deciliter per second", "deciliters per second";
    centiliter_per_second: prefix!(milli) * prefix!(centi); "cL/s", "centiliter per second", "centiliters per second";
    milliliter_per_second: prefix!(milli) * prefix!(milli); "mL/s", "milliliter per second", "milliliters per second";
    microliter_per_second: prefix!(milli) * prefix!(micro); "µL/s", "microliter per second", "microliters per second";
    nanoliter_per_second: prefix!(milli) * prefix!(nano); "nL/s", "nanoliter per second", "nanoliters per second";
    picoliter_per_second: prefix!(milli) * prefix!(pico); "pL/s", "picoliter per second", "picoliters per second";
    femtoliter_per_second: prefix!(milli) * prefix!(femto); "fL/s", "femtoliter per second", "femtoliters per second";
    attoliter_per_second: prefix!(milli) * prefix!(atto); "aL/s", "attoliter per second", "attoliters per second";
    zeptoliter_per_second: prefix!(milli) * prefix!(zepto); "zL/s", "zeptoliter per second", "zeptoliters per second";
    yoctoliter_per_second: prefix!(milli) * prefix!(yocto); "yL/s", "yoctoliter per second", "yoctoliters per second";
    liter_per_minute: prefix!(milli) / 6.0_E1; "L/min", "liter per minute", "liters per minute";
    acre_foot_per_second: 1.233_489_E3; "ac · ft/s", "acre-foot per second", "acre-feet per second";
    barrel_per_second: 1.589_873_E-1; "bbl/s", "barrel per second", "barrels per second";
    bushel_per_second: 3.523_907_E-2; "bu/s", "bushel per second", "bushels per second";
    cord_per_second: 3.624_556_E0; "cords/s", "cord per second", "cords per second";
    cubic_foot_per_second: 2.831_685_E-2; "ft³/s", "cubic foot per second", "cubic feet per second";
    cubic_foot_per_minute: 2.831_685_E-2 / 6.0_E1; "ft³/min", "cubic foot per minute", "cubic feet per minute";
    cubic_inch_per_second: 1.638_706_E-5; "in³/s", "cubic inch per second", "cubic inches per second";
    cubic_inch_per_minute: 1.638_706_E-5 / 6.0_E1; "in³/min", "cubic inch per minute", "cubic inches per minute";
    cubic_mile_per_second: 4.168_182_E9; "mi³/s", "cubic mile per second", "cubic miles per second";
    cubic_yard_per_second: 7.645_549_E-1; "yd³/s", "cubic yard per second", "cubic yards per second";
    cubic_yard_per_minute: 7.645_549_E-1 / 6.0_E1; "yd³/min", "cubic yard per minute", "cubic yards per minute";
    cup_per_second: 2.365_882_E-4; "cup/s", "cup per second", "cups per second";
    fluid_ounce_per_second: 2.957_353_E-5; "fl oz/s", "fluid ounce per second", "fluid ounces per second";
    fluid_ounce_imperial_per_second: 2.841_306_E-5; "fl oz (UK)/s", "Imperial fluid ounce per second", "Imperial fluid ounces per second";
    gallon_imperial_per_second: 4.546_09_E-3; "gal (UK)/s", "Imperial gallon per second", "Imperial gallons per second";
    gallon_per_second: 3.785_412_E-3; "gal/s", "gallon per second", "gallons per second";
    gallon_per_minute: 3.785_412_E-3 / 6.0_E1; "gal/min", "gallon per minute", "gallons per minute";
    gallon_per_day: 3.785_412_E-3 / 8.64_E4; "gal/d", "gallon per day", "gallons per day";
    gill_imperial_per_second: 1.420_653_E-4; "gi (UK)/s", "Imperial gill per second", "Imperial gills per second";
    gill_per_second: 1.182_941_E-4; "gi/s", "gill per second", "gills per second";
    peck_per_second: 8.809_768_E-3; "pk/s", "peck per second", "pecks per second";
    pint_dry_per_second: 5.506_105_E-4; "dry pt/s", "dry pint per second", "dry pints per second";
    pint_liquid_per_second: 4.731_765_E-4; "liq pt/s", "liquid pint per second", "liquid pints per second";
    quart_dry_per_second: 1.101_221_E-3; "dry qt/s", "dry quart per second", "dry quarts per second";
    quart_liquid_per_second: 9.463_529_E-4; "liq qt/s", "liquid quart per second", "liquid quarts per second";
    stere_per_second: 1.0_E0; "st/s", "stere per second", "steres per second";
    tablespoon_per_second: 1.478_676_E-5; "tbsp/s", "tablespoon per second", "tablespoons per second";
    teaspoon_per_second: 4.928_922_E-6; "tsp/s", "teaspoon per second", "teaspoons per second";
    register_ton_per_second: 2.831_685_E0; "RT/s", "register ton per second", "register tons per second";
}

quantity! {
    /// Volumetric density of states (base unit 1 / cubic meter joule, kg⁻¹ · m⁻⁵ · s²).
    volumetric_density_of_states: VolumetricDensityOfStates = Quantity<m<-5, kg<-1, s<2>>>, ConstituentConcentrationKind>;
    state_per_cubic_meter_joule: prefix!(none); "1/(m³ · J)", "state per cubic meter joule", "states per cubic meter joule";
    state_per_cubic_centimeter_joule: prefix!(none) / prefix!(centi) / prefix!(centi) / prefix!(centi); "1/(cm³ · J)", "state per cubic centimeter joule", "states per cubic centimeter joule";
    state_per_cubic_centimeter_electronvolt: prefix!(none) / prefix!(centi) / prefix!(centi) / prefix!(centi) / 1.602_176_634_E-19; "1/(cm³ · eV)", "state per cubic centimeter electronvolt", "states per cubic centimeter electronvolt";
}

quantity! {
    /// Volumetric heat capacity (base unit joule per cubic meter kelvin, m⁻¹ · kg · s⁻² · K⁻¹).
    volumetric_heat_capacity: VolumetricHeatCapacity = Quantity<m<-1, kg<1, s<-2, K<-1>>>>>;
    joule_per_cubic_meter_kelvin: prefix!(none); "J/(m³ · K)", "joule per cubic meter kelvin", "joules per cubic meter kelvin";
    calorie_per_cubic_meter_kelvin: 4.184_E0; "cal/(m³ · K)", "calorie per cubic meter kelvin", "calories per cubic meter kelvin";
}

quantity! {
    /// Volumetric number density (base unit 1 per cubic meter, m⁻³).
    volumetric_number_density: VolumetricNumberDensity = Quantity<m<-3>, ConstituentConcentrationKind>;
    per_cubic_kilometer: prefix!(none) / prefix!(kilo) / prefix!(kilo) / prefix!(kilo); "km⁻³", "per cubic kilometer", "per cubic kilometer";
    per_cubic_meter: prefix!(none); "m⁻³", "per cubic meter", "per cubic meter";
    per_cubic_decimeter: prefix!(none) / prefix!(deci) / prefix!(deci) / prefix!(deci); "dm⁻³", "per cubic decimeter", "per cubic decimeter";
    per_cubic_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi) / prefix!(centi); "cm⁻³", "per cubic centimeter", "per cubic centimeter";
    per_cubic_millimeter: prefix!(none) / prefix!(milli) / prefix!(milli) / prefix!(milli); "mm⁻³", "per cubic millimeter", "per cubic millimeter";
    per_cubic_foot: prefix!(none) / 2.831_685_E-2; "ft⁻³", "per cubic foot", "per cubic foot";
    per_cubic_inch: prefix!(none) / 1.638_706_E-5; "in⁻³", "per cubic inch", "per cubic inch";
    per_cubic_mile: prefix!(none) / 4.168_182_E9; "mi⁻³", "per cubic mile", "per cubic mile";
    per_cubic_yard: prefix!(none) / 7.645_549_E-1; "yd⁻³", "per cubic yard", "per cubic yard";
    per_fluid_ounce: prefix!(none) / 2.957_353_E-5; "per fl oz", "per fluid ounce", "per fluid ounce";
    per_fluid_ounce_imperial: prefix!(none) / 2.841_306_E-5; "per fl oz (UK)", "per Imperial fluid ounce", "per Imperial fluid ounce";
    per_gallon_imperial: prefix!(none) / 4.546_09_E-3; "per gal (UK)", "per Imperial gallon", "per Imperial gallon";
    per_gallon: prefix!(none) / 3.785_412_E-3; "per gal", "per gallon", "per gallon";
    per_liter: prefix!(none) / prefix!(milli); "L⁻¹", "per liter", "per liter";
    per_deciliter: prefix!(none) / prefix!(milli) / prefix!(deci); "dL⁻¹", "per deciliter", "per deciliter";
    per_centiliter: prefix!(none) / prefix!(milli) / prefix!(centi); "cL⁻¹", "per centiliter", "per centiliter";
    per_milliliter: prefix!(none) / prefix!(milli) / prefix!(milli); "mL⁻¹", "per milliliter", "per milliliter";
}

quantity! {
    /// Volumetric number rate (base unit 1 per cubic meter second, m⁻³ · s⁻¹).
    volumetric_number_rate: VolumetricNumberRate = Quantity<m<-3, s<-1>>, ConstituentConcentrationKind>;
    per_cubic_meter_second: prefix!(none); "m⁻³ · s⁻¹", "per cubic meter second", "per cubic meter second";
    per_cubic_centimeter_second: prefix!(none) / prefix!(centi) / prefix!(centi) / prefix!(centi); "cm⁻³ · s⁻¹", "per cubic centimeter second", "per cubic centimeter second";
    per_cubic_millimeter_second: prefix!(none) / prefix!(milli) / prefix!(milli) / prefix!(milli); "mm⁻³ · s⁻¹", "per cubic millimeter second", "per cubic millimeter second";
    per_cubic_foot_second: prefix!(none) / 2.831_685_E-2; "ft⁻³ · s⁻¹", "per cubic foot second", "per cubic foot second";
    per_cubic_inch_second: prefix!(none) / 1.638_706_E-5; "in⁻³ · s⁻¹", "per cubic inch second", "per cubic inch second";
    per_cubic_mile_second: prefix!(none) / 4.168_182_E9; "mi⁻³ · s⁻¹", "per cubic mile second", "per cubic mile second";
    per_cubic_yard_second: prefix!(none) / 7.645_549_E-1; "yd⁻³ · s⁻¹", "per cubic yard second", "per cubic yard second";
    per_fluid_ounce_second: prefix!(none) / 2.957_353_E-5; "fl oz⁻¹ · s⁻¹", "per fluid ounce second", "per fluid ounce second";
    per_fluid_ounce_imperial_second: prefix!(none) / 2.841_306_E-5; "fl oz⁻¹ (UK) · s⁻¹", "per Imperial fluid ounce second", "per Imperial fluid ounce second";
    per_gallon_imperial_second: prefix!(none) / 4.546_09_E-3; "gal⁻¹ (UK) · s⁻¹", "per Imperial gallon second", "per Imperial gallon second";
    per_gallon_second: prefix!(none) / 3.785_412_E-3; "gal⁻¹ · s⁻¹", "per gallon second", "per gallon second";
    per_liter_second: prefix!(none) / prefix!(milli); "L⁻¹ · s⁻¹", "per liter second", "per liter second";
    per_milliliter_second: prefix!(none) / prefix!(milli) / prefix!(milli); "mL⁻¹ · s⁻¹", "per milliliter second", "per milliliter second";
    becquerel_per_cubic_meter: prefix!(none); "Bq/m³", "becquerel per cubic meter", "becquerels per cubic meter";
    curie_per_cubic_meter: 3.7_E10; "Ci/m³", "curie per cubic meter", "curies per cubic meter";
    disintegrations_per_minute_per_cubic_meter: 1.0 / 6.0_E1; "dpm/m³", "disintegration per minute per cubic meter", "disintegrations per minute per cubic meter";
}

quantity! {
    /// Volumetric power density (base unit watt per cubic meter, m⁻¹ · kg · s⁻³).
    volumetric_power_density: VolumetricPowerDensity = Quantity<m<-1, kg<1, s<-3>>>>;
    watt_per_cubic_meter: prefix!(none); "W/m³", "watt per cubic meter", "watts per cubic meter";
    watt_per_cubic_centimeter: prefix!(none) / prefix!(centi) / prefix!(centi) / prefix!(centi); "W/cm³", "watt per cubic centimeter", "watts per cubic centimeter";
    watt_per_cubic_millimeter: prefix!(none) / prefix!(milli) / prefix!(milli) / prefix!(milli); "W/mm³", "watt per cubic millimeter", "watts per cubic millimeter";
}

/// The type of each quantity, under its name.
pub mod quantities {
    pub use super::absement::Absement;
    pub use super::acceleration::Acceleration;
    pub use super::action::Action;
    pub use super::amount_of_substance::AmountOfSubstance;
    pub use super::angle::Angle;
    pub use super::angular_absement::AngularAbsement;
    pub use super::angular_acceleration::AngularAcceleration;
    pub use super::angular_jerk::AngularJerk;
    pub use super::angular_momentum::AngularMomentum;
    pub use super::angular_velocity::AngularVelocity;
    pub use super::area::Area;
    pub use super::areal_density_of_states::ArealDensityOfStates;
    pub use super::areal_heat_capacity::ArealHeatCapacity;
    pub use super::areal_mass_density::ArealMassDensity;
    pub use super::areal_number_density::ArealNumberDensity;
    pub use super::areal_number_rate::ArealNumberRate;
    pub use super::available_energy::AvailableEnergy;
    pub use super::capacitance::Capacitance;
    pub use super::catalytic_activity::CatalyticActivity;
    pub use super::catalytic_activity_concentration::CatalyticActivityConcentration;
    pub use super::compressibility_coefficient::CompressibilityCoefficient;
    pub use super::curvature::Curvature;
    pub use super::diffusion_coefficient::DiffusionCoefficient;
    pub use super::dynamic_viscosity::DynamicViscosity;
    pub use super::electric_charge::ElectricCharge;
    pub use super::electric_charge_areal_density::ElectricChargeArealDensity;
    pub use super::electric_charge_linear_density::ElectricChargeLinearDensity;
    pub use super::electric_charge_volumetric_density::ElectricChargeVolumetricDensity;
    pub use super::electric_current::ElectricCurrent;
    pub use super::electric_current_density::ElectricCurrentDensity;
    pub use super::electric_dipole_moment::ElectricDipoleMoment;
    pub use super::electric_displacement_field::ElectricDisplacementField;
    pub use super::electric_field::ElectricField;
    pub use super::electric_flux::ElectricFlux;
    pub use super::electric_permittivity::ElectricPermittivity;
    pub use super::electric_potential::ElectricPotential;
    pub use super::electric_quadrupole_moment::ElectricQuadrupoleMoment;
    pub use super::electrical_conductance::ElectricalConductance;
    pub use super::electrical_conductivity::ElectricalConductivity;
    pub use super::electrical_mobility::ElectricalMobility;
    pub use super::electrical_resistance::ElectricalResistance;
    pub use super::electrical_resistivity::ElectricalResistivity;
    pub use super::energy::Energy;
    pub use super::force::Force;
    pub use super::frequency::Frequency;
    pub use super::frequency_drift::FrequencyDrift;
    pub use super::gravitational_parameter::GravitationalParameter;
    pub use super::heat_capacity::HeatCapacity;
    pub use super::heat_flux_density::HeatFluxDensity;
    pub use super::heat_transfer::HeatTransfer;
    pub use super::illuminance::Illuminance;
    pub use super::inductance::Inductance;
    pub use super::information::Information;
    pub use super::information_rate::InformationRate;
    pub use super::inverse_velocity::InverseVelocity;
    pub use super::jerk::Jerk;
    pub use super::kinematic_viscosity::KinematicViscosity;
    pub use super::length::Length;
    pub use super::linear_density_of_states::LinearDensityOfStates;
    pub use super::linear_mass_density::LinearMassDensity;
    pub use super::linear_number_density::LinearNumberDensity;
    pub use super::linear_number_rate::LinearNumberRate;
    pub use super::linear_power_density::LinearPowerDensity;
    pub use super::luminance::Luminance;
    pub use super::luminous_intensity::LuminousIntensity;
    pub use super::magnetic_field_strength::MagneticFieldStrength;
    pub use super::magnetic_flux::MagneticFlux;
    pub use super::magnetic_flux_density::MagneticFluxDensity;
    pub use super::magnetic_moment::MagneticMoment;
    pub use super::magnetic_permeability::MagneticPermeability;
    pub use super::mass::Mass;
    pub use super::mass_concentration::MassConcentration;
    pub use super::mass_density::MassDensity;
    pub use super::mass_flux::MassFlux;
    pub use super::mass_per_energy::MassPerEnergy;
    pub use super::mass_rate::MassRate;
    pub use super::molality::Molality;
    pub use super::molar_concentration::MolarConcentration;
    pub use super::molar_energy::MolarEnergy;
    pub use super::molar_flux::MolarFlux;
    pub use super::molar_heat_capacity::MolarHeatCapacity;
    pub use super::molar_mass::MolarMass;
    pub use super::molar_radioactivity::MolarRadioactivity;
    pub use super::molar_volume::MolarVolume;
    pub use super::moment_of_inertia::MomentOfInertia;
    pub use super::momentum::Momentum;
    pub use super::power::Power;
    pub use super::power_rate::PowerRate;
    pub use super::pressure::Pressure;
    pub use super::radiant_exposure::RadiantExposure;
    pub use super::radioactivity::Radioactivity;
    pub use super::ratio::Ratio;
    pub use super::reciprocal_length::ReciprocalLength;
    pub use super::solid_angle::SolidAngle;
    pub use super::specific_angular_momentum::SpecificAngularMomentum;
    pub use super::specific_area::SpecificArea;
    pub use super::specific_heat_capacity::SpecificHeatCapacity;
    pub use super::specific_power::SpecificPower;
    pub use super::specific_radioactivity::SpecificRadioactivity;
    pub use super::specific_volume::SpecificVolume;
    pub use super::surface_electric_current_density::SurfaceElectricCurrentDensity;
    pub use super::surface_tension::SurfaceTension;
    pub use super::temperature_coefficient::TemperatureCoefficient;
    pub use super::temperature_gradient::TemperatureGradient;
    pub use super::temperature_interval::TemperatureInterval;
    pub use super::thermal_conductance::ThermalConductance;
    pub use super::thermal_conductivity::ThermalConductivity;
    pub use super::thermal_resistance::ThermalResistance;
    pub use super::thermodynamic_temperature::ThermodynamicTemperature;
    pub use super::time::Time;
    pub use super::torque::Torque;
    pub use super::velocity::Velocity;
    pub use super::volume::Volume;
    pub use super::volume_rate::VolumeRate;
    pub use super::volumetric_density_of_states::VolumetricDensityOfStates;
    pub use super::volumetric_heat_capacity::VolumetricHeatCapacity;
    pub use super::volumetric_number_density::VolumetricNumberDensity;
    pub use super::volumetric_number_rate::VolumetricNumberRate;
    pub use super::volumetric_power_density::VolumetricPowerDensity;
}
