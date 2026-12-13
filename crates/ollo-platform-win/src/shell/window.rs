use std::cell::{Cell, RefCell};
use std::mem::size_of;
use std::rc::Rc;

use ollo_core::generated_tokens::geometry;
use ollo_core::{AppAction, RenderSnapshot, ShellMode};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, DeleteObject, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow, ScreenToClient, SetWindowRgn, ValidateRect,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::timers::{EXPIRY_TIMER_ID, FRAME_TIMER_ID, POMODORO_TIMER_ID};
use super::watchers::{WM_FULLSCREEN_CHANGED, power_setting_changed};
use super::{Result, win32};
use crate::hit_test::{HitLayout, PillRect};
use crate::{WinPlatformError, non_activating_overlay_ex_style};
use ollo_renderer::{SettingsHitAction, SettingsLayoutRegions};

const CLASS_NAME: PCWSTR = w!("Ollo.DynamicIsland");
const SETTINGS_STYLE: WINDOW_STYLE = WS_OVERLAPPEDWINDOW;
const SETTINGS_EX_STYLE: WINDOW_EX_STYLE = WINDOW_EX_STYLE(0);
const ESCAPE_KEY: usize = 0x1b;

// The workspace Windows feature set does not include UI_Input_KeyboardAndMouse.
#[link(name = "user32")]
unsafe extern "system" {
    fn DragDetect(hwnd: HWND, point: POINT) -> windows::core::BOOL;
}

pub(super) fn dpi_scale(dpi: u32) -> f64 {
    f64::from(dpi) / f64::from(USER_DEFAULT_SCREEN_DPI)
}

fn canvas_size(dpi: u32) -> (i32, i32) {
    let (width, height, _) = ShellMode::Expanded.target_dimensions();
    let scale = dpi_scale(dpi);
    (
        (f64::from(width) * scale).ceil() as i32,
        (f64::from(height + geometry::TOP_MARGIN_FLOATING_DP) * scale).ceil() as i32,
    )
}

pub(super) struct WindowClass(HINSTANCE);

