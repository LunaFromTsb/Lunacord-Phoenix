//! Bounded, silent GIF/video previews for the message archive. Decode off the UI thread;
//! reuse a small set of PNG sources because Phoenix's image element only draws stills.
use base64::Engine as _;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

struct Clip {
    frames: Vec<(u64, Arc<str>)>,
    duration: u64,
    start: Instant,
}
struct Slot {
    clip: Option<Clip>,
    seen: Instant,
}
type Cache = HashMap<String, Slot>;
fn cache() -> &'static Mutex<Cache> {
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

/// Returns the current frame, starting one bounded background decode on first use.
pub fn frame(url: &str) -> Option<Arc<str>> {
    let path = if url.starts_with("https://") {
        url.split('?').next().unwrap_or(url).to_ascii_lowercase()
    } else {
        String::new()
    };
    if !path.ends_with(".mp4")
        && !path.ends_with(".gif")
        && !url.starts_with("data:image/gif;base64,")
    {
        return None;
    }
    if !url.starts_with("data:image/gif;base64,") && !crate::video_window::allowed(url) {
        return None;
    }
    let mut clips = cache().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(slot) = clips.get_mut(url) {
        slot.seen = Instant::now();
        let clip = slot.clip.as_ref()?;
        let time = clip.start.elapsed().as_millis() as u64 % clip.duration.max(1);
        return clip
            .frames
            .iter()
            .rev()
            .find(|(at, _)| *at <= time)
            .map(|(_, image)| image.clone());
    }
    // A process-wide budget prevents scrolling through many GIFs retaining unlimited frames.
    if clips.len() >= 8 {
        let victim = clips
            .iter()
            .filter(|(_, slot)| slot.seen.elapsed() > Duration::from_secs(20))
            .min_by_key(|(_, slot)| slot.seen)
            .map(|(url, _)| url.clone());
        clips.remove(&victim?);
    }
    clips.insert(
        url.to_owned(),
        Slot {
            clip: None,
            seen: Instant::now(),
        },
    );
    let url = url.to_owned();
    let _ = std::thread::Builder::new()
        .name("lunacord-archive-animation".into())
        .spawn(move || {
            let result = load(&url);
            match result {
                Ok(clip) => {
                    if let Some(slot) = cache()
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .get_mut(&url)
                    {
                        slot.clip = Some(clip);
                    }
                }
                Err(error) => {
                    crate::log::Logger::from_env().log(&format!("archive animation: {error}"))
                }
            }
        });
    None
}

fn png_frame(image: image::RgbaImage) -> Result<Arc<str>, String> {
    let image = image::DynamicImage::ImageRgba8(image).thumbnail(320, 320);
    let mut bytes = std::io::Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes.into_inner())
    )
    .into())
}

