use serde::{Deserialize, Serialize};

use crate::state::geometry::ShellMode;

/// Priority classification for Layer 2 activity slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotKind {
    AmbientIdle = 10,
    FocusTimer = 35,
    MediaLive = 40,
    SmartNotification = 60,
    TransientHud = 75,
    DragHover = 85,
    PrivacyAlert = 90,
    CriticalCall = 100,
}

impl SlotKind {
    /// Default target `ShellMode` associated with this slot when displayed.
    #[must_use]
    pub const fn preferred_shell_mode(self) -> ShellMode {
        match self {
            Self::AmbientIdle => ShellMode::Collapsed,
            Self::FocusTimer | Self::MediaLive | Self::CriticalCall => ShellMode::Compact,
            Self::SmartNotification | Self::TransientHud | Self::PrivacyAlert => ShellMode::Peek,
            Self::DragHover => ShellMode::DragTarget,
        }
    }
}

/// Normalized media playback data pushed by platform adapters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct MediaSnapshot {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub is_playing: bool,
    pub lyric_line: Option<String>,
    pub spectrum_bands: [f32; 6],
}

impl MediaSnapshot {
    /// Clamps finite spectrum bands into `[0.0, 1.0]` and replaces non-finite values with `0.0`.
    #[must_use]
    pub fn sanitized(mut self) -> Self {
        for band in &mut self.spectrum_bands {
            *band = if band.is_finite() {
                band.clamp(0.0, 1.0)
            } else {
                0.0
            };
        }
        self
    }
}

/// Normalized active call or meeting data pushed by platform adapters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CallSnapshot {
    pub caller: String,
    pub elapsed_secs: u32,
    pub muted: bool,
}

/// Outbound media transport intent produced by UI controls for the host OS to execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaCommand {
    PlayPause,
    Next,
    Previous,
}

/// Typed payload carried inside a prioritized slot item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SlotPayload {
    Ambient {
        clock_label: String,
        weather_label: Option<String>,
    },
    Media(MediaSnapshot),
    Timer {
        label: String,
        remaining_secs: u32,
        is_running: bool,
    },
    Hud {
        metric: String,
        percent: u8,
    },
    Privacy {
        mic_active: bool,
        cam_active: bool,
        app_name: Option<String>,
    },
    Notification {
        app_name: String,
        title: String,
        body: String,
        redacted: bool,
    },
    Call {
        caller: String,
        elapsed_secs: u32,
        muted: bool,
    },
    DragDrop {
        file_count: u32,
    },
}

/// Entry managed by the deterministic Layer 2 `PrioritySlotQueue`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SlotItem {
    pub key: String,
    pub kind: SlotKind,
    pub payload: SlotPayload,
    pub updated_at_ms: u64,
    pub expires_at_ms: Option<u64>,
}

/// Deterministic queue resolving slot preemption, TTL expiry, and restoration.
#[derive(Debug, Clone, Default)]
pub struct PrioritySlotQueue {
    items: Vec<SlotItem>,
}

impl PrioritySlotQueue {
    #[must_use]
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    /// Inserts or replaces an item sharing `item.key` without creating duplicates.
    pub fn upsert(&mut self, item: SlotItem) {
        if let Some(existing) = self.items.iter_mut().find(|x| x.key == item.key) {
            *existing = item;
        } else {
            self.items.push(item);
        }
    }

