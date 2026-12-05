use glam::{DQuat, DVec3};

pub(crate) fn scaled_down(vector: DVec3, divisor: f64) -> DVec3 {
    vector * (1.0 / divisor)
}

pub(crate) fn length_of(vector: DVec3) -> f64 {
    (vector.x * vector.x + vector.y * vector.y + vector.z * vector.z).sqrt()
}

pub(crate) fn normalized(vector: DVec3) -> DVec3 {
    let length = length_of(vector);

    scaled_down(vector, if length == 0.0 { 1.0 } else { length })
}

pub(crate) fn distance_between(first: DVec3, second: DVec3) -> f64 {
    distance_squared_between(first, second).sqrt()
}

pub(crate) fn distance_squared_between(first: DVec3, second: DVec3) -> f64 {
    let dx = first.x - second.x;
    let dy = first.y - second.y;
    let dz = first.z - second.z;

    dx * dx + dy * dy + dz * dz
}

pub(crate) fn lerped(from: DVec3, to: DVec3, amount: f64) -> DVec3 {
    DVec3::new(from.x + (to.x - from.x) * amount, from.y + (to.y - from.y) * amount, from.z + (to.z - from.z) * amount)
}

pub(crate) fn cross_of(first: DVec3, second: DVec3) -> DVec3 {
    DVec3::new(
        first.y * second.z - first.z * second.y,
        first.z * second.x - first.x * second.z,
        first.x * second.y - first.y * second.x,
    )
}

pub(crate) fn dot_of(first: DVec3, second: DVec3) -> f64 {
    first.x * second.x + first.y * second.y + first.z * second.z
}

pub(crate) fn rotated(vector: DVec3, turn: DQuat) -> DVec3 {
    let tx = 2.0 * (turn.y * vector.z - turn.z * vector.y);
    let ty = 2.0 * (turn.z * vector.x - turn.x * vector.z);
    let tz = 2.0 * (turn.x * vector.y - turn.y * vector.x);

    DVec3::new(
        vector.x + turn.w * tx + turn.y * tz - turn.z * ty,
        vector.y + turn.w * ty + turn.z * tx - turn.x * tz,
        vector.z + turn.w * tz + turn.x * ty - turn.y * tx,
    )
}

pub(crate) fn turn_between_unit_vectors(from: DVec3, to: DVec3) -> DQuat {
    let mut r = dot_of(from, to) + 1.0;
    let (x, y, z);

    if r < 1e-8 {
        r = 0.0;

        if from.x.abs() > from.z.abs() {
            (x, y, z) = (-from.y, from.x, 0.0);
        } else {
            (x, y, z) = (0.0, -from.z, from.y);
        }
    } else {
        (x, y, z) = (from.y * to.z - from.z * to.y, from.z * to.x - from.x * to.z, from.x * to.y - from.y * to.x);
    }

    normalized_turn(DQuat::from_xyzw(x, y, z, r))
}

pub(crate) fn normalized_turn(turn: DQuat) -> DQuat {
    let length = (turn.x * turn.x + turn.y * turn.y + turn.z * turn.z + turn.w * turn.w).sqrt();

    if length == 0.0 {
        return DQuat::IDENTITY;
    }

    let inverse = 1.0 / length;

    DQuat::from_xyzw(turn.x * inverse, turn.y * inverse, turn.z * inverse, turn.w * inverse)
}

pub(crate) fn multiplied_turns(first: DQuat, second: DQuat) -> DQuat {
    let (qax, qay, qaz, qaw) = (first.x, first.y, first.z, first.w);
    let (qbx, qby, qbz, qbw) = (second.x, second.y, second.z, second.w);

    DQuat::from_xyzw(
        qax * qbw + qaw * qbx + qay * qbz - qaz * qby,
        qay * qbw + qaw * qby + qaz * qbx - qax * qbz,
        qaz * qbw + qaw * qbz + qax * qby - qay * qbx,
        qaw * qbw - qax * qbx - qay * qby - qaz * qbz,
    )
}

pub(crate) fn slerped(from: DQuat, to: DQuat, amount: f64) -> DQuat {
    let (mut x, mut y, mut z, mut w) = (to.x, to.y, to.z, to.w);
    let mut dot = from.x * to.x + from.y * to.y + from.z * to.z + from.w * to.w;

    if dot < 0.0 {
        (x, y, z, w) = (-x, -y, -z, -w);
        dot = -dot;
    }

    let mut s = 1.0 - amount;
    let mut t = amount;

    if dot < 0.9995 {
        let theta = dot.acos();
        let sin = theta.sin();

        s = (s * theta).sin() / sin;
        t = (t * theta).sin() / sin;

        return DQuat::from_xyzw(from.x * s + x * t, from.y * s + y * t, from.z * s + z * t, from.w * s + w * t);
    }

    normalized_turn(DQuat::from_xyzw(from.x * s + x * t, from.y * s + y * t, from.z * s + z * t, from.w * s + w * t))
}
