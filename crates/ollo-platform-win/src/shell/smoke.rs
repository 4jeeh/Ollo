use std::ptr;

use ollo_core::features::LyricsDocument;
use ollo_core::{
    ActiveTab, AppAction, CallSnapshot, MascotMood, MediaCommand, MediaSnapshot, ShellMode,
    SlotKind,
};
use ollo_renderer::{LogicalRect, ShellLayoutRegions};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowRect, HTCLIENT, HTTRANSPARENT, IsWindow, IsWindowVisible,
    MA_NOACTIVATE, SendMessageW, WM_CLOSE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_LBUTTONUP,
    WM_MOUSEACTIVATE, WM_NCHITTEST, WM_RBUTTONUP,
};

use super::watchers::hud;
use super::window::dpi_scale;
use super::{Result, Shell, Update, win32};
use crate::WinPlatformError;
mod companion;

#[derive(Default)]
pub(super) struct SmokeRun {
    stage: Stage,
    ticks: u32,
    presented: u32,
    peek_idle: bool,
    expiry_fired: bool,
}

#[derive(Default)]
enum Stage {
    #[default]
    Expand,
    Decay,
    CompactCall,
    Collapse,
    Hud,
}

impl SmokeRun {
    pub fn start(&mut self, shell: &mut Shell<'_>, presented: bool) -> Result<()> {
        require(presented, "initial overlay frame was not presented")?;
        let overlay = &shell.overlay.window;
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
        send(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::WM_MOUSEMOVE,
            0,
            point_param(inside),
        );
        shell.advance()?;
        require(
            shell.snapshot.mascot.mood == MascotMood::Curious
                && unsafe { GetForegroundWindow() } != hwnd,
            "hover did not remain passive",
        )?;
        send(hwnd, super::window::WM_MOUSELEAVE, 0, 0);
        shell.advance()?;
        require(
            shell.snapshot.mascot.mood == MascotMood::Calm,
            "hover did not clear",
        )?;
        click(
            hwnd,
            POINT {
                x: (pill.left + pill.right) / 2,
                y: (pill.top + pill.bottom) / 2,
            },
        );
        shell.advance()?;
        require(
            shell.snapshot.shell_mode == ShellMode::Expanded
                && shell.snapshot.is_animating
                && shell.timers.last_frame.is_some(),
            "pill click did not start the expand animation and frame timer",
        )
    }

