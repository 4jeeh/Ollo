use super::*;
use ollo_core::{AppAction, OlloAppState, ShelfEntry};

fn settled_expanded(tab: ActiveTab) -> RenderSnapshot {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::SelectTab(tab));
    for _ in 0..120 {
        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 0,
        });
    }
    app.snapshot()
}

#[test]
fn expanded_layout_maps_tabs_collapse_and_primary_actions() {
    let snap = settled_expanded(ActiveTab::Focus);
    let regions = ShellLayoutRegions::compute(&snap, 520.0);

    for (tab, rect) in regions.tabs {
        assert!(!rect.is_empty());
        assert_eq!(
            regions.hit_test(rect.center_x(), rect.center_y(), snap.shell_mode),
            Some(ShellHitAction::SelectTab(tab))
        );
    }

    let collapse = regions.collapse_button.expect("collapse button");
    assert_eq!(
        regions.hit_test(collapse.center_x(), collapse.center_y(), snap.shell_mode),
        Some(ShellHitAction::ToggleExpanded)
    );

    let (action, btn) = regions.primary_action.expect("focus button");
    assert_eq!(action, ShellHitAction::TogglePomodoro);
    assert_eq!(
        regions.hit_test(btn.center_x(), btn.center_y(), snap.shell_mode),
        Some(ShellHitAction::TogglePomodoro)
    );

    let reset = regions.pomodoro_reset.expect("reset button");
    assert_eq!(
        regions.hit_test(reset.center_x(), reset.center_y(), snap.shell_mode),
        Some(ShellHitAction::ResetPomodoro)
    );

    assert_eq!(regions.hit_test(1.0, 1.0, snap.shell_mode), None);
}

#[test]
fn shelf_and_focus_clipboard_controls_map_hits_cleanly() {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::StageShelfItem(ShelfEntry {
        id: "s1".to_owned(),
        display_name: "notes.md".to_owned(),
        safe_rel_path: "s1_notes.md".to_owned(),
        size_bytes: 1200,
        mime_hint: "text/markdown".to_owned(),
    }));
    app.dispatch(AppAction::SelectTab(ActiveTab::Shelf));
    for _ in 0..120 {
        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 100,
        });
    }
    let shelf_snap = app.snapshot();
    let shelf_regions = ShellLayoutRegions::compute(&shelf_snap, 520.0);
    assert_eq!(shelf_regions.shelf_rows.len(), 1);
    let row = shelf_regions.shelf_rows[0];
    assert_eq!(
        shelf_regions.hit_test(
            row.export_button.center_x(),
            row.export_button.center_y(),
            shelf_snap.shell_mode
        ),
        Some(ShellHitAction::ExportShelfItem(0))
    );
    assert_eq!(
        shelf_regions.hit_test(
            row.remove_button.center_x(),
            row.remove_button.center_y(),
            shelf_snap.shell_mode
        ),
        Some(ShellHitAction::RemoveShelfItem(0))
    );
    let clear = shelf_regions.shelf_clear_button.expect("shelf clear");
    assert_eq!(
        shelf_regions.hit_test(clear.center_x(), clear.center_y(), shelf_snap.shell_mode),
        Some(ShellHitAction::ClearShelf)
    );

    app.dispatch(AppAction::PushClipboardEntry {
        text: "Hello clipboard".to_owned(),
        sensitive: false,
        now_ms: 200,
    });
    app.dispatch(AppAction::PushClipboardEntry {
        text: "482910".to_owned(),
        sensitive: false,
        now_ms: 300,
    });
    app.dispatch(AppAction::SelectTab(ActiveTab::Focus));
    let focus_snap = app.snapshot();
    let focus_regions = ShellLayoutRegions::compute(&focus_snap, 520.0);
    // Index 0 is redacted OTP -> no copy button; index 1 is normal -> copy button exposed.
    assert_eq!(focus_regions.clipboard_copy_buttons.len(), 1);
    let (idx, copy_rect) = focus_regions.clipboard_copy_buttons[0];
    assert_eq!(idx, 1);
    assert_eq!(
        focus_regions.hit_test(
            copy_rect.center_x(),
            copy_rect.center_y(),
            focus_snap.shell_mode
        ),
        Some(ShellHitAction::CopyClipboardEntry(1))
    );
    let clip_clear = focus_regions.clipboard_clear_button.expect("clip clear");
    assert_eq!(
        focus_regions.hit_test(
            clip_clear.center_x(),
            clip_clear.center_y(),
            focus_snap.shell_mode
        ),
        Some(ShellHitAction::ClearClipboard)
    );
}

