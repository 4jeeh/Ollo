use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use ollo_core::features::{
    ClipboardHistory, MAX_CLIPBOARD_ITEMS, MAX_NOTES_BYTES, MAX_SHELF_FILE_BYTES, MAX_SHELF_ITEMS,
    NotesStore, PomodoroPhase, ShelfEntry, ShelfStore, copy_into_shelf_sandbox,
    format_bytes_compact, is_sensitive_clipboard_text, load_config_or_default, load_notes_or_empty,
    remove_from_shelf_sandbox, sanitize_shelf_filename, save_config_atomic, save_notes_atomic,
};
use ollo_core::{
    AppAction, FeatureFlagKind, I18nCatalog, LocaleId, MascotMood, OlloAppState, OlloConfig,
    OlloCore, ShellMode, ShellPlacement,
};

type TestResult = Result<(), Box<dyn Error>>;

fn unique_temp_dir(label: &str) -> Result<PathBuf, std::io::Error> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "ollo_phase3_{label}_{}_{}",
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn phase3_fluent_keys_resolve_in_en_and_id() -> TestResult {
    let i18n = I18nCatalog::new()?;
    let keys = [
        "ollo-shelf-drop-hint",
        "ollo-shelf-clear",
        "ollo-shelf-remove",
        "ollo-shelf-share",
        "ollo-action-focus-reset",
        "ollo-notes-title",
        "ollo-notes-empty",
        "ollo-clipboard-title",
        "ollo-clipboard-empty",
        "ollo-clipboard-copy",
        "ollo-clipboard-clear",
        "ollo-clipboard-redacted",
        "ollo-settings-locale",
        "ollo-settings-placement",
        "ollo-settings-features",
        "ollo-settings-placement-notch",
        "ollo-settings-placement-floating",
        "ollo-settings-placement-split",
        "ollo-settings-autoshrink",
        "ollo-settings-feature-media",
        "ollo-settings-feature-visualizer",
        "ollo-settings-feature-hud",
        "ollo-settings-feature-notifications",
        "ollo-settings-feature-shelf",
        "ollo-settings-feature-pomodoro",
        "ollo-settings-feature-privacy-redaction",
        "ollo-settings-feature-mascot",
        "ollo-action-mic-permission",
    ];
    for key in keys {
        assert_ne!(i18n.text(LocaleId::EnUs, key), key, "missing en-US {key}");
        assert_ne!(i18n.text(LocaleId::IdId, key), key, "missing id-ID {key}");
    }
    assert_eq!(
        i18n.text_with_number(LocaleId::EnUs, "ollo-shelf-drag-count", "count", 1),
        "Drop 1 file onto Shelf"
    );
    assert_eq!(
        i18n.text_with_number(LocaleId::EnUs, "ollo-shelf-drag-count", "count", 3),
        "Drop 3 files onto Shelf"
    );
    assert_eq!(
        i18n.text_with_number(LocaleId::IdId, "ollo-shelf-drag-count", "count", 2),
        "Lepas 2 file ke Rak"
    );
    Ok(())
}

