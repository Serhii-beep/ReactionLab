pub(crate) struct GasSnapshotTimes {
    taken_seconds: Vec<f64>,
    capacity: usize,
    spacing_seconds: f64,
}

impl Default for GasSnapshotTimes {
    fn default() -> Self {
        Self { taken_seconds: Vec::new(), capacity: 0, spacing_seconds: Self::SHORTEST_SPACING_SECONDS }
    }
}

impl GasSnapshotTimes {
    const SHORTEST_SPACING_SECONDS: f64 = 0.5;
    const TOLERANCE_SECONDS: f64 = 1e-6;

    pub(crate) fn plan(&mut self, span_seconds: f64, capacity: usize) {
        self.taken_seconds.clear();
        self.capacity = capacity;
        self.spacing_seconds = Self::SHORTEST_SPACING_SECONDS.max(span_seconds / (capacity + 1) as f64);
    }

    pub(crate) fn due(&self, seconds: f64) -> bool {
        self.taken_seconds.len() < self.capacity
            && seconds >= (self.taken_seconds.len() + 1) as f64 * self.spacing_seconds - Self::TOLERANCE_SECONDS
    }

    pub(crate) fn take(&mut self, seconds: f64) {
        self.taken_seconds.push(seconds);
    }

    pub(crate) fn latest_by(&self, seconds: f64) -> Option<(usize, f64)> {
        self.taken_seconds
            .iter()
            .copied()
            .enumerate()
            .rev()
            .find(|(_, taken)| *taken <= seconds + Self::TOLERANCE_SECONDS)
    }

    pub(crate) fn release(&mut self) {
        self.taken_seconds.clear();
    }
}
