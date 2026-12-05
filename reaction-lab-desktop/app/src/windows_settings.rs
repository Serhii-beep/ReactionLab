use std::ffi::c_void;

use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    SPI_GETCLIENTAREAANIMATION, SPI_GETWHEELSCROLLLINES, SystemParametersInfoW,
};

pub(crate) struct WindowsSettings;

impl WindowsSettings {
    pub(crate) fn wheel_lines() -> Option<u32> {
        let mut lines: u32 = 0;
        // SAFETY: SPI_GETWHEELSCROLLLINES writes one UINT through the pointer, which points at `lines` for the call.
        let read = unsafe { SystemParametersInfoW(SPI_GETWHEELSCROLLLINES, 0, (&raw mut lines).cast::<c_void>(), 0) };

        (read != 0).then_some(lines)
    }

    pub(crate) fn double_click_seconds() -> Option<f64> {
        // SAFETY: GetDoubleClickTime takes no arguments and only reads the user's setting.
        let milliseconds = unsafe { GetDoubleClickTime() };

        (milliseconds > 0).then(|| f64::from(milliseconds) / 1000.0)
    }

    pub(crate) fn reduced_motion() -> bool {
        let mut animates: i32 = 1;
        // SAFETY: SPI_GETCLIENTAREAANIMATION writes one BOOL through the pointer, which points at `animates` for the call.
        let read =
            unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animates).cast::<c_void>(), 0) };

        read != 0 && animates == 0
    }
}
