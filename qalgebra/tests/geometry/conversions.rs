use nalgebra::{
    Affine2, Affine3, Isometry2, Isometry3, IsometryMatrix2, IsometryMatrix3, Matrix2, Matrix3,
    Matrix4, Point2, Point3, Projective3, Quaternion, Rotation2, Rotation3, Scale2, Scale3,
    Similarity2, Similarity3, SimilarityMatrix2, SimilarityMatrix3, Transform2, Transform3,
    Translation2, Translation3, Unit, UnitComplex, UnitDualQuaternion, UnitQuaternion, Vector2,
    Vector3, Vector4,
};
use qalgebra::{
    Angle, Homogeneous2, Homogeneous3, Length, QMatrix, QVector, Ratio, Scalar, UVector2, UVector3,
    UVector4, Uniform, q, qmatrix,
    si::{angle::radian, length::meter},
    uvector,
};

use crate::common::{assert_close, assert_matrix_close};

/// A rotation of the space about a generic axis.
fn rotation() -> UnitQuaternion<Scalar> {
    UnitQuaternion::from_euler_angles(0.3, -0.5, 1.2)
}

/// Checks that the matrix of `transformation` maps the homogeneous coordinates of a point of the
/// plane as `transform` maps the point.
#[track_caller]
fn assert_transforms_plane<T>(
    transformation: T,
    transform: impl Fn(Point2<Scalar>) -> Point2<Scalar>,
) where
    QMatrix<Homogeneous2, Homogeneous2, 3, 3>: From<T>,
{
    let point = Point2::new(1.0, -2.0);
    let matrix = QMatrix::<Homogeneous2, Homogeneous2, 3, 3>::from(transformation);
    let expected = QVector::<Homogeneous2, 3>::from(transform(point));
    assert_matrix_close(matrix * QVector::from(point), expected);
}

/// Checks that the matrix of `transformation` maps the homogeneous coordinates of a point of the
/// space as `transform` maps the point.
#[track_caller]
fn assert_transforms_space<T>(
    transformation: T,
    transform: impl Fn(Point3<Scalar>) -> Point3<Scalar>,
) where
    QMatrix<Homogeneous3, Homogeneous3, 4, 4>: From<T>,
{
    let point = Point3::new(1.0, -2.0, 3.0);
    let matrix = QMatrix::<Homogeneous3, Homogeneous3, 4, 4>::from(transformation);
    let expected = QVector::<Homogeneous3, 4>::from(transform(point));
    assert_matrix_close(matrix * QVector::from(point), expected);
}

#[test]
fn matrices_and_vectors_are_of_ratios() {
    let base = Matrix2::new(1.0, 2.0, 3.0, 4.0);
    let matrix = Uniform::<Ratio, 2, 2>::from(base);
    assert_eq!(matrix, qmatrix![1.0, 2.0; 3.0, 4.0]);
    assert_eq!(Matrix2::from(matrix), base);

    let base = Vector2::new(1.0, 2.0);
    let vector = UVector2::<Ratio>::from(base);
    assert_eq!(vector, uvector![1.0, 2.0]);
    assert_eq!(Vector2::from(vector), base);
}

#[test]
fn directions_are_of_ratios() {
    let direction = Unit::new_normalize(Vector3::new(0.0, 3.0, 4.0));
    assert_matrix_close(UVector3::<Ratio>::from(direction), uvector![0, 0.6, 0.8]);
}

#[test]
fn points_and_translations_are_of_lengths() {
    let vector: UVector2<Length> = uvector![1.0 meter, 2.0 meter];

    let point = Point2::new(1.0, 2.0);
    assert_eq!(UVector2::<Length>::from(point), vector);
    assert_eq!(Point2::from(vector), point);

    let translation = Translation2::new(1.0, 2.0);
    assert_eq!(UVector2::<Length>::from(translation), vector);
    assert_eq!(Translation2::from(vector), translation);
}

#[test]
fn scales_are_of_ratios() {
    let scale = Scale2::new(1.0, 2.0);
    let vector = UVector2::<Ratio>::from(scale);
    assert_eq!(vector, uvector![1.0, 2.0]);
    assert_eq!(Scale2::from(vector), scale);
}

