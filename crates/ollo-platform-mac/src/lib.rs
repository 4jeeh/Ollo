//! Thin macOS `NSPanel` overlay shell adapter for Ollo.
//!
//! Target baseline: macOS 13 Ventura+ (Universal `arm64` / `x86_64`), prioritizing
//! non-notch displays while automatically switching to `ShellPlacement::NotchSplit`
//! when `NSScreen.safeAreaInsets.top > 0` indicates a physical camera housing.

use ollo_core::ShellPlacement;
use raw_window_handle::RawWindowHandle;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MacPlatformError {
    #[error("macOS shell requested on non-macOS host")]
    UnsupportedHost,
}

/// Geometry metadata passed from AppKit `NSScreen` into `ollo-core`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacScreenMetrics {
    pub has_hardware_notch: bool,
    pub notch_width_dp: f32,
    pub menu_bar_height_dp: f32,
}

impl MacScreenMetrics {
    /// Recommends placement mode without breaking non-notch vs notched MacBooks.
    #[must_use]
    pub const fn recommended_placement(self) -> ShellPlacement {
        if self.has_hardware_notch {
            ShellPlacement::NotchSplit
        } else {
            ShellPlacement::FloatingCapsule
        }
    }
}

/// Capabilities advertised by the macOS host shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacCapabilities {
    pub supports_nonactivating_nspanel: bool,
    pub supports_metal_layer: bool,
    pub supports_cocoa_drag_drop: bool,
    pub screencapturekit_audio_opt_in: bool,
}

/// Validates that a raw window handle belongs to the AppKit (`NSPanel`) family.
#[must_use]
pub const fn accepts_window_handle(handle: RawWindowHandle) -> bool {
    matches!(handle, RawWindowHandle::AppKit(_))
}

pub fn probe_capabilities() -> Result<MacCapabilities, MacPlatformError> {
    #[cfg(target_os = "macos")]
    {
        Ok(MacCapabilities {
            supports_nonactivating_nspanel: true,
            supports_metal_layer: true,
            supports_cocoa_drag_drop: true,
            screencapturekit_audio_opt_in: true,
        })
    }
    #[cfg(not(target_os = "macos"))]
    {
        Err(MacPlatformError::UnsupportedHost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_floating_for_non_notch_and_split_for_notch() {
        let non_notch = MacScreenMetrics {
            has_hardware_notch: false,
            notch_width_dp: 0.0,
            menu_bar_height_dp: 24.0,
        };
        assert_eq!(
            non_notch.recommended_placement(),
            ShellPlacement::FloatingCapsule
        );

        let notched = MacScreenMetrics {
            has_hardware_notch: true,
            notch_width_dp: 180.0,
            menu_bar_height_dp: 37.0,
        };
        assert_eq!(notched.recommended_placement(), ShellPlacement::NotchSplit);
    }
}
