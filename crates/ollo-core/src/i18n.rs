use std::sync::OnceLock;

use fluent::concurrent::FluentBundle;
use fluent::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

use crate::OlloError;
use crate::config::LocaleId;
use crate::state::mascot::MascotMood;
use crate::state::queue::{SlotItem, SlotPayload};

const EN_US_FTL: &str = include_str!("../locales/en-US/main.ftl");
const ID_ID_FTL: &str = include_str!("../locales/id-ID/main.ftl");
static SHARED_CATALOG: OnceLock<Option<I18nCatalog>> = OnceLock::new();

/// Thread-safe Fluent catalog embedding built-in `en-US` and `id-ID` bundles.
pub struct I18nCatalog {
    en_us: FluentBundle<FluentResource>,
    id_id: FluentBundle<FluentResource>,
}

impl std::fmt::Debug for I18nCatalog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("I18nCatalog")
            .field("locales", &["en-US", "id-ID"])
            .finish()
    }
}

impl I18nCatalog {
    /// Compiles and registers built-in Fluent localization resources.
    pub fn new() -> Result<Self, OlloError> {
        let en_us = build_bundle("en-US", EN_US_FTL)?;
        let id_id = build_bundle("id-ID", ID_ID_FTL)?;
        Ok(Self { en_us, id_id })
    }

