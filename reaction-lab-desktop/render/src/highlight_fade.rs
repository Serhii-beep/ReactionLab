use std::collections::HashMap;

pub(crate) struct HighlightFade {
    level_by_unit_id: HashMap<String, f64>,
    target_level_by_unit_id: HashMap<String, f64>,
    reduced_motion: bool,
}

impl HighlightFade {
    const RISE_SECONDS: f64 = 0.2;
    const FALL_SECONDS: f64 = 0.3;

    pub(crate) fn new() -> Self {
        Self { level_by_unit_id: HashMap::new(), target_level_by_unit_id: HashMap::new(), reduced_motion: false }
    }

    pub(crate) fn level_by_unit_id(&self) -> &HashMap<String, f64> {
        &self.level_by_unit_id
    }

    pub(crate) fn set_reduced_motion(&mut self, enabled: bool) {
        self.reduced_motion = enabled;
    }

    pub(crate) fn set_target_levels(&mut self, target_level_by_unit_id: HashMap<String, f64>) {
        self.target_level_by_unit_id = target_level_by_unit_id;
    }

    pub(crate) fn update(&mut self, delta_seconds: f64) -> bool {
        let mut moving = false;
        let stride_scale = if self.reduced_motion { None } else { Some(delta_seconds) };

        for (unit_id, &target) in &self.target_level_by_unit_id {
            moving = Self::step(&mut self.level_by_unit_id, unit_id, target, stride_scale) || moving;
        }

        let fading: Vec<String> = self
            .level_by_unit_id
            .keys()
            .filter(|unit_id| !self.target_level_by_unit_id.contains_key(*unit_id))
            .cloned()
            .collect();

        for unit_id in fading {
            moving = Self::step(&mut self.level_by_unit_id, &unit_id, 0.0, stride_scale) || moving;
        }

        moving
    }

    fn step(
        level_by_unit_id: &mut HashMap<String, f64>,
        unit_id: &str,
        target: f64,
        delta_seconds: Option<f64>,
    ) -> bool {
        let level = level_by_unit_id.get(unit_id).copied().unwrap_or(0.0);

        if level == target {
            return false;
        }

        let seconds = if target > level { Self::RISE_SECONDS } else { Self::FALL_SECONDS };
        let stride = delta_seconds.map_or(1.0, |delta_seconds| delta_seconds / seconds);
        let next_level = if level < target { target.min(level + stride) } else { target.max(level - stride) };

        if next_level == 0.0 {
            level_by_unit_id.remove(unit_id);
        } else {
            level_by_unit_id.insert(unit_id.to_owned(), next_level);
        }

        true
    }
}
