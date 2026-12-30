use qalgebra::scalar::dimension::{
    A, Count, DimInv, DimMul, DimPow, DimRoot, Dimension, E, Exponent, K, cd, kg, m, mol, s,
};

use crate::common::assert_same_type;

type Mul<L, R> = <L as DimMul<R>>::Out;
type Inv<D> = <D as DimInv>::Out;
type Pow<D, const N: i8> = <D as DimPow<E<N>>>::Out;
type Root<D, const N: i8> = <D as DimRoot<E<N>>>::Out;

type Velocity = m<1, s<-1>>;
type Acceleration = m<1, s<-2>>;
type Force = m<1, kg<1, s<-2>>>;

#[test]
fn products_keep_the_order_of_the_base_units() {
    assert_same_type::<Mul<kg, Acceleration>, Force>();
    assert_same_type::<Mul<Acceleration, kg>, Force>();
    assert_same_type::<Mul<cd<2>, A<-1, mol>>, A<-1, mol<1, cd<2>>>>();
}

#[test]
fn exponents_of_zero_cancel_out() {
    assert_same_type::<Mul<Velocity, s>, m>();
    assert_same_type::<Mul<s, Inv<s>>, ()>();
    assert_same_type::<Pow<Velocity, 0>, ()>();
}

#[test]
fn dimensionless_factors_change_nothing() {
    assert_same_type::<Mul<Force, ()>, Force>();
    assert_same_type::<Mul<(), Force>, Force>();
    assert_same_type::<Inv<()>, ()>();
    assert_same_type::<Pow<(), 5>, ()>();
    assert_same_type::<Root<(), 5>, ()>();
}

#[test]
fn inverses_powers_and_roots_scale_the_exponents() {
    assert_same_type::<Inv<Force>, m<-1, kg<-1, s<2>>>>();
    assert_same_type::<Pow<Velocity, 3>, m<3, s<-3>>>();
    assert_same_type::<Root<m<2, s<-4>>, 2>, Acceleration>();
}

#[test]
fn dimensions_list_their_exponents() {
    assert_eq!(<()>::EXPONENTS, [0; 7]);
    assert_eq!(Force::EXPONENTS, [1, 1, -2, 0, 0, 0, 0]);
    assert_eq!(K::<1, cd<-3>>::EXPONENTS, [0, 0, 0, 0, 1, 0, -3]);
}

#[test]
fn counts_have_the_exponent_of_their_number() {
    assert_same_type::<<Count<1> as Exponent>::E, E<1>>();
    assert_same_type::<<Count<127> as Exponent>::E, E<127>>();
}
