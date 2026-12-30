//! Dimensions as types, which name the base units of the SI with a non-zero exponent, in their
//! order: meter, kilogram, second, ampere, kelvin, mole and candela. Each is a node of the next,
//! as `m<1, s<-2>>` for an acceleration.
//! An exponent of 1 is left out of the last, as `m` for a length. A plain number has none, `()`.

#![allow(non_camel_case_types)]

use qalgebra_macros::exponent_tables;
use std::marker::PhantomData;

/// The exponent `N` of a base unit, as a type.
/// This is used for const arithmetics, by generating each different possible implementation
/// of arithmetic operations.
pub struct E<const N: i8>;

/// The number `N` of factors of a product, from 1 to 127, which raises their quantity to its
/// [`Exponent`].
pub struct Count<const N: usize>;

/// The exponent [`E`] of a [`Count`].
pub trait Exponent {
    type E;
}

/// The returned dimensions of an arithmetic operation.
pub trait Node {
    type m<N>;
    type kg<N>;
    type s<N>;
    type A<N>;
    type K<N>;
    type mol<N>;
    type cd<N>;
}

/// The exponents of a dimension, in the order of the base units.
pub trait Dimension {
    const EXPONENTS: [i8; 7];
}

impl Dimension for () {
    const EXPONENTS: [i8; 7] = [0; 7];
}

/// `exponents` with the one of the base unit `i` set to `p`.
const fn exponents_with(mut exponents: [i8; 7], i: usize, p: i8) -> [i8; 7] {
    exponents[i] = p;
    exponents
}

/// Defines the dimension `$base`. It derives dimensions arithmetic operators, [`DimMul`], [`DimInv`], [`DimPow`]
/// and [`DimRoot`] using the corresponding generated implementations for the exponent [`E`] struct.
macro_rules! base {
    ($(#[$doc:meta])* $base:ident $i:literal; before: $($later:ident)*; after: $($earlier:ident)*) => {
        $(#[$doc])*
        ///
        /// To the power `P`, in front of the dimension `N` of the next base units.
        pub struct $base<const P: i8 = 1, N = ()> {
            _next: PhantomData<N>,
        }

        impl<const P: i8, N: Dimension> Dimension for $base<P, N> {
            const EXPONENTS: [i8; 7] = exponents_with(N::EXPONENTS, $i, P);
        }

        impl<const P: i8, N> DimMul<()> for $base<P, N> {
            type Out = Self;
        }

        // Add exponents when multiplying quantities.
        impl<const PL: i8, const PR: i8, NL: DimMul<NR>, NR> DimMul<$base<PR, NR>> for $base<PL, NL>
        where
            E<PL>: ExpAdd<E<PR>, Out: Node>,
        {
            type Out = <<E<PL> as ExpAdd<E<PR>>>::Out as Node>::$base<NL::Out>;
        }

        // The first base unit stays in front
        $(
            impl<const PL: i8, const PR: i8, NL, NR> DimMul<$later<PR, NR>> for $base<PL, NL>
            where
                NL: DimMul<$later<PR, NR>>,
            {
                type Out = $base<PL, NL::Out>;
            }
        )*
        $(
            impl<const PL: i8, const PR: i8, NL, NR> DimMul<$earlier<PR, NR>> for $base<PL, NL>
            where
                $base<PL, NL>: DimMul<NR>,
            {
                type Out = $earlier<PR, <$base<PL, NL> as DimMul<NR>>::Out>;
            }
        )*

        // The inverse has the exponents multiplied by -1.
        impl<const P: i8, N: DimInv> DimInv for $base<P, N>
        where
            E<P>: ExpMul<E<-1>, Out: Node>,
        {
            type Out = <<E<P> as ExpMul<E<-1>>>::Out as Node>::$base<N::Out>;
        }

        // The n-th power has the exponents multiplied by n.
        impl<const P: i8, N: DimPow<X>, X> DimPow<X> for $base<P, N>
        where
            E<P>: ExpMul<X, Out: Node>,
        {
            type Out = <<E<P> as ExpMul<X>>::Out as Node>::$base<N::Out>;
        }

        // The n-th root has the exponents divided by n.
        impl<const P: i8, N: DimRoot<X>, X> DimRoot<X> for $base<P, N>
        where
            E<P>: ExpDiv<X, Out: Node>,
        {
            type Out = <<E<P> as ExpDiv<X>>::Out as Node>::$base<N::Out>;
        }
    };
}

base!(
    /// The meter, of length.
    m 0; before: kg s A K mol cd; after:
);
base!(
    /// The kilogram, of mass.
    kg 1; before: s A K mol cd; after: m
);
base!(
    /// The second, of time.
    s 2; before: A K mol cd; after: m kg
);
base!(
    /// The ampere, of electric current.
    A 3; before: K mol cd; after: m kg s
);
base!(
    /// The kelvin, of thermodynamic temperature.
    K 4; before: mol cd; after: m kg s A
);
base!(
    /// The mole, of amount of substance.
    mol 5; before: cd; after: m kg s A K
);
base!(
    /// The candela, of luminous intensity.
    cd 6; before: ; after: m kg s A K mol
);

// Const algebraic logic

/// The sum of the exponents `Self` and `R`.
#[diagnostic::on_unimplemented(
    message = "the exponents `{Self}` and `{R}` add up out of their range"
)]
pub trait ExpAdd<R> {
    type Out;
}

/// The product of the exponents `Self` and `R`.
#[diagnostic::on_unimplemented(
    message = "the exponents `{Self}` and `{R}` multiply out of their range"
)]
pub trait ExpMul<R> {
    type Out;
}

/// The quotient of the exponent `Self` by `R`, when it divides it.
#[diagnostic::on_unimplemented(message = "the exponent `{Self}` is not a multiple of `{R}`")]
pub trait ExpDiv<R> {
    type Out;
}

/// The product of the dimensions `Self` and `R`, as of two quantities.
pub trait DimMul<R> {
    type Out;
}

/// The reciprocal of the dimension `Self`.
pub trait DimInv {
    type Out;
}

/// The dimension `Self` to the power `P`, an [`E`].
pub trait DimPow<P> {
    type Out;
}

/// The root of order `P`, an [`E`], of the dimension `Self`, whose exponents it divides.
pub trait DimRoot<P> {
    type Out;
}

// Base implementations for the dimensionless quantities.

impl<R> DimMul<R> for () {
    type Out = R;
}

impl DimInv for () {
    type Out = ();
}

impl<P> DimPow<P> for () {
    type Out = ();
}

impl<P> DimRoot<P> for () {
    type Out = ();
}

// Table of all exponents operations, built using ad-hoc implementations.

exponent_tables!();
