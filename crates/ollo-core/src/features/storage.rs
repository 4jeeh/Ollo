use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::OlloError;
use crate::config::OlloConfig;
use crate::features::notes::{MAX_NOTES_BYTES, NotesStore};
use crate::features::shelf::{
    MAX_SHELF_FILE_BYTES, ShelfEntry, ShelfStore, sanitize_shelf_filename,
};

const MAX_CONFIG_FILE_BYTES: usize = 64 * 1024;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Atomically writes `bytes` to `path` via sibling `.tmp` -> flush/sync -> rename.
pub fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> Result<(), OlloError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = unique_sibling_temp_path(path)?;
    let write_res = (|| -> Result<(), OlloError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err.into());
    }
    Ok(())
}

/// Atomically serializes and saves `OlloConfig` as pretty JSON.
pub fn save_config_atomic(path: &Path, config: &OlloConfig) -> Result<(), OlloError> {
    let json = config.to_json_pretty()?;
    write_bytes_atomic(path, json.as_bytes())
}

/// Loads `OlloConfig` from `path`, returning `OlloConfig::default()` if the file does not exist.
pub fn load_config_or_default(path: &Path) -> Result<OlloConfig, OlloError> {
    let Some(bytes) = read_bounded_optional(path, MAX_CONFIG_FILE_BYTES)? else {
        return Ok(OlloConfig::default());
    };
    let text = String::from_utf8(bytes)
        .map_err(|err| OlloError::Io(std::io::Error::new(ErrorKind::InvalidData, err)))?;
    OlloConfig::from_json(&text)
}

/// Atomically saves `NotesStore` contents to `path`.
pub fn save_notes_atomic(path: &Path, notes: &NotesStore) -> Result<(), OlloError> {
    write_bytes_atomic(path, notes.text().as_bytes())
}

/// Loads `NotesStore` from `path`, returning an empty store if the file does not exist.
pub fn load_notes_or_empty(path: &Path) -> Result<NotesStore, OlloError> {
    let Some(bytes) = read_bounded_optional(path, MAX_NOTES_BYTES.saturating_mul(2))? else {
        return Ok(NotesStore::default());
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut store = NotesStore::new();
    let _ = store.set_text(&text);
    Ok(store)
}

/// Copies a regular user file into `sandbox_root` without modifying or moving `source`.
/// Enforces CWE-22 filename sanitization, bounded size copy, and canonical containment checks.
pub fn copy_into_shelf_sandbox(
    sandbox_root: &Path,
    source: &Path,
    id: &str,
    mime_hint: String,
) -> Result<ShelfEntry, OlloError> {
    fs::create_dir_all(sandbox_root)?;

    let src_meta = fs::metadata(source)?;
    if !src_meta.is_file() {
        return Err(OlloError::UnsafeShelfPath(source.display().to_string()));
    }
    if src_meta.len() > MAX_SHELF_FILE_BYTES {
        return Err(OlloError::ShelfFileTooLarge {
            size: src_meta.len(),
            max: MAX_SHELF_FILE_BYTES,
        });
    }

    let raw_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| OlloError::UnsafeShelfPath(source.display().to_string()))?;
    let display_name = sanitize_shelf_filename(raw_name)?;
    let safe_id = sanitize_id_prefix(id);
    let safe_rel_path = sanitize_shelf_filename(&format!("{safe_id}_{display_name}"))?;
    let dest = ShelfStore::resolve_inside_sandbox(sandbox_root, &safe_rel_path)?;

    if let Ok(existing_meta) = fs::symlink_metadata(&dest)
        && existing_meta.file_type().is_symlink()
    {
        return Err(OlloError::UnsafeShelfPath(dest.display().to_string()));
    }

    let tmp_path = unique_sibling_temp_path(&dest)?;
    let copy_res = (|| -> Result<u64, OlloError> {
        let src_file = fs::File::open(source)?;
        let mut bounded_reader = src_file.take(MAX_SHELF_FILE_BYTES.saturating_add(1));
        let mut dst_file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        let copied = std::io::copy(&mut bounded_reader, &mut dst_file)?;
        if copied > MAX_SHELF_FILE_BYTES {
            return Err(OlloError::ShelfFileTooLarge {
                size: copied,
                max: MAX_SHELF_FILE_BYTES,
            });
        }
        dst_file.sync_all()?;
        Ok(copied)
    })();

    let copied = match copy_res {
        Ok(size) => size,
        Err(err) => {
            let _ = fs::remove_file(&tmp_path);
            return Err(err);
        }
    };

    if let Err(err) = fs::rename(&tmp_path, &dest) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err.into());
    }

    let _ = ShelfStore::verify_canonical_inside_sandbox(sandbox_root, &dest)?;

    Ok(ShelfEntry {
        id: id.to_owned(),
        display_name,
        safe_rel_path,
        size_bytes: copied,
        mime_hint,
    })
}

/// Safely removes a previously staged sandbox file without following symlinks or escaping `sandbox_root`.
pub fn remove_from_shelf_sandbox(sandbox_root: &Path, entry: &ShelfEntry) -> Result<(), OlloError> {
    let candidate = ShelfStore::resolve_inside_sandbox(sandbox_root, &entry.safe_rel_path)?;
    match fs::symlink_metadata(&candidate) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(OlloError::UnsafeShelfPath(candidate.display().to_string()));
            }
            let verified = ShelfStore::verify_canonical_inside_sandbox(sandbox_root, &candidate)?;
            fs::remove_file(verified)?;
            Ok(())
        }
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.into()),
    }
}

fn read_bounded_optional(path: &Path, max_bytes: usize) -> Result<Option<Vec<u8>>, OlloError> {
    let file = match fs::File::open(path) {
        Ok(f) => f,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let mut reader = file.take((max_bytes as u64).saturating_add(1));
    let mut buf = Vec::new();
    reader.read_to_end(&mut buf)?;
    if buf.len() > max_bytes {
        return Err(OlloError::StoragePayloadTooLarge {
            size: buf.len(),
            max: max_bytes,
        });
    }
    Ok(Some(buf))
}

fn unique_sibling_temp_path(target: &Path) -> Result<PathBuf, OlloError> {
    let name = target
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| OlloError::UnsafeShelfPath(target.display().to_string()))?;
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp_name = format!(".{name}.{pid}.{seq}.tmp");
    Ok(target.with_file_name(tmp_name))
}

fn sanitize_id_prefix(raw: &str) -> String {
    let mut out: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .take(32)
        .collect();
    if out.is_empty() {
        out.push_str("item");
    }
    out
}
