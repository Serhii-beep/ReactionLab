use glam::DVec3;

use crate::bench_camera_pose::BenchCameraPose;
use crate::camera_cues::CameraCues;
use crate::camera_key::CameraKey;
use crate::camera_path::CameraPath;
use crate::camera_shake::CameraShake;
use crate::easing::smooth_progress_between;
use crate::lens_focus::LensFocus;
use crate::run_shot::RunShot;
use crate::spherical::Spherical;
use crate::{BenchCamera, PhaseSpans, ReactionScript};

#[derive(Default)]
pub(crate) struct RunCamera {
    shot: Option<RunShot>,
    followed_seconds: f64,
}

impl RunCamera {
    const CLOSE_MARGIN: f64 = 1.3;
    const REACH_MARGIN: f64 = 1.1;
    const TRANSITION_CLOSENESS: f64 = 0.86;
    const REVEAL_WIDENING: f64 = 1.02;
    const REVEAL_LIFT: f64 = 0.1;
    const CLOSE_POLAR_DIP: f64 = 0.05;
    const CLOSE_POLAR_LOWEST: f64 = 0.95;
    const CLOSE_POLAR_HIGHEST: f64 = 1.15;
    const CLOSE_POLAR_TRANSITION_DIP: f64 = 0.03;
    const AZIMUTH_TURN_APPROACH: f64 = 0.35;
    const AZIMUTH_TURN_TRANSITION_STATE: f64 = 0.55;
    const AZIMUTH_TURN_REVEAL: f64 = 0.66;
    const AZIMUTH_TURN_SETTLED: f64 = 0.25;
    const TARGET_SHARE_OF_SHAKE: f64 = 0.6;
    const BOKEH_SCALE: f64 = 1.6;
    const FOCUS_RANGE_OF_GATHERED: f64 = 4.2;
    const VIGNETTE_DEEPENING: f64 = 0.2;
    const DEFOCUS_SHARE_OF_SEPARATION: f64 = 0.45;

    pub(crate) fn directing(&self) -> bool {
        self.shot.is_some()
    }

    pub(crate) fn followed_seconds(&self) -> f64 {
        self.followed_seconds
    }

    pub(crate) fn nearest_distance(&self, distance_per_framed_radius: f64) -> f64 {
        self.shot.as_ref().map_or(f64::INFINITY, |shot| shot.path.nearest_framed_radius * distance_per_framed_radius)
    }

    pub(crate) fn begin(
        &mut self,
        script: &ReactionScript,
        cues: &CameraCues,
        camera: &BenchCamera,
        distance_per_framed_radius: f64,
    ) {
        let BenchCameraPose { position, target } = camera.current_pose();
        let start_view = Spherical::from_offset(position - target);
        let keys = Self::run_keys_of(script, cues, target, start_view, distance_per_framed_radius);

        self.shot = Some(RunShot {
            path: CameraPath::new(keys),
            shake: CameraShake::new(
                cues.release_seconds,
                script.duration_seconds,
                cues.shown_enthalpy_kilojoules_per_mole,
            ),
            phases: script.phases,
            focus_range: cues.gathered.radius * Self::FOCUS_RANGE_OF_GATHERED,
        });
    }

    pub(crate) fn follow(
        &mut self,
        seconds: f64,
        camera: &mut BenchCamera,
        distance_per_framed_radius: f64,
    ) -> Option<LensFocus> {
        let shot = self.shot.as_ref()?;

        self.followed_seconds = seconds;

        let (mut target, framed_view) = shot.path.sample_at(seconds);
        let camera_distance = framed_view.radius * distance_per_framed_radius;
        let shake_offset = shot.shake.offset_at(seconds, camera_distance);
        let mut position =
            Spherical { radius: camera_distance, phi: framed_view.phi, theta: framed_view.theta }.offset() + target;

        position += shake_offset;
        target.x += shake_offset.x * Self::TARGET_SHARE_OF_SHAKE;
        target.y += shake_offset.y * Self::TARGET_SHARE_OF_SHAKE;
        target.z += shake_offset.z * Self::TARGET_SHARE_OF_SHAKE;
        camera.look_from(position, target);

        let engagement = Self::lens_engagement_at(&shot.phases, seconds);

        Some(LensFocus {
            focus_distance: camera_distance,
            focus_range: shot.focus_range,
            bokeh_scale: Self::BOKEH_SCALE * engagement,
            vignette_deepening: Self::VIGNETTE_DEEPENING * engagement,
        })
    }

    pub(crate) fn end(&mut self) {
        self.shot = None;
    }

    fn lens_engagement_at(phases: &PhaseSpans, seconds: f64) -> f64 {
        let separation = phases.separation;
        let defocus_end_seconds =
            separation.start + Self::DEFOCUS_SHARE_OF_SEPARATION * (separation.end - separation.start);

        smooth_progress_between(0.0, phases.approach.end, seconds)
            * (1.0 - smooth_progress_between(separation.start, defocus_end_seconds, seconds))
    }

    fn run_keys_of(
        script: &ReactionScript,
        cues: &CameraCues,
        start_target: DVec3,
        start_view: Spherical,
        distance_per_framed_radius: f64,
    ) -> Vec<CameraKey> {
        let phases = &script.phases;
        let center = cues.gathered.center;
        let radius = cues.gathered.radius;
        let reveal_target = DVec3::new(center.x, center.y + Self::REVEAL_LIFT, center.z);
        let settled_radius =
            cues.final_bounds.bounding_radius().max(BenchCamera::SMALLEST_FRAMED_RADIUS) * BenchCamera::FRAMING_MARGIN;
        let close = radius * Self::CLOSE_MARGIN;
        let close_polar =
            (start_view.phi - Self::CLOSE_POLAR_DIP).clamp(Self::CLOSE_POLAR_LOWEST, Self::CLOSE_POLAR_HIGHEST);
        let azimuth = start_view.theta;
        let framed_at = |seconds: f64, target: DVec3, authored: f64| {
            authored.max(cues.reach_at(seconds, target) * Self::REACH_MARGIN)
        };

        vec![
            CameraKey {
                seconds: 0.0,
                target: start_target,
                framed_radius: start_view.radius / distance_per_framed_radius,
                azimuth_radians: azimuth,
                polar_radians: start_view.phi,
            },
            CameraKey {
                seconds: phases.approach.end,
                target: center,
                framed_radius: framed_at(phases.approach.end, center, close),
                azimuth_radians: azimuth + Self::AZIMUTH_TURN_APPROACH,
                polar_radians: close_polar,
            },
            CameraKey {
                seconds: phases.transition_state.end,
                target: center,
                framed_radius: framed_at(phases.transition_state.end, center, close * Self::TRANSITION_CLOSENESS),
                azimuth_radians: azimuth + Self::AZIMUTH_TURN_TRANSITION_STATE,
                polar_radians: close_polar - Self::CLOSE_POLAR_TRANSITION_DIP,
            },
            CameraKey {
                seconds: phases.bonds_form.end,
                target: reveal_target,
                framed_radius: framed_at(phases.bonds_form.end, reveal_target, close * Self::REVEAL_WIDENING),
                azimuth_radians: azimuth + Self::AZIMUTH_TURN_REVEAL,
                polar_radians: close_polar,
            },
            CameraKey {
                seconds: script.duration_seconds,
                target: cues.final_bounds.center(),
                framed_radius: settled_radius,
                azimuth_radians: azimuth + Self::AZIMUTH_TURN_SETTLED,
                polar_radians: start_view.phi,
            },
        ]
    }
}