#[test]
fn companion_tab_exposes_stage_quick_chips_and_on_demand_input_actions() {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::SelectTab(ActiveTab::Companion));
    for _ in 0..120 {
        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 0,
        });
    }
    let snap = app.snapshot();
    let regions = ShellLayoutRegions::compute(&snap, 520.0);

    let (action, stage) = regions.primary_action.expect("companion stage");
    assert_eq!(action, ShellHitAction::PetMascotStage);
    assert_eq!(
        regions.hit_test(stage.center_x(), stage.center_y(), snap.shell_mode),
        Some(ShellHitAction::PetMascotStage)
    );
    assert_eq!(regions.companion_chips.len(), 4);
    assert_eq!(
        regions.hit_test(
            regions.companion_chips[0].1.center_x(),
            regions.companion_chips[0].1.center_y(),
            snap.shell_mode
        ),
        Some(ShellHitAction::RunAssistantChip(AssistantChipKind::Focus))
    );
    assert_eq!(
        regions.hit_test(
            regions.companion_chips[3].1.center_x(),
            regions.companion_chips[3].1.center_y(),
            snap.shell_mode
        ),
        Some(ShellHitAction::ToggleAssistantInput)
    );

    app.dispatch(AppAction::ToggleAssistantInput(true));
    let open_snap = app.snapshot();
    let open_regions = ShellLayoutRegions::compute(&open_snap, 520.0);
    assert!(open_regions.companion_chips.is_empty());
    let send = open_regions.companion_send_button.expect("send button");
    assert_eq!(
        open_regions.hit_test(send.center_x(), send.center_y(), open_snap.shell_mode),
        Some(ShellHitAction::SubmitAssistantInput)
    );
}

#[test]
fn collapsed_pill_click_toggles_expanded() {
    let app = OlloAppState::default();
    let snap = app.snapshot();
    let regions = ShellLayoutRegions::compute(&snap, 520.0);
    assert_eq!(
        regions.hit_test(
            regions.pill.center_x(),
            regions.pill.center_y(),
            snap.shell_mode
        ),
        Some(ShellHitAction::ToggleExpanded)
    );
}

#[test]
fn media_transport_and_call_mute_regions_map_hits_cleanly() {
    let mut app = OlloAppState::default();
    app.dispatch(AppAction::UpdateMedia {
        now_ms: 100,
        media: Some(ollo_core::MediaSnapshot {
            title: "Midnight City".to_owned(),
            artist: "M83".to_owned(),
            duration_ms: 240_000,
            position_ms: 60_000,
            is_playing: true,
            ..ollo_core::MediaSnapshot::default()
        }),
    });
    app.dispatch(AppAction::UpdateCall {
        now_ms: 120,
        call: Some(ollo_core::CallSnapshot {
            caller: "Design Sync".to_owned(),
            elapsed_secs: 95,
            muted: false,
        }),
    });
    for _ in 0..120 {
        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 150,
        });
    }
    let compact_call = app.snapshot();
    let compact_regions = ShellLayoutRegions::compute(&compact_call, 520.0);
    let compact_mute = compact_regions.call_mute_button.expect("compact call mute");
    assert_eq!(
        compact_regions.hit_test(
            compact_mute.center_x(),
            compact_mute.center_y(),
            compact_call.shell_mode
        ),
        Some(ShellHitAction::ToggleCallMute)
    );
    assert_eq!(
        compact_regions.hit_test(
            compact_regions.pill.x + 24.0,
            compact_regions.pill.center_y(),
            compact_call.shell_mode
        ),
        Some(ShellHitAction::ToggleExpanded)
    );

    app.dispatch(AppAction::SelectTab(ActiveTab::Media));
    for _ in 0..120 {
        app.dispatch(AppAction::Tick {
            dt_ms: 16,
            now_ms: 300,
        });
    }
    let expanded = app.snapshot();
    let expanded_regions = ShellLayoutRegions::compute(&expanded, 520.0);
    let prev = expanded_regions.media_prev.expect("media prev");
    let play = expanded_regions.media_play_pause.expect("media play");
    let next = expanded_regions.media_next.expect("media next");
    let mute = expanded_regions
        .call_mute_button
        .expect("expanded call mute");

    assert_eq!(
        expanded_regions.hit_test(prev.center_x(), prev.center_y(), expanded.shell_mode),
        Some(ShellHitAction::MediaPrev)
    );
    assert_eq!(
        expanded_regions.hit_test(play.center_x(), play.center_y(), expanded.shell_mode),
        Some(ShellHitAction::MediaPlayPause)
    );
    assert_eq!(
        expanded_regions.hit_test(next.center_x(), next.center_y(), expanded.shell_mode),
        Some(ShellHitAction::MediaNext)
    );
    assert_eq!(
        expanded_regions.hit_test(mute.center_x(), mute.center_y(), expanded.shell_mode),
        Some(ShellHitAction::ToggleCallMute)
    );
}