impl WindowClass {
    pub fn register() -> Result<Self> {
        let module =
            unsafe { GetModuleHandleW(None) }.map_err(|err| win32("GetModuleHandleW", err))?;
        let instance = HINSTANCE(module.0);
        let cursor =
            unsafe { LoadCursorW(None, IDC_ARROW) }.map_err(|err| win32("LoadCursorW", err))?;
        let class = WNDCLASSW {
            hInstance: instance,
            hCursor: cursor,
            lpfnWndProc: Some(window_proc),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        if unsafe { RegisterClassW(&class) } == 0 {
            return Err(win32("RegisterClassW", windows::core::Error::from_thread()));
        }
        Ok(Self(instance))
    }
}

impl Drop for WindowClass {
    fn drop(&mut self) {
        let _ = unsafe { UnregisterClassW(CLASS_NAME, Some(self.0)) };
    }
}

#[derive(Default, PartialEq)]
pub(super) struct Events {
    pub close: bool,
    pub action: Option<AppAction>,
    pub open_settings: bool,
    pub settings_action: Option<SettingsHitAction>,
    pub clipboard_changed: bool,
    pub pomodoro: bool,
    pub drag_export: bool,
    pub frame: bool,
    pub expiry: bool,
    pub fullscreen: bool,
    pub power: bool,
    pub redraw: bool,
    pub display_changed: bool,
    pub dpi_change: Option<(u32, RECT)>,
}

struct WindowState {
    overlay: bool,
    hit_rect: Cell<PillRect>,
    hit_layout: RefCell<Option<HitLayout>>,
    export_pressed: Cell<bool>,
    events: Cell<Events>,
}

impl WindowState {
    fn signal(&self, hwnd: HWND, update: impl FnOnce(&mut Events)) {
        let mut events = self.events.take();
        let needs_wake = events == Events::default();
        update(&mut events);
        self.events.set(events);
        if needs_wake {
            // Synchronously sent messages can run inside GetMessageW without returning a MSG.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_APP, WPARAM(0), LPARAM(0)) };
        }
    }
}

pub(super) struct Window {
    pub hwnd: HWND,
    state: Rc<WindowState>,
    pub dpi: u32,
}

impl Window {
    pub fn create(class: &WindowClass, title: &str, overlay: bool) -> Result<Self> {
        let state = Rc::new(WindowState {
            overlay,
            hit_rect: Cell::default(),
            hit_layout: RefCell::default(),
            export_pressed: Cell::default(),
            events: Cell::default(),
        });
        let title: Vec<_> = title.encode_utf16().chain([0]).collect();
        let (ex_style, style, origin) = if overlay {
            (
                WINDOW_EX_STYLE(non_activating_overlay_ex_style()),
                WS_POPUP,
                0,
            )
        } else {
            (SETTINGS_EX_STYLE, SETTINGS_STYLE, CW_USEDEFAULT)
        };
        let (width, height) = canvas_size(USER_DEFAULT_SCREEN_DPI);
        // SAFETY: The title is NUL-terminated and the callback state outlives the HWND.
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                CLASS_NAME,
                PCWSTR(title.as_ptr()),
                style,
                origin,
                origin,
                width,
                height,
                None,
                None,
                Some(class.0),
                Some(Rc::as_ptr(&state).cast()),
            )
        }
        .map_err(|err| win32("CreateWindowExW", err))?;
        let window = Self {
            hwnd,
            state,
            dpi: Self::query_dpi(hwnd),
        };
        if overlay {
            window.place_overlay()?;
        } else {
            window.size_settings()?;
        }
        Ok(window)
    }

    fn query_dpi(hwnd: HWND) -> u32 {
        match unsafe { GetDpiForWindow(hwnd) } {
            0 => USER_DEFAULT_SCREEN_DPI,
            dpi => dpi,
        }
    }

    pub fn take_events(&self) -> Events {
        self.state.events.take()
    }

    pub fn show(&self, activate: bool) -> Result<()> {
        let mut flags = SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE;
        if self.state.overlay {
            flags |= SWP_NOZORDER;
        }
        if !activate {
            flags |= SWP_NOACTIVATE;
        }
        // The first ShowWindow call can inherit a hidden launcher state from STARTUPINFO.
        unsafe { SetWindowPos(self.hwnd, Some(HWND_TOP), 0, 0, 0, 0, flags) }
            .map_err(|err| win32("SetWindowPos (show)", err))
    }

    pub fn apply_display_events(&mut self, events: &Events) -> Result<()> {
        if let Some((dpi, suggested)) = events.dpi_change {
            self.dpi = dpi;
            self.set_bounds(suggested)?;
        } else if events.display_changed {
            self.dpi = Self::query_dpi(self.hwnd);
        }
        if self.state.overlay && (events.dpi_change.is_some() || events.display_changed) {
            self.place_overlay()?;
        }
        Ok(())
    }

    pub fn client_size(&self) -> Result<(u32, u32)> {
        let mut rect = RECT::default();
        unsafe { GetClientRect(self.hwnd, &mut rect) }
            .map_err(|err| win32("GetClientRect", err))?;
        Ok((rect.right as u32, rect.bottom as u32))
    }

    fn set_bounds(&self, rect: RECT) -> Result<()> {
        let mut current = RECT::default();
        unsafe { GetWindowRect(self.hwnd, &mut current) }
            .map_err(|err| win32("GetWindowRect", err))?;
        if rect == current {
            return Ok(());
        }
        unsafe {
            SetWindowPos(
                self.hwnd,
                None,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOACTIVATE | SWP_NOZORDER,
            )
        }
        .map_err(|err| win32("SetWindowPos", err))
    }

    fn place_overlay(&self) -> Result<()> {
        let monitor = unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            return Err(win32(
                "GetMonitorInfoW",
                windows::core::Error::from_thread(),
            ));
        }
        let work = info.rcWork;
        let (width, height) = canvas_size(self.dpi);
        let width = width.min(work.right - work.left);
        let left = work.left + (work.right - work.left - width) / 2;
        self.set_bounds(RECT {
            left,
            top: work.top,
            right: left + width,
            bottom: work.top + height.min(work.bottom - work.top),
        })
    }

    fn size_settings(&self) -> Result<()> {
        let scale = dpi_scale(self.dpi);
        let mut rect = RECT {
            right: (f64::from(geometry::SETTINGS_WIDTH_DP) * scale).round() as i32,
            bottom: (f64::from(geometry::SETTINGS_HEIGHT_DP) * scale).round() as i32,
            ..Default::default()
        };
        unsafe {
            AdjustWindowRectExForDpi(
                &mut rect,
                SETTINGS_STYLE,
                false,
                SETTINGS_EX_STYLE,
                self.dpi,
            )
        }
        .map_err(|err| win32("AdjustWindowRectExForDpi", err))?;
        unsafe {
            SetWindowPos(
                self.hwnd,
                None,
                0,
                0,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
            )
        }
        .map_err(|err| win32("SetWindowPos (Settings)", err))
    }

    pub fn hit_rect(&self) -> PillRect {
        self.state.hit_rect.get()
    }

    pub fn set_hit_layout(&self, snapshot: &RenderSnapshot, width: u32, scale: f64) -> Result<()> {
        let rect = PillRect::from_snapshot(snapshot, width, scale);
        if rect != self.hit_rect() {
            self.set_hit_rect(rect, scale)?;
        }
        self.state
            .hit_layout
            .replace(Some(HitLayout::new(snapshot, width, scale)));
        Ok(())
    }

    fn set_hit_rect(&self, rect: PillRect, scale: f64) -> Result<()> {
        // Include concave notch ears (14dp) and blur halo (8dp) so DWM never clips visual edges,
        // while WM_NCHITTEST keeps exact PillRect bounds.
        let ear_pad = ((f64::from(geometry::NOTCH_EAR_RADIUS_DP) + 8.0) * scale).ceil() as i32;
        let shadow_pad = (10.0 * scale).ceil() as i32;
        let region = if rect == PillRect::default() {
            unsafe { CreateRectRgn(0, 0, 0, 0) }
        } else {
            unsafe {
                CreateRectRgn(
                    (rect.left - ear_pad).max(0),
                    (rect.top - shadow_pad).max(0),
                    rect.right + ear_pad,
                    rect.bottom + shadow_pad,
                )
            }
        };
        if region.is_invalid() {
            return Err(WinPlatformError::InitFailed("CreateRectRgn failed".into()));
        }
        if unsafe { SetWindowRgn(self.hwnd, Some(region), true) } == 0 {
            let _ = unsafe { DeleteObject(region.into()) };
            return Err(WinPlatformError::InitFailed("SetWindowRgn failed".into()));
        }
        self.state.hit_rect.set(rect);
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        // Clear the callback pointer before releasing its state, even if destruction fails.
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match std::panic::catch_unwind(|| handle_message(hwnd, msg, wp, lp)) {
        Ok(result) => result,
        Err(_) => {
            unsafe { PostQuitMessage(1) };
            LRESULT(0)
        }
    }
}