    /// Returns a lazily-initialized shared catalog for pure-state localization without panicking.
    #[must_use]
    pub fn shared() -> Option<&'static Self> {
        SHARED_CATALOG.get_or_init(|| Self::new().ok()).as_ref()
    }

    /// Returns the localized label for a `MascotMood`.
    #[must_use]
    pub fn format_mood_label(&self, locale: LocaleId, mood: MascotMood) -> String {
        self.text(locale, mood.label_key())
    }

    /// Formats a key with no interpolation arguments, falling back to `en-US` then key name.
    #[must_use]
    pub fn text(&self, locale: LocaleId, key: &str) -> String {
        self.text_with_args(locale, key, &[])
    }

    /// Formats a key with string key-value pairs, falling back to `en-US` then key name.
    #[must_use]
    pub fn text_with_args(&self, locale: LocaleId, key: &str, pairs: &[(&str, &str)]) -> String {
        let mut args = FluentArgs::new();
        for (arg_key, arg_val) in pairs {
            args.set(*arg_key, FluentValue::from(*arg_val));
        }

        let primary = match locale {
            LocaleId::EnUs => &self.en_us,
            LocaleId::IdId => &self.id_id,
        };

        if let Some(formatted) = format_from_bundle(primary, key, Some(&args)) {
            return formatted;
        }
        if locale != LocaleId::EnUs
            && let Some(fallback) = format_from_bundle(&self.en_us, key, Some(&args))
        {
            return fallback;
        }
        key.to_owned()
    }

    /// Formats a key with numeric count/value interpolation for plural rules.
    #[must_use]
    pub fn text_with_number(&self, locale: LocaleId, key: &str, var: &str, value: i64) -> String {
        let mut args = FluentArgs::new();
        args.set(var, FluentValue::from(value));

        let primary = match locale {
            LocaleId::EnUs => &self.en_us,
            LocaleId::IdId => &self.id_id,
        };

        if let Some(formatted) = format_from_bundle(primary, key, Some(&args)) {
            return formatted;
        }
        if locale != LocaleId::EnUs
            && let Some(fallback) = format_from_bundle(&self.en_us, key, Some(&args))
        {
            return fallback;
        }
        key.to_owned()
    }

    /// Formats a localized transient HUD label (`volume`, `brightness`, `battery`, `network`) with fallback.
    #[must_use]
    pub fn format_hud_label(&self, locale: LocaleId, metric: &str, percent: u8) -> String {
        let clamped = percent.min(100);
        let key = match metric.trim().to_ascii_lowercase().as_str() {
            "volume" | "hud:volume" | "audio" => Some("ollo-hud-volume"),
            "brightness" | "hud:brightness" | "display" => Some("ollo-hud-brightness"),
            "battery" | "hud:battery" | "power" => Some("ollo-hud-battery"),
            "network" | "hud:network" | "wifi" => Some("ollo-hud-network"),
            _ => None,
        };

        if let Some(key) = key {
            return self.text_with_number(locale, key, "percent", i64::from(clamped));
        }

        let trimmed = metric.trim();
        if trimmed.is_empty() {
            format!("{clamped}%")
        } else {
            format!("{trimmed} {clamped}%")
        }
    }

    /// Formats a localized privacy sensor status label, appending the active app name when provided.
    #[must_use]
    pub fn format_privacy_label(
        &self,
        locale: LocaleId,
        mic_active: bool,
        cam_active: bool,
        app_name: Option<&str>,
    ) -> String {
        let base = match (mic_active, cam_active) {
            (true, true) => self.text(locale, "ollo-hud-mic-cam-active"),
            (false, true) => self.text(locale, "ollo-hud-cam-active"),
            (true, false) => self.text(locale, "ollo-hud-mic-active"),
            (false, false) => self.text(locale, "ollo-status-idle"),
        };
        if (mic_active || cam_active)
            && let Some(app) = app_name.map(str::trim).filter(|s| !s.is_empty())
        {
            return format!("{base} ({app})");
        }
        base
    }

    /// Formats a localized summary for an active slot (or idle status when absent).
    #[must_use]
    pub fn format_slot_summary(&self, locale: LocaleId, slot: Option<&SlotItem>) -> String {
        match slot.map(|item| &item.payload) {
            Some(SlotPayload::Media(media)) => {
                if media.artist.is_empty() {
                    media.title.clone()
                } else {
                    format!("{} — {}", media.title, media.artist)
                }
            }
            Some(SlotPayload::Hud { metric, percent }) => {
                self.format_hud_label(locale, metric, *percent)
            }
            Some(SlotPayload::Timer {
                label,
                remaining_secs,
                ..
            }) => format!(
                "{label} {:02}:{:02}",
                remaining_secs / 60,
                remaining_secs % 60
            ),
            Some(SlotPayload::Call {
                caller,
                elapsed_secs,
                muted,
            }) => {
                let name = if caller.trim().is_empty() {
                    self.text(locale, "ollo-call-active")
                } else {
                    caller.trim().to_owned()
                };
                if *muted {
                    format!(
                        "{name} · {:02}:{:02} · {}",
                        elapsed_secs / 60,
                        elapsed_secs % 60,
                        self.text(locale, "ollo-call-muted")
                    )
                } else {
                    format!("{name} · {:02}:{:02}", elapsed_secs / 60, elapsed_secs % 60)
                }
            }
            Some(SlotPayload::Privacy {
                mic_active,
                cam_active,
                app_name,
            }) => self.format_privacy_label(locale, *mic_active, *cam_active, app_name.as_deref()),
            Some(SlotPayload::Notification {
                app_name,
                title,
                redacted,
                ..
            }) => {
                if *redacted {
                    let hidden = self.text(locale, "ollo-clipboard-redacted");
                    let app = app_name.trim();
                    if app.is_empty() {
                        hidden
                    } else {
                        format!("{app} · {hidden}")
                    }
                } else {
                    title.clone()
                }
            }
            Some(SlotPayload::DragDrop { file_count }) => {
                if *file_count == 0 {
                    self.text(locale, "ollo-shelf-drop-hint")
                } else {
                    self.text_with_number(
                        locale,
                        "ollo-shelf-drag-count",
                        "count",
                        i64::from(*file_count),
                    )
                }
            }
            Some(SlotPayload::Ambient { clock_label, .. }) => clock_label.clone(),
            None => self.text(locale, "ollo-status-idle"),
        }
    }
}

