use std::ffi::OsStr;
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use bk::portal::{file_path, file_uri};

use crate::{ops, platform};

const INFO: &str = ".trashinfo";
const STICKY: u32 = 0o1000;

/// `Path=` of a `.trashinfo`: the path's bytes URL-escaped, `/` kept (Trash spec 1.0).
pub fn escape(path: &Path) -> String {
    file_uri(path)["file://".len()..].to_owned()
}

/// The path a `Path=` value holds; none for a relative one that climbs with `..`, which the spec forbids.
pub fn unescape(value: &str) -> Option<PathBuf> {
    let path = if value.starts_with('/') {
        file_path(&format!("file://{value}"))?
    } else {
        file_path(&format!("file:///{value}"))?
            .strip_prefix("/")
            .ok()?
            .to_path_buf()
    };
    (!path.components().any(|part| part == Component::ParentDir)).then_some(path)
}

pub fn info(path: &Path, deleted: &str) -> String {
    format!(
        "[Trash Info]\nPath={}\nDeletionDate={deleted}\n",
        escape(path)
    )
}

/// The first `key=` value of the `[Trash Info]` group of a `.trashinfo`.
fn info_value<'a>(contents: &'a str, key: &str) -> Option<&'a str> {
    let mut in_group = false;
    contents.lines().map(str::trim).find_map(|line| {
        if line.starts_with('[') {
            in_group = line == "[Trash Info]";
            None
        } else {
            in_group
                .then(|| line.strip_prefix(key)?.strip_prefix('='))
                .flatten()
        }
    })
}

/// The first `Path=` of the `[Trash Info]` group of a `.trashinfo`.
pub fn info_path(contents: &str) -> Option<PathBuf> {
    unescape(info_value(contents, "Path")?)
}

// Dates of `deletion_date`'s fixed shape compare as text.
fn is_deletion_date(value: &str) -> bool {
    value.len() == 19
        && value.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            10 => byte == b'T',
            13 | 16 => byte == b':',
            _ => byte.is_ascii_digit(),
        })
}

/// `DeletionDate=` in local time, `YYYY-MM-DDThh:mm:ss`.
pub fn deletion_date(time: SystemTime) -> String {
    let Some(local) = crate::format::local_tm(time) else {
        return String::new();
    };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        local.tm_year + 1900,
        local.tm_mon + 1,
        local.tm_mday,
        local.tm_hour,
        local.tm_min,
        local.tm_sec
    )
}

fn user() -> u32 {
    // SAFETY: getuid has no preconditions and cannot fail.
    unsafe { libc::getuid() }
}

