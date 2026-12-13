use super::watchers::clipboard::Allocation;
use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use windows::Win32::Foundation::{
    DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, E_POINTER, E_UNEXPECTED,
    HWND, LPARAM, POINTL, S_OK, WPARAM,
};
use windows::Win32::System::Com::{
    DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows::Win32::System::Ole::*;
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::{
    DROPFILES, DragQueryFileW, HDROP, SHCreateDataObject, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, SW_SHOWNORMAL, WM_APP};
use windows::core::{BOOL, Error, HRESULT, PCWSTR, Ref, Result, implement, w};

pub(super) struct OleApartment;
impl OleApartment {
    pub fn enter() -> Result<Self> {
        unsafe { OleInitialize(None) }?;
        Ok(Self)
    }
}
impl Drop for OleApartment {
    fn drop(&mut self) {
        unsafe { OleUninitialize() };
    }
}

#[derive(Default)]
struct Inbox {
    slots: usize,
    count: u32,
    hover: Option<u32>,
    files: Vec<PathBuf>,
}

pub(super) struct Registration {
    hwnd: HWND,
    inbox: Arc<Mutex<Inbox>>,
}
impl Registration {
    pub fn register(hwnd: HWND) -> Result<Self> {
        let inbox = Arc::new(Mutex::new(Inbox::default()));
        let target: IDropTarget = Target {
            hwnd: hwnd.0 as usize,
            inbox: inbox.clone(),
        }
        .into();
        unsafe { RegisterDragDrop(hwnd, &target) }?;
        Ok(Self { hwnd, inbox })
    }
    pub fn capacity(&self, slots: usize) {
        self.inbox.lock().unwrap_or_else(|e| e.into_inner()).slots = slots;
    }
    pub fn take(&self) -> (Option<u32>, Vec<PathBuf>) {
        let mut inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
        (inbox.hover.take(), std::mem::take(&mut inbox.files))
    }
}
impl Drop for Registration {
    fn drop(&mut self) {
        let _ = unsafe { RevokeDragDrop(self.hwnd) };
    }
}

fn format() -> FORMATETC {
    FORMATETC {
        cfFormat: CF_HDROP.0,
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
        ..Default::default()
    }
}

struct Medium(STGMEDIUM);
impl Drop for Medium {
    fn drop(&mut self) {
        unsafe { ReleaseStgMedium(&mut self.0) };
    }
}
fn with_drop<T>(data: &IDataObject, read: impl FnOnce(HDROP) -> T) -> Option<T> {
    let medium = Medium(unsafe { data.GetData(&format()) }.ok()?);
    if medium.0.tymed != TYMED_HGLOBAL.0 as u32 {
        return None;
    }
    let handle = unsafe { medium.0.u.hGlobal };
    if handle.is_invalid() {
        return None;
    }
    Some(read(HDROP(handle.0)))
}
fn count(drop: HDROP) -> u32 {
    unsafe { DragQueryFileW(drop, u32::MAX, None) }
}
fn paths(drop: HDROP, slots: usize) -> Option<Vec<PathBuf>> {
    let n = count(drop);
    if n == 0 || n as usize > slots {
        return None;
    }
    (0..n)
        .map(|i| {
            let len = unsafe { DragQueryFileW(drop, i, None) };
            if !(1..=32767).contains(&len) {
                return None;
            }
            let mut buf = vec![0; len as usize + 1];
            if unsafe { DragQueryFileW(drop, i, Some(&mut buf)) } != len {
                return None;
            }
            let path = PathBuf::from(OsString::from_wide(&buf[..len as usize]));
            path.is_absolute().then_some(path)
        })
        .collect()
}

#[implement(IDropTarget)]
struct Target {
    hwnd: usize,
    inbox: Arc<Mutex<Inbox>>,
}

impl Target {
    fn update(&self, change: impl FnOnce(&mut Inbox)) -> Result<()> {
        let mut inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
        change(&mut inbox);
        inbox.hover = Some(inbox.count);
        drop(inbox);
        unsafe { PostMessageW(Some(HWND(self.hwnd as _)), WM_APP, WPARAM(0), LPARAM(0)) }
    }
    fn hover(&self, n: Option<u32>, effect: &mut DROPEFFECT) -> Result<()> {
        self.update(|inbox| {
            let count = n.unwrap_or(inbox.count);
            if count != 0 && count as usize <= inbox.slots && effect.contains(DROPEFFECT_COPY) {
                *effect = DROPEFFECT_COPY;
                inbox.count = count;
            } else {
                *effect = DROPEFFECT_NONE;
                inbox.count = 0;
            }
        })
    }
}

fn boundary<T>(run: impl FnOnce() -> Result<T>) -> Result<T> {
    catch_unwind(AssertUnwindSafe(run)).map_err(|_| Error::from_hresult(E_UNEXPECTED))?
}

impl IDropTarget_Impl for Target_Impl {
    fn DragEnter(
        &self,
        data: Ref<IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        boundary(|| {
            let effect = unsafe { effect.as_mut() }.ok_or(E_POINTER)?;
            let n = data.as_ref().and_then(|d| with_drop(d, count)).unwrap_or(0);
            self.hover(Some(n), effect)
        })
    }
    fn DragOver(&self, _: MODIFIERKEYS_FLAGS, _: &POINTL, effect: *mut DROPEFFECT) -> Result<()> {
        boundary(|| self.hover(None, unsafe { effect.as_mut() }.ok_or(E_POINTER)?))
    }
    fn DragLeave(&self) -> Result<()> {
        boundary(|| self.update(|inbox| inbox.count = 0))
    }
    fn Drop(
        &self,
        data: Ref<IDataObject>,
        _: MODIFIERKEYS_FLAGS,
        _: &POINTL,
        effect: *mut DROPEFFECT,
    ) -> Result<()> {
        boundary(|| {
            let effect = unsafe { effect.as_mut() }.ok_or(E_POINTER)?;
            let slots = self.inbox.lock().unwrap_or_else(|e| e.into_inner()).slots;
            let files = if effect.contains(DROPEFFECT_COPY) && slots > 0 {
                data.as_ref()
                    .and_then(|d| with_drop(d, |drop| paths(drop, slots)))
                    .flatten()
            } else {
                None
            };
            *effect = DROPEFFECT_NONE;
            self.update(|inbox| {
                inbox.count = 0;
                if let Some(files) = files
                    && files.len() <= inbox.slots
                {
                    inbox.slots -= files.len();
                    inbox.files.extend(files);
                    *effect = DROPEFFECT_COPY;
                }
            })
        })
    }
}

#[implement(IDropSource)]
struct Source;
impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        catch_unwind(|| {
            if escape.as_bool() {
                DRAGDROP_S_CANCEL
            } else if keys.contains(MK_LBUTTON) {
                S_OK
            } else {
                DRAGDROP_S_DROP
            }
        })
        .unwrap_or(DRAGDROP_S_CANCEL)
    }
    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        catch_unwind(|| DRAGDROP_S_USEDEFAULTCURSORS).unwrap_or(E_UNEXPECTED)
    }
}

