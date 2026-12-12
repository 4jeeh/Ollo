use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use ollo_core::{ActiveTab, I18nCatalog, RenderSnapshot, ShellMode};

use crate::layout::{ALL_TABS, ShellLayoutRegions, tab_label_key};

pub const ROOT_NODE_ID: NodeId = NodeId(1);
pub const SUMMARY_NODE_ID: NodeId = NodeId(2);
pub const EXPAND_TOGGLE_NODE_ID: NodeId = NodeId(3);
pub const POMODORO_NODE_ID: NodeId = NodeId(4);
pub const MASCOT_NODE_ID: NodeId = NodeId(5);
pub const TAB_MEDIA_NODE_ID: NodeId = NodeId(10);
pub const TAB_SHELF_NODE_ID: NodeId = NodeId(11);
pub const TAB_FOCUS_NODE_ID: NodeId = NodeId(12);
pub const TAB_ALERTS_NODE_ID: NodeId = NodeId(13);
pub const TAB_COMPANION_NODE_ID: NodeId = NodeId(14);
pub const MEDIA_PREV_NODE_ID: NodeId = NodeId(20);
pub const MEDIA_PLAY_PAUSE_NODE_ID: NodeId = NodeId(21);
pub const MEDIA_NEXT_NODE_ID: NodeId = NodeId(22);
pub const CALL_MUTE_NODE_ID: NodeId = NodeId(23);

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

        let mut mascot = Node::new(Role::Button);
        mascot.set_label(i18n.text(snapshot.locale, "ollo-action-pet-mascot"));
        mascot.add_action(Action::Click);
        if let Some((crate::layout::ShellHitAction::PetMascot, rect)) = regions.primary_action {
            mascot.set_bounds(rect.to_accesskit());
        }
        children.push(MASCOT_NODE_ID);
        nodes.push((MASCOT_NODE_ID, mascot));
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
        focus: ROOT_NODE_ID,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::{AppAction, LocaleId, OlloConfig, OlloCore};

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
        // Root + Summary + Toggle + 5 Tabs + Pomodoro + Mascot = 10 nodes.
        assert_eq!(tree_expanded.nodes.len(), 10);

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
    fn accesskit_tree_exposes_media_transport_and_call_mute_buttons() {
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
    }
}