/// Makes `trash` with its `files/` and `info/`; it must be a real directory of this user, not a symlink.
fn prepare(trash: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(trash)?;
    let metadata = fs::symlink_metadata(trash)?;
    if !metadata.is_dir() || metadata.uid() != user() {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    ["files", "info"].iter().try_for_each(|dir| {
        DirBuilder::new()
            .mode(0o700)
            .create(trash.join(dir))
            .or_else(exists)
    })
}

fn exists(error: io::Error) -> io::Result<()> {
    match error.kind() {
        io::ErrorKind::AlreadyExists => Ok(()),
        _ => Err(error),
    }
}

/// The trash `path` (absolute) goes to and the path its `.trashinfo` records: the home trash on the home device, else `$topdir/.Trash/$uid` or `$topdir/.Trash-$uid`.
fn trash_for(path: &Path, home_trash: &Path) -> io::Result<(PathBuf, PathBuf)> {
    let device = fs::symlink_metadata(path)?.dev();
    let home_device = home_trash
        .ancestors()
        .find_map(|dir| fs::metadata(dir).ok())
        .map(|metadata| metadata.dev());
    if home_device == Some(device) {
        prepare(home_trash)?;
        return Ok((home_trash.to_path_buf(), path.to_path_buf()));
    }
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let top = parent
        .ancestors()
        .take_while(|dir| fs::metadata(dir).is_ok_and(|metadata| metadata.dev() == device))
        .last()
        .ok_or(io::ErrorKind::InvalidInput)?;
    let recorded = path
        .strip_prefix(top)
        .map_err(|_| io::ErrorKind::InvalidInput)?
        .to_path_buf();
    let shared = top.join(".Trash");
    let shared_usable = fs::symlink_metadata(&shared)
        .is_ok_and(|metadata| metadata.is_dir() && metadata.mode() & STICKY != 0);
    let mine = shared.join(user().to_string());
    if shared_usable && prepare(&mine).is_ok() {
        return Ok((mine, recorded));
    }
    let own = top.join(format!(".Trash-{}", user()));
    prepare(&own)?;
    Ok((own, recorded))
}

/// Moves `path` into its trash as Trash spec 1.0 says and returns where it lies under `files/`.
pub fn put(path: &Path, home_trash: &Path) -> io::Result<PathBuf> {
    let file_name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    let parent = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let path = fs::canonicalize(parent)?.join(file_name);
    let is_dir = fs::symlink_metadata(&path)?.is_dir();
    let (trash, recorded) = trash_for(&path, home_trash)?;
    let entry = info(&recorded, &deletion_date(SystemTime::now()));
    let mut n = 0;
    loop {
        n += 1;
        let name = match n {
            1 => file_name.to_os_string(),
            _ => ops::renamed(&file_name.to_string_lossy(), is_dir, n, ops::numbered).into(),
        };
        let target = trash.join("files").join(&name);
        if fs::symlink_metadata(&target).is_ok() {
            continue;
        }
        let mut info_name = name;
        info_name.push(INFO);
        let info_file = trash.join("info").join(info_name);
        // The info file is claimed first with O_EXCL, so two trashers never pick the same name.
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&info_file)
        {
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            file => file?,
        };
        let moved = file
            .write_all(entry.as_bytes())
            .and_then(|()| platform::rename_new(&path, &target));
        return match moved {
            Ok(()) => Ok(target),
            Err(error) => {
                let _ = fs::remove_file(&info_file);
                Err(error)
            }
        };
    }
}

fn info_file(trashed: &Path) -> Option<PathBuf> {
    let files = trashed.parent()?;
    if files.file_name()? != "files" {
        return None;
    }
    let mut name = trashed.file_name()?.to_os_string();
    name.push(INFO);
    Some(files.parent()?.join("info").join(name))
}

/// Where an item in a trash's `files/` came from, read from its `.trashinfo`; a top directory's trash may only name paths under it.
pub fn original(trashed: &Path) -> Option<PathBuf> {
    let info = info_file(trashed)?;
    // A regular file only: reading a FIFO planted as an info file would block the window.
    if !fs::symlink_metadata(&info).is_ok_and(|metadata| metadata.is_file()) {
        return None;
    }
    let recorded = info_path(&fs::read_to_string(info).ok()?)?;
    let trash = trashed.parent()?.parent()?;
    let base = trash.parent()?;
    let shared = base.file_name() == Some(OsStr::new(".Trash"));
    let own = trash
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(".Trash-"));
    match (recorded.is_absolute(), shared) {
        (true, _) => (!shared && !own).then_some(recorded),
        (false, true) => Some(base.parent()?.join(recorded)),
        (false, false) => Some(base.join(recorded)),
    }
}

