use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use bk::styles::{Rgba, SYSTEM_COLORS, SYSTEM_COLORS_DARK, TAG_COLORS, TAG_COLORS_DARK};
use serde::{Deserialize, Serialize};

use crate::localize::tr;
use crate::platform;
// An item's tags live where the system keeps them: Finder's record on macOS, `TAGS` on Linux.
pub use crate::platform::{set_tags, tags};

// KDE's attributes, so Dolphin shows the same tags and comment (linux-integration.md §8).
pub const TAGS: &str = "user.xdg.tags";
const COMMENT: &str = "user.xdg.comment";

/// Finder's seven color tags, in the order of its File menu's dots (and of ctdesign's `TAG_COLORS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub enum TagColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    Gray,
}

pub const COLORS: [TagColor; 7] = [
    TagColor::Red,
    TagColor::Orange,
    TagColor::Yellow,
    TagColor::Green,
    TagColor::Blue,
    TagColor::Purple,
    TagColor::Gray,
];

impl TagColor {
    /// The color tag's name in the app's language (TG_COLOR_*), as Finder names it after its color.
    pub fn name(self) -> String {
        match self {
            TagColor::Red => tr!("tag-red"),
            TagColor::Orange => tr!("tag-orange"),
            TagColor::Yellow => tr!("tag-yellow"),
            TagColor::Green => tr!("tag-green"),
            TagColor::Blue => tr!("tag-blue"),
            TagColor::Purple => tr!("tag-purple"),
            TagColor::Gray => tr!("tag-gray"),
        }
        .to_owned()
    }

    /// The fill of Finder's tag dot in the current appearance.
    pub fn rgba(self) -> Rgba {
        let dark = bk::theme::resolved().scheme.is_dark();
        [TAG_COLORS, TAG_COLORS_DARK][usize::from(dark)][self as usize]
    }

    /// The dot's 1-point rim: the system color of the same name, gray for gray.
    pub fn rim(self) -> Rgba {
        let dark = bk::theme::resolved().scheme.is_dark();
        [SYSTEM_COLORS, SYSTEM_COLORS_DARK][usize::from(dark)][self.system()]
    }

    /// A folder's tint: Finder's, the light system color in both schemes, as the folder starts from the light file.
    pub fn folder_tint(self) -> Rgba {
        SYSTEM_COLORS[self.system()]
    }

    /// The color in icon themes' `folder-<color>` (Malaysia, Breeze, Papirus).
    pub fn theme_name(self) -> &'static str {
        ["red", "orange", "yellow", "green", "blue", "purple", "grey"][self as usize]
    }

    // ctdesign's system colors: red, orange, yellow, green, mint, teal, cyan, blue, indigo, purple, pink, brown, gray.
    fn system(self) -> usize {
        [0, 1, 2, 3, 7, 9, 12][self as usize]
    }

    // Finder's numbers in its record, as macOS writes them: 0 none, 1 gray, 2 green, 3 purple, 4 blue, 5 yellow, 6 red,
    // 7 orange.
    fn finder_number(self) -> u8 {
        [6, 7, 5, 2, 4, 3, 1][self as usize]
    }
}

/// The tags of an attribute value: comma-separated names, trimmed, empty ones and repeats dropped.
pub fn parse(value: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(value)
        .split(',')
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .fold(Vec::new(), |mut tags, tag| {
            if !tags.iter().any(|kept: &String| kept == tag) {
                tags.push(tag.to_owned());
            }
            tags
        })
}

/// Finder's record entries, `"Name\nColor"`, for `tags`: each color from Settings ▸ Tags, else the one the item's `old`
/// entries gave that name, else none.
pub fn finder_entries(tags: &[String], old: &[String]) -> Vec<String> {
    COLORED.with_borrow(|colored| record_entries(tags, old, colored))
}

/// The tag's name in one of Finder's record entries.
pub fn finder_name(entry: &str) -> &str {
    entry.split_once('\n').map_or(entry, |(name, _)| name)
}

fn record_entries(tags: &[String], old: &[String], colored: &[(String, TagColor)]) -> Vec<String> {
    tags.iter()
        .map(|tag| {
            let color = colored
                .iter()
                .find(|(name, _)| name == tag)
                .map(|(_, color)| color.finder_number().to_string())
                .or_else(|| {
                    old.iter()
                        .filter_map(|entry| entry.split_once('\n'))
                        .find(|(name, _)| name == tag)
                        .map(|(_, color)| color.to_owned())
                })
                .unwrap_or_else(|| "0".to_owned());
            format!("{tag}\n{color}")
        })
        .collect()
}

/// Finder's tag dot over several items: adds `tag` to each, or removes it when every item has it (TG5, N160.1).
pub fn toggled(lists: Vec<Vec<String>>, tag: &str) -> Vec<Vec<String>> {
    let every = !lists.is_empty() && lists.iter().all(|tags| tags.iter().any(|kept| kept == tag));
    lists
        .into_iter()
        .map(|mut tags| {
            match every {
                true => tags.retain(|kept| kept != tag),
                false if !tags.iter().any(|kept| kept == tag) => tags.push(tag.to_owned()),
                false => {}
            }
            tags
        })
        .collect()
}

