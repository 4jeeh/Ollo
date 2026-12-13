use super::*;

#[test]
fn app_state_transitions_and_pomodoro_mascot_sync() {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::TogglePomodoro);
    let snap = app.snapshot();
    assert_eq!(snap.shell_mode, ShellMode::Compact);
    assert_eq!(snap.mascot.activity, MascotActivity::WorkingFocus);

    app.dispatch(AppAction::SetDragHover {
        active: true,
        file_count: 2,
        now_ms: 500,
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::DragTarget);

    app.dispatch(AppAction::SetDragHover {
        active: false,
        file_count: 0,
        now_ms: 800,
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::Compact);
}

#[test]
fn snapshot_exposes_next_expiry_ms_and_extends_on_burst_upsert() {
    let mut app = OlloAppState::default();
    assert_eq!(app.snapshot().next_expiry_ms, None);

    app.dispatch(AppAction::TriggerHud {
        key: "hud:volume".to_owned(),
        metric: "volume".to_owned(),
        percent: 20,
        now_ms: 1000,
        ttl_ms: 1800,
    });
    assert_eq!(app.snapshot().next_expiry_ms, Some(2800));
    assert_eq!(app.queue.len(), 1);

    // Burst update deduplicates in place and extends the deadline.
    app.dispatch(AppAction::TriggerHud {
        key: "hud:volume".to_owned(),
        metric: "volume".to_owned(),
        percent: 80,
        now_ms: 1500,
        ttl_ms: 1800,
    });
    assert_eq!(app.queue.len(), 1);
    assert_eq!(app.snapshot().next_expiry_ms, Some(3300));

    app.dispatch(AppAction::Tick {
        dt_ms: 16,
        now_ms: 3300,
    });
    assert_eq!(app.snapshot().next_expiry_ms, None);
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);
}

#[test]
fn fullscreen_suppression_hides_hud_and_media_but_allows_privacy_alert() {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::ToggleExpanded);
    assert_eq!(app.snapshot().shell_mode, ShellMode::Expanded);

    app.dispatch(AppAction::SetFullscreenSuppressed(true));
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

    app.dispatch(AppAction::UpdateMedia {
        now_ms: 100,
        media: Some(MediaSnapshot {
            title: "Track".to_owned(),
            is_playing: true,
            ..MediaSnapshot::default()
        }),
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

    app.dispatch(AppAction::TriggerHud {
        key: "hud:volume".to_owned(),
        metric: "volume".to_owned(),
        percent: 55,
        now_ms: 200,
        ttl_ms: 1800,
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

    app.dispatch(AppAction::UpdatePrivacy {
        now_ms: 300,
        mic_active: true,
        cam_active: false,
        app_name: Some("Meet".to_owned()),
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::Peek);

    app.dispatch(AppAction::UpdatePrivacy {
        now_ms: 400,
        mic_active: false,
        cam_active: false,
        app_name: None,
    });
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

    app.dispatch(AppAction::SetFullscreenSuppressed(false));
    assert_eq!(app.snapshot().shell_mode, ShellMode::Peek);
}

#[test]
fn media_commands_queue_and_drain_in_order() {
    let mut app = OlloAppState::default();
    assert!(app.take_media_commands().is_empty());

    app.dispatch(AppAction::RequestMediaCommand(MediaCommand::Previous));
    app.dispatch(AppAction::RequestMediaCommand(MediaCommand::PlayPause));
    app.dispatch(AppAction::RequestMediaCommand(MediaCommand::Next));

    assert_eq!(
        app.take_media_commands(),
        vec![
            MediaCommand::Previous,
            MediaCommand::PlayPause,
            MediaCommand::Next,
        ]
    );
    assert!(app.take_media_commands().is_empty());
}

#[test]
fn critical_call_preempts_hud_and_media_survives_fullscreen_and_toggles_mute() {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::UpdateMedia {
        now_ms: 100,
        media: Some(MediaSnapshot {
            title: "Midnight City".to_owned(),
            artist: "M83".to_owned(),
            is_playing: true,
            spectrum_bands: [1.5, -0.2, f32::NAN, 0.5, 0.25, 0.8],
            ..MediaSnapshot::default()
        }),
    });
    let media_snap = app.snapshot();
    let active_media = media_snap.media.as_ref().expect("media in snapshot");
    assert_eq!(active_media.spectrum_bands, [1.0, 0.0, 0.0, 0.5, 0.25, 0.8]);

    app.dispatch(AppAction::TriggerHud {
        key: "hud:volume".to_owned(),
        metric: "volume".to_owned(),
        percent: 70,
        now_ms: 200,
        ttl_ms: 1800,
    });
    assert_eq!(
        app.snapshot().active_slot.as_ref().map(|s| s.kind),
        Some(SlotKind::TransientHud)
    );
    assert!(app.snapshot().media.is_some());

    app.dispatch(AppAction::SetFullscreenSuppressed(true));
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

    app.dispatch(AppAction::UpdateCall {
        now_ms: 300,
        call: Some(CallSnapshot {
            caller: "Design Sync".to_owned(),
            elapsed_secs: 42,
            muted: false,
        }),
    });
    let call_snap = app.snapshot();
    assert_eq!(call_snap.shell_mode, ShellMode::Compact);
    assert_eq!(
        call_snap.active_slot.as_ref().map(|s| s.kind),
        Some(SlotKind::CriticalCall)
    );
    assert_eq!(
        call_snap.call,
        Some(CallSnapshot {
            caller: "Design Sync".to_owned(),
            elapsed_secs: 42,
            muted: false,
        })
    );

    app.dispatch(AppAction::ToggleCallMute);
    assert_eq!(app.snapshot().call.map(|c| c.muted), Some(true));
    app.dispatch(AppAction::ToggleCallMute);
    assert_eq!(app.snapshot().call.map(|c| c.muted), Some(false));

    // Ending call under fullscreen collapses cleanly; exiting fullscreen restores media.
    app.dispatch(AppAction::UpdateCall {
        now_ms: 2500,
        call: None,
    });
    app.dispatch(AppAction::Tick {
        dt_ms: 16,
        now_ms: 2500,
    });
    assert_eq!(app.snapshot().call, None);
    assert_eq!(app.snapshot().shell_mode, ShellMode::Collapsed);

    app.dispatch(AppAction::SetFullscreenSuppressed(false));
    assert_eq!(app.snapshot().shell_mode, ShellMode::Compact);
    assert_eq!(
        app.snapshot().active_slot.as_ref().map(|s| s.kind),
        Some(SlotKind::MediaLive)
    );
}