fn load(url: &str) -> Result<Clip, String> {
    use std::io::Read;
    const LIMIT: usize = 16 * 1024 * 1024;
    let bytes = if let Some(encoded) = url.strip_prefix("data:image/gif;base64,") {
        if encoded.len() > LIMIT {
            return Err("GIF exceeds size limit".into());
        }
        base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|e| e.to_string())?
    } else {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(15)))
            .max_redirects(0)
            .proxy(None)
            .build()
            .into();
        let mut response = agent
            .get(url)
            .call()
            .or_else(|error| {
                // Old Discord proxy URLs can expire while the provider's source still exists.
                // Only retry Klipy's exact CDN, never an arbitrary embedded URL.
                if let Some((_, path)) = url.split_once("/https/static.klipy.com/") {
                    agent.get(format!("https://static.klipy.com/{path}")).call()
                } else {
                    Err(error)
                }
            })
            .map_err(|e| e.to_string())?;
        let mut bytes = Vec::new();
        response
            .body_mut()
            .as_reader()
            .take((LIMIT + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > LIMIT {
            return Err("animation exceeds size limit".into());
        }
        bytes
    };
    if bytes.starts_with(b"GIF8") {
        use image::{AnimationDecoder, ImageDecoder};
        let mut decoder = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(bytes))
            .map_err(|e| e.to_string())?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(32 * 1024 * 1024);
        decoder.set_limits(limits).map_err(|e| e.to_string())?;
        let mut frames = Vec::new();
        let mut duration = 0;
        let mut budget = 0;
        for frame in decoder.into_frames().take(90) {
            let frame = frame.map_err(|e| e.to_string())?;
            let (num, den) = frame.delay().numer_denom_ms();
            let delay = (u64::from(num) / u64::from(den.max(1))).max(20);
            let png = png_frame(frame.into_buffer())?;
            budget += png.len();
            if budget > 16 * 1024 * 1024 {
                break;
            }
            frames.push((duration, png));
            duration += delay;
            if duration >= 12000 {
                break;
            }
        }
        return finish(frames, duration);
    }
    #[cfg(windows)]
    {
        windows_video(&bytes)
    }
    #[cfg(not(windows))]
    {
        Err("video previews require Windows".into())
    }
}
fn finish(frames: Vec<(u64, Arc<str>)>, duration: u64) -> Result<Clip, String> {
    if frames.is_empty() {
        return Err("animation has no decoded frames".into());
    }
    Ok(Clip {
        frames,
        duration: duration.max(1),
        start: Instant::now(),
    })
}