    /// Removes a slot by its unique key, returning `true` if one existed.
    pub fn dismiss(&mut self, key: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|item| item.key != key);
        self.items.len() != before
    }

    /// Purges expired transient slots at `now_ms`. Returns `true` if anything expired.
    pub fn prune_expired(&mut self, now_ms: u64) -> bool {
        let before = self.items.len();
        self.items
            .retain(|item| item.expires_at_ms.is_none_or(|exp| now_ms < exp));
        self.items.len() != before
    }

    /// Returns the highest-priority active slot (breaking ties by most recent `updated_at_ms`).
    #[must_use]
    pub fn active_slot(&self) -> Option<&SlotItem> {
        self.items
            .iter()
            .max_by_key(|item| (item.kind, item.updated_at_ms))
    }

    /// Returns a queued slot matching `key`, if present.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&SlotItem> {
        self.items.iter().find(|item| item.key == key)
    }

    /// Returns a mutable reference to a queued slot matching `key`, if present.
    #[must_use]
    pub fn get_mut(&mut self, key: &str) -> Option<&mut SlotItem> {
        self.items.iter_mut().find(|item| item.key == key)
    }

    /// Returns the earliest `expires_at_ms` deadline across all queued slots.
    #[must_use]
    pub fn next_expiry_ms(&self) -> Option<u64> {
        self.items
            .iter()
            .filter_map(|item| item.expires_at_ms)
            .min()
    }

    /// Returns count of queued slots.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_hud_preempts_media_and_restores_on_expiry() {
        let mut queue = PrioritySlotQueue::new();
        queue.upsert(SlotItem {
            key: "media:default".to_owned(),
            kind: SlotKind::MediaLive,
            payload: SlotPayload::Media(MediaSnapshot {
                title: "Midnight City".to_owned(),
                artist: "M83".to_owned(),
                is_playing: true,
                ..MediaSnapshot::default()
            }),
            updated_at_ms: 100,
            expires_at_ms: None,
        });
        assert_eq!(
            queue.active_slot().map(|s| s.kind),
            Some(SlotKind::MediaLive)
        );

        queue.upsert(SlotItem {
            key: "hud:volume".to_owned(),
            kind: SlotKind::TransientHud,
            payload: SlotPayload::Hud {
                metric: "volume".to_owned(),
                percent: 68,
            },
            updated_at_ms: 200,
            expires_at_ms: Some(2000),
        });
        assert_eq!(
            queue.active_slot().map(|s| s.kind),
            Some(SlotKind::TransientHud)
        );

        let pruned = queue.prune_expired(2000);
        assert!(pruned);
        assert_eq!(
            queue.active_slot().map(|s| s.kind),
            Some(SlotKind::MediaLive)
        );
    }

    #[test]
    fn upsert_deduplicates_same_key() {
        let mut queue = PrioritySlotQueue::new();
        for pct in [20_u8, 40, 60] {
            queue.upsert(SlotItem {
                key: "hud:volume".to_owned(),
                kind: SlotKind::TransientHud,
                payload: SlotPayload::Hud {
                    metric: "volume".to_owned(),
                    percent: pct,
                },
                updated_at_ms: u64::from(pct),
                expires_at_ms: Some(5000),
            });
        }
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn next_expiry_ms_tracks_earliest_deadline_and_clears_after_prune() {
        let mut queue = PrioritySlotQueue::new();
        assert_eq!(queue.next_expiry_ms(), None);

        queue.upsert(SlotItem {
            key: "media:active".to_owned(),
            kind: SlotKind::MediaLive,
            payload: SlotPayload::Media(MediaSnapshot::default()),
            updated_at_ms: 100,
            expires_at_ms: None,
        });
        assert_eq!(queue.next_expiry_ms(), None);

        queue.upsert(SlotItem {
            key: "hud:volume".to_owned(),
            kind: SlotKind::TransientHud,
            payload: SlotPayload::Hud {
                metric: "volume".to_owned(),
                percent: 40,
            },
            updated_at_ms: 200,
            expires_at_ms: Some(2000),
        });
        queue.upsert(SlotItem {
            key: "notif:1".to_owned(),
            kind: SlotKind::SmartNotification,
            payload: SlotPayload::Notification {
                app_name: "Mail".to_owned(),
                title: "Hi".to_owned(),
                body: "Body".to_owned(),
                redacted: false,
            },
            updated_at_ms: 210,
            expires_at_ms: Some(1500),
        });
        assert_eq!(queue.next_expiry_ms(), Some(1500));

        assert!(queue.prune_expired(1500));
        assert_eq!(queue.next_expiry_ms(), Some(2000));

        assert!(queue.prune_expired(2000));
        assert_eq!(queue.next_expiry_ms(), None);
    }
}
