use super::{
    Event, Updates,
    audio::{DeviceRegistration, callback_boundary},
    loopback::Capture,
    lyrics::Lyrics,
};
use ollo_core::{
    MediaCommand, MediaSnapshot,
    features::{LrcQuery, LyricsDocument},
};
use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};
use windows::{
    Foundation::TypedEventHandler,
    Media::Control::{
        GlobalSystemMediaTransportControlsSession as Session,
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionMediaProperties as Properties,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
        Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eRender},
        System::{
            Com::{CLSCTX_ALL, CoCreateInstance},
            Threading::{INFINITE, SetEvent, WaitForMultipleObjects},
            WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
        },
    },
    core::{Result, RuntimeType},
};

struct Runtime;
impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}

fn handler<S: RuntimeType + 'static, A: RuntimeType + 'static>(
    signal: &Arc<Event>,
) -> TypedEventHandler<S, A> {
    let signal = signal.clone();
    TypedEventHandler::new(move |_, _| callback_boundary(|| unsafe { SetEvent(signal.handle()) }))
}

struct ManagerWatch(Manager, i64);
impl Drop for ManagerWatch {
    fn drop(&mut self) {
        let _ = self.0.RemoveCurrentSessionChanged(self.1);
    }
}

struct Subscription {
    session: Session,
    metadata: Option<i64>,
    playback: Option<i64>,
    timeline: Option<i64>,
}

impl Subscription {
    fn new(session: Session, metadata: &Arc<Event>, state: &Arc<Event>) -> Result<Self> {
        let mut this = Self {
            session,
            metadata: None,
            playback: None,
            timeline: None,
        };
        this.metadata = Some(this.session.MediaPropertiesChanged(&handler(metadata))?);
        this.playback = Some(this.session.PlaybackInfoChanged(&handler(state))?);
        this.timeline = Some(this.session.TimelinePropertiesChanged(&handler(state))?);
        Ok(this)
    }
}
impl Drop for Subscription {
    fn drop(&mut self) {
        if let Some(t) = self.metadata {
            let _ = self.session.RemoveMediaPropertiesChanged(t);
        }
        if let Some(t) = self.playback {
            let _ = self.session.RemovePlaybackInfoChanged(t);
        }
        if let Some(t) = self.timeline {
            let _ = self.session.RemoveTimelinePropertiesChanged(t);
        }
    }
}

fn request_properties(
    session: &Session,
    ready: &Arc<Event>,
) -> Result<Receiver<Option<Properties>>> {
    let (tx, rx) = mpsc::sync_channel(1);
    let ready = ready.clone();
    session.TryGetMediaPropertiesAsync()?.when(move |result| {
        let _ = callback_boundary(|| {
            if tx.try_send(result.ok()).is_ok() {
                unsafe { SetEvent(ready.handle())? };
            }
            Ok(())
        });
    })?;
    Ok(rx)
}

fn execute(session: &Session, command: MediaCommand, state: &Arc<Event>) -> Result<()> {
    let operation = match command {
        MediaCommand::PlayPause => session.TryTogglePlayPauseAsync(),
        MediaCommand::Next => session.TrySkipNextAsync(),
        MediaCommand::Previous => session.TrySkipPreviousAsync(),
    }?;
    let state = state.clone();
    operation.when(move |result| {
        let _ = callback_boundary(|| {
            if result? {
                unsafe { SetEvent(state.handle())? };
            }
            Ok(())
        });
    })
}

fn progress(base: &MediaSnapshot, elapsed: u64, doc: Option<&LyricsDocument>) -> MediaSnapshot {
    let mut frame = base.clone();
    if frame.is_playing {
        frame.position_ms = frame.position_ms.saturating_add(elapsed);
    } else {
        frame.spectrum_bands = [0.; 6];
    }
    if frame.duration_ms != 0 {
        frame.position_ms = frame.position_ms.min(frame.duration_ms);
    }
    frame.lyric_line = doc
        .and_then(|d| d.active_line(frame.position_ms, 0))
        .map(str::to_owned);
    frame
}