    pub fn check_frame(&mut self, shell: &mut Shell<'_>, update: Update) -> Result<bool> {
        self.ticks += u32::from(update.ticked);
        self.presented += u32::from(update.ticked && update.overlay_presented);
        self.expiry_fired |= update.expired;
        if shell.snapshot.is_animating {
            require(self.ticks < 240, "shell spring exceeded 240 frame ticks")?;
            return Ok(false);
        }
        match self.stage {
            Stage::Expand => {
                require(
                    self.presented > 1
                        && update.overlay_presented
                        && shell.timers.last_frame.is_none(),
                    "expand spring did not present its final frame with the frame timer stopped",
                )?;
                self.verify_resize(shell)?;
                self.verify_settings(shell)?;
                self.verify_controls(shell)?;
                self.stage = Stage::Decay;
            }
            Stage::Decay => {
                if shell.snapshot.mascot.mood == MascotMood::Playful {
                    require(
                        shell.timers.mascot_deadline.is_some(),
                        "lost pet decay timer",
                    )?;
                    return Ok(false);
                }
                require(
                    shell.snapshot.mascot.mood == MascotMood::Calm,
                    "pet did not decay to Calm",
                )?;
                companion::assistant(shell)?;
                verify_media(shell)?;
                click_region(shell, |regions| regions.collapse_button)?;
                require(
                    shell.snapshot.shell_mode == ShellMode::Compact
                        && shell.snapshot.is_animating
                        && unsafe { GetForegroundWindow() } != shell.overlay.window.hwnd,
                    "collapse did not start passively",
                )?;
                self.stage = Stage::CompactCall;
            }
            Stage::CompactCall => {
                verify_compact_call(shell)?;
                self.stage = Stage::Collapse;
            }
            Stage::Collapse => {
                require(
                    shell.snapshot.shell_mode == ShellMode::Collapsed
                        && shell.timers.last_frame.is_none()
                        && shell.timers.expiry_deadline.is_none(),
                    "collapse did not settle",
                )?;
                shell.dispatch(hud("volume", 65, shell.now_ms()));
                shell.advance()?;
                require(
                    shell.snapshot.shell_mode == ShellMode::Peek
                        && shell.snapshot.next_expiry_ms.is_some()
                        && shell.snapshot.next_expiry_ms == shell.timers.expiry_deadline,
                    "TriggerHud did not enter Peek and arm the expiry timer",
                )?;
                self.stage = Stage::Hud;
            }
            Stage::Hud if shell.snapshot.shell_mode == ShellMode::Peek => {
                require(
                    shell.timers.last_frame.is_none() && shell.timers.expiry_deadline.is_some(),
                    "settled Peek did not leave only the one-shot expiry timer armed",
                )?;
                self.peek_idle = true;
            }
            Stage::Hud => {
                require(
                    self.peek_idle
                        && self.expiry_fired
                        && shell.snapshot.shell_mode == ShellMode::Collapsed
                        && shell.snapshot.active_slot.is_none()
                        && shell.snapshot.next_expiry_ms.is_none()
                        && shell.timers.last_frame.is_none()
                        && shell.timers.expiry_deadline.is_none(),
                    "the expiry timer did not auto-dismiss Peek and leave both timers stopped",
                )?;
                companion::sleepy(shell)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn verify_resize(&self, shell: &mut Shell<'_>) -> Result<()> {
        let hwnd = shell.overlay.window.hwnd;
        let original_dpi = shell.overlay.window.dpi;
        let original_extent = shell.overlay.surface.extent();
        let mut original_rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut original_rect) }
            .map_err(|err| win32("GetWindowRect (smoke)", err))?;
        let test_dpi = original_dpi + 24;
        send_dpi(hwnd, test_dpi, &original_rect);
        let updated = shell.advance()?;
        let resized = shell.overlay.window.client_size()?;
        require(
            shell.overlay.window.dpi == test_dpi
                && updated.overlay_presented
                && shell.overlay.surface.extent() == Some(resized)
                && Some(resized) != original_extent,
            "WM_DPICHANGED did not resize and reconfigure the overlay swapchain",
        )?;

        send(hwnd, WM_DISPLAYCHANGE, 0, 0);
        let restored = shell.advance()?;
        require(
            shell.overlay.window.dpi == original_dpi
                && restored.overlay_presented
                && shell.overlay.surface.extent() == original_extent,
            "WM_DISPLAYCHANGE did not restore the monitor DPI and swapchain extent",
        )
    }

    fn verify_settings(&self, shell: &mut Shell<'_>) -> Result<()> {
        require(!shell.settings.is_open(), "Settings were already open")?;
        let pill = shell.overlay.window.hit_rect();
        send(
            shell.overlay.window.hwnd,
            WM_RBUTTONUP,
            0,
            point_param(POINT {
                x: pill.left,
                y: pill.top,
            }),
        );
        let opened = shell.advance()?;
        let panel = shell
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
        let scale = dpi_scale(panel.window.dpi);
        let (w, h) = panel.window.client_size()?;
        let layout =
            ollo_renderer::SettingsLayoutRegions::compute(w as f64 / scale, h as f64 / scale);
        companion::activate(hwnd);
        let (tint, rect) = layout
            .mascot_tint_buttons
            .into_iter()
            .find(|(t, _)| *t != shell.snapshot.config.mascot_tint_mode)
            .ok_or(WinPlatformError::Smoke("no alternate tint"))?;
        click(
            hwnd,
            POINT {
                x: (rect.center_x() * scale).round() as i32,
                y: (rect.center_y() * scale).round() as i32,
            },
        );
        let update = shell.advance()?;
        require(
            update.overlay_presented
                && update.settings_presented
                && shell.snapshot.config.mascot_tint_mode == tint
                && shell
                    .settings
                    .0
                    .as_ref()
                    .and_then(|p| p.window.accessibility())
                    .is_some_and(|a| a.published.get()),
            "tint or Settings UIA update failed",
        )?;
        let (_, rect) = layout
            .feature_toggles
            .iter()
            .find(|(flag, _)| *flag == ollo_core::FeatureFlagKind::PrivacyRedaction)
            .ok_or(WinPlatformError::Smoke("Privacy toggle missing"))?;
        let before = shell.snapshot.config.features.privacy_redaction;
        click(
            hwnd,
            POINT {
                x: (rect.center_x() * scale).round() as i32,
                y: (rect.center_y() * scale).round() as i32,
            },
        );
        let changed = shell.advance()?;
        require(
            changed.overlay_presented
                && changed.settings_presented
                && shell.snapshot.config.features.privacy_redaction != before,
            "Settings click did not update both surfaces",
        )?;
        verify_productivity(shell)?;
        send(hwnd, WM_CLOSE, 0, 0);
        shell.advance()?;
        require(
            !shell.settings.is_open() && !unsafe { IsWindow(Some(hwnd)) }.as_bool(),
            "Settings HWND or surface remained open after WM_CLOSE",
        )
    }

    fn verify_controls(&self, shell: &mut Shell<'_>) -> Result<()> {
        let overlay = &shell.overlay.window;
        let hwnd = overlay.hwnd;
        let bounds = overlay.hit_rect();
        let outside = POINT {
            x: bounds.left - 1,
            y: bounds.top,
        };
        expect_hit(hwnd, outside, HTTRANSPARENT as isize)?;
        let before = shell.snapshot.clone();
        click(hwnd, outside);
        shell.advance()?;
        require(
            shell.snapshot == before,
            "outside click changed the shell state",
        )?;

        click_region(shell, |regions| regions.tab_rect(ActiveTab::Focus))?;
        require(
            shell.snapshot.active_tab == ActiveTab::Focus,
            "Focus tab click did not select Focus",
        )?;
        click_region(shell, |regions| {
            regions.primary_action.map(|(_, rect)| rect)
        })?;
        require(
            shell.snapshot.pomodoro.is_running
                && shell.timers.pomodoro
                && shell.snapshot.mascot.mood == MascotMood::Focused
                && shell.timers.mascot_deadline.is_none(),
            "Focus button did not start Pomodoro",
        )?;
        let initial = shell.snapshot.pomodoro.remaining_secs;
        send(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::WM_TIMER,
            super::timers::POMODORO_TIMER_ID,
            0,
        );
        shell.advance()?;
        require(
            shell.snapshot.pomodoro.remaining_secs + 1 == initial,
            "Pomodoro timer did not count down",
        )?;
        click_region(shell, |regions| {
            regions.primary_action.map(|(_, rect)| rect)
        })?;
        require(
            !shell.snapshot.pomodoro.is_running && !shell.timers.pomodoro,
            "Focus button did not stop Pomodoro",
        )?;
        click_region(shell, |regions| regions.pomodoro_reset)?;
        require(
            shell.snapshot.pomodoro.remaining_secs == initial && !shell.timers.pomodoro,
            "Pomodoro reset failed",
        )?;

        companion::activate(hwnd);
        click_region(shell, |regions| regions.tab_rect(ActiveTab::Companion))?;
        require(
            shell.snapshot.active_tab == ActiveTab::Companion,
            "Companion tab click did not select Companion",
        )?;
        click_region(shell, |regions| {
            regions.primary_action.map(|(_, rect)| rect)
        })?;
        require(
            shell.snapshot.mascot.mood == MascotMood::Playful
                && shell.timers.mascot_deadline.is_some(),
            "Companion button did not pet the mascot",
        )?;

        companion::rub(shell)
    }
}

fn verify_productivity(shell: &mut Shell<'_>) -> Result<()> {
    let now_ms = shell.now_ms();
    shell.dispatch(AppAction::SetDragHover {
        active: true,
        file_count: 1,
        now_ms,
    });
    require(
        shell
            .snapshot
            .active_slot
            .as_ref()
            .is_some_and(|s| s.kind == SlotKind::DragHover),
        "Shelf hover missing",
    )?;
    shell.dispatch(AppAction::SetDragHover {
        active: false,
        file_count: 0,
        now_ms,
    });
    let entry = ollo_core::ShelfEntry {
        id: "test".into(),
        display_name: "test.txt".into(),
        safe_rel_path: "test.txt".into(),
        size_bytes: 1,
        mime_hint: String::new(),
    };
    shell.dispatch(AppAction::StageShelfItem(entry.clone()));
    require(shell.snapshot.shelf_count == 1, "Shelf stage failed")?;
    shell.dispatch(AppAction::RemoveShelfItem {
        id: entry.id.clone(),
    });
    require(
        shell.core.take_removed_shelf_items() == [entry.clone()],
        "Shelf removal missing",
    )?;
    shell.dispatch(AppAction::StageShelfItem(entry.clone()));
    shell.dispatch(AppAction::ClearShelf);
    require(
        shell.snapshot.shelf_count == 0 && shell.core.take_removed_shelf_items() == [entry],
        "Shelf clear failed",
    )?;
    shell.dispatch(AppAction::PushClipboardEntry {
        text: "private".into(),
        sensitive: true,
        now_ms,
    });
    require(
        shell
            .snapshot
            .clipboard
            .first()
            .is_some_and(|e| e.redacted && e.text.is_none()),
        "Clipboard leaked sensitive text",
    )?;
    shell.dispatch(AppAction::SetFeatureFlag {
        flag: ollo_core::FeatureFlagKind::PrivacyRedaction,
        enabled: false,
    });
    shell.dispatch(AppAction::PushClipboardEntry {
        text: "ordinary".into(),
        sensitive: false,
        now_ms,
    });
    let id = shell
        .snapshot
        .clipboard
        .first()
        .ok_or(WinPlatformError::Smoke("Clipboard empty"))?
        .id;
    shell.dispatch(AppAction::CopyClipboardEntry { id });
    require(
        shell.core.take_clipboard_requests() == ["ordinary"],
        "Clipboard copy missing",
    )?;
    shell.dispatch(AppAction::ClearClipboard);
    Ok(())
}

fn verify_media(shell: &mut Shell<'_>) -> Result<()> {
    let lyrics = LyricsDocument::parse_lrclib_json(
        br#"{"syncedLyrics":"[00:00.00]intro\n[00:02.00]verse"}"#,
    )
    .map_err(|_| WinPlatformError::Smoke("invalid smoke lyrics"))?;
    let mut media = MediaSnapshot {
        title: "Track".into(),
        artist: "Artist".into(),
        is_playing: true,
        position_ms: 2500,
        duration_ms: 60000,
        ..Default::default()
    };
    media.lyric_line = lyrics.active_line(media.position_ms, 0).map(str::to_owned);
    shell.dispatch(AppAction::UpdateMedia {
        now_ms: shell.now_ms(),
        media: Some(media),
    });
    shell.advance()?;
    click_region(shell, |r| r.tab_rect(ActiveTab::Media))?;
    require(
        shell
            .snapshot
            .media
            .as_ref()
            .and_then(|m| m.lyric_line.as_deref())
            == Some("verse"),
        "synced lyric missing",
    )?;
    click_region(shell, |r| r.media_prev)?;
    click_region(shell, |r| r.media_play_pause)?;
    click_region(shell, |r| r.media_next)?;
    require(
        shell.core.take_media_commands()
            == [
                MediaCommand::Previous,
                MediaCommand::PlayPause,
                MediaCommand::Next,
            ],
        "incorrect transport commands",
    )?;
    shell.dispatch(AppAction::UpdateCall {
        now_ms: shell.now_ms(),
        call: Some(CallSnapshot {
            caller: "Teams".into(),
            ..Default::default()
        }),
    });
    shell.advance()?;
    click_region(shell, |r| r.call_mute_button)?;
    require(
        shell.snapshot.call.as_ref().is_some_and(|c| c.muted),
        "expanded mute failed",
    )
}

fn verify_compact_call(shell: &mut Shell<'_>) -> Result<()> {
    shell.dispatch(AppAction::SetFullscreenSuppressed(true));
    shell.advance()?;
    require(
        shell.snapshot.active_slot.as_ref().map(|s| s.kind) == Some(SlotKind::CriticalCall),
        "call did not preempt fullscreen media",
    )?;
    click_region(shell, |r| r.call_mute_button)?;
    require(
        shell.snapshot.call.as_ref().is_some_and(|c| !c.muted),
        "compact unmute failed",
    )?;
    shell.dispatch(AppAction::SetFullscreenSuppressed(false));
    shell.dispatch(AppAction::UpdateCall {
        now_ms: shell.now_ms(),
        call: None,
    });
    require(
        shell.snapshot.active_slot.as_ref().map(|s| s.kind) == Some(SlotKind::MediaLive),
        "media was not restored",
    )?;
    let mut media = shell
        .snapshot
        .media
        .clone()
        .ok_or(WinPlatformError::Smoke("media missing"))?;
    media.is_playing = false;
    shell.dispatch(AppAction::UpdateMedia {
        now_ms: shell.now_ms(),
        media: Some(media),
    });
    shell.advance()?;
    require(
        shell.timers.last_frame.is_none() && shell.timers.expiry_deadline.is_none(),
        "paused media left idle timers armed",
    )?;
    shell.dispatch(AppAction::UpdateMedia {
        now_ms: shell.now_ms(),
        media: None,
    });
    shell.advance()?;
    require(
        shell.snapshot.is_animating,
        "ending media did not start collapse",
    )
}

fn click_region(
    shell: &mut Shell<'_>,
    region: impl FnOnce(&ShellLayoutRegions) -> Option<LogicalRect>,
) -> Result<()> {
    let overlay = &shell.overlay.window;
    let scale = dpi_scale(overlay.dpi);
    let (width, _) = overlay.client_size()?;
    let regions = ShellLayoutRegions::compute(&shell.snapshot, f64::from(width) / scale);
    let rect = region(&regions).ok_or(WinPlatformError::Smoke(
        "Expanded control has no hit region",
    ))?;
    let point = POINT {
        x: (rect.center_x() * scale).round() as i32,
        y: (rect.center_y() * scale).round() as i32,
    };
    expect_hit(overlay.hwnd, point, HTCLIENT as isize)?;
    let hwnd = overlay.hwnd;
    let foreground = unsafe { GetForegroundWindow() };
    require(
        send(hwnd, WM_MOUSEACTIVATE, 0, 0) == MA_NOACTIVATE as isize,
        "control requested activation",
    )?;
    click(overlay.hwnd, point);
    shell.advance()?;
    require(
        unsafe { GetForegroundWindow() } == foreground && foreground != hwnd,
        "control stole focus",
    )
}

fn click(hwnd: HWND, point: POINT) {
    send(
        hwnd,
        windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONDOWN,
        0,
        point_param(point),
    );
    send(hwnd, WM_LBUTTONUP, 0, point_param(point));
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
