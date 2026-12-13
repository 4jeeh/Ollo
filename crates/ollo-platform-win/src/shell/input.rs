use super::{Result, win32};
use crate::hit_test::StagePoint;
use ollo_core::{AppAction, PetIntensity, features::MAX_ASSISTANT_PROMPT_BYTES};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::*;

pub(super) fn style(hwnd: HWND, open: bool) -> Result<()> {
    let old = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) };
    let mask = WS_EX_NOACTIVATE.0 as isize;
    let new = if open { old & !mask } else { old | mask };
    if new == old {
        return Ok(());
    }
    unsafe {
        if SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new) == 0
            && GetWindowLongPtrW(hwnd, GWL_EXSTYLE) != new
        {
            return Err(win32(
                "SetWindowLongPtrW",
                windows::core::Error::from_thread(),
            ));
        }
        SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .map_err(|e| win32("SetWindowPos (input)", e))
    }
}

fn append(text: &mut String, pending: &mut Option<u16>, unit: u16) {
    if (0xd800..=0xdbff).contains(&unit) {
        *pending = Some(unit);
        return;
    }
    for ch in char::decode_utf16(pending.take().into_iter().chain([unit])).flatten() {
        if !ch.is_control() && text.len() + ch.len_utf8() <= MAX_ASSISTANT_PROMPT_BYTES {
            text.push(ch);
        }
    }
}

#[derive(Default)]
pub(super) struct Editor {
    pub draft: String,
    pub pending: Option<u16>,
}

impl Editor {
    pub fn edit(&mut self, unit: Option<u16>) -> Option<AppAction> {
        let before = self.draft.len();
        if let Some(unit) = unit {
            append(&mut self.draft, &mut self.pending, unit);
        } else {
            self.pending = None;
            self.draft.pop();
        }
        (before != self.draft.len()).then(|| AppAction::SetAssistantInputText(self.draft.clone()))
    }
}

#[derive(Default)]
pub(super) struct Pointer {
    hovered: bool,
    pub tracking: bool,
    gaze: Option<(f32, f32)>,
    last: Option<StagePoint>,
    distance: f64,
    pressed: bool,
    cancelled: bool,
}

impl Pointer {
    pub fn down(&mut self, p: Option<StagePoint>) {
        self.last = p;
        self.distance = 0.;
        self.pressed = p.is_some();
        self.cancelled = false;
    }

    pub fn up(&mut self) -> bool {
        self.pressed = false;
        self.last = None;
        std::mem::take(&mut self.cancelled)
    }

    pub fn motion(
        &mut self,
        hovered: bool,
        point: Option<StagePoint>,
        now_ms: u64,
        mut send: impl FnMut(AppAction),
    ) {
        if self.hovered != hovered {
            self.hovered = hovered;
            send(AppAction::SetPointerHover { hovered, now_ms });
        }
        let gaze = point.map(|p| p.gaze);
        let moved = match (self.gaze, gaze) {
            (Some((x, y)), Some((a, b))) => (x - a).hypot(y - b) >= 0.04,
            _ => self.gaze != gaze,
        };
        if moved {
            self.gaze = gaze;
            let (x_norm, y_norm) = gaze.unwrap_or_default();
            send(AppAction::SetMascotGaze { x_norm, y_norm });
        }
        if self.pressed && !self.cancelled {
            if let (Some(prev), Some(p)) = (self.last, point) {
                self.last = point;
                self.distance += (p.x - prev.x).hypot(p.y - prev.y);
                if self.distance >= 24. {
                    self.cancelled = true;
                    send(AppAction::PetMascotWithIntensity {
                        intensity: PetIntensity::Rub,
                        now_ms,
                    });
                }
            } else {
                self.cancelled = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rub_counts_path_once_and_suppresses_release() {
        let mut pointer = Pointer::default();
        let point = |x| {
            Some(StagePoint {
                x,
                y: 0.,
                gaze: (x as f32 / 100., 0.),
            })
        };
        pointer.down(point(0.));
        let mut actions = Vec::new();
        for x in [0., 1., 12., 0., 30.] {
            pointer.motion(false, point(x), 41, |a| actions.push(a));
        }
        assert!(pointer.up());
        assert_eq!(actions.len(), 5);
        assert!(matches!(
            actions[3],
            AppAction::PetMascotWithIntensity {
                intensity: PetIntensity::Rub,
                now_ms: 41
            }
        ));
    }

    #[test]
    fn utf16_edits_preserve_scalars_and_limit_bytes() {
        let mut pending = None;
        let mut text = "x".repeat(124);
        for unit in "\n🦊é".encode_utf16() {
            append(&mut text, &mut pending, unit);
        }
        assert_eq!(text.len(), 128);
        assert_eq!(text.pop(), Some('🦊'));
        for unit in [0xdc00, 0xd800, b'Z' as u16] {
            append(&mut text, &mut pending, unit);
        }
        assert!(text.ends_with('Z'));
    }
}
