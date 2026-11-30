use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use bk::styles::{FolderPalette, Rgba};

use crate::localize::tr;
use crate::platform;
use crate::tags::TagColor;

/// What Customize Folder adds to a folder besides its color (folder-customization.md §6).
#[derive(Clone, Debug, PartialEq)]
pub enum Adornment {
    /// A folder of the icon theme with a figure pressed in: `folder-music`, `user-home`…
    Figure(String),
    Emoji(String),
}

impl Adornment {
    /// The record's value: a theme icon name, else an emoji.
    pub fn parse(value: &[u8]) -> Option<Self> {
        let value = std::str::from_utf8(value).ok()?.trim();
        let name = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
        match value {
            "" => None,
            _ if value.bytes().all(name) => Some(Self::Figure(value.to_owned())),
            _ => Some(Self::Emoji(value.to_owned())),
        }
    }

    pub fn value(&self) -> &str {
        match self {
            Self::Figure(name) | Self::Emoji(name) => name,
        }
    }
}

/// Finder's groups of folder symbols that the theme has figures for; it has none for Food and Drink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Group {
    People,
    AnimalsAndNature,
    Activity,
    TravelAndPlaces,
    Objects,
    Symbols,
}

impl Group {
    pub fn title(self) -> String {
        match self {
            Group::People => tr!("folder-group-people"),
            Group::AnimalsAndNature => tr!("folder-group-animals"),
            Group::Activity => tr!("folder-group-activity"),
            Group::TravelAndPlaces => tr!("folder-group-travel"),
            Group::Objects => tr!("folder-group-objects"),
            Group::Symbols => tr!("folder-group-symbols"),
        }
        .to_owned()
    }
}

/// One folder per distinct figure of the Malaysia theme (`tools/color/build.py`, `FOLDERS`), in Finder's group order.
pub const FIGURES: [(&str, Group); 39] = [
    ("folder-publicshare", Group::People),
    ("folder-cloud", Group::AnimalsAndNature),
    ("folder-remote", Group::AnimalsAndNature),
    ("folder-games", Group::Activity),
    ("user-home", Group::TravelAndPlaces),
    ("folder-notes", Group::Objects),
    ("folder-trash", Group::Objects),
    ("folder-bookmark", Group::Objects),
    ("folder-locked", Group::Objects),
    ("folder-unlocked", Group::Objects),
    ("folder-podcast", Group::Objects),
    ("folder-tar", Group::Objects),
    ("folder-documents", Group::Objects),
    ("folder-templates", Group::Objects),
    ("folder-book", Group::Objects),
    ("folder-pictures", Group::Objects),
    ("folder-calculate", Group::Objects),
    ("folder-videos", Group::Objects),
    ("folder-mail", Group::Objects),
    ("folder-root", Group::Objects),
    ("folder-build", Group::Objects),
    ("folder-paint", Group::Objects),
    ("folder-extension", Group::Objects),
    ("folder-print", Group::Objects),
    ("folder-presentation", Group::Objects),
    ("user-desktop", Group::Objects),
    ("folder-temp", Group::Objects),
    ("folder-music", Group::Symbols),
    ("folder-important", Group::Symbols),
    ("folder-git", Group::Symbols),
    ("folder-chart", Group::Symbols),
    ("folder-table", Group::Symbols),
    ("folder-log", Group::Symbols),
    ("folder-design", Group::Symbols),
    ("folder-database", Group::Symbols),
    ("folder-code", Group::Symbols),
    ("folder-script", Group::Symbols),
    ("folder-download", Group::Symbols),
    ("folder-projects", Group::Symbols),
];

/// A folder's color (its last color tag) and adornment, when it has either.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub tint: Option<TagColor>,
    pub adornment: Option<Adornment>,
}

impl Style {
    /// The theme icon other file managers can show: the color's folder, else the figure's; a free pair of both has
    /// no file of its own.
    pub fn interop_name(&self) -> Option<String> {
        match (self.tint, &self.adornment) {
            (Some(tint), _) => Some(format!("folder-{}", tint.theme_name())),
            (None, Some(Adornment::Figure(name))) => Some(name.clone()),
            _ => None,
        }
    }
}

const THEME: &str = "Malaysia";
const DARK_THEME: &str = "Malaysia-Dark";

// The installed Malaysia theme and its palette, read once.
static MALAYSIA: LazyLock<Option<(PathBuf, FolderPalette)>> = LazyLock::new(|| {
    platform::icon_theme_dirs().into_iter().find_map(|dir| {
        let theme = dir.join(THEME);
        let json = fs::read_to_string(theme.join("folder-palette.json")).ok()?;
        Some((theme, serde_json::from_str(&json).ok()?))
    })
});

/// The SVG of the theme's folder `name` in `tint`, or as `dark` draws it without one; None without the Malaysia theme.
pub fn compose(name: &str, tint: Option<Rgba>, dark: bool) -> Option<Vec<u8>> {
    let (theme, palette) = MALAYSIA.as_ref()?;
    composed(theme, palette, name, tint, dark)
}

