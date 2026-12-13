use super::*;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetWindowLongPtrW, MA_ACTIVATE, WM_ACTIVATE, WM_CHAR, WM_GETOBJECT, WM_KEYDOWN,
    WM_KILLFOCUS, WM_LBUTTONDOWN, WM_MOUSEMOVE, WS_EX_NOACTIVATE,
};

pub(super) fn activate(hwnd: HWND) {
    send(hwnd, WM_GETOBJECT, 0, -25);
}

fn point(
    shell: &Shell<'_>,
    region: impl FnOnce(&ShellLayoutRegions) -> Option<LogicalRect>,
) -> Result<POINT> {
    let window = &shell.overlay.window;
    let scale = dpi_scale(window.dpi);
    let layout =
        ShellLayoutRegions::compute(&shell.snapshot, f64::from(window.client_size()?.0) / scale);
    let rect = region(&layout).ok_or(WinPlatformError::Smoke("missing companion control"))?;
    Ok(POINT {
        x: (rect.center_x() * scale).round() as i32,
        y: (rect.center_y() * scale).round() as i32,
    })
}

pub(super) fn rub(shell: &mut Shell<'_>) -> Result<()> {
    let hwnd = shell.overlay.window.hwnd;
    let mut p = point(shell, |r| r.companion_stage)?;
    let before = shell.core.state.mascot.affection;
    send(hwnd, WM_LBUTTONDOWN, 1, point_param(p));
    p.x += (26. * dpi_scale(shell.overlay.window.dpi)).ceil() as i32;
    send(hwnd, WM_MOUSEMOVE, 1, point_param(p));
    send(hwnd, WM_LBUTTONUP, 0, point_param(p));
    shell.advance()?;
    require(
        shell.snapshot.mascot.mood == MascotMood::Playful
            && shell.timers.mascot_deadline.is_some()
            && shell.core.state.mascot.affection == before + 6
            && shell.snapshot.mascot.gaze_x_norm > 0.,
        "rub did not move gaze or applied incorrect affection",
    )
}

fn check_style(shell: &Shell<'_>, open: bool) -> Result<()> {
    let hwnd = shell.overlay.window.hwnd;
    let passive =
        unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } & WS_EX_NOACTIVATE.0 as isize != 0;
    require(
        shell.snapshot.assistant_input_open == open
            && passive != open
            && send(hwnd, WM_MOUSEACTIVATE, 0, 0)
                == if open { MA_ACTIVATE } else { MA_NOACTIVATE } as isize,
        "incorrect Ask activation state",
    )
}

pub(super) fn assistant(shell: &mut Shell<'_>) -> Result<()> {
    let hwnd = shell.overlay.window.hwnd;
    for running in [true, false] {
        click_region(shell, |r| r.companion_chips.first().map(|c| c.1))?;
        require(
            shell.snapshot.pomodoro.is_running == running,
            "Focus chip did not toggle",
        )?;
    }
    for (msg, key) in [
        (WM_KEYDOWN, 13),
        (WM_KEYDOWN, 27),
        (WM_KILLFOCUS, 0),
        (WM_ACTIVATE, 0),
        (WM_LBUTTONUP, 0),
    ] {
        click_region(shell, |r| r.companion_chips.last().map(|c| c.1))?;
        check_style(shell, true)?;
        for unit in "24 * 7🦊".encode_utf16() {
            send(hwnd, WM_CHAR, unit as usize, 0);
        }
        send(hwnd, WM_KEYDOWN, 8, 0);
        shell.advance()?;
        require(
            shell.snapshot.assistant_input_text == "24 * 7",
            "incorrect Ask draft",
        )?;
        if msg == WM_LBUTTONUP {
            click(hwnd, point(shell, |r| r.companion_send_button)?);
        } else {
            send(hwnd, msg, key, 0);
        }
        shell.advance()?;
        check_style(shell, false)?;
        if key == 13 || msg == WM_LBUTTONUP {
            require(
                shell
                    .snapshot
                    .assistant_reply
                    .as_ref()
                    .is_some_and(|r| r.summary == "24 * 7 = 168"),
                "incorrect math response",
            )?;
        }
    }
    click_region(shell, |r| r.companion_chips.last().map(|c| c.1))?;
    click(hwnd, point(shell, |r| r.tab_rect(ActiveTab::Media))?);
    shell.advance()?;
    check_style(shell, false)?;
    require(
        shell
            .overlay
            .window
            .accessibility()
            .is_some_and(|a| a.published.get()),
        "overlay UIA inactive",
    )
}

pub(super) fn sleepy(shell: &mut Shell<'_>) -> Result<()> {
    shell.dispatch(AppAction::Tick {
        dt_ms: 0,
        now_ms: shell.now_ms() + ollo_core::generated_tokens::mascot_timing::SLEEPY_IDLE_MS,
    });
    shell.advance()?;
    require(
        shell.snapshot.mascot.mood == MascotMood::Sleepy && shell.timers.mascot_deadline.is_none(),
        "Sleepy timer still armed",
    )
}
