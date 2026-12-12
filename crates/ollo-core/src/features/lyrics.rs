use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::{MediaSnapshot, OlloError};

/// Public LRCLIB exact-match lookup endpoint.
pub const LRCLIB_API_GET_URL: &str = "https://lrclib.net/api/get";

/// Hard upper bound (256 KiB) for LRCLIB HTTP response bodies (CWE-400 guard).
pub const LRCLIB_MAX_RESPONSE_BYTES: usize = 256 * 1024;

/// Recommended network connect/read timeout for platform LRCLIB workers (5 seconds).
pub const LRCLIB_TIMEOUT_MS: u32 = 5_000;

/// Default bounded capacity for the in-memory `LrcCache`.
pub const DEFAULT_LRC_CACHE_CAPACITY: usize = 64;

/// Normalized lookup parameters for querying LRCLIB without platform network coupling.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LrcQuery {
    pub track_name: String,
    pub artist_name: String,
    pub album_name: Option<String>,
    pub duration_secs: Option<u32>,
}

impl LrcQuery {
    /// Extracts a normalized query from a `MediaSnapshot`, returning `None` if title is blank.
    #[must_use]
    pub fn from_media(media: &MediaSnapshot) -> Option<Self> {
        let track_name = media.title.trim();
        if track_name.is_empty() {
            return None;
        }
        let artist_name = media.artist.trim().to_owned();
        let album_name = {
            let trimmed = media.album.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        };
        let duration_secs = (media.duration_ms > 0)
            .then(|| u32::try_from(media.duration_ms / 1000).unwrap_or(u32::MAX));
        Some(Self {
            track_name: track_name.to_owned(),
            artist_name,
            album_name,
            duration_secs,
        })
    }

    /// Produces a stable case-insensitive cache key for deduplicating requests across progress ticks.
    #[must_use]
    pub fn cache_key(&self) -> String {
        let artist = self.artist_name.trim().to_ascii_lowercase();
        let track = self.track_name.trim().to_ascii_lowercase();
        match self.duration_secs {
            Some(secs) => format!("{artist}|{track}|{secs}"),
            None => format!("{artist}|{track}|"),
        }
    }

    /// Builds a percent-encoded `https://lrclib.net/api/get?...` URL, or `None` if track is blank.
    #[must_use]
    pub fn build_lrclib_url(&self) -> Option<String> {
        let track = self.track_name.trim();
        if track.is_empty() {
            return None;
        }
        let mut url = String::from(LRCLIB_API_GET_URL);
        url.push_str("?track_name=");
        url.push_str(&percent_encode_query_component(track));

        let artist = self.artist_name.trim();
        if !artist.is_empty() {
            url.push_str("&artist_name=");
            url.push_str(&percent_encode_query_component(artist));
        }
        if let Some(album) = self
            .album_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            url.push_str("&album_name=");
            url.push_str(&percent_encode_query_component(album));
        }
        if let Some(secs) = self.duration_secs.filter(|&s| s > 0) {
            url.push_str("&duration=");
            url.push_str(&secs.to_string());
        }
        Some(url)
    }
}

/// Percent-encodes a query parameter component per RFC 3986 unreserved characters.
#[must_use]
pub fn percent_encode_query_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push('%');
            out.push(char::from(HEX[usize::from(byte >> 4)]));
            out.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
    out
}

/// Parsed LRCLIB response containing timestamped lyrics or a plain-text fallback line.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LyricsDocument {
    pub synced: Option<LrcTrack>,
    pub plain_first_line: Option<String>,
    pub instrumental: bool,
}

#[derive(Debug, Deserialize)]
struct LrclibResponseDto {
    #[serde(default)]
    instrumental: bool,
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
    #[serde(rename = "plainLyrics")]
    plain_lyrics: Option<String>,
}

impl LyricsDocument {
    /// Parses a bounded LRCLIB JSON response body into a `LyricsDocument`.
    pub fn parse_lrclib_json(bytes: &[u8]) -> Result<Self, OlloError> {
        if bytes.len() > LRCLIB_MAX_RESPONSE_BYTES {
            return Err(OlloError::LyricsPayloadTooLarge {
                size: bytes.len(),
                max: LRCLIB_MAX_RESPONSE_BYTES,
            });
        }
        let dto: LrclibResponseDto =
            serde_json::from_slice(bytes).map_err(|err| OlloError::LyricsParse(err.to_string()))?;
        if dto.instrumental {
            return Ok(Self {
                synced: None,
                plain_first_line: None,
                instrumental: true,
            });
        }
        let synced = dto
            .synced_lyrics
            .as_deref()
            .map(LrcTrack::parse_lrc)
            .filter(|track| !track.lines.is_empty());
        let plain_first_line = dto.plain_lyrics.as_deref().and_then(|raw| {
            raw.lines()
                .map(str::trim)
                .find(|line| !line.is_empty())
                .map(str::to_owned)
        });
        Ok(Self {
            synced,
            plain_first_line,
            instrumental: false,
        })
    }