// A tint always starts from the light file, as the desktop's folder tint does, so a colored folder looks the same
// in both schemes.
fn composed(
    theme: &Path,
    palette: &FolderPalette,
    name: &str,
    tint: Option<Rgba>,
    dark: bool,
) -> Option<Vec<u8>> {
    let read =
        |theme: &Path| fs::read_to_string(theme.join(format!("scalable/places/{name}.svg"))).ok();
    let svg = match tint {
        Some(tint) => palette.tint(&read(theme)?, tint),
        None if dark => read(&theme.with_file_name(DARK_THEME)).or_else(|| read(theme))?,
        None => read(theme)?,
    };
    Some(svg.into_bytes())
}

/// Where an emoji sits on a folder and its height, as fractions of the icon's edge (folder-customization.md §2).
pub const EMOJI_CENTER: (f32, f32) = (0.5, 0.555);
pub const EMOJI_SIZE: f32 = 0.32;

#[cfg(test)]
mod tests {
    use super::*;
    use bk::styles::FolderColors;

    #[test]
    fn a_record_holds_a_theme_name_or_an_emoji() {
        assert_eq!(
            Adornment::parse(b"folder-music"),
            Some(Adornment::Figure("folder-music".into()))
        );
        assert_eq!(
            Adornment::parse("😍".as_bytes()),
            Some(Adornment::Emoji("😍".into()))
        );
        assert_eq!(Adornment::parse(b" "), None);
        let emoji = Adornment::Emoji("👩‍💻".into());
        assert_eq!(Adornment::parse(emoji.value().as_bytes()), Some(emoji));
    }

    #[test]
    fn others_get_the_colors_folder_else_the_figures() {
        let style = |tint, figure: Option<&str>| Style {
            tint,
            adornment: figure.map(|name| Adornment::Figure(name.into())),
        };
        let red_music = style(Some(TagColor::Red), Some("folder-music"));
        assert_eq!(red_music.interop_name().as_deref(), Some("folder-red"));
        let gray = style(Some(TagColor::Gray), None);
        assert_eq!(gray.interop_name().as_deref(), Some("folder-grey"));
        let music = style(None, Some("folder-music"));
        assert_eq!(music.interop_name().as_deref(), Some("folder-music"));
        let emoji = Style {
            tint: None,
            adornment: Some(Adornment::Emoji("😍".into())),
        };
        assert_eq!(emoji.interop_name(), None);
    }

    #[test]
    fn a_tinted_folder_starts_from_the_light_file_and_a_plain_one_follows_the_scheme() {
        let root = std::env::temp_dir().join(format!("fushi-compose-{}", std::process::id()));
        for (theme, color) in [(THEME, "#87ccf2"), (DARK_THEME, "#5b9fe3")] {
            let places = root.join(theme).join("scalable/places");
            fs::create_dir_all(&places).unwrap();
            fs::write(
                places.join("folder.svg"),
                format!("<svg fill=\"{color}\"/>"),
            )
            .unwrap();
        }
        let palette = FolderPalette {
            light: FolderColors {
                back: ["#7ebee8".into(), "#6cb5e1".into()],
                front: ["#87ccf2".into(), "#66b1de".into()],
                glyph: "#5596bc".into(),
                hi: 0.65,
            },
            tinted: FolderColors {
                back: [[0.46, 0.75], [0.34, 0.75]],
                front: [[0.66, 0.85], [0.52, 0.85]],
                glyph: [0.22, 0.8],
                hi: 0.35,
            },
        };
        let theme = root.join(THEME);
        let svg = |tint, dark| {
            String::from_utf8(composed(&theme, &palette, "folder", tint, dark).unwrap()).unwrap()
        };
        let orange = Some(Rgba::rgb8(0xe8, 0xa3, 0x3d));
        assert_eq!(svg(orange, true), "<svg fill=\"#e2b46e\"/>");
        assert_eq!(svg(None, true), "<svg fill=\"#5b9fe3\"/>");
        assert_eq!(svg(None, false), "<svg fill=\"#87ccf2\"/>");
        assert_eq!(composed(&theme, &palette, "folder-nope", None, false), None);
        fs::remove_dir_all(root).unwrap();
    }

    // The theme's build writes each light color once per folder; a template change would leave folders untinted.
    #[test]
    fn every_installed_figure_takes_each_replacement() {
        let Some((theme, palette)) = MALAYSIA.as_ref() else {
            return;
        };
        for (name, _) in FIGURES {
            let svg =
                fs::read_to_string(theme.join(format!("scalable/places/{name}.svg"))).unwrap();
            let hits = palette
                .replacements(Rgba::rgb8(255, 0, 0))
                .iter()
                .filter(|(from, _)| svg.contains(from.as_str()))
                .count();
            assert_eq!(hits, 6, "{name}");
        }
    }
}
