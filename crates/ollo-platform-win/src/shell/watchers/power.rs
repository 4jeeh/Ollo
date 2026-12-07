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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PowerReading {
    pub percent: u8,
    pub ac_line_status: u8,
}

impl PowerReading {
    pub(crate) fn from_status(status: SYSTEM_POWER_STATUS) -> Option<Self> {
        const NO_BATTERY: u8 = 128;
        // An unknown battery flag (255) includes NO_BATTERY; an unknown percentage is also 255.
        (status.BatteryFlag & NO_BATTERY == 0 && status.BatteryLifePercent <= 100).then_some(Self {
            percent: status.BatteryLifePercent,
            ac_line_status: status.ACLineStatus,
        })
    }
}

pub(crate) fn power_hud_percent(
    previous: Option<PowerReading>,
    current: Option<PowerReading>,
) -> Option<u8> {
    match (previous, current) {
        (Some(before), Some(after)) if before != after => Some(after.percent),
        _ => None,
    }
}

pub(super) struct Power {
    _registrations: [Option<Registration>; 2],
    reading: Option<PowerReading>,
}

impl Power {
    pub fn new(hwnd: HWND) -> Self {
        let reading = current_power();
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
            reading,
        }
    }

    pub fn changed(&mut self) -> Option<u8> {
        let previous = self.reading;
        self.reading = current_power();
        power_hud_percent(previous, self.reading)
    }
}

fn current_power() -> Option<PowerReading> {
    let mut status = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut status) }.ok()?;
    PowerReading::from_status(status)
}

struct Registration(HPOWERNOTIFY);

impl Drop for Registration {
    fn drop(&mut self) {
        let _ = unsafe { UnregisterPowerSettingNotification(self.0) };
    }
}
