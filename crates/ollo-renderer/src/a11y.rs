use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use ollo_core::{ActiveTab, I18nCatalog, RenderSnapshot, ShellMode};

use crate::expanded_tabs::companion_display_message;
use crate::layout::{ALL_TABS, ShellLayoutRegions, tab_label_key};

pub const ROOT_NODE_ID: NodeId = NodeId(1);
pub const SUMMARY_NODE_ID: NodeId = NodeId(2);
pub const EXPAND_TOGGLE_NODE_ID: NodeId = NodeId(3);
pub const POMODORO_NODE_ID: NodeId = NodeId(4);
pub const MASCOT_NODE_ID: NodeId = NodeId(5);
pub const POMODORO_RESET_NODE_ID: NodeId = NodeId(6);
pub const COLLAPSED_MASCOT_NODE_ID: NodeId = NodeId(7);
pub const TAB_MEDIA_NODE_ID: NodeId = NodeId(10);
pub const TAB_SHELF_NODE_ID: NodeId = NodeId(11);
pub const TAB_FOCUS_NODE_ID: NodeId = NodeId(12);
pub const TAB_ALERTS_NODE_ID: NodeId = NodeId(13);
pub const TAB_COMPANION_NODE_ID: NodeId = NodeId(14);
pub const MEDIA_PREV_NODE_ID: NodeId = NodeId(20);
pub const MEDIA_PLAY_PAUSE_NODE_ID: NodeId = NodeId(21);
pub const MEDIA_NEXT_NODE_ID: NodeId = NodeId(22);
pub const CALL_MUTE_NODE_ID: NodeId = NodeId(23);
pub const SHELF_CLEAR_NODE_ID: NodeId = NodeId(30);
pub const SHELF_EXPORT_BASE_ID: u64 = 40;
pub const SHELF_REMOVE_BASE_ID: u64 = 50;
pub const CLIPBOARD_CLEAR_NODE_ID: NodeId = NodeId(60);
pub const CLIPBOARD_COPY_BASE_ID: u64 = 70;
pub const ASSISTANT_REPLY_NODE_ID: NodeId = NodeId(80);
pub const ASSISTANT_CHIP_BASE_ID: u64 = 81;
pub const ASSISTANT_INPUT_NODE_ID: NodeId = NodeId(86);
pub const ASSISTANT_SEND_NODE_ID: NodeId = NodeId(87);

/// Maps an `ActiveTab` to its stable AccessKit `NodeId`.
#[must_use]
pub const fn tab_node_id(tab: ActiveTab) -> NodeId {
    match tab {
        ActiveTab::Media => TAB_MEDIA_NODE_ID,
        ActiveTab::Shelf => TAB_SHELF_NODE_ID,
        ActiveTab::Focus => TAB_FOCUS_NODE_ID,
        ActiveTab::Alerts => TAB_ALERTS_NODE_ID,
        ActiveTab::Companion => TAB_COMPANION_NODE_ID,
    }
}

