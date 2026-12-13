use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::OlloError;

/// Maximum number of files staged concurrently on Ollo's temporary File Shelf.
pub const MAX_SHELF_ITEMS: usize = 24;

/// Maximum individual file size accepted into the shelf sandbox (100 MiB).
pub const MAX_SHELF_FILE_BYTES: u64 = 100 * 1024 * 1024;

const MAX_FILENAME_CHARS: usize = 200;

const RESERVED_WINDOWS_NAMES: [&str; 26] = [
    "CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$", "COM0", "COM1", "COM2", "COM3", "COM4",
    "COM5", "COM6", "COM7", "COM8", "COM9", "LPT0", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6",
    "LPT7", "LPT8", "LPT9",
];

/// Metadata record for an item staged on Ollo's temporary File Shelf.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfEntry {
    pub id: String,
    pub display_name: String,
    pub safe_rel_path: String,
    pub size_bytes: u64,
    pub mime_hint: String,
}

/// Manages staged File Shelf entries with strict CWE-22 path containment checks.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShelfStore {
    entries: Vec<ShelfEntry>,
}

impl ShelfStore {
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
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
    pub fn entries(&self) -> &[ShelfEntry] {
        &self.entries
    }

    #[must_use]
    pub fn get(&self, id: &str) -> Option<&ShelfEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Validates a user-provided filename/relative segment and adds an entry.
    pub fn stage_entry(
        &mut self,
        id: String,
        raw_name: &str,
        size_bytes: u64,
        mime_hint: String,
    ) -> Result<&ShelfEntry, OlloError> {
        let safe_name = sanitize_shelf_filename(raw_name)?;
        self.insert_entry(ShelfEntry {
            id,
            display_name: safe_name.clone(),
            safe_rel_path: safe_name,
            size_bytes,
            mime_hint,
        })
    }

    /// Validates and inserts or updates a pre-staged `ShelfEntry`, enforcing capacity and size limits.
    pub fn insert_entry(&mut self, entry: ShelfEntry) -> Result<&ShelfEntry, OlloError> {
        if entry.size_bytes > MAX_SHELF_FILE_BYTES {
            return Err(OlloError::ShelfFileTooLarge {
                size: entry.size_bytes,
                max: MAX_SHELF_FILE_BYTES,
            });
        }
        let display_name = sanitize_shelf_filename(&entry.display_name)?;
        let safe_rel_path = sanitize_shelf_filename(&entry.safe_rel_path)?;
        let sanitized = ShelfEntry {
            id: entry.id,
            display_name,
            safe_rel_path,
            size_bytes: entry.size_bytes,
            mime_hint: entry.mime_hint,
        };

        if let Some(pos) = self.entries.iter().position(|e| e.id == sanitized.id) {
            self.entries[pos] = sanitized;
            return Ok(&self.entries[pos]);
        }
        if self.entries.len() >= MAX_SHELF_ITEMS {
            return Err(OlloError::ShelfFull {
                max: MAX_SHELF_ITEMS,
            });
        }
        self.entries.push(sanitized);
        let last = self.entries.len().saturating_sub(1);
        Ok(&self.entries[last])
    }

    /// Removes a staged entry by ID.
    pub fn remove(&mut self, id: &str) -> Result<ShelfEntry, OlloError> {
        let Some(idx) = self.entries.iter().position(|e| e.id == id) else {
            return Err(OlloError::ShelfItemNotFound(id.to_owned()));
        };
        Ok(self.entries.remove(idx))
    }

    /// Removes and returns all staged entries.
    pub fn clear(&mut self) -> Vec<ShelfEntry> {
        std::mem::take(&mut self.entries)
    }

    /// Resolves a staged entry strictly inside `sandbox_root`, blocking traversal escapes.
    pub fn resolve_inside_sandbox(
        sandbox_root: &Path,
        rel_path: &str,
    ) -> Result<PathBuf, OlloError> {
        let clean = sanitize_shelf_filename(rel_path)?;
        let candidate = sandbox_root.join(clean);
        for component in candidate.components() {
            if matches!(component, Component::ParentDir) {
                return Err(OlloError::UnsafeShelfPath(rel_path.to_owned()));
            }
        }
        if !candidate.starts_with(sandbox_root) {
            return Err(OlloError::UnsafeShelfPath(rel_path.to_owned()));
        }
        Ok(candidate)
    }

