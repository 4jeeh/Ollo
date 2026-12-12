use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use windows::Win32::Foundation::{E_POINTER, E_UNEXPECTED, HANDLE, PROPERTYKEY, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator,
    IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator, eCapture,
    eCommunications, eMultimedia, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance};
use windows::Win32::System::Threading::{INFINITE, SetEvent, WaitForMultipleObjects};
use windows::core::{Error, PCWSTR, implement};

use super::{Event, Latest, Worker};
use crate::shell::Apartment;

pub(super) fn start(volume: Latest) -> Option<Worker> {
    Worker::start("ollo-audio-volume", move |stop| {
        let _ = watch(stop, volume);
    })
}

fn watch(stop: HANDLE, volume: Latest) -> windows::core::Result<()> {
    let _apartment = Apartment::enter(COINIT_MULTITHREADED)?;
    let devices: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
    let changed = Arc::new(Event::new(false)?);
    let _devices = DeviceRegistration::new(&devices, changed.clone(), eRender).ok();

    loop {
        // With no active endpoint, wait for a new default device rather than polling.
        let _volume = VolumeRegistration::new(&devices, volume.clone()).ok();
        let result = unsafe { WaitForMultipleObjects(&[stop, changed.handle()], false, INFINITE) };
        if result.0 != WAIT_OBJECT_0.0 + 1 {
            return Ok(());
        }
    }
}

pub(super) struct DeviceRegistration<'a> {
    devices: &'a IMMDeviceEnumerator,
    callback: IMMNotificationClient,
}

impl<'a> DeviceRegistration<'a> {
    pub(super) fn new(
        devices: &'a IMMDeviceEnumerator,
        signal: Arc<Event>,
        flow: EDataFlow,
    ) -> windows::core::Result<Self> {
        let callback = DefaultDeviceCallback(signal, flow).into();
        unsafe { devices.RegisterEndpointNotificationCallback(&callback) }?;
        Ok(Self { devices, callback })
    }
}

impl Drop for DeviceRegistration<'_> {
    fn drop(&mut self) {
        let _ = unsafe {
            self.devices
                .UnregisterEndpointNotificationCallback(&self.callback)
        };
    }
}

#[implement(IMMNotificationClient)]
struct DefaultDeviceCallback(Arc<Event>, EDataFlow);

impl IMMNotificationClient_Impl for DefaultDeviceCallback_Impl {
    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        callback_boundary(|| {
            if flow == self.1
                && (role == eMultimedia || (flow == eCapture && role == eCommunications))
            {
                unsafe { SetEvent(self.0.handle()) }?;
            }
            Ok(())
        })
    }

    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        callback_boundary(|| Ok(()))
    }

    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
        callback_boundary(|| Ok(()))
    }

    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
        callback_boundary(|| Ok(()))
    }

    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> windows::core::Result<()> {
        callback_boundary(|| Ok(()))
    }
}

struct VolumeRegistration {
    endpoint: IAudioEndpointVolume,
    callback: IAudioEndpointVolumeCallback,
}

impl VolumeRegistration {
    fn new(devices: &IMMDeviceEnumerator, volume: Latest) -> windows::core::Result<Self> {
        let device = unsafe { devices.GetDefaultAudioEndpoint(eRender, eMultimedia) }?;
        let endpoint = unsafe { device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) }?;
        let callback = VolumeCallback(volume).into();
        unsafe { endpoint.RegisterControlChangeNotify(&callback) }?;
        Ok(Self { endpoint, callback })
    }
}

impl Drop for VolumeRegistration {
    fn drop(&mut self) {
        let _ = unsafe { self.endpoint.UnregisterControlChangeNotify(&self.callback) };
    }
}

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback(Latest);

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(
        &self,
        notification: *mut AUDIO_VOLUME_NOTIFICATION_DATA,
    ) -> windows::core::Result<()> {
        callback_boundary(|| {
            // SAFETY: WASAPI supplies the notification for the duration of OnNotify.
            let notification =
                unsafe { notification.as_ref() }.ok_or_else(|| Error::from_hresult(E_POINTER))?;
            let scalar = notification.fMasterVolume;
            if scalar.is_finite() {
                let percent = if notification.bMuted.as_bool() {
                    0
                } else {
                    (scalar.clamp(0.0, 1.0) * 100.0).round() as u8
                };
                self.0.publish(percent);
            }
            Ok(())
        })
    }
}

pub(super) fn callback_boundary(
    run: impl FnOnce() -> windows::core::Result<()>,
) -> windows::core::Result<()> {
    catch_unwind(AssertUnwindSafe(run)).map_err(|_| Error::from_hresult(E_UNEXPECTED))?
}
