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
mod desktop_entry;
#[cfg(any(target_os = "linux", test))]
mod icon_theme;
#[cfg(any(target_os = "linux", test))]
mod mime;
#[cfg(any(target_os = "linux", test))]
mod mimeapps;
#[cfg(any(target_os = "linux", test))]
mod recents;
#[cfg(any(target_os = "linux", test))]
mod volumes;
#[cfg(any(target_os = "linux", test))]
mod xdg;

// The Trash spec (pure, tested on every OS); macOS trashes through NSFileManager, so `put` serves Linux only.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub mod trash;

#[cfg(target_os = "linux")]
use linux as sys;
#[cfg(target_os = "macos")]
use macos as sys;

use std::path::PathBuf;

pub use sys::{
    display_name, eject, hidden_flag, icon, kind, open, open_with, open_with_apps, places, recents,
    rename_new, serve_file_manager, trash, utilities, volumes,
};

/// An app that opens a file. `path` is its desktop entry (Linux) or bundle (macOS): `icon(&app.path, size)` draws it.
#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub is_default: bool,
}

/// A volume for the sidebar's Locations. `path` is None while it is not mounted.
#[derive(Clone, Debug, PartialEq)]
pub struct Volume {
    pub name: String,
    pub path: Option<PathBuf>,
    pub ejectable: bool,
    /// The UDisks2 block object on Linux, empty for a mount UDisks2 does not manage; the mount path on macOS.
    pub id: String,
}

/// What another app asks through `org.freedesktop.FileManager1`, or a folder a second `fushi` hands over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    /// Open each folder in a window.
    Folders,
    /// Open each item's folder with the item selected.
    Items,
    /// Open Get Info for each item.
    // Only the Linux D-Bus server asks for it; macOS serves no FileManager1.
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    ItemProperties,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ShowRequest {
    pub show: Show,
    pub paths: Vec<PathBuf>,
    /// The xdg-activation token for the new window; may be empty.
    pub startup_id: String,
}
