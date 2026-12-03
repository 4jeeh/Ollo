# Ollo OS Capabilities & Hard Constraints Matrix

This matrix prevents cross-platform regressions by documenting what each OS natively permits, what requires user permissions, and where Ollo intentionally degrades gracefully.

## 1. Windowing, Overlay & Visual Surface

| Capability | Windows 10 (19041+) / 11 | macOS 13+ (Non-Notch & Notch) | Linux X11 | Linux Wayland (`wlr-layer-shell`) | Linux GNOME Shell 45+ | Android 12+ (API 31+) |
| --- | --- | --- | --- | --- | --- | --- |
| **Overlay Window Primitive** | Win32 `HWND` (`WS_EX_TOPMOST \| WS_EX_TOOLWINDOW \| WS_EX_NOACTIVATE`) | `NSPanel` (`.nonactivatingPanel`, `.floating` / `.statusBar` level, `canJoinAllSpaces`) | Override-redirect or `_NET_WM_WINDOW_TYPE_DOCK` window | `zwlr_layer_shell_v1` (`TOP` or `OVERLAY` layer, top anchor) | Native JS shell overlay actor via `apps/gnome-extension` D-Bus bridge | `AccessibilityService` (`WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY`) |
| **Per-Pixel Alpha & GPU** | DirectComposition (`IDCompositionVisual`) + `wgpu` `DxgiFromVisual` (`PreMultiplied`) | `NSWindow.isOpaque = false` + `CAMetalLayer` (`PreMultiplied`) | 32-bit ARGB visual + compositor (`picom`/KWin) | `wl_surface` ARGB + Vulkan `PRE_MULTIPLIED` | GNOME Clutter/St stage + offscreen/shm or surface bridge | Compose `Surface` inside `ComposeView` (hardware accelerated) |
| **Desktop Backdrop Blur** | DWM / DirectComposition acrylic host layer | `NSVisualEffectView` (behind `MTKView`/`wgpu` layer) | Compositor-dependent (solid obsidian fallback if none) | Compositor-dependent (`blur` protocol or high-opacity obsidian) | Native GNOME `St` blur / obsidian fallback | Android 12+ `RenderEffect` / window blur behind (device-dependent) or obsidian |
| **Physical Notch / Cutout** | Top-center `NotchAttached` or `FloatingCapsule` | Read `NSScreen.auxiliaryTopLeftArea` / `safeAreaInsets.top`; auto-switch to split-pill around hardware notch | Top-center dock / floating capsule | Anchored top edge with `exclusive_zone = 0` | Aligned to GNOME top panel center / pill cutout | `WindowInsets.displayCutout` (`DisplayCutout.boundingRects`) wraps camera hole |
| **Zero Focus Stealing** | `WS_EX_NOACTIVATE` + `WM_MOUSEACTIVATE` returning `MA_NOACTIVATE` | `styleMask.contains(.nonactivatingPanel)` | `WM_TAKE_FOCUS` omitted / `input_hint = false` | `keyboard_interactivity = NONE` (toggle `ON_DEMAND` only for text input) | Passive actor; `reactive` toggled per hit box | `FLAG_NOT_FOCUSABLE` (toggle off only when typing in quick input) |
| **Selective Click-Through** | `WM_NCHITTEST` / layered transparent region outside pill rect | Hit-test view + `ignoresMouseEvents` region tracking | `XFixesSetWindowShapeRegion` (`ShapeInput`) | `wl_surface.set_input_region` updated on geometry settle | Actor bounding box matches pill geometry | Overlay `LayoutParams` sized strictly to animated pill bounds |

---

## 2. System Integrations & Hardware Permissions

