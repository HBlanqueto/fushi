use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::CStr;
use std::fs;
use std::mem::MaybeUninit;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use bk::app::{Publisher, use_dismiss_window, use_menu_action, use_published};
use bk::main_menu::{use_menu_enabled, use_menu_label};
use bk::platform::WindowControls;
use bk::prelude::*;
use bk::views::group::DisclosureGroup;
use bk::views::table::Table;

use crate::localize::tr;
use crate::menus::SHOW_INSPECTOR;
use crate::{format, icons, platform};

const LABEL_WIDTH: f32 = 77.0;
const VALUE_WIDTH: f32 = 160.0;

/// The value an Info window opens with: one window per item, as Finder's ⌘I (docs/finder-behavior/get-info.md).
#[derive(Clone, Debug, PartialEq)]
pub struct Info(pub PathBuf);

/// What one account may do with an item: one `rwx` triplet of its mode, in Finder's words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Privilege {
    ReadWrite,
    ReadOnly,
    WriteOnly,
    NoAccess,
}

/// The privilege of the triplet `shift` bits up in `mode` (6 owner, 3 group, 0 everyone).
pub fn privilege(mode: u32, shift: u32) -> Privilege {
    match (mode >> shift & 0o4 != 0, mode >> shift & 0o2 != 0) {
        (true, true) => Privilege::ReadWrite,
        (true, false) => Privilege::ReadOnly,
        (false, true) => Privilege::WriteOnly,
        (false, false) => Privilege::NoAccess,
    }
}

/// The triplet that applies to the user, in POSIX order: the owner's, else a group of theirs, else everyone's.
pub fn own_shift(owner: u32, group: u32, user: u32, groups: &[u32]) -> u32 {
    if user == owner {
        6
    } else if groups.contains(&group) {
        3
    } else {
        0
    }
}

/// Bytes, bytes on disk and items of `path` and all it holds, the folder included; a symlink counts as itself.
pub fn measure(path: &Path) -> (u64, u64, u64) {
    let Ok(metadata) = fs::symlink_metadata(path) else {
        return (0, 0, 0);
    };
    if !metadata.is_dir() {
        return (metadata.len(), metadata.blocks() * 512, 1);
    }
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| measure(&entry.path()))
        .fold((0, 0, 1), |total, item| {
            (total.0 + item.0, total.1 + item.1, total.2 + item.2)
        })
}

/// A count with a comma between thousands, as Finder writes exact byte counts ("27,660").
pub fn grouped(count: u64) -> String {
    let digits = count.to_string();
    digits
        .chars()
        .enumerate()
        .flat_map(|(index, digit)| {
            let comma = index > 0 && (digits.len() - index).is_multiple_of(3);
            comma.then_some(',').into_iter().chain([digit])
        })
        .collect()
}

fn privilege_name(privilege: Privilege) -> &'static str {
    match privilege {
        Privilege::ReadWrite => tr!("privilege-read-write"),
        Privilege::ReadOnly => tr!("privilege-read-only"),
        Privilege::WriteOnly => tr!("privilege-write-only"),
        Privilege::NoAccess => tr!("privilege-none"),
    }
}

fn access_summary(privilege: Privilege) -> &'static str {
    match privilege {
        Privilege::ReadWrite => tr!("access-read-write"),
        Privilege::ReadOnly => tr!("access-read-only"),
        Privilege::WriteOnly => tr!("access-write-only"),
        Privilege::NoAccess => tr!("access-none"),
    }
}

fn user_name(uid: u32) -> Option<String> {
    let mut entry = MaybeUninit::<libc::passwd>::uninit();
    let mut buffer = vec![0 as libc::c_char; 4096];
    let mut found = std::ptr::null_mut();
    // SAFETY: the buffers outlive the call; `found` is null or points at `entry`, whose strings live in `buffer`.
    unsafe {
        let code = libc::getpwuid_r(
            uid,
            entry.as_mut_ptr(),
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        );
        (code == 0 && !found.is_null()).then(|| {
            CStr::from_ptr((*found).pw_name)
                .to_string_lossy()
                .into_owned()
        })
    }
}