/// Converts an `ollo-core` snapshot into an AccessKit tree update for UIA / NSAccessibility / AT-SPI.
#[must_use]
pub fn build_accesskit_tree(snapshot: &RenderSnapshot, i18n: &I18nCatalog) -> TreeUpdate {
    let regions = ShellLayoutRegions::compute(snapshot, f64::from(snapshot.width_dp).max(1.0));

    let mut root = Node::new(Role::Window);
    root.set_label(i18n.text(snapshot.locale, "ollo-app-name"));
    root.set_bounds(regions.pill.to_accesskit());

    let mut summary = Node::new(Role::Label);
    summary.set_label(i18n.format_slot_summary(snapshot.locale, snapshot.active_slot.as_ref()));
    summary.set_bounds(if snapshot.shell_mode == ShellMode::Expanded {
        regions.content.to_accesskit()
    } else {
        regions.pill.to_accesskit()
    });

    let mut toggle = Node::new(Role::Button);
    toggle.set_label(i18n.text(
        snapshot.locale,
        if snapshot.shell_mode == ShellMode::Expanded {
            "ollo-action-collapse"
        } else {
            "ollo-action-expand"
        },
    ));
    toggle.add_action(Action::Click);
    if let Some(btn) = regions.collapse_button {
        toggle.set_bounds(btn.to_accesskit());
    } else {
        toggle.set_bounds(regions.pill.to_accesskit());
    }

    let mut children = vec![SUMMARY_NODE_ID, EXPAND_TOGGLE_NODE_ID];
    let mut nodes = vec![(SUMMARY_NODE_ID, summary), (EXPAND_TOGGLE_NODE_ID, toggle)];
    let mut focus = ROOT_NODE_ID;

    if snapshot.shell_mode == ShellMode::Collapsed && snapshot.config.features.mascot_companion {
        let mood_label = i18n.format_mood_label(snapshot.locale, snapshot.mascot.mood);
        let mut collapsed_mascot = Node::new(Role::Image);
        collapsed_mascot.set_label(i18n.text_with_args(
            snapshot.locale,
            "ollo-a11y-mascot-stage",
            &[("mood", &mood_label)],
        ));
        collapsed_mascot.set_bounds(regions.pill.to_accesskit());
        children.push(COLLAPSED_MASCOT_NODE_ID);
        nodes.push((COLLAPSED_MASCOT_NODE_ID, collapsed_mascot));
    }

    if let Some(call) = &snapshot.call {
        let mut mute_btn = Node::new(Role::Button);
        mute_btn.set_label(i18n.text(
            snapshot.locale,
            if call.muted {
                "ollo-call-unmute"
            } else {
                "ollo-call-mute"
            },
        ));
        mute_btn.add_action(Action::Click);
        if let Some(mute_rect) = regions.call_mute_button {
            mute_btn.set_bounds(mute_rect.to_accesskit());
        }
        children.push(CALL_MUTE_NODE_ID);
        nodes.push((CALL_MUTE_NODE_ID, mute_btn));
    }

    if snapshot.shell_mode == ShellMode::Expanded {
        for (tab, rect) in regions.tabs {
            let id = tab_node_id(tab);
            let mut tab_node = Node::new(Role::Tab);
            tab_node.set_label(i18n.text(snapshot.locale, tab_label_key(tab)));
            tab_node.set_selected(tab == snapshot.active_tab);
            tab_node.add_action(Action::Click);
            tab_node.set_bounds(rect.to_accesskit());
            children.push(id);
            nodes.push((id, tab_node));
        }

        if let Some(media) = &snapshot.media {
            let mut prev = Node::new(Role::Button);
            prev.set_label(i18n.text(snapshot.locale, "ollo-media-prev"));
            prev.add_action(Action::Click);
            if let Some(rect) = regions.media_prev {
                prev.set_bounds(rect.to_accesskit());
            }
            children.push(MEDIA_PREV_NODE_ID);
            nodes.push((MEDIA_PREV_NODE_ID, prev));

            let mut play_pause = Node::new(Role::Button);
            play_pause.set_label(i18n.text(
                snapshot.locale,
                if media.is_playing {
                    "ollo-media-pause"
                } else {
                    "ollo-media-play"
                },
            ));
            play_pause.add_action(Action::Click);
            if let Some(rect) = regions.media_play_pause {
                play_pause.set_bounds(rect.to_accesskit());
            }
            children.push(MEDIA_PLAY_PAUSE_NODE_ID);
            nodes.push((MEDIA_PLAY_PAUSE_NODE_ID, play_pause));

            let mut next = Node::new(Role::Button);
            next.set_label(i18n.text(snapshot.locale, "ollo-media-next"));
            next.add_action(Action::Click);
            if let Some(rect) = regions.media_next {
                next.set_bounds(rect.to_accesskit());
            }
            children.push(MEDIA_NEXT_NODE_ID);
            nodes.push((MEDIA_NEXT_NODE_ID, next));
        }

        let mut pomodoro = Node::new(Role::Button);
        pomodoro.set_label(i18n.text(
            snapshot.locale,
            if snapshot.pomodoro.is_running {
                "ollo-action-focus-pause"
            } else {
                "ollo-action-focus-start"
            },
        ));
        pomodoro.add_action(Action::Click);
        if let Some((crate::layout::ShellHitAction::TogglePomodoro, rect)) = regions.primary_action
        {
            pomodoro.set_bounds(rect.to_accesskit());
        }
        children.push(POMODORO_NODE_ID);
        nodes.push((POMODORO_NODE_ID, pomodoro));

        let mut reset = Node::new(Role::Button);
        reset.set_label(i18n.text(snapshot.locale, "ollo-action-focus-reset"));
        reset.add_action(Action::Click);
        if let Some(rect) = regions.pomodoro_reset {
            reset.set_bounds(rect.to_accesskit());
        }
        children.push(POMODORO_RESET_NODE_ID);
        nodes.push((POMODORO_RESET_NODE_ID, reset));

        let mut mascot = Node::new(Role::Button);
        let mood_label = i18n.format_mood_label(snapshot.locale, snapshot.mascot.mood);
        let mascot_label = if regions.companion_stage.is_some() {
            format!(
                "{} — {}",
                i18n.text_with_args(
                    snapshot.locale,
                    "ollo-a11y-mascot-stage",
                    &[("mood", &mood_label)],
                ),
                i18n.text(snapshot.locale, "ollo-action-pet-mascot"),
            )
        } else {
            i18n.text(snapshot.locale, "ollo-action-pet-mascot")
        };
        mascot.set_label(mascot_label);
        mascot.add_action(Action::Click);
        if let Some(stage_rect) = regions.companion_stage {
            mascot.set_bounds(stage_rect.to_accesskit());
        } else if let Some((crate::layout::ShellHitAction::PetMascot, rect)) =
            regions.primary_action
        {
            mascot.set_bounds(rect.to_accesskit());
        }
        children.push(MASCOT_NODE_ID);
        nodes.push((MASCOT_NODE_ID, mascot));

        if let Some(reply_rect) = regions.companion_reply {
            let mut reply = Node::new(Role::Label);
            reply.set_label(companion_display_message(snapshot, i18n));
            reply.set_bounds(reply_rect.to_accesskit());
            children.push(ASSISTANT_REPLY_NODE_ID);
            nodes.push((ASSISTANT_REPLY_NODE_ID, reply));
        }

        for (idx, &(chip, rect)) in regions.companion_chips.iter().enumerate() {
            let chip_id = NodeId(ASSISTANT_CHIP_BASE_ID + idx as u64);
            let mut chip_node = Node::new(Role::Button);
            chip_node.set_label(i18n.text(snapshot.locale, chip.label_key()));
            chip_node.add_action(Action::Click);
            chip_node.set_bounds(rect.to_accesskit());
            children.push(chip_id);
            nodes.push((chip_id, chip_node));
        }

        if snapshot.assistant_input_open
            && let Some(input_rect) = regions.companion_input
        {
            let mut input = Node::new(Role::TextInput);
            input.set_label(i18n.text(snapshot.locale, "ollo-assistant-input-placeholder"));
            input.set_value(snapshot.assistant_input_text.clone());
            input.add_action(Action::Focus);
            input.add_action(Action::SetValue);
            input.set_bounds(input_rect.to_accesskit());
            children.push(ASSISTANT_INPUT_NODE_ID);
            nodes.push((ASSISTANT_INPUT_NODE_ID, input));
            focus = ASSISTANT_INPUT_NODE_ID;

            if let Some(send_rect) = regions.companion_send_button {
                let mut send = Node::new(Role::Button);
                send.set_label(i18n.text(snapshot.locale, "ollo-assistant-send"));
                send.add_action(Action::Click);
                send.set_bounds(send_rect.to_accesskit());
                children.push(ASSISTANT_SEND_NODE_ID);
                nodes.push((ASSISTANT_SEND_NODE_ID, send));
            }
        }

        if let Some(clear_rect) = regions.shelf_clear_button {
            let mut clear = Node::new(Role::Button);
            clear.set_label(i18n.text(snapshot.locale, "ollo-shelf-clear"));
            clear.add_action(Action::Click);
            clear.set_bounds(clear_rect.to_accesskit());
            children.push(SHELF_CLEAR_NODE_ID);
            nodes.push((SHELF_CLEAR_NODE_ID, clear));
        }
        for row in &regions.shelf_rows {
            if let Some(entry) = snapshot.shelf_items.get(row.index) {
                let share_id = NodeId(SHELF_EXPORT_BASE_ID + row.index as u64);
                let mut share = Node::new(Role::Button);
                share.set_label(format!(
                    "{}: {}",
                    i18n.text(snapshot.locale, "ollo-shelf-share"),
                    entry.display_name
                ));
                share.add_action(Action::Click);
                share.set_bounds(row.export_button.to_accesskit());
                children.push(share_id);
                nodes.push((share_id, share));

                let rem_id = NodeId(SHELF_REMOVE_BASE_ID + row.index as u64);
                let mut rem = Node::new(Role::Button);
                rem.set_label(format!(
                    "{}: {}",
                    i18n.text(snapshot.locale, "ollo-shelf-remove"),
                    entry.display_name
                ));
                rem.add_action(Action::Click);
                rem.set_bounds(row.remove_button.to_accesskit());
                children.push(rem_id);
                nodes.push((rem_id, rem));
            }
        }

        if let Some(clip_clear_rect) = regions.clipboard_clear_button {
            let mut clear = Node::new(Role::Button);
            clear.set_label(i18n.text(snapshot.locale, "ollo-clipboard-clear"));
            clear.add_action(Action::Click);
            clear.set_bounds(clip_clear_rect.to_accesskit());
            children.push(CLIPBOARD_CLEAR_NODE_ID);
            nodes.push((CLIPBOARD_CLEAR_NODE_ID, clear));
        }
        for &(idx, rect) in &regions.clipboard_copy_buttons {
            let copy_id = NodeId(CLIPBOARD_COPY_BASE_ID + idx as u64);
            let mut copy = Node::new(Role::Button);
            copy.set_label(i18n.text(snapshot.locale, "ollo-clipboard-copy"));
            copy.add_action(Action::Click);
            copy.set_bounds(rect.to_accesskit());
            children.push(copy_id);
            nodes.push((copy_id, copy));
        }
    }

    root.set_children(children);
    let mut ordered_nodes = Vec::with_capacity(nodes.len() + 1);
    ordered_nodes.push((ROOT_NODE_ID, root));
    ordered_nodes.extend(nodes);

    debug_assert_eq!(ALL_TABS.len(), 5);

    TreeUpdate {
        nodes: ordered_nodes,
        tree: Some(TreeInfo::new(ROOT_NODE_ID)),
        tree_id: TreeId::ROOT,
        focus,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::{AppAction, LocaleId, OlloConfig, OlloCore, ShelfEntry};

    #[test]
    fn accesskit_tree_exposes_localized_hud_and_expanded_tabs() {
        let mut core = OlloCore::new(OlloConfig {
            locale: LocaleId::IdId,
            ..OlloConfig::default()
        })
        .expect("core init");

        let snap_hud = core.dispatch(AppAction::TriggerHud {
            key: "hud:brightness".to_owned(),
            metric: "brightness".to_owned(),
            percent: 64,
            now_ms: 100,
            ttl_ms: 1800,
        });
        let tree_hud = build_accesskit_tree(&snap_hud, &core.i18n);
        assert_eq!(tree_hud.nodes.len(), 3);
        let summary_node = tree_hud
            .nodes
            .iter()
            .find(|(id, _)| *id == SUMMARY_NODE_ID)
            .map(|(_, node)| node)
            .expect("summary node");
        assert_eq!(summary_node.label(), Some("Kecerahan 64%"));

        let snap_expanded = core.dispatch(AppAction::SelectTab(ActiveTab::Focus));
        let tree_expanded = build_accesskit_tree(&snap_expanded, &core.i18n);
        // Root + Summary + Toggle + 5 Tabs + Pomodoro + PomodoroReset + Mascot = 11 nodes.
        assert_eq!(tree_expanded.nodes.len(), 11);

        let focus_tab = tree_expanded
            .nodes
            .iter()
            .find(|(id, _)| *id == TAB_FOCUS_NODE_ID)
            .map(|(_, node)| node)
            .expect("focus tab");
        assert_eq!(focus_tab.label(), Some("Fokus"));
        assert_eq!(focus_tab.is_selected(), Some(true));
    }

    #[test]
    fn accesskit_tree_exposes_media_transport_call_mute_and_shelf_buttons() {
        let mut core = OlloCore::new(OlloConfig {
            locale: LocaleId::IdId,
            ..OlloConfig::default()
        })
        .expect("core init");

        core.dispatch(AppAction::UpdateMedia {
            now_ms: 100,
            media: Some(ollo_core::MediaSnapshot {
                title: "Midnight City".to_owned(),
                artist: "M83".to_owned(),
                is_playing: true,
                ..ollo_core::MediaSnapshot::default()
            }),
        });
        core.dispatch(AppAction::UpdateCall {
            now_ms: 120,
            call: Some(ollo_core::CallSnapshot {
                caller: "Standup".to_owned(),
                elapsed_secs: 30,
                muted: false,
            }),
        });
        core.dispatch(AppAction::SelectTab(ActiveTab::Media));
        for _ in 0..120 {
            core.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 200,
            });
        }
        let snap = core.state.snapshot();
        let tree = build_accesskit_tree(&snap, &core.i18n);

        let play_pause = tree
            .nodes
            .iter()
            .find(|(id, _)| *id == MEDIA_PLAY_PAUSE_NODE_ID)
            .map(|(_, node)| node)
            .expect("play/pause node");
        assert_eq!(play_pause.label(), Some("Jeda"));
        assert!(play_pause.bounds().is_some());

        let mute = tree
            .nodes
            .iter()
            .find(|(id, _)| *id == CALL_MUTE_NODE_ID)
            .map(|(_, node)| node)
            .expect("call mute node");
        assert_eq!(mute.label(), Some("Bisukan"));
        assert!(mute.bounds().is_some());

        core.dispatch(AppAction::StageShelfItem(ShelfEntry {
            id: "s1".to_owned(),
            display_name: "notes.md".to_owned(),
            safe_rel_path: "s1_notes.md".to_owned(),
            size_bytes: 512,
            mime_hint: "text/markdown".to_owned(),
        }));
        let shelf_snap = core.dispatch(AppAction::SelectTab(ActiveTab::Shelf));
        let shelf_tree = build_accesskit_tree(&shelf_snap, &core.i18n);
        assert!(
            shelf_tree
                .nodes
                .iter()
                .any(|(id, _)| *id == SHELF_CLEAR_NODE_ID)
        );
        assert!(
            shelf_tree
                .nodes
                .iter()
                .any(|(id, _)| *id == NodeId(SHELF_EXPORT_BASE_ID))
        );
    }

    #[test]
    fn accesskit_covers_collapsed_mascot_drag_target_and_companion_chips_and_input() {
        let mut core = OlloCore::new(OlloConfig {
            locale: LocaleId::IdId,
            ..OlloConfig::default()
        })
        .expect("core init");

        // Collapsed mode exposes localized Ollo + mood node.
        let collapsed_tree = build_accesskit_tree(&core.state.snapshot(), &core.i18n);
        let collapsed_mascot = collapsed_tree
            .nodes
            .iter()
            .find(|(id, _)| *id == COLLAPSED_MASCOT_NODE_ID)
            .map(|(_, node)| node)
            .expect("collapsed mascot node");
        assert!(
            collapsed_mascot
                .label()
                .is_some_and(|l| l.contains("Ollo") && l.contains("Tenang"))
        );

        // DragTarget mode exposes drag drop summary cleanly.
        core.dispatch(AppAction::SetDragHover {
            active: true,
            file_count: 2,
            now_ms: 50,
        });
        let drag_tree = build_accesskit_tree(&core.state.snapshot(), &core.i18n);
        let drag_summary = drag_tree
            .nodes
            .iter()
            .find(|(id, _)| *id == SUMMARY_NODE_ID)
            .map(|(_, node)| node)
            .expect("drag summary");
        assert!(drag_summary.label().is_some_and(|l| l.contains("2")));
        core.dispatch(AppAction::SetDragHover {
            active: false,
            file_count: 0,
            now_ms: 80,
        });

        // Alerts tab settles cleanly.
        core.dispatch(AppAction::SelectTab(ActiveTab::Alerts));
        for _ in 0..120 {
            core.dispatch(AppAction::Tick {
                dt_ms: 16,
                now_ms: 100,
            });
        }
        let alerts_tree = build_accesskit_tree(&core.state.snapshot(), &core.i18n);
        let alerts_tab = alerts_tree
            .nodes
            .iter()
            .find(|(id, _)| *id == TAB_ALERTS_NODE_ID)
            .map(|(_, node)| node)
            .expect("alerts tab");
        assert_eq!(alerts_tab.is_selected(), Some(true));

        // Companion tab exposes interactive stage, reply label, and 4 quick chips.
        let comp_snap = core.dispatch(AppAction::SelectTab(ActiveTab::Companion));
        let comp_tree = build_accesskit_tree(&comp_snap, &core.i18n);
        assert!(
            comp_tree
                .nodes
                .iter()
                .any(|(id, node)| *id == MASCOT_NODE_ID && node.bounds().is_some())
        );
        assert!(
            comp_tree
                .nodes
                .iter()
                .any(|(id, _)| *id == ASSISTANT_REPLY_NODE_ID)
        );
        for idx in 0..4_u64 {
            assert!(
                comp_tree
                    .nodes
                    .iter()
                    .any(|(id, node)| *id == NodeId(ASSISTANT_CHIP_BASE_ID + idx)
                        && node.bounds().is_some())
            );
        }

        // Opening on-demand ask exposes Role::TextInput and focuses it.
        core.dispatch(AppAction::ToggleAssistantInput(true));
        let input_snap = core.dispatch(AppAction::SetAssistantInputText("24*7".to_owned()));
        let input_tree = build_accesskit_tree(&input_snap, &core.i18n);
        assert_eq!(input_tree.focus, ASSISTANT_INPUT_NODE_ID);
        let input_node = input_tree
            .nodes
            .iter()
            .find(|(id, _)| *id == ASSISTANT_INPUT_NODE_ID)
            .map(|(_, node)| node)
            .expect("assistant text input");
        assert_eq!(input_node.role(), Role::TextInput);
        assert_eq!(input_node.value(), Some("24*7"));
        assert!(
            input_tree
                .nodes
                .iter()
                .any(|(id, _)| *id == ASSISTANT_SEND_NODE_ID)
        );
    }
}
