use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bk::prelude::{Bytes, Platform};

use crate::platform;

thread_local! {
    static CACHE: RefCell<HashMap<(PathBuf, u32, u64), Option<Bytes>>> = RefCell::new(HashMap::new());
}

// Icons are drawn at the window's scale, so each size gets the artwork its system or theme draws for it, as
// Finder's 16, 32, 128 and 256 pt icons do; the next power of two keeps the icon size slider from caching a picture
// per pixel.
pub fn icon(path: &Path, size: f32) -> Option<Bytes> {
    let backing = *Platform::get().current_window().scale_factor.read() as f32;
    let pixels = ((size * backing).ceil() as u32).next_power_of_two();
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry((path.to_path_buf(), pixels, platform::icon_revision()))
            .or_insert_with(|| platform::icon(path, pixels).map(Bytes::from))
            .clone()
    })
}
