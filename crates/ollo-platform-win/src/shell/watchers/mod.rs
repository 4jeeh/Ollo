mod audio;
mod call;
pub(super) mod clipboard;
pub(crate) mod fullscreen;
mod loopback;
mod lyrics;
mod media;
pub(crate) mod power;
pub(crate) mod privacy;

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

use ollo_core::generated_tokens::motion;
use ollo_core::{AppAction, CallSnapshot, MediaCommand, MediaSnapshot};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

use super::window::Events;

pub(super) use fullscreen::WM_FULLSCREEN_CHANGED;
pub(super) use power::power_setting_changed;

pub(super) struct Watchers {
    transport: Option<Commands<MediaCommand>>,
    mute: Option<Commands<bool>>,
    media: Updates<MediaSnapshot>,
    call: Updates<CallSnapshot>,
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
        let media = Updates::new(hwnd);
        let call = Updates::new(hwnd);
        Self {
            transport: Commands::start("ollo-smtc", media.clone(), media::watch),
            mute: Commands::start("ollo-call", call.clone(), call::watch),
            media,
            call,
            _audio: audio::start(volume.clone()),
            _privacy: privacy::start(sensors.clone()),
            fullscreen: fullscreen::Fullscreen::new(hwnd),
            power: power::Power::new(hwnd),
            volume,
            sensors,
        }
    }

    pub fn transport(&self, command: MediaCommand) {
        if let Some(sender) = &self.transport {
            sender.send(command);
        }
    }

    pub fn set_mute(&self, muted: bool) {
        if let Some(sender) = &self.mute {
            sender.send(muted);
        }
    }

    pub fn actions(&mut self, events: &Events, now_ms: u64) -> [Option<AppAction>; 6] {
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
        let media = self
            .media
            .take()
            .map(|media| AppAction::UpdateMedia { now_ms, media });
        let call = self
            .call
            .take()
            .map(|call| AppAction::UpdateCall { now_ms, call });
        [fullscreen, volume, battery, privacy, media, call]
    }
}

// A single pending snapshot; Some(None) explicitly clears a previous session.
#[derive(Clone)]
struct Updates<T> {
    hwnd: usize,
    pending: Arc<Mutex<Option<Option<T>>>>,
}

impl<T> Updates<T> {
    fn new(hwnd: HWND) -> Self {
        Self {
            hwnd: hwnd.0 as usize,
            pending: Arc::default(),
        }
    }
    fn publish(&self, value: Option<T>) {
        let notify = self
            .pending
            .lock()
            .is_ok_and(|mut slot| slot.replace(value).is_none());
        if notify {
            let _ =
                unsafe { PostMessageW(Some(HWND(self.hwnd as _)), WM_APP, WPARAM(0), LPARAM(0)) };
        }
    }
    fn take(&self) -> Option<Option<T>> {
        self.pending.lock().ok()?.take()
    }
}

struct Commands<T> {
    _worker: Worker,
    wake: Arc<Event>,
    sender: mpsc::SyncSender<T>,
}

impl<T: Send + 'static> Commands<T> {
    fn start<S: Send + 'static>(
        name: &str,
        out: Updates<S>,
        run: fn(HANDLE, HANDLE, mpsc::Receiver<T>, Updates<S>) -> windows::core::Result<()>,
    ) -> Option<Self> {
        let (sender, rx) = mpsc::sync_channel(32);
        let wake = Arc::new(Event::new(false).ok()?);
        let signal = wake.clone();
        let worker = Worker::start(name, move |stop| {
            let _ = run(stop, signal.handle(), rx, out);
        })?;
        Some(Self {
            _worker: worker,
            wake,
            sender,
        })
    }
    fn send(&self, command: T) {
        if self.sender.try_send(command).is_ok() {
            let _ = unsafe { SetEvent(self.wake.handle()) };
        }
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