/// Drops the `.trashinfo` of an item that left `files/`; a trash without info files is left alone.
pub fn forget(trashed: &Path) -> io::Result<()> {
    match info_file(trashed).map(fs::remove_file) {
        Some(Err(error)) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Deletes every item of a trash folder, each before its `.trashinfo`, then the stale `directorysizes`.
pub fn empty(files: &Path) -> io::Result<()> {
    let listed: Vec<PathBuf> = fs::read_dir(files)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<_>>()?;
    for path in listed {
        ops::remove_item(&path)?;
        forget(&path)?;
    }
    match files
        .parent()
        .filter(|_| files.file_name() == Some(OsStr::new("files")))
    {
        Some(trash) => {
            fs::remove_file(trash.join("directorysizes")).or_else(|error| match error.kind() {
                io::ErrorKind::NotFound => Ok(()),
                _ => Err(error),
            })
        }
        None => Ok(()),
    }
}

/// Deletes the items of a trash folder whose `DeletionDate=` is before `cutoff` (a `deletion_date`), as Finder's
/// 30-day setting does; an item without a readable date, or one that cannot be deleted, stays.
pub fn purge(files: &Path, cutoff: &str) {
    for trashed in fs::read_dir(files)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
    {
        let contents = info_file(&trashed)
            .filter(|info| fs::symlink_metadata(info).is_ok_and(|metadata| metadata.is_file()))
            .and_then(|info| fs::read_to_string(info).ok());
        let expired = contents
            .as_deref()
            .and_then(|contents| info_value(contents, "DeletionDate"))
            .is_some_and(|deleted| is_deletion_date(deleted) && deleted < cutoff);
        if expired && ops::remove_item(&trashed).is_ok() {
            let _ = forget(&trashed);
        }
    }
}

/// The `files/` folder of each trash of this user on the volumes mounted at `tops` (Trash spec 1.0:
/// `$topdir/.Trash/$uid` or `$topdir/.Trash-$uid`), which Empty Trash empties with the home trash.
pub fn volume_trashes(tops: &[PathBuf]) -> Vec<PathBuf> {
    let uid = user().to_string();
    tops.iter()
        .flat_map(|top| {
            [
                top.join(".Trash").join(&uid).join("files"),
                top.join(format!(".Trash-{uid}")).join("files"),
            ]
        })
        .filter(|files| files.is_dir())
        .collect()
}

/// Whether a trash folder holds anything; Finder's own `.DS_Store` in `~/.Trash` does not count.
pub fn has_items(files: &Path) -> bool {
    fs::read_dir(files).is_ok_and(|mut entries| {
        entries.any(|entry| entry.is_ok_and(|entry| entry.file_name() != ".DS_Store"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fushi-trash-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.canonicalize().unwrap()
    }

    #[test]
    fn escape_and_unescape_round_trip_and_refuse_parent_dirs() {
        let path = Path::new("/home/ana/Mis notas/año 100%.txt");
        assert_eq!(escape(path), "/home/ana/Mis%20notas/a%C3%B1o%20100%25.txt");
        assert_eq!(unescape(&escape(path)).unwrap(), path);
        assert_eq!(
            unescape("photos/a%20b.png").unwrap(),
            Path::new("photos/a b.png")
        );
        assert_eq!(unescape("../etc/passwd"), None);
    }

    #[test]
    fn info_path_reads_only_the_trash_info_group() {
        let contents = "[Other]\nPath=/wrong\n[Trash Info]\nPath=/home/ana/a%20b\nDeletionDate=2004-08-31T22:32:08\n";
        assert_eq!(info_path(contents).unwrap(), Path::new("/home/ana/a b"));
        assert_eq!(info_path("[Trash Info]\nPath=../up\nPath=/second\n"), None);
        let written = info(Path::new("/x y"), "2026-11-27T10:00:00");
        assert_eq!(
            written,
            "[Trash Info]\nPath=/x%20y\nDeletionDate=2026-11-27T10:00:00\n"
        );
        assert_eq!(info_path(&written).unwrap(), Path::new("/x y"));
    }

    #[test]
    fn deletion_date_has_the_spec_shape() {
        let date = deletion_date(SystemTime::now());
        let bytes = date.as_bytes();
        assert_eq!(bytes.len(), 19);
        assert_eq!(
            (bytes[4], bytes[7], bytes[10], bytes[13], bytes[16]),
            (b'-', b'-', b'T', b':', b':')
        );
    }

    #[test]
    fn put_records_the_path_numbers_clashes_and_puts_back() {
        let dir = scratch("put");
        let trash = dir.join("data/Trash");
        fs::write(dir.join("nota.txt"), "one").unwrap();
        let first = put(&dir.join("nota.txt"), &trash).unwrap();
        fs::write(dir.join("nota.txt"), "two").unwrap();
        let second = put(&dir.join("nota.txt"), &trash).unwrap();
        assert_eq!(first, trash.join("files/nota.txt"));
        assert_eq!(second, trash.join("files/nota 2.txt"));
        assert!(!dir.join("nota.txt").exists());
        let info = fs::read_to_string(trash.join("info/nota 2.txt.trashinfo")).unwrap();
        assert!(info.starts_with(&format!(
            "[Trash Info]\nPath={}\nDeletionDate=",
            escape(&dir.join("nota.txt"))
        )));
        assert_eq!(original(&second).unwrap(), dir.join("nota.txt"));

        crate::ops::put_back(&second, &dir.join("nota.txt")).unwrap();
        assert_eq!(fs::read_to_string(dir.join("nota.txt")).unwrap(), "two");
        assert!(!trash.join("info/nota 2.txt.trashinfo").exists());
        assert!(crate::ops::put_back(&first, &dir.join("nota.txt")).is_err());
        assert_eq!(fs::read_to_string(dir.join("nota.txt")).unwrap(), "two");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn original_resolves_relative_paths_from_the_top_directory() {
        let dir = scratch("top");
        let trash = dir.join(".Trash-1000");
        fs::create_dir_all(trash.join("files/a")).unwrap();
        fs::create_dir_all(trash.join("info")).unwrap();
        fs::write(
            trash.join("info/a.trashinfo"),
            info(Path::new("docs/a"), ""),
        )
        .unwrap();
        assert_eq!(
            original(&trash.join("files/a")).unwrap(),
            dir.join("docs/a")
        );
        let shared = dir.join(".Trash/1000");
        fs::create_dir_all(shared.join("files/b")).unwrap();
        fs::create_dir_all(shared.join("info")).unwrap();
        fs::write(shared.join("info/b.trashinfo"), info(Path::new("b"), "")).unwrap();
        assert_eq!(original(&shared.join("files/b")).unwrap(), dir.join("b"));
        fs::write(
            trash.join("info/a.trashinfo"),
            info(Path::new("/etc/x"), ""),
        )
        .unwrap();
        assert_eq!(original(&trash.join("files/a")), None);
        assert_eq!(original(&dir.join("plain")), None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn volume_trashes_finds_this_users_trash_on_each_volume() {
        let (a, b) = (scratch("volume-a"), scratch("volume-b"));
        let uid = user();
        fs::create_dir_all(a.join(format!(".Trash-{uid}/files"))).unwrap();
        fs::create_dir_all(b.join(format!(".Trash/{uid}/files"))).unwrap();
        let found = volume_trashes(&[a.clone(), b.clone(), PathBuf::from("/nowhere")]);
        assert_eq!(
            found,
            vec![
                a.join(format!(".Trash-{uid}/files")),
                b.join(format!(".Trash/{uid}/files"))
            ]
        );
        fs::remove_dir_all(a).unwrap();
        fs::remove_dir_all(b).unwrap();
    }

    #[test]
    fn empty_removes_items_then_their_info_and_directorysizes() {
        let dir = scratch("empty");
        let trash = dir.join("Trash");
        fs::write(dir.join("a"), "a").unwrap();
        fs::create_dir_all(dir.join("folder/inner")).unwrap();
        put(&dir.join("a"), &trash).unwrap();
        put(&dir.join("folder"), &trash).unwrap();
        fs::write(trash.join("directorysizes"), "16384 15803468 folder\n").unwrap();
        assert!(has_items(&trash.join("files")));
        empty(&trash.join("files")).unwrap();
        assert!(!has_items(&trash.join("files")));
        assert_eq!(fs::read_dir(trash.join("info")).unwrap().count(), 0);
        assert!(!trash.join("directorysizes").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn purge_deletes_only_items_trashed_before_the_cutoff() {
        let dir = scratch("purge");
        let trash = dir.join("Trash");
        prepare(&trash).unwrap();
        for (name, deleted) in [
            ("old.txt", Some("2026-09-01T10:00:00")),
            ("new.txt", Some("2026-11-20T10:00:00")),
            ("odd.txt", Some("yesterday")),
            ("bare.txt", None),
        ] {
            fs::write(trash.join("files").join(name), "").unwrap();
            if let Some(deleted) = deleted {
                let info = info(&dir.join(name), deleted);
                fs::write(trash.join("info").join(format!("{name}{INFO}")), info).unwrap();
            }
        }
        purge(&trash.join("files"), "2026-10-28T10:00:00");
        let mut left: Vec<_> = fs::read_dir(trash.join("files"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        left.sort();
        assert_eq!(left, ["bare.txt", "new.txt", "odd.txt"]);
        assert!(!trash.join("info/old.txt.trashinfo").exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
