mod gpu;
mod smoke;
pub(crate) mod timers;
pub(crate) mod watchers;
mod window;

use std::time::Instant;

use ollo_core::{AppAction, I18nCatalog, OlloConfig, OlloCore, RenderSnapshot};
use windows::Win32::System::Com::{
    COINIT, COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, IsIconic, MSG, TranslateMessage,
};

use crate::WinPlatformError;
use gpu::{CompositionSurface, Gpu};
use timers::Timers;
use watchers::Watchers;
use window::{Window, WindowClass, dpi_scale};

type Result<T> = std::result::Result<T, WinPlatformError>;

fn win32(operation: &'static str, source: windows::core::Error) -> WinPlatformError {
    WinPlatformError::Win32 { operation, source }
}

struct Apartment;

impl Apartment {
    fn enter(mode: COINIT) -> windows::core::Result<Self> {
        unsafe { CoInitializeEx(None, mode) }.ok()?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

struct Panel {
    surface: CompositionSurface,
    window: Window,
}

impl Panel {
    fn render(
        &mut self,
        gpu: &mut Gpu,
        snapshot: &RenderSnapshot,
        i18n: &I18nCatalog,
        settings: bool,
    ) -> Result<bool> {
        if unsafe { IsIconic(self.window.hwnd) }.as_bool() {
            return Ok(false);
        }
        let size = self.window.client_size()?;
        let scale = dpi_scale(self.window.dpi);
        let presented = self
            .surface
            .render(gpu, snapshot, i18n, size, scale, settings)?;
        if !settings && presented {
            self.window.set_hit_layout(snapshot, size.0, scale)?;
        }
        Ok(presented)
    }
}

#[derive(Default)]
struct Settings(Option<Panel>);

impl Settings {
    fn is_open(&self) -> bool {
        self.0.is_some()
    }

    fn open(&mut self, class: &WindowClass, gpu: &Gpu, title: &str) -> Result<()> {
        if !self.is_open() {
            let window = Window::create(class, title, false)?;
            let surface = CompositionSurface::new(&gpu.instance, window.hwnd)?;
            self.0 = Some(Panel { surface, window });
        }
        Ok(())
    }

    fn close(&mut self) {
        self.0 = None;
    }

    fn update(
        &mut self,
        gpu: &mut Gpu,
        snapshot: &RenderSnapshot,
        i18n: &I18nCatalog,
        redraw: bool,
    ) -> Result<bool> {
        let Some(panel) = &mut self.0 else {
            return Ok(false);
        };
        let events = panel.window.take_events();
        if events.close {
            self.close();
            return Ok(false);
        }
        panel.window.apply_display_events(&events)?;
        if redraw || events.redraw || events.display_changed || events.dpi_change.is_some() {
            return panel.render(gpu, snapshot, i18n, true);
        }
        Ok(false)
    }
}

struct Shell<'a> {
    watchers: Option<Watchers>,
    timers: Timers,
    settings: Settings,
    overlay: Panel,
    gpu: Gpu,
    class: &'a WindowClass,
    core: OlloCore,
    snapshot: RenderSnapshot,
    snapshot_changed: bool,
    start: Instant,
    smoke: bool,
}

#[derive(Default)]
struct Update {
    close: bool,
    ticked: bool,
    expired: bool,
    overlay_presented: bool,
    settings_presented: bool,
}

impl Shell<'_> {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    fn dispatch(&mut self, action: AppAction) {
        let toggle = matches!(action, AppAction::ToggleCallMute);
        self.snapshot = self.core.dispatch(action);
        if let Some(watchers) = &self.watchers {
            if toggle && let Some(call) = &self.snapshot.call {
                watchers.set_mute(call.muted);
            }
            for command in self.core.take_media_commands() {
                watchers.transport(command);
            }
        }
        self.snapshot_changed = true;
    }

    fn advance(&mut self) -> Result<Update> {
        let mut events = self.overlay.window.take_events();
        if events.close {
            return Ok(Update {
                close: true,
                ..Default::default()
            });
        }
        self.overlay.window.apply_display_events(&events)?;
        let mut update = Update::default();
        let now_ms = self.now_ms();
        if let Some(watchers) = &mut self.watchers {
            for action in watchers.actions(&events, now_ms).into_iter().flatten() {
                self.dispatch(action);
            }
        }
        if let Some(action) = events.action.take() {
            self.dispatch(action);
        }
        update.expired = events.expiry && self.timers.take_expiry()?;
        let frame_dt = events.frame.then(|| self.timers.frame_elapsed()).flatten();
        update.ticked = frame_dt.is_some();
        if update.ticked || update.expired {
            self.dispatch(AppAction::Tick {
                dt_ms: frame_dt.unwrap_or(0),
                now_ms,
            });
        }
        self.timers.sync(
            self.snapshot.is_animating,
            self.snapshot.next_expiry_ms,
            self.now_ms(),
        )?;

        let snapshot_changed = std::mem::take(&mut self.snapshot_changed);
        if snapshot_changed
            || events.redraw
            || events.display_changed
            || events.dpi_change.is_some()
        {
            update.overlay_presented =
                self.overlay
                    .render(&mut self.gpu, &self.snapshot, &self.core.i18n, false)?;
        }

        if events.open_settings && !self.settings.is_open() {
            self.settings
                .open(self.class, &self.gpu, &self.core.t("ollo-settings-title"))?;
            update.settings_presented =
                self.settings
                    .update(&mut self.gpu, &self.snapshot, &self.core.i18n, true)?;
            if let Some(settings) = &self.settings.0 {
                settings.window.show(!self.smoke)?;
            }
        } else {
            update.settings_presented = self.settings.update(
                &mut self.gpu,
                &self.snapshot,
                &self.core.i18n,
                snapshot_changed,
            )?;
        }
        Ok(update)
    }
}