#[test]
fn shelf_enforces_capacity_size_sanitization_and_canonical_sandbox() -> TestResult {
    assert_eq!(MAX_SHELF_ITEMS, 24);
    assert_eq!(format_bytes_compact(512), "512 B");
    assert_eq!(format_bytes_compact(1536), "1.5 KB");
    assert_eq!(format_bytes_compact(2 * 1024 * 1024), "2.0 MB");

    assert!(sanitize_shelf_filename("CON").is_err());
    assert!(sanitize_shelf_filename("nul.txt").is_err());
    assert!(sanitize_shelf_filename("bad\0name.txt").is_err());
    assert!(sanitize_shelf_filename("report (final).pdf").is_ok());

    let mut store = ShelfStore::new();
    for i in 0..MAX_SHELF_ITEMS {
        store.stage_entry(
            format!("item-{i}"),
            &format!("file_{i}.txt"),
            128,
            "text/plain".to_owned(),
        )?;
    }
    assert_eq!(store.len(), MAX_SHELF_ITEMS);
    assert!(
        store
            .stage_entry(
                "item-0".to_owned(),
                "updated.txt",
                256,
                "text/plain".to_owned()
            )
            .is_ok()
    );
    assert!(
        store
            .stage_entry(
                "item-overflow".to_owned(),
                "overflow.txt",
                16,
                "text/plain".to_owned()
            )
            .is_err()
    );
    store.clear();
    assert!(
        store
            .stage_entry(
                "huge".to_owned(),
                "huge.bin",
                MAX_SHELF_FILE_BYTES + 1,
                "application/octet-stream".to_owned(),
            )
            .is_err()
    );

    let root = unique_temp_dir("canon")?;
    let sandbox = root.join("shelf");
    fs::create_dir_all(&sandbox)?;
    let inside = sandbox.join("ok.txt");
    let outside = root.join("secret.txt");
    fs::write(&inside, b"ok")?;
    fs::write(&outside, b"secret")?;

    assert!(ShelfStore::verify_canonical_inside_sandbox(&sandbox, &inside).is_ok());
    assert!(ShelfStore::verify_canonical_inside_sandbox(&sandbox, &outside).is_err());
    assert!(ShelfStore::resolve_existing_inside_sandbox(&sandbox, "ok.txt").is_ok());
    assert!(ShelfStore::resolve_existing_inside_sandbox(&sandbox, "../secret.txt").is_err());

    let _ = fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn notes_store_normalizes_and_bounds_utf8_safely() {
    let mut notes = NotesStore::new();
    assert!(notes.is_empty());
    assert!(notes.set_text("Line 1\r\nLine 2\x07\tEnd"));
    assert_eq!(notes.text(), "Line 1\nLine 2\tEnd");
    assert_eq!(notes.summary_line(), Some("Line 1"));
    assert!(!notes.set_text("Line 1\nLine 2\tEnd"));

    let long = "é".repeat(MAX_NOTES_BYTES);
    assert!(notes.set_text(&long));
    assert!(notes.text().len() <= MAX_NOTES_BYTES);
    assert!(notes.text().is_char_boundary(notes.text().len()));
}

#[test]
fn clipboard_history_deduplicates_caps_and_redacts_sensitive_entries() {
    assert_eq!(MAX_CLIPBOARD_ITEMS, 12);
    assert!(is_sensitive_clipboard_text("482910"));
    assert!(is_sensitive_clipboard_text("123 456"));
    assert!(is_sensitive_clipboard_text("Your OTP code is 991204"));
    assert!(is_sensitive_clipboard_text("ghp_1234567890abcdefghij"));
    assert!(is_sensitive_clipboard_text("password=supersecret"));
    assert!(!is_sensitive_clipboard_text("Meeting notes at 3pm"));

    let mut history = ClipboardHistory::new();
    history.push("alpha", false, false, 100);
    history.push("beta", false, false, 200);
    history.push("alpha", false, false, 300);
    assert_eq!(history.len(), 2);
    assert_eq!(history.entries()[0].text.as_deref(), Some("alpha"));

    history.push("482910", false, false, 400);
    let top = &history.entries()[0];
    assert!(top.redacted);
    assert_eq!(top.text, None);
    assert!(top.preview.is_empty());

    history.clear();
    history.push("plain phrase", true, false, 500);
    assert!(history.entries()[0].redacted);
    assert_eq!(history.entries()[0].text, None);

    history.clear();
    history.push("hello world", false, true, 600);
    assert!(history.entries()[0].redacted);
    assert_eq!(history.entries()[0].text, None);

    history.clear();
    for i in 0..(MAX_CLIPBOARD_ITEMS + 5) {
        history.push(&format!("clip entry {i}"), false, false, i as u64);
    }
    assert_eq!(history.len(), MAX_CLIPBOARD_ITEMS);
}

#[test]
fn atomic_storage_roundtrips_config_notes_and_sandboxed_shelf_copy() -> TestResult {
    let root = unique_temp_dir("storage")?;
    let config_path = root.join("config.json");
    let notes_path = root.join("notes.txt");
    let sandbox = root.join("shelf");
    let source = root.join("original.txt");

    assert_eq!(load_config_or_default(&config_path)?, OlloConfig::default());
    assert!(load_notes_or_empty(&notes_path)?.is_empty());

    let mut cfg = OlloConfig {
        locale: LocaleId::IdId,
        placement: ShellPlacement::FloatingCapsule,
        auto_shrink_fullscreen: false,
        ..OlloConfig::default()
    };
    cfg.features.privacy_redaction = true;
    save_config_atomic(&config_path, &cfg)?;
    assert_eq!(load_config_or_default(&config_path)?, cfg);

    let mut notes = NotesStore::new();
    notes.set_text("Buy coffee\nShip Phase 3");
    save_notes_atomic(&notes_path, &notes)?;
    assert_eq!(
        load_notes_or_empty(&notes_path)?.text(),
        "Buy coffee\nShip Phase 3"
    );

    fs::write(&source, b"hello shelf payload")?;
    let staged = copy_into_shelf_sandbox(&sandbox, &source, "s1", "text/plain".to_owned())?;
    assert_eq!(staged.display_name, "original.txt");
    assert_eq!(staged.size_bytes, 19);
    assert!(
        source.exists(),
        "source file must never be moved or deleted"
    );
    let sandboxed_path =
        ShelfStore::resolve_existing_inside_sandbox(&sandbox, &staged.safe_rel_path)?;
    assert_eq!(fs::read(&sandboxed_path)?, b"hello shelf payload");

    remove_from_shelf_sandbox(&sandbox, &staged)?;
    assert!(!sandboxed_path.exists());
    assert!(
        source.exists(),
        "removing shelf entry must keep original intact"
    );

    let _ = fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn app_state_handles_pomodoro_tick_shelf_notes_clipboard_and_config_actions() -> TestResult {
    let mut core = OlloCore::new(OlloConfig::default())?;

    core.dispatch(AppAction::TogglePomodoro);
    let initial = core.state.snapshot().pomodoro.remaining_secs;
    assert_eq!(initial, 25 * 60);

    core.dispatch(AppAction::Tick {
        dt_ms: 400,
        now_ms: 400,
    });
    assert_eq!(core.state.snapshot().pomodoro.remaining_secs, initial);

    core.dispatch(AppAction::Tick {
        dt_ms: 600,
        now_ms: 1000,
    });
    assert_eq!(core.state.snapshot().pomodoro.remaining_secs, initial - 1);

    let remaining_ms = (initial - 1) * 1000;
    core.dispatch(AppAction::Tick {
        dt_ms: remaining_ms,
        now_ms: 1000 + u64::from(remaining_ms),
    });
    let done = core.state.snapshot();
    assert_eq!(done.pomodoro.phase, PomodoroPhase::ShortBreak);
    assert!(!done.pomodoro.is_running);
    assert_eq!(done.mascot.mood, MascotMood::Proud);

    let entry = ShelfEntry {
        id: "f1".to_owned(),
        display_name: "spec.md".to_owned(),
        safe_rel_path: "f1_spec.md".to_owned(),
        size_bytes: 2048,
        mime_hint: "text/markdown".to_owned(),
    };
    let snap = core.dispatch(AppAction::StageShelfItem(entry.clone()));
    assert_eq!(snap.shelf_count, 1);
    assert_eq!(snap.shelf_items, vec![entry.clone()]);

    core.dispatch(AppAction::RequestShelfExport {
        id: "f1".to_owned(),
    });
    assert_eq!(core.take_shelf_exports(), vec![entry]);
    assert!(core.take_shelf_exports().is_empty());

    core.dispatch(AppAction::RemoveShelfItem {
        id: "f1".to_owned(),
    });
    assert_eq!(core.state.snapshot().shelf_count, 0);

    assert!(!core.take_notes_dirty());
    let snap = core.dispatch(AppAction::UpdateNotes {
        text: "Draft memo".to_owned(),
    });
    assert_eq!(snap.notes_text, "Draft memo");
    assert!(core.take_notes_dirty());
    assert!(!core.take_notes_dirty());

    core.dispatch(AppAction::PushClipboardEntry {
        text: "normal snippet".to_owned(),
        sensitive: false,
        now_ms: 2000,
    });
    core.dispatch(AppAction::PushClipboardEntry {
        text: "839201".to_owned(),
        sensitive: false,
        now_ms: 2100,
    });
    let snap = core.state.snapshot();
    assert_eq!(snap.clipboard.len(), 2);
    let redacted_id = snap.clipboard[0].id;
    let normal_id = snap.clipboard[1].id;
    assert!(snap.clipboard[0].redacted);
    assert_eq!(snap.clipboard[0].text, None);

    core.dispatch(AppAction::CopyClipboardEntry { id: redacted_id });
    assert!(core.take_clipboard_requests().is_empty());
    core.dispatch(AppAction::CopyClipboardEntry { id: normal_id });
    assert_eq!(
        core.take_clipboard_requests(),
        vec!["normal snippet".to_owned()]
    );
    assert!(core.take_clipboard_requests().is_empty());

    core.dispatch(AppAction::ClearClipboard);
    assert!(core.state.snapshot().clipboard.is_empty());

    assert!(!core.take_config_dirty());
    let snap = core.dispatch(AppAction::SetAutoShrinkFullscreen(false));
    assert!(!snap.config.auto_shrink_fullscreen);
    assert!(core.take_config_dirty());

    let snap = core.dispatch(AppAction::SetFeatureFlag {
        flag: FeatureFlagKind::PrivacyRedaction,
        enabled: true,
    });
    assert!(snap.config.features.privacy_redaction);
    assert!(core.take_config_dirty());

    let mut app = OlloAppState::default();
    app.dispatch(AppAction::SetFeatureFlag {
        flag: FeatureFlagKind::FileShelf,
        enabled: false,
    });
    app.dispatch(AppAction::SetDragHover {
        active: true,
        file_count: 1,
        now_ms: 100,
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);
    Ok(())
}
