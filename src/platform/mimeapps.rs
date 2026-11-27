//! mime-apps spec 1.0.1: which applications open a MIME type, and the default one.
//! https://specifications.freedesktop.org/mime-apps/latest/

use std::path::PathBuf;

use crate::platform::desktop_entry::DesktopEntry;
use crate::platform::xdg;

type Groups = Vec<(String, Vec<String>)>;

/// One `mimeapps.list` file: its three groups as (type, desktop file IDs).
#[derive(Default)]
pub struct List {
    added: Groups,
    removed: Groups,
    defaults: Groups,
}

/// A `mimeapps.list`; a desktop-specific one (`x-malaysia-mimeapps.list`) only sets defaults, so its Added and
/// Removed Associations are ignored (mime-apps spec, "File name and location").
pub fn parse(contents: &str, desktop_specific: bool) -> List {
    let groups = xdg::key_file(contents);
    let read = |name| {
        xdg::group(&groups, name)
            .map(|group| {
                group
                    .entries
                    .iter()
                    .map(|(mime, ids)| (mime.clone(), xdg::list(ids, ';')))
                    .collect()
            })
            .unwrap_or_default()
    };
    let associations = |name| {
        if desktop_specific {
            Groups::new()
        } else {
            read(name)
        }
    };
    List {
        added: associations("Added Associations"),
        removed: associations("Removed Associations"),
        defaults: read("Default Applications"),
    }
}

/// One precedence level: the `mimeapps.list` files of a dir and the desktop entries in that same dir.
#[derive(Default)]
pub struct Level {
    pub lists: Vec<List>,
    pub entries: Vec<DesktopEntry>,
}

/// The level dirs in precedence order, true for those that hold desktop entries; each holds `list_names`.
pub fn level_dirs(
    config_home: PathBuf,
    config_dirs: &[PathBuf],
    data_home: PathBuf,
    data_dirs: &[PathBuf],
) -> Vec<(PathBuf, bool)> {
    let config = std::iter::once(config_home)
        .chain(config_dirs.iter().cloned())
        .map(|dir| (dir, false));
    let data = std::iter::once(data_home)
        .chain(data_dirs.iter().cloned())
        .map(|dir| (dir.join("applications"), true));
    config.chain(data).collect()
}

/// `x-malaysia-mimeapps.list` for each part of `$XDG_CURRENT_DESKTOP`, lowercase, then `mimeapps.list`.
pub fn list_names(current_desktop: &str) -> Vec<String> {
    xdg::list(current_desktop, ':')
        .iter()
        .map(|desktop| format!("{}-mimeapps.list", desktop.to_lowercase()))
        .chain(["mimeapps.list".to_owned()])
        .collect()
}

fn ids<'a>(
    groups: &'a Groups,
    mime: &'a str,
    same: &'a impl Fn(&str, &str) -> bool,
) -> impl Iterator<Item = &'a String> + 'a {
    groups
        .iter()
        .filter(move |(key, _)| same(key, mime))
        .flat_map(|(_, ids)| ids)
}

/// The installed entry of `id`: the first one in these levels, unless it is `Hidden`.
fn installed<'a>(levels: &'a [Level], id: &str) -> Option<&'a DesktopEntry> {
    levels
        .iter()
        .flat_map(|level| &level.entries)
        .find(|entry| entry.id == id)
        .filter(|entry| !entry.hidden)
}

/// The applications associated with `mime`, most preferred first. `same(a, b)` says two type names are one type
/// (aliases). Each level adds its Added Associations, then blacklists its Removed ones, then adds its own entries
/// that list the type, then blacklists every ID it holds, so a level only affects itself and the levels below.
pub fn associated<'a>(
    mime: &str,
    levels: &'a [Level],
    same: impl Fn(&str, &str) -> bool,
) -> Vec<&'a DesktopEntry> {
    fn push<'a>(found: &mut Vec<&'a DesktopEntry>, entry: &'a DesktopEntry) {
        if !found.iter().any(|known| known.id == entry.id) {
            found.push(entry);
        }
    }
    let mut found: Vec<&DesktopEntry> = Vec::new();
    let mut blacklist: Vec<&str> = Vec::new();
    for (index, level) in levels.iter().enumerate() {
        for id in level
            .lists
            .iter()
            .flat_map(|list| ids(&list.added, mime, &same))
        {
            if let Some(entry) =
                installed(&levels[index..], id).filter(|_| !blacklist.contains(&id.as_str()))
            {
                push(&mut found, entry);
            }
        }
        blacklist.extend(
            level
                .lists
                .iter()
                .flat_map(|list| ids(&list.removed, mime, &same))
                .map(String::as_str),
        );
        for entry in &level.entries {
            if !entry.hidden
                && !blacklist.contains(&entry.id.as_str())
                && entry.mime_types.iter().any(|known| same(known, mime))
            {
                push(&mut found, entry);
            }
        }
        blacklist.extend(level.entries.iter().map(|entry| entry.id.as_str()));
    }
    found
}

