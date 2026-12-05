use crate::dynamics_schedule::DynamicsSchedule;
use crate::easing::{smooth_progress_between, smooth_progress_integral_between};

pub(crate) const AIR_DRAG_PER_SECOND: f64 = 1.1;

const COOLING_FRICTION_PER_SECOND: f64 = 2.6;
const COOLING_START_AFTER_RELEASE_SECONDS: f64 = 0.5;
const COOLING_FULL_AFTER_RELEASE_SECONDS: f64 = 1.6;

pub(crate) fn cooling_at(schedule: &DynamicsSchedule, seconds: f64) -> f64 {
    smooth_progress_between(
        schedule.release_seconds + COOLING_START_AFTER_RELEASE_SECONDS,
        schedule.release_seconds + COOLING_FULL_AFTER_RELEASE_SECONDS,
        seconds,
    )
}

pub(crate) fn air_friction_per_second_at(schedule: &DynamicsSchedule, seconds: f64) -> f64 {
    AIR_DRAG_PER_SECOND + COOLING_FRICTION_PER_SECOND * cooling_at(schedule, seconds)
}

pub(crate) fn energy_kept_at(schedule: &DynamicsSchedule, seconds: f64) -> f64 {
    let drag_seconds = (seconds - schedule.release_seconds).max(0.0);
    let cooling_seconds = smooth_progress_integral_between(
        schedule.release_seconds + COOLING_START_AFTER_RELEASE_SECONDS,
        schedule.release_seconds + COOLING_FULL_AFTER_RELEASE_SECONDS,
        seconds,
    );

    (-(AIR_DRAG_PER_SECOND * drag_seconds + COOLING_FRICTION_PER_SECOND * cooling_seconds)).exp()
}
