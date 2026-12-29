/// A list of `N` quantities, written as a tuple such as `(Length, Velocity)`, or as [`markers::Same`].
pub trait Axis<const N: usize> {
    type Inv: Axis<N, Inv = Self>;
}

/// Implement [`Axis`] for each tuple axis.
macro_rules! impl_tuple_axis {
    ($n:literal: $($q:ident $value:ident $i:literal),+) => {
        impl<$($q),+> Axis<$n> for ($($q,)+) {
            type Inv = marker::Inverse<Self>;
        }
    }
}

for_each_tuple!(impl_tuple_axis);

/// Indexing traits.
pub mod indexing {
    use std::ops::Div;

    /// Allows indexing of axes with different concrete types.
    pub trait At<const I: usize> {
        type Q;
    }

    /// The quantity of the entry `(I, J)` of a matrix with the rows `Self` and the columns `C`.
    pub trait Entry<C, const I: usize, const J: usize> {
        type Q;
    }

    /// Implemented automatically based on [`At`]
    impl<R, C, const I: usize, const J: usize> Entry<C, I, J> for R
    where
        R: At<I>,
        C: At<J>,
        // R[I]::Q / C[J]::Q
        <R as At<I>>::Q: Div<<C as At<J>>::Q>,
    {
        type Q = <<R as At<I>>::Q as Div<<C as At<J>>::Q>>::Output;
    }

    /// Implement [`At`] for each tuple axis.
    macro_rules! impl_tuple_at {
        ($n:literal: $($q:ident $value:ident $i:literal),+) => {
            impl_tuple_at!(@at ($($q),+); $($q $i),+);
        };
        (@at $all:tt; $($q:ident $i:literal),+) => {
            $(impl_tuple_at!(@one $all $q $i);)+
        };
        (@one ($($all:ident),+) $q:ident $i:literal) => {
            impl<$($all),+> At<$i> for ($($all,)+) {
                type Q = $q;
            }
        };
    }

    for_each_tuple!(impl_tuple_at);
}

/// Concrete marker types.
pub mod marker {
    use super::indexing::*;
    use super::*;
    use crate::scalar::Scalar;
    use std::{marker::PhantomData, ops::Div};

    /// Marker struct for the inverse of an axis.
    pub struct Inverse<A>(PhantomData<A>);

    impl<A: Axis<N, Inv = Inverse<A>>, const N: usize> Axis<N> for Inverse<A> {
        type Inv = A;
    }

    impl<Ai: At<I>, const I: usize> At<I> for Inverse<Ai>
    where
        // Scalar / A[I]::Q
        Scalar: Div<Ai::Q>,
    {
        type Q = <Scalar as Div<Ai::Q>>::Output;
    }

    /// Marker struct for an axis holding the same value.
    pub struct Same<Q>(PhantomData<Q>);

    impl<Q, const N: usize> Axis<N> for Same<Q> {
        type Inv = Inverse<Self>;
    }

    impl<Q, const I: usize> At<I> for Same<Q> {
        type Q = Q;
    }

    /// Marker trait for the columns of a matrix holding the same values.
    pub struct Free;
}

/// Trait that maps everything to tuples, including [`marker::Same`]
pub mod list {
    use super::marker::*;

    pub trait Listed<const N: usize> {
        type List;
    }

    /// The quantity `$q`, whichever the entry it stands for, to repeat it as many times as there
    /// are entries.
    macro_rules! same {
        ($entry:ident, $q:ident) => {
            $q
        };
    }

    /// Makes the tuples of `N` quantities, and `N` of a single one, lists, which are the same
    /// quantities as a [`UVector`].
    macro_rules! listed {
        ($n:literal: $($q:ident $value:ident $i:literal),+) => {
            impl<$($q),+> Listed<$n> for ($($q,)+) {
                type List = Self;
            }

            impl<Q> Listed<$n> for Same<Q> {
                type List = ($(same!($q, Q),)+);
            }
        };
    }

    for_each_tuple!(listed);
}

/// Diagonal trait and its implementations.
pub mod diagonal {
    use super::indexing::*;
    use super::marker::*;
    use crate::scalar::Scalar;
    use std::ops::Div;

