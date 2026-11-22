use glam::DVec3;

const SHORTEST_SMOOTH_TIME: f64 = 0.0001;

pub(crate) fn smooth_damp(current: f64, target: f64, velocity: &mut f64, smooth_time: f64, delta_seconds: f64) -> f64 {
    let (omega, decay) = spring(smooth_time, delta_seconds);
    let change = current - target;
    let reachable_target = current - change;
    let carried = (*velocity + omega * change) * delta_seconds;

    *velocity = (*velocity - omega * carried) * decay;

    let output = reachable_target + (change + carried) * decay;

    if (target - current > 0.0) == (output > target) {
        *velocity = 0.0;

        return target;
    }

    output
}

pub(crate) fn smooth_damp_point(
    current: &mut DVec3,
    target: DVec3,
    velocity: &mut DVec3,
    smooth_time: f64,
    delta_seconds: f64,
) {
    let (omega, decay) = spring(smooth_time, delta_seconds);
    let change = *current - target;
    let reachable_target = *current - change;
    let carried = (*velocity + omega * change) * delta_seconds;

    *velocity = (*velocity - omega * carried) * decay;
    *current = reachable_target + (change + carried) * decay;
}

fn spring(smooth_time: f64, delta_seconds: f64) -> (f64, f64) {
    let omega = 2.0 / smooth_time.max(SHORTEST_SMOOTH_TIME);
    let omega_time = omega * delta_seconds;
    let decay =
        1.0 / (1.0 + omega_time + 0.48 * omega_time * omega_time + 0.235 * omega_time * omega_time * omega_time);

    (omega, decay)
}
