use std::fs;
use std::path::{self, Path, PathBuf};

use bk::app::Shortcut;
use bk::prelude::*;
use torin::prelude::Gaps;

use crate::folder::natural_order;
use crate::localize::tr;
use crate::platform;

const ROWS_SHOWN: usize = 10;

/// The path Go to Folder means by `typed`: `~` is the home folder, and a relative path starts in `current`, or at
/// home where the window shows no folder (Recents, a search); `.` and `..` are taken by name, as Finder's.
pub fn resolve(typed: &str, home: &Path, current: &Path) -> PathBuf {
    let typed = typed.trim();
    let base = match current.is_absolute() {
        true => current,
        false => home,
    };
    let joined = match typed.strip_prefix('~') {
        Some("") => home.to_path_buf(),
        Some(rest) if rest.starts_with('/') => home.join(rest.trim_start_matches('/')),
        // `~ana/Docs`: another user's home, as Finder's tilde expansion; an unknown user is a plain name.
        Some(rest) => {
            let (user, after) = rest.split_once('/').unwrap_or((rest, ""));
            match home_of(user) {
                Some(their_home) => their_home.join(after),
                None => base.join(typed),
            }
        }
        _ => base.join(typed),
    };
    joined.components().fold(PathBuf::new(), |mut path, part| {
        match part {
            path::Component::ParentDir => {
                path.pop();
            }
            path::Component::CurDir => {}
            part => path.push(part),
        }
        path
    })
}

/// The home folder of the account `user` (POSIX `getpwnam_r`).
fn home_of(user: &str) -> Option<PathBuf> {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::CString::new(user).ok()?;
    let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
    let mut buffer = vec![0 as libc::c_char; 4096];
    let mut found = std::ptr::null_mut();
    // SAFETY: the buffers outlive the call; `found` is null or points at `entry`, whose strings live in `buffer`.
    unsafe {
        let code = libc::getpwnam_r(
            name.as_ptr(),
            entry.as_mut_ptr(),
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        );
        (code == 0 && !found.is_null()).then(|| {
            let dir = std::ffi::CStr::from_ptr((*found).pw_dir);
            PathBuf::from(std::ffi::OsStr::from_bytes(dir.to_bytes()))
        })
    }
}

/// The folders that complete `typed`: inside the folder before its last "/", those whose name starts with what follows,
/// ignoring case, hidden ones only when that starts with "."; in Finder's name order.
pub fn completions(typed: &str, home: &Path, current: &Path) -> Vec<PathBuf> {
    let cut = typed.rfind('/').map_or(0, |slash| slash + 1);
    let (folder, prefix) = typed.split_at(cut);
    let base = resolve(folder, home, current);
    let wanted = prefix.to_lowercase();
    let mut found: Vec<PathBuf> = fs::read_dir(base)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            path.is_dir()
                && name.to_lowercase().starts_with(&wanted)
                && (!name.starts_with('.') || prefix.starts_with('.'))
        })
        .collect();
    found.sort_by(|a, b| natural_order(&a.to_string_lossy(), &b.to_string_lossy()));
    found
}

/// What Tab makes of `typed`: its folder part and the longest name start the completions share, ending in "/" when
/// one folder is left.
pub fn complete(typed: &str, completions: &[PathBuf]) -> Option<String> {
    let folder = &typed[..typed.rfind('/').map_or(0, |slash| slash + 1)];
    let names: Vec<String> = completions
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    let first = names.first()?;
    if let [only] = names.as_slice() {
        return Some(format!("{folder}{only}/"));
    }
    let shared = first
        .char_indices()
        .map(|(at, letter)| at + letter.len_utf8())
        .take_while(|&end| names.iter().all(|name| name.get(..end) == first.get(..end)))
        .last()
        .map_or("", |end| &first[..end]);
    // Names that differ only in case share less than was typed («Documents», «docs» for «do»): keep the typing.
    match shared.chars().count() < typed[folder.len()..].chars().count() {
        true => Some(typed.to_owned()),
        false => Some(format!("{folder}{shared}")),
    }
}

/// Finder's Go to Folder panel: the path field, then the folders that complete it, or the recent ones while it is empty.
#[derive(PartialEq)]
pub struct GoToPanel {
    pub text: State<String>,
    pub chosen: State<Option<usize>>,
    pub rows: Vec<PathBuf>,
    pub on_key: Callback<NamedKey, ()>,
    pub go: Callback<PathBuf, ()>,
    pub close: Callback<(), ()>,
}

