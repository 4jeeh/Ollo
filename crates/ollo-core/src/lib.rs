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
    ActiveTab, AppAction, AssistantEngine, AssistantRequest, AssistantResponse,
    DefaultTamagotchiAdapter, LocalAssistantEngine, MascotActivity, MascotAdapter,
    MascotFrameIntent, MascotMood, MascotState, MediaSnapshot, NoopSyncBridge, OlloAppState,
    PrioritySlotQueue, QrShareMetadata, RenderSnapshot, ShellGeometryState, ShellMode, SlotItem,
    SlotKind, SlotPayload, Spring1D, SyncBridge,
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

    /// Resolves a localized string using the active configured locale.
    #[must_use]
    pub fn t(&self, key: &str) -> String {
        self.i18n.text(self.state.config.locale, key)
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
}
