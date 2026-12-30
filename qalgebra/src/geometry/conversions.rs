//! Conversions from and to the types of [`nalgebra`].
//!
//! This crate has no rotations, quaternions or isometries of its own: those of [`nalgebra`] are
//! used, and converted to a [`QMatrix`] or a [`QVector`] where units are needed. Their plain numbers
//! are read as follows:
//!
//! - matrices, vectors, quaternions, rotations and scales are of [`Ratio`]s;
//! - points and translations are of [`Length`]s, in meters;
//! - the angle of a rotation of the plane is an [`Angle`], in radians;
//! - transformations of points, such as isometries, are matrices on [`Homogeneous2`] or
//!   [`Homogeneous3`] coordinates.
//!
//! ```
//! use nalgebra::{Isometry3, Rotation3, Translation3, Vector3};
//! use qalgebra::{Homogeneous3, Length, QMatrix, Ratio, UVector3, Uniform, q, si::{angle::degree, length::meter}, uvector};
//!
//! let rotation = Rotation3::from_axis_angle(&Vector3::z_axis(), q!(90.0 degree).value);
//! let offset: UVector3<Length> = uvector![0.0 meter, 0.0 meter, 5.0 meter];
//!
//! // A rotation applies to vectors of any quantity
//! let matrix: Uniform<Ratio, 3, 3> = rotation.into();
//! let rotated: UVector3<Length> = matrix.acting_on() * uvector![2.0 meter, 0.0 meter, 0.0 meter];
//! assert!((rotated.y() - q!(2.0 meter)).abs() < q!(1e-6 meter));
//!
//! let isometry = Isometry3::from_parts(Translation3::from(offset), rotation.into());
//! let pose: QMatrix<Homogeneous3, Homogeneous3, 4, 4> = isometry.into();
//! assert_eq!(pose.at::<2, 3>(), q!(5.0 meter));
//! ```
//!
//! Only the conversions that hold for every value are here. Those that have to check or normalize
//! it are left to the constructors of [`nalgebra`], which take the converted value:
//!
//! ```
//! use nalgebra::UnitQuaternion;
//! use qalgebra::{Ratio, UVector4, uvector};
//!
//! let coords: UVector4<Ratio> = uvector![0, 0, 0, 2.0];
//! let attitude = UnitQuaternion::from_quaternion(coords.into());
//! assert_eq!(attitude, UnitQuaternion::identity());
//! ```

use nalgebra::{
    Isometry2, Isometry3, IsometryMatrix2, IsometryMatrix3, Point, Point2, Point3, Quaternion,
    Rotation, Rotation2, Rotation3, SMatrix, SVector, Scale, Scale2, Scale3, Similarity2,
    Similarity3, SimilarityMatrix2, SimilarityMatrix3, TCategory, Transform, Translation,
    Translation2, Translation3, Unit, UnitComplex, UnitDualQuaternion, UnitQuaternion,
};

use crate::{Angle, Length, QMatrix, QVector, Ratio, Scalar, UVector, UVector4, Uniform};

/// The axis of the homogeneous coordinates of a point of the plane.
pub type Homogeneous2 = (Length, Length, Ratio);

/// The axis of the homogeneous coordinates of a point of the space.
pub type Homogeneous3 = (Length, Length, Length, Ratio);

// Matrices and vectors

impl<const R: usize, const C: usize> From<SMatrix<Scalar, R, C>> for Uniform<Ratio, R, C> {
    #[inline]
    fn from(value: SMatrix<Scalar, R, C>) -> Self {
        Self::from_base(value)
    }
}

impl<const R: usize, const C: usize> From<Uniform<Ratio, R, C>> for SMatrix<Scalar, R, C> {
    #[inline]
    fn from(value: Uniform<Ratio, R, C>) -> Self {
        value.to_base()
    }
}

impl<const N: usize> From<SVector<Scalar, N>> for UVector<Ratio, N> {
    #[inline]
    fn from(value: SVector<Scalar, N>) -> Self {
        Self::from_base(value)
    }
}

impl<const N: usize> From<UVector<Ratio, N>> for SVector<Scalar, N> {
    #[inline]
    fn from(value: UVector<Ratio, N>) -> Self {
        value.to_base()
    }
}

/// A direction, such as the axis of a rotation.
impl<const N: usize> From<Unit<SVector<Scalar, N>>> for UVector<Ratio, N> {
    #[inline]
    fn from(value: Unit<SVector<Scalar, N>>) -> Self {
        Self::from_base(value.into_inner())
    }
}

// Points, translations and scales

impl<const D: usize> From<Point<Scalar, D>> for UVector<Length, D> {
    #[inline]
    fn from(value: Point<Scalar, D>) -> Self {
        Self::from_base(value.coords)
    }
}

