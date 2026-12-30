use nalgebra::{SMatrix, SVector};

use crate::{
    geometry::{
        axis::{indexing::At, marker::Same},
        matrix::{QMatrix, Uniform},
    },
    scalar::quantity::{FromBase, ToBase},
    si::ratio::Ratio,
};

/// The single column of a [`QVector`], which leaves its entries as they are.
pub type Unit = (Ratio,);

/// A column of the quantities `A`.
pub type QVector<A, const N: usize> = QMatrix<A, Unit, N, 1>;

/// A column of `N` entries of the single quantity `Q`.
pub type UVector<Q, const N: usize> = QVector<Same<Q>, N>;

impl<A, const N: usize> QVector<A, N> {
    /// The entry `I`. Unlike `at::<I, 0>`, it is the very quantity of the axis, keeping the
    /// kind (e.g. of angles) that dividing would drop.
    #[inline]
    pub fn get<const I: usize>(&self) -> <A as At<I>>::Q
    where
        A: At<I>,
        <A as At<I>>::Q: FromBase,
    {
        <A as At<I>>::Q::from_base(self.0[I])
    }
}

/// Named, fixed size vectors.
pub mod named {
    use super::*;
    use crate::scalar::Scalar;

    /// The dimensionless vector whose entry `i` is one, and the others zero.
    #[inline]
    const fn unit<const N: usize>(i: usize) -> UVector<Ratio, N> {
        let mut column: [Scalar; N] = [0.0; N];
        column[i] = 1.0;
        QVector::from_base(SMatrix::from_array_storage(nalgebra::ArrayStorage([
            column,
        ])))
    }

    /// Names the vectors of `N` quantities, and those of a single one, and gives them a constructor,
    /// a getter for each entry and the unit vectors along their axes.
    macro_rules! named_vector {
        ($alias:ident, $uniform:ident, $n:literal: $($i:literal $value:ident $axis:ident),+) => {
            #[doc = concat!("A column of ", $n, " quantities, of the [`Axis`](crate::builtin::physics::qty::Axis) `X`.")]
            pub type $alias<X> = QVector<X, $n>;

            #[doc = concat!("A column of ", $n, " entries of the single quantity `Q`.")]
            pub type $uniform<Q> = $alias<Same<Q>>;

            impl<X> $alias<X>
            where
                $(X: At<$i>, <X as At<$i>>::Q: ToBase + FromBase,)+
            {
                /// Builds the vector from its entries, each of the quantity of its place in the axis.
                ///
                /// The axis cannot be told from the entries, so it is written as in
                /// `QVector3::<(Length, Velocity, Time)>::new(x, v, t)`, or as
                /// `UVector3::<Length>::new(x, y, z)`.
                #[inline]
                pub fn new($($value: <X as At<$i>>::Q),+) -> Self {
                    Self::from_base(SMatrix::from_column_slice(&[$($value.to_base()),+]))
                }

                $(
                    #[doc = concat!("The entry ", $i, ".")]
                    #[inline]
                    pub fn $value(&self) -> <X as At<$i>>::Q {
                        self.get::<$i>()
                    }
                )+
            }

            impl $uniform<Ratio> {
                $(
                    #[doc = concat!("The unit vector along the axis ", stringify!($value), ".")]
                    pub const $axis: Self = unit($i);
                )+
            }
        };
    }

    named_vector!(QVector1, UVector1, 1: 0 x X);
    named_vector!(QVector2, UVector2, 2: 0 x X, 1 y Y);
    named_vector!(QVector3, UVector3, 3: 0 x X, 1 y Y, 2 z Z);
    named_vector!(QVector4, UVector4, 4: 0 x X, 1 y Y, 2 z Z, 3 w W);
}

/// `Slice` and its implementations.
pub mod slice {
    use super::*;
    use qalgebra_macros::tuple_slices;

    /// An axis whose `LEN` quantities from `START` make a vector.
    pub trait Slice<const START: usize, const LEN: usize> {
        /// The vector of those quantities.
        type Vector;
    }

    impl<Q, const START: usize, const LEN: usize> Slice<START, LEN> for Same<Q> {
        type Vector = UVector<Q, LEN>;
    }

    tuple_slices!();
}

/// `Append` and its implementations.
pub mod appends {
    use super::*;
    use qalgebra_macros::tuple_appends;

    /// The tuple of quantities `Self`, followed by those of the tuple `B`.
    pub trait Append<B> {
        /// The vector of all of them.
        type Vector;
    }

    tuple_appends!();
}

/// Conversions from other types.
pub mod conversions {
    use super::*;
    use crate::scalar::quantity::ToBase;

    /// From fixed size arrays.
    impl<Q: ToBase, const N: usize> From<[Q; N]> for UVector<Q, N> {
        #[inline]
        fn from(entries: [Q; N]) -> Self {
            Self::from_base(SVector::from(entries.map(Q::to_base)))
        }
    }

    /// From tuples of `N` quantities.
    macro_rules! from_tuple {
        ($n:literal: $($q:ident $value:ident $i:literal),+) => {
            impl<$($q: ToBase),+> From<($($q,)+)> for QVector<($($q,)+), $n> {
                #[inline]
                fn from(($($value,)+): ($($q,)+)) -> Self {
                    Self::from_base(SMatrix::from_column_slice(&[$($value.to_base()),+]))
                }
            }
        };
    }

    for_each_tuple!(from_tuple);

    /// The quantity `$q`, whichever the entry it stands for, to repeat it as many times as there
    /// are entries.
    macro_rules! same {
        ($entry:ident, $q:ident) => {
            $q
        };
    }

    /// From [`QVector`] with a repeating typed quantity.
    macro_rules! from_qvector {
        ($n:literal: $($q:ident $value:ident $i:literal),+) => {
            impl<Q> From<QVector<($(same!($q, Q),)+), $n>> for UVector<Q, $n> {
                #[inline]
                fn from(vector: QVector<($(same!($q, Q),)+), $n>) -> Self {
                    Self::from_base(vector.to_base())
                }
            }
        }
    }

    for_each_tuple!(from_qvector);

    /// A column of a single quantity is both a [`Uniform`] matrix and a [`UVector`]. They
    /// are different types, since the products of the first are those of any two quantities, but the
    /// same numbers.
    impl<Q, const N: usize> From<Uniform<Q, N, 1>> for UVector<Q, N> {
        #[inline]
        fn from(column: Uniform<Q, N, 1>) -> Self {
            Self::from_base(column.to_base())
        }
    }

    impl<Q, const N: usize> From<UVector<Q, N>> for Uniform<Q, N, 1> {
        #[inline]
        fn from(vector: UVector<Q, N>) -> Self {
            Self::from_base(vector.to_base())
        }
    }
}
