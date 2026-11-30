use std::collections::HashMap;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex, Weak};
use std::time::Instant;

use block2::RcBlock;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject};
use objc2::{AnyThread, msg_send};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSCalibratedRGBColorSpace, NSColorSpace,
    NSGraphicsContext, NSImage, NSWorkspace,
};
use objc2_foundation::{
    NSDictionary, NSFileManager, NSPoint, NSRect, NSSize, NSString, NSURL,
    NSURLLocalizedTypeDescriptionKey,
};

use crate::places::{Place, PlaceKind};
use crate::platform::burst::Burst;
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

/// The PNG of the icon Finder shows for `path`, `size` pixels square: its thumbnail once QuickLook has
/// made one, as Finder's icon preview, else the artwork for that size, scaled with AppKit's own filter.
pub fn icon(path: &Path, size: u32) -> Option<Vec<u8>> {
    if let Some(png) = thumbnail(path, size) {
        return Some(png);
    }
    square_png(
        &NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path.to_str()?)),
        size,
    )
}

// `image` drawn `size` pixels square, fitted inside with its proportions kept.
fn square_png(image: &NSImage, size: u32) -> Option<Vec<u8>> {
    let pixels = size as isize;
    // SAFETY: null planes make the bitmap own its pixels, and the color space name is AppKit's constant.
    let bitmap = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            pixels,
            pixels,
            8,
            4,
            true,
            false,
            NSCalibratedRGBColorSpace,
            0,
            0,
        )
    }?
    .bitmapImageRepByRetaggingWithColorSpace(&NSColorSpace::sRGBColorSpace())?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap)?;
    let previous = NSGraphicsContext::currentContext();
    NSGraphicsContext::setCurrentContext(Some(&context));
    let side = f64::from(size);
    let natural = image.size();
    let scale = (side / natural.width.max(1.0)).min(side / natural.height.max(1.0));
    let (width, height) = (natural.width * scale, natural.height * scale);
    let origin = NSPoint::new((side - width) / 2.0, (side - height) / 2.0);
    image.drawInRect(NSRect::new(origin, NSSize::new(width, height)));
    NSGraphicsContext::setCurrentContext(previous.as_deref());
    // SAFETY: an empty properties dictionary is valid for PNG.
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(png.to_vec())
}

#[link(name = "QuickLookThumbnailing", kind = "framework")]
unsafe extern "C" {}

type IconKey = (PathBuf, u32);

// Thumbnails QuickLook made, by file and size in pixels: None while one is made or when a file has none.
static THUMBNAILS: LazyLock<Mutex<HashMap<IconKey, Option<Vec<u8>>>>> =
    LazyLock::new(Mutex::default);
// The thumbnails made since the views last asked, and how to wake each view still open.
static MADE: Mutex<Vec<IconKey>> = Mutex::new(Vec::new());
static ICON_WAKERS: Mutex<Vec<Weak<bk::platform::WakeHandle>>> = Mutex::new(Vec::new());
// QLThumbnailGenerationRequestRepresentationTypeThumbnail (QLThumbnailGenerationRequest.h).
const THUMBNAIL_REPRESENTATION: usize = 1 << 2;

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

// The thumbnail of `path` once QuickLook made it; the first call asks for it. Folders and bundles show
// their icons, as Finder's.
fn thumbnail(path: &Path, size: u32) -> Option<Vec<u8>> {
    let key = (path.to_path_buf(), size);
    {
        let mut made = lock(&THUMBNAILS);
        if let Some(found) = made.get(&key) {
            return found.clone();
        }
        made.insert(key.clone(), None);
    }
    if !path.is_dir() {
        request_thumbnail(key);
    }
    None
}

