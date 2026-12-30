//! Scalars, vectors and matrices with physical units, checked at compile time.
//!
//! The common types and macros can be imported from the root of the crate, one by one or with
//! `use qalgebra::*`. Units are imported from the module of their quantity in [`si`], because
//! some quantities have units of the same name.
//!
//! ```
//! use qalgebra::si::{length::{kilometer, meter}, time::second, velocity::meter_per_second};
//! use qalgebra::*;
//!
//! let distance: Length = q!(1.0 kilometer) + q!(500.0 meter);
//! let speed: Velocity = distance / q!(100.0 second);
//! assert_eq!(speed, q!(15.0 meter_per_second));
//!
//! let position: UVector3<Length> = uvector![1.0 meter, 0, 2.0 kilometer];
//! assert_eq!(position.z(), q!(2000.0 meter));
//! ```

// Lets the macros, which name `::qalgebra`, work in this crate too
extern crate self as qalgebra;

#[macro_use]
pub mod scalar;
#[macro_use]
pub mod geometry;

pub mod constants;
pub mod linalg;

pub use qalgebra_macros::{axis, qmatrix, qvector, uvector};

pub use geometry::{
    axis::{
        Axis,
        arithmetic::{Derivative, Product, Quotient},
        marker::{Inverse, Same},
    },
    conversions::{Homogeneous2, Homogeneous3},
    matrix::{QMatrix, Uniform},
    vector::{
        QVector, UVector,
        named::{QVector1, QVector2, QVector3, QVector4, UVector1, UVector2, UVector3, UVector4},
    },
};
pub use scalar::{
    Scalar,
    quantity::{FromBase, Q, ToBase, Unit},
    si::{self, quantities::*},
};
