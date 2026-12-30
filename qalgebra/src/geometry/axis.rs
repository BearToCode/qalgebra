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
    #[derive(Debug)]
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
    #[derive(Debug)]
    pub struct Same<Q>(PhantomData<Q>);

    impl<Q, const N: usize> Axis<N> for Same<Q> {
        type Inv = Inverse<Self>;
    }

    impl<Q, const I: usize> At<I> for Same<Q> {
        type Q = Q;
    }

    /// Marker trait for the columns of a matrix holding the same values.
    #[derive(Debug)]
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

/// Traits for matrices whose rows and columns are related.
pub mod relation {
    use super::marker::*;
    use crate::{geometry::vector::Unit, si::ratio::Ratio};
    use std::ops::Div;

    /// The rows `Self` of a matrix with the columns `Cols` that maps its space to itself, so that
    /// its powers are of its own quantities, and can be added up in its exponential: the same as
    /// the columns, or those of a [`Uniform`](crate::Uniform) matrix of ratios.
    pub trait SameSpace<Cols> {}

    impl<A> SameSpace<A> for A {}

    impl SameSpace<Free> for Same<Ratio> {}

    /// The rows `Self` of a matrix with the columns `Cols`, whose entries are then all of one
    /// quantity, as norms need since they add them up.
    pub trait Homogeneous<Cols> {
        /// The quantity of the entries.
        type Q;
    }

    // A uniform matrix
    impl<Q> Homogeneous<Free> for Same<Q> {
        type Q = Q;
    }

    // A vector of a single quantity, which keeps its kind
    impl<Q> Homogeneous<Unit> for Same<Q> {
        type Q = Q;
    }

    // Rows and columns of a single quantity each
    impl<R: Div<C>, C> Homogeneous<Same<C>> for Same<R> {
        type Q = R::Output;
    }
}

/// Traits for axis operations.
pub mod arithmetic {
    use super::marker::*;
    use crate::{
        Q,
        scalar::{
            Scalar,
            dimension::{DimInv, DimMul},
            kind::{KindDiv, KindMul},
        },
        si::time::Time,
    };

    /// A quantity that can be divided by `Q`, or an axis whose quantities all can.
    ///
    /// Unlike the `/` operator, it keeps the [kind](crate::scalar::kind) of the quantity where it
    /// makes sense: an angular velocity divided by a time is an angular acceleration.
    pub trait DivBy<Q> {
        type Output;
    }

    /// A quantity that can be multiplied by `Q`, or an axis whose quantities all can.
    ///
    /// Unlike the `*` operator, it keeps the [kind](crate::scalar::kind) of the quantity where it
    /// makes sense: a moment of inertia multiplied by an angular velocity is an angular momentum.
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
    ///
    /// ```
    /// use qalgebra::{
    ///     Angle, AngularAcceleration, AngularVelocity, Derivative, QVector, UVector, q, qvector,
    ///     si::{angle::radian, angular_velocity::radian_per_second, time::second},
    ///     uvector,
    /// };
    ///
    /// // Dividing a vector by a time gives its derivative
    /// let omega = uvector![2.0 radian_per_second, 4.0 radian_per_second];
    /// let alpha: UVector<AngularAcceleration, 2> = omega / q!(2.0 second);
    ///
    /// type State = (Angle, AngularVelocity);
    /// let state: QVector<State, 2> = qvector![1.0 radian, 2.0 radian_per_second];
    /// let rate: QVector<Derivative<State>, 2> = state / q!(2.0 second);
    /// let acceleration: Derivative<AngularVelocity> = rate.get::<1>();
    /// assert_eq!(acceleration, alpha[0]);
    /// ```
    pub type Derivative<A> = Quotient<A, Time>;

    // Implementation for single quantities.
    impl<Dl, Dr, Kl, Kr> DivBy<Q<Dr, Kr>> for Q<Dl, Kl>
    where
        Dl: DimMul<Dr::Out>,
        Dr: DimInv,
        Kl: KindDiv<Kr>,
    {
        type Output = Q<Dl::Out, Kl::Output>;
    }

    impl<Dl, Dr, Kl, Kr> MulBy<Q<Dr, Kr>> for Q<Dl, Kl>
    where
        Dl: DimMul<Dr>,
        Kl: KindMul<Kr>,
    {
        type Output = Q<Dl::Out, Kl::Output>;
    }

    // Implementation for plain numbers.
    impl<D, K> DivBy<Scalar> for Q<D, K> {
        type Output = Self;
    }

    impl<D, K> MulBy<Scalar> for Q<D, K> {
        type Output = Self;
    }

    impl<D: DimInv, K> DivBy<Q<D, K>> for Scalar {
        type Output = Q<D::Out>;
    }

    impl<D, K> MulBy<Q<D, K>> for Scalar {
        type Output = Q<D, K>;
    }

    // Implementation for the marker structs.
    impl<Q: DivBy<D>, D> DivBy<D> for Same<Q> {
        type Output = Same<Q::Output>;
    }

    impl<Q: MulBy<M>, M> MulBy<M> for Same<Q> {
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
            impl<$($q: DivBy<_Q>,)+ _Q> DivBy<_Q> for ($($q,)+) {
                type Output = ($(<$q as DivBy<_Q>>::Output,)+);
            }

            impl<$($q: MulBy<_Q>,)+ _Q> MulBy<_Q> for ($($q,)+) {
                type Output = ($(<$q as MulBy<_Q>>::Output,)+);
            }
        }
    }

    for_each_tuple!(impl_tuple_arithmetic);
}