#[cfg(windows)]
fn windows_video(bytes: &[u8]) -> Result<Clip, String> {
    use std::io::Write;
    use windows::{
        Win32::{Media::MediaFoundation::*, System::Com::*},
        core::PCWSTR,
    };
    struct Temp(std::path::PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let path = std::env::temp_dir().join(format!(
        "lunacord-clip-{}-{}.mp4",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let temp = Temp(path);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp.0)
        .map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    drop(file);
    let path: Vec<u16> = temp.0.as_os_str().encode_wide().chain(Some(0)).collect();
    use std::os::windows::ffi::OsStrExt;
    // SAFETY: COM and Media Foundation are initialized on this dedicated worker. All COM
    // objects and media buffers remain on this thread; buffer lengths are checked before reads.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        struct Runtime;
        impl Drop for Runtime {
            fn drop(&mut self) {
                // SAFETY: balances the successful startup on this worker, after COM objects drop.
                unsafe {
                    let _ = MFShutdown();
                    CoUninitialize();
                }
            }
        }
        if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
            CoUninitialize();
            return Err(e.to_string());
        }
        let _runtime = Runtime;
        let mut attrs = None;
        MFCreateAttributes(&mut attrs, 1).map_err(|e| e.to_string())?;
        let attrs = attrs.ok_or("no media attributes")?;
        attrs
            .SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)
            .map_err(|e| e.to_string())?;
        let reader = MFCreateSourceReaderFromURL(PCWSTR(path.as_ptr()), &attrs)
            .map_err(|e| e.to_string())?;
        let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        reader
            .SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)
            .map_err(|e| e.to_string())?;
        reader
            .SetStreamSelection(stream, true)
            .map_err(|e| e.to_string())?;
        let media = MFCreateMediaType().map_err(|e| e.to_string())?;
        media
            .SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
            .map_err(|e| e.to_string())?;
        media
            .SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)
            .map_err(|e| e.to_string())?;
        reader
            .SetCurrentMediaType(stream, None, &media)
            .map_err(|e| e.to_string())?;
        let mut frames = Vec::new();
        let mut next = 0;
        let mut budget = 0;
        let mut duration = 0;
        for _ in 0..720 {
            let mut flags = 0;
            let mut timestamp = 0;
            let mut sample = None;
            reader
                .ReadSample(
                    stream,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut timestamp),
                    Some(&mut sample),
                )
                .map_err(|e| e.to_string())?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                break;
            }
            let time = (timestamp.max(0) / 10000) as u64;
            duration = time + 80;
            if time >= 12000 || frames.len() >= 90 {
                break;
            }
            if time < next {
                continue;
            }
            let Some(sample) = sample else {
                continue;
            };
            let media = reader
                .GetCurrentMediaType(stream)
                .map_err(|e| e.to_string())?;
            let size = media
                .GetUINT64(&MF_MT_FRAME_SIZE)
                .map_err(|e| e.to_string())?;
            let (width, height) = ((size >> 32) as u32, size as u32);
            if width == 0 || height == 0 || width > 2048 || height > 2048 {
                return Err("video dimensions exceed preview limit".into());
            }
            let stride = media.GetUINT32(&MF_MT_DEFAULT_STRIDE).unwrap_or(width * 4) as i32;
            let pitch = stride.unsigned_abs() as usize;
            if pitch < (width * 4) as usize || pitch > 16384 {
                return Err("invalid video stride".into());
            }
            if media.GetGUID(&MF_MT_SUBTYPE).map_err(|e| e.to_string())? != MFVideoFormat_RGB32 {
                return Err("unsupported decoded video format".into());
            }
            let buffer = sample
                .ConvertToContiguousBuffer()
                .map_err(|e| e.to_string())?;
            let mut ptr = std::ptr::null_mut();
            let mut len = 0;
            buffer
                .Lock(&mut ptr, None, Some(&mut len))
                .map_err(|e| e.to_string())?;
            if ptr.is_null() || (len as usize) < pitch * height as usize {
                let _ = buffer.Unlock();
                return Err("short video frame".into());
            }
            let data = std::slice::from_raw_parts(ptr, len as usize);
            let mut pixels = Vec::with_capacity((width * height * 4) as usize);
            for y in 0..height as usize {
                let y = if stride < 0 {
                    height as usize - 1 - y
                } else {
                    y
                };
                for p in data[y * pitch..y * pitch + width as usize * 4].as_chunks::<4>().0 {
                    pixels.extend_from_slice(&[p[2], p[1], p[0], 255]);
                }
            }
            buffer.Unlock().map_err(|e| e.to_string())?;
            let image =
                image::RgbaImage::from_raw(width, height, pixels).ok_or("invalid video pixels")?;
            let png = png_frame(image)?;
            budget += png.len();
            if budget > 16 * 1024 * 1024 {
                break;
            }
            frames.push((time, png));
            next = time + 80;
        }
        finish(frames, duration)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn animated_gif_keeps_distinct_frames_and_delays() {
        let mut bytes = Vec::new();
        {
            let mut encoder = image::codecs::gif::GifEncoder::new(&mut bytes);
            for color in [[255, 0, 0, 255], [0, 0, 255, 255]] {
                encoder
                    .encode_frame(image::Frame::from_parts(
                        image::RgbaImage::from_pixel(2, 2, image::Rgba(color)),
                        0,
                        0,
                        image::Delay::from_numer_denom_ms(100, 1),
                    ))
                    .unwrap();
            }
        }
        let clip = load(&format!(
            "data:image/gif;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        ))
        .unwrap();
        assert_eq!(clip.frames.len(), 2);
        assert_ne!(clip.frames[0].1, clip.frames[1].1);
        assert_eq!(clip.frames[1].0, 100);
        assert_eq!(clip.duration, 200);
    }
    #[test]
    #[cfg(windows)]
    #[ignore = "requires LOCAL_KLIPY_CLIP pointing to an MP4 fixture; no network is used"]
    fn local_klipy_video_has_multiple_distinct_frames() {
        let bytes =
            std::fs::read(std::env::var("LOCAL_KLIPY_CLIP").expect("local fixture path")).unwrap();
        let clip = windows_video(&bytes).unwrap();
        assert!(clip.frames.len() > 1);
        assert!(
            clip.frames
                .windows(2)
                .any(|frames| frames[0].1 != frames[1].1)
        );
        assert!(
            clip.frames
                .windows(2)
                .all(|frames| frames[0].0 < frames[1].0)
        );
        assert!(clip.duration > 0);
    }
}
