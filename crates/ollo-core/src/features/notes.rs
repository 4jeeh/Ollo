use serde::{Deserialize, Serialize};

/// Maximum UTF-8 byte length stored for quick scratch notes (16 KiB).
pub const MAX_NOTES_BYTES: usize = 16 * 1024;

/// Quick scratch notes store with safe UTF-8 normalization and bounding.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotesStore {
    text: String,
}

impl NotesStore {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    /// Replaces the note contents with normalized, bounded text. Returns `true` if changed.
    pub fn set_text(&mut self, raw: &str) -> bool {
        let normalized = normalize_notes_text(raw);
        if self.text == normalized {
            return false;
        }
        self.text = normalized;
        true
    }

    /// Returns the first non-empty trimmed line for compact UI previews.
    #[must_use]
    pub fn summary_line(&self) -> Option<&str> {
        self.text
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
    }
}

/// Normalizes line endings, strips control characters (preserving `\n` and `\t`), and bounds UTF-8 bytes.
#[must_use]
pub fn normalize_notes_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_NOTES_BYTES));
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        let normalized = match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    let _ = chars.next();
                }
                '\n'
            }
            '\n' | '\t' => ch,
            c if c.is_control() => continue,
            c => c,
        };
        if out.len() + normalized.len_utf8() > MAX_NOTES_BYTES {
            break;
        }
        out.push(normalized);
    }
    out
}