#[derive(Default)]
struct Playback {
    base: MediaSnapshot,
    anchor: Option<Instant>,
    timeline: Option<(i64, i64)>,
    rate: f64,
}

impl Playback {
    fn elapsed(&self) -> u64 {
        self.anchor.map_or(0, |t| {
            (t.elapsed().as_secs_f64() * 1000. * self.rate) as u64
        })
    }

    fn refresh(&mut self, session: &Session) {
        let info = session.GetPlaybackInfo().ok();
        let playing = info.as_ref().and_then(|i| i.PlaybackStatus().ok()) == Some(Status::Playing);
        let rate = info
            .and_then(|i| i.PlaybackRate().ok()?.Value().ok())
            .filter(|rate| rate.is_finite() && *rate > 0.)
            .unwrap_or(1.);
        let mut position = self.base.position_ms.saturating_add(self.elapsed());
        if let Ok(line) = session.GetTimelineProperties() {
            let start = line.StartTime().unwrap_or_default().Duration;
            let end = line.EndTime().unwrap_or_default().Duration;
            self.base.duration_ms = end.saturating_sub(start).max(0) as u64 / 10000;
            if let Ok(pos) = line.Position() {
                let stamp = line.LastUpdatedTime().unwrap_or_default().UniversalTime;
                if self.timeline != Some((pos.Duration, stamp)) {
                    self.timeline = Some((pos.Duration, stamp));
                    position = pos.Duration.saturating_sub(start).max(0) as u64 / 10000;
                }
            }
        }
        self.base.position_ms = position;
        self.base.is_playing = playing;
        self.rate = rate;
        self.anchor = playing.then(Instant::now);
    }
}

