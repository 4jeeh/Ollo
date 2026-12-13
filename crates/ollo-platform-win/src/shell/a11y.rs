use accesskit::{Action, ActionHandler, ActionRequest, ActivationHandler, NodeId, TreeUpdate};
use accesskit_windows::Adapter;
use ollo_core::{I18nCatalog, RenderSnapshot};
use std::cell::{Cell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

struct Actions {
    hwnd: usize,
    sender: SyncSender<ActionRequest>,
}

impl ActionHandler for Actions {
    fn do_action(&mut self, request: ActionRequest) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if self.sender.try_send(request).is_ok() {
                let _ = unsafe {
                    PostMessageW(Some(HWND(self.hwnd as _)), WM_APP, WPARAM(0), LPARAM(0))
                };
            }
        }));
    }
}

#[derive(Default)]
struct Activate(bool);
impl ActivationHandler for Activate {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0 = true;
        None
    }
}

pub(super) struct Accessibility {
    adapter: RefCell<Adapter>,
    requests: Receiver<ActionRequest>,
    targets: RefCell<Vec<(NodeId, Action, i32, i32)>>,
    pub published: Cell<bool>,
}

impl Accessibility {
    pub fn new(hwnd: HWND) -> Self {
        let (sender, requests) = sync_channel(32);
        Self {
            adapter: RefCell::new(Adapter::new(
                hwnd,
                false,
                Actions {
                    hwnd: hwnd.0 as usize,
                    sender,
                },
            )),
            requests,
            targets: RefCell::default(),
            published: Cell::default(),
        }
    }

    pub fn object(&self, wp: WPARAM, lp: LPARAM, redraw: impl FnOnce()) -> Option<LRESULT> {
        catch_unwind(AssertUnwindSafe(|| {
            let mut activate = Activate::default();
            let result =
                self.adapter
                    .try_borrow_mut()
                    .ok()?
                    .handle_wm_getobject(wp, lp, &mut activate)?;
            if activate.0 {
                redraw();
            }
            // UIA can reenter the WndProc during conversion and event delivery.
            Some(result.into())
        }))
        .unwrap_or_default()
    }

    pub fn focus(&self, focused: bool) {
        if catch_unwind(AssertUnwindSafe(|| {
            let events = self.adapter.borrow_mut().update_window_focus_state(focused);
            if let Some(events) = events {
                events.raise();
            }
        }))
        .is_err()
        {
            super::diagnostic("Ollo: UIA focus failed");
        }
    }

    pub fn update(
        &self,
        snapshot: &RenderSnapshot,
        i18n: &I18nCatalog,
        size: (u32, u32),
        scale: f64,
        settings: bool,
    ) {
        if catch_unwind(AssertUnwindSafe(|| {
            let events = self.adapter.borrow_mut().update_if_active(|| {
                let width = f64::from(size.0) / scale;
                let (mut tree, offset) = if settings {
                    (
                        ollo_renderer::build_settings_accesskit_tree(
                            snapshot,
                            i18n,
                            width,
                            f64::from(size.1) / scale,
                        ),
                        0.,
                    )
                } else {
                    (
                        ollo_renderer::build_accesskit_tree(snapshot, i18n),
                        (width - f64::from(snapshot.width_dp)) * 0.5,
                    )
                };
                let mut targets = self.targets.borrow_mut();
                targets.clear();
                for (id, node) in &mut tree.nodes {
                    if let Some(mut rect) = node.bounds() {
                        rect.x0 = (rect.x0 + offset) * scale;
                        rect.x1 = (rect.x1 + offset) * scale;
                        rect.y0 *= scale;
                        rect.y1 *= scale;
                        node.set_bounds(rect);
                        for action in [Action::Click, Action::Focus, Action::SetValue] {
                            if node.supports_action(action) {
                                targets.push((
                                    *id,
                                    action,
                                    ((rect.x0 + rect.x1) * 0.5).round() as i32,
                                    ((rect.y0 + rect.y1) * 0.5).round() as i32,
                                ));
                            }
                        }
                    }
                }
                self.published.set(true);
                tree
            });
            if let Some(events) = events {
                events.raise();
            }
        }))
        .is_err()
        {
            self.published.set(false);
            super::diagnostic("Ollo: UIA update failed");
        }
    }

    pub fn actions(&self) -> impl Iterator<Item = (ActionRequest, i32, i32)> + '_ {
        self.requests.try_iter().filter_map(|request| {
            let (_, _, x, y) = self
                .targets
                .borrow()
                .iter()
                .find(|(id, action, ..)| *id == request.target_node && *action == request.action)
                .copied()?;
            Some((request, x, y))
        })
    }
}
