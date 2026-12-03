use std::ptr;

use ollo_core::ShellMode;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, HTCLIENT, HTTRANSPARENT, IsWindow, IsWindowVisible,
    MA_NOACTIVATE, SendMessageW, WM_CLOSE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONUP,
    WM_MOUSEACTIVATE, WM_NCHITTEST, WM_RBUTTONUP,
};

use super::{Result, Spike, Update, win32};
use crate::WinPlatformError;

#[derive(Default)]
pub(super) struct SmokeRun {
    ticks: u32,
    presented: u32,
}

impl SmokeRun {
    pub fn start(&mut self, spike: &mut Spike<'_>, presented: bool) -> Result<()> {
        require(presented, "initial overlay frame was not presented")?;
        let overlay = &spike.overlay.window;
        let hwnd = overlay.hwnd;
        require(
            unsafe { IsWindowVisible(hwnd) }.as_bool(),
            "overlay HWND is hidden",
        )?;
        require(
            unsafe { GetForegroundWindow() } != hwnd,
            "showing the overlay activated it",
        )?;
        require(
            send(hwnd, WM_MOUSEACTIVATE, 0, 0) == MA_NOACTIVATE as isize,
            "WM_MOUSEACTIVATE did not return MA_NOACTIVATE",
        )?;

        let pill = overlay.hit_rect();
        let inside = POINT {
            x: pill.left,
            y: pill.top,
        };
        let outside = POINT {
            x: pill.left - 1,
            y: pill.top,
        };
        expect_hit(hwnd, inside, HTCLIENT as isize)?;
        expect_hit(hwnd, outside, HTTRANSPARENT as isize)?;
        send(hwnd, WM_LBUTTONUP, 0, point_param(inside));
        spike.advance()?;
        require(
            spike.snapshot.shell_mode == ShellMode::Expanded
                && spike.snapshot.is_animating
                && spike.timer.last_frame.is_some(),
            "pill click did not start the expand animation and frame timer",
        )
    }

    pub fn check_frame(&mut self, spike: &mut Spike<'_>, update: Update) -> Result<bool> {
        self.ticks += u32::from(update.ticked);
        self.presented += u32::from(update.ticked && update.overlay_presented);
        if spike.snapshot.is_animating {
            require(self.ticks < 240, "expand spring exceeded 240 frame ticks")?;
            return Ok(false);
        }
        require(
            self.presented > 1 && update.overlay_presented && spike.timer.last_frame.is_none(),
            "expand spring did not present its final frame with the frame timer stopped",
        )?;
        self.verify_resize(spike)?;
        self.verify_settings(spike)?;
        Ok(true)
    }

    fn verify_resize(&self, spike: &mut Spike<'_>) -> Result<()> {
        let hwnd = spike.overlay.window.hwnd;
        let original_dpi = spike.overlay.window.dpi;
        let original_extent = spike.overlay.surface.extent();
        let mut original_rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut original_rect) }
            .map_err(|err| win32("GetWindowRect (smoke)", err))?;
        let test_dpi = original_dpi + 24;
        send_dpi(hwnd, test_dpi, &original_rect);
        let updated = spike.advance()?;
        let resized = spike.overlay.window.client_size()?;
        require(
            spike.overlay.window.dpi == test_dpi
                && updated.overlay_presented
                && spike.overlay.surface.extent() == Some(resized)
                && Some(resized) != original_extent,
            "WM_DPICHANGED did not resize and reconfigure the overlay swapchain",
        )?;

        send(hwnd, WM_DISPLAYCHANGE, 0, 0);
        let restored = spike.advance()?;
        require(
            spike.overlay.window.dpi == original_dpi
                && restored.overlay_presented
                && spike.overlay.surface.extent() == original_extent,
            "WM_DISPLAYCHANGE did not restore the monitor DPI and swapchain extent",
        )
    }

    fn verify_settings(&self, spike: &mut Spike<'_>) -> Result<()> {
        require(!spike.settings.is_open(), "Settings were already open")?;
        let pill = spike.overlay.window.hit_rect();
        send(
            spike.overlay.window.hwnd,
            WM_RBUTTONUP,
            0,
            point_param(POINT {
                x: pill.left,
                y: pill.top,
            }),
        );
        let opened = spike.advance()?;
        let panel = spike
            .settings
            .0
            .as_ref()
            .ok_or(WinPlatformError::Smoke("Settings did not open"))?;
        let hwnd = panel.window.hwnd;
        require(
            opened.settings_presented
                && panel.surface.extent().is_some()
                && unsafe { IsWindowVisible(hwnd) }.as_bool(),
            "Settings did not create a swapchain and present the live preview",
        )?;
        send(hwnd, WM_CLOSE, 0, 0);
        spike.advance()?;
        require(
            !spike.settings.is_open() && !unsafe { IsWindow(Some(hwnd)) }.as_bool(),
            "Settings HWND or surface remained open after WM_CLOSE",
        )
    }
}

fn require(condition: bool, what: &'static str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(WinPlatformError::Smoke(what))
    }
}

fn expect_hit(hwnd: HWND, mut point: POINT, expected: isize) -> Result<()> {
    if !unsafe { ClientToScreen(hwnd, &mut point) }.as_bool() {
        return Err(win32(
            "ClientToScreen (smoke)",
            windows::core::Error::from_thread(),
        ));
    }
    require(
        send(hwnd, WM_NCHITTEST, 0, point_param(point)) == expected,
        "WM_NCHITTEST did not match the pill bounds",
    )
}

fn send(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    unsafe { SendMessageW(hwnd, msg, Some(WPARAM(wp)), Some(LPARAM(lp))) }.0
}

fn point_param(point: POINT) -> isize {
    ((point.x as u16 as u32) | ((point.y as u16 as u32) << 16)) as isize
}

fn send_dpi(hwnd: HWND, dpi: u32, suggested: &RECT) {
    // SendMessageW invokes the WndProc synchronously, while suggested is alive.
    send(
        hwnd,
        WM_DPICHANGED,
        (dpi | (dpi << 16)) as usize,
        ptr::from_ref(suggested) as isize,
    );
}
