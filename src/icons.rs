use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};

use bk::platform::{Timers, WakeHandle};
use bk::prelude::{Bytes, Platform, WritableUtils, use_drop, use_hook, use_state};

use crate::folder_style::{self, Adornment, EMOJI_CENTER, EMOJI_SIZE, Style};
use crate::platform;
use crate::tags::{self, TagColor};

type Key = (PathBuf, u32, u64, bool);

thread_local! {
    static CACHE: RefCell<HashMap<Key, Option<Bytes>>> = RefCell::new(HashMap::new());
    static FIGURES: RefCell<HashMap<(String, u32, bool), Option<Bytes>>> = RefCell::new(HashMap::new());
    static THUMBNAILS_ARRIVED: Cell<u64> = const { Cell::new(0) };
    // The tags that tint a folder, by name; none while Settings ▸ Tags turns folder tints off.
    static TINTS: RefCell<Vec<(String, TagColor)>> = const { RefCell::new(Vec::new()) };
}

// The items whose icons Fushi changed (tags, Customize Folder, an image), and how to wake each view still open.
static RESTYLED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static WAKERS: Mutex<Vec<Weak<WakeHandle>>> = Mutex::new(Vec::new());

// Icons are drawn at the window's scale and their own size, as Finder draws its 14 pt path bar and 16 pt list icons
// from the artwork for that size; past 64 pixels the next power of two keeps the icon size slider from caching a
// picture per pixel.
fn pixels(size: f32) -> u32 {
    let backing = *Platform::get().current_window().scale_factor.read() as f32;
    let exact = (size * backing).round().max(1.0) as u32;
    if exact <= 64 {
        exact
    } else {
        exact.next_power_of_two()
    }
}

fn dark() -> bool {
    bk::theme::resolved().scheme.is_dark()
}

pub fn icon(path: &Path, size: f32) -> Option<Bytes> {
    let (pixels, dark) = (pixels(size), dark());
    CACHE.with(|cache| {
        cache
            .borrow_mut()
            .entry((path.to_path_buf(), pixels, platform::icon_revision(), dark))
            .or_insert_with(|| {
                style(path)
                    .filter(|_| !platform::is_package(path))
                    .and_then(|style| styled(&style, pixels, dark))
                    .or_else(|| platform::icon(path, pixels))
                    .map(Bytes::from)
            })
            .clone()
    })
}

/// The theme's folder with the figure `name`, as Customize Folder's grid shows it.
pub fn figure(name: &str, size: f32) -> Option<Bytes> {
    let (pixels, dark) = (pixels(size), dark());
    FIGURES.with(|figures| {
        figures
            .borrow_mut()
            .entry((name.to_owned(), pixels, dark))
            .or_insert_with(|| {
                let style = Style {
                    tint: None,
                    adornment: Some(Adornment::Figure(name.to_owned())),
                };
                styled(&style, pixels, dark).map(Bytes::from)
            })
            .clone()
    })
}

/// A folder's color, from its last tag that tints, and its figure or emoji; None for an item that is not a folder
/// or shows an image of its own.
pub fn style(path: &Path) -> Option<Style> {
    if !path.is_dir() || platform::has_custom_icon(path) {
        return None;
    }
    let tint = TINTS.with(|tints| {
        let tints = tints.borrow();
        tags::tags(path).iter().rev().find_map(|tag| {
            tints
                .iter()
                .find(|(name, _)| name == tag)
                .map(|(_, color)| *color)
        })
    });
    let adornment = platform::folder_adornment(path);
    (tint.is_some() || adornment.is_some()).then_some(Style { tint, adornment })
}

// The theme's folder recolored from the light file, else the theme's own `folder-<color>`; without a color the
// scheme's folder, as the desktop tints it. An emoji goes over the picture: the SVG renderer has no fonts.
fn styled(style: &Style, pixels: u32, dark: bool) -> Option<Vec<u8>> {
    let figure = match &style.adornment {
        Some(Adornment::Figure(name)) => name.as_str(),
        _ => "folder",
    };
    let base = match style.tint {
        Some(tint) => folder_style::compose(figure, Some(tint.folder_tint()), dark).or_else(|| {
            platform::named_icon(&[&format!("folder-{}", tint.theme_name()), figure], pixels)
        }),
        None => platform::named_icon(&[figure], pixels)
            .or_else(|| folder_style::compose(figure, None, dark)),
    }?;
    match &style.adornment {
        Some(Adornment::Emoji(emoji)) => {
            bk::symbol::overlay_text(&base, pixels, emoji, EMOJI_CENTER, EMOJI_SIZE)
        }
        _ => Some(base),
    }
}

/// Settings ▸ Tags: the tags that tint folders, none when tinting is off; a change draws every icon again.
pub fn set_tints(tints: Vec<(String, TagColor)>) {
    if TINTS.with(|current| *current.borrow() != tints) {
        TINTS.set(tints);
        CACHE.with(|cache| cache.borrow_mut().clear());
    }
}

/// After Fushi changes what items show (tags, Customize Folder, an image): names each folder's look for other file
/// managers and draws the icons again.
pub fn restyle(paths: &[PathBuf]) {
    for path in paths.iter().filter(|path| path.is_dir()) {
        let name = style(path).and_then(|style| style.interop_name());
        // Only other file managers read the name: a folder that cannot take it still shows its look here.
        let _ = platform::set_folder_icon_name(path, name.as_deref());
    }
    lock(&RESTYLED).extend(paths.iter().cloned());
    lock(&WAKERS).retain(|waker| waker.upgrade().inspect(|waker| waker.wake()).is_some());
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Draws the caller again when an icon changes off the UI thread, as a thumbnail QuickLook made, or when Fushi
/// restyles one.
pub fn use_icon_updates() {
    let arrived = use_state(|| THUMBNAILS_ARRIVED.get());
    let waker = use_hook(move || {
        let waker = Arc::new(Timers::get().wakeup(move || {
            forget_changed_icons();
            let mut arrived = arrived;
            arrived.set_if_modified(THUMBNAILS_ARRIVED.get());
        }));
        platform::add_icon_waker(Arc::downgrade(&waker));
        lock(&WAKERS).push(Arc::downgrade(&waker));
        waker
    });
    use_drop(move || waker.invalidate());
    arrived.read();
}

fn forget_changed_icons() {
    let changed = platform::changed_icons();
    let restyled = std::mem::take(&mut *lock(&RESTYLED));
    if changed.is_empty() && restyled.is_empty() {
        return;
    }
    let revision = platform::icon_revision();
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        for (path, pixels) in changed {
            for dark in [false, true] {
                cache.remove(&(path.clone(), pixels, revision, dark));
            }
        }
        cache.retain(|(path, ..), _| !restyled.contains(path));
    });
    THUMBNAILS_ARRIVED.set(THUMBNAILS_ARRIVED.get() + 1);
}
