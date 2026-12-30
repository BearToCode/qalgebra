//! The constants are checked against the relations between them, which their types must follow
//! too.

use qalgebra::{
    Q, Scalar,
    constants::{
        atomic::{electron, neutron, proton, *},
        conventional::*,
        electromagnetic::*,
        physicochemical::*,
        universal::*,
    },
    scalar::dimension::Dimension,
};

const PI: Scalar = std::f64::consts::PI as Scalar;

/// Checks that two quantities agree to the digits that the measured constants are known to. Those
/// from the constant of gravitation, or of single particles, are not better than this.
#[track_caller]
fn assert_agrees<D: Dimension, K>(actual: Q<D, K>, expected: impl Into<Q<D, K>>) {
    let digits = if cfg!(feature = "f32") { 1e-5 } else { 1e-8 };
    let expected = expected.into();
    assert!(
        (actual.value / expected.value - 1.0).abs() < digits,
        "{actual:?} does not agree with {expected:?}"
    );
}

#[test]
fn vacuum() {
    let speed_squared = SPEED_OF_LIGHT * SPEED_OF_LIGHT;
    assert_agrees(
        1.0 / speed_squared,
        VACUUM_PERMITTIVITY * VACUUM_PERMEABILITY,
    );
    assert_agrees(VACUUM_IMPEDANCE, VACUUM_PERMEABILITY * SPEED_OF_LIGHT);
}

#[test]
fn quanta() {
    assert_agrees(REDUCED_PLANCK_CONSTANT, PLANCK_CONSTANT / (2.0 * PI));
    assert_agrees(
        MAGNETIC_FLUX_QUANTUM,
        PLANCK_CONSTANT / ELEMENTARY_CHARGE / 2.0,
    );
    assert_agrees(
        CONDUCTANCE_QUANTUM,
        2.0 * ELEMENTARY_CHARGE * (ELEMENTARY_CHARGE / PLANCK_CONSTANT),
    );
}

#[test]
fn magnetons() {
    let magneton = |mass| ELEMENTARY_CHARGE / mass * REDUCED_PLANCK_CONSTANT / 2.0;
    assert_agrees(BOHR_MAGNETON, magneton(electron::MASS));
    assert_agrees(NUCLEAR_MAGNETON, magneton(proton::MASS));
}

#[test]
fn hydrogen_atom() {
    let electron_momentum = electron::MASS * SPEED_OF_LIGHT;
    assert_agrees(
        FINE_STRUCTURE_CONSTANT,
        ELEMENTARY_CHARGE / (2.0 * VACUUM_PERMITTIVITY * SPEED_OF_LIGHT)
            * (ELEMENTARY_CHARGE / PLANCK_CONSTANT),
    );
    assert_agrees(
        RYDBERG_CONSTANT,
        FINE_STRUCTURE_CONSTANT * FINE_STRUCTURE_CONSTANT * (electron_momentum / PLANCK_CONSTANT)
            / 2.0,
    );
    assert_agrees(
        BOHR_RADIUS,
        REDUCED_PLANCK_CONSTANT / electron_momentum / FINE_STRUCTURE_CONSTANT,
    );
    assert_agrees(
        electron::CLASSICAL_RADIUS,
        FINE_STRUCTURE_CONSTANT * electron::COMPTON_WAVELENGTH / (2.0 * PI),
    );
}

#[test]
fn compton_wavelengths() {
    let wavelength = |mass| PLANCK_CONSTANT / (mass * SPEED_OF_LIGHT);
    assert_agrees(electron::COMPTON_WAVELENGTH, wavelength(electron::MASS));
    assert_agrees(proton::COMPTON_WAVELENGTH, wavelength(proton::MASS));
    assert_agrees(neutron::COMPTON_WAVELENGTH, wavelength(neutron::MASS));
}

#[test]
fn proton_gyromagnetic_ratio() {
    assert_agrees(
        proton::GYROMAGNETIC_RATIO,
        2.0 * proton::MAGNETIC_MOMENT / REDUCED_PLANCK_CONSTANT,
    );
}

#[test]
fn moles() {
    assert_agrees(FARADAY_CONSTANT, ELEMENTARY_CHARGE * AVOGADRO_CONSTANT);
    assert_agrees(MOLAR_GAS_CONSTANT, BOLTZMANN_CONSTANT * AVOGADRO_CONSTANT);
    assert_agrees(
        MOLAR_VOLUME,
        MOLAR_GAS_CONSTANT * CELSIUS_ZERO / STANDARD_ATMOSPHERE,
    );
}

#[test]
fn radiation() {
    let speed_squared = SPEED_OF_LIGHT * SPEED_OF_LIGHT;
    assert_agrees(
        FIRST_RADIATION_CONSTANT,
        2.0 * PI * PLANCK_CONSTANT * speed_squared,
    );
    assert_agrees(
        SECOND_RADIATION_CONSTANT,
        PLANCK_CONSTANT * SPEED_OF_LIGHT / BOLTZMANN_CONSTANT,
    );
    // σ = 2π⁵ k⁴ / (15 h³ c²), with the smallest factors apart, which an `f32` cannot multiply
    let ratio = (BOLTZMANN_CONSTANT / PLANCK_CONSTANT).powi::<3>();
    assert_agrees(
        STEFAN_BOLTZMANN_CONSTANT,
        2.0 * PI.powi(5) / 15.0 * (ratio * BOLTZMANN_CONSTANT) / speed_squared,
    );
}
