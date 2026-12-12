use super::Event;
use std::{ptr, slice};
use windows::Win32::{
    Foundation::E_INVALIDARG,
    Media::{
        Audio::*,
        KernelStreaming::{KSDATAFORMAT_SUBTYPE_PCM, WAVE_FORMAT_EXTENSIBLE},
        Multimedia::{KSDATAFORMAT_SUBTYPE_IEEE_FLOAT, WAVE_FORMAT_IEEE_FLOAT},
    },
    System::Com::{CLSCTX_ALL, CoTaskMemFree},
};
use windows::core::{Error, Result};

pub(super) struct Capture {
    reader: IAudioCaptureClient,
    client: IAudioClient,
    stride: usize,
    rate: u32,
    float: bool,
    samples: Vec<f32>,
}

impl Capture {
    pub(super) fn open(devices: &IMMDeviceEnumerator, ready: &Event) -> Result<Self> {
        let device = unsafe { devices.GetDefaultAudioEndpoint(eRender, eMultimedia)? };
        let client: IAudioClient = unsafe { device.Activate(CLSCTX_ALL, None)? };
        let format = unsafe { client.GetMixFormat()? };
        if format.is_null() {
            return Err(Error::from_hresult(E_INVALIDARG));
        }
        // SAFETY: the mix format and any advertised extension live until CoTaskMemFree.
        let wave = unsafe { *format };
        let tag = u32::from(wave.wFormatTag);
        let subtype = if tag == WAVE_FORMAT_EXTENSIBLE && wave.cbSize >= 22 {
            Some(unsafe { (*format.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat })
        } else {
            None
        };
        let float =
            tag == WAVE_FORMAT_IEEE_FLOAT || subtype == Some(KSDATAFORMAT_SUBTYPE_IEEE_FLOAT);
        let pcm = tag == WAVE_FORMAT_PCM || subtype == Some(KSDATAFORMAT_SUBTYPE_PCM);
        let initialized = unsafe {
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                0,
                0,
                format,
                None,
            )
        };
        unsafe { CoTaskMemFree(Some(format.cast())) };
        initialized?;
        let stride = usize::from(wave.nBlockAlign);
        if !(float && wave.wBitsPerSample == 32 || pcm && wave.wBitsPerSample == 16)
            || wave.nChannels == 0
            || stride != usize::from(wave.nChannels) * usize::from(wave.wBitsPerSample / 8)
            || wave.nSamplesPerSec == 0
        {
            return Err(Error::from_hresult(E_INVALIDARG));
        }
        let reader = unsafe { client.GetService()? };
        unsafe {
            client.SetEventHandle(ready.handle())?;
            client.Start()?;
        }
        Ok(Self {
            reader,
            client,
            stride,
            rate: wave.nSamplesPerSec,
            float,
            samples: Vec::new(),
        })
    }

    pub(super) fn read(&mut self) -> Result<Option<[f32; 6]>> {
        self.samples.clear();
        while unsafe { self.reader.GetNextPacketSize()? } > 0 {
            let (mut data, mut frames, mut flags) = (ptr::null_mut(), 0, 0);
            unsafe {
                self.reader
                    .GetBuffer(&mut data, &mut frames, &mut flags, None, None)?
            };
            if frames == 0 {
                break;
            }
            if data.is_null() || flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                self.samples
                    .resize(self.samples.len() + frames as usize, 0.);
            } else {
                // SAFETY: WASAPI lends frames * nBlockAlign bytes until ReleaseBuffer.
                let bytes = unsafe { slice::from_raw_parts(data, frames as usize * self.stride) };
                for frame in bytes.chunks_exact(self.stride) {
                    let sample = if self.float {
                        frame
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .map(|b| f32::from_le_bytes(*b))
                            .sum::<f32>()
                            / (self.stride / 4) as f32
                    } else {
                        frame
                            .as_chunks::<2>()
                            .0
                            .iter()
                            .map(|b| f32::from(i16::from_le_bytes(*b)) / 32768.)
                            .sum::<f32>()
                            / (self.stride / 2) as f32
                    };
                    self.samples
                        .push(if sample.is_finite() { sample } else { 0. });
                }
            }
            unsafe { self.reader.ReleaseBuffer(frames)? };
        }
        if self.samples.is_empty() {
            return Ok(None);
        }
        Ok(Some(spectrum(&self.samples, self.rate)))
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}

// Goertzel recurrence. Align probes to packet bins so adjacent tones stay orthogonal.
fn spectrum(samples: &[f32], rate: u32) -> [f32; 6] {
    if samples.is_empty() {
        return [0.; 6];
    }
    [
        [60., 100., 140.],
        [200., 300., 400.],
        [500., 700., 900.],
        [1100., 1500., 2000.],
        [2500., 3200., 4200.],
        [5300., 7000., 9500.],
    ]
    .map(|probes| {
        let mut peak = 0f32;
        for hz in probes {
            if hz >= rate as f32 / 2. {
                continue;
            }
            let bin = (hz * samples.len() as f32 / rate as f32).round().max(1.);
            let coeff = 2. * (std::f32::consts::TAU * bin / samples.len() as f32).cos();
            let (mut a, mut b) = (0., 0.);
            for &sample in samples {
                (a, b) = (sample + coeff * a - b, a);
            }
            peak = peak.max(a * a + b * b - coeff * a * b);
        }
        (2. * peak.sqrt() / samples.len() as f32).clamp(0., 1.)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn silence_and_tones_separate_into_bounded_bands() {
        assert_eq!(spectrum(&[0.; 480], 48000), [0.; 6]);
        for (index, hz) in [100., 300., 700., 1500., 3200., 7000.]
            .into_iter()
            .enumerate()
        {
            let samples: Vec<_> = (0..480)
                .map(|n| (std::f32::consts::TAU * hz * n as f32 / 48000.).sin())
                .collect();
            let bands = spectrum(&samples, 48000);
            assert!(bands.iter().all(|x| (0.0..=1.0).contains(x)));
            assert!(bands[index] > 0.7);
            assert!(
                bands
                    .iter()
                    .enumerate()
                    .all(|(i, x)| i == index || *x < 0.2)
            );
        }
    }
}