fn message_point(lp: LPARAM) -> POINT {
    POINT {
        x: (lp.0 & 0xffff) as i16 as i32,
        y: ((lp.0 >> 16) & 0xffff) as i16 as i32,
    }
}

fn handle_message(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_NCCREATE {
        // SAFETY: WM_NCCREATE supplies a CREATESTRUCTW valid for the callback.
        let create = unsafe { &*(lp.0 as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize) };
    } else if msg == WM_NCDESTROY {
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
    }
    let state = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const WindowState;
    // SAFETY: Window owns this state until its HWND is destroyed. All access is on its UI thread.
    if let Some(state) = unsafe { state.as_ref() } {
        match msg {
            WM_MOUSEACTIVATE if state.overlay => return LRESULT(MA_NOACTIVATE as isize),
            WM_NCHITTEST if state.overlay => {
                let mut point = message_point(lp);
                let inside = unsafe { ScreenToClient(hwnd, &mut point) }.as_bool()
                    && state.hit_rect.get().contains(point.x, point.y);
                return LRESULT(if inside {
                    HTCLIENT as isize
                } else {
                    HTTRANSPARENT as isize
                });
            }
            WM_LBUTTONDOWN | WM_LBUTTONUP if state.overlay => {
                if msg == WM_LBUTTONUP && state.export_pressed.replace(false) {
                    return LRESULT(0);
                }
                let point = message_point(lp);
                let action = state
                    .hit_layout
                    .borrow()
                    .as_ref()
                    .and_then(|layout| layout.action(point.x, point.y));
                let mut drag = false;
                if msg == WM_LBUTTONDOWN {
                    let is_export = matches!(action, Some(AppAction::RequestShelfExport { .. }));
                    state.export_pressed.set(false);
                    if !is_export {
                        return LRESULT(0);
                    }
                    let mut screen = point;
                    drag =
                        unsafe { windows::Win32::Graphics::Gdi::ClientToScreen(hwnd, &mut screen) }
                            .as_bool()
                            && unsafe { DragDetect(hwnd, screen) }.as_bool();
                    // Only suppress a trailing WM_LBUTTONUP if DragDetect left the button held.
                    state.export_pressed.set(drag);
                }
                if let Some(action) = action {
                    state.signal(hwnd, |events| {
                        events.action = Some(action);
                        events.drag_export = drag;
                    });
                }
            }
            WM_LBUTTONUP => {
                let mut rect = RECT::default();
                if unsafe { GetClientRect(hwnd, &mut rect) }.is_ok() {
                    let scale = dpi_scale(Window::query_dpi(hwnd));
                    let point = message_point(lp);
                    let layout = SettingsLayoutRegions::compute(
                        rect.right as f64 / scale,
                        rect.bottom as f64 / scale,
                    );
                    if let Some(action) =
                        layout.hit_test(point.x as f64 / scale, point.y as f64 / scale)
                    {
                        state.signal(hwnd, |events| events.settings_action = Some(action));
                    }
                }
            }
            WM_CLIPBOARDUPDATE if state.overlay => {
                state.signal(hwnd, |events| events.clipboard_changed = true)
            }
            WM_TIMER if state.overlay && wp.0 == POMODORO_TIMER_ID => {
                state.signal(hwnd, |events| events.pomodoro = true)
            }
            WM_RBUTTONUP if state.overlay => {
                let point = message_point(lp);
                if state.hit_rect.get().contains(point.x, point.y) {
                    state.signal(hwnd, |events| events.open_settings = true);
                }
            }
            WM_DPICHANGED => {
                if lp.0 != 0 && wp.0 & 0xffff != 0 {
                    // SAFETY: WM_DPICHANGED supplies a RECT valid for the callback.
                    let rect = unsafe { *(lp.0 as *const RECT) };
                    state.signal(hwnd, |events| {
                        events.dpi_change = Some(((wp.0 & 0xffff) as u32, rect))
                    });
                }
            }
            WM_DISPLAYCHANGE => state.signal(hwnd, |events| events.display_changed = true),
            WM_SIZE => state.signal(hwnd, |events| events.redraw = true),
            WM_PAINT => {
                let _ = unsafe { ValidateRect(Some(hwnd), None) };
                state.signal(hwnd, |events| events.redraw = true);
            }
            WM_TIMER if state.overlay && wp.0 == FRAME_TIMER_ID => {
                state.signal(hwnd, |events| events.frame = true);
            }
            WM_TIMER if state.overlay && wp.0 == EXPIRY_TIMER_ID => {
                state.signal(hwnd, |events| events.expiry = true);
            }
            WM_FULLSCREEN_CHANGED if state.overlay => {
                state.signal(hwnd, |events| events.fullscreen = true)
            }
            WM_POWERBROADCAST if state.overlay => {
                // SAFETY: The power broadcast helper reads the header only for PBT_POWERSETTINGCHANGE.
                if unsafe { power_setting_changed(wp, lp) } {
                    state.signal(hwnd, |events| events.power = true);
                }
                return LRESULT(1);
            }
            WM_CLOSE => state.signal(hwnd, |events| events.close = true),
            WM_KEYDOWN if wp.0 == ESCAPE_KEY => state.signal(hwnd, |events| events.close = true),
            _ => return unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}
