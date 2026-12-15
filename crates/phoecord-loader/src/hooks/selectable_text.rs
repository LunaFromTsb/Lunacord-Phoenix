//! Native Mana selectable text for the archive. A retained selection handle owns the scope;
//! its layout and functions must all be decoded from the running client before use.
use super::element::{Child, SharedString, intern};
use phoecord_sigs::locate::selectable::Selectable;
use std::sync::OnceLock;

struct Kit {
    base: usize,
    layout: Selectable,
}
static KIT: OnceLock<Kit> = OnceLock::new();
thread_local! {
    static PROFILE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static PROFILE_KEY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static HANDLE: std::cell::RefCell<Option<[usize; 3]>> = const { std::cell::RefCell::new(None) };
}
#[repr(C, align(16))]
struct Slot([u8; 4096]);

pub fn profile_mode(enabled: bool) {
    PROFILE.with(|mode| mode.set(enabled));
    PROFILE_KEY.with(|key| key.set(0));
}

/// # Safety
/// As `draw`: called only during a native render with the current client kit.
pub unsafe fn profile_text(value: &str) -> Option<Child> {
    if !PROFILE.with(|mode| mode.get()) {
        return None;
    }
    let key = PROFILE_KEY.with(|key| {
        let next = key.get() + 1;
        key.set(next);
        next
    });
    // SAFETY: forwarded to the caller's render-thread contract.
    unsafe { draw(value, (1usize << 48) + key) }
}

pub fn available() -> bool {
    KIT.get().is_some()
}

pub fn install(base: usize) {
    let Some(layout) = crate::structural::layouts()
        .and_then(|layouts| layouts.selectable_text.as_ref().ok())
        .copied()
    else {
        return;
    };
    // The three-Rc Windows handle uses an indirect return. Other ABIs stay on the field fallback.
    if !cfg!(windows) || layout.scope.handle_len != 24 || layout.region_flags.is_none() {
        return;
    }
    let fields = [
        (layout.text.key_tag, 8, layout.text.size),
        (layout.text.key, 8, layout.text.size),
        (layout.text.highlights, 24, layout.text.size),
        (layout.text.text, 24, layout.text.size),
        (layout.text.caller, 8, layout.text.size),
        (layout.scope.child, 32, layout.scope.size),
        (layout.scope.handle, 24, layout.scope.size),
        (layout.scope.key, 8, layout.scope.size),
    ];
    if layout.region_size > 4096
        || fields
            .iter()
            .any(|(at, len, size)| *size > 4096 || at + len > *size)
    {
        return;
    }
    let _ = KIT.set(Kit { base, layout });
}

/// Build the client's own selection region around a text with a stable key.
/// # Safety
/// Called only on the client's UI thread during a render, with a uniquely located Kit.
pub unsafe fn draw(value: &str, key: usize) -> Option<Child> {
    let kit = KIT.get()?;
    let l = kit.layout;
    let label = intern(value)?;
    HANDLE.with(|cell| {
        let mut handle = cell.borrow_mut();
        if handle.is_none() {
            let mut words = [0usize; 3];
            // SAFETY: this Windows three-word return constructor was located in this client.
            let new: unsafe extern "C-unwind" fn(*mut usize) =
                unsafe { std::mem::transmute(kit.base + l.handle_new) };
            // SAFETY: the output has room for the decoded three-Rc handle.
            unsafe { new(words.as_mut_ptr()) };
            if words.iter().any(|word| *word < 0x10000 || word % 8 != 0) {
                return None;
            }
            // Keep one owning reference for the session; each drawn scope owns a clone.
            *handle = Some(words);
        }
        let words = handle.as_ref()?;
        let mut text = Slot([0; 4096]);
        let mut scope = Slot([0; 4096]);
        let mut region = Slot([0; 4096]);
        let mut text_any = [0usize; 4];
        let mut region_any = [0usize; 4];
        // SAFETY: every offset was bounds-checked against its decoded native struct size.
        unsafe {
            let t = text.0.as_mut_ptr();
            t.add(l.text.key_tag).cast::<u64>().write_unaligned(1);
            t.add(l.text.key).cast::<usize>().write_unaligned(key);
            t.add(l.text.highlights + 8)
                .cast::<usize>()
                .write_unaligned(8);
            t.add(l.text.text)
                .cast::<SharedString>()
                .write_unaligned(SharedString::of(label));
            t.add(l.text.caller)
                .cast::<usize>()
                .write_unaligned(kit.base + l.location);
            let into_text: unsafe extern "C-unwind" fn(*mut usize, *mut u8, usize) =
                std::mem::transmute(kit.base + l.text_into_any);
            into_text(text_any.as_mut_ptr(), t, kit.base + l.location);
            let s = scope.0.as_mut_ptr();
            // The decoded three-Rc scope has a Some tag before its fields.
            s.cast::<usize>().write_unaligned(1);
            s.add(l.scope.child)
                .cast::<[usize; 4]>()
                .write_unaligned(text_any);
            s.add(l.scope.key).cast::<usize>().write_unaligned(key);
            for (index, word) in words.iter().enumerate() {
                let count = *word as *mut usize;
                count.write(count.read().checked_add(1)?);
                s.add(l.scope.handle + index * 8)
                    .cast::<usize>()
                    .write_unaligned(*word);
            }
            let make_region: unsafe extern "C-unwind" fn(*mut u8, *const usize, *mut u8) =
                std::mem::transmute(kit.base + l.region_new);
            make_region(region.0.as_mut_ptr(), words.as_ptr(), s);
            enable_selection(&mut region.0, l.region_flags?);
            let into_region: unsafe extern "C-unwind" fn(*mut usize, *mut u8) =
                std::mem::transmute(kit.base + l.region_into_any);
            into_region(region_any.as_mut_ptr(), region.0.as_mut_ptr());
        }
        Some(Child::Ready(region_any))
    })
}

/// Native constructors leave these flags false; native text views opt into pointer selection.
fn enable_selection(region: &mut [u8], flags: usize) {
    if let Some(bytes) = region.get_mut(flags..flags.saturating_add(2)) {
        bytes.fill(1);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn enables_both_selection_flags_without_touching_other_region_fields() {
        let mut region = [0x55; 128];
        super::enable_selection(&mut region, 120);
        assert_eq!(&region[120..122], &[1, 1]);
        assert!(
            region[..120]
                .iter()
                .chain(&region[122..])
                .all(|byte| *byte == 0x55)
        );
    }
}