impl Component for GoToPanel {
    fn render(&self) -> impl IntoElement {
        let chosen = *self.chosen.read();
        let shown = self
            .rows
            .iter()
            .take(ROWS_SHOWN)
            .enumerate()
            .map(|(index, path)| {
                let (go, path) = (self.go.clone(), path.clone());
                let name = path.file_name().map_or_else(
                    || path.to_string_lossy().into_owned(),
                    |name| name.to_string_lossy().into_owned(),
                );
                rect()
                    .width(Size::fill())
                    .direction(Direction::Horizontal)
                    .cross_align(Alignment::Center)
                    .spacing(6.0)
                    .padding(Gaps::new_all(4.0))
                    .corner_radius(5.0)
                    .background_style(match chosen == Some(index) {
                        true => ShapeStyle::Role(Role::SelectedContent),
                        false => ShapeStyle::Clear,
                    })
                    .child(Image::system(Symbol::Folder).size(16.0))
                    .child(Text::new(name).line_limit(1))
                    .on_press(move |_| go.call(path.clone()))
                    .into_element()
            });
        let close = self.close.clone();
        VStack::new()
            .width(Size::px(460.0))
            .spacing(8.0)
            .child(
                SearchField::new(self.text, tr!("go-to-placeholder"))
                    .width(Size::fill())
                    .auto_focus(true)
                    .on_navigate(self.on_key.clone()),
            )
            .children(shown)
            .child(
                rect()
                    .width(Size::fill())
                    .direction(Direction::Horizontal)
                    .main_align(Alignment::End)
                    .child(
                        Button::new(tr!("cancel-button"))
                            .keyboard_shortcut(Shortcut::CANCEL_ACTION)
                            .on_press(move |_| close.call(())),
                    ),
            )
    }
}

/// The folder Go to Folder shows for `target` and what it selects there: a folder itself, or a file's folder with it.
pub fn destination(target: &Path) -> Option<(PathBuf, Vec<PathBuf>)> {
    match fs::metadata(target).ok()? {
        metadata if metadata.is_dir() => Some((target.to_path_buf(), Vec::new())),
        _ => Some((target.parent()?.to_path_buf(), vec![target.to_path_buf()])),
    }
}

/// The name a missing path gets in Finder's alert: the path as typed, or the home folder's name for "~".
pub fn shown_name(typed: &str, home: &Path) -> String {
    match typed.trim() {
        "~" => platform::display_name(home),
        typed => typed.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_expands_the_home_folder_and_relative_paths() {
        let (home, current) = (Path::new("/home/ana"), Path::new("/srv/data"));
        assert_eq!(resolve("~", home, current), home);
        assert_eq!(
            resolve("~/Documentos", home, current),
            home.join("Documentos")
        );
        assert_eq!(resolve("/etc", home, current), Path::new("/etc"));
        assert_eq!(resolve("logs", home, current), current.join("logs"));
        assert_eq!(resolve("../x/./y", home, current), Path::new("/srv/x/y"));
        assert_eq!(resolve("/usr/lib/..", home, current), Path::new("/usr"));
        assert_eq!(resolve("/..", home, current), Path::new("/"));
        // Recents and searches have no folder of their own.
        assert_eq!(resolve("logs", home, Path::new("")), home.join("logs"));
        // `~user`: root's home is /root on Linux, /var/root on macOS.
        let root = resolve("~root/x", home, current);
        assert!(root.is_absolute() && root.ends_with("root/x"));
        assert_eq!(
            resolve("~no-such-user-fushi", home, current),
            current.join("~no-such-user-fushi")
        );
    }

    #[test]
    fn completions_and_tab_follow_the_typed_prefix() {
        let dir = std::env::temp_dir().join(format!("fushi-goto-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for folder in ["Documentos", "Descargas", "Desktop", ".oculta"] {
            fs::create_dir_all(dir.join(folder)).unwrap();
        }
        fs::write(dir.join("Deberes.txt"), "").unwrap();
        let typed = format!("{}/de", dir.display());
        let found = completions(&typed, &dir, &dir);
        assert_eq!(found, vec![dir.join("Descargas"), dir.join("Desktop")]);
        assert_eq!(
            complete(&typed, &found).unwrap(),
            format!("{}/Des", dir.display())
        );
        let doc = completions(&format!("{}/doc", dir.display()), &dir, &dir);
        assert_eq!(
            complete(&format!("{}/doc", dir.display()), &doc).unwrap(),
            format!("{}/Documentos/", dir.display())
        );
        let clash = [dir.join("Documents"), dir.join("docs")];
        let typed = format!("{}/do", dir.display());
        assert_eq!(complete(&typed, &clash).unwrap(), typed);
        assert!(
            completions(&format!("{}/", dir.display()), &dir, &dir)
                .iter()
                .all(|path| !path.ends_with(".oculta"))
        );
        assert_eq!(
            destination(&dir.join("Deberes.txt")).unwrap(),
            (dir.clone(), vec![dir.join("Deberes.txt")])
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