fn data_object(path: &Path) -> Result<IDataObject> {
    let data: IDataObject = unsafe { SHCreateDataObject(None, None, None) }?;
    let header = DROPFILES {
        pFiles: size_of::<DROPFILES>() as u32,
        fWide: true.into(),
        ..Default::default()
    };
    let units: Vec<_> = path.as_os_str().encode_wide().chain([0, 0]).collect();
    let memory = Allocation::new(Some(header), &units)?;
    let medium = STGMEDIUM {
        tymed: TYMED_HGLOBAL.0 as u32,
        u: STGMEDIUM_0 { hGlobal: memory.0 },
        ..Default::default()
    };
    unsafe { data.SetData(&format(), &medium, true) }?;
    std::mem::forget(memory);
    Ok(data)
}

pub(super) fn export(path: &Path, drag: bool) {
    // The button may have been released during background path validation.
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAsyncKeyState(key: i32) -> i16;
    }
    const VK_LBUTTON: i32 = 1;
    if drag
        && unsafe { GetAsyncKeyState(VK_LBUTTON) } < 0
        && let Ok(data) = data_object(path)
    {
        let source: IDropSource = Source.into();
        let mut effect = DROPEFFECT_NONE;
        if unsafe { DoDragDrop(&data, &source, DROPEFFECT_COPY, &mut effect) }.is_ok() {
            return;
        }
    }
    let mut args = OsString::from("/select,\"");
    args.push(path);
    args.push("\"");
    let args: Vec<_> = args.encode_wide().chain([0]).collect();
    if unsafe {
        ShellExecuteW(
            None,
            None,
            w!("explorer.exe"),
            PCWSTR(args.as_ptr()),
            None,
            SW_SHOWNORMAL,
        )
    }
    .0 as usize
        <= 32
    {
        super::diagnostic("Ollo: shelf reveal failed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shell_data_object_round_trips_unicode_copy_only() -> Result<()> {
        let _ole = OleApartment::enter()?;
        let path = PathBuf::from(r"C:\shelf\日本語.txt");
        let data = data_object(&path)?;
        assert_eq!(with_drop(&data, |d| paths(d, 1)), Some(Some(vec![path])));
        assert_eq!(with_drop(&data, |d| paths(d, 0)), Some(None));
        let inbox = Arc::new(Mutex::new(Inbox {
            slots: 1,
            ..Default::default()
        }));
        let target: IDropTarget = Target {
            hwnd: 0,
            inbox: inbox.clone(),
        }
        .into();
        let mut effect = DROPEFFECT_MOVE | DROPEFFECT_COPY;
        unsafe { target.DragEnter(&data, MK_LBUTTON, POINTL::default(), &mut effect) }?;
        assert_eq!(effect, DROPEFFECT_COPY);
        assert_eq!(inbox.lock().unwrap().hover, Some(1));
        unsafe { target.DragLeave() }?;
        assert_eq!(inbox.lock().unwrap().hover, Some(0));
        unsafe {
            target.DragEnter(&data, MK_LBUTTON, POINTL::default(), &mut effect)?;
            target.DragOver(MK_LBUTTON, POINTL::default(), &mut effect)?;
            target.Drop(
                &data,
                MODIFIERKEYS_FLAGS::default(),
                POINTL::default(),
                &mut effect,
            )?;
        }
        let inbox = inbox.lock().unwrap();
        assert_eq!(inbox.hover, Some(0));
        assert_eq!(inbox.files.len(), 1);
        assert_eq!(inbox.slots, 0);
        Ok(())
    }
}
