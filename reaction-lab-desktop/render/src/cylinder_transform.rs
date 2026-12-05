use glam::{DMat4, DQuat, DVec3};

pub(crate) fn cylinder_between(start: DVec3, end: DVec3, radius: f64) -> DMat4 {
    let axis = end - start;
    let length = axis.length();

    if length == 0.0 {
        return DMat4::from_scale_rotation_translation(DVec3::splat(radius), DQuat::IDENTITY, start);
    }

    let direction = axis * (1.0 / length);
    let rotation = if direction.y + 1.0 < 1e-8 {
        DQuat::from_xyzw(0.0, 0.0, 1.0, 0.0)
    } else {
        DQuat::from_xyzw(direction.z, 0.0, -direction.x, direction.y + 1.0).normalize()
    };

    DMat4::from_scale_rotation_translation(DVec3::new(radius, length, radius), rotation, (start + end) * 0.5)
}
