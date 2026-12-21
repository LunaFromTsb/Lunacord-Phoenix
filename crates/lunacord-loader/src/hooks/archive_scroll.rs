//! Normal-flow archive scrolling, using a uniquely decoded native GPUI scroll handle.
//! One native handle is retained per UI thread, just like the selection handle; Divs own
//! their cloned references. Without a decoded layout, normal top-anchored scrolling remains.
use super::element::Builders;
use lunacord_sigs::locate::scroll::ScrollHandle;
use std::cell::RefCell;
use std::sync::OnceLock;
struct Kit {
    base: usize,
    layout: ScrollHandle,
}
static KIT: OnceLock<Kit> = OnceLock::new();
#[derive(Default)]
struct Handle {
    pointer: usize,
    page: Option<(u64, u64)>,
}
thread_local! { static HANDLE: RefCell<Handle> = RefCell::new(Handle::default()); }

pub fn install(base: usize) {
    let Some(layout) = crate::structural::layouts()
        .and_then(|layouts| layouts.scroll_handle.as_ref().ok())
        .copied()
    else {
        return;
    };
    if !cfg!(windows)
        || layout.new == 0
        || [layout.borrow, layout.offset, layout.point]
            .iter()
            .any(|offset| *offset >= 0x200)
        || layout.tracked >= 0x4000
        || layout.scroll_offset >= 0x4000
    {
        return;
    }
    let _ = KIT.set(Kit { base, layout });
}
fn initial_y(bottom: bool) -> f32 {
    if bottom { -1_000_000_000.0 } else { 0.0 }
}

/// Attach only to the fresh archive Div, before the client's layout/prepaint. GPUI clamps
/// the finite initial offset to the page's actual extent, without reversing the flex axis.
/// # Safety
/// On the client's UI thread during a render; `div` is the freshly built native Div.
pub unsafe fn attach(builders: &Builders, div: usize, page: (u64, u64), bottom: bool) {
    let (Some(kit), Some(styling)) = (KIT.get(), builders.styling) else {
        return;
    };
    HANDLE.with(|cell| {
        let mut handle = cell.borrow_mut();
        // SAFETY: uniquely decoded native constructors and fields, called only on the UI
        // thread. The retained handle is never freed by this module; attached Divs receive
        // their own Rc references and release them through the client's own drop code.
        unsafe {
            if handle.pointer == 0 {
                let new: unsafe extern "C-unwind" fn() -> usize =
                    std::mem::transmute(kit.base + kit.layout.new);
                handle.pointer = new();
            }
            let ptr = handle.pointer;
            if ptr == 0 {
                return;
            }
            let interactivity = (styling.interactivity)(div);
            let initial = (handle.page != Some(page)).then(|| initial_y(bottom));
            if bind(ptr, interactivity, kit.layout, initial) {
                handle.page = Some(page);
            }
        }
    });
}

/// # Safety
/// Both Rc allocations and the fresh Interactivity belong to this UI thread and use the
/// uniquely decoded layout; neither RefCell may be mutably borrowed while binding.
unsafe fn bind(
    ptr: usize,
    interactivity: usize,
    layout: ScrollHandle,
    initial: Option<f32>,
) -> bool {
    // SAFETY: forwarded from the caller's verified native layout and fresh-Div contract.
    unsafe {
        let borrow = (ptr + layout.borrow) as *const isize;
        if borrow.read() != 0 {
            return false;
        }
        let offset = ((ptr + layout.offset) as *const usize).read();
        if offset == 0 || ((offset + layout.borrow) as *const isize).read() != 0 {
            return false;
        }
        let tracked = (interactivity + layout.tracked) as *mut usize;
        let scrolling = (interactivity + layout.scroll_offset) as *mut usize;
        if tracked.read() != 0 || scrolling.read() != 0 {
            return false;
        }
        let strong = ptr as *mut usize;
        let offset_strong = offset as *mut usize;
        if !(1..1_000_000).contains(&strong.read())
            || !(1..1_000_000).contains(&offset_strong.read())
        {
            return false;
        }
        if let Some(y) = initial {
            let point = (offset + layout.point) as *mut f32;
            point.write(0.0);
            point.add(1).write(y);
        }
        strong.write(strong.read() + 1);
        offset_strong.write(offset_strong.read() + 1);
        tracked.write(ptr);
        scrolling.write(offset);
        true
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn anchors_use_finite_normal_scroll_offsets() {
        assert_eq!(super::initial_y(false), 0.0);
        assert!(super::initial_y(true).is_finite() && super::initial_y(true) < 0.0);
    }
    #[test]
    fn binding_clones_native_references_and_preserves_scroll_after_initial_anchor() {
        let mut handle = [0usize; 16];
        let mut offset = [0usize; 8];
        let mut interactivity = [0usize; 8];
        handle[0] = 1;
        offset[0] = 1;
        handle[3] = offset.as_mut_ptr() as usize;
        let layout = lunacord_sigs::locate::scroll::ScrollHandle {
            new: 0,
            set_offset: 0,
            borrow: 16,
            offset: 24,
            point: 24,
            bounds: 0,
            max_offset: 0,
            tracked: 8,
            scroll_offset: 16,
        };
        // SAFETY: these stack arrays model both Rc allocations and fresh Interactivity;
        // all decoded test offsets are in bounds and their borrow flags are zero.
        unsafe {
            assert!(super::bind(
                handle.as_mut_ptr() as usize,
                interactivity.as_mut_ptr() as usize,
                layout,
                Some(-500.0)
            ));
            assert_eq!(handle[0], 2);
            assert_eq!(offset[0], 2);
            assert_eq!(interactivity[1], handle.as_ptr() as usize);
            assert_eq!(interactivity[2], offset.as_ptr() as usize);
            let point = offset.as_mut_ptr().cast::<u8>().add(24).cast::<f32>();
            assert_eq!(point.add(1).read(), -500.0);
            point.add(1).write(-120.0);
            let mut next = [0usize; 8];
            assert!(super::bind(
                handle.as_mut_ptr() as usize,
                next.as_mut_ptr() as usize,
                layout,
                None
            ));
            assert_eq!(
                point.add(1).read(),
                -120.0,
                "redraw must preserve the user's scroll"
            );
            assert!(
                !super::bind(
                    handle.as_mut_ptr() as usize,
                    next.as_mut_ptr() as usize,
                    layout,
                    Some(0.0)
                ),
                "never overwrite references already owned by the client"
            );
        }
    }
}
