//! Thin Linux (X11 + Wayland `zwlr_layer_shell_v1` + GNOME Shell 45+ bridge) adapter for Ollo.
//!
//! Target baseline: `glibc >= 2.35`.

use ollo_core::ShellPlacement;
use raw_window_handle::RawWindowHandle;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LinuxPlatformError {
    #[error("Linux shell requested on non-Linux host")]
    UnsupportedHost,
    #[error("no supported display backend (Wayland layer-shell, GNOME bridge, or X11) detected")]
    NoDisplayBackend,
}

/// Active Linux display backend detected from runtime environment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxDisplayBackend {
    WaylandWlrLayerShell,
    WaylandGnomeBridge,
    X11Composite,
}

/// Capabilities advertised by the Linux host shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinuxCapabilities {
    pub backend: LinuxDisplayBackend,
    pub supports_mpris_dbus: bool,
    pub supports_pipewire_monitor: bool,
    pub recommended_placement: ShellPlacement,
}

/// Validates that a raw window handle belongs to Wayland or X11 (Xlib/Xcb).
#[must_use]
pub const fn accepts_window_handle(handle: RawWindowHandle) -> bool {
    matches!(
        handle,
        RawWindowHandle::Wayland(_) | RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)
    )
}

/// Pure display server classifier based on standard Wayland/XDG/X11 env variables.
#[must_use]
pub fn detect_backend_from_env(
    wayland_display: Option<&str>,
    xdg_current_desktop: Option<&str>,
    display: Option<&str>,
) -> Option<LinuxDisplayBackend> {
    let has_wayland = wayland_display.is_some_and(|v| !v.trim().is_empty());
    let is_gnome = xdg_current_desktop.is_some_and(|v| v.to_ascii_lowercase().contains("gnome"));
    if has_wayland {
        if is_gnome {
            return Some(LinuxDisplayBackend::WaylandGnomeBridge);
        }
        return Some(LinuxDisplayBackend::WaylandWlrLayerShell);
    }
    if display.is_some_and(|v| !v.trim().is_empty()) {
        return Some(LinuxDisplayBackend::X11Composite);
    }
    None
}

/// Probes Linux runtime capabilities without modifying compositor state.
pub fn probe_capabilities() -> Result<LinuxCapabilities, LinuxPlatformError> {
    #[cfg(target_os = "linux")]
    {
        let wayland = std::env::var("WAYLAND_DISPLAY").ok();
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
        let x11 = std::env::var("DISPLAY").ok();
        let backend =
            detect_backend_from_env(wayland.as_deref(), desktop.as_deref(), x11.as_deref())
                .ok_or(LinuxPlatformError::NoDisplayBackend)?;

        let recommended_placement = match backend {
            LinuxDisplayBackend::WaylandGnomeBridge => ShellPlacement::FloatingCapsule,
            LinuxDisplayBackend::WaylandWlrLayerShell | LinuxDisplayBackend::X11Composite => {
                ShellPlacement::NotchAttached
            }
        };

        Ok(LinuxCapabilities {
            backend,
            supports_mpris_dbus: true,
            supports_pipewire_monitor: true,
            recommended_placement,
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err(LinuxPlatformError::UnsupportedHost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_wayland_gnome_and_x11_backends() {
        assert_eq!(
            detect_backend_from_env(Some("wayland-0"), Some("GNOME"), Some(":0")),
            Some(LinuxDisplayBackend::WaylandGnomeBridge)
        );
        assert_eq!(
            detect_backend_from_env(Some("wayland-1"), Some("Hyprland"), None),
            Some(LinuxDisplayBackend::WaylandWlrLayerShell)
        );
        assert_eq!(
            detect_backend_from_env(None, Some("XFCE"), Some(":0")),
            Some(LinuxDisplayBackend::X11Composite)
        );
        assert_eq!(detect_backend_from_env(None, None, None), None);
    }
}