    /// Resolves the active lyric line for `position_ms`, falling back to `plain_first_line`.
    #[must_use]
    pub fn active_line(&self, position_ms: u64, latency_comp_ms: i32) -> Option<&str> {
        if self.instrumental {
            return None;
        }
        if let Some(synced) = &self.synced {
            return synced
                .active_line_at(position_ms, latency_comp_ms)
                .map(|line| line.text.as_str());
        }
        self.plain_first_line.as_deref()
    }
}

/// Bounded in-memory LRU cache storing both positive and negative (`None`) LRCLIB lookups.
#[derive(Debug, Clone)]
pub struct LrcCache {
    capacity: usize,
    entries: VecDeque<(String, Option<LyricsDocument>)>,
}

impl Default for LrcCache {
    fn default() -> Self {
        Self::new()
    }
}

impl LrcCache {
    #[must_use]
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_LRC_CACHE_CAPACITY)
    }

    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let cap = capacity.max(1);
        Self {
            capacity: cap,
            entries: VecDeque::with_capacity(cap),
        }
    }

    /// Looks up a cached entry by key, promoting hits to most-recently-used.
    #[must_use]
    pub fn get(&mut self, key: &str) -> Option<&Option<LyricsDocument>> {
        let pos = self.entries.iter().position(|(k, _)| k == key)?;
        if let Some(entry) = self.entries.remove(pos) {
            self.entries.push_back(entry);
        }
        self.entries.back().map(|(_, value)| value)
    }

    /// Looks up a cached entry without mutating LRU order.
    #[must_use]
    pub fn peek(&self, key: &str) -> Option<&Option<LyricsDocument>> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Inserts or updates a cache entry, evicting the least-recently-used item when full.
    pub fn insert(&mut self, key: String, doc: Option<LyricsDocument>) {
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == &key) {
            self.entries.remove(pos);
        } else if self.entries.len() >= self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back((key, doc));
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// A single timestamped lyric cue parsed from standard `.lrc` text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LrcLine {
    pub timestamp_ms: u64,
    pub text: String,
}

/// Ordered collection of LRC cues returned from LRCLIB or embedded metadata.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LrcTrack {
    pub lines: Vec<LrcLine>,
}

impl LrcTrack {
    /// Parses `[mm:ss.xx]` / `[mm:ss.xxx]` (including repeated leading tags) without panicking.
    #[must_use]
    pub fn parse_lrc(raw: &str) -> Self {
        let mut lines = Vec::new();
        for raw_line in raw.lines() {
            let mut rest = raw_line.trim();
            let mut timestamps = Vec::new();
            while rest.starts_with('[') {
                let Some(close_idx) = rest.find(']') else {
                    break;
                };
                let tag = &rest[1..close_idx];
                if let Some(timestamp_ms) = parse_timestamp_ms(tag) {
                    timestamps.push(timestamp_ms);
                }
                rest = rest[close_idx + 1..].trim_start();
            }
            let text = rest.trim();
            if text.is_empty() || timestamps.is_empty() {
                continue;
            }
            for timestamp_ms in timestamps {
                lines.push(LrcLine {
                    timestamp_ms,
                    text: text.to_owned(),
                });
            }
        }
        lines.sort_by_key(|item| item.timestamp_ms);
        Self { lines }
    }

    /// Returns the active lyric line using latency compensation (`position_ms + latency_comp_ms`).
    #[must_use]
    pub fn active_line_at(&self, position_ms: u64, latency_comp_ms: i32) -> Option<&LrcLine> {
        let effective_ms = if latency_comp_ms >= 0 {
            position_ms.saturating_add(latency_comp_ms as u64)
        } else {
            position_ms.saturating_sub(latency_comp_ms.unsigned_abs() as u64)
        };
        let idx = self
            .lines
            .partition_point(|line| line.timestamp_ms <= effective_ms);
        idx.checked_sub(1).and_then(|i| self.lines.get(i))
    }
}

