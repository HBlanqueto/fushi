use std::path::{Path, PathBuf};
use std::process::Command;

use objc2::AnyThread;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use objc2_foundation::{
    NSDictionary, NSFileManager, NSPoint, NSRect, NSSize, NSString, NSURL,
    NSURLLocalizedTypeDescriptionKey,
};

use crate::places::{Place, PlaceKind};
use crate::platform::{App, ShowRequest, Volume};

pub fn places(home: &Path) -> Vec<Place> {
    [
        (
            PlaceKind::Applications,
            Path::new("/Applications").to_path_buf(),
        ),
        (PlaceKind::Desktop, home.join("Desktop")),
        (PlaceKind::Documents, home.join("Documents")),
        (PlaceKind::Downloads, home.join("Downloads")),
        (PlaceKind::Movies, home.join("Movies")),
        (PlaceKind::Music, home.join("Music")),
        (PlaceKind::Pictures, home.join("Pictures")),
        (PlaceKind::Trash, home.join(".Trash")),
    ]
    .into_iter()
    .map(|(kind, path)| Place { kind, path })
    .collect()
}

/// The PNG of the icon Finder shows for `path`, `size` pixels square.
pub fn icon(path: &Path, size: u32) -> Option<Vec<u8>> {
    let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path.to_str()?));
    let side = f64::from(size);
    let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side));
    // SAFETY: a null context and hints ask AppKit for the representation that best fits `rect`.
    let picture = unsafe { image.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
    let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &picture);
    // SAFETY: an empty properties dictionary is valid for PNG.
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(png.to_vec())
}

pub fn open(path: &Path) {
    if let Ok(mut child) = Command::new("open").arg(path).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// The name Finder shows: localized for the system folders, "Macintosh HD" for `/`.
pub fn display_name(path: &Path) -> String {
    let Some(path) = path.to_str() else {
        return String::new();
    };
    NSFileManager::defaultManager()
        .displayNameAtPath(&NSString::from_str(path))
        .to_string()
}

pub fn utilities() -> Option<PathBuf> {
    Some(PathBuf::from("/Applications/Utilities"))
}

/// Finder's Kind column: the localized type description, "Carpeta" for a folder.
pub fn kind(path: &Path, _is_dir: bool) -> String {
    let Some(path) = path.to_str() else {
        return String::new();
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    let mut value = None;
    // SAFETY: the key is a valid NSURLResourceKey and `value` receives an NSString or nothing.
    let _ =
        unsafe { url.getResourceValue_forKey_error(&mut value, NSURLLocalizedTypeDescriptionKey) };
    value
        .and_then(|value| value.downcast::<NSString>().ok())
        .map(|kind| kind.to_string())
        .unwrap_or_default()
}

/// Whether the file carries BSD's `UF_HIDDEN` flag, which Finder honors (Library, for one).
pub fn hidden_flag(metadata: &std::fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    metadata.st_flags() & libc::UF_HIDDEN != 0
}

/// Moves `path` to the Trash as Finder does and returns where it lies there.
pub fn trash(path: &Path) -> std::io::Result<PathBuf> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(
        path.to_str().ok_or(std::io::ErrorKind::InvalidInput)?,
    ));
    let mut resulting = None;
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url, Some(&mut resulting))
        .map_err(|error| std::io::Error::other(error.localizedDescription().to_string()))?;
    resulting
        .and_then(|url| url.path())
        .map(|trashed| PathBuf::from(trashed.to_string()))
        .ok_or_else(|| std::io::ErrorKind::NotFound.into())
}

/// `rename(2)` that fails with `AlreadyExists` instead of replacing `to` (`renamex_np`, `RENAME_EXCL`).
pub fn rename_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let from_c = std::ffi::CString::new(from.as_os_str().as_bytes())?;
    let to_c = std::ffi::CString::new(to.as_os_str().as_bytes())?;
    // SAFETY: both paths are NUL-terminated and outlive the call.
    match unsafe { libc::renamex_np(from_c.as_ptr(), to_c.as_ptr(), libc::RENAME_EXCL) } {
        0 => Ok(()),
        _ => Err(std::io::Error::last_os_error()),
    }
}