/// Applies a tag dot to `paths`, stopping at the first item that cannot hold tags.
pub fn toggle(paths: &[PathBuf], tag: &str) -> io::Result<()> {
    let lists = toggled(paths.iter().map(|path| tags(path)).collect(), tag);
    paths
        .iter()
        .zip(lists)
        .try_for_each(|(path, tags)| set_tags(path, &tags))
}

/// The tags every one of `paths` carries, in the first one's order.
pub fn common(paths: &[PathBuf]) -> Vec<String> {
    let mut lists = paths.iter().map(|path| tags(path));
    let first = lists.next().unwrap_or_default();
    let rest: Vec<Vec<String>> = lists.collect();
    first
        .into_iter()
        .filter(|tag| rest.iter().all(|other| other.contains(tag)))
        .collect()
}

/// An item's `own` tags after a field shared by several items went from `before` to `chosen`.
pub fn merged(own: &[String], before: &[String], chosen: &[String]) -> Vec<String> {
    let kept = own
        .iter()
        .filter(|tag| chosen.contains(tag) || !before.contains(tag));
    let added = chosen.iter().filter(|tag| !own.contains(tag));
    kept.chain(added).cloned().collect()
}

/// Whether every one of `paths` has `tag`: its dot then removes it.
pub fn all_have(paths: &[PathBuf], tag: &str) -> bool {
    !paths.is_empty()
        && paths
            .iter()
            .all(|path| tags(path).iter().any(|kept| kept == tag))
}

// shortcut: tag lookups walk the whole home folder each time, as no tag index runs; upgrade to LocalSearch's nao:hasTag.
/// The items under `root` that have `tag`, shallow ones first; the walk skips hidden items and packages and follows no links.
pub fn tagged(root: &Path, tag: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    walk(root, |path, tags| {
        if tags.iter().any(|kept| kept == tag) {
            found.push(path.to_path_buf());
        }
    });
    found
}

/// Every tag the items under `root` carry, in the order the walk meets them.
pub fn known(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    walk(root, |_, tags| {
        for tag in tags {
            if !names.contains(&tag) {
                names.push(tag);
            }
        }
    });
    names
}

/// One rename or delete at a time: two walks at once would leave the items split between names.
static RETAGGING: Mutex<()> = Mutex::new(());

/// Renames `tag` to `to` (removes it for `None`) on every item under `root` that has it; returns the items left as they were.
pub fn retag(root: &Path, tag: &str, to: Option<&str>) -> usize {
    let _one_at_a_time = RETAGGING.lock().unwrap_or_else(PoisonError::into_inner);
    tagged(root, tag)
        .iter()
        .filter(|path| {
            let renamed = tags(path)
                .into_iter()
                .filter_map(|kept| match kept == tag {
                    true => to.map(str::to_owned),
                    false => Some(kept),
                })
                .fold(Vec::new(), |mut kept: Vec<String>, name| {
                    if !kept.contains(&name) {
                        kept.push(name);
                    }
                    kept
                });
            set_tags(path, &renamed).is_err()
        })
        .count()
}

/// Calls `visit` with each item under `root` and its tags, shallow ones first.
fn walk(root: &Path, mut visit: impl FnMut(&Path, Vec<String>)) {
    // A dead network mount under home would block the walk for good: it stays on the home device, as search does.
    let Ok(device) = fs::metadata(root).map(|metadata| metadata.dev()) else {
        return;
    };
    let mut folders = VecDeque::from([root.to_path_buf()]);
    while let Some(folder) = folders.pop_front() {
        for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
            let (path, Ok(metadata)) = (entry.path(), entry.metadata()) else {
                continue;
            };
            // The attribute calls follow links: a link's target lies elsewhere, perhaps on a dead mount.
            if entry.file_name().to_string_lossy().starts_with('.')
                || platform::hidden_flag(&metadata)
                || metadata.is_symlink()
            {
                continue;
            }
            visit(&path, tags(&path));
            if metadata.is_dir() && metadata.dev() == device && !platform::is_package(&path) {
                folders.push_back(path);
            }
        }
    }
}

pub fn comment(path: &Path) -> String {
    platform::attribute(path, COMMENT)
        .map(|value| String::from_utf8_lossy(&value).into_owned())
        .unwrap_or_default()
}

/// Writes the Get Info comment; an empty one removes the attribute.
pub fn set_comment(path: &Path, comment: &str) -> io::Result<()> {
    platform::set_attribute(path, COMMENT, comment.as_bytes())
}

thread_local! {
    // The tags that have a color, by name, as Settings ▸ Tags lists them; the window sets them each render.
    static COLORED: RefCell<Vec<(String, TagColor)>> = const { RefCell::new(Vec::new()) };
}

// Finder draws at most three dots (measured 2026-11-30).
const MOST_DOTS: usize = 3;