fn parse_timestamp_ms(tag: &str) -> Option<u64> {
    let (mins_str, rest) = tag.split_once(':')?;
    let mins: u64 = mins_str.trim().parse().ok()?;
    let (secs_str, frac_ms) = if let Some((s, f)) = rest.split_once('.') {
        let frac = parse_fraction_ms(f.trim())?;
        (s.trim(), frac)
    } else {
        (rest.trim(), 0)
    };
    let secs: u64 = secs_str.parse().ok()?;
    if secs >= 60 {
        return None;
    }
    Some(
        mins.saturating_mul(60_000)
            .saturating_add(secs.saturating_mul(1000))
            .saturating_add(frac_ms),
    )
}

fn parse_fraction_ms(raw: &str) -> Option<u64> {
    if raw.is_empty() || raw.len() > 3 {
        return None;
    }
    let val: u64 = raw.parse().ok()?;
    Some(match raw.len() {
        1 => val * 100,
        2 => val * 10,
        _ => val,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_and_resolves_compensated_line() {
        let raw = "\
[ar:Artist]
[00:12.50]First line
[00:18.000]Second line
[00:25.2]Third line";
        let track = LrcTrack::parse_lrc(raw);
        assert_eq!(track.lines.len(), 3);
        assert_eq!(
            track.active_line_at(12_300, 250).map(|l| l.text.as_str()),
            Some("First line")
        );
        assert_eq!(
            track.active_line_at(18_100, 0).map(|l| l.text.as_str()),
            Some("Second line")
        );
    }

    #[test]
    fn builds_encoded_lrclib_url_and_rejects_blank_track() {
        let query = LrcQuery {
            track_name: "Midnight City & Lights".to_owned(),
            artist_name: "M83 / Café".to_owned(),
            album_name: Some("Hurry Up, We're Dreaming".to_owned()),
            duration_secs: Some(243),
        };
        let url = query.build_lrclib_url().expect("valid url");
        assert!(url.starts_with("https://lrclib.net/api/get?"));
        assert!(url.contains("track_name=Midnight%20City%20%26%20Lights"));
        assert!(url.contains("artist_name=M83%20%2F%20Caf%C3%A9"));
        assert!(url.contains("album_name=Hurry%20Up%2C%20We%27re%20Dreaming"));
        assert!(url.contains("duration=243"));

        let blank = LrcQuery {
            track_name: "   ".to_owned(),
            artist_name: "M83".to_owned(),
            album_name: None,
            duration_secs: None,
        };
        assert_eq!(blank.build_lrclib_url(), None);
    }

    #[test]
    fn parses_lrclib_json_synced_plain_instrumental_and_enforces_size_limit() {
        let synced_json = br#"{
            "instrumental": false,
            "syncedLyrics": "[00:05.00][00:15.00]Waiting in a car\n[00:10.50]Waiting for a ride",
            "plainLyrics": "Fallback plain line\nSecond line"
        }"#;
        let doc = LyricsDocument::parse_lrclib_json(synced_json).expect("synced parse");
        assert_eq!(doc.active_line(5_100, 0), Some("Waiting in a car"));
        assert_eq!(doc.active_line(10_600, 0), Some("Waiting for a ride"));
        assert_eq!(doc.active_line(15_200, 0), Some("Waiting in a car"));

        let plain_json = br#"{
            "instrumental": false,
            "syncedLyrics": null,
            "plainLyrics": "\n  First plain line \nSecond line"
        }"#;
        let plain = LyricsDocument::parse_lrclib_json(plain_json).expect("plain parse");
        assert_eq!(plain.active_line(0, 0), Some("First plain line"));

        let instrumental_json = br#"{
            "instrumental": true,
            "syncedLyrics": "[00:01.00]Ignored",
            "plainLyrics": "Ignored"
        }"#;
        let inst = LyricsDocument::parse_lrclib_json(instrumental_json).expect("instrumental");
        assert_eq!(inst.active_line(5_000, 0), None);

        let oversized = vec![b' '; LRCLIB_MAX_RESPONSE_BYTES + 1];
        assert!(LyricsDocument::parse_lrclib_json(&oversized).is_err());
    }

    #[test]
    fn lrc_cache_evicts_lru_and_caches_negative_lookups() {
        let mut cache = LrcCache::with_capacity(2);
        let doc_a = LyricsDocument {
            plain_first_line: Some("Line A".to_owned()),
            ..LyricsDocument::default()
        };
        cache.insert("k1".to_owned(), Some(doc_a.clone()));
        cache.insert("k2".to_owned(), None);
        assert_eq!(cache.len(), 2);

        // Touch k1 so k2 becomes least recently used.
        assert_eq!(cache.get("k1"), Some(&Some(doc_a.clone())));
        cache.insert("k3".to_owned(), None);

        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("k2"), None);
        assert_eq!(cache.get("k1"), Some(&Some(doc_a)));
        assert_eq!(cache.get("k3"), Some(&None));
    }
}
