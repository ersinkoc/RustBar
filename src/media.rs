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

#[derive(Clone, Default)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub elapsed: u64,
    pub duration: u64,
    pub art: Option<std::sync::Arc<gpui::RenderImage>>,
    pub accent: Option<u32>,
}

/// Prefer coherent saturated midtones to letterboxing and bright text.
fn palette(pixels: &image::RgbaImage) -> u32 {
    let mut bins = [[0u64; 4]; 512];
    for pixel in pixels.pixels() {
        let [r, g, b, a] = pixel.0;
        if a < 100 {
            continue;
        }
        let hi = r.max(g).max(b);
        let lo = r.min(g).min(b);
        if hi < 30 || lo > 235 {
            continue;
        }
        let score = u64::from(hi - lo) + 12;
        let bin =
            &mut bins[usize::from(r >> 5) * 64 + usize::from(g >> 5) * 8 + usize::from(b >> 5)];
        for (sum, c) in bin.iter_mut().zip([r, g, b]) {
            *sum += u64::from(c) * score
        }
        bin[3] += score
    }
    let best = bins.iter().max_by_key(|x| x[3]).unwrap();
    if best[3] == 0 {
        return 0x403859;
    }
    best[..3]
        .iter()
        .fold(0, |acc, c| (acc << 8) | ((c / best[3]) as u32 / 2 + 12))
}
#[test]
fn album_palette_ignores_black_borders() {
    let mut pixels = image::RgbaImage::from_pixel(100, 100, image::Rgba([0, 0, 0, 255]));
    pixels.put_pixel(1, 1, image::Rgba([220, 40, 120, 255]));
    assert_eq!(palette(&pixels), 0x7a2048)
}
fn cover(
    meta: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Option<(std::sync::Arc<gpui::RenderImage>, u32)> {
    let stream = meta.Thumbnail().ok()?.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()?;
    if !(1..=4_194_304).contains(&size) {
        return None;
    }
    let reader =
        windows::Storage::Streams::DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?)
            .ok()?;
    if reader.LoadAsync(size as u32).ok()?.join().ok()? != size as u32 {
        return None;
    }
    let mut bytes = vec![0; size as usize];
    reader.ReadBytes(&mut bytes).ok()?;
    let mut decoder = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(80 * 1024 * 1024);
    decoder.limits(limits);
    let mut pixels = decoder.decode().ok()?.thumbnail(240, 240).to_rgba8();
    let color = palette(&pixels);
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2)
    }
    Some((
        std::sync::Arc::new(gpui::RenderImage::new([image::Frame::new(pixels)])),
        color,
    ))
}
#[derive(Clone, Copy)]
pub enum Command {
    Transport(u8),
    Seek(f32),
}

fn position(start: i64, end: i64, fraction: f32) -> Option<i64> {
    if end <= start || !fraction.is_finite() {
        return None;
    }
    let span = i128::from(end) - i128::from(start);
    let offset = (span as f64 * f64::from(fraction.clamp(0., 1.))).round() as i128;
    Some((i128::from(start) + offset.clamp(0, span)) as i64)
}

fn session(manager: &Manager, command: Command, last: &Track) -> Result<Track> {
    let session = manager.GetCurrentSession()?;
    let success = match command {
        Command::Transport(1) => session.TrySkipPreviousAsync()?.join()?,
        Command::Transport(2) => session.TryTogglePlayPauseAsync()?.join()?,
        Command::Transport(3) => session.TrySkipNextAsync()?.join()?,
        Command::Transport(command @ (4 | 5)) => {
            let line = session.GetTimelineProperties()?;
            let delta = if command == 4 {
                -100_000_000
            } else {
                100_000_000
            };
            let start = line.StartTime()?.duration;
            let end = line.EndTime()?.duration;
            end > start
                && session
                    .TryChangePlaybackPositionAsync(
                        line.Position()?
                            .duration
                            .saturating_add(delta)
                            .clamp(start, end),
                    )?
                    .join()?
        }
        Command::Seek(fraction) => {
            let meta = session.TryGetMediaPropertiesAsync()?.join()?;
            let line = session.GetTimelineProperties()?;
            let start = line.StartTime()?.duration;
            let end = line.EndTime()?.duration;
            if last.title.is_empty()
                || last.duration == 0
                || meta.Title()?.to_string_lossy() != last.title
                || meta.Artist()?.to_string_lossy() != last.artist
                || end.saturating_sub(start).max(0) as u64 / 10_000_000 != last.duration
            {
                false
            } else if let Some(target) = position(start, end, fraction) {
                session.TryChangePlaybackPositionAsync(target)?.join()?
            } else {
                false
            }
        }
        _ => true,
    };
    if !success {
        return Err(windows::core::Error::from(
            windows::Win32::Foundation::E_FAIL,
        ));
    }
    let meta = session.TryGetMediaPropertiesAsync()?.join()?;
    let title = meta.Title()?.to_string_lossy();
    let artist = meta.Artist()?.to_string_lossy();
    let (art, accent) = if title == last.title && artist == last.artist {
        (last.art.clone(), last.accent)
    } else if let Some((pic, color)) = cover(&meta) {
        (Some(pic), Some(color))
    } else {
        (None, None)
    };
    let (elapsed, duration) = session
        .GetTimelineProperties()
        .ok()
        .and_then(|line| {
            let start = line.StartTime().ok()?.duration;
            let secs = |v: i64| v.saturating_sub(start).max(0) as u64 / 10_000_000;
            Some((
                secs(line.Position().ok()?.duration),
                secs(line.EndTime().ok()?.duration),
            ))
        })
        .unwrap_or_default();
    Ok(Track {
        title,
        artist,
        art,
        accent,
        elapsed,
        duration,
        playing: session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing,
    })
}

pub fn start() -> (Sender<Command>, Receiver<(Track, bool)>) {
    let (send, commands) = mpsc::channel();
    let (updates, receive) = mpsc::channel();
    std::thread::spawn(move || {
        // Keep all WinRT operations on the same MTA thread, away from GPUI.
        if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
            return;
        }
        if let Ok(manager) = Manager::RequestAsync().and_then(|op| op.join()) {
            let mut action = Command::Transport(0);
            let mut last = Track::default();
            loop {
                let result = session(&manager, action, &last);
                let failed = !matches!(action, Command::Transport(0)) && result.is_err();
                let track = if failed {
                    last.clone()
                } else {
                    result.unwrap_or_default()
                };
                if track.title != last.title
                    || track.artist != last.artist
                    || track.playing != last.playing
                    || track.elapsed != last.elapsed
                    || track.duration != last.duration
                    || failed
                {
                    last = track.clone();
                    if updates.send((track, failed)).is_err() {
                        break;
                    }
                }
                action = match commands.recv_timeout(Duration::from_secs(2)) {
                    Ok(n) => n,
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    _ => Command::Transport(0),
                };
            }
        }
        unsafe { RoUninitialize() };
    });
    (send, receive)
}

#[test]
fn seek_uses_session_range() {
    assert_eq!(position(500, 1500, 0.25), Some(750));
    assert_eq!(position(-500, 500, -1.), Some(-500));
    assert_eq!(position(-500, 500, 2.), Some(500));
    assert_eq!(position(i64::MIN, i64::MAX, 1.), Some(i64::MAX));
    assert!(position(1, 1, 0.).is_none());
    assert!(position(10, 9, 0.5).is_none());
    assert!(position(0, 10, f32::NAN).is_none());
}
