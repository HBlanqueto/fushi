use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bk::prelude::Bytes;

use crate::platform;

thread_local! {
    static CACHE: RefCell<HashMap<(PathBuf, u32), Option<Bytes>>> = RefCell::new(HashMap::new());
}

// Icons are drawn at twice their size so they stay sharp on a Retina or 2x display.
pub fn icon(path: &Path, size: f32) -> Option<Bytes> {
    let pixels = (size * 2.0) as u32;
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry((path.to_path_buf(), pixels))
            .or_insert_with(|| platform::icon(path, pixels).map(Bytes::from))
            .clone()
    })
}
