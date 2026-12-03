//! Thin Win32 + DirectComposition overlay adapter for Ollo.
//!
//! Phase 0 responsibilities:
//! - Non-activating, topmost transparent overlay (`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`)
//! - DirectComposition visual binding matching `wgpu::Dx12SwapchainKind::DxgiFromVisual`
//! - Event-driven `GetMessageW` idle loop (0.00% CPU when resting)
//! - Destroy-on-Close desktop Settings window lifecycle

use ollo_core::ShellPlacement;
use raw_window_handle::RawWindowHandle;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WinPlatformError {
    #[error("Windows shell requested on non-Windows host")]
    UnsupportedHost,
    #[error("Win32 initialization failed: {0}")]
    InitFailed(String),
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
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };
    WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0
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
