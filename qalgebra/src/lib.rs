// Lets the macros, which name `::qalgebra`, work in this crate too
extern crate self as qalgebra;

#[macro_use]
pub mod scalar;
#[macro_use]
pub mod geometry;

pub use qalgebra_macros::{axis, qmatrix, qvector, uvector};
pub use scalar::quantity::Quantity;
pub use scalar::si;
