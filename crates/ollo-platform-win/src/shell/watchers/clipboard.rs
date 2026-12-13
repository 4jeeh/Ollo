use ollo_core::{AppAction, features::MAX_CLIPBOARD_ENTRY_BYTES};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::core::{Error, Result, w};

const TEXT: u32 = CF_UNICODETEXT.0 as u32;

pub(in crate::shell) struct Clipboard {
    hwnd: HWND,
    exclude: u32,
    history: u32,
    own_sequence: u32,
}

impl Clipboard {
    pub fn listen(hwnd: HWND) -> Result<Self> {
        let exclude =
            unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
        let history = unsafe { RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory")) };
        if exclude == 0 || history == 0 {
            return Err(Error::from_thread());
        }
        unsafe { AddClipboardFormatListener(hwnd) }?;
        Ok(Self {
            hwnd,
            exclude,
            history,
            own_sequence: 0,
        })
    }

    pub fn read(&self, privacy: bool, now_ms: u64) -> Option<AppAction> {
        let _open = Open::new(self.hwnd).ok()?;
        let seq = unsafe { GetClipboardSequenceNumber() };
        if (seq != 0 && seq == self.own_sequence)
            || unsafe { IsClipboardFormatAvailable(TEXT) }.is_err()
        {
            return None;
        }
        let sensitive = privacy
            || unsafe { IsClipboardFormatAvailable(self.exclude) }.is_ok()
            || (unsafe { IsClipboardFormatAvailable(self.history) }.is_ok()
                && read_format(self.history, |bytes| bytes.starts_with(&1u32.to_le_bytes()))
                    != Some(true));
        capture(sensitive, now_ms, || read_format(TEXT, decode).flatten())
    }

    pub fn write(&mut self, text: &str) -> Result<()> {
        let units: Vec<_> = text.encode_utf16().chain([0]).collect();
        let memory = Allocation::new(None, &units)?;
        let _open = Open::new(self.hwnd)?;
        unsafe {
            EmptyClipboard()?;
            SetClipboardData(TEXT, Some(HANDLE(memory.0.0)))?;
            std::mem::forget(memory);
            self.own_sequence = GetClipboardSequenceNumber();
        }
        Ok(())
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        let _ = unsafe { RemoveClipboardFormatListener(self.hwnd) };
    }
}

fn capture(
    sensitive: bool,
    now_ms: u64,
    read: impl FnOnce() -> Option<String>,
) -> Option<AppAction> {
    // Core drops empty strings; use a nonempty sentinel that is never displayed.
    let text = if sensitive { "*".into() } else { read()? };
    Some(AppAction::PushClipboardEntry {
        text,
        sensitive,
        now_ms,
    })
}

fn decode(bytes: &[u8]) -> Option<String> {
    let mut units = Vec::new();
    for pair in bytes
        .as_chunks::<2>()
        .0
        .iter()
        .take(MAX_CLIPBOARD_ENTRY_BYTES + 1)
    {
        let unit = u16::from_le_bytes(*pair);
        if unit == 0 {
            return String::from_utf16(&units)
                .ok()
                .filter(|s| s.len() <= MAX_CLIPBOARD_ENTRY_BYTES);
        }
        units.push(unit);
    }
    None
}

struct Open;
impl Open {
    fn new(hwnd: HWND) -> Result<Self> {
        unsafe { OpenClipboard(Some(hwnd)) }?;
        Ok(Self)
    }
}
impl Drop for Open {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

struct Lock(HGLOBAL, *mut u8);
impl Lock {
    fn new(handle: HGLOBAL) -> Result<Self> {
        let ptr = unsafe { GlobalLock(handle) }.cast::<u8>();
        if ptr.is_null() {
            return Err(Error::from_thread());
        }
        Ok(Self(handle, ptr))
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        let _ = unsafe { GlobalUnlock(self.0) };
    }
}

fn read_format<T>(format: u32, read: impl FnOnce(&[u8]) -> T) -> Option<T> {
    let handle = HGLOBAL(unsafe { GetClipboardData(format) }.ok()?.0);
    let lock = Lock::new(handle).ok()?;
    let size = unsafe { GlobalSize(handle) }.min((MAX_CLIPBOARD_ENTRY_BYTES + 1) * 2);
    // SAFETY: the clipboard stays open and HGLOBAL locked throughout the read.
    Some(read(unsafe { std::slice::from_raw_parts(lock.1, size) }))
}

pub(in crate::shell) struct Allocation(pub HGLOBAL);
impl Allocation {
    pub fn new(
        header: Option<windows::Win32::UI::Shell::DROPFILES>,
        units: &[u16],
    ) -> Result<Self> {
        let offset = header.as_ref().map_or(0, std::mem::size_of_val);
        let len = std::mem::size_of_val(units);
        let memory = Self(unsafe { GlobalAlloc(GMEM_MOVEABLE, offset + len) }?);
        let lock = Lock::new(memory.0)?;
        if let Some(header) = header {
            unsafe {
                lock.1
                    .cast::<windows::Win32::UI::Shell::DROPFILES>()
                    .write_unaligned(header)
            };
        }
        unsafe { std::ptr::copy_nonoverlapping(units.as_ptr().cast(), lock.1.add(offset), len) };
        Ok(memory)
    }
}
impl Drop for Allocation {
    fn drop(&mut self) {
        let _ = unsafe { GlobalFree(Some(self.0)) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn excluded_formats_never_read_or_copy_payload() {
        let mut state = ollo_core::OlloAppState::default();
        state.dispatch(capture(true, 1, || panic!("payload read")).unwrap());
        let entry = &state.snapshot().clipboard[0];
        assert!(entry.redacted && entry.text.is_none());
        state.dispatch(AppAction::CopyClipboardEntry { id: entry.id });
        assert!(state.take_clipboard_requests().is_empty());
        state.dispatch(capture(false, 2, || decode(&[65, 0, 0, 0])).unwrap());
        state.dispatch(AppAction::CopyClipboardEntry {
            id: state.snapshot().clipboard[0].id,
        });
        assert_eq!(state.take_clipboard_requests(), ["A"]);
        assert_eq!(decode(&[65, 0]), None);
    }
}
