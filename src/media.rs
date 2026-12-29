use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;
use windows::{
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Win32::System::WinRT::*,
    core::Result,
};

#[derive(Clone, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

fn session(manager: &Manager, command: u8) -> Result<Track> {
    let session = manager.GetCurrentSession()?;
    let success = match command {
        1 => session.TrySkipPreviousAsync()?.join()?,
        2 => session.TryTogglePlayPauseAsync()?.join()?,
        3 => session.TrySkipNextAsync()?.join()?,
        _ => true,
    };
    if !success {
        return Err(windows::core::Error::from(
            windows::Win32::Foundation::E_FAIL,
        ));
    }
    let meta = session.TryGetMediaPropertiesAsync()?.join()?;
    Ok(Track {
        title: meta.Title()?.to_string_lossy(),
        artist: meta.Artist()?.to_string_lossy(),
        playing: session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing,
    })
}

pub fn start() -> (Sender<u8>, Receiver<(Track, bool)>) {
    let (send, commands) = mpsc::channel();
    let (updates, receive) = mpsc::channel();
    std::thread::spawn(move || {
        // Keep all WinRT operations on the same MTA thread, away from GPUI.
        if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
            return;
        }
        if let Ok(manager) = Manager::RequestAsync().and_then(|op| op.join()) {
            let mut action = 0;
            let mut last = Track::default();
            loop {
                let result = session(&manager, action);
                let failed = action != 0 && result.is_err();
                let track = if failed {
                    last.clone()
                } else {
                    result.unwrap_or_default()
                };
                if track != last || failed {
                    last = track.clone();
                    if updates.send((track, failed)).is_err() {
                        break;
                    }
                }
                action = match commands.recv_timeout(Duration::from_secs(2)) {
                    Ok(n) => n,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    _ => 0,
                };
            }
        }
        unsafe { RoUninitialize() };
    });
    (send, receive)
}
