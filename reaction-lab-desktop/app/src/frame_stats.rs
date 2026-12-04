use std::time::Instant;

pub struct FrameStats {
    last_report: Instant,
    frames: u32,
}

impl FrameStats {
    const ARGUMENT: &str = "--stats";
    const REPORT_SECONDS: f64 = 0.5;

    pub fn from_arguments() -> Option<Self> {
        std::env::args_os()
            .skip(1)
            .any(|argument| argument == Self::ARGUMENT)
            .then(|| Self { last_report: Instant::now(), frames: 0 })
    }

    pub fn count(&mut self, now: Instant, interval_seconds: f64, gpu_milliseconds: Option<f64>, quality: &str) {
        self.frames += 1;

        let elapsed_seconds = (now - self.last_report).as_secs_f64();

        if elapsed_seconds < Self::REPORT_SECONDS {
            return;
        }

        let gpu =
            gpu_milliseconds.map_or_else(|| "unmeasured".to_owned(), |milliseconds| format!("{milliseconds:.2} ms"));

        println!(
            "{:.0} fps, frame {:.1} ms, GPU {gpu}, quality {quality}",
            f64::from(self.frames) / elapsed_seconds,
            interval_seconds * 1000.0,
        );
        self.frames = 0;
        self.last_report = now;
    }
}
