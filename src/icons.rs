use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bk::prelude::Bytes;

use crate::platform;

thread_local! {
    static CACHE: RefCell<HashMap<(PathBuf, u32, u64), Option<Bytes>>> = RefCell::new(HashMap::new());
}

// Icons are drawn at twice their size so they stay sharp on a Retina or 2x display; the next power of
// two keeps the icon size slider from caching a picture per pixel.
pub fn icon(path: &Path, size: f32) -> Option<Bytes> {
    let pixels = ((size * 2.0).ceil() as u32).next_power_of_two();
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry((path.to_path_buf(), pixels, platform::icon_revision()))
            .or_insert_with(|| platform::icon(path, pixels).map(Bytes::from))
            .clone()
    })
}
