#[cfg(target_os = "linux")]
mod file_manager1;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod udisks;

// Pure freedesktop parsers: they build on Linux and in the tests of every OS.
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod desktop_entry;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod icon_theme;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod mime;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod mimeapps;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod recents;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod volumes;
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(test, allow(dead_code))]
mod xdg;

// The Trash spec (pure, tested on every OS); macOS trashes through NSFileManager, so `put` serves Linux only.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub mod trash;

#[cfg(target_os = "linux")]
use linux as sys;
#[cfg(target_os = "macos")]
use macos as sys;

use std::path::PathBuf;

pub use sys::{display_name, hidden_flag, icon, kind, open, places, rename_new, trash, utilities};
// The sidebar (volumes, Recents), File ▸ Open With and the window (FileManager1) call these as they land;
// the allows go then.
#[allow(unused_imports)]
pub use sys::{eject, mount, open_with, open_with_apps, recents, serve_file_manager, volumes};

/// An app that opens a file. `path` is its desktop entry (Linux) or bundle (macOS): `icon(&app.path, size)` draws it.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub is_default: bool,
}

/// A volume for the sidebar's Locations. `path` is None until `mount` mounts it.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct Volume {
    pub name: String,
    pub path: Option<PathBuf>,
    pub ejectable: bool,
    /// The UDisks2 block object on Linux, empty for a mount UDisks2 does not manage; the mount path on macOS.
    pub id: String,
}

/// What another app asks through `org.freedesktop.FileManager1`.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    /// Open each folder in a window.
    Folders,
    /// Open each item's folder with the item selected.
    Items,
    /// Open Get Info for each item.
    ItemProperties,
}

#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq)]
pub struct ShowRequest {
    pub show: Show,
    pub paths: Vec<PathBuf>,
    /// The xdg-activation token for the new window; may be empty.
    pub startup_id: String,
}
