//! StartupSplash: branding substituted only inside the native welcome replay.
//! No renderer, preference file, shader or timer is replaced. PNG loading is done on the
//! worker before installation. The client owns and frees every buffer passed to its decoder.

use crate::{
    hook::{Hook, HookSet},
    hooks::{ProcessMemory, abi::Memory, element::SharedString},
    log::Logger,
};
use phoecord_sigs::locate::startup_splash::{StartupSplash, TITLE_KEY};
use std::{
    cell::Cell,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

type TitleFn = unsafe extern "C-unwind" fn(usize, usize, usize, u64, usize) -> usize;
type ImageFn = unsafe extern "C-unwind" fn(u8, usize) -> usize;
type PlayFn = unsafe extern "C-unwind" fn(u32, u32, usize, usize);
const DEFAULT_LOGO: &[u8] = include_bytes!("../../assets/startup-logo.png");
const MAX_LOGO: usize = 4 * 1024 * 1024;

thread_local! { static BRANDING: Cell<bool> = const { Cell::new(false) }; }
static STATE: OnceLock<State> = OnceLock::new();
static REQUESTED: AtomicBool = AtomicBool::new(false);

struct State {
    title: &'static str,
    logo: Vec<u8>,
    original_title: Arc<Hook>,
    original_image: Arc<Hook>,
    original_play: Arc<Hook>,
    play: PlayFn,
    alloc: usize,
    dealloc: usize,
    logo_len: usize,
}

struct Scope(bool);
impl Scope {
    fn enter() -> Self {
        Self(BRANDING.replace(true))
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        BRANDING.set(self.0);
    }
}

unsafe extern "C-unwind" fn replay(at_tag: u32, at_bits: u32, window: usize, app: usize) {
    let state = STATE
        .get()
        .expect("splash hooks published before installation");
    let _scope = Scope::enter();
    // SAFETY: native replay's exact Option<f32>, Window and App arguments are forwarded.
    // The scope also covers the client's existing Rise again preview button.
    unsafe {
        let original: PlayFn = std::mem::transmute(state.original_play.original());
        original(at_tag, at_bits, window, app);
    }
}

unsafe extern "C-unwind" fn title(
    out: usize,
    key: usize,
    len: usize,
    hash: u64,
    fallback: usize,
) -> usize {
    let state = STATE
        .get()
        .expect("splash hooks published before installation");
    if BRANDING.get() && len == TITLE_KEY.len() {
        let mut read = [0u8; TITLE_KEY.len()];
        if ProcessMemory.read(key, &mut read) && read == TITLE_KEY {
            // SAFETY: this is the uniquely located constructor's normal localizer output slot.
            // Static SharedString has no owned allocation; the client can clone/drop it normally.
            unsafe { (out as *mut SharedString).write(SharedString::of(state.title)) };
            return out;
        }
    }
    // SAFETY: original trampoline, with the exact native localizer arguments unchanged.
    unsafe {
        let original: TitleFn = std::mem::transmute(state.original_title.original());
        original(out, key, len, hash, fallback)
    }
}

unsafe extern "C-unwind" fn image(format: u8, bytes: usize) -> usize {
    let state = STATE
        .get()
        .expect("splash hooks published before installation");
    if BRANDING.get() && format == 2 {
        // The constructor's fresh owned WebP Vec has the same three-word layout as String.
        // Verify its exact length and WebP signature before replacing it. The bird uses WebP
        // through another decoder; images elsewhere never enter this thread-local scope.
        if let Some((cap, ptr, old)) = super::client_string::read_frame(&ProcessMemory, bytes)
            && cap == state.logo_len
            && old.len() == state.logo_len
            && old.starts_with(b"RIFF")
            && old.get(8..12) == Some(b"WEBP")
        {
            // SAFETY: fresh native Vec owned by this call; allocate and free with the client's
            // allocator, then let its decoder consume the replacement exactly as the original.
            let replaced = unsafe {
                super::client_string::put_string(
                    state.alloc,
                    state.dealloc,
                    bytes,
                    cap,
                    ptr,
                    &state.logo,
                )
            };
            if !replaced {
                Logger::from_env()
                    .log("startup splash: logo allocation refused; using native logo");
            }
        }
    }
    // SAFETY: original trampoline with its native format and owned Vec arguments.
    unsafe {
        let original: ImageFn = std::mem::transmute(state.original_image.original());
        original(format, bytes)
    }
}

fn configured_title(value: &str) -> String {
    let title: String = value
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect();
    if title.is_empty() {
        phoecord_plugins::startup_splash::DEFAULT_TITLE.into()
    } else {
        title
    }
}

fn logo(path: &str) -> Result<Vec<u8>, String> {
    let bytes = if path.trim().is_empty() {
        DEFAULT_LOGO.to_vec()
    } else {
        let path = std::path::Path::new(path.trim().trim_matches('"'));
        let metadata = path.metadata().map_err(|e| e.to_string())?;
        if !metadata.is_file() || metadata.len() > MAX_LOGO as u64 {
            return Err("logo must be a PNG file under 4 MiB".into());
        }
        std::fs::read(path).map_err(|e| e.to_string())?
    };
    if bytes.len() > MAX_LOGO || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("logo must be PNG".into());
    }
    let reader =
        image::ImageReader::with_format(std::io::Cursor::new(&bytes), image::ImageFormat::Png);
    let (width, height) = reader.into_dimensions().map_err(|e| e.to_string())?;
    if width == 0 || height == 0 || width > 2048 || height > 2048 {
        return Err("logo dimensions must be between 1 and 2048 pixels".into());
    }
    let decoded = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?
        .to_rgba8();
    let mut webp = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
        .encode(&decoded, width, height, image::ExtendedColorType::Rgba8)
        .map_err(|e| e.to_string())?;
    Ok(webp)
}