#[test]
fn quaternions_have_the_scalar_part_last() {
    // The scalar part is the first argument of the constructor
    let quaternion = Quaternion::new(4.0, 1.0, 2.0, 3.0);
    let coordinates = UVector4::<Ratio>::from(quaternion);
    assert_eq!(coordinates, uvector![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(Quaternion::from(coordinates), quaternion);

    let identity = UVector4::<Ratio>::from(UnitQuaternion::identity());
    assert_eq!(identity, UVector4::W);
}

#[test]
fn rotations_of_the_space_become_matrices() {
    let vector = Vector3::new(1.0, 2.0, 3.0);
    let expected = UVector3::<Ratio>::from(rotation() * vector);
    let from_quaternion = Uniform::<Ratio, 3, 3>::from(rotation());
    let from_matrix = Uniform::<Ratio, 3, 3>::from(rotation().to_rotation_matrix());
    assert_matrix_close(
        from_quaternion.acting_on() * UVector3::from(vector),
        expected,
    );
    assert_matrix_close(from_matrix.acting_on() * UVector3::from(vector), expected);
}

#[test]
fn rotations_of_the_plane_become_matrices() {
    let (sin, cos) = q!(0.5 radian).sin_cos();
    let expected = qmatrix![cos, -sin; sin, cos];
    assert_matrix_close(Uniform::<Ratio, 2, 2>::from(Rotation2::new(0.5)), expected);
    assert_matrix_close(
        Uniform::<Ratio, 2, 2>::from(UnitComplex::new(0.5)),
        expected,
    );
}

#[test]
fn rotations_of_the_plane_are_angles() {
    let angle = q!(0.5 radian);
    assert_close(Angle::from(Rotation2::from(angle)), angle);
    assert_close(Angle::from(UnitComplex::from(angle)), angle);
}

#[test]
fn points_have_a_last_coordinate_of_one() {
    let point = QVector::<Homogeneous2, 3>::from(Point2::new(5.0, 6.0));
    assert_eq!(point.get::<1>(), q!(6.0 meter));
    assert_eq!(point.get::<2>(), Ratio::from(1.0));
}

#[test]
fn transformations_of_the_plane_become_matrices() {
    let (offset, rotation) = (Translation2::new(3.0, 4.0), UnitComplex::new(0.7));
    let isometry = Isometry2::from_parts(offset, rotation);
    let isometry_matrix = IsometryMatrix2::from_parts(offset, rotation.into());
    let similarity = Similarity2::from_isometry(isometry, 2.0);
    let similarity_matrix = SimilarityMatrix2::from_isometry(isometry_matrix, 2.0);
    let affine = Matrix3::new(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 0.0, 0.0, 1.0);

    assert_transforms_plane(offset, |p| offset * p);
    assert_transforms_plane(Scale2::new(2.0, 3.0), |p| Scale2::new(2.0, 3.0) * p);
    assert_transforms_plane(rotation, |p| rotation * p);
    assert_transforms_plane(rotation.to_rotation_matrix(), |p| rotation * p);
    assert_transforms_plane(isometry, |p| isometry * p);
    assert_transforms_plane(isometry_matrix, |p| isometry * p);
    assert_transforms_plane(similarity, |p| similarity * p);
    assert_transforms_plane(similarity_matrix, |p| similarity * p);
    assert_transforms_plane(Transform2::from_matrix_unchecked(affine), |p| {
        affine.transform_point(&p)
    });
    assert_transforms_plane(Affine2::from_matrix_unchecked(affine), |p| {
        affine.transform_point(&p)
    });
}

#[test]
fn transformations_of_the_space_become_matrices() {
    let (offset, rotation) = (Translation3::new(3.0, 4.0, 5.0), rotation());
    let rotation_matrix: Rotation3<Scalar> = rotation.into();
    let isometry = Isometry3::from_parts(offset, rotation);
    let isometry_matrix = IsometryMatrix3::from_parts(offset, rotation_matrix);
    let similarity = Similarity3::from_isometry(isometry, 2.0);
    let similarity_matrix = SimilarityMatrix3::from_isometry(isometry_matrix, 2.0);
    let scale = Scale3::new(2.0, 3.0, 4.0);
    let affine = Matrix4::from_rows(&[
        Vector4::new(1.0, 2.0, 3.0, 4.0).transpose(),
        Vector4::new(5.0, 6.0, 7.0, 8.0).transpose(),
        Vector4::new(9.0, 1.0, 2.0, 3.0).transpose(),
        Vector4::w().transpose(),
    ]);

    assert_transforms_space(offset, |p| offset * p);
    assert_transforms_space(scale, |p| scale * p);
    assert_transforms_space(rotation, |p| rotation * p);
    assert_transforms_space(rotation_matrix, |p| rotation * p);
    assert_transforms_space(UnitDualQuaternion::from_isometry(&isometry), |p| {
        isometry * p
    });
    assert_transforms_space(isometry, |p| isometry * p);
    assert_transforms_space(isometry_matrix, |p| isometry * p);
    assert_transforms_space(similarity, |p| similarity * p);
    assert_transforms_space(similarity_matrix, |p| similarity * p);
    assert_transforms_space(Transform3::from_matrix_unchecked(affine), |p| {
        affine.transform_point(&p)
    });
    assert_transforms_space(Projective3::from_matrix_unchecked(affine), |p| {
        affine.transform_point(&p)
    });
    assert_transforms_space(Affine3::from_matrix_unchecked(affine), |p| {
        affine.transform_point(&p)
    });
}