/// Settings ▸ Tags' tags with a color, by name, which the views draw as dots.
pub fn set_colored(colored: Vec<(String, TagColor)>) {
    COLORED.set(colored);
}

/// Finder's tag dots of an item with `tags`: its last three colored tags, the newest first and on top, each fill and rim.
pub fn dots(tags: &[String]) -> Vec<(Rgba, Rgba)> {
    COLORED
        .with_borrow(|colored| dot_colors(tags, colored))
        .into_iter()
        .map(|color| (color.rgba(), color.rim()))
        .collect()
}

fn dot_colors(tags: &[String], colored: &[(String, TagColor)]) -> Vec<TagColor> {
    tags.iter()
        .rev()
        .filter_map(|tag| {
            colored
                .iter()
                .find(|(name, _)| name == tag)
                .map(|(_, color)| *color)
        })
        .take(MOST_DOTS)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finders_entries_take_settings_colors_then_the_old_record_then_none() {
        let colored = [
            ("Rojo".to_owned(), TagColor::Red),
            ("Gris".to_owned(), TagColor::Gray),
        ];
        let tags = ["Rojo", "Proyecto", "Trabajo", "Gris"].map(str::to_owned);
        let old = ["Proyecto\n3", "Rojo\n4"].map(str::to_owned);
        assert_eq!(
            record_entries(&tags, &old, &colored),
            ["Rojo\n6", "Proyecto\n3", "Trabajo\n0", "Gris\n1"]
        );
        assert_eq!(finder_name("Rojo\n6"), "Rojo");
        assert_eq!(finder_name("Rojo"), "Rojo");
    }

    #[test]
    fn dots_are_the_last_three_colored_tags_newest_first() {
        let colored = [
            ("Rojo", TagColor::Red),
            ("Azul", TagColor::Blue),
            ("Verde", TagColor::Green),
            ("Naranja", TagColor::Orange),
        ]
        .map(|(name, color)| (name.to_owned(), color));
        let tags = ["Rojo", "Trabajo", "Azul", "Verde", "Naranja"].map(str::to_owned);
        assert_eq!(
            dot_colors(&tags, &colored),
            [TagColor::Orange, TagColor::Green, TagColor::Blue]
        );
        assert_eq!(dot_colors(&tags[..2], &colored), [TagColor::Red]);
        assert!(dot_colors(&tags[1..2], &colored).is_empty());
    }

    #[test]
    fn merged_keeps_an_items_own_tags_and_follows_the_shared_field() {
        let names = |list: &[&str]| list.iter().map(|tag| tag.to_string()).collect::<Vec<_>>();
        let own = names(&["Rojo", "Trabajo", "Azul"]);
        let merged = merged(&own, &names(&["Rojo"]), &names(&["Verde"]));
        assert_eq!(merged, names(&["Trabajo", "Azul", "Verde"]));
    }

    #[test]
    fn parse_trims_and_drops_empty_and_repeated_tags() {
        assert_eq!(parse(b" Red, Trabajo,,Red ,"), vec!["Red", "Trabajo"]);
        assert!(parse(b"").is_empty());
    }

    #[test]
    fn a_dot_adds_to_every_item_unless_all_have_it() {
        let owned = |tags: &[&str]| tags.iter().map(|tag| tag.to_string()).collect::<Vec<_>>();
        let mixed = vec![owned(&["Red"]), owned(&[])];
        assert_eq!(
            toggled(mixed, "Red"),
            vec![owned(&["Red"]), owned(&["Red"])]
        );
        let all = vec![owned(&["Red", "Work"]), owned(&["Red"])];
        assert_eq!(toggled(all, "Red"), vec![owned(&["Work"]), owned(&[])]);
    }

    #[test]
    fn tagged_finds_tagged_items_and_skips_hidden_ones() {
        let root = std::env::temp_dir().join(format!("fushi-tagged-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for folder in ["Work/deep", ".hidden"] {
            fs::create_dir_all(root.join(folder)).unwrap();
        }
        for (path, tag) in [
            ("Work", "Red"),
            ("Work/deep/a.txt", "Red"),
            ("Work/b.txt", "Blue"),
            (".hidden/c.txt", "Red"),
        ] {
            let path = root.join(path);
            if !path.exists() {
                fs::write(&path, "").unwrap();
            }
            // tmpfs before Linux 6.6 keeps no user attributes: nothing to walk for there.
            if set_tags(&path, &[tag.to_owned()]).is_err() {
                return fs::remove_dir_all(root).unwrap();
            }
        }
        assert_eq!(
            tagged(&root, "Red"),
            [root.join("Work"), root.join("Work/deep/a.txt")]
        );
        assert_eq!(known(&root), ["Red", "Blue"]);
        assert_eq!(retag(&root, "Red", Some("Blue")), 0);
        assert_eq!(tags(&root.join("Work")), ["Blue"]);
        assert_eq!(retag(&root, "Blue", None), 0);
        assert_eq!(known(&root), Vec::<String>::new());
        fs::remove_dir_all(root).unwrap();
    }
}
