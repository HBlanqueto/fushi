use std::io;
use std::path::{Path, PathBuf};

use bk::styles::{ACCENT_SWATCHES, Rgba};

use crate::localize::tr;
use crate::platform;

// KDE's attributes, so Dolphin shows the same tags and comment (linux-integration.md §8).
const TAGS: &str = "user.xdg.tags";
const COMMENT: &str = "user.xdg.comment";

/// Finder's seven color tags, in the order of its File menu's dots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    fn english(self) -> &'static str {
        match self {
            TagColor::Red => "Red",
            TagColor::Orange => "Orange",
            TagColor::Yellow => "Yellow",
            TagColor::Green => "Green",
            TagColor::Blue => "Blue",
            TagColor::Purple => "Purple",
            TagColor::Gray => "Gray",
        }
    }

    /// The system color Finder draws the dot in: the accent of the same name, graphite for gray.
    pub fn rgba(self) -> Rgba {
        let accent = match self {
            TagColor::Gray => "graphite",
            color => color.english(),
        };
        ACCENT_SWATCHES
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(accent))
            .map(|(_, rgba)| *rgba)
            .expect("ctdesign has an accent for every Finder tag color")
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

pub fn tags(path: &Path) -> Vec<String> {
    platform::attribute(path, TAGS)
        .map(|value| parse(&value))
        .unwrap_or_default()
}

/// Writes `tags` to the item; no tags removes the attribute.
pub fn set_tags(path: &Path, tags: &[String]) -> io::Result<()> {
    platform::set_attribute(path, TAGS, tags.join(",").as_bytes())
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

/// Whether every one of `paths` has `tag`: its dot then removes it.
pub fn all_have(paths: &[PathBuf], tag: &str) -> bool {
    !paths.is_empty()
        && paths
            .iter()
            .all(|path| tags(path).iter().any(|kept| kept == tag))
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
