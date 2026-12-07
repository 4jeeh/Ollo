use std::cell::Cell;
use std::panic::catch_unwind;

use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, GetClassNameW,
    GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowRect, IsIconic,
    IsWindowVisible, OBJID_WINDOW, PostMessageW, WINEVENT_OUTOFCONTEXT, WM_APP,
};

pub(in crate::shell) const WM_FULLSCREEN_CHANGED: u32 = WM_APP + 1;

thread_local! {
    static OVERLAY: Cell<Option<HWND>> = const { Cell::new(None) };
}

pub(super) struct Fullscreen {
    hwnd: HWND,
    hooks: [Option<Hook>; 2],
    previous: Option<bool>,
}

impl Fullscreen {
    pub fn new(hwnd: HWND) -> Self {
        OVERLAY.set(Some(hwnd));
        let hooks = [EVENT_SYSTEM_FOREGROUND, EVENT_OBJECT_LOCATIONCHANGE].map(Hook::new);
        Self {
            hwnd,
            hooks,
            previous: None,
        }
    }

    pub fn changed(&mut self, refresh: bool) -> Option<bool> {
        if !refresh && self.previous.is_some() {
            return None;
        }
        let current = is_fullscreen(self.hwnd);
        (self.previous.replace(current).unwrap_or(false) != current).then_some(current)
    }
}

impl Drop for Fullscreen {
    fn drop(&mut self) {
        OVERLAY.set(None);
        self.hooks = [None, None];
    }
}

struct Hook(HWINEVENTHOOK);

impl Hook {
    fn new(event: u32) -> Option<Self> {
        let hook = unsafe {
            SetWinEventHook(
                event,
                event,
                None,
                Some(on_event),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        (!hook.is_invalid()).then(|| Self(hook))
    }
}

impl Drop for Hook {
    fn drop(&mut self) {
        let _ = unsafe { UnhookWinEvent(self.0) };
    }
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    object: i32,
    child: i32,
    _thread: u32,
    _time: u32,
) {
    let _ = catch_unwind(|| {
        if event == EVENT_OBJECT_LOCATIONCHANGE
            && (object != OBJID_WINDOW.0
                || child != CHILDID_SELF as i32
                || hwnd != unsafe { GetForegroundWindow() })
        {
            return;
        }
        if let Some(overlay) = OVERLAY.get() {
            let _ =
                unsafe { PostMessageW(Some(overlay), WM_FULLSCREEN_CHANGED, WPARAM(0), LPARAM(0)) };
        }
    });
}

fn is_fullscreen(overlay: HWND) -> bool {
    let foreground = unsafe { GetForegroundWindow() };
    if foreground.is_invalid()
        || foreground == overlay
        || foreground == unsafe { GetDesktopWindow() }
        || foreground == unsafe { GetShellWindow() }
        || is_desktop_shell_window(foreground)
        || unsafe { IsIconic(foreground) }.as_bool()
        || !unsafe { IsWindowVisible(foreground) }.as_bool()
    {
        return false;
    }
    let monitor = unsafe { MonitorFromWindow(overlay, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
        return false;
    }
    let mut bounds = RECT::default();
    // DWM's visible bounds exclude the invisible resize border of maximized windows.
    let visible_bounds = unsafe {
        DwmGetWindowAttribute(
            foreground,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            std::ptr::from_mut(&mut bounds).cast(),
            size_of::<RECT>() as u32,
        )
    };
    if visible_bounds.is_err() && unsafe { GetWindowRect(foreground, &mut bounds) }.is_err() {
        return false;
    }
    covers_monitor(bounds, info.rcMonitor)
}

fn is_desktop_shell_window(hwnd: HWND) -> bool {
    let mut buf = [0u16; 32];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        return false;
    }
    let class_name = String::from_utf16_lossy(&buf[..len as usize]);
    is_desktop_class(&class_name)
}

pub(crate) fn is_desktop_class(class_name: &str) -> bool {
    matches!(class_name, "Progman" | "WorkerW")
}

pub(crate) fn covers_monitor(window: RECT, monitor: RECT) -> bool {
    window.left <= monitor.left
        && window.top <= monitor.top
        && window.right >= monitor.right
        && window.bottom >= monitor.bottom
}
