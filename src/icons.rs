use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bk::platform::Timers;
use bk::prelude::{Bytes, Platform, use_hook, use_state};

use crate::platform;

thread_local! {
    static CACHE: RefCell<HashMap<(PathBuf, u32, u64), Option<Bytes>>> = RefCell::new(HashMap::new());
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
    let revision = platform::icon_revision();
    let changed = platform::changed_icons();
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        for (path, pixels) in changed {
            cache.remove(&(path, pixels, revision));
        }
        cache
            .entry((path.to_path_buf(), pixels, revision))
            .or_insert_with(|| platform::icon(path, pixels).map(Bytes::from))
            .clone()
    })
}

/// Draws the caller again when an icon changes off the UI thread, as a thumbnail QuickLook made.
pub fn use_icon_updates() {
    let changed = use_state(|| 0u64);
    use_hook(move || {
        let waker = Timers::get().wakeup(move || {
            let mut changed = changed;
            *changed.write() += 1;
        });
        platform::set_icon_waker(waker);
    });
    changed.read();
}
