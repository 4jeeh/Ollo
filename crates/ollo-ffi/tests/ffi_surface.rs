use std::error::Error;

use ollo_ffi::*;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn handle_roundtrips_actions_without_panicking() -> TestResult {
    let handle = OlloCoreHandle::new(FfiLocale::IdId, FfiPlacement::FloatingCapsule)?;
    assert_eq!(handle.localize("ollo-tab-shelf".to_owned()), "Rak File");
    let after_hud = handle.dispatch(FfiAction::TriggerHud {
        key: "hud:volume".to_owned(),
        metric: "Volume".to_owned(),
        percent: 72,
        now_ms: 100,
        ttl_ms: 1800,
    });
    assert_eq!(after_hud.shell_mode, FfiShellMode::Peek);
    assert_eq!(after_hud.active_summary, "Volume 72%");
    assert_eq!(after_hud.next_expiry_ms, Some(1900));
    assert_eq!(after_hud.slot_kind, Some(FfiSlotKind::TransientHud));
    assert_eq!(after_hud.hud_percent, Some(72));
    assert!(!after_hud.privacy_mic_active);
    assert!(!after_hud.privacy_cam_active);

    let brightness = handle.trigger_hud(
        "hud:brightness".to_owned(),
        "brightness".to_owned(),
        50,
        200,
        1800,
    );
    assert_eq!(brightness.active_summary, "Kecerahan 50%");
    assert_eq!(brightness.hud_percent, Some(50));

    let expired = handle.tick(16, 2100);
    assert_eq!(expired.shell_mode, FfiShellMode::Collapsed);
    assert_eq!(expired.next_expiry_ms, None);
    assert_eq!(expired.slot_kind, None);
    assert_eq!(expired.hud_percent, None);

    let privacy = handle.update_privacy(2200, true, true, Some("Meet".to_owned()));
    assert_eq!(privacy.shell_mode, FfiShellMode::Peek);
    assert_eq!(privacy.slot_kind, Some(FfiSlotKind::PrivacyAlert));
    assert!(privacy.privacy_mic_active);
    assert!(privacy.privacy_cam_active);
    assert_eq!(privacy.active_summary, "Mikrofon & Kamera aktif (Meet)");

    let cleared = handle.update_privacy(2300, false, false, None);
    assert_eq!(cleared.shell_mode, FfiShellMode::Collapsed);
    assert!(!cleared.privacy_mic_active);
    assert!(!cleared.privacy_cam_active);
    Ok(())
}

#[test]
fn handle_roundtrips_media_spectrum_commands_calls_and_lyrics() -> TestResult {
    let handle = OlloCoreHandle::new(FfiLocale::EnUs, FfiPlacement::FloatingCapsule)?;

    let media_snap = handle.update_media(
        100,
        Some(FfiMediaInput {
            title: "Midnight City".to_owned(),
            artist: "M83".to_owned(),
            album: "Hurry Up".to_owned(),
            source_app: "Spotify".to_owned(),
            position_ms: 42_000,
            duration_ms: 243_000,
            is_playing: true,
            lyric_line: Some("Waiting in a car".to_owned()),
            spectrum_bands: vec![1.4, -0.3, f32::NAN, 0.6],
        }),
    );
    let media = media_snap.media.ok_or("media state")?;
    assert_eq!(media.title, "Midnight City");
    assert_eq!(media.position_ms, 42_000);
    assert_eq!(media.duration_ms, 243_000);
    assert_eq!(media.lyric_line.as_deref(), Some("Waiting in a car"));
    assert_eq!(media.spectrum_bands, vec![1.0, 0.0, 0.0, 0.6, 0.0, 0.0]);

    handle.request_media_command(FfiMediaCommand::Previous);
    handle.dispatch(FfiAction::RequestMediaCommand {
        command: FfiMediaCommand::PlayPause,
    });
    assert_eq!(
        handle.take_media_commands(),
        vec![FfiMediaCommand::Previous, FfiMediaCommand::PlayPause]
    );
    assert!(handle.take_media_commands().is_empty());

    let call_snap = handle.update_call(
        200,
        Some(FfiCallState {
            caller: "Standup".to_owned(),
            elapsed_secs: 65,
            muted: false,
        }),
    );
    assert_eq!(call_snap.slot_kind, Some(FfiSlotKind::CriticalCall));
    assert_eq!(
        call_snap.call,
        Some(FfiCallState {
            caller: "Standup".to_owned(),
            elapsed_secs: 65,
            muted: false,
        })
    );
    assert!(call_snap.media.is_some());

    let muted = handle.toggle_call_mute();
    assert_eq!(muted.call.as_ref().map(|c| c.muted), Some(true));
    let ended = handle.update_call(300, None);
    assert_eq!(ended.call, None);
    assert_eq!(ended.slot_kind, Some(FfiSlotKind::MediaLive));

    let url = build_lrclib_url(
        "Midnight City".to_owned(),
        "M83".to_owned(),
        None,
        Some(243),
    )
    .ok_or("lrclib url")?;
    assert!(url.contains("track_name=Midnight%20City"));

    let raw = br#"{"syncedLyrics":"[00:10.00]Line A\n[00:20.00]Line B"}"#.to_vec();
    let doc = parse_lrclib_response(raw).ok_or("parsed doc")?;
    assert_eq!(
        resolve_lyric_line(doc, 15_000, 0).as_deref(),
        Some("Line A")
    );
    Ok(())
}