/// The default application of `mime`: the first file with a Default Applications entry that names an associated,
/// usable app wins; else the most preferred associated, usable app.
pub fn default<'a>(
    mime: &str,
    levels: &'a [Level],
    same: impl Fn(&str, &str) -> bool,
    usable: impl Fn(&DesktopEntry) -> bool,
) -> Option<&'a DesktopEntry> {
    let associated = associated(mime, levels, &same);
    let candidate = |id: &String| {
        associated
            .iter()
            .copied()
            .find(|entry| entry.id == *id && usable(entry))
    };
    levels
        .iter()
        .flat_map(|level| &level.lists)
        .find_map(|list| ids(&list.defaults, mime, &same).find_map(candidate))
        .or_else(|| associated.iter().copied().find(|entry| usable(entry)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(id: &str, types: &[&str]) -> DesktopEntry {
        let file = format!(
            "[Desktop Entry]\nType=Application\nName={id}\nExec={id} %f\nMimeType={};\n",
            types.join(";")
        );
        DesktopEntry::parse(id.into(), id.into(), &file, &[]).unwrap()
    }

    fn level(lists: &[&str], entries: Vec<DesktopEntry>) -> Level {
        Level {
            lists: lists.iter().map(|text| parse(text, false)).collect(),
            entries,
        }
    }

    fn names(entries: Vec<&DesktopEntry>) -> Vec<&str> {
        entries.iter().map(|entry| entry.id.as_str()).collect()
    }

    fn same(a: &str, b: &str) -> bool {
        fn canonical(mime: &str) -> &str {
            if mime == "text/x-alias" {
                "text/plain"
            } else {
                mime
            }
        }
        canonical(a) == canonical(b)
    }

    fn levels() -> Vec<Level> {
        vec![
            level(
                &[
                    "[Default Applications]\ntext/plain=missing.desktop;vim.desktop;\n",
                    "[Added Associations]\ntext/plain=vim.desktop;\n[Removed Associations]\ntext/plain=gedit.desktop;\n[Default Applications]\ntext/plain=gedit.desktop\n",
                ],
                vec![],
            ),
            level(&[], vec![app("kate.desktop", &["text/x-alias"])]),
            level(
                &["[Removed Associations]\ntext/plain=kate.desktop;\n"],
                vec![
                    app("gedit.desktop", &["text/plain"]),
                    app("vim.desktop", &[]),
                    app("kate.desktop", &["text/plain"]),
                    app("mousepad.desktop", &["text/plain"]),
                ],
            ),
        ]
    }

    #[test]
    fn associations_walk_levels_with_a_blacklist_that_only_reaches_down() {
        let levels = levels();
        assert_eq!(
            names(associated("text/plain", &levels, same)),
            ["vim.desktop", "kate.desktop", "mousepad.desktop"]
        );
    }

    #[test]
    fn default_takes_the_first_file_with_a_usable_associated_app_else_the_preferred_one() {
        let levels = levels();
        let all = |_: &DesktopEntry| true;
        assert_eq!(
            default("text/plain", &levels, same, all).map(|entry| entry.id.as_str()),
            Some("vim.desktop")
        );
        let no_vim = |entry: &DesktopEntry| entry.id != "vim.desktop";
        assert_eq!(
            default("text/plain", &levels, same, no_vim).map(|entry| entry.id.as_str()),
            Some("kate.desktop")
        );
        assert_eq!(default("image/png", &levels, same, all), None);
    }

    #[test]
    fn a_file_that_is_no_application_still_hides_its_id_in_lower_dirs() {
        let shadow = DesktopEntry::shadow("gedit.desktop".into(), "/home/ana/gedit.desktop".into());
        let levels = vec![
            level(&[], vec![shadow]),
            level(
                &[],
                vec![
                    app("gedit.desktop", &["text/plain"]),
                    app("mousepad.desktop", &["text/plain"]),
                ],
            ),
        ];
        assert_eq!(
            names(associated("text/plain", &levels, same)),
            ["mousepad.desktop"]
        );
        let default = default("text/plain", &levels, same, |_| true);
        assert_eq!(
            default.map(|entry| entry.id.as_str()),
            Some("mousepad.desktop")
        );
    }

    #[test]
    fn level_dirs_and_desktop_prefixed_names_follow_the_lookup_order() {
        let dirs = level_dirs(
            "/c".into(),
            &["/etc/xdg".into()],
            "/d".into(),
            &["/usr/share".into()],
        );
        assert_eq!(
            dirs,
            [
                ("/c".into(), false),
                ("/etc/xdg".into(), false),
                ("/d/applications".into(), true),
                ("/usr/share/applications".into(), true)
            ]
        );
        assert_eq!(
            list_names("X-Malaysia:GNOME"),
            [
                "x-malaysia-mimeapps.list",
                "gnome-mimeapps.list",
                "mimeapps.list"
            ]
        );
        let desktop = parse(
            "[Added Associations]\ntext/plain=evil.desktop;\n[Default Applications]\ntext/plain=a.desktop\n",
            true,
        );
        assert!(desktop.added.is_empty() && desktop.defaults.len() == 1);
    }
}
