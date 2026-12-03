use serde::{Deserialize, Serialize};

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
    /// Parses `[mm:ss.xx]` / `[mm:ss.xxx]` timestamps without panicking on malformed lines.
    #[must_use]
    pub fn parse_lrc(raw: &str) -> Self {
        let mut lines = Vec::new();
        for raw_line in raw.lines() {
            let line = raw_line.trim();
            if !line.starts_with('[') {
                continue;
            }
            let Some(close_idx) = line.find(']') else {
                continue;
            };
            let tag = &line[1..close_idx];
            let text = line[close_idx + 1..].trim();
            if text.is_empty() {
                continue;
            }
            if let Some(timestamp_ms) = parse_timestamp_ms(tag) {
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
}