/// Install only after unique structural locators and the native allocator have succeeded.
/// # Safety
/// `found` contains RVAs from this exact running Windows x64 image; allocator entries are
/// its own alloc/dealloc shims. Called on the loader worker before scheduling any replay.
pub unsafe fn install(
    found: &StartupSplash,
    base: usize,
    alloc: usize,
    dealloc: usize,
    title_text: &str,
    logo_path: &str,
) -> Result<(), String> {
    if STATE.get().is_some() {
        return Ok(());
    }
    let logo = logo(logo_path)?;
    let title_text = configured_title(title_text);
    let mut hooks = HookSet::new();
    // SAFETY: signatures checked by the structural locator; these are the matching entry ABIs.
    let (original_title, original_image, original_play, play) = unsafe {
        (
            hooks
                .add((base + found.title) as *const (), title as *const ())
                .map_err(|e| e.to_string())?,
            hooks
                .add((base + found.image) as *const (), image as *const ())
                .map_err(|e| e.to_string())?,
            hooks
                .add((base + found.play) as *const (), replay as *const ())
                .map_err(|e| e.to_string())?,
            std::mem::transmute::<usize, PlayFn>(base + found.play),
        )
    };
    STATE
        .set(State {
            title: Box::leak(title_text.into_boxed_str()),
            logo,
            original_title,
            original_image,
            original_play,
            play,
            alloc,
            dealloc,
            logo_len: found.logo_len,
        })
        .map_err(|_| "splash already configured")?;
    if let Err(err) = hooks.install_all() {
        // Restore either entry if installation stopped after one patch.
        let _ = hooks.uninstall_all();
        return Err(err.to_string());
    }
    REQUESTED.store(true, Ordering::Release);
    super::frames::add_task(|app, window| {
        if !REQUESTED.swap(false, Ordering::AcqRel) {
            return;
        }
        let Some(state) = STATE.get() else {
            return;
        };
        let _scope = Scope::enter();
        // SAFETY: the frame watch supplies the live Window and App after drawing, outside
        // any view update. Native replay's Option<f32> is None (tag 0; payload unused).
        unsafe { (state.play)(0, 0, window, app) };
        Logger::from_env().log("startup splash: native welcome replayed with custom branding");
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_has_a_default_and_is_bounded() {
        assert_eq!(configured_title(" \n "), "LUNACORD PHOENIX");
        assert_eq!(configured_title("  My\0 title  "), "My title");
        assert_eq!(configured_title(&"a".repeat(500)).len(), 120);
    }
    #[test]
    fn embedded_logo_is_converted_to_native_webp() {
        let bytes = logo("").unwrap();
        assert!(bytes.starts_with(b"RIFF"));
        assert_eq!(&bytes[8..12], b"WEBP");
    }
    #[test]
    fn scope_is_restored_even_when_nested() {
        assert!(!BRANDING.get());
        {
            let _first = Scope::enter();
            {
                let _second = Scope::enter();
            }
            assert!(BRANDING.get());
        }
        assert!(!BRANDING.get());
    }
}
