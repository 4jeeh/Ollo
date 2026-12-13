use std::time::Instant;

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    KillTimer, SetTimer, USER_TIMER_MAXIMUM, USER_TIMER_MINIMUM,
};

use super::{Result, win32};

pub(super) const FRAME_TIMER_ID: usize = 1;
pub(super) const EXPIRY_TIMER_ID: usize = 2;
pub(super) const POMODORO_TIMER_ID: usize = 3;
const SECOND_MS: u32 = 1000;
const FRAME_MS: u32 = 16;

#[test]
fn animation_time_is_not_counted_twice() {
    let mut timers = Timers::new(HWND::default());
    timers.pomodoro = true;
    assert_eq!(timers.tick_delta(40, false), 40);
    assert_eq!(timers.tick_delta(0, true), 960);
    assert_eq!(timers.tick_delta(0, true), 1000);
    timers.pomodoro = false;
    assert_eq!(timers.tick_delta(0, true), 0);
}

pub(crate) fn expiry_delay(deadline_ms: Option<u64>, now_ms: u64) -> Option<u32> {
    deadline_ms.map(|deadline| {
        deadline
            .saturating_sub(now_ms)
            .clamp(u64::from(USER_TIMER_MINIMUM), u64::from(USER_TIMER_MAXIMUM)) as u32
    })
}

pub(super) struct Timers {
    hwnd: HWND,
    pub last_frame: Option<Instant>,
    pub expiry_deadline: Option<u64>,
    pub pomodoro: bool,
    frame_credit: u32,
}

impl Timers {
    pub fn new(hwnd: HWND) -> Self {
        Self {
            hwnd,
            last_frame: None,
            expiry_deadline: None,
            pomodoro: false,
            frame_credit: 0,
        }
    }

    // Core advances both the spring and the countdown on every Tick.
    pub fn tick_delta(&mut self, frame: u32, second: bool) -> u32 {
        if !self.pomodoro {
            return frame;
        }
        self.frame_credit = self.frame_credit.saturating_add(frame);
        if !second {
            return frame;
        }
        let remaining = SECOND_MS.saturating_sub(self.frame_credit);
        self.frame_credit = self.frame_credit.saturating_sub(SECOND_MS);
        frame + remaining
    }

    pub fn sync(
        &mut self,
        animating: bool,
        deadline: Option<u64>,
        now_ms: u64,
        running: bool,
    ) -> Result<()> {
        if running != self.pomodoro {
            if running {
                self.set(POMODORO_TIMER_ID, SECOND_MS)?;
            } else {
                self.kill(POMODORO_TIMER_ID)?;
            }
            self.pomodoro = running;
            self.frame_credit = 0;
        }
        match (self.last_frame.is_some(), animating) {
            (false, true) => {
                self.set(FRAME_TIMER_ID, FRAME_MS)?;
                self.last_frame = Some(Instant::now());
            }
            (true, false) => {
                self.kill(FRAME_TIMER_ID)?;
                self.last_frame = None;
            }
            _ => {}
        }

        if self.expiry_deadline != deadline {
            if let Some(delay) = expiry_delay(deadline, now_ms) {
                self.set(EXPIRY_TIMER_ID, delay)?;
                self.expiry_deadline = deadline;
            } else {
                self.take_expiry()?;
            }
        }
        Ok(())
    }

    pub fn frame_elapsed(&mut self) -> Option<u32> {
        let previous = self.last_frame.as_mut()?;
        let now = Instant::now();
        let elapsed = now.duration_since(*previous).as_millis().clamp(1, 50) as u32;
        *previous = now;
        Some(elapsed)
    }

    pub fn take_expiry(&mut self) -> Result<bool> {
        if self.expiry_deadline.is_none() {
            return Ok(false);
        }
        // Win32 window timers repeat unless killed; re-arm only from a fresh snapshot.
        self.kill(EXPIRY_TIMER_ID)?;
        self.expiry_deadline = None;
        Ok(true)
    }

    fn set(&self, id: usize, delay: u32) -> Result<()> {
        if unsafe { SetTimer(Some(self.hwnd), id, delay, None) } == 0 {
            return Err(win32("SetTimer", windows::core::Error::from_thread()));
        }
        Ok(())
    }

    fn kill(&self, id: usize) -> Result<()> {
        unsafe { KillTimer(Some(self.hwnd), id) }.map_err(|err| win32("KillTimer", err))
    }
}

impl Drop for Timers {
    fn drop(&mut self) {
        if self.pomodoro {
            let _ = self.kill(POMODORO_TIMER_ID);
        }
        if self.last_frame.is_some() {
            let _ = self.kill(FRAME_TIMER_ID);
        }
        let _ = self.take_expiry();
    }
}
