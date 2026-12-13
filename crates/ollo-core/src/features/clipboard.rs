use serde::{Deserialize, Serialize};

/// Maximum entries retained in the compact Clipboard History ring.
pub const MAX_CLIPBOARD_ITEMS: usize = 12;

/// Maximum UTF-8 bytes stored per non-redacted clipboard entry (4 KiB).
pub const MAX_CLIPBOARD_ENTRY_BYTES: usize = 4 * 1024;

const MAX_PREVIEW_CHARS: usize = 80;

/// Single clipboard history record. Raw text is never stored when `redacted == true` (CWE-200).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: u64,
    pub preview: String,
    pub text: Option<String>,
    pub redacted: bool,
    pub captured_at_ms: u64,
}

/// Bounded MRU clipboard history with deduplication and sensitive/OTP redaction.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClipboardHistory {
    entries: Vec<ClipboardEntry>,
    next_id: u64,
}

impl ClipboardHistory {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_id: 1,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn entries(&self) -> &[ClipboardEntry] {
        &self.entries
    }

    #[must_use]
    pub fn get(&self, id: u64) -> Option<&ClipboardEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Captures clipboard text, redacting without storing raw bytes when sensitive or `privacy_redaction` is on.
    pub fn push(
        &mut self,
        raw_text: &str,
        os_sensitive: bool,
        privacy_redaction: bool,
        now_ms: u64,
    ) -> Option<&ClipboardEntry> {
        let trimmed = raw_text.trim();
        if trimmed.is_empty() {
            return None;
        }

        let should_redact =
            os_sensitive || privacy_redaction || is_sensitive_clipboard_text(trimmed);
        if should_redact {
            if let Some(first) = self.entries.first_mut()
                && first.redacted
            {
                first.captured_at_ms = now_ms;
                return self.entries.first();
            }
            let id = self.alloc_id();
            self.entries.insert(
                0,
                ClipboardEntry {
                    id,
                    preview: String::new(),
                    text: None,
                    redacted: true,
                    captured_at_ms: now_ms,
                },
            );
            self.entries.truncate(MAX_CLIPBOARD_ITEMS);
            return self.entries.first();
        }

        let bounded = truncate_utf8_bytes(raw_text, MAX_CLIPBOARD_ENTRY_BYTES);
        let preview = build_preview(&bounded);
        if preview.is_empty() {
            return None;
        }

        if let Some(existing_idx) = self
            .entries
            .iter()
            .position(|entry| !entry.redacted && entry.text.as_deref() == Some(bounded.as_str()))
        {
            let mut existing = self.entries.remove(existing_idx);
            existing.captured_at_ms = now_ms;
            self.entries.insert(0, existing);
            return self.entries.first();
        }

        let id = self.alloc_id();
        self.entries.insert(
            0,
            ClipboardEntry {
                id,
                preview,
                text: Some(bounded),
                redacted: false,
                captured_at_ms: now_ms,
            },
        );
        self.entries.truncate(MAX_CLIPBOARD_ITEMS);
        self.entries.first()
    }

    fn alloc_id(&mut self) -> u64 {
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }
}

/// Heuristic detector for OTP codes, API tokens, JWTs, PEM keys, and credential assignments.
#[must_use]
pub fn is_sensitive_clipboard_text(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }

    // 1. Standalone 4..=8 digit OTP (allowing a single space or hyphen separator, e.g. "123 456").
    let mut digits = 0_usize;
    let mut separators = 0_usize;
    let mut only_otp_chars = true;
    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            digits += 1;
        } else if matches!(ch, ' ' | '-') {
            separators += 1;
        } else {
            only_otp_chars = false;
            break;
        }
    }
    if only_otp_chars && (4..=8).contains(&digits) && separators <= 1 {
        return true;
    }

    // 2. Known high-entropy secret/token prefixes & PEM blocks.
    const SECRET_PREFIXES: [&str; 12] = [
        "ghp_",
        "gho_",
        "github_pat_",
        "sk-",
        "sk_live_",
        "pk_live_",
        "AKIA",
        "AIza",
        "xoxb-",
        "xoxp-",
        "Bearer ",
        "-----BEGIN ",
    ];
    if SECRET_PREFIXES
        .iter()
        .any(|prefix| trimmed.starts_with(prefix) || trimmed.contains(prefix))
    {
        return true;
    }

    // 3. JWT structure (`eyJ... . ... . ...`).
    if trimmed.starts_with("eyJ") && trimmed.split('.').count() == 3 && !trimmed.contains(' ') {
        return true;
    }

    // 4. Keyword + digit OTP sentences or credential assignments.
    let lower = trimmed.to_ascii_lowercase();
    const OTP_KEYWORDS: [&str; 6] = [
        "otp",
        "verification code",
        "kode verifikasi",
        "passcode",
        "one-time",
        "2fa",
    ];
    if OTP_KEYWORDS.iter().any(|kw| lower.contains(kw)) && has_digit_run(&lower, 4) {
        return true;
    }

    const CREDENTIAL_PATTERNS: [&str; 7] = [
        "password=",
        "passwd=",
        "secret=",
        "api_key=",
        "apikey=",
        "token=",
        "private_key=",
    ];
    CREDENTIAL_PATTERNS.iter().any(|pat| lower.contains(pat))
}

fn has_digit_run(text: &str, min_len: usize) -> bool {
    let mut run = 0_usize;
    for b in text.bytes() {
        if b.is_ascii_digit() {
            run += 1;
            if run >= min_len {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn truncate_utf8_bytes(raw: &str, max_bytes: usize) -> String {
    let mut out = String::with_capacity(raw.len().min(max_bytes));
    for ch in raw.chars() {
        if ch.is_control() && !matches!(ch, '\n' | '\r' | '\t') {
            continue;
        }
        if out.len() + ch.len_utf8() > max_bytes {
            break;
        }
        out.push(ch);
    }
    out
}

fn build_preview(text: &str) -> String {
    let mut preview = String::new();
    let mut char_count = 0_usize;
    let mut prev_space = true;
    for ch in text.chars() {
        let mapped = if ch.is_whitespace() { ' ' } else { ch };
        if mapped == ' ' {
            if prev_space {
                continue;
            }
            prev_space = true;
        } else {
            prev_space = false;
        }
        if char_count >= MAX_PREVIEW_CHARS {
            preview.push('…');
            break;
        }
        preview.push(mapped);
        char_count += 1;
    }
    preview.trim_end().to_owned()
}