pub(super) fn run(smoke: bool) -> Result<()> {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let _apartment =
        Apartment::enter(COINIT_APARTMENTTHREADED).map_err(|err| win32("CoInitializeEx", err))?;
    let class = WindowClass::register()?;
    let core = OlloCore::new(OlloConfig::default())
        .map_err(|err| WinPlatformError::InitFailed(err.to_string()))?;
    let snapshot = core.state.snapshot();
    let window = Window::create(&class, &core.t("ollo-app-name"), true)?;
    let instance = gpu::instance();
    let surface = CompositionSurface::new(&instance, window.hwnd)?;
    let mut gpu = Gpu::new(instance, &surface)?;
    let timers = Timers::new(window.hwnd);
    let mut overlay = Panel { surface, window };
    let presented = overlay.render(&mut gpu, &snapshot, &core.i18n, false)?;
    overlay.window.show(false)?;

    let mut shell = Shell {
        watchers: (!smoke).then(|| Watchers::new(overlay.window.hwnd)),
        timers,
        settings: Settings::default(),
        overlay,
        gpu,
        class: &class,
        core,
        snapshot,
        snapshot_changed: false,
        start: Instant::now(),
        smoke,
    };
    let mut smoke_run = smoke.then(smoke::SmokeRun::default);
    if let Some(smoke_run) = &mut smoke_run {
        smoke_run.start(&mut shell, presented)?;
    }

    loop {
        let mut message = MSG::default();
        match unsafe { GetMessageW(&mut message, None, 0, 0) }.0 {
            -1 => return Err(win32("GetMessageW", windows::core::Error::from_thread())),
            0 if message.wParam.0 != 0 => {
                return Err(WinPlatformError::InitFailed(
                    "Win32 message loop aborted".into(),
                ));
            }
            0 => break,
            _ => unsafe {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            },
        }
        let update = shell.advance()?;
        if update.close {
            break;
        }
        if let Some(smoke_run) = &mut smoke_run
            && smoke_run.check_frame(&mut shell, update)?
        {
            return Ok(());
        }
    }
    if smoke {
        return Err(WinPlatformError::Smoke(
            "window closed before verification completed",
        ));
    }
    Ok(())
}
