use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Registry::*;
use windows::Win32::System::Threading::{INFINITE, WaitForMultipleObjects};
use windows::core::{PCWSTR, PWSTR, w};

use super::{Event, Latest, Worker};

const CONSENT_STORE: PCWSTR =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore");

pub(super) fn start(sensors: Latest) -> Option<Worker> {
    Worker::start("ollo-privacy-registry", move |stop| watch(stop, &sensors))
}

fn watch(stop: HANDLE, sensors: &Latest) {
    let Ok(change) = Event::new(false) else {
        return;
    };
    let Some(store) = Key::open(HKEY_CURRENT_USER, CONSENT_STORE) else {
        return;
    };
    let mut previous = 0;
    loop {
        // Watch the parent subtree so deleting or recreating a capability key is observable.
        let result = unsafe {
            RegNotifyChangeKeyValue(
                store.0,
                true,
                REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET,
                Some(change.handle()),
                true,
            )
        };
        if result != ERROR_SUCCESS {
            break;
        }

        let mic = sensor_active(&store, w!("microphone"));
        let cam = sensor_active(&store, w!("webcam"));
        let current = u8::from(mic) | (u8::from(cam) << 1);
        if current != previous {
            sensors.publish(current);
            previous = current;
        }

        let result = unsafe { WaitForMultipleObjects(&[stop, change.handle()], false, INFINITE) };
        if result.0 != WAIT_OBJECT_0.0 + 1 {
            return;
        }
    }
    if previous != 0 {
        sensors.publish(0);
    }
}

fn sensor_active(store: &Key, name: PCWSTR) -> bool {
    let Some(sensor) = Key::open(store.0, name) else {
        return false;
    };
    sensor.active_clients()
        || Key::open(sensor.0, w!("NonPackaged")).is_some_and(|key| key.active_clients())
}

pub(crate) fn is_active(start: Option<u64>, stop: Option<u64>) -> bool {
    start.is_some_and(|start| start > 0) && stop == Some(0)
}

struct Key(HKEY);

impl Key {
    fn open(parent: HKEY, name: PCWSTR) -> Option<Self> {
        let mut key = HKEY::default();
        let status = unsafe { RegOpenKeyExW(parent, name, None, KEY_READ, &mut key) };
        (status == ERROR_SUCCESS).then(|| Self(key))
    }

    fn active_clients(&self) -> bool {
        // Win32 limits registry key names to 255 UTF-16 code units.
        let mut name = [0u16; 256];
        for index in 0.. {
            let mut len = name.len() as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    self.0,
                    index,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut len,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if status != ERROR_SUCCESS {
                return false;
            }
            let subkey = PCWSTR(name.as_ptr());
            if is_active(
                self.timestamp(subkey, w!("LastUsedTimeStart")),
                self.timestamp(subkey, w!("LastUsedTimeStop")),
            ) {
                return true;
            }
        }
        false
    }

    fn timestamp(&self, subkey: PCWSTR, name: PCWSTR) -> Option<u64> {
        let mut value = 0u64;
        let mut size = size_of::<u64>() as u32;
        let status = unsafe {
            RegGetValueW(
                self.0,
                subkey,
                name,
                RRF_RT_REG_QWORD,
                None,
                Some(std::ptr::from_mut(&mut value).cast()),
                Some(&mut size),
            )
        };
        (status == ERROR_SUCCESS && size == size_of::<u64>() as u32).then_some(value)
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        let _ = unsafe { RegCloseKey(self.0) };
    }
}
