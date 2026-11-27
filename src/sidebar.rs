use std::path::{Path, PathBuf};

use bk::prelude::*;
use bk::sidebar::SidebarSection;
use torin::prelude::Gaps;

use crate::localize::tr;
use crate::places::{Place, PlaceKind};
use crate::platform;
use crate::settings::Preferences;

const FAVORITES: [PlaceKind; 7] = [
    PlaceKind::Applications,
    PlaceKind::Desktop,
    PlaceKind::Documents,
    PlaceKind::Downloads,
    PlaceKind::Movies,
    PlaceKind::Music,
    PlaceKind::Pictures,
];
const LOCATIONS: [PlaceKind; 3] = [PlaceKind::Home, PlaceKind::Computer, PlaceKind::Trash];

// Finder's Recents is a search, not a folder: the sidebar and Go ▸ Recents select this relative path, which no folder is.
pub const RECENTS: &str = "recents:";

fn place_symbol(kind: PlaceKind) -> Symbol {
    match kind {
        PlaceKind::Applications => Symbol::AppStore,
        PlaceKind::Desktop => Symbol::MenubarDockRectangle,
        PlaceKind::Documents => Symbol::Document,
        PlaceKind::Downloads => Symbol::ArrowDownCircle,
        PlaceKind::Movies => Symbol::Film,
        PlaceKind::Music => Symbol::MusicNote,
        PlaceKind::Pictures => Symbol::Photo,
        PlaceKind::Home => Symbol::House,
        PlaceKind::Computer => Symbol::InternalDrive,
        PlaceKind::Trash => Symbol::Trash,
    }
}

// The Trash folder is named by its role: its path ends in "files" on Linux and ".Trash" on macOS.
pub fn place_name(places: &[Place], path: &Path) -> String {
    if path == Path::new(RECENTS) {
        return tr!("recents").to_owned();
    }
    match places.iter().find(|place| place.path == path) {
        Some(place) if place.kind == PlaceKind::Trash => place.kind.title().to_owned(),
        _ => platform::display_name(path),
    }
}

pub fn place_of(places: &[Place], kind: PlaceKind) -> Option<PathBuf> {
    places
        .iter()
        .find(|place| place.kind == kind)
        .map(|place| place.path.clone())
}

pub fn sidebar(places: &[Place], preferences: &Preferences, place: State<PathBuf>) -> Sidebar {
    let shown = |kinds: &[PlaceKind]| -> Vec<Place> {
        kinds
            .iter()
            .filter(|&&kind| preferences.shows(kind))
            .filter_map(|&kind| places.iter().find(|place| place.kind == kind).cloned())
            .collect()
    };
    let favorites = shown(&FAVORITES).into_iter().map(|entry| {
        SidebarItem::new(place_name(places, &entry.path))
            .symbol(place_symbol(entry.kind))
            .tag(place, entry.path)
            .style(finder_glyph)
    });
    let mut volumes = use_state(platform::volumes);
    let tags_expanded = use_state(|| false);
    let mounted: Vec<(platform::Volume, PathBuf)> = volumes
        .read()
        .iter()
        .filter(|volume| volume.ejectable)
        .filter_map(|volume| Some((volume.clone(), volume.path.clone()?)))
        .collect();
    let drives = mounted.into_iter().map(|(volume, path)| {
        SidebarItem::new(volume.name.clone())
            .symbol(Symbol::ExternalDrive)
            .tag(place, path)
            .on_eject(move |_| {
                if platform::eject(&volume).is_ok() {
                    volumes.set(platform::volumes());
                }
            })
            .style(gray_symbol)
    });
    let (before_trash, trash) = shown(&LOCATIONS)
        .into_iter()
        .partition::<Vec<_>, _>(|entry| entry.kind != PlaceKind::Trash);
    let row = |entry: Place| location(place_name(places, &entry.path), entry, place);
    let locations = before_trash
        .into_iter()
        .map(row)
        .chain(drives)
        .chain(trash.into_iter().map(row));
    // Finder 27 puts Recents first, outside any section (docs/finder-window.md, "Rows in order").
    Sidebar::new()
        .traffic_lights(true)
        .child(
            SidebarItem::new(tr!("recents"))
                .symbol(Symbol::Clock)
                .style(finder_glyph)
                .tag(place, PathBuf::from(RECENTS))
                .margin(Gaps::new(
                    0.0,
                    0.0,
                    SidebarSectionStyle::tengen().margin_bottom,
                    0.0,
                )),
        )
        .child(SidebarSection::new(tr!("favorites")).children(favorites))
        .child(SidebarSection::new(tr!("locations")).children(locations))
        // shortcut: Finder's tag rows need tag storage (user.xdg.tags); the section shows folded and empty until then.
        .child(SidebarSection::new(tr!("tags")).is_expanded(tags_expanded))
}

// Finder tints the Favorites symbols with the accent and leaves the Locations ones gray.
fn location(name: String, entry: Place, place: State<PathBuf>) -> SidebarItem {
    SidebarItem::new(name)
        .symbol(place_symbol(entry.kind))
        .tag(place, entry.path)
        .style(gray_symbol)
}

fn gray_symbol(style: SidebarItemStyle) -> SidebarItemStyle {
    finder_glyph(SidebarItemStyle {
        symbol: StateValue::new(ShapeStyle::Role(Role::SecondaryLabel)),
        ..style
    })
}

// Finder centers a row's symbol on x 29.5 and floors its origin, a point right of the kit's; the title stays put.
fn finder_glyph(style: SidebarItemStyle) -> SidebarItemStyle {
    SidebarItemStyle {
        padding_x: style.padding_x + 1.0,
        spacing: style.spacing - 1.0,
        ..style
    }
}
