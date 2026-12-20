//! Phoenix's welcome replay and its separate branding inputs. Windows x64 only.
//! The native renderer, shaders and bird texture are left entirely with the client.

use crate::{
    Found,
    index::{
        Index, Isa, Op,
        flow::{self, Val},
    },
};

pub const TITLE_KEY: &[u8] = b"DESKTOP_PHOENIX_WELCOME_TITLE";

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StartupSplash {
    /// `play(Option<f32>, &mut Window, &mut App)`; the option occupies two integer slots.
    pub play: usize,
    /// `(out: *mut SharedString, key_ptr, key_len, hash, fallback)`.
    pub title: usize,
    /// `RenderImage::new(format: u8, owned_bytes: *mut Vec<u8>) -> Arc<RenderImage>`.
    pub image: usize,
    /// Size of the encoded logo the constructor moves into `RenderImage`.
    pub logo_len: usize,
}

impl StartupSplash {
    pub fn relative(mut self, base: usize) -> Self {
        self.play -= base;
        self.title -= base;
        self.image -= base;
        self
    }
}

pub fn locate(ix: &Index<'_>) -> Found<StartupSplash> {
    if ix.isa != (Isa::X86_64 { win64: true }) {
        return Err("startup splash needs Windows x64".into());
    }
    let constructors = ix.literal(TITLE_KEY);
    let ctor = constructors.one("welcome constructor")?;
    let mut logo = None;
    let mut decoder = None;
    let mut title = None;
    let steps = ctor.steps();
    flow::walk(ix.isa, &steps, |_, step, regs| {
        let Op::Call(callee) = step.op else { return };
        if let (Val::Addr(ptr), Val::Imm(len)) = (regs[2], regs[8]) {
            if len == TITLE_KEY.len() as u64
                && ix.image.read(ptr, TITLE_KEY.len()) == Some(TITLE_KEY)
            {
                title = Some(callee);
            }
            if (100..=4 * 1024 * 1024).contains(&len)
                && ix.image.read(ptr, 4) == Some(b"RIFF")
                && ix.image.read(ptr + 8, 4) == Some(b"WEBP")
            {
                logo = Some(len as usize);
                return;
            }
        }
        if logo.is_some()
            && title.is_none()
            && decoder.is_none()
            && regs[1] == Val::Imm(2)
            && matches!(regs[2], Val::Stack(_))
        {
            decoder = Some(callee);
        }
    });
    let title = title.ok_or("welcome title builder not found")?;
    let image = decoder.ok_or("welcome logo decoder not found")?;
    let candidates = ix.literal(b"DISCORD_DESKTOP_PHOENIX_WELCOME_AT");
    let replay = candidates.one("welcome replay")?;
    // The replay builds the entity through one helper, then registers the overlay. Never
    // interpret another similarly named preference or a devtools reset as the replay.
    if !replay
        .calls()
        .into_iter()
        .any(|call| ix.func(call).is_ok_and(|f| f.calls().contains(&ctor.start)))
    {
        return Err("welcome replay no longer constructs the welcome view".into());
    }
    for target in [replay.start, title, image] {
        super::entry_hookable(ix, target)?;
    }
    Ok(StartupSplash {
        play: replay.start,
        title,
        image,
        logo_len: logo.unwrap(),
    })
}