    /// Verifies that an existing filesystem path is not a symlink and canonicalizes strictly inside `sandbox_root`.
    pub fn verify_canonical_inside_sandbox(
        sandbox_root: &Path,
        candidate: &Path,
    ) -> Result<PathBuf, OlloError> {
        let root_meta = std::fs::symlink_metadata(sandbox_root)
            .map_err(|_| OlloError::UnsafeShelfPath(sandbox_root.display().to_string()))?;
        if root_meta.file_type().is_symlink() {
            return Err(OlloError::UnsafeShelfPath(
                sandbox_root.display().to_string(),
            ));
        }
        let meta = std::fs::symlink_metadata(candidate)
            .map_err(|_| OlloError::UnsafeShelfPath(candidate.display().to_string()))?;
        if meta.file_type().is_symlink() {
            return Err(OlloError::UnsafeShelfPath(candidate.display().to_string()));
        }
        let canonical_root = std::fs::canonicalize(sandbox_root)
            .map_err(|_| OlloError::UnsafeShelfPath(sandbox_root.display().to_string()))?;
        let canonical_target = std::fs::canonicalize(candidate)
            .map_err(|_| OlloError::UnsafeShelfPath(candidate.display().to_string()))?;
        if !canonical_target.starts_with(&canonical_root) || canonical_target == canonical_root {
            return Err(OlloError::UnsafeShelfPath(candidate.display().to_string()));
        }
        Ok(canonical_target)
    }

    /// Combines relative filename sanitization with canonical symlink-safe boundary verification.
    pub fn resolve_existing_inside_sandbox(
        sandbox_root: &Path,
        rel_path: &str,
    ) -> Result<PathBuf, OlloError> {
        let candidate = Self::resolve_inside_sandbox(sandbox_root, rel_path)?;
        Self::verify_canonical_inside_sandbox(sandbox_root, &candidate)
    }
}

/// Sanitizes a single filename, rejecting path separators, traversal, Windows reserved names, or control chars.
pub fn sanitize_shelf_filename(raw: &str) -> Result<String, OlloError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.ends_with('.')
        || trimmed.chars().count() > MAX_FILENAME_CHARS
        || trimmed
            .bytes()
            .any(|b| b < 0x20 || b == 0x7F || matches!(b, b'<' | b'>' | b'"' | b'|' | b'?' | b'*'))
    {
        return Err(OlloError::UnsafeShelfPath(raw.to_owned()));
    }
    let stem = trimmed
        .split('.')
        .next()
        .unwrap_or(trimmed)
        .trim_end()
        .to_ascii_uppercase();
    let is_superscript_device = (stem.starts_with("COM") || stem.starts_with("LPT"))
        && stem
            .get(3..)
            .is_some_and(|suffix| matches!(suffix, "¹" | "²" | "³"));
    if RESERVED_WINDOWS_NAMES.contains(&stem.as_str()) || is_superscript_device {
        return Err(OlloError::UnsafeShelfPath(raw.to_owned()));
    }
    Ok(trimmed.to_owned())
}

/// Formats a byte size into a compact human-readable string (`B`, `KB`, `MB`, `GB`).
#[must_use]
pub fn format_bytes_compact(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;

    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / KB)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / MB)
    } else {
        format!("{:.1} GB", bytes as f64 / GB)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_and_separators() {
        let mut store = ShelfStore::new();
        assert!(
            store
                .stage_entry("1".into(), "../secret.txt", 10, "text/plain".into())
                .is_err()
        );
        assert!(
            store
                .stage_entry("2".into(), "C:\\Windows\\win.ini", 10, "text/plain".into())
                .is_err()
        );
        assert!(
            store
                .stage_entry("3".into(), "notes.md", 128, "text/markdown".into())
                .is_ok()
        );

        let root = Path::new("/tmp/ollo-shelf");
        assert!(ShelfStore::resolve_inside_sandbox(root, "notes.md").is_ok());
        assert!(ShelfStore::resolve_inside_sandbox(root, "../etc/passwd").is_err());

        for reserved in ["CON .txt", "conin$.log", "COM0.txt", "LPT¹.dat", "nul.bin"] {
            assert!(
                sanitize_shelf_filename(reserved).is_err(),
                "expected reserved device filename to be rejected: {reserved}"
            );
        }
    }
}
