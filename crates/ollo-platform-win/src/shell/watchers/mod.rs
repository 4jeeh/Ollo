mod audio;
pub(crate) mod fullscreen;
pub(crate) mod power;
pub(crate) mod privacy;

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread::{self, JoinHandle};

use ollo_core::AppAction;
use ollo_core::generated_tokens::motion;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::window::Events;

pub(super) use fullscreen::WM_FULLSCREEN_CHANGED;
pub(super) use power::power_setting_changed;

pub(super) struct Watchers {
    _audio: Option<Worker>,
    _privacy: Option<Worker>,
    fullscreen: fullscreen::Fullscreen,
    power: power::Power,
    volume: Latest,
    sensors: Latest,
}

impl Watchers {
    pub fn new(hwnd: HWND) -> Self {
        let volume = Latest::new(hwnd);
        let sensors = Latest::new(hwnd);
        Self {
            _audio: audio::start(volume.clone()),
            _privacy: privacy::start(sensors.clone()),
            fullscreen: fullscreen::Fullscreen::new(hwnd),
            power: power::Power::new(hwnd),
            volume,
            sensors,
        }
    }

    pub fn actions(&mut self, events: &Events, now_ms: u64) -> [Option<AppAction>; 4] {
        let fullscreen = self
            .fullscreen
            .changed(events.fullscreen || events.display_changed || events.dpi_change.is_some())
            .map(AppAction::SetFullscreenSuppressed);
        let volume = self
            .volume
            .take()
            .map(|percent| hud("volume", percent, now_ms));
        let battery = events
            .power
            .then(|| self.power.changed())
            .flatten()
            .map(|percent| hud("battery", percent, now_ms));
        let privacy = self.sensors.take().map(|bits| AppAction::UpdatePrivacy {
            now_ms,
            mic_active: bits & 1 != 0,
            cam_active: bits & 2 != 0,
            app_name: None,
        });
        [fullscreen, volume, battery, privacy]
    }
}

pub(in crate::shell) fn hud(metric: &str, percent: u8, now_ms: u64) -> AppAction {
    AppAction::TriggerHud {
        key: format!("hud:{metric}"),
        metric: metric.to_owned(),
        percent,
        now_ms,
        ttl_ms: motion::HUD_AUTO_DISMISS_MS,
    }
}

#[derive(Clone)]
struct Latest {
    // Accessed as an opaque Win32 identifier; the workers are joined before its window is destroyed.
    hwnd: usize,
    value: Arc<AtomicU8>,
}

impl Latest {
    fn new(hwnd: HWND) -> Self {
        Self {
            hwnd: hwnd.0 as usize,
            value: Arc::default(),
        }
    }

    fn publish(&self, value: u8) {
        // Zero is the empty sentinel. Coalesce bursts to the newest value without blocking COM.
        if self.value.swap(value + 1, Ordering::Relaxed) == 0 {
            let hwnd = HWND(self.hwnd as _);
            let _ = unsafe { PostMessageW(Some(hwnd), WM_APP, WPARAM(0), LPARAM(0)) };
        }
    }

    fn take(&self) -> Option<u8> {
        self.value.swap(0, Ordering::Relaxed).checked_sub(1)
    }
}

struct Event(usize);

impl Event {
    fn new(manual_reset: bool) -> windows::core::Result<Self> {
        unsafe { CreateEventW(None, manual_reset, false, None) }
            .map(|handle| Self(handle.0 as usize))
    }

    fn handle(&self) -> HANDLE {
        HANDLE(self.0 as _)
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.handle()) };
    }
}

struct Worker {
    stop: Event,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    fn start(name: &str, run: impl FnOnce(HANDLE) + Send + 'static) -> Option<Self> {
        let stop = Event::new(true).ok()?;
        let handle = stop.0;
        let thread = thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || run(HANDLE(handle as _)))
            .ok()?;
        Some(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = unsafe { SetEvent(self.stop.handle()) };
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
