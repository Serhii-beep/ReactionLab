use glam::DVec3;

pub(crate) struct RaySegment;

impl RaySegment {
    pub(crate) fn distance_squared(origin: DVec3, direction: DVec3, from: DVec3, to: DVec3) -> (f64, DVec3) {
        let segment_center = (from + to) * 0.5;
        let segment_direction = (to - from).normalize_or_zero();
        let difference = origin - segment_center;
        let segment_extent = from.distance(to) * 0.5;
        let a01 = -direction.dot(segment_direction);
        let b0 = difference.dot(direction);
        let b1 = -difference.dot(segment_direction);
        let c = difference.length_squared();
        let determinant = (1.0 - a01 * a01).abs();
        let (along_ray, squared_distance) = if determinant > 0.0 {
            let mut s0 = a01 * b1 - b0;
            let mut s1 = a01 * b0 - b1;
            let extent_determinant = segment_extent * determinant;

            if s0 >= 0.0 {
                if s1 >= -extent_determinant {
                    if s1 <= extent_determinant {
                        let inverse = 1.0 / determinant;

                        s0 *= inverse;
                        s1 *= inverse;

                        (s0, s0 * (s0 + a01 * s1 + 2.0 * b0) + s1 * (a01 * s0 + s1 + 2.0 * b1) + c)
                    } else {
                        s1 = segment_extent;
                        s0 = (-(a01 * s1 + b0)).max(0.0);

                        (s0, -s0 * s0 + s1 * (s1 + 2.0 * b1) + c)
                    }
                } else {
                    s1 = -segment_extent;
                    s0 = (-(a01 * s1 + b0)).max(0.0);

                    (s0, -s0 * s0 + s1 * (s1 + 2.0 * b1) + c)
                }
            } else if s1 <= -extent_determinant {
                s0 = (-(-a01 * segment_extent + b0)).max(0.0);
                s1 = if s0 > 0.0 { -segment_extent } else { (-b1).clamp(-segment_extent, segment_extent) };

                (s0, -s0 * s0 + s1 * (s1 + 2.0 * b1) + c)
            } else if s1 <= extent_determinant {
                s1 = (-b1).clamp(-segment_extent, segment_extent);

                (0.0, s1 * (s1 + 2.0 * b1) + c)
            } else {
                s0 = (-(a01 * segment_extent + b0)).max(0.0);
                s1 = if s0 > 0.0 { segment_extent } else { (-b1).clamp(-segment_extent, segment_extent) };

                (s0, -s0 * s0 + s1 * (s1 + 2.0 * b1) + c)
            }
        } else {
            let s1 = if a01 > 0.0 { -segment_extent } else { segment_extent };
            let s0 = (-(a01 * s1 + b0)).max(0.0);

            (s0, -s0 * s0 + s1 * (s1 + 2.0 * b1) + c)
        };

        (squared_distance, origin + direction * along_ray)
    }
}
