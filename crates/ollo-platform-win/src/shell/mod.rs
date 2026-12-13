mod a11y;
mod gpu;
mod input;
mod shelf;
mod smoke;
mod storage;
pub(crate) mod timers;
pub(crate) mod watchers;
mod window;

use ollo_core::{AppAction, I18nCatalog, OlloCore, RenderSnapshot, features::MAX_SHELF_ITEMS};
use windows::Win32::System::Com::{COINIT, CoInitializeEx, CoUninitialize};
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

fn diagnostic(message: &'static str) {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OutputDebugStringW(message: *const u16);
    }
    let text: Vec<_> = message.encode_utf16().chain([0]).collect();
    unsafe { OutputDebugStringW(text.as_ptr()) };
}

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
        if let Some(adapter) = self.window.accessibility() {
            adapter.update(snapshot, i18n, size, scale, settings);
        }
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

    fn events(&mut self) -> Result<window::Events> {
        let Some(panel) = &mut self.0 else {
            return Ok(Default::default());
        };
        let events = panel.window.take_events();
        if events.close {
            self.close();
            return Ok(Default::default());
        }
        panel.window.apply_display_events(&events)?;
        Ok(events)
    }
}

struct Shell<'a> {
    target: shelf::Registration,
    clipboard: Option<watchers::clipboard::Clipboard>,
    storage: Option<storage::Storage>,
    watchers: Option<Watchers>,
    timers: Timers,
    settings: Settings,
    overlay: Panel,
    gpu: Gpu,
    class: &'a WindowClass,
    core: OlloCore,
    snapshot: RenderSnapshot,
    snapshot_changed: bool,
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
        self.overlay.window.now_ms()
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

    fn sync_io(&mut self, events: &window::Events, now_ms: u64) {
        if events.clipboard_changed
            && let Some(action) = self
                .clipboard
                .as_ref()
                .and_then(|c| c.read(self.snapshot.config.features.privacy_redaction, now_ms))
        {
            self.dispatch(action);
        }
        if let Some(clipboard) = &mut self.clipboard {
            for text in self.core.take_clipboard_requests() {
                if clipboard.write(&text).is_err() {
                    diagnostic("Ollo: clipboard write failed");
                }
            }
        }
        let (hover, files) = self.target.take();
        if let Some(file_count) = hover {
            self.dispatch(AppAction::SetDragHover {
                active: file_count != 0,
                file_count,
                now_ms,
            });
        }
        let mut rejected = Vec::new();
        while let Some(reply) = self.storage.as_mut().and_then(storage::Storage::next) {
            match reply {
                storage::Reply::Copied(Some(entry)) => {
                    self.dispatch(AppAction::StageShelfItem(entry.clone()));
                    if self.core.state.shelf.get(&entry.id).is_none() {
                        rejected.push(entry);
                    }
                }
                storage::Reply::Copied(None) => diagnostic("Ollo: shelf copy failed"),
                storage::Reply::Export(id, path, drag) => {
                    if self.core.state.shelf.get(&id).is_some() {
                        self.target.capacity(0);
                        shelf::export(&path, drag);
                    }
                }
            }
        }
        if let Some(storage) = &mut self.storage {
            storage.submit(&mut self.core, files, rejected, events.drag_export);
            let slots = if self.snapshot.config.features.file_shelf {
                MAX_SHELF_ITEMS.saturating_sub(self.snapshot.shelf_count + storage.copying)
            } else {
                0
            };
            self.target.capacity(slots);
        }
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
        let settings = self.settings.events()?;
        if let Some(action) = settings.settings_action {
            self.dispatch(action.into_app_action(&self.core.state.config));
        }
        if let Some(watchers) = &mut self.watchers {
            for action in watchers.actions(&events, now_ms).into_iter().flatten() {
                self.dispatch(action);
            }
        }
        for action in events.actions.drain(..) {
            self.dispatch(action);
        }
        let wake = events.mascot && self.timers.take_mascot()?;
        update.expired = events.expiry && self.timers.take_expiry()?;
        let frame_dt = events.frame.then(|| self.timers.frame_elapsed()).flatten();
        update.ticked = frame_dt.is_some();
        if wake || update.ticked || update.expired || (events.pomodoro && self.timers.pomodoro) {
            let dt_ms = self
                .timers
                .tick_delta(frame_dt.unwrap_or(0), events.pomodoro);
            self.dispatch(AppAction::Tick { dt_ms, now_ms });
        }
        self.sync_io(&events, now_ms);
        if self.snapshot.assistant_input_open
            && (self.snapshot.shell_mode != ollo_core::ShellMode::Expanded
                || self.snapshot.active_tab != ollo_core::ActiveTab::Companion)
        {
            self.dispatch(AppAction::ToggleAssistantInput(false));
        }
        self.overlay.window.sync_input(&self.snapshot, self.smoke)?;
        self.timers
            .sync(&self.snapshot, self.now_ms(), events.settings_changed)?;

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

        let opening = events.open_settings && !self.settings.is_open();
        if opening {
            self.settings
                .open(self.class, &self.gpu, &self.core.t("ollo-settings-title"))?;
        }
        if let Some(panel) = &mut self.settings.0
            && (opening
                || snapshot_changed
                || settings.redraw
                || settings.display_changed
                || settings.dpi_change.is_some())
        {
            update.settings_presented =
                panel.render(&mut self.gpu, &self.snapshot, &self.core.i18n, true)?;
            if opening {
                panel.window.show(!self.smoke)?;
            }
        }
        Ok(update)
    }
}

pub(super) fn run(smoke: bool) -> Result<()> {
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let _apartment = shelf::OleApartment::enter().map_err(|err| win32("OleInitialize", err))?;
    let class = WindowClass::register()?;
    let root = (!smoke).then(storage::root).transpose()?;
    let core = storage::load(root.as_deref())?;
    let snapshot = core.state.snapshot();
    let window = Window::create(&class, &core.t("ollo-app-name"), true)?;
    let instance = gpu::instance();
    let surface = CompositionSurface::new(&instance, window.hwnd)?;
    let mut gpu = Gpu::new(instance, &surface)?;
    let timers = Timers::new(window.hwnd);
    let mut overlay = Panel { surface, window };
    let presented = overlay.render(&mut gpu, &snapshot, &core.i18n, false)?;
    overlay.window.show(false)?;

    let hwnd = overlay.window.hwnd;
    let target =
        shelf::Registration::register(hwnd).map_err(|err| win32("RegisterDragDrop", err))?;
    if !smoke && snapshot.config.features.file_shelf {
        target.capacity(MAX_SHELF_ITEMS);
    }
    let mut shell = Shell {
        target,
        clipboard: (!smoke)
            .then(|| watchers::clipboard::Clipboard::listen(hwnd))
            .transpose()
            .map_err(|err| win32("AddClipboardFormatListener", err))?,
        storage: root
            .map(|path| storage::Storage::start(hwnd, path))
            .transpose()?,
        watchers: (!smoke).then(|| Watchers::new(overlay.window.hwnd)),
        timers,
        settings: Settings::default(),
        overlay,
        gpu,
        class: &class,
        core,
        snapshot,
        snapshot_changed: false,
        smoke,
    };
    shell.timers.sync(&shell.snapshot, shell.now_ms(), false)?;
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
