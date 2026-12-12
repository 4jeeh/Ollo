use super::{
    Event, Updates,
    audio::{DeviceRegistration, callback_boundary},
};
use crate::shell::Apartment;
use ollo_core::CallSnapshot;
use std::{
    ptr,
    sync::{Arc, mpsc::Receiver},
    time::Instant,
};
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
    Media::Audio::{Endpoints::IAudioEndpointVolume, *},
    System::{
        Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance},
        Threading::{
            INFINITE, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
            QueryFullProcessImageNameW, SetEvent, WaitForMultipleObjects,
        },
    },
};
use windows::core::{BOOL, GUID, Interface, PCWSTR, PWSTR, Ref, Result, implement};

fn meeting(image: &str) -> Option<&'static str> {
    let name = image.rsplit(['\\', '/']).next()?.to_ascii_lowercase();
    Some(match name.as_str() {
        "ms-teams.exe" | "teams.exe" => "Teams",
        "zoom.exe" | "cpthost.exe" => "Zoom",
        "discord.exe" | "discordptb.exe" | "discordcanary.exe" => "Discord",
        "slack.exe" => "Slack",
        "webex.exe" | "ciscocollabhost.exe" | "webexmta.exe" => "Webex",
        "skype.exe" | "lync.exe" => "Skype",
        "whatsapp.exe" => "WhatsApp",
        "chrome.exe" => "Chrome",
        "msedge.exe" => "Edge",
        "firefox.exe" => "Firefox",
        "brave.exe" => "Brave",
        _ => return None,
    })
}

fn process_name(pid: u32) -> Option<&'static str> {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let result = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        )
    };
    let _ = unsafe { CloseHandle(handle) };
    result.ok()?;
    meeting(&String::from_utf16_lossy(path.get(..len as usize)?))
}

struct Sessions {
    manager: IAudioSessionManager2,
    created: IAudioSessionNotification,
    changed: IAudioSessionEvents,
    controls: Vec<IAudioSessionControl>,
    volume: IAudioEndpointVolume,
}

impl Sessions {
    fn open(devices: &IMMDeviceEnumerator, signal: Arc<Event>) -> Result<Self> {
        let device = unsafe {
            devices
                .GetDefaultAudioEndpoint(eCapture, eCommunications)
                .or_else(|_| devices.GetDefaultAudioEndpoint(eCapture, eMultimedia))?
        };
        let manager: IAudioSessionManager2 = unsafe { device.Activate(CLSCTX_ALL, None)? };
        let volume = unsafe { device.Activate(CLSCTX_ALL, None)? };
        let created = SessionEvents(signal.clone()).into();
        let changed = SessionEvents(signal).into();
        unsafe { manager.RegisterSessionNotification(&created) }?;
        let mut this = Self {
            manager,
            created,
            changed,
            controls: Vec::new(),
            volume,
        };
        let list = unsafe { this.manager.GetSessionEnumerator()? };
        for i in 0..unsafe { list.GetCount()? } {
            if let Ok(control) = unsafe { list.GetSession(i) }
                && unsafe { control.RegisterAudioSessionNotification(&this.changed) }.is_ok()
            {
                this.controls.push(control);
            }
        }
        Ok(this)
    }

    fn active(&self) -> Option<(u32, &'static str)> {
        self.controls.iter().find_map(|control| {
            if unsafe { control.GetState() }.ok()? != AudioSessionStateActive {
                return None;
            }
            let id =
                unsafe { control.cast::<IAudioSessionControl2>().ok()?.GetProcessId() }.ok()?;
            Some((id, process_name(id)?))
        })
    }
}

impl Drop for Sessions {
    fn drop(&mut self) {
        let _ = unsafe { self.manager.UnregisterSessionNotification(&self.created) };
        for control in &self.controls {
            let _ = unsafe { control.UnregisterAudioSessionNotification(&self.changed) };
        }
    }
}

pub(super) fn watch(
    stop: HANDLE,
    commands: HANDLE,
    rx: Receiver<bool>,
    out: Updates<CallSnapshot>,
) -> Result<()> {
    let _apartment = Apartment::enter(COINIT_MULTITHREADED)?;
    let devices: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)? };
    let signal = Arc::new(Event::new(false)?);
    let _devices = DeviceRegistration::new(&devices, signal.clone(), eCapture).ok();
    let mut previous = None;
    let mut published_active = false;
    let mut start = Instant::now();
    loop {
        let sessions = Sessions::open(&devices, signal.clone()).ok();
        let active = sessions.as_ref().and_then(Sessions::active);
        if active != previous {
            start = Instant::now();
            previous = active;
        }
        loop {
            let call = active.map(|(_, name)| {
                let muted = sessions
                    .as_ref()
                    .and_then(|s| unsafe { s.volume.GetMute() }.ok())
                    .is_some_and(BOOL::as_bool);
                CallSnapshot {
                    caller: name.into(),
                    elapsed_secs: start.elapsed().as_secs() as u32,
                    muted,
                }
            });
            let timeout = if call.is_some() {
                1000 - start.elapsed().subsec_millis()
            } else {
                INFINITE
            };
            if call.is_some() || published_active {
                published_active = call.is_some();
                out.publish(call);
            }
            let result = unsafe {
                WaitForMultipleObjects(&[stop, signal.handle(), commands], false, timeout)
            };
            if result == WAIT_TIMEOUT {
                continue;
            }
            if result.0 == WAIT_OBJECT_0.0 + 1 {
                break;
            }
            if result.0 != WAIT_OBJECT_0.0 + 2 {
                return Ok(());
            }
            if let Some(muted) = rx.try_iter().last()
                && let Some(ref sessions) = sessions
                && active.is_some()
                && active == sessions.active()
            {
                let _ = unsafe { sessions.volume.SetMute(muted, ptr::null()) };
            }
        }
    }
}

#[implement(IAudioSessionNotification, IAudioSessionEvents)]
struct SessionEvents(Arc<Event>);

impl IAudioSessionNotification_Impl for SessionEvents_Impl {
    fn OnSessionCreated(&self, _: Ref<IAudioSessionControl>) -> Result<()> {
        callback_boundary(|| unsafe { SetEvent(self.0.handle()) })
    }
}

impl IAudioSessionEvents_Impl for SessionEvents_Impl {
    fn OnStateChanged(&self, _: AudioSessionState) -> Result<()> {
        callback_boundary(|| unsafe { SetEvent(self.0.handle()) })
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> Result<()> {
        callback_boundary(|| unsafe { SetEvent(self.0.handle()) })
    }
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        callback_boundary(|| Ok(()))
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        callback_boundary(|| Ok(()))
    }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> Result<()> {
        callback_boundary(|| Ok(()))
    }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> Result<()> {
        callback_boundary(|| Ok(()))
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> Result<()> {
        callback_boundary(|| Ok(()))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn matches_only_known_capture_process_images() {
        assert_eq!(super::meeting(r"C:\Apps\MS-Teams.EXE"), Some("Teams"));
        assert_eq!(super::meeting("chrome.exe"), Some("Chrome"));
        assert_eq!(super::meeting("zoom.exe.bak"), None);
        assert_eq!(super::meeting("mydiscord.exe"), None);
        assert_eq!(super::meeting("recorder.exe"), None);
    }
}