fn group_name(gid: u32) -> Option<String> {
    let mut entry = MaybeUninit::<libc::group>::uninit();
    let mut buffer = vec![0 as libc::c_char; 4096];
    let mut found = std::ptr::null_mut();
    // SAFETY: the buffers outlive the call; `found` is null or points at `entry`, whose strings live in `buffer`.
    unsafe {
        let code = libc::getgrgid_r(
            gid,
            entry.as_mut_ptr(),
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        );
        (code == 0 && !found.is_null()).then(|| {
            CStr::from_ptr((*found).gr_name)
                .to_string_lossy()
                .into_owned()
        })
    }
}

fn own_groups() -> Vec<u32> {
    // SAFETY: a zero count asks only for the number of groups and writes nothing.
    let count = unsafe { libc::getgroups(0, std::ptr::null_mut()) };
    let mut groups: Vec<u32> = vec![0; count.max(0) as usize];
    // SAFETY: `groups` holds `count` entries, which getgroups fills and reports.
    let filled = unsafe { libc::getgroups(count, groups.as_mut_ptr()) };
    groups.truncate(filled.max(0) as usize);
    // SAFETY: getegid has no preconditions and cannot fail.
    groups.push(unsafe { libc::getegid() });
    groups
}

/// Get Info's Where: the folders from the disk down to `folder`, joined by " ▸ ".
fn place(folder: &Path) -> String {
    let mut names: Vec<String> = folder.ancestors().map(platform::display_name).collect();
    names.reverse();
    names.join(tr!("path-separator"))
}

/// The first and last of `times`, as Get Summary Info shows a span of dates.
fn span(times: impl Iterator<Item = std::time::SystemTime>) -> String {
    let times: Vec<_> = times.collect();
    let shown =
        |time: Option<&std::time::SystemTime>| time.map(|time| format::date_absolute(*time));
    match (shown(times.iter().min()), shown(times.iter().max())) {
        (Some(first), Some(last)) if first == last => first,
        (Some(first), Some(last)) => format!("{first} – {last}"),
        _ => tr!("no-size").to_owned(),
    }
}

fn row(label: &'static str, value: String) -> impl IntoElement {
    HStack::new()
        .spacing(4.0)
        .child(
            rect()
                .width(Size::px(LABEL_WIDTH))
                .cross_align(Alignment::End)
                .child(Text::new(label).font(SUBHEADLINE)),
        )
        .child(
            rect()
                .width(Size::px(VALUE_WIDTH))
                .child(Text::new(value).font(SUBHEADLINE)),
        )
}

#[derive(PartialEq)]
pub struct InfoWindow(pub PathBuf);

impl Component for InfoWindow {
    // The inspector shows one item after another in the same window: a new item starts the view afresh.
    fn render_key(&self) -> DiffKey {
        DiffKey::from(&self.0)
    }