impl<const D: usize> From<UVector<Length, D>> for Point<Scalar, D> {
    #[inline]
    fn from(value: UVector<Length, D>) -> Self {
        Self::from(value.to_base())
    }
}

impl<const D: usize> From<Translation<Scalar, D>> for UVector<Length, D> {
    #[inline]
    fn from(value: Translation<Scalar, D>) -> Self {
        Self::from_base(value.vector)
    }
}

impl<const D: usize> From<UVector<Length, D>> for Translation<Scalar, D> {
    #[inline]
    fn from(value: UVector<Length, D>) -> Self {
        Self::from(value.to_base())
    }
}

impl<const D: usize> From<Scale<Scalar, D>> for UVector<Ratio, D> {
    #[inline]
    fn from(value: Scale<Scalar, D>) -> Self {
        Self::from_base(value.vector)
    }
}

impl<const D: usize> From<UVector<Ratio, D>> for Scale<Scalar, D> {
    #[inline]
    fn from(value: UVector<Ratio, D>) -> Self {
        Self::from(value.to_base())
    }
}

// Quaternions, whose coordinates are in the order x, y, z, w

impl From<Quaternion<Scalar>> for UVector4<Ratio> {
    #[inline]
    fn from(value: Quaternion<Scalar>) -> Self {
        Self::from_base(value.coords)
    }
}

impl From<UVector4<Ratio>> for Quaternion<Scalar> {
    #[inline]
    fn from(value: UVector4<Ratio>) -> Self {
        Quaternion {
            coords: value.to_base(),
        }
    }
}

impl From<UnitQuaternion<Scalar>> for UVector4<Ratio> {
    #[inline]
    fn from(value: UnitQuaternion<Scalar>) -> Self {
        value.into_inner().into()
    }
}

// Rotations

impl<const D: usize> From<Rotation<Scalar, D>> for Uniform<Ratio, D, D> {
    #[inline]
    fn from(value: Rotation<Scalar, D>) -> Self {
        Self::from_base(value.into_inner())
    }
}

impl From<UnitQuaternion<Scalar>> for Uniform<Ratio, 3, 3> {
    #[inline]
    fn from(value: UnitQuaternion<Scalar>) -> Self {
        value.to_rotation_matrix().into()
    }
}

impl From<UnitComplex<Scalar>> for Uniform<Ratio, 2, 2> {
    #[inline]
    fn from(value: UnitComplex<Scalar>) -> Self {
        value.to_rotation_matrix().into()
    }
}

/// The angle of the rotation, between minus half a turn and half a turn.
impl From<Rotation2<Scalar>> for Angle {
    #[inline]
    fn from(value: Rotation2<Scalar>) -> Self {
        Self::from_base(value.angle())
    }
}

impl From<Angle> for Rotation2<Scalar> {
    #[inline]
    fn from(value: Angle) -> Self {
        Self::new(value.value)
    }
}

/// The angle of the rotation, between minus half a turn and half a turn.
impl From<UnitComplex<Scalar>> for Angle {
    #[inline]
    fn from(value: UnitComplex<Scalar>) -> Self {
        Self::from_base(value.angle())
    }
}

impl From<Angle> for UnitComplex<Scalar> {
    #[inline]
    fn from(value: Angle) -> Self {
        Self::new(value.value)
    }
}

// Homogeneous coordinates

/// Converts points to their homogeneous coordinates, and transformations to the matrices which
/// multiply them, for `$n` coordinates of the axis `$axis`.
macro_rules! homogeneous {
    ($axis:ident, $d:literal, $n:literal, $point:ident; $($transformation:ident),+) => {
        impl From<$point<Scalar>> for QVector<$axis, $n> {
            #[inline]
            fn from(value: $point<Scalar>) -> Self {
                Self::from_base(value.to_homogeneous())
            }
        }

        $(
            impl From<$transformation<Scalar>> for QMatrix<$axis, $axis, $n, $n> {
                #[inline]
                fn from(value: $transformation<Scalar>) -> Self {
                    Self::from_base(value.to_homogeneous())
                }
            }
        )+

        /// Of any category: general, projective or affine.
        impl<C: TCategory> From<Transform<Scalar, C, $d>> for QMatrix<$axis, $axis, $n, $n> {
            #[inline]
            fn from(value: Transform<Scalar, C, $d>) -> Self {
                Self::from_base(value.into_inner())
            }
        }
    };
}

homogeneous!(
    Homogeneous2, 2, 3, Point2;
    Translation2, Scale2, Rotation2, UnitComplex,
    Isometry2, IsometryMatrix2, Similarity2, SimilarityMatrix2
);
homogeneous!(
    Homogeneous3, 3, 4, Point3;
    Translation3, Scale3, Rotation3, UnitQuaternion, UnitDualQuaternion,
    Isometry3, IsometryMatrix3, Similarity3, SimilarityMatrix3
);