// Asks QLThumbnailGenerator, in icon mode as Finder's icon preview, for a thumbnail off the UI thread; it
// lands in THUMBNAILS and wakes the window.
fn request_thumbnail(key: IconKey) {
    let (Some(requests), Some(generators)) = (
        AnyClass::get(c"QLThumbnailGenerationRequest"),
        AnyClass::get(c"QLThumbnailGenerator"),
    ) else {
        return;
    };
    let Some(text) = key.0.to_str() else {
        return;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(text));
    let side = f64::from(key.1);
    let done = RcBlock::new(move |thumbnail: *mut AnyObject, _error: *mut AnyObject| {
        // SAFETY: QuickLook hands a live QLThumbnailRepresentation or null; its NSImage is a property.
        let image: Option<Retained<NSImage>> = unsafe { thumbnail.as_ref() }
            .and_then(|thumbnail| unsafe { msg_send![thumbnail, NSImage] });
        let png = image.and_then(|image| square_png(&image, key.1));
        lock(&THUMBNAILS).insert(key.clone(), png);
        lock(&MADE).push(key.clone());
        lock(&ICON_WAKERS).retain(|waker| waker.upgrade().inspect(|waker| waker.wake()).is_some());
    });
    // SAFETY: the selectors and argument types are QuickLookThumbnailing's (QLThumbnailGenerationRequest.h,
    // QLThumbnailGenerator.h); the generator copies the block.
    unsafe {
        let allocated: Allocated<AnyObject> = msg_send![requests, alloc];
        let request: Option<Retained<AnyObject>> = msg_send![
            allocated,
            initWithFileAtURL: &*url,
            size: NSSize::new(side, side),
            scale: 1.0f64,
            representationTypes: THUMBNAIL_REPRESENTATION,
        ];
        let Some(request) = request else {
            return;
        };
        let _: () = msg_send![&request, setIconMode: true];
        let generator: Retained<AnyObject> = msg_send![generators, sharedGenerator];
        let _: () = msg_send![
            &generator,
            generateBestRepresentationForRequest: &*request,
            completionHandler: &*done,
        ];
    }
}

/// Wakes a view each time an icon changes until it drops the handle: QuickLook's thumbnails arrive off the UI thread.
pub fn add_icon_waker(waker: Weak<bk::platform::WakeHandle>) {
    lock(&ICON_WAKERS).push(waker);
}

/// The icons that changed since the last call, by file and size in pixels.
pub fn changed_icons() -> Vec<(PathBuf, u32)> {
    std::mem::take(&mut *lock(&MADE))
}