#[test]
fn handle_roundtrips_shelf_productivity_clipboard_and_settings() -> TestResult {
    let handle = OlloCoreHandle::new_from_config_json("{}".to_owned(), "Seed note".to_owned())?;
    assert_eq!(handle.snapshot().notes_text, "Seed note");
    assert!(!handle.take_notes_dirty());
    assert!(!handle.take_config_dirty());

    let entry = FfiShelfEntry {
        id: "s1".to_owned(),
        display_name: "brief.pdf".to_owned(),
        safe_rel_path: "s1_brief.pdf".to_owned(),
        size_bytes: 4096,
        mime_hint: "application/pdf".to_owned(),
    };
    let snap = handle.dispatch(FfiAction::StageShelfItem {
        entry: entry.clone(),
    });
    assert_eq!(snap.shelf_count, 1);
    assert_eq!(snap.shelf_items, vec![entry.clone()]);

    handle.dispatch(FfiAction::RequestShelfExport {
        id: "s1".to_owned(),
    });
    assert_eq!(handle.take_shelf_exports(), vec![entry.clone()]);
    assert!(handle.take_shelf_exports().is_empty());

    handle.dispatch(FfiAction::RemoveShelfItem {
        id: "s1".to_owned(),
    });
    assert_eq!(handle.take_removed_shelf_items(), vec![entry]);
    assert_eq!(handle.snapshot().shelf_count, 0);

    let snap = handle.dispatch(FfiAction::UpdateNotes {
        text: "Updated memo".to_owned(),
    });
    assert_eq!(snap.notes_text, "Updated memo");
    assert!(handle.take_notes_dirty());

    handle.dispatch(FfiAction::PushClipboardEntry {
        text: "Hello clip".to_owned(),
        sensitive: false,
        now_ms: 100,
    });
    handle.dispatch(FfiAction::PushClipboardEntry {
        text: "482910".to_owned(),
        sensitive: false,
        now_ms: 200,
    });
    let snap = handle.snapshot();
    assert_eq!(snap.clipboard.len(), 2);
    assert!(snap.clipboard[0].redacted);
    assert_eq!(snap.clipboard[0].preview, "");
    let normal_id = snap.clipboard[1].id;
    let redacted_id = snap.clipboard[0].id;

    handle.dispatch(FfiAction::CopyClipboardEntry { id: redacted_id });
    assert!(handle.take_clipboard_requests().is_empty());
    handle.dispatch(FfiAction::CopyClipboardEntry { id: normal_id });
    assert_eq!(
        handle.take_clipboard_requests(),
        vec!["Hello clip".to_owned()]
    );

    let snap = handle.dispatch(FfiAction::SetFeatureFlag {
        flag: FfiFeatureFlag::PrivacyRedaction,
        enabled: true,
    });
    assert!(snap.config.privacy_redaction);
    assert!(handle.take_config_dirty());
    assert!(
        handle
            .export_config_json()
            .contains("\"privacy_redaction\": true")
    );

    let snap = handle.toggle_pomodoro();
    assert!(snap.pomodoro_running);
    let ticked = handle.tick(1000, 1000);
    assert_eq!(ticked.pomodoro_remaining_secs, 25 * 60 - 1);
    let reset = handle.reset_pomodoro();
    assert!(!reset.pomodoro_running);
    assert_eq!(reset.pomodoro_remaining_secs, 25 * 60);
    Ok(())
}

#[test]
fn handle_roundtrips_mascot_engine_tint_gaze_and_local_assistant() -> TestResult {
    let handle = OlloCoreHandle::new(FfiLocale::IdId, FfiPlacement::FloatingCapsule)?;

    let mono = handle.dispatch(FfiAction::SetMascotTintMode {
        mode: FfiMascotTintMode::Monochrome,
    });
    assert_eq!(mono.config.mascot_tint_mode, FfiMascotTintMode::Monochrome);
    assert!(mono.mascot.mood_tint_monochrome);
    assert!(handle.take_config_dirty());
    assert!(
        handle
            .export_config_json()
            .contains("\"mascot_tint_mode\": \"monochrome\"")
    );

    let hovered = handle.dispatch(FfiAction::SetPointerHover {
        hovered: true,
        now_ms: 100,
    });
    assert_eq!(hovered.mascot.mood, FfiMascotMood::Curious);

    let gazed = handle.dispatch(FfiAction::SetMascotGaze {
        x_norm: 0.6,
        y_norm: -0.25,
    });
    assert_eq!(gazed.mascot.gaze_x_norm, 0.6);
    assert_eq!(gazed.mascot.gaze_y_norm, -0.25);

    let rubbed = handle.dispatch(FfiAction::PetMascotWithIntensity {
        intensity: FfiPetIntensity::Rub,
        now_ms: 200,
    });
    assert_eq!(rubbed.mascot.mood, FfiMascotMood::Playful);
    assert!(rubbed.mascot.pet_boost > 0.5);
    assert!(rubbed.mascot.next_wake_ms.is_some());

    let opened = handle.dispatch(FfiAction::ToggleAssistantInput { open: true });
    assert!(opened.assistant_input_open);

    let reply = handle.dispatch(FfiAction::QueryAssistant {
        prompt: "24 * 7".to_owned(),
        now_ms: 500,
    });
    assert!(!reply.assistant_input_open);
    assert_eq!(
        reply.assistant_reply.as_ref().map(|r| r.summary.as_str()),
        Some("24 * 7 = 168")
    );
    Ok(())
}
