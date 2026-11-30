use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bk::platform::Timers;
use bk::prelude::{Bytes, Platform, WritableUtils, use_drop, use_hook, use_state};

use crate::platform;

thread_local! {
    static CACHE: RefCell<HashMap<(PathBuf, u32, u64), Option<Bytes>>> = RefCell::new(HashMap::new());
    static THUMBNAILS_ARRIVED: Cell<u64> = const { Cell::new(0) };
}

// Icons are drawn at the window's scale and their own size, as Finder draws its 14 pt path bar and 16 pt list icons
// from the artwork for that size; past 64 pixels the next power of two keeps the icon size slider from caching a
// picture per pixel.
pub fn icon(path: &Path, size: f32) -> Option<Bytes> {
    let backing = *Platform::get().current_window().scale_factor.read() as f32;
    let exact = (size * backing).round().max(1.0) as u32;
    let pixels = if exact <= 64 {
        exact
    } else {
        exact.next_power_of_two()
    };
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry((path.to_path_buf(), pixels, platform::icon_revision()))
            .or_insert_with(|| platform::icon(path, pixels).map(Bytes::from))
            .clone()
    })
}

/// Draws the caller again when an icon changes off the UI thread, as a thumbnail QuickLook made.
pub fn use_icon_updates() {
    let arrived = use_state(|| THUMBNAILS_ARRIVED.get());
    let waker = use_hook(move || {
        // BK runs every wake callback on any wake, as a menu change during a render: an unconditional write here
        // drew the window again without end.
        let waker = Timers::get().wakeup(move || {
            forget_changed_icons();
            let mut arrived = arrived;
            arrived.set_if_modified(THUMBNAILS_ARRIVED.get());
        });
        platform::set_icon_waker(waker.clone());
        waker
    });
    use_drop(move || waker.invalidate());
    arrived.read();
}

fn forget_changed_icons() {
    let changed = platform::changed_icons();
    if changed.is_empty() {
        return;
    }
    let revision = platform::icon_revision();
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        for (path, pixels) in changed {
            cache.remove(&(path, pixels, revision));
        }
    });
    THUMBNAILS_ARRIVED.set(THUMBNAILS_ARRIVED.get() + 1);
}
