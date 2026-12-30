use std::marker::PhantomData;

use nalgebra::SMatrix;

use crate::{
    geometry::axis::{
        Axis,
        arithmetic::{MulBy, Product},
        indexing::Entry,
        marker::{Free, Same},
    },
    scalar::{
        Scalar,
        quantity::{FromBase, ToBase},
    },
};

/// A matrix with the [`Axis`] `Rows` along its rows and `Cols` along its columns, stored as raw
/// values in base SI units. It's `#[repr(transparent)]` over [`nalgebra::SMatrix`].
#[repr(transparent)]
pub struct QMatrix<Rows, Cols, const R: usize, const C: usize>(
    pub(crate) SMatrix<Scalar, R, C>,
    PhantomData<(Rows, Cols)>,
);

/// A matrix whose entries are all the quantity `Q`.
pub type Uniform<Q, const R: usize, const C: usize> = QMatrix<Same<Q>, Free, R, C>;

impl<Rows, Cols, const R: usize, const C: usize> QMatrix<Rows, Cols, R, C> {
    /// Build from raw values in base SI units.
    pub const fn from_base(m: SMatrix<Scalar, R, C>) -> Self {
        Self(m, PhantomData)
    }

    /// Raw values in base SI units.
    pub const fn to_base(&self) -> SMatrix<Scalar, R, C> {
        self.0
    }

    pub fn zeros() -> Self {
        Self::from_base(SMatrix::zeros())
    }
}

impl<Q: ToBase, const R: usize, const C: usize> Uniform<Q, R, C> {
    /// Build from rows of quantities, as `qmatrix!` does with a single quantity.
    pub fn from_rows(rows: [[Q; C]; R]) -> Self {
        let rows = rows.map(|row| row.map(Q::to_base));
        Self::from_base(SMatrix::from_fn(|i, j| rows[i][j]))
    }
}

impl<Q, const R: usize, const C: usize> Uniform<Q, R, C> {
    /// Returns the same matrix, typed so that it can multiply vectors of the quantity `X`.
    ///
    /// The type of a [`Uniform`] matrix only says that its entries are `Q`. It does not say which
    /// vectors the matrix applies to, so it cannot multiply a
    /// [`UVector`](crate::geometry::vector::UVector) directly. The returned matrix can: it takes
    /// a vector of `X` to a vector of `Q * X`. The values do not change, and `X` is usually
    /// inferred from the vector.
    ///
    /// The result keeps its [kind](crate::scalar::kind). Below, it is an `AngularMomentum`, and
    /// not just a quantity with the same dimension.
    ///
    /// ```
    /// use qalgebra::{
    ///     AngularMomentum, MomentOfInertia, UVector, Uniform, q, qmatrix,
    ///     si::{
    ///         angular_momentum::kilogram_square_meter_per_second,
    ///         angular_velocity::radian_per_second, moment_of_inertia::kilogram_square_meter,
    ///     },
    ///     uvector,
    /// };
    ///
    /// let inertia: Uniform<MomentOfInertia, 2, 2> = qmatrix![
    ///     1.0 kilogram_square_meter, 0;
    ///     0, 4.0 kilogram_square_meter;
    /// ];
    /// let omega = uvector![3.0 radian_per_second, 2.0 radian_per_second];
    ///
    /// let momentum: UVector<AngularMomentum, 2> = inertia.acting_on() * omega;
    /// assert_eq!(momentum[1], q!(8.0 kilogram_square_meter_per_second));
    /// ```
    pub fn acting_on<X>(&self) -> QMatrix<Same<Product<Q, X>>, Same<X>, R, C>
    where
        Q: MulBy<X>,
    {
        QMatrix::from_base(self.0)
    }
}

impl<Q: FromBase, Cols, const R: usize, const C: usize> QMatrix<Same<Q>, Cols, R, C> {
    /// Converts every entry from the quantity `Q` to the quantity `P`, using [`From`].
    ///
    /// Use it to give a [kind](crate::scalar::kind) to the result of an operation. For example, a
    /// length multiplied by a force has the dimension of a torque, but it has no kind, so it is
    /// not a `Torque` until it is converted:
    ///
    /// ```
    /// use qalgebra::{
    ///     Torque, UVector, q,
    ///     si::{force::newton, length::meter, torque::newton_meter},
    ///     uvector,
    /// };
    ///
    /// let product = q!(2.0 meter) * uvector![3.0 newton, 4.0 newton];
    /// let torque: UVector<Torque, 2> = product.convert();
    /// assert_eq!(torque[0], q!(6.0 newton_meter));
    /// ```
    ///
    /// It cannot change the dimension. A vector of lengths does not convert to one of times:
    ///
    /// ```compile_fail,E0277
    /// use qalgebra::{Time, UVector, si::length::meter, uvector};
    ///
    /// let lengths = uvector![1.0 meter, 2.0 meter];
    /// let times: UVector<Time, 2> = lengths.convert();
    /// ```
    pub fn convert<P: From<Q> + ToBase>(&self) -> QMatrix<Same<P>, Cols, R, C> {
        QMatrix::from_base(self.0.map(|value| P::from(Q::from_base(value)).to_base()))
    }
}

impl<Rows: Axis<R>, Cols: Axis<C>, const R: usize, const C: usize> QMatrix<Rows, Cols, R, C> {
    /// The entry `(I, J)`.
    pub fn at<const I: usize, const J: usize>(&self) -> <Rows as Entry<Cols, I, J>>::Q
    where
        Rows: Entry<Cols, I, J>,
        <Rows as Entry<Cols, I, J>>::Q: FromBase,
    {
        <Rows as Entry<Cols, I, J>>::Q::from_base(self.0[(I, J)])
    }

    /// This matrix, with the entry `(I, J)` set.
    pub fn with<const I: usize, const J: usize>(
        mut self,
        entry: <Rows as Entry<Cols, I, J>>::Q,
    ) -> Self
    where
        Rows: Entry<Cols, I, J>,
        <Rows as Entry<Cols, I, J>>::Q: ToBase,
    {
        self.0[(I, J)] = entry.to_base();
        self
    }
}

impl<Rows, Cols, const R: usize, const C: usize> Clone for QMatrix<Rows, Cols, R, C> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Rows, Cols, const R: usize, const C: usize> Copy for QMatrix<Rows, Cols, R, C> {}

impl<Rows, Cols, const R: usize, const C: usize> PartialEq for QMatrix<Rows, Cols, R, C> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