fn build_bundle(
    tag: &str,
    source: &'static str,
) -> Result<FluentBundle<FluentResource>, OlloError> {
    let langid: LanguageIdentifier = tag
        .parse()
        .map_err(|_| OlloError::InvalidLocale(tag.to_owned()))?;
    let resource =
        FluentResource::try_new(source.to_owned()).map_err(|(_, errs)| OlloError::FluentParse {
            locale: tag.to_owned(),
            details: format!("{errs:?}"),
        })?;
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|errs| OlloError::FluentParse {
            locale: tag.to_owned(),
            details: format!("{errs:?}"),
        })?;
    Ok(bundle)
}

fn format_from_bundle(
    bundle: &FluentBundle<FluentResource>,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<String> {
    let msg = bundle.get_message(key)?;
    let pattern = msg.value()?;
    let mut errors = Vec::new();
    let formatted = bundle.format_pattern(pattern, args, &mut errors);
    Some(formatted.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_english_and_indonesian_keys() {
        let catalog = I18nCatalog::new().expect("catalog init");
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-tab-shelf"), "Shelf");
        assert_eq!(catalog.text(LocaleId::IdId, "ollo-tab-shelf"), "Rak File");
        assert_eq!(
            catalog.text_with_number(LocaleId::EnUs, "ollo-shelf-count", "count", 1),
            "1 file on shelf"
        );
        assert_eq!(
            catalog.text_with_number(LocaleId::IdId, "ollo-shelf-count", "count", 3),
            "3 file di rak"
        );
    }

    #[test]
    fn resolves_media_lyrics_and_call_keys_in_both_locales() {
        let catalog = I18nCatalog::new().expect("catalog init");
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-media-play"), "Play");
        assert_eq!(catalog.text(LocaleId::IdId, "ollo-media-play"), "Putar");
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-media-pause"), "Pause");
        assert_eq!(catalog.text(LocaleId::IdId, "ollo-media-pause"), "Jeda");
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-media-next"), "Next");
        assert_eq!(
            catalog.text(LocaleId::IdId, "ollo-media-next"),
            "Berikutnya"
        );
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-media-prev"), "Previous");
        assert_eq!(
            catalog.text(LocaleId::IdId, "ollo-media-prev"),
            "Sebelumnya"
        );
        assert_eq!(
            catalog.text(LocaleId::EnUs, "ollo-lyrics-empty"),
            "No synced lyrics"
        );
        assert_eq!(
            catalog.text(LocaleId::IdId, "ollo-lyrics-empty"),
            "Lirik tidak tersedia"
        );
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-call-active"), "In call");
        assert_eq!(
            catalog.text(LocaleId::IdId, "ollo-call-active"),
            "Dalam panggilan"
        );
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-call-muted"), "Muted");
        assert_eq!(
            catalog.text(LocaleId::IdId, "ollo-call-muted"),
            "Mikrofon bisu"
        );
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-call-mute"), "Mute");
        assert_eq!(catalog.text(LocaleId::IdId, "ollo-call-mute"), "Bisukan");
        assert_eq!(catalog.text(LocaleId::EnUs, "ollo-call-unmute"), "Unmute");
        assert_eq!(catalog.text(LocaleId::IdId, "ollo-call-unmute"), "Aktifkan");
    }

    #[test]
    fn redacts_notification_summary_when_privacy_flag_is_set() {
        let catalog = I18nCatalog::new().expect("catalog init");
        let secret = SlotItem {
            key: "notif:otp".to_owned(),
            kind: crate::state::queue::SlotKind::SmartNotification,
            payload: SlotPayload::Notification {
                app_name: "BankApp".to_owned(),
                title: "OTP 482910".to_owned(),
                body: "Never share 482910".to_owned(),
                redacted: true,
            },
            updated_at_ms: 100,
            expires_at_ms: Some(5000),
        };
        let en = catalog.format_slot_summary(LocaleId::EnUs, Some(&secret));
        assert!(!en.contains("482910"));
        assert!(en.contains("BankApp"));
        assert!(en.contains("Sensitive content hidden"));

        let id = catalog.format_slot_summary(LocaleId::IdId, Some(&secret));
        assert!(!id.contains("482910"));
        assert!(id.contains("BankApp"));
    }
}
