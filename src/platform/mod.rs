#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(any(target_os = "linux", test))]
mod xdg;

// The Trash spec (pure, tested on every OS); macOS trashes through NSFileManager, so `put` serves Linux only.
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub mod trash;

#[cfg(target_os = "linux")]
use linux as sys;
#[cfg(target_os = "macos")]
use macos as sys;

pub use sys::{display_name, hidden_flag, icon, kind, open, places, rename_new, trash, utilities};
