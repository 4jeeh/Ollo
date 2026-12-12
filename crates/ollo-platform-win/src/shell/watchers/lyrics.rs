use super::{Event, audio::callback_boundary};
use ollo_core::features::{
    LRCLIB_MAX_RESPONSE_BYTES, LRCLIB_TIMEOUT_MS, LrcCache, LrcQuery, LyricsDocument,
};
use std::{
    ffi::c_void,
    ptr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use windows::Win32::{
    Networking::WinHttp::*,
    System::Threading::{INFINITE, SetEvent},
};
use windows::core::{HSTRING, w};

#[derive(Default)]
pub(super) struct Lyrics {
    key: Option<String>,
    cache: LrcCache,
    pending: Option<Request>,
}

impl Lyrics {
    pub(super) fn select(&mut self, query: Option<LrcQuery>, ready: &Arc<Event>) {
        let key = query.as_ref().map(LrcQuery::cache_key);
        if key == self.key {
            return;
        }
        self.pending = None; // Closing the request cancels any outstanding async read.
        self.key = key;
        if let (Some(key), Some(query)) = (&self.key, query)
            && self.cache.get(key).is_none()
        {
            self.pending = Request::start(query, ready.clone());
        }
    }

    pub(super) fn document(&self) -> Option<&LyricsDocument> {
        self.cache.peek(self.key.as_ref()?)?.as_ref()
    }

    pub(super) fn timeout(&self) -> u32 {
        self.pending.as_ref().map_or(INFINITE, |r| {
            r.deadline
                .saturating_duration_since(Instant::now())
                .as_nanos()
                .div_ceil(1_000_000) as u32
        })
    }

    pub(super) fn advance(&mut self) {
        let Some(mut request) = self.pending.take() else {
            return;
        };
        if Instant::now() >= request.deadline {
            return;
        }
        match request.advance() {
            Some(Completion::Pending) => self.pending = Some(request),
            Some(Completion::Done(doc)) => {
                if let Some(key) = &self.key {
                    self.cache.insert(key.clone(), doc);
                }
            }
            None => {}
        }
    }
}

enum Completion {
    Pending,
    Done(Option<LyricsDocument>),
}

struct Http(*mut c_void);
impl Http {
    fn new(handle: *mut c_void) -> Option<Self> {
        (!handle.is_null()).then(|| Self(handle))
    }
}
impl Drop for Http {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

struct Request {
    handle: Http,
    _connection: Http,
    _session: Http,
    context: Arc<Context>,
    deadline: Instant,
    body: Vec<u8>,
}

struct Context {
    signal: Arc<Event>,
    status: Mutex<Option<(u32, usize)>>,
    // Address remains stable until HANDLE_CLOSING, including after cancellation.
    buffer: Mutex<Box<[u8; 8192]>>,
}

unsafe extern "system" fn completed(
    _: *mut c_void,
    context: usize,
    status: u32,
    _: *mut c_void,
    len: u32,
) {
    let _ = callback_boundary(|| {
        if context == 0 {
            return Ok(());
        }
        // SAFETY: WinHTTP owns one strong reference through its final callback.
        let raw = context as *const Context;
        if status == WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING {
            drop(unsafe { Arc::from_raw(raw) });
        } else {
            let state = unsafe { &*raw };
            if let Ok(mut slot) = state.status.lock() {
                *slot = Some((status, len as usize));
            }
            unsafe { SetEvent(state.signal.handle())? };
        }
        Ok(())
    });
}

impl Request {
    fn start(query: LrcQuery, signal: Arc<Event>) -> Option<Self> {
        let url = query.build_lrclib_url()?;
        let path = HSTRING::from(url.strip_prefix("https://lrclib.net")?);
        let timeout = LRCLIB_TIMEOUT_MS as i32;
        let deadline = Instant::now() + Duration::from_millis(u64::from(LRCLIB_TIMEOUT_MS));
        let context = Arc::new(Context {
            signal,
            status: Mutex::default(),
            buffer: Mutex::new(Box::new([0; 8192])),
        });
        unsafe {
            let session = Http::new(WinHttpOpen(
                w!("Ollo/0.1"),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                None,
                None,
                WINHTTP_FLAG_ASYNC,
            ))?;
            WinHttpSetTimeouts(session.0, timeout, timeout, timeout, timeout).ok()?;
            let connection = Http::new(WinHttpConnect(session.0, w!("lrclib.net"), 443, 0))?;
            let handle = Http::new(WinHttpOpenRequest(
                connection.0,
                w!("GET"),
                &path,
                None,
                None,
                ptr::null(),
                WINHTTP_FLAG_SECURE,
            ))?;
            WinHttpSetOption(
                Some(handle.0),
                WINHTTP_OPTION_DISABLE_FEATURE,
                Some(&WINHTTP_DISABLE_REDIRECTS.to_ne_bytes()),
            )
            .ok()?;
            let flags = WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING
                | WINHTTP_CALLBACK_STATUS_REQUEST_ERROR
                | WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE
                | WINHTTP_CALLBACK_STATUS_READ_COMPLETE
                | WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE;
            if WinHttpSetStatusCallback(handle.0, Some(completed), flags, 0).is_some() {
                return None;
            }
            let raw = Arc::into_raw(context.clone());
            if WinHttpSetOption(
                Some(handle.0),
                WINHTTP_OPTION_CONTEXT_VALUE,
                Some(&(raw as usize).to_ne_bytes()),
            )
            .is_err()
            {
                drop(Arc::from_raw(raw));
                return None;
            }
            WinHttpSendRequest(handle.0, None, None, 0, 0, raw as usize).ok()?;
            Some(Self {
                handle,
                _connection: connection,
                _session: session,
                context,
                deadline,
                body: Vec::new(),
            })
        }
    }

    fn advance(&mut self) -> Option<Completion> {
        let Some((status, len)) = self.context.status.lock().ok()?.take() else {
            return Some(Completion::Pending);
        };
        match status {
            WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE => {
                unsafe { WinHttpReceiveResponse(self.handle.0, ptr::null_mut()) }.ok()?;
                return Some(Completion::Pending);
            }
            WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE => {
                let mut code = 0u32;
                let mut size = 4;
                unsafe {
                    WinHttpQueryHeaders(
                        self.handle.0,
                        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                        None,
                        Some(ptr::from_mut(&mut code).cast()),
                        &mut size,
                        ptr::null_mut(),
                    )
                }
                .ok()?;
                match code {
                    200 => {}
                    404 => return Some(Completion::Done(None)),
                    _ => return None,
                }
            }
            WINHTTP_CALLBACK_STATUS_READ_COMPLETE => {
                if len == 0 {
                    return Some(Completion::Done(
                        LyricsDocument::parse_lrclib_json(&self.body).ok(),
                    ));
                }
                append(&mut self.body, self.context.buffer.lock().ok()?.get(..len)?)?;
            }
            _ => return None,
        }
        // A single read is outstanding. Only READ_COMPLETE permits accessing the buffer again.
        let mut buffer = self.context.buffer.lock().ok()?;
        let count = buffer
            .len()
            .min(LRCLIB_MAX_RESPONSE_BYTES + 1 - self.body.len());
        unsafe {
            WinHttpReadData(
                self.handle.0,
                buffer.as_mut_ptr().cast(),
                count as u32,
                ptr::null_mut(),
            )
        }
        .ok()?;
        Some(Completion::Pending)
    }
}

fn append(body: &mut Vec<u8>, chunk: &[u8]) -> Option<()> {
    if chunk.len() > LRCLIB_MAX_RESPONSE_BYTES.saturating_sub(body.len()) {
        return None;
    }
    body.extend_from_slice(chunk);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollo_core::MediaSnapshot;

    #[test]
    fn rejects_oversized_chunk_without_growing_body() {
        let mut bytes = vec![0; LRCLIB_MAX_RESPONSE_BYTES - 2];
        assert_eq!(append(&mut bytes, &[1, 2, 3]), None);
        assert_eq!(append(&mut bytes, &[1, 2]), Some(()));
        assert_eq!(append(&mut bytes, &[3]), None);
        assert_eq!(bytes.len(), LRCLIB_MAX_RESPONSE_BYTES);
    }

    #[test]
    fn cache_hits_and_negative_entries_leave_no_request_or_deadline() -> windows::core::Result<()> {
        let signal = Arc::new(Event::new(false)?);
        let mut lyrics = Lyrics::default();
        let mut track = MediaSnapshot {
            title: " Song ".into(),
            artist: " Artist ".into(),
            ..Default::default()
        };
        lyrics.cache.insert("artist|song|".into(), None);
        lyrics.cache.insert(
            "artist|second|".into(),
            Some(LyricsDocument {
                plain_first_line: Some("line".into()),
                ..Default::default()
            }),
        );
        for (title, line) in [
            (" Song ", None),
            ("SONG", None),
            ("second", Some("line")),
            ("song", None),
            ("", None),
        ] {
            track.title = title.into();
            lyrics.select(LrcQuery::from_media(&track), &signal);
            assert_eq!(lyrics.document().and_then(|d| d.active_line(0, 0)), line);
            assert!(lyrics.pending.is_none());
            assert_eq!(lyrics.timeout(), INFINITE);
        }
        Ok(())
    }
}
