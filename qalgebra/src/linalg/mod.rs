//! Linear algebra on matrices of quantities, in groups: linear equations, eigenvalues and singular
//! values, matrix decompositions, operations, structure and properties.
//!
//! The functions take [`QMatrix`](crate::QMatrix) arguments and give results whose quantities
//! follow from theirs: the inverse of a map from `X` to `Y` maps `Y` to `X`, the determinant of a
//! matrix of lengths is a volume. Those that only make sense on a single quantity, as
//! decompositions into orthogonal factors, take a [`Uniform`](crate::Uniform) matrix.
//!
//! Some sizes depend on others, as `min(R, C)` singular values: they are extra `const` generic
//! arguments, which the compiler infers, and go up to 127.

pub mod decomposition;
pub mod eigenvalues;
pub mod equations;
pub mod operations;
pub mod properties;
pub mod structure;

pub use decomposition::*;
pub use eigenvalues::*;
pub use equations::*;
pub use operations::*;
pub use properties::*;
pub use structure::*;
