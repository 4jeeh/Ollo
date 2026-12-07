use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::System::Power::{
    GetSystemPowerStatus, HPOWERNOTIFY, POWERBROADCAST_SETTING, RegisterPowerSettingNotification,
    SYSTEM_POWER_STATUS, UnregisterPowerSettingNotification,
};
use windows::Win32::System::SystemServices::{
    GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DEVICE_NOTIFY_WINDOW_HANDLE, PBT_POWERSETTINGCHANGE,
};

pub(in crate::shell) unsafe fn power_setting_changed(wp: WPARAM, lp: LPARAM) -> bool {
    if wp.0 != PBT_POWERSETTINGCHANGE as usize || lp.0 == 0 {
        return false;
    }
    let setting = lp.0 as *const POWERBROADCAST_SETTING;
    // SAFETY: PBT_POWERSETTINGCHANGE supplies the fixed header for the duration of the message.
    let guid = unsafe { (*setting).PowerSetting };
    guid == GUID_BATTERY_PERCENTAGE_REMAINING || guid == GUID_ACDC_POWER_SOURCE
}

pub(super) struct Power {
    _registrations: [Option<Registration>; 2],
    percent: Option<u8>,
}

impl Power {
    pub fn new(hwnd: HWND) -> Self {
        let percent = battery_percent();
        let registrations =
            [GUID_BATTERY_PERCENTAGE_REMAINING, GUID_ACDC_POWER_SOURCE].map(|guid| {
                unsafe {
                    RegisterPowerSettingNotification(
                        HANDLE(hwnd.0),
                        &guid,
                        DEVICE_NOTIFY_WINDOW_HANDLE,
                    )
                }
                .ok()
                .map(Registration)
            });
        Self {
            _registrations: registrations,
            percent,
        }
    }

    pub fn changed(&mut self) -> Option<u8> {
        let previous = self.percent;
        self.percent = battery_percent();
        match (previous, self.percent) {
            (Some(before), Some(after)) if before != after => Some(after),
            _ => None,
        }
    }
}

fn battery_percent() -> Option<u8> {
    const NO_BATTERY: u8 = 128;
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    // An unknown battery flag (255) includes NO_BATTERY; an unknown percentage is also 255.
    (status.BatteryFlag & NO_BATTERY == 0 && status.BatteryLifePercent <= 100)
        .then_some(status.BatteryLifePercent)
}

struct Registration(HPOWERNOTIFY);

impl Drop for Registration {
    fn drop(&mut self) {
        let _ = unsafe { UnregisterPowerSettingNotification(self.0) };
    }
}
