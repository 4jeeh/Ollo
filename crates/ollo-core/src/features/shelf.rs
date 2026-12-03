use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::OlloError;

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

    /// Validates a user-provided filename/relative segment and adds an entry.
    pub fn stage_entry(
        &mut self,
        id: String,
        raw_name: &str,
        size_bytes: u64,
        mime_hint: String,
    ) -> Result<&ShelfEntry, OlloError> {
        let safe_name = sanitize_shelf_filename(raw_name)?;
        if let Some(pos) = self.entries.iter().position(|e| e.id == id) {
            self.entries[pos] = ShelfEntry {
                id,
                display_name: safe_name.clone(),
                safe_rel_path: safe_name,
                size_bytes,
                mime_hint,
            };
            return Ok(&self.entries[pos]);
        }
        self.entries.push(ShelfEntry {
            id,
            display_name: safe_name.clone(),
            safe_rel_path: safe_name,
            size_bytes,
            mime_hint,
        });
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
}

/// Sanitizes a single filename, rejecting path separators, traversal, or control chars.
pub fn sanitize_shelf_filename(raw: &str) -> Result<String, OlloError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.bytes().any(|b| b < 0x20 || b == 0x7F)
    {
        return Err(OlloError::UnsafeShelfPath(raw.to_owned()));
    }
    Ok(trimmed.to_owned())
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
    }
}