pub fn open(path: &Path) {
    if let Ok(mut child) = Command::new("open").arg(path).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// The Mac's name as Sharing settings set it, which Finder's computer row shows.
pub fn computer_name() -> String {
    Command::new("scutil")
        .args(["--get", "ComputerName"])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_default()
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

pub fn open_with(path: &Path, app: &App) -> std::io::Result<()> {
    let mut child = Command::new("open")
        .arg("-a")
        .arg(&app.path)
        .arg(path)
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// The volumes in `/Volumes`; the boot volume is the link to `/` there and does not eject.
pub fn volumes() -> Vec<Volume> {
    use std::os::unix::fs::MetadataExt;
    let (Ok(entries), Ok(folder)) = (std::fs::read_dir("/Volumes"), std::fs::metadata("/Volumes"))
    else {
        return Vec::new();
    };
    // A mount point lies on a device of its own; a plain folder left in /Volumes is no volume.
    let mounted =
        |path: &Path| std::fs::metadata(path).is_ok_and(|metadata| metadata.dev() != folder.dev());
    entries
        .flatten()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .filter(|entry| mounted(&entry.path()))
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

/// Unmounts and ejects the volume; `force` unmounts it even in use (`diskutil unmount force`). An open file makes it
/// fail with `ResourceBusy`.
pub fn eject(volume: &Volume, force: bool) -> io::Result<()> {
    if force {
        let unmounted = Command::new("diskutil")
            .args(["unmount", "force"])
            .arg(&volume.id)
            .status()?;
        return if unmounted.success() {
            Ok(())
        } else {
            Err(io::Error::other("diskutil unmount force failed"))
        };
    }
    let url = file_url(Path::new(&volume.id)).ok_or(io::ErrorKind::InvalidInput)?;
    NSWorkspace::sharedWorkspace()
        .unmountAndEjectDeviceAtURL_error(&url)
        .map_err(|error| {
            // fBsyErr (-47): a file on the volume is open.
            let kind = if error.code() == -47 {
                io::ErrorKind::ResourceBusy
            } else {
                io::ErrorKind::Other
            };
            io::Error::new(kind, error.localizedDescription().to_string())
        })
}

/// Calls `changed` with the volumes at once and each time `/Volumes` gains or loses one, until the `Watcher` drops.
pub fn watch_volumes(changed: impl Fn(Vec<Volume>) + Send + Sync + 'static) -> io::Result<Watcher> {
    let changed = std::sync::Arc::new(changed);
    let first = changed.clone();
    std::thread::spawn(move || first(volumes()));
    watch(vec![PathBuf::from("/Volumes")], move |_| changed(volumes()))
}

/// A Spotlight search under way; dropping it ends `mdfind`.
pub struct Search(Option<std::process::Child>);

impl Drop for Search {
    fn drop(&mut self) {
        if let Some(child) = &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Finds what under `scope` (home for This Mac) matches `query` in its name or contents, through Spotlight
/// (`mdfind`), as a Finder search does: `found` gets each batch, then an empty one with `true` when the search ends.
pub fn search(
    query: String,
    scope: PathBuf,
    found: impl Fn(Vec<PathBuf>, bool) + Send + 'static,
) -> Search {
    let child = Command::new("mdfind")
        .arg("-onlyin")
        .arg(&scope)
        .arg(&query)
        .stdout(std::process::Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        found(Vec::new(), true);
        return Search(None);
    };
    if let Some(stdout) = child.stdout.take() {
        std::thread::spawn(move || {
            use std::io::BufRead;
            let (mut batch, mut since) = (Vec::new(), Instant::now());
            for line in std::io::BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
            {
                batch.push(PathBuf::from(line));
                if since.elapsed() >= std::time::Duration::from_millis(100) {
                    found(std::mem::take(&mut batch), false);
                    since = Instant::now();
                }
            }
            if !batch.is_empty() {
                found(batch, false);
            }
            found(Vec::new(), true);
        });
    }
    Search(Some(child))
}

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

/// macOS has no FileManager1: Finder's reveal comes from Apple Events, so nothing is served.
pub fn serve_file_manager(
    _on_request: impl Fn(ShowRequest) + Send + Sync + 'static,
) -> std::io::Result<()> {
    Ok(())
}

/// macOS draws the icons NSWorkspace gives, which no icon theme setting changes.
pub fn icon_revision() -> u64 {
    0
}

/// Watches until it drops: dropping it closes the pipe that ends the watcher thread.
pub struct Watcher {
    _stop: io::PipeWriter,
}

fn kevent(ident: i32, filter: i16, fflags: u32, udata: usize) -> libc::kevent {
    libc::kevent {
        ident: ident as usize,
        filter,
        flags: libc::EV_ADD | libc::EV_CLEAR,
        fflags,
        data: 0,
        udata: udata as *mut libc::c_void,
    }
}

/// Calls `changed` on its own thread with the folders whose entries were added, removed or renamed, a burst at a
/// time: kqueue's `EVFILT_VNODE` on each folder. A folder that cannot be opened is left out.
pub fn watch(
    folders: Vec<PathBuf>,
    changed: impl Fn(Vec<PathBuf>) + Send + 'static,
) -> io::Result<Watcher> {
    let opened: Vec<(std::fs::File, PathBuf)> = folders
        .into_iter()
        .filter_map(|folder| {
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_EVTONLY)
                .open(&folder)
                .ok()?;
            Some((file, folder))
        })
        .collect();
    let (stopped, stop) = io::pipe()?;
    // SAFETY: kqueue takes no arguments; it returns -1 or a new descriptor that nothing else owns.
    let queue = match unsafe { libc::kqueue() } {
        -1 => return Err(io::Error::last_os_error()),
        // SAFETY: the descriptor is new and owned by this `OwnedFd` alone.
        descriptor => unsafe { OwnedFd::from_raw_fd(descriptor) },
    };
    let vnode = libc::NOTE_WRITE
        | libc::NOTE_DELETE
        | libc::NOTE_RENAME
        | libc::NOTE_ATTRIB
        | libc::NOTE_EXTEND;
    let mut changes: Vec<libc::kevent> = opened
        .iter()
        .enumerate()
        .map(|(index, (file, _))| kevent(file.as_raw_fd(), libc::EVFILT_VNODE, vnode, index))
        .collect();
    changes.push(kevent(
        stopped.as_raw_fd(),
        libc::EVFILT_READ,
        0,
        usize::MAX,
    ));
    // SAFETY: `changes` holds `changes.len()` initialized kevents, and no event list is asked for.
    let registered = unsafe {
        libc::kevent(
            queue.as_raw_fd(),
            changes.as_ptr(),
            changes.len() as i32,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
        )
    };
    if registered == -1 {
        return Err(io::Error::last_os_error());
    }
    std::thread::spawn(move || {
        let _stopped = stopped;
        let mut burst = Burst::default();
        let mut events = [kevent(0, 0, 0, 0); 8];
        loop {
            let wait = burst.wait(Instant::now()).map(|wait| libc::timespec {
                tv_sec: wait.as_secs() as libc::time_t,
                tv_nsec: wait.subsec_nanos() as libc::c_long,
            });
            let timeout = wait
                .as_ref()
                .map_or(std::ptr::null(), |wait| wait as *const _);
            // SAFETY: `events` has room for its length of kevents, and `timeout` is null or points at `wait`.
            let count = unsafe {
                libc::kevent(
                    queue.as_raw_fd(),
                    std::ptr::null(),
                    0,
                    events.as_mut_ptr(),
                    events.len() as i32,
                    timeout,
                )
            };
            if count == -1 {
                if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return;
            }
            let now = Instant::now();
            for event in &events[..count as usize] {
                // The pipe's end of file, when the `Watcher` drops, is the only event without a folder.
                let Some((_, folder)) = opened.get(event.udata as usize) else {
                    return;
                };
                burst.add(folder.clone(), now);
            }
            if let Some(folders) = burst.take_due(now) {
                changed(folders);
            }
        }
    });
    Ok(Watcher { _stop: stop })
}

/// Whether `path` is a bundle Finder shows as one item, such as an app.
pub fn is_package(path: &Path) -> bool {
    path.to_str().is_some_and(|path| {
        NSWorkspace::sharedWorkspace().isFilePackageAtPath(&NSString::from_str(path))
    })
}

/// The value of the extended attribute `name` of `path`, following a symlink; None when it has none.
pub fn attribute(path: &Path, name: &str) -> Option<Vec<u8>> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let name = std::ffi::CString::new(name).ok()?;
    // SAFETY: both strings are NUL-terminated; a null buffer of size 0 asks only for the value's size.
    let size =
        unsafe { libc::getxattr(path.as_ptr(), name.as_ptr(), std::ptr::null_mut(), 0, 0, 0) };
    let mut value = vec![0u8; usize::try_from(size).ok()?];
    // SAFETY: `value` holds `value.len()` writable bytes for the call to fill.
    let read = unsafe {
        libc::getxattr(
            path.as_ptr(),
            name.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
            0,
            0,
        )
    };
    value.truncate(usize::try_from(read).ok()?);
    Some(value)
}

/// Sets the extended attribute `name` of `path`; an empty `value` removes it.
pub fn set_attribute(path: &Path, name: &str, value: &[u8]) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())?;
    let name = std::ffi::CString::new(name)?;
    // SAFETY: both strings are NUL-terminated and `value` is readable for its length.
    let result = unsafe {
        match value.is_empty() {
            true => libc::removexattr(path.as_ptr(), name.as_ptr(), 0),
            false => libc::setxattr(
                path.as_ptr(),
                name.as_ptr(),
                value.as_ptr().cast(),
                value.len(),
                0,
                0,
            ),
        }
    };
    match (result, std::io::Error::last_os_error()) {
        (0, _) => Ok(()),
        (_, error) if value.is_empty() && error.raw_os_error() == Some(libc::ENOATTR) => Ok(()),
        (_, error) => Err(error),
    }
}