fn file_url(path: &Path) -> Option<objc2::rc::Retained<NSURL>> {
    Some(NSURL::fileURLWithPath(&NSString::from_str(path.to_str()?)))
}

#[allow(dead_code)] // the sidebar, File ▸ Open With and the window call it as they land
/// The apps Launch Services offers for `path`, the default first.
pub fn open_with_apps(path: &Path) -> Vec<App> {
    let Some(url) = file_url(path) else {
        return Vec::new();
    };
    let workspace = NSWorkspace::sharedWorkspace();
    let default = workspace
        .URLForApplicationToOpenURL(&url)
        .and_then(|app| app.path())
        .map(|app| app.to_string());
    let mut apps: Vec<App> = workspace
        .URLsForApplicationsToOpenURL(&url)
        .iter()
        .filter_map(|app| {
            let id = app.path()?.to_string();
            Some(App {
                name: display_name(Path::new(&id)),
                path: PathBuf::from(&id),
                is_default: default.as_ref() == Some(&id),
                id,
            })
        })
        .collect();
    apps.sort_by_key(|app| !app.is_default);
    apps
}

#[allow(dead_code)] // the sidebar, File ▸ Open With and the window call it as they land
pub fn open_with(path: &Path, app: &App) -> std::io::Result<()> {
    let mut child = Command::new("open")
        .arg("-a")
        .arg(&app.path)
        .arg(path)
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[allow(dead_code)] // the sidebar, File ▸ Open With and the window call it as they land
/// The volumes in `/Volumes`; the boot volume is the link to `/` there and does not eject.
pub fn volumes() -> Vec<Volume> {
    let Ok(entries) = std::fs::read_dir("/Volumes") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| {
            let path = entry.path();
            let boot = std::fs::read_link(&path).is_ok();
            Volume {
                name: display_name(&path),
                id: path.to_string_lossy().into_owned(),
                path: Some(if boot { PathBuf::from("/") } else { path }),
                ejectable: !boot,
            }
        })
        .collect()
}

#[allow(dead_code)] // the sidebar, File ▸ Open With and the window call it as they land
/// macOS mounts every volume it lists.
pub fn mount(volume: &Volume) -> std::io::Result<PathBuf> {
    volume
        .path
        .clone()
        .ok_or_else(|| std::io::ErrorKind::NotFound.into())
}

#[allow(dead_code)] // the sidebar, File ▸ Open With and the window call it as they land
pub fn eject(volume: &Volume) -> std::io::Result<()> {
    let url = file_url(Path::new(&volume.id)).ok_or(std::io::ErrorKind::InvalidInput)?;
    NSWorkspace::sharedWorkspace()
        .unmountAndEjectDeviceAtURL_error(&url)
        .map_err(|error| std::io::Error::other(error.localizedDescription().to_string()))
}

#[allow(dead_code)]
// the sidebar, File ▸ Open With and the window call it as they land
// shortcut: an mdfind child, unsorted; upgrade to NSMetadataQuery sorted by kMDItemLastUsedDate when Recents needs Finder's order.
/// Finder's Recents: the files Spotlight saw opened in the last 30 days.
pub fn recents() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME") else {
        return Vec::new();
    };
    Command::new("mdfind")
        .arg("-onlyin")
        .arg(home)
        .arg("kMDItemLastUsedDate >= $time.today(-30)")
        .output()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
}

#[allow(dead_code)] // the sidebar, File ▸ Open With and the window call it as they land
/// macOS has no FileManager1: Finder's reveal comes from Apple Events, so nothing is served.
pub fn serve_file_manager(
    _on_request: impl Fn(ShowRequest) + Send + Sync + 'static,
) -> std::io::Result<()> {
    Ok(())
}
