//! Physical constants, grouped as in CODATA.
//!
//! The values are those of [CODATA 2022](https://physics.nist.gov/cuu/Constants/), except for
//! the [`conventional`] ones, which are fixed by definition. The constants that the SI defines
//! exactly are exact, up to the precision of [`Scalar`](crate::Scalar).
//!
//! ```
//! use qalgebra::{Energy, constants::{atomic::electron, universal::SPEED_OF_LIGHT}};
//!
//! let rest_energy: Energy = electron::MASS * SPEED_OF_LIGHT * SPEED_OF_LIGHT;
//! ```

#![allow(clippy::excessive_precision)]

/// Universal constants.
pub mod universal {
    use crate::{
        Action, ElectricPermittivity, ElectricalResistance, GravitationalParameter,
        MagneticPermeability, Mass, Q, Quotient, Velocity,
        si::{
            action::joule_second, electric_permittivity::farad_per_meter,
            electrical_resistance::ohm, magnetic_permeability::henry_per_meter,
            velocity::meter_per_second,
        },
    };

    /// Speed of light in vacuum, c.
    pub const SPEED_OF_LIGHT: Velocity = q!(299792458.0 meter_per_second);

    /// Planck constant, h.
    pub const PLANCK_CONSTANT: Action = q!(6.62607015e-34 joule_second);

    /// Reduced Planck constant, ħ = h / 2π.
    pub const REDUCED_PLANCK_CONSTANT: Action = q!(1.0545718176461565e-34 joule_second);

    /// Newtonian constant of gravitation, G.
    pub const GRAVITATIONAL_CONSTANT: Quotient<GravitationalParameter, Mass> =
        Q::from_base(6.67430e-11);

    /// Vacuum magnetic permeability, μ₀.
    pub const VACUUM_PERMEABILITY: MagneticPermeability = q!(1.25663706127e-6 henry_per_meter);

    /// Vacuum electric permittivity, ε₀.
    pub const VACUUM_PERMITTIVITY: ElectricPermittivity = q!(8.8541878188e-12 farad_per_meter);

    /// Characteristic impedance of vacuum, Z₀.
    pub const VACUUM_IMPEDANCE: ElectricalResistance = q!(376.730313412 ohm);
}

/// Electromagnetic constants.
pub mod electromagnetic {
    use crate::{
        ElectricCharge, ElectricalConductance, MagneticFlux, MagneticMoment,
        si::{
            electric_charge::coulomb, electrical_conductance::siemens, magnetic_flux::weber,
            magnetic_moment::joule_per_tesla,
        },
    };

    /// Elementary charge, e.
    pub const ELEMENTARY_CHARGE: ElectricCharge = q!(1.602176634e-19 coulomb);

    /// Magnetic flux quantum, Φ₀ = h / 2e.
    pub const MAGNETIC_FLUX_QUANTUM: MagneticFlux = q!(2.0678338484619295e-15 weber);

    /// Conductance quantum, G₀ = 2e² / h.
    pub const CONDUCTANCE_QUANTUM: ElectricalConductance = q!(7.74809172986365e-5 siemens);

    /// Bohr magneton, μ_B.
    pub const BOHR_MAGNETON: MagneticMoment = q!(9.2740100657e-24 joule_per_tesla);

    /// Nuclear magneton, μ_N.
    pub const NUCLEAR_MAGNETON: MagneticMoment = q!(5.0507837393e-27 joule_per_tesla);
}

/// Atomic and nuclear constants. Those of each particle are in a module of its own.
pub mod atomic {
    use crate::{
        Length, Ratio, ReciprocalLength,
        si::{length::meter, ratio::ratio, reciprocal_length::reciprocal_meter},
    };

    /// Fine-structure constant, α.
    pub const FINE_STRUCTURE_CONSTANT: Ratio = q!(7.2973525643e-3 ratio);

    /// Rydberg constant, R∞.
    pub const RYDBERG_CONSTANT: ReciprocalLength = q!(10973731.568157 reciprocal_meter);

    /// Bohr radius, a₀.
    pub const BOHR_RADIUS: Length = q!(5.29177210544e-11 meter);

    /// The electron.
    pub mod electron {
        use crate::{
            Length, MagneticMoment, Mass,
            si::{length::meter, magnetic_moment::joule_per_tesla, mass::kilogram},
        };

        /// Electron mass, mₑ.
        pub const MASS: Mass = q!(9.1093837139e-31 kilogram);

        /// Electron magnetic moment, μₑ.
        pub const MAGNETIC_MOMENT: MagneticMoment = q!(-9.2847646917e-24 joule_per_tesla);

        /// Electron Compton wavelength, λ_C.
        pub const COMPTON_WAVELENGTH: Length = q!(2.42631023538e-12 meter);

        /// Classical electron radius, rₑ.
        pub const CLASSICAL_RADIUS: Length = q!(2.8179403205e-15 meter);
    }

    /// The muon.
    pub mod muon {
        use crate::{
            MagneticMoment, Mass,
            si::{magnetic_moment::joule_per_tesla, mass::kilogram},
        };

