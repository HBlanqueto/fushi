use std::path::{Path, PathBuf};

use bk::prelude::*;
use bk::sidebar::SidebarSection;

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

fn place_symbol(kind: PlaceKind) -> Symbol {
    match kind {
        PlaceKind::Applications => Symbol::SquareGrid,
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
    });
    let locations = shown(&LOCATIONS)
        .into_iter()
        .map(|entry| location(place_name(places, &entry.path), entry, place));
    Sidebar::new()
        .traffic_lights(true)
        .child(SidebarSection::new(tr!("favorites")).children(favorites))
        .child(SidebarSection::new(tr!("locations")).children(locations))
}

// Finder tints the Favorites symbols with the accent and leaves the Locations ones gray.
fn location(name: String, entry: Place, place: State<PathBuf>) -> SidebarItem {
    SidebarItem::new(name)
        .symbol(place_symbol(entry.kind))
        .tag(place, entry.path)
        .style(|style: SidebarItemStyle| SidebarItemStyle {
            symbol: StateValue::new(ShapeStyle::Role(Role::SecondaryLabel)),
            ..style
        })
}