    fn render(&self) -> impl IntoElement {
        let path = self.0.clone();
        let name = platform::display_name(&path);
        let controls = WindowControls::get();
        let title = tr!("info-title", name = name.clone());
        use_hook(move || controls.set_title(title));
        let measured = use_published(None, {
            let path = path.clone();
            move |publisher| {
                std::thread::spawn(move || publisher.send(Some(measure(&path))));
            }
        });
        let metadata = fs::symlink_metadata(&path).ok();
        let is_dir = metadata.as_ref().is_some_and(|metadata| metadata.is_dir());
        let date = |time: Option<std::time::SystemTime>| {
            time.map_or_else(|| tr!("no-size").to_owned(), format::date_absolute)
        };
        let created = date(
            metadata
                .as_ref()
                .and_then(|metadata| metadata.created().ok()),
        );
        let modified_at = metadata
            .as_ref()
            .and_then(|metadata| metadata.modified().ok());
        let (header_size, size) = match *measured.read() {
            Some((bytes, disk, count)) => {
                let exact = format!("{} bytes", grouped(bytes));
                let disk = format::byte_count(disk);
                (
                    format::byte_count(bytes),
                    match is_dir {
                        true => tr!(
                            "info-on-disk-items",
                            size = exact,
                            disk = disk,
                            count = count
                        ),
                        false => tr!("info-on-disk", size = exact, disk = disk),
                    },
                )
            }
            None => (String::new(), tr!("no-size").to_owned()),
        };
        let place = path.parent().map(place).unwrap_or_default();
        let (mode, owner, group) = metadata.as_ref().map_or((0, 0, 0), |metadata| {
            (metadata.mode(), metadata.uid(), metadata.gid())
        });
        // SAFETY: getuid has no preconditions and cannot fail.
        let user = unsafe { libc::getuid() };
        let owner_name = user_name(owner).unwrap_or_else(|| owner.to_string());
        let accounts = vec![
            vec![
                match owner == user {
                    true => tr!("account-me", name = owner_name),
                    false => owner_name,
                },
                privilege_name(privilege(mode, 6)).to_owned(),
            ],
            vec![
                group_name(group).unwrap_or_else(|| group.to_string()),
                privilege_name(privilege(mode, 3)).to_owned(),
            ],
            vec![
                tr!("account-everyone").to_owned(),
                privilege_name(privilege(mode, 0)).to_owned(),
            ],
        ];
        let summary = access_summary(privilege(
            mode,
            own_shift(owner, group, user, &own_groups()),
        ));
        let icon = match icons::icon(&path, 32.0) {
            Some(png) => Image::data(png).size(32.0).into_element(),
            None => Image::system(match is_dir {
                true => Symbol::Folder,
                false => Symbol::Document,
            })
            .size(32.0)
            .into_element(),
        };
        let header = HStack::new()
            .width(Size::fill())
            .spacing(6.0)
            .child(
                rect()
                    .width(Size::px(44.0))
                    .height(Size::px(44.0))
                    .center()
                    .child(icon),
            )
            .child(
                VStack::new()
                    .width(Size::flex(1.0))
                    .spacing(2.0)
                    .cross_align(Alignment::Start)
                    .child(
                        HStack::new()
                            .width(Size::fill())
                            .child(
                                rect()
                                    .width(Size::flex(1.0))
                                    .child(Text::new(name.clone()).font(HEADLINE).line_limit(1)),
                            )
                            .child(Text::new(header_size).font(BODY)),
                    )
                    .child(
                        Text::new(format!(
                            "{} {}",
                            tr!("info-modified"),
                            modified_at.map(format::date_modified).unwrap_or_default()
                        ))
                        .font(SUBHEADLINE)
                        .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
                    ),
            );
        let general = VStack::new()
            .spacing(2.0)
            .cross_align(Alignment::Start)
            .child(row(tr!("info-kind"), platform::kind(&path, is_dir)))
            .child(row(tr!("info-size"), size))
            .child(row(tr!("info-where"), place))
            .child(row(tr!("info-created"), created))
            .child(row(tr!("info-modified"), date(modified_at)));
        ScrollView::new().expanded().child(
            VStack::new()
                .width(Size::fill())
                .padding(8.0)
                .spacing(8.0)
                .cross_align(Alignment::Start)
                .child(header)
                .child(Divider::new())
                .child(
                    DisclosureGroup::new(tr!("info-general"))
                        .expanded(true)
                        .child(general),
                )
                .child(Divider::new())
                .child(
                    DisclosureGroup::new(tr!("info-name-extension")).child(Text::new(
                        path.file_name()
                            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
                    )),
                )
                .child(Divider::new())
                .child(
                    DisclosureGroup::new(tr!("info-sharing"))
                        .child(Text::new(summary).font(SUBHEADLINE))
                        .child(
                            rect().height(Size::px(113.0)).child(
                                Table::new(
                                    tr!("info-sharing"),
                                    [tr!("name"), tr!("info-privilege")],
                                )
                                .rows(accounts),
                            ),
                        ),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privilege_reads_the_read_and_write_bits_of_each_triplet() {
        assert_eq!(privilege(0o644, 6), Privilege::ReadWrite);
        assert_eq!(privilege(0o644, 3), Privilege::ReadOnly);
        assert_eq!(privilege(0o733, 0), Privilege::WriteOnly);
        assert_eq!(privilege(0o700, 0), Privilege::NoAccess);
    }

    #[test]
    fn own_shift_picks_owner_then_group_then_everyone() {
        assert_eq!(own_shift(501, 20, 501, &[20]), 6);
        assert_eq!(own_shift(0, 20, 501, &[20, 12]), 3);
        assert_eq!(own_shift(0, 0, 501, &[20]), 0);
    }

    #[test]
    fn grouped_puts_commas_between_thousands() {
        assert_eq!(grouped(5), "5");
        assert_eq!(grouped(27_660), "27,660");
        assert_eq!(grouped(1_536_000), "1,536,000");
    }

    #[test]
    fn measure_counts_the_folder_and_its_files_but_not_folder_bytes() {
        let dir = std::env::temp_dir().join(format!("fushi-info-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("inner")).unwrap();
        fs::write(dir.join("inner/a"), "ab").unwrap();
        let (bytes, _, count) = measure(&dir);
        assert_eq!((bytes, count), (2, 3));
        assert_eq!(measure(&dir.join("inner/a")).0, 2);
        fs::remove_dir_all(dir).unwrap();
    }
}

/// The value of a Get Summary Info window: one window for all the items, as Finder's ⌃⌘I.
#[derive(Clone, Debug, PartialEq)]
pub struct Summary(pub Vec<PathBuf>);

#[derive(PartialEq)]
pub struct SummaryWindow(pub Vec<PathBuf>);

impl Component for SummaryWindow {
    fn render_key(&self) -> DiffKey {
        DiffKey::from(&self.0)
    }

    fn render(&self) -> impl IntoElement {
        let paths = self.0.clone();
        let controls = WindowControls::get();
        use_hook(move || controls.set_title(tr!("info-title-several")));
        let measured = use_published(None, {
            let paths = paths.clone();
            move |publisher| {
                std::thread::spawn(move || {
                    let total = paths
                        .iter()
                        .map(|path| measure(path))
                        .fold((0, 0, 0), |total, item| {
                            (total.0 + item.0, total.1 + item.1, total.2 + item.2)
                        });
                    publisher.send(Some(total));
                });
            }
        });
        let metadata: Vec<fs::Metadata> = paths
            .iter()
            .filter_map(|path| fs::symlink_metadata(path).ok())
            .collect();
        let count = paths.len();
        let folders = metadata.iter().filter(|metadata| metadata.is_dir()).count();
        let kind = match folders {
            0 => tr!("documents-count", count = count),
            _ if folders == count => tr!("folders-count", count = count),
            _ => tr!("items-count", count = count),
        };
        let (header_size, size) = match *measured.read() {
            Some((bytes, disk, items)) => {
                let exact = format!("{} bytes", grouped(bytes));
                let disk = format::byte_count(disk);
                let size = match folders {
                    0 => tr!("info-on-disk", size = exact, disk = disk),
                    _ => tr!(
                        "info-on-disk-items",
                        size = exact,
                        disk = disk,
                        count = items
                    ),
                };
                (format::byte_count(bytes), size)
            }
            None => (String::new(), tr!("no-size").to_owned()),
        };
        let parents: Vec<&Path> = paths.iter().filter_map(|path| path.parent()).collect();
        let shared = parents
            .first()
            .filter(|first| parents.iter().all(|parent| parent == *first))
            .map(|parent| place(parent));
        let modified = span(
            metadata
                .iter()
                .filter_map(|metadata| metadata.modified().ok()),
        );
        let created = span(
            metadata
                .iter()
                .filter_map(|metadata| metadata.created().ok()),
        );
        let header =
            HStack::new()
                .width(Size::fill())
                .spacing(6.0)
                .child(
                    rect()
                        .width(Size::px(44.0))
                        .height(Size::px(44.0))
                        .center()
                        .child(Image::system(Symbol::Document).size(32.0)),
                )
                .child(
                    VStack::new()
                        .width(Size::flex(1.0))
                        .spacing(2.0)
                        .cross_align(Alignment::Start)
                        .child(
                            HStack::new()
                                .width(Size::fill())
                                .child(rect().width(Size::flex(1.0)).child(
                                    Text::new(tr!("items-count", count = count)).font(HEADLINE),
                                ))
                                .child(Text::new(header_size).font(BODY)),
                        )
                        .child(
                            Text::new(modified.clone())
                                .font(SUBHEADLINE)
                                .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
                        ),
                );
        let general = VStack::new()
            .spacing(2.0)
            .cross_align(Alignment::Start)
            .child(row(tr!("info-kind"), kind))
            .child(row(tr!("info-size"), size))
            .maybe_child(shared.map(|shared| row(tr!("info-where"), shared)))
            .child(row(tr!("info-created"), created))
            .child(row(tr!("info-modified"), modified));
        ScrollView::new().expanded().child(
            VStack::new()
                .width(Size::fill())
                .padding(8.0)
                .spacing(8.0)
                .cross_align(Alignment::Start)
                .child(header)
                .child(Divider::new())
                .child(
                    DisclosureGroup::new(tr!("info-general"))
                        .expanded(true)
                        .child(general),
                )
                .child(Divider::new())
                .child(
                    DisclosureGroup::new(tr!("info-name-extension"))
                        .child(Text::new(tr!("items-count", count = count))),
                ),
        )
    }
}

pub const INSPECTOR_ID: &str = "inspector";

/// The value of the inspector: one Get Info window that follows the selection, as Finder's ⌥⌘I.
#[derive(Clone, PartialEq)]
pub struct Inspector;

// The inspector shows what the browser window whose selection changed last has selected; every browser window
// learns when it opens or closes, for its menu item.
thread_local! {
    static INSPECTED: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    static INSPECTOR: RefCell<Option<Publisher<Vec<PathBuf>>>> = const { RefCell::new(None) };
    static WATCHERS: RefCell<HashMap<u64, Publisher<bool>>> = RefCell::new(HashMap::new());
    static NEXT_WATCHER: Cell<u64> = const { Cell::new(0) };
}

pub fn inspector_open() -> bool {
    INSPECTOR.with(|inspector| inspector.borrow().is_some())
}

/// Shows `items` in the inspector, or keeps them for when it opens; an empty list changes nothing.
pub fn inspect(items: Vec<PathBuf>) {
    if items.is_empty() {
        return;
    }
    INSPECTED.with(|inspected| *inspected.borrow_mut() = items.clone());
    INSPECTOR.with(|inspector| {
        if let Some(publisher) = inspector.borrow().as_ref() {
            publisher.send(items);
        }
    });
}

/// Whether the inspector is open, kept current in a browser window.
pub fn use_inspector_open() -> State<bool> {
    let key = use_hook(|| NEXT_WATCHER.replace(NEXT_WATCHER.get() + 1));
    let open = use_published(inspector_open(), move |publisher| {
        WATCHERS.with(|watchers| watchers.borrow_mut().insert(key, publisher));
    });
    use_drop(move || {
        WATCHERS.with(|watchers| watchers.borrow_mut().remove(&key));
    });
    open
}

fn tell_watchers(open: bool) {
    WATCHERS.with(|watchers| {
        watchers
            .borrow()
            .values()
            .for_each(|publisher| publisher.send(open))
    });
}

#[derive(PartialEq)]
pub struct InspectorWindow;

impl Component for InspectorWindow {
    fn render(&self) -> impl IntoElement {
        let shown = INSPECTED.with(|inspected| inspected.borrow().clone());
        let items = use_published(shown, |publisher| {
            INSPECTOR.with(|inspector| *inspector.borrow_mut() = Some(publisher));
            tell_watchers(true);
        });
        use_drop(|| {
            INSPECTOR.with(|inspector| *inspector.borrow_mut() = None);
            tell_watchers(false);
        });
        let dismiss = use_dismiss_window();
        use_menu_enabled(SHOW_INSPECTOR.id, true);
        use_menu_label(SHOW_INSPECTOR.id, tr!("hide-inspector"));
        use_menu_action(move |id| {
            if id == SHOW_INSPECTOR.id {
                dismiss.dismiss();
            }
        });
        match items.read().as_slice() {
            [item] => InfoWindow(item.clone()).into_element(),
            several => SummaryWindow(several.to_vec()).into_element(),
        }
    }
}
