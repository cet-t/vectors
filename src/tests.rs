use crate::{Vector2, Vector3, Vector4};

fn assert_close(a: f32, b: f32) {
    let eps = 1e-5;
    assert!((a - b).abs() < eps, "left: {a}, right: {b}");
}

fn assert_vector2_close(a: Vector2<f32>, b: Vector2<f32>) {
    assert_close(a.x, b.x);
    assert_close(a.y, b.y);
}

fn assert_vector3_close(a: Vector3<f32>, b: Vector3<f32>) {
    assert_close(a.x, b.x);
    assert_close(a.y, b.y);
    assert_close(a.z, b.z);
}

fn assert_vector4_close(a: Vector4<f32>, b: Vector4<f32>) {
    assert_close(a.x, b.x);
    assert_close(a.y, b.y);
    assert_close(a.z, b.z);
    assert_close(a.w, b.w);
}

#[test]
fn vector2_properties_work() {
    assert_eq!(Vector2::<f32>::zero(), Vector2::new(0.0, 0.0));
    assert_eq!(Vector2::<f32>::one(), Vector2::new(1.0, 1.0));
    assert_eq!(Vector2::<f32>::up(), Vector2::new(0.0, 1.0));
    assert_eq!(Vector2::<f32>::down(), Vector2::new(0.0, -1.0));
    assert_eq!(Vector2::<f32>::left(), Vector2::new(-1.0, 0.0));
    assert_eq!(Vector2::<f32>::right(), Vector2::new(1.0, 0.0));
}

#[test]
fn vector3_properties_work() {
    assert_eq!(Vector3::<f32>::zero(), Vector3::new(0.0, 0.0, 0.0));
    assert_eq!(Vector3::<f32>::one(), Vector3::new(1.0, 1.0, 1.0));
    assert_eq!(Vector3::<f32>::forward(), Vector3::new(0.0, 0.0, 1.0));
    assert_eq!(Vector3::<f32>::back(), Vector3::new(0.0, 0.0, -1.0));
}