    /// Allows extraction of a diagonal [`super::Axis`] from a square matrix of size `N`.
    pub trait Diagonal<Cols, const N: usize> {
        /// The axis of the entries `(I, I)`.
        type Axis;
    }

    // Implementation for the marker structs.
    impl<Q, const N: usize> Diagonal<Free, N> for Same<Q> {
        type Axis = Same<Q>;
    }

    impl<R: Div<C>, C, const N: usize> Diagonal<Same<C>, N> for Same<R> {
        type Axis = Same<R::Output>;
    }

    impl<R, C, const N: usize> Diagonal<Inverse<Same<C>>, N> for Same<R>
    where
        Scalar: Div<C>,
        R: Div<<Scalar as Div<C>>::Output>,
    {
        type Axis = Same<<R as Div<<Scalar as Div<C>>::Output>>::Output>;
    }

    /// Implement [`Diagonal`] for each tuple axis and its inverse.
    macro_rules! impl_tuple_diagonal {
        ($n:literal: $($q:ident $value:ident $i:literal),+) => {
            impl<$($q,)+ Cols> Diagonal<Cols, $n> for ($($q,)+)
            where
                Self: $(Entry<Cols, $i, $i> +)+
            {
                type Axis = ($(<Self as Entry<Cols, $i, $i>>::Q,)+);
            }

            impl<A, Cols> Diagonal<Cols, $n> for Inverse<A>
            where
                Self: $(Entry<Cols, $i, $i> +)+
            {
                type Axis = ($(<Self as Entry<Cols, $i, $i>>::Q,)+);
            }
        }
    }

    for_each_tuple!(impl_tuple_diagonal);
}

/// Traits for axis operations.
pub mod arithmetic {
    use super::marker::*;
    use crate::si::time::Time;
    use std::ops::{Div, Mul};

    /// An axis whose quantities can each be divided by `Q`, as the derivative of a state by time.
    pub trait DivBy<Q> {
        type Output;
    }

    /// An axis whose quantities can each be multiplied by `Q`.
    pub trait MulBy<Q> {
        type Output;
    }

    /// The quantities of the axis `A`, each divided by `Q`. Of a tuple, it is the tuple of the
    /// quotients, so that `Quotient<(Length, Velocity), Time>` is `(Velocity, Acceleration)`.
    pub type Quotient<A, Q> = <A as DivBy<Q>>::Output;

    /// The quantities of the axis `A`, each multiplied by `Q`.
    pub type Product<A, Q> = <A as MulBy<Q>>::Output;

    /// The derivatives by time of the quantities of the axis `A`, or of the single quantity `A`:
    /// `Derivative<AngularVelocity>` is `AngularAcceleration`, keeping its angle kind.
    pub type Derivative<A> = Quotient<A, Time>;

    // Implementation for the marker structs.
    impl<Q: Div<D>, D> DivBy<D> for Same<Q> {
        type Output = Same<Q::Output>;
    }

    impl<Q: Mul<M>, M> MulBy<M> for Same<Q> {
        type Output = Same<Q::Output>;
    }

    // The reciprocals divided by `Q` are the reciprocals of the products by it, and vice versa
    impl<A: MulBy<Q>, Q> DivBy<Q> for Inverse<A> {
        type Output = Inverse<A::Output>;
    }

    impl<A: DivBy<Q>, Q> MulBy<Q> for Inverse<A> {
        type Output = Inverse<A::Output>;
    }

    // The columns of a uniform matrix take any quantity to the one of its entries
    impl<Q> MulBy<Q> for Free {
        type Output = Same<Q>;
    }

    /// Implement [`DivBy`] and [`MulBy`] for each tuple axis.
    macro_rules! impl_tuple_arithmetic {
        ($n:literal: $($q:ident $value:ident $i:literal),+) => {
            impl<$($q: Div<_Q>,)+ _Q> DivBy<_Q> for ($($q,)+) {
                type Output = ($(<$q as Div<_Q>>::Output,)+);
            }

            impl<$($q: Mul<_Q>,)+ _Q> MulBy<_Q> for ($($q,)+) {
                type Output = ($(<$q as Mul<_Q>>::Output,)+);
            }
        }
    }

    for_each_tuple!(impl_tuple_arithmetic);
}
