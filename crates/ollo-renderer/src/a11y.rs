use accesskit::{Action, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate};
use ollo_core::{I18nCatalog, RenderSnapshot, ShellMode};

pub const ROOT_NODE_ID: NodeId = NodeId(1);
pub const SUMMARY_NODE_ID: NodeId = NodeId(2);
pub const EXPAND_TOGGLE_NODE_ID: NodeId = NodeId(3);
pub const POMODORO_NODE_ID: NodeId = NodeId(4);
pub const MASCOT_NODE_ID: NodeId = NodeId(5);

/// Converts an `ollo-core` snapshot into an AccessKit tree update for UIA / NSAccessibility / AT-SPI.
#[must_use]
pub fn build_accesskit_tree(snapshot: &RenderSnapshot, i18n: &I18nCatalog) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label(i18n.text(snapshot.locale, "ollo-app-name"));
    root.set_bounds(Rect::new(
        0.0,
        0.0,
        f64::from(snapshot.width_dp),
        f64::from(snapshot.height_dp),
    ));

    let mut summary = Node::new(Role::Label);
    let summary_label = match snapshot.active_slot.as_ref().map(|s| &s.payload) {
        Some(ollo_core::SlotPayload::Media(m)) => format!("{} - {}", m.title, m.artist),
        Some(ollo_core::SlotPayload::Hud { metric, percent }) => format!("{metric} {percent}%"),
        Some(ollo_core::SlotPayload::Timer {
            label,
            remaining_secs,
            ..
        }) => format!(
            "{label} {:02}:{:02}",
            remaining_secs / 60,
            remaining_secs % 60
        ),
        _ => i18n.text(snapshot.locale, "ollo-status-idle"),
    };
    summary.set_label(summary_label);

    let mut toggle = Node::new(Role::Button);
    toggle.set_label(if snapshot.shell_mode == ShellMode::Expanded {
        "Collapse Ollo"
    } else {
        "Expand Ollo"
    });
    toggle.add_action(Action::Click);

    let mut pomodoro = Node::new(Role::Button);
    pomodoro.set_label(i18n.text(snapshot.locale, "ollo-tab-focus"));
    pomodoro.add_action(Action::Click);

    let mut mascot = Node::new(Role::Button);
    mascot.set_label(i18n.text(snapshot.locale, "ollo-tab-mascot"));
    mascot.add_action(Action::Click);

    let children = if snapshot.shell_mode == ShellMode::Expanded {
        vec![
            SUMMARY_NODE_ID,
            EXPAND_TOGGLE_NODE_ID,
            POMODORO_NODE_ID,
            MASCOT_NODE_ID,
        ]
    } else {
        vec![SUMMARY_NODE_ID, EXPAND_TOGGLE_NODE_ID]
    };
    root.set_children(children);

    let mut nodes = vec![
        (ROOT_NODE_ID, root),
        (SUMMARY_NODE_ID, summary),
        (EXPAND_TOGGLE_NODE_ID, toggle),
    ];
    if snapshot.shell_mode == ShellMode::Expanded {
        nodes.push((POMODORO_NODE_ID, pomodoro));
        nodes.push((MASCOT_NODE_ID, mascot));
    }

    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT_NODE_ID)),
        tree_id: TreeId::ROOT,
        focus: ROOT_NODE_ID,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::{AppAction, OlloConfig, OlloCore};

    #[test]
    fn accesskit_tree_contains_root_and_expanded_controls() {
        let mut core = OlloCore::new(OlloConfig::default()).expect("core init");
        let snap_collapsed = core.state.snapshot();
        let tree_collapsed = build_accesskit_tree(&snap_collapsed, &core.i18n);
        assert_eq!(tree_collapsed.nodes.len(), 3);

        let snap_expanded = core.dispatch(AppAction::ToggleExpanded);
        let tree_expanded = build_accesskit_tree(&snap_expanded, &core.i18n);
        assert_eq!(tree_expanded.nodes.len(), 5);
    }
}
