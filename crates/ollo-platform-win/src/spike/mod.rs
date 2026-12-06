mod gpu;
mod smoke;
mod window;

use std::time::Instant;

use ollo_core::{AppAction, I18nCatalog, OlloConfig, OlloCore, RenderSnapshot};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, IsIconic, KillTimer, MSG, SetTimer, TranslateMessage,
};

use crate::WinPlatformError;
use crate::hit_test::PillRect;
use gpu::{CompositionSurface, Gpu};
use window::{Window, WindowClass, dpi_scale};

type Result<T> = std::result::Result<T, WinPlatformError>;
const FRAME_TIMER_ID: usize = 1;
const FRAME_MS: u32 = 16;

fn win32(operation: &'static str, source: windows::core::Error) -> WinPlatformError {
    WinPlatformError::Win32 { operation, source }
}

struct Apartment;

impl Apartment {
    fn enter() -> Result<Self> {
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|err| win32("CoInitializeEx", err))?;
        Ok(Self)
    }
}

impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

struct FrameTimer {
    hwnd: HWND,
    last_frame: Option<Instant>,
}

impl FrameTimer {
    fn sync(&mut self, animating: bool) -> Result<()> {
        match (self.last_frame.is_some(), animating) {
            (false, true) => {
                if unsafe { SetTimer(Some(self.hwnd), FRAME_TIMER_ID, FRAME_MS, None) } == 0 {
                    return Err(win32("SetTimer", windows::core::Error::from_thread()));
                }
                self.last_frame = Some(Instant::now());
            }
            (true, false) => {
                unsafe { KillTimer(Some(self.hwnd), FRAME_TIMER_ID) }
                    .map_err(|err| win32("KillTimer", err))?;
                self.last_frame = None;
            }
            _ => {}
        }
        Ok(())
    }

    fn tick(&mut self) -> Option<u32> {
        let previous = self.last_frame.as_mut()?;
        let now = Instant::now();
        let elapsed = now.duration_since(*previous).as_millis().clamp(1, 50) as u32;
        *previous = now;
        Some(elapsed)
    }
}

impl Drop for FrameTimer {
    fn drop(&mut self) {
        let _ = self.sync(false);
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
            self.window
                .set_hit_rect(PillRect::from_snapshot(snapshot, size.0, scale), scale)?;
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
        panel.window.apply_display_events(events)?;
        if redraw || events.redraw || events.display_changed || events.dpi_change.is_some() {
            return panel.render(gpu, snapshot, i18n, true);
        }
        Ok(false)
    }
}

struct Spike<'a> {
    timer: FrameTimer,
    settings: Settings,
    overlay: Panel,
    gpu: Gpu,
    class: &'a WindowClass,
    core: OlloCore,
    snapshot: RenderSnapshot,
    start: Instant,
    smoke: bool,
}

#[derive(Default)]
struct Update {
    close: bool,
    ticked: bool,
    overlay_presented: bool,
    settings_presented: bool,
}

impl Spike<'_> {
    fn advance(&mut self) -> Result<Update> {
        let events = self.overlay.window.take_events();
        if events.close {
            return Ok(Update {
                close: true,
                ..Default::default()
            });
        }
        self.overlay.window.apply_display_events(events)?;
        if events.toggle_expanded {
            self.snapshot = self.core.dispatch(AppAction::ToggleExpanded);
        }
        let mut update = Update::default();
        if events.frame
            && let Some(dt_ms) = self.timer.tick()
        {
            self.snapshot = self.core.dispatch(AppAction::Tick {
                dt_ms,
                now_ms: self.start.elapsed().as_millis() as u64,
            });
            update.ticked = true;
        }
        self.timer.sync(self.snapshot.is_animating)?;

        let snapshot_changed = update.ticked || events.toggle_expanded;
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
    let _apartment = Apartment::enter()?;
    let class = WindowClass::register()?;
    let core = OlloCore::new(OlloConfig::default())
        .map_err(|err| WinPlatformError::InitFailed(err.to_string()))?;
    let snapshot = core.state.snapshot();
    let window = Window::create(&class, &core.t("ollo-app-name"), true)?;
    let instance = gpu::instance();
    let surface = CompositionSurface::new(&instance, window.hwnd)?;
    let mut gpu = Gpu::new(instance, &surface)?;
    let timer = FrameTimer {
        hwnd: window.hwnd,
        last_frame: None,
    };
    let mut overlay = Panel { surface, window };
    let presented = overlay.render(&mut gpu, &snapshot, &core.i18n, false)?;
    overlay.window.show(false)?;

    let mut spike = Spike {
        timer,
        settings: Settings::default(),
        overlay,
        gpu,
        class: &class,
        core,
        snapshot,
        start: Instant::now(),
        smoke,
    };
    let mut smoke_run = smoke.then(smoke::SmokeRun::default);
    if let Some(smoke_run) = &mut smoke_run {
        smoke_run.start(&mut spike, presented)?;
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
        let update = spike.advance()?;
        if update.close {
            break;
        }
        if let Some(smoke_run) = &mut smoke_run
            && smoke_run.check_frame(&mut spike, update)?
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
