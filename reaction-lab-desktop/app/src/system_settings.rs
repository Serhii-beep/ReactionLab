#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SystemSettings {
    pub(crate) wheel_lines: f32,
    pub(crate) double_click_seconds: f64,
    pub(crate) reduced_motion: bool,
}

impl SystemSettings {
    const DEFAULT_WHEEL_LINES: f32 = 3.0;
    const DEFAULT_DOUBLE_CLICK_SECONDS: f64 = 0.5;

    #[cfg(windows)]
    pub(crate) fn read() -> Self {
        use crate::windows_settings::WindowsSettings;

        Self {
            wheel_lines: WindowsSettings::wheel_lines()
                .filter(|lines| *lines > 0 && *lines != u32::MAX)
                .map_or(Self::DEFAULT_WHEEL_LINES, |lines| lines as f32),
            double_click_seconds: WindowsSettings::double_click_seconds()
                .filter(|seconds| *seconds > 0.0)
                .unwrap_or(Self::DEFAULT_DOUBLE_CLICK_SECONDS),
            reduced_motion: WindowsSettings::reduced_motion(),
        }
    }

    #[cfg(not(windows))]
    pub(crate) fn read() -> Self {
        Self {
            wheel_lines: Self::DEFAULT_WHEEL_LINES,
            double_click_seconds: Self::DEFAULT_DOUBLE_CLICK_SECONDS,
            reduced_motion: false,
        }
    }
}