pub(super) fn watch(
    stop: HANDLE,
    commands: HANDLE,
    rx: Receiver<MediaCommand>,
    out: Updates<MediaSnapshot>,
) -> Result<()> {
    out.publish(None);
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let _runtime = Runtime;
    let current = Arc::new(Event::new(false)?);
    let request = Manager::RequestAsync()?;
    let (tx, manager) = mpsc::sync_channel(1);
    let ready = current.clone();
    request.when(move |result| {
        let _ = callback_boundary(|| {
            if tx.try_send(result).is_ok() {
                unsafe { SetEvent(ready.handle())? };
            }
            Ok(())
        });
    })?;
    if unsafe { WaitForMultipleObjects(&[stop, current.handle()], false, INFINITE) }.0
        != WAIT_OBJECT_0.0 + 1
    {
        let _ = request.Cancel();
        return Ok(());
    }
    let Ok(manager) = manager.try_recv() else {
        return Ok(());
    };
    let manager = manager?;
    let token = manager.CurrentSessionChanged(&handler(&current))?;
    let manager = ManagerWatch(manager, token);
    let metadata = Arc::new(Event::new(false)?);
    let state = Arc::new(Event::new(false)?);
    let properties = Arc::new(Event::new(false)?);
    let device = Arc::new(Event::new(false)?);
    let audio = Event::new(false)?;
    let network = Arc::new(Event::new(false)?);
    let devices: Option<IMMDeviceEnumerator> =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.ok();
    let _registration = devices
        .as_ref()
        .and_then(|d| DeviceRegistration::new(d, device.clone(), eRender).ok());
    let handles = [
        stop,
        current.handle(),
        state.handle(),
        metadata.handle(),
        properties.handle(),
        commands,
        device.handle(),
        network.handle(),
        audio.handle(),
    ];
    let mut lyrics = Lyrics::default();
    loop {
        // Never forward a command queued for the previous player into a new session.
        rx.try_iter().for_each(drop);
        let subscription = manager
            .0
            .GetCurrentSession()
            .and_then(|s| Subscription::new(s, &metadata, &state))
            .ok();
        let Some(sub) = subscription else {
            lyrics.select(None, &network);
            out.publish(None);
            let wait = unsafe { WaitForMultipleObjects(&handles[..2], false, INFINITE) };
            if wait.0 != WAIT_OBJECT_0.0 + 1 {
                return Ok(());
            }
            continue;
        };
        let session = &sub.session;
        let mut playback = Playback::default();
        playback.base.source_app = session
            .SourceAppUserModelId()
            .unwrap_or_default()
            .to_string_lossy();
        let mut pending = request_properties(session, &properties).ok();
        let mut capture = None;
        let mut next_frame = Instant::now();
        let mut refresh = true;
        let mut reopen = true;
        let mut publish = true;
        loop {
            if refresh {
                let was_playing = playback.base.is_playing;
                playback.refresh(session);
                reopen |= was_playing != playback.base.is_playing;
                if pending.is_none() {
                    lyrics.select(LrcQuery::from_media(&playback.base), &network);
                }
                refresh = false;
                publish = true;
            }
            if reopen {
                capture = None;
                playback.base.spectrum_bands = [0.; 6];
                if playback.base.is_playing {
                    capture = devices.as_ref().and_then(|d| Capture::open(d, &audio).ok());
                }
                reopen = false;
            }
            if lyrics.timeout() == 0 {
                lyrics.advance();
                publish = true;
            }
            let playing = playback.base.is_playing;
            if publish || (playing && Instant::now() >= next_frame) {
                out.publish(Some(progress(
                    &playback.base,
                    playback.elapsed(),
                    if pending.is_none() {
                        lyrics.document()
                    } else {
                        None
                    },
                )));
                next_frame = Instant::now()
                    + Duration::from_millis(if capture.is_some() { 33 } else { 200 });
                publish = false;
            }
            let frame_timeout = if playing {
                next_frame
                    .saturating_duration_since(Instant::now())
                    .as_millis() as u32
                    + 1
            } else {
                INFINITE
            };
            let wait = unsafe {
                WaitForMultipleObjects(&handles, false, frame_timeout.min(lyrics.timeout()))
            };
            if wait == WAIT_TIMEOUT {
                continue;
            }
            match wait.0 - WAIT_OBJECT_0.0 {
                1 => break,
                2 => refresh = true,
                3 => {
                    pending = request_properties(session, &properties).ok();
                    playback.base.title.clear();
                    playback.base.artist.clear();
                    playback.base.album.clear();
                    refresh = true;
                }
                4 => {
                    if let Some(result) = pending.as_ref().and_then(|r| r.try_recv().ok()) {
                        pending = None;
                        if let Some(p) = result {
                            playback.base.title = p.Title().unwrap_or_default().to_string_lossy();
                            playback.base.artist = p.Artist().unwrap_or_default().to_string_lossy();
                            playback.base.album =
                                p.AlbumTitle().unwrap_or_default().to_string_lossy();
                        }
                        refresh = true;
                    }
                }
                5 => {
                    for command in rx.try_iter() {
                        let _ = execute(session, command, &state);
                    }
                }
                6 => reopen = true,
                7 => {
                    lyrics.advance();
                    publish = true;
                }
                8 => {
                    if let Some(stream) = &mut capture {
                        match stream.read() {
                            Ok(bands) => playback.base.spectrum_bands = bands,
                            Err(_) => {
                                capture = None;
                                playback.base.spectrum_bands = [0.; 6];
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_freezes_at_pause_and_clamps_to_duration()
    -> std::result::Result<(), ollo_core::OlloError> {
        let doc = LyricsDocument::parse_lrclib_json(
            br#"{"syncedLyrics":"[00:00.00]first\n[00:01.00]next"}"#,
        )?;
        let mut track = MediaSnapshot {
            position_ms: 900,
            duration_ms: 1100,
            is_playing: true,
            ..Default::default()
        };
        let frame = progress(&track, 500, Some(&doc));
        assert_eq!(frame.position_ms, 1100);
        assert_eq!(frame.lyric_line.as_deref(), Some("next"));
        track.is_playing = false;
        track.spectrum_bands = [1.; 6];
        let paused = progress(&track, 500, Some(&doc));
        assert_eq!(paused.position_ms, 900);
        assert_eq!(paused.lyric_line.as_deref(), Some("first"));
        assert_eq!(paused.spectrum_bands, [0.; 6]);
        Ok(())
    }
}
