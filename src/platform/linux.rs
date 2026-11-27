use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::places::{Place, PlaceKind};
use crate::platform::xdg;

fn config_home(home: &Path) -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".config"))
}

fn data_home(home: &Path) -> PathBuf {
    env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home.join(".local/share"))
}

pub fn places(home: &Path) -> Vec<Place> {
    let file =
        std::fs::read_to_string(config_home(home).join("user-dirs.dirs")).unwrap_or_default();
    let dirs = xdg::user_dirs(&file, home);
    let dir = |name: &str| {
        dirs.iter()
            .find(|(key, _)| key == name)
            .map(|(_, path)| path.clone())
    };
    [
        (PlaceKind::Desktop, dir("DESKTOP")),
        (PlaceKind::Documents, dir("DOCUMENTS")),
        (PlaceKind::Downloads, dir("DOWNLOAD")),
        (PlaceKind::Movies, dir("VIDEOS")),
        (PlaceKind::Music, dir("MUSIC")),
        (PlaceKind::Pictures, dir("PICTURES")),
        (PlaceKind::Trash, Some(data_home(home).join("Trash/files"))),
    ]
    .into_iter()
    .filter_map(|(kind, path)| Some(Place { kind, path: path? }))
    .collect()
}

// shortcut: no icon theme lookup yet, so every file draws the kit's symbol; upgrade with the Icon Theme spec (docs/linux-integration.md).
pub fn icon(_path: &Path, _size: u32) -> Option<Vec<u8>> {
    None
}

// shortcut: xdg-open picks the app; upgrade to mimeapps.list and Desktop Entry Exec (docs/linux-integration.md) for Open With.
pub fn open(path: &Path) {
    if let Ok(mut child) = Command::new("xdg-open").arg(path).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

pub fn display_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || crate::localize::tr!("file-system").to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

pub fn utilities() -> Option<PathBuf> {
    None
}

// shortcut: no shared-mime-info lookup yet, so a file is only a folder or a document; upgrade with its comment (docs/linux-integration.md).
pub fn kind(_path: &Path, is_dir: bool) -> String {
    let kind = if is_dir {
        crate::localize::tr!("folder")
    } else {
        crate::localize::tr!("document")
    };
    kind.to_owned()
}

pub fn hidden_flag(_metadata: &std::fs::Metadata) -> bool {
    false
}

/// Moves `path` into its freedesktop trash and returns where it lies there.
pub fn trash(path: &Path) -> std::io::Result<PathBuf> {
    let home = env::var_os("HOME").ok_or(std::io::ErrorKind::NotFound)?;
    crate::platform::trash::put(path, &data_home(Path::new(&home)).join("Trash"))
}

/// `rename(2)` that fails with `AlreadyExists` instead of replacing `to`.
pub fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let from_c = std::ffi::CString::new(from.as_os_str().as_bytes())?;
    let to_c = std::ffi::CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both paths are NUL-terminated and outlive the call; AT_FDCWD resolves relative ones.
    let renamed = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from_c.as_ptr(),
            libc::AT_FDCWD,
            to_c.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    match renamed {
        0 => Ok(()),
        _ => match std::io::Error::last_os_error() {
            // NFS and some FUSE file systems lack RENAME_NOREPLACE (rename(2), EINVAL).
            error
                if error.raw_os_error() == Some(libc::EINVAL) && to.symlink_metadata().is_err() =>
            {
                std::fs::rename(from, to)
            }
            error => Err(error),
        },
    }
}