        /// Muon mass, m_μ.
        pub const MASS: Mass = q!(1.883531627e-28 kilogram);

        /// Muon magnetic moment, μ_μ.
        pub const MAGNETIC_MOMENT: MagneticMoment = q!(-4.49044830e-26 joule_per_tesla);
    }

    /// The proton.
    pub mod proton {
        use crate::{
            Frequency, Length, MagneticFluxDensity, MagneticMoment, Mass, Q, Quotient,
            si::{length::meter, magnetic_moment::joule_per_tesla, mass::kilogram},
        };

        /// Proton mass, m_p.
        pub const MASS: Mass = q!(1.67262192595e-27 kilogram);

        /// Proton magnetic moment, μ_p.
        pub const MAGNETIC_MOMENT: MagneticMoment = q!(1.41060679545e-26 joule_per_tesla);

        /// Proton gyromagnetic ratio, γ_p.
        pub const GYROMAGNETIC_RATIO: Quotient<Frequency, MagneticFluxDensity> =
            Q::from_base(2.6752218708e8);

        /// Proton Compton wavelength, λ_C,p.
        pub const COMPTON_WAVELENGTH: Length = q!(1.32140985360e-15 meter);
    }

    /// The neutron.
    pub mod neutron {
        use crate::{
            Length, MagneticMoment, Mass,
            si::{length::meter, magnetic_moment::joule_per_tesla, mass::kilogram},
        };

        /// Neutron mass, m_n.
        pub const MASS: Mass = q!(1.67492750056e-27 kilogram);

        /// Neutron magnetic moment, μ_n.
        pub const MAGNETIC_MOMENT: MagneticMoment = q!(-9.6623653e-27 joule_per_tesla);

        /// Neutron Compton wavelength, λ_C,n.
        pub const COMPTON_WAVELENGTH: Length = q!(1.31959090382e-15 meter);
    }
}

/// Physicochemical constants.
pub mod physicochemical {
    use crate::{
        AmountOfSubstance, Area, ElectricCharge, HeatCapacity, HeatFluxDensity, Length, Mass,
        MolarHeatCapacity, MolarVolume, Power, Product, Q, Quotient, Ratio,
        ThermodynamicTemperature,
        si::{
            heat_capacity::joule_per_kelvin, mass::kilogram,
            molar_heat_capacity::joule_per_kelvin_mole, molar_volume::cubic_meter_per_mole,
        },
    };

    type TemperatureSquared = Product<ThermodynamicTemperature, ThermodynamicTemperature>;

    /// Avogadro constant, N_A.
    pub const AVOGADRO_CONSTANT: Quotient<Ratio, AmountOfSubstance> = Q::from_base(6.02214076e23);

    /// Boltzmann constant, k.
    pub const BOLTZMANN_CONSTANT: HeatCapacity = q!(1.380649e-23 joule_per_kelvin);

    /// Faraday constant, F = e N_A.
    pub const FARADAY_CONSTANT: Quotient<ElectricCharge, AmountOfSubstance> =
        Q::from_base(96485.33212331001);

    /// Molar gas constant, R = k N_A.
    pub const MOLAR_GAS_CONSTANT: MolarHeatCapacity = q!(8.31446261815324 joule_per_kelvin_mole);

    /// Atomic mass constant, m_u = 1 u.
    pub const ATOMIC_MASS_CONSTANT: Mass = q!(1.66053906892e-27 kilogram);

    /// Molar volume of an ideal gas at 273.15 K and 101.325 kPa, V_m.
    pub const MOLAR_VOLUME: MolarVolume = q!(0.022413969545014137 cubic_meter_per_mole);

    /// First radiation constant, c₁ = 2π h c².
    pub const FIRST_RADIATION_CONSTANT: Product<Power, Area> = Q::from_base(3.741771852192758e-16);

    /// Second radiation constant, c₂ = h c / k.
    pub const SECOND_RADIATION_CONSTANT: Product<Length, ThermodynamicTemperature> =
        Q::from_base(0.014387768775039339);

    /// Stefan-Boltzmann constant, σ.
    pub const STEFAN_BOLTZMANN_CONSTANT: Quotient<
        HeatFluxDensity,
        Product<TemperatureSquared, TemperatureSquared>,
    > = Q::from_base(5.6703744191844294e-8);
}

/// Values fixed by convention rather than measured.
pub mod conventional {
    use crate::{
        Acceleration, Pressure, ThermodynamicTemperature,
        si::{
            acceleration::meter_per_second_squared, pressure::pascal,
            thermodynamic_temperature::kelvin,
        },
    };

    /// Standard acceleration of gravity, g_n.
    pub const STANDARD_GRAVITY: Acceleration = q!(9.80665 meter_per_second_squared);

    /// Standard atmosphere, atm.
    pub const STANDARD_ATMOSPHERE: Pressure = q!(101325.0 pascal);

    /// Zero of the Celsius scale, 0 °C = 273.15 K.
    pub const CELSIUS_ZERO: ThermodynamicTemperature = q!(273.15 kelvin);
}