| Feature | Windows 10/11 | macOS 13+ | Linux (X11 / Wayland / GNOME) | Android 12+ |
| --- | --- | --- | --- | --- |
| **Media Control & Metadata** | WinRT `GlobalSystemMediaTransportControlsSessionManager` (SMTC) | **Constraint:** Apple restricted private `MediaRemote.framework` entitlements in macOS 15.4+. Use Music/Spotify ScriptingBridge/AppleScript + browser/MPRIS-like bridges with honest fallback when restricted. | `org.mpris.MediaPlayer2` over Session D-Bus (`zbus`) | `MediaSessionManager.getActiveSessions()` via `OlloNotificationListenerService` |
| **Audio Loopback Visualizer** | WASAPI loopback (`IAudioClient`) — works without special prompt | `ScreenCaptureKit` audio (requires **Screen & System Audio Recording** TCC permission) or CoreAudio Process Tap (macOS 14.2+); degrade to beat pulse if denied | PipeWire / PulseAudio monitor source | `android.media.audiofx.Visualizer` requires `RECORD_AUDIO` runtime permission; if denied, degrade to playback-state pulse |
| **Master Volume Read/Write** | WASAPI `IAudioEndpointVolume` + `IAudioSessionManager2` (per-app) | CoreAudio `AudioObjectGetPropertyData` / `SetPropertyData` | PipeWire (`wpctl`) / PulseAudio (`libpulse`) | `AudioManager.getStreamVolume` / `setStreamVolume` (read/adjust cleanly; OS may show system slider) |
| **Brightness Control** | Laptop WMI/PowerSetting notifications + DDC/CI external monitors | `DisplayServices` / `IOKit` (internal panels work; many external monitors ignore DDC over USB-C/HDMI) | `/sys/class/backlight/*` (udev rule or `logind` D-Bus `SetBrightness`) + DDC/CI | `Settings.System.SCREEN_BRIGHTNESS` (requires user granting `ACTION_MANAGE_WRITE_SETTINGS`) |
| **Mic / Camera Privacy Watch** | Registry `ConsentStore` (`RegNotifyChangeKeyValue`) | CoreAudio `kAudioDevicePropertyDeviceIsRunningSomewhere` for mic; camera state via `AVCaptureDevice` / hardware indicator (macOS already draws OS privacy dot) | PipeWire node graph inspection (`video`/`audio` capture streams) | `CameraManager.AvailabilityCallback` + `AudioManager.AudioRecordingCallback` (note OS already shows green privacy dot) |
| **Smart Notifications** | Windows `UserNotificationListener` (requires Package Identity / MSIX for full history, otherwise toast/app hooks) | `UNUserNotificationCenter` only covers Ollo's own notifications; reading *other apps'* notifications requires Accessibility tree opt-in or is omitted for privacy | `org.freedesktop.Notifications` D-Bus monitor/eavesdrop (compositor-dependent) | `NotificationListenerService` (`BIND_NOTIFICATION_LISTENER_SERVICE`) — full native support |
| **File Drag-In / Drag-Out** | Full bidirectional OLE (`IDropTarget` + `DoDragDrop`) | Full bidirectional Cocoa (`NSDraggingDestination` + `NSDraggingSource`) | Bidirectional XDND (X11) and `wl_data_device` (Wayland) | **Drag-in** via Share Sheet / `OnReceiveContent`; **Drag-out** from an overlay into arbitrary third-party apps is restricted by Android window/gesture rules — provide instant Android `ShareSheet` + `ClipData` URI export instead |
| **Accessibility Tree** | `accesskit_windows` (UI Automation) | `accesskit_macos` (`NSAccessibility`) | `accesskit_unix` (AT-SPI2) | Native Jetpack Compose `Semantics` (mapped directly to TalkBack / Android Accessibility) |

---

## 3. Rules for Workers When Encountering OS Differences

1. **Never fabricate unsupported telemetry**: If macOS blocks private `MediaRemote` or Android denies `RECORD_AUDIO`, report `CapabilityState::Unavailable` or `PermissionRequired` to `ollo-core` and let `ollo-core` fall back cleanly.
2. **Respect platform distribution realities**:
   - **Android v0.1** distributes via **GitHub Releases APK** first (Play Store strictly restricts `AccessibilityService` and `NotificationListenerService` declarations).
   - **macOS** never uses private Apple frameworks (`MediaRemote` private symbols) that break notarization or silently fail on macOS 15.4+.
   - **Linux** never assumes a single compositor: Wayland `zwlr_layer_shell_v1` covers Sway/Hyprland/KWin/COSMIC, X11 covers legacy WMs, and `apps/gnome-extension` bridges GNOME Shell (which intentionally omits `wlr-layer-shell`).
