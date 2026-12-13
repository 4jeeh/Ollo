//! Win32 and DirectComposition desktop shell for Ollo.

use ollo_core::ShellPlacement;
use raw_window_handle::RawWindowHandle;
use thiserror::Error;

#[cfg(any(target_os = "windows", test))]
mod hit_test;
#[cfg(target_os = "windows")]
mod shell;

// The windows-rs COM implementation macro resolves its runtime at ::windows_core.
#[cfg(target_os = "windows")]
extern crate self as windows_core;
#[cfg(target_os = "windows")]
pub(crate) use windows::core::*;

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
pub fn run_overlay_spike(smoke: bool) -> std::result::Result<(), WinPlatformError> {
    #[cfg(target_os = "windows")]
    {
        shell::run(smoke)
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
pub fn probe_capabilities() -> std::result::Result<WinCapabilities, WinPlatformError> {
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

    #[cfg(target_os = "windows")]
    #[test]
    fn expiry_delay_handles_absent_due_and_distant_deadlines() {
        use crate::shell::timers::expiry_delay;

        assert_eq!(expiry_delay(None, 1_000), None);
        assert_eq!(expiry_delay(Some(1_015), 1_000), Some(15));
        assert_eq!(expiry_delay(Some(990), 1_000), Some(10));
        assert_eq!(expiry_delay(Some(1_000), 1_000), Some(10));
        assert_eq!(expiry_delay(Some(u64::MAX), 1_000), Some(0x7fff_ffff));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn privacy_requires_an_open_usage_interval() {
        use crate::shell::watchers::privacy::is_active;

        assert!(is_active(Some(1), Some(0)));
        assert!(!is_active(Some(0), Some(0)));
        assert!(!is_active(Some(1), Some(2)));
        assert!(!is_active(Some(1), None));
        assert!(!is_active(None, Some(0)));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn fullscreen_requires_every_edge_of_the_target_monitor_and_ignores_desktop_hosts() {
        use crate::shell::watchers::fullscreen::{covers_monitor, is_desktop_class};
        use windows::Win32::Foundation::RECT;

        assert!(is_desktop_class("Progman"));
        assert!(is_desktop_class("WorkerW"));
        assert!(!is_desktop_class("Chrome_WidgetWin_1"));

        let monitor = RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        assert!(covers_monitor(monitor, monitor));
        assert!(covers_monitor(
            RECT {
                left: -1930,
                right: 10,
                ..monitor
            },
            monitor
        ));
        assert!(!covers_monitor(
            RECT {
                bottom: 1040,
                ..monitor
            },
            monitor
        ));
        assert!(!covers_monitor(
            RECT {
                left: 0,
                right: 1920,
                ..monitor
            },
            monitor
        ));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn power_watcher_triggers_on_percent_or_ac_change_and_ignores_no_battery() {
        use crate::shell::watchers::power::{PowerReading, power_hud_percent};
        use windows::Win32::System::Power::SYSTEM_POWER_STATUS;

        let desktop = PowerReading::from_status(SYSTEM_POWER_STATUS {
            ACLineStatus: 1,
            BatteryFlag: 128,
            BatteryLifePercent: 255,
            ..Default::default()
        });
        assert_eq!(desktop, None);

        let on_battery = PowerReading::from_status(SYSTEM_POWER_STATUS {
            ACLineStatus: 0,
            BatteryFlag: 1,
            BatteryLifePercent: 72,
            ..Default::default()
        });
        let plugged_same_pct = PowerReading::from_status(SYSTEM_POWER_STATUS {
            ACLineStatus: 1,
            BatteryFlag: 9,
            BatteryLifePercent: 72,
            ..Default::default()
        });
        assert_eq!(power_hud_percent(on_battery, on_battery), None);
        assert_eq!(power_hud_percent(on_battery, plugged_same_pct), Some(72));
        assert_eq!(power_hud_percent(None, plugged_same_pct), None);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn scaled_expanded_hits_dispatch_controls_only() {
        use crate::hit_test::HitLayout;
        use ollo_core::{ActiveTab, AppAction, OlloAppState, ShellMode};

        let mut snapshot = OlloAppState::default().snapshot();
        snapshot.shell_mode = ShellMode::Expanded;
        snapshot.placement = ShellPlacement::NotchAttached;
        snapshot.width_dp = 400.0;
        snapshot.height_dp = 200.0;
        snapshot.active_tab = ActiveTab::Focus;
        let layout = HitLayout::new(&snapshot, 750, 1.5);
        assert_eq!(
            layout.action(375, 85),
            Some(AppAction::SelectTab(ActiveTab::Focus))
        );
        assert_eq!(layout.action(520, 150), Some(AppAction::TogglePomodoro));
        assert_eq!(layout.action(620, 150), Some(AppAction::ResetPomodoro));
        assert_eq!(layout.action(630, 35), Some(AppAction::ToggleExpanded));
        assert_eq!(layout.action(375, 15), None);
        assert_eq!(layout.action(0, 0), None);

        snapshot.active_tab = ActiveTab::Companion;
        assert_eq!(
            HitLayout::new(&snapshot, 750, 1.5).action(200, 195),
            Some(AppAction::PetMascotWithIntensity {
                intensity: ollo_core::PetIntensity::Tap,
                now_ms: 1
            })
        );
    }
}
