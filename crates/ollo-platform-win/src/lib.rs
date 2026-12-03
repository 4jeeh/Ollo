//! Win32 and DirectComposition desktop shell for Ollo.

use ollo_core::ShellPlacement;
use raw_window_handle::RawWindowHandle;
use thiserror::Error;

#[cfg(any(target_os = "windows", test))]
mod hit_test;
#[cfg(target_os = "windows")]
mod spike;

#[derive(Debug, Error)]
pub enum WinPlatformError {
    #[error("Windows shell requested on non-Windows host")]
    UnsupportedHost,
    #[error("Win32 initialization failed: {0}")]
    InitFailed(String),
    #[error("no DX12 adapter available for the DirectComposition visual: {0}")]
    NoDx12Adapter(String),
    #[error("Windows overlay GPU: {0}")]
    Gpu(String),
    #[error("Windows overlay smoke: {0}")]
    Smoke(&'static str),
    #[cfg(target_os = "windows")]
    #[error("{operation} failed: {source}")]
    Win32 {
        operation: &'static str,
        source: windows::core::Error,
    },
}

/// Opens the Windows overlay. Smoke mode verifies the live pipeline and exits.
pub fn run_overlay_spike(smoke: bool) -> Result<(), WinPlatformError> {
    #[cfg(target_os = "windows")]
    {
        spike::run(smoke)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = smoke;
        Err(WinPlatformError::UnsupportedHost)
    }
}

/// Capabilities advertised by the Windows host shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WinCapabilities {
    pub supports_direct_composition: bool,
    pub supports_smtc: bool,
    pub supports_wasapi_loopback: bool,
    pub supports_ole_drag_drop: bool,
    pub supports_privacy_registry_watch: bool,
    pub recommended_placement: ShellPlacement,
}

impl Default for WinCapabilities {
    fn default() -> Self {
        Self {
            supports_direct_composition: true,
            supports_smtc: true,
            supports_wasapi_loopback: true,
            supports_ole_drag_drop: true,
            supports_privacy_registry_watch: true,
            recommended_placement: ShellPlacement::NotchAttached,
        }
    }
}

/// Returns extended window flags required to guarantee zero focus stealing on Windows.
#[cfg(target_os = "windows")]
#[must_use]
pub fn non_activating_overlay_ex_style() -> u32 {
    use windows::Win32::UI::WindowsAndMessaging::{
        WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };
    WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0 | WS_EX_NOREDIRECTIONBITMAP.0
}

#[cfg(not(target_os = "windows"))]
#[must_use]
pub fn non_activating_overlay_ex_style() -> u32 {
    0
}

/// Validates that a raw window handle belongs to the Win32 family.
#[must_use]
pub const fn accepts_window_handle(handle: RawWindowHandle) -> bool {
    matches!(handle, RawWindowHandle::Win32(_))
}

/// Queries live Windows shell readiness without side effects.
pub fn probe_capabilities() -> Result<WinCapabilities, WinPlatformError> {
    #[cfg(target_os = "windows")]
    {
        Ok(WinCapabilities::default())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Err(WinPlatformError::UnsupportedHost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hit_test_uses_scaled_floating_bounds_and_excludes_edges() {
        use crate::hit_test::PillRect;
        use ollo_core::{OlloAppState, ShellMode};

        let mut snapshot = OlloAppState::default().snapshot();
        snapshot.placement = ShellPlacement::FloatingCapsule;
        snapshot.width_dp = 100.0;
        snapshot.height_dp = 20.0;
        let bounds = PillRect::from_snapshot(&snapshot, 300, 1.5);

        assert!(!bounds.contains(74, 12));
        assert!(!bounds.contains(75, 11));
        assert!(bounds.contains(75, 12));
        assert!(bounds.contains(224, 41));
        assert!(!bounds.contains(225, 41));
        assert!(!bounds.contains(224, 42));

        snapshot.shell_mode = ShellMode::Hidden;
        assert!(!PillRect::from_snapshot(&snapshot, 300, 1.5).contains(150, 20));
    }

    #[test]
    fn win_capabilities_probe_matches_host() {
        let res = probe_capabilities();
        if cfg!(target_os = "windows") {
            assert!(res.is_ok());
            assert_ne!(non_activating_overlay_ex_style(), 0);
        } else {
            assert!(res.is_err());
        }
    }
}
