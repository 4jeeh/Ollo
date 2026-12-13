use super::{Result, WinPlatformError};
use ollo_core::features::{
    MAX_SHELF_ITEMS, ShelfStore, copy_into_shelf_sandbox, load_config_or_default,
    load_notes_or_empty, remove_from_shelf_sandbox, save_config_atomic, save_notes_atomic,
};
use ollo_core::{NotesStore, OlloConfig, OlloCore, ShelfEntry};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

// Canonical containment alone cannot detect a junction replacing the root itself.
fn unredirected(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;
    use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    match path.symlink_metadata() {
        Ok(metadata) => metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0,
        Err(err) => err.kind() == std::io::ErrorKind::NotFound,
    }
}

fn safe_shelf(shelf: &Path) -> bool {
    shelf.parent().is_some_and(unredirected) && unredirected(shelf)
}

pub(super) fn root() -> Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join("Ollo"))
        .ok_or_else(|| WinPlatformError::InitFailed("LOCALAPPDATA unavailable".into()))
}

pub(super) fn load(root: Option<&Path>) -> Result<OlloCore> {
    let (config, notes) = if let Some(root) = root {
        if !unredirected(root)
            || !unredirected(&root.join("config.json"))
            || !unredirected(&root.join("notes.txt"))
        {
            return Err(WinPlatformError::InitFailed(
                "Unsafe local storage path".into(),
            ));
        }
        (
            load_config_or_default(&root.join("config.json"))
                .map_err(|_| WinPlatformError::InitFailed("Cannot load config".into()))?,
            load_notes_or_empty(&root.join("notes.txt"))
                .map_err(|_| WinPlatformError::InitFailed("Cannot load notes".into()))?,
        )
    } else {
        (OlloConfig::default(), NotesStore::default())
    };
    let mut core =
        OlloCore::new(config).map_err(|err| WinPlatformError::InitFailed(err.to_string()))?;
    core.state.load_notes(notes);
    Ok(core)
}

#[derive(Default)]
struct Jobs {
    config: Option<OlloConfig>,
    notes: Option<NotesStore>,
    copies: Vec<PathBuf>,
    removals: Vec<ShelfEntry>,
    export: Option<(ShelfEntry, bool)>,
}

pub(super) enum Reply {
    Copied(Option<ShelfEntry>),
    Export(String, PathBuf, bool),
}

pub(super) struct Storage {
    pending: Arc<Mutex<Jobs>>,
    wake: Option<mpsc::SyncSender<()>>,
    replies: Option<mpsc::Receiver<Reply>>,
    worker: Option<JoinHandle<()>>,
    pub copying: usize,
}

impl Storage {
    pub fn start(hwnd: HWND, root: PathBuf) -> Result<Self> {
        let hwnd = hwnd.0 as usize;
        let (wake, rx) = mpsc::sync_channel(1);
        let (tx, replies) = mpsc::sync_channel(MAX_SHELF_ITEMS + 1);
        let pending = Arc::new(Mutex::new(Jobs::default()));
        let queue = pending.clone();
        let worker = thread::Builder::new()
            .name("ollo-shelf-io".into())
            .spawn(move || {
                let shelf = root.join("shelf");
                let notify = |reply| {
                    tx.send(reply).map(|_| {
                        let _ = unsafe {
                            PostMessageW(Some(HWND(hwnd as _)), WM_APP, WPARAM(0), LPARAM(0))
                        };
                    })
                };
                while rx.recv().is_ok() {
                    // Never hold the mailbox lock during filesystem operations.
                    let jobs =
                        std::mem::take(&mut *queue.lock().unwrap_or_else(|e| e.into_inner()));
                    if let Some(config) = jobs.config
                        && (!unredirected(&root)
                            || save_config_atomic(&root.join("config.json"), &config).is_err())
                    {
                        super::diagnostic("Ollo: config save failed");
                    }
                    if let Some(notes) = jobs.notes
                        && (!unredirected(&root)
                            || save_notes_atomic(&root.join("notes.txt"), &notes).is_err())
                    {
                        super::diagnostic("Ollo: notes save failed");
                    }
                    for entry in jobs.removals {
                        if !safe_shelf(&shelf) || remove_from_shelf_sandbox(&shelf, &entry).is_err()
                        {
                            super::diagnostic("Ollo: shelf cleanup failed");
                        }
                    }
                    if let Some((entry, drag)) = jobs.export
                        && safe_shelf(&shelf)
                        && let Ok(verified) = ShelfStore::resolve_existing_inside_sandbox(
                            &shelf,
                            &entry.safe_rel_path,
                        )
                        && verified.is_file()
                    {
                        // Explorer expects a DOS path, not canonicalize's verbatim prefix.
                        let path = shelf.join(&entry.safe_rel_path);
                        let _ = notify(Reply::Export(entry.id, path, drag));
                    }
                    for path in jobs.copies {
                        let entry = copy(&shelf, &path);
                        if let Err(mpsc::SendError(Reply::Copied(item))) =
                            notify(Reply::Copied(entry))
                        {
                            if let Some(item) = item
                                && safe_shelf(&shelf)
                            {
                                let _ = remove_from_shelf_sandbox(&shelf, &item);
                            }
                            break;
                        }
                    }
                }
            })
            .map_err(|err| WinPlatformError::InitFailed(err.to_string()))?;
        Ok(Self {
            pending,
            wake: Some(wake),
            replies: Some(replies),
            worker: Some(worker),
            copying: 0,
        })
    }

