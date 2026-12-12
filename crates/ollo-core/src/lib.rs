//! Ollo shared pure-Rust core: 3-layer state machine, Fluent i18n, config, and feature utilities.

pub mod config;
pub mod error;
pub mod features;
pub mod generated_tokens;
pub mod i18n;
pub mod state;

pub use config::{FeatureFlags, LocaleId, OlloConfig, ShellPlacement};
pub use error::OlloError;
pub use i18n::I18nCatalog;
pub use state::{
    ActiveTab, AppAction, AssistantEngine, AssistantRequest, AssistantResponse, CallSnapshot,
    DefaultTamagotchiAdapter, LocalAssistantEngine, MascotActivity, MascotAdapter,
    MascotFrameIntent, MascotMood, MascotState, MediaCommand, MediaSnapshot, NoopSyncBridge,
    OlloAppState, PrioritySlotQueue, QrShareMetadata, RenderSnapshot, ShellGeometryState,
    ShellMode, SlotItem, SlotKind, SlotPayload, Spring1D, SyncBridge,
};

/// Top-level facade combining application state and Fluent localization.
#[derive(Debug)]
pub struct OlloCore {
    pub state: OlloAppState,
    pub i18n: I18nCatalog,
}

impl OlloCore {
    /// Initializes `OlloCore` from a user configuration and compiles embedded Fluent catalogs.
    pub fn new(config: OlloConfig) -> Result<Self, OlloError> {
        let i18n = I18nCatalog::new()?;
        let state = OlloAppState::new(config);
        Ok(Self { state, i18n })
    }

    /// Dispatches an action and returns the updated render snapshot.
    pub fn dispatch(&mut self, action: AppAction) -> RenderSnapshot {
        self.state.dispatch(action);
        self.state.snapshot()
    }

    /// Drains queued outbound media transport commands requested via `AppAction::RequestMediaCommand`.
    pub fn take_media_commands(&mut self) -> Vec<MediaCommand> {
        self.state.take_media_commands()
    }

    /// Resolves a localized string using the active configured locale.
    #[must_use]
    pub fn t(&self, key: &str) -> String {
        self.i18n.text(self.state.config.locale, key)
    }

    /// Formats a localized transient HUD label (`volume`, `brightness`, `battery`, `network`) with fallback.
    #[must_use]
    pub fn format_hud_label(&self, metric: &str, percent: u8) -> String {
        self.i18n
            .format_hud_label(self.state.config.locale, metric, percent)
    }

    /// Formats a concise localized summary for the active slot (or idle status if none).
    #[must_use]
    pub fn format_slot_summary(&self, slot: Option<&SlotItem>) -> String {
        self.i18n
            .format_slot_summary(self.state.config.locale, slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_facade_dispatches_and_localizes() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");
        assert_eq!(core.t("ollo-app-name"), "Ollo");
        core.dispatch(AppAction::SetLocale(LocaleId::IdId));
        assert_eq!(core.t("ollo-tab-focus"), "Fokus");
    }

    #[test]
    fn formats_localized_hud_labels_with_clean_fallback() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");
        assert_eq!(core.format_hud_label("volume", 72), "Volume 72%");
        assert_eq!(core.format_hud_label("Brightness", 50), "Brightness 50%");
        assert_eq!(core.format_hud_label("battery", 105), "Battery 100%");
        assert_eq!(core.format_hud_label("network", 88), "Network 88%");
        assert_eq!(core.format_hud_label("Custom", 42), "Custom 42%");
        assert_eq!(core.t("ollo-mode-collapsed"), "Collapsed");
        assert_eq!(core.t("ollo-mode-expanded"), "Expanded");

        core.dispatch(AppAction::SetLocale(LocaleId::IdId));
        assert_eq!(core.format_hud_label("volume", 72), "Volume 72%");
        assert_eq!(core.format_hud_label("brightness", 50), "Kecerahan 50%");
        assert_eq!(core.format_hud_label("battery", 85), "Baterai 85%");
        assert_eq!(core.format_hud_label("network", 60), "Jaringan 60%");
        assert_eq!(core.t("ollo-mode-collapsed"), "Ringkas");
        assert_eq!(core.t("ollo-mode-expanded"), "Diperluas");
    }
}
