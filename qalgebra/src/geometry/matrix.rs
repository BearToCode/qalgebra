use std::marker::PhantomData;

use nalgebra::SMatrix;

use crate::{
    geometry::axis::{
        Axis,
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