    pub fn next(&mut self) -> Option<Reply> {
        let reply = self.replies.as_ref()?.try_recv().ok()?;
        if matches!(reply, Reply::Copied(_)) {
            self.copying = self.copying.saturating_sub(1);
        }
        Some(reply)
    }

    pub fn submit(
        &mut self,
        core: &mut OlloCore,
        copies: Vec<PathBuf>,
        mut rejected: Vec<ShelfEntry>,
        drag: bool,
    ) {
        let config = core.take_config_dirty();
        let notes = core.take_notes_dirty();
        rejected.extend(core.take_removed_shelf_items());
        let export = core.take_shelf_exports().pop().map(|entry| (entry, drag));
        if !config && !notes && copies.is_empty() && rejected.is_empty() && export.is_none() {
            return;
        }
        let mut jobs = self.pending.lock().unwrap_or_else(|e| e.into_inner());
        if config {
            jobs.config = Some(core.state.config.clone());
        }
        if notes {
            jobs.notes = Some(core.state.notes.clone());
        }
        if export.is_some() {
            jobs.export = export;
        }
        jobs.removals.extend(rejected);
        self.copying += copies.len();
        jobs.copies.extend(copies);
        drop(jobs);
        if let Some(wake) = &self.wake
            && let Err(mpsc::TrySendError::Disconnected(_)) = wake.try_send(())
        {
            super::diagnostic("Ollo: storage worker unavailable");
        }
    }
}

impl Drop for Storage {
    fn drop(&mut self) {
        self.replies.take();
        self.wake.take();
        if let Some(worker) = self.worker.take()
            && worker.join().is_err()
        {
            super::diagnostic("Ollo: storage worker failed");
        }
    }
}

fn copy(shelf: &Path, source: &Path) -> Option<ShelfEntry> {
    if !safe_shelf(shelf) {
        return None;
    }
    let guid = unsafe { windows::Win32::System::Com::CoCreateGuid() }.ok()?;
    let id = format!("{:032x}", guid.to_u128());
    copy_into_shelf_sandbox(shelf, source, &id, String::new()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::AppAction;
    use std::fs;
    #[test]
    fn redirected_shelf_does_not_receive_a_copy()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("ollo-test-{:?}", unsafe {
            windows::Win32::System::Com::CoCreateGuid()
        }?));
        fs::create_dir(&root)?;
        let shelf = root.join("shelf");
        let outside = root.join("outside");
        fs::create_dir(&outside)?;
        if let Err(err) = std::os::windows::fs::symlink_dir(&outside, &shelf) {
            fs::remove_dir_all(root)?;
            if err.raw_os_error() == Some(1314) {
                return Ok(());
            }
            return Err(err.into());
        }
        let source = root.join("source.txt");
        fs::write(&source, b"original")?;
        let staged = copy(&shelf, &source);
        let empty = fs::read_dir(&outside)?.next().is_none();
        fs::remove_dir_all(root)?;
        assert!(staged.is_none() && empty);
        Ok(())
    }
    #[test]
    fn worker_flushes_on_close_and_deletes_only_sandbox_copies()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("ollo-test-{:?}", unsafe {
            windows::Win32::System::Com::CoCreateGuid()
        }?));
        fs::create_dir(&root)?;
        let original = root.join("source.txt");
        fs::write(&original, b"original")?;
        let mut core = load(Some(&root))?;
        let mut worker = Storage::start(HWND::default(), root.clone())?;
        let auto = !core.state.config.auto_shrink_fullscreen;
        core.dispatch(AppAction::SetAutoShrinkFullscreen(auto));
        let tint = ollo_core::MascotTintMode::Monochrome;
        core.dispatch(AppAction::SetMascotTintMode(tint));
        core.dispatch(AppAction::UpdateNotes {
            text: "scratch".into(),
        });
        worker.submit(&mut core, vec![original.clone()], vec![], false);
        let rx = worker.replies.as_ref().ok_or("worker disconnected")?;
        let Reply::Copied(Some(entry)) = rx.recv_timeout(std::time::Duration::from_secs(5))? else {
            return Err("copy failed".into());
        };
        let copy = root.join("shelf").join(&entry.safe_rel_path);
        assert_eq!(fs::read(&copy)?, b"original");
        core.dispatch(AppAction::StageShelfItem(entry));
        core.dispatch(AppAction::ClearShelf);
        core.dispatch(AppAction::UpdateNotes {
            text: "final".into(),
        });
        worker.submit(&mut core, vec![], vec![], false);
        drop(worker);
        let restored = load(Some(&root))?;
        assert_eq!(restored.state.notes.text(), "final");
        assert_eq!(restored.state.config.auto_shrink_fullscreen, auto);
        assert_eq!(restored.state.config.mascot_tint_mode, tint);
        assert!(!copy.exists());
        assert_eq!(fs::read(&original)?, b"original");
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