#[test]
fn vector4_properties_work() {
    assert_eq!(Vector4::<f32>::zero(), Vector4::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(Vector4::<f32>::one(), Vector4::new(1.0, 1.0, 1.0, 1.0));
}

#[test]
fn vector_common_methods_work() {
    let a = Vector3::new(1.0, 2.0, 3.0);
    let b = Vector3::new(4.0, 5.0, 6.0);
    assert_eq!(a + b, Vector3::new(5.0, 7.0, 9.0));
    assert_eq!(b - a, Vector3::new(3.0, 3.0, 3.0));
    assert_eq!(-a, Vector3::new(-1.0, -2.0, -3.0));
    assert_eq!(a * 2.0, Vector3::new(2.0, 4.0, 6.0));
    assert_eq!(2.0 * a, Vector3::new(2.0, 4.0, 6.0));
    assert_eq!(b / 2.0, Vector3::new(2.0, 2.5, 3.0));
    assert_eq!(a.dot(b), 32.0);
    assert_close(a.magnitude(), 14.0_f32.sqrt());
    assert_eq!(a.sqr_magnitude(), 14.0);
}

#[test]
fn vector_lerp_and_distance_work() {
    let a = Vector2::new(0.0, 0.0);
    let b = Vector2::new(10.0, 20.0);
    assert_eq!(a.lerp(b, 0.5), Vector2::new(5.0, 10.0));
    assert_eq!(a.lerp(b, 2.0), b);
    assert_eq!(a.lerp_unclamped(b, 2.0), Vector2::new(20.0, 40.0));
    assert_close(a.distance(Vector2::new(3.0, 4.0)), 5.0);
}

#[test]
fn vector_normalize_and_clamp_work() {
    assert_vector3_close(
        Vector3::new(3.0, 0.0, 4.0).normalized(),
        Vector3::new(0.6, 0.0, 0.8),
    );
    assert_eq!(Vector3::<f32>::zero().normalized(), Vector3::zero());
    assert_vector3_close(
        Vector3::new(6.0, 0.0, 8.0).clamp_magnitude(5.0),
        Vector3::new(3.0, 0.0, 4.0),
    );
    assert_vector2_close(Vector2::new(3.0, 4.0).normalized(), Vector2::new(0.6, 0.8));
    assert_vector4_close(
        Vector4::new(0.0, 0.0, 0.0, 5.0).normalized(),
        Vector4::new(0.0, 0.0, 0.0, 1.0),
    );
}

#[test]
fn vector_angles_work() {
    assert_close(Vector2::right().angle(Vector2::up()), 90.0);
    assert_close(Vector2::right().signed_angle(Vector2::up()), 90.0);
    assert_close(Vector2::up().signed_angle(Vector2::right()), -90.0);
    assert_close(
        Vector3::right().signed_angle(Vector3::up(), Vector3::forward()),
        90.0,
    );
}

#[test]
fn vector_specific_methods_work() {
    assert_eq!(Vector2::<f32>::right().perpendicular(), Vector2::up());
    assert_eq!(
        Vector3::<f32>::right().cross(Vector3::up()),
        Vector3::forward()
    );
    assert_eq!(
        Vector3::new(2.0, 2.0, 0.0).project(Vector3::right()),
        Vector3::new(2.0, 0.0, 0.0)
    );
    assert_eq!(
        Vector3::new(2.0, 2.0, 0.0).project_on_plane(Vector3::up()),
        Vector3::new(2.0, 0.0, 0.0)
    );
    assert_eq!(
        Vector4::new(2.0, 2.0, 0.0, 0.0).project(Vector4::new(1.0, 0.0, 0.0, 0.0)),
        Vector4::new(2.0, 0.0, 0.0, 0.0)
    );
}

#[test]
fn vector_reflect_move_scale_min_max_work() {
    assert_eq!(
        Vector2::new(1.0, -1.0).reflect(Vector2::up()),
        Vector2::new(1.0, 1.0)
    );
    assert_eq!(
        Vector2::zero().move_towards(Vector2::new(10.0, 0.0), 3.0),
        Vector2::new(3.0, 0.0)
    );
    assert_eq!(
        Vector2::new(1.0, 2.0).scale(Vector2::new(3.0, 4.0)),
        Vector2::new(3.0, 8.0)
    );
    assert_eq!(
        Vector2::new(1.0, 4.0).min(Vector2::new(2.0, 3.0)),
        Vector2::new(1.0, 3.0)
    );
    assert_eq!(
        Vector2::new(1.0, 4.0).max(Vector2::new(2.0, 3.0)),
        Vector2::new(2.0, 4.0)
    );
}

#[test]
fn vector_conversions_and_index_work() {
    let mut vector = Vector4::from_slice([1.0, 2.0, 3.0, 4.0]);
    assert_eq!(vector.as_slice(), [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(vector.as_tuple(), (1.0, 2.0, 3.0, 4.0));
    vector[2] = 9.0;
    assert_eq!(vector[2], 9.0);
    assert_eq!(vector.with_w(5.0).w(), 5.0);
}

#[test]
fn vector_map_and_set_work() {
    let mut vector = Vector3::new(1.0, 2.0, 3.0);
    vector.set(4.0, 5.0, 6.0);
    assert_eq!(vector, Vector3::new(4.0, 5.0, 6.0));
    assert_eq!(vector.map(|x, y, z| [z, y, x]), Vector3::new(6.0, 5.0, 4.0));
}

#[test]
fn game() {
    let mut player = Vector2::new(0.1_f32, -2.3);
    assert_eq!(player, Vector2::new(0.1, -2.3));

    player.x += 0.2;
    assert_eq!(player, Vector2::new(0.1 + 0.2, -2.3));

    std::hint::black_box(player);
}
