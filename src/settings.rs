use std::borrow::Cow;
use std::path::{Path, PathBuf};

use bk::menu::MenuIcon;
use bk::platform::WindowControls;
use bk::prelude::*;
use serde::Deserialize;
use torin::prelude::Gaps;

use crate::icons;
use crate::localize::tr;
use crate::places::{Place, PlaceKind};
use crate::platform::{self, Volume};
use crate::sidebar;
use crate::tags::{COLORS, TagColor};
use crate::window;

/// The places of Finder's «New Finder windows show:» pop-up that Fushi has, in its order, a separator after the first:
/// no Computer view and no iCloud Drive.
const NEW_WINDOW_PLACES: [Option<PlaceKind>; 5] = [
    Some(PlaceKind::Computer),
    Some(PlaceKind::Home),
    Some(PlaceKind::Desktop),
    Some(PlaceKind::Documents),
    None,
];
/// `new_windows_show` past the places: the folder chosen with Other….
const CHOSEN_FOLDER: usize = NEW_WINDOW_PLACES.len();

/// Finder's «When performing a search:» choices, in its order.
const THIS_COMPUTER: usize = 0;
const CURRENT_FOLDER: usize = 1;

/// The settings the main window reads; each field is a key the Settings window saves with `use_app_storage`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Preferences {
    pub new_windows_show: usize,
    pub new_window_folder: PathBuf,
    pub hidden_tags: Vec<String>,
    pub sidebar_recents: bool,
    pub sidebar_applications: bool,
    pub sidebar_desktop: bool,
    pub sidebar_documents: bool,
    pub sidebar_downloads: bool,
    pub sidebar_movies: bool,
    pub sidebar_music: bool,
    pub sidebar_pictures: bool,
    pub sidebar_home: bool,
    pub sidebar_computer: bool,
    pub sidebar_external_disks: bool,
    pub sidebar_connected_servers: bool,
    pub sidebar_trash: bool,
    pub sidebar_recent_tags: bool,
    pub warn_before_changing_extension: bool,
    pub warn_before_emptying_trash: bool,
    pub remove_old_trash_items: bool,
    pub folders_on_top: bool,
    pub search_scope: usize,
}

// Finder's defaults on a new account (docs/finder-window.md and Finder Settings).
impl Default for Preferences {
    fn default() -> Self {
        Self {
            new_windows_show: 1,
            new_window_folder: PathBuf::new(),
            hidden_tags: Vec::new(),
            sidebar_recents: true,
            sidebar_applications: true,
            sidebar_desktop: true,
            sidebar_documents: true,
            sidebar_downloads: true,
            sidebar_movies: false,
            sidebar_music: false,
            sidebar_pictures: false,
            sidebar_home: false,
            sidebar_computer: false,
            sidebar_external_disks: true,
            sidebar_connected_servers: true,
            sidebar_trash: true,
            sidebar_recent_tags: true,
            warn_before_changing_extension: true,
            warn_before_emptying_trash: true,
            remove_old_trash_items: false,
            folders_on_top: false,
            search_scope: THIS_COMPUTER,
        }
    }
}

impl Preferences {
    pub fn shows(&self, kind: PlaceKind) -> bool {
        match kind {
            PlaceKind::Applications => self.sidebar_applications,
            PlaceKind::Desktop => self.sidebar_desktop,
            PlaceKind::Documents => self.sidebar_documents,
            PlaceKind::Downloads => self.sidebar_downloads,
            PlaceKind::Movies => self.sidebar_movies,
            PlaceKind::Music => self.sidebar_music,
            PlaceKind::Pictures => self.sidebar_pictures,
            PlaceKind::Home => self.sidebar_home,
            PlaceKind::Computer => self.sidebar_computer,
            PlaceKind::Trash => self.sidebar_trash,
        }
    }

    /// A volume row of the sidebar's Locations: ejectable ones are external disks, mounts UDisks2 does not manage are
    /// servers (sshfs, NFS, SMB), the others internal disks; the startup disk is the Computer place's row.
    pub fn shows_volume(&self, volume: &Volume) -> bool {
        match (volume.ejectable, volume.id.is_empty()) {
            _ if volume.path.as_deref() == Some(Path::new("/")) => false,
            (true, _) => self.sidebar_external_disks,
            (false, true) => self.sidebar_connected_servers,
            (false, false) => self.sidebar_computer,
        }
    }

    /// The color tags the sidebar's Tags section lists, in Finder's order.
    pub fn sidebar_tags(&self) -> Vec<TagColor> {
        COLORS
            .into_iter()
            .filter(|color| !self.hidden_tags.iter().any(|name| name == color.english()))
            .collect()
    }

    /// The folder ⌘N opens; none when the chosen place or folder is gone.
    pub fn new_window_folder(&self, places: &[Place]) -> Option<PathBuf> {
        match NEW_WINDOW_PLACES.get(self.new_windows_show) {
            Some(None) => Some(PathBuf::from(sidebar::RECENTS)),
            Some(Some(kind)) => sidebar::place_of(places, *kind),
            None => Some(self.new_window_folder.clone()).filter(|folder| folder.is_dir()),
        }
    }

    // shortcut: "Use the Previous Search Scope" searches the computer, as the window has no scope bar to change it yet.
    /// Where a new search looks: the computer (home, as Finder's This Mac) or the window's folder.
    pub fn search_scope(&self, home: &Path, folder: &Path) -> PathBuf {
        match self.search_scope {
            CURRENT_FOLDER if folder.is_dir() => folder.to_path_buf(),
            _ => home.to_path_buf(),
        }
    }
}

fn heading(title: &'static str) -> Text {
    Text::new(title)
}

// Finder's Sidebar settings head each group with an 11-point semibold secondary label.
fn section_header(title: &'static str) -> Text {
    Text::new(title).style(|_| TextStyle {
        foreground: StateValue::new(ShapeStyle::Role(Role::SecondaryLabel)),
        font: Font {
            weight: 600,
            ..SUBHEADLINE
        },
    })
}

fn checkbox(label: impl Into<Cow<'static, str>>, key: &'static str, default: bool) -> Checkbox {
    Checkbox::new(label, use_app_storage(key, default))
}

/// A pane of Finder's settings, `width` wide (each tab sizes the window), with `top` below the toolbar and `bottom`
/// above the window's edge (docs/finder-behavior/settings.md).
fn pane(width: f32, top: f32, bottom: f32) -> VStack {
    VStack::new()
        .width(Size::px(width))
        .padding(Gaps::new(top, 0.0, bottom, 0.0))
        .spacing(0.0)
        .cross_align(Alignment::Start)
}

/// A row of a pane: `height` down to the next row, its control `x` from the window's left edge.
fn row(height: f32, x: f32, control: impl IntoElement) -> Rect {
    rect()
        .height(Size::px(height))
        .padding(Gaps::new(0.0, 0.0, 0.0, x))
        .child(control)
}

#[derive(PartialEq)]
pub struct SettingsView;

impl Component for SettingsView {
    fn render(&self) -> impl IntoElement {
        use_hook(|| WindowControls::get().set_title(tr!("settings-title")));
        // Finder opens its settings on the tab shown last.
        let tab = use_app_storage("settings_tab", 0usize);
        TabView::new(tr!("settings-title"))
            .style(|_| TabViewStyle::toolbar())
            .selection(tab)
            .tab(Symbol::GearShape, tr!("general"), General.into_element())
            .tab(Symbol::Tag, tr!("tags"), tags_pane())
            .tab(Symbol::SidebarLeft, tr!("sidebar"), sidebar_pane())
            .tab(Symbol::GearShape2, tr!("advanced"), advanced_pane())
    }
}

#[derive(PartialEq)]
struct General;

impl Component for General {
    fn render(&self) -> impl IntoElement {
        let defaults = Preferences::default();
        let mut target = use_app_storage("new_windows_show", defaults.new_windows_show);
        let mut folder = use_app_storage("new_window_folder", defaults.new_window_folder);
        let mut shown = use_state(|| *target.peek());
        let window = WindowControls::get();
        let home = use_hook(window::home);
        // Finder lists the folder chosen with Other… above Other…, and Cancel keeps the choice before it.
        use_side_effect(move || {
            let chosen = *shown.read();
            let other = CHOSEN_FOLDER + usize::from(!folder.peek().as_os_str().is_empty());
            if chosen == *target.peek() {
                return;
            }
            if chosen < other {
                target.set(chosen);
                return;
            }
            let window = window.clone();
            spawn(async move {
                let picked = FileDialog::open()
                    .allowed_content_types(vec![ContentType::Folder])
                    .present(&window)
                    .await;
                match picked.into_iter().next() {
                    Some(path) => {
                        folder.set(path);
                        target.set(CHOSEN_FOLDER);
                        shown.set(CHOSEN_FOLDER);
                    }
                    None => shown.set(*target.peek()),
                }
            });
        });
        let item = |popup: PopUpButton, title: String, path: Option<&Path>| match path
            .and_then(|path| icons::icon(path, POPUP_ICON))
        {
            Some(png) => popup.icon_item(title, MenuIcon::Image(png)),
            None => popup.item(title),
        };
        let places = platform::places(&home);
        let popup = NEW_WINDOW_PLACES.iter().enumerate().fold(
            PopUpButton::new(tr!("new-windows-show"), shown),
            |popup, (index, &kind)| {
                let path = match kind {
                    Some(PlaceKind::Computer) => Some(PathBuf::from("/")),
                    Some(PlaceKind::Home) => Some(home.clone()),
                    Some(kind) => sidebar::place_of(&places, kind),
                    None => None,
                };
                let title = match (kind, &path) {
                    (None, _) => tr!("recents").to_owned(),
                    (Some(PlaceKind::Desktop | PlaceKind::Documents), _) | (_, None) => {
                        kind.map_or("", PlaceKind::title).to_owned()
                    }
                    (_, Some(path)) => platform::display_name(path),
                };
                let popup = match kind {
                    None => popup.icon_item(title, MenuIcon::System(Symbol::Clock)),
                    Some(_) => item(popup, title, path.as_deref()),
                };
                match index {
                    0 => popup.separator(),
                    _ => popup,
                }
            },
        );
        let chosen = folder.read().clone();
        let popup = match chosen.as_os_str().is_empty() {
            true => popup.separator(),
            false => item(
                popup.separator(),
                platform::display_name(&chosen),
                Some(&chosen),
            ),
        }
        .item(tr!("other-folder"))
        .width(Size::px(284.0));
        pane(377.0, 16.0, 16.0)
            .child(row(24.5, 30.0, heading(tr!("new-windows-show"))))
            .child(row(24.0, 48.0, popup))
    }
}

const POPUP_ICON: f32 = 16.0;

fn tags_pane() -> VStack {
    let hidden = use_app_storage("hidden_tags", Vec::<String>::new());
    let names = COLORS.iter().map(|color| color.name()).collect();
    let table = List::new(tr!("show-tags-in-sidebar"), names)
        .style(|_| TableStyle {
            row_height: 20.0,
            row_separator: None,
            alternate_row_background: TableStyle::tengen().alternate_row_background,
            ..TableStyle::bordered_list()
        })
        .row(move |index| TagRow {
            color: COLORS[index],
            hidden,
        })
        .scroll_bar(false)
        .width(Size::px(337.0))
        .height(Size::px(251.0));
    pane(377.0, 19.0, 20.0)
        .child(row(19.0, 27.0, heading(tr!("show-tags-in-sidebar"))))
        .child(row(251.0, 20.0, table))
}

/// A tag of the Tags pane: its color dot, its name and, at the end, whether the sidebar lists it.
#[derive(PartialEq)]
struct TagRow {
    color: TagColor,
    hidden: State<Vec<String>>,
}

impl Component for TagRow {
    fn render(&self) -> impl IntoElement {
        let name = self.color.name();
        let tag = self.color.english();
        let mut hidden = self.hidden;
        let shown = use_state(|| !hidden.peek().iter().any(|kept| kept == tag));
        use_side_effect(move || {
            let shown = *shown.read();
            let listed = hidden.peek().iter().any(|kept| kept == tag);
            if shown == listed {
                hidden.with_mut(|mut names| match shown {
                    true => names.retain(|kept| kept != tag),
                    false => names.push(tag.to_owned()),
                });
            }
        });
        HStack::new()
            .width(Size::fill())
            .padding(Gaps::new(0.0, 16.0, 0.0, 14.0))
            .spacing(8.0)
            .cross_align(Alignment::Center)
            .child(
                rect()
                    .width(Size::px(TAG_DOT))
                    .height(Size::px(TAG_DOT))
                    .corner_radius(TAG_DOT / 2.0)
                    .background(color(self.color.rgba())),
            )
            .child(Text::new(name.clone()).width(Size::flex(1.0)))
            .child(Checkbox::new(name, shown).style(|style| CheckboxStyle {
                label_position: None,
                ..style
            }))
    }
}

const TAG_DOT: f32 = 12.0;

fn sidebar_pane() -> VStack {
    let d = Preferences::default();
    let home = window::home();
    let item = |label: Cow<'static, str>, symbol: Symbol, key, default| {
        checkbox(label, key, default).symbol(symbol)
    };
    let place = |kind: PlaceKind, key, default| {
        item(
            kind.title().into(),
            sidebar::place_symbol(kind),
            key,
            default,
        )
    };
    let rows = [(
        32.0,
        item(
            tr!("recents").into(),
            Symbol::Clock,
            "sidebar_recents",
            d.sidebar_recents,
        ),
    )]
    .into_iter()
    .map(|(height, control)| row(height, SIDEBAR_X, control))
    .chain([row(23.0, SIDEBAR_X - 1.0, section_header(tr!("favorites")))])
    .chain(
        [
            place(
                PlaceKind::Applications,
                "sidebar_applications",
                d.sidebar_applications,
            ),
            place(PlaceKind::Desktop, "sidebar_desktop", d.sidebar_desktop),
            place(
                PlaceKind::Documents,
                "sidebar_documents",
                d.sidebar_documents,
            ),
            place(
                PlaceKind::Downloads,
                "sidebar_downloads",
                d.sidebar_downloads,
            ),
            place(PlaceKind::Movies, "sidebar_movies", d.sidebar_movies),
            place(PlaceKind::Music, "sidebar_music", d.sidebar_music),
            place(PlaceKind::Pictures, "sidebar_pictures", d.sidebar_pictures),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, control)| row(if index == 6 { 32.0 } else { 28.0 }, SIDEBAR_X, control)),
    )
    .chain([row(23.0, SIDEBAR_X - 1.0, section_header(tr!("locations")))])
    .chain(
        [
            item(
                platform::display_name(&home).into(),
                Symbol::House,
                "sidebar_home",
                d.sidebar_home,
            ),
            item(
                tr!("hard-disks").into(),
                Symbol::InternalDrive,
                "sidebar_computer",
                d.sidebar_computer,
            ),
            item(
                tr!("external-disks").into(),
                Symbol::ExternalDrive,
                "sidebar_external_disks",
                d.sidebar_external_disks,
            ),
            item(
                tr!("connected-servers").into(),
                Symbol::Display,
                "sidebar_connected_servers",
                d.sidebar_connected_servers,
            ),
            item(
                tr!("trash").into(),
                Symbol::Trash,
                "sidebar_trash",
                d.sidebar_trash,
            ),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, control)| row(if index == 4 { 32.0 } else { 28.0 }, SIDEBAR_X, control)),
    )
    .chain([
        row(23.0, SIDEBAR_X - 1.0, section_header(tr!("tags"))),
        row(
            16.0,
            SIDEBAR_X,
            item(
                tr!("recent-tags").into(),
                Symbol::Tag,
                "sidebar_recent_tags",
                d.sidebar_recent_tags,
            ),
        ),
    ]);
    pane(391.0, 19.0, 32.0)
        .child(row(32.0, 27.0, heading(tr!("show-in-sidebar"))))
        .children(rows.map(IntoElement::into_element))
}

const SIDEBAR_X: f32 = 41.0;

fn advanced_pane() -> VStack {
    let d = Preferences::default();
    let scope = use_app_storage("search_scope", d.search_scope);
    let search = PopUpButton::new(tr!("when-performing-search"), scope)
        .item(tr!("search-this-computer"))
        .item(tr!("search-current-folder"))
        .item(tr!("search-previous-scope"))
        .width(Size::px(274.0));
    pane(394.0, 19.0, 19.0)
        .child(row(
            26.0,
            28.0,
            checkbox(
                tr!("warn-before-changing-extension"),
                "warn_before_changing_extension",
                d.warn_before_changing_extension,
            ),
        ))
        .child(row(
            26.0,
            28.0,
            checkbox(
                tr!("warn-before-emptying-trash"),
                "warn_before_emptying_trash",
                d.warn_before_emptying_trash,
            ),
        ))
        .child(row(
            26.0,
            28.0,
            checkbox(
                tr!("remove-old-trash-items"),
                "remove_old_trash_items",
                d.remove_old_trash_items,
            ),
        ))
        .child(row(26.0, 27.0, heading(tr!("keep-folders-on-top"))))
        .child(row(
            34.0,
            50.0,
            checkbox(
                tr!("in-windows-sorting-by-name"),
                "folders_on_top",
                d.folders_on_top,
            ),
        ))
        .child(row(24.0, 27.0, heading(tr!("when-performing-search"))))
        .child(row(26.0, 50.0, search))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn volume(path: &str, ejectable: bool, id: &str) -> Volume {
        Volume {
            name: String::new(),
            path: Some(PathBuf::from(path)),
            ejectable,
            id: id.to_owned(),
        }
    }

    #[test]
    fn volumes_show_by_finder_kind() {
        let preferences = Preferences {
            sidebar_computer: true,
            sidebar_external_disks: false,
            ..Preferences::default()
        };
        assert!(!preferences.shows_volume(&volume("/", false, "/dev/sda2")));
        assert!(!preferences.shows_volume(&volume("/media/usb", true, "/dev/sdb1")));
        assert!(preferences.shows_volume(&volume("/mnt/data", false, "/dev/sda3")));
        assert!(preferences.shows_volume(&volume("/home/ana/remote", false, "")));
    }

    #[test]
    fn new_windows_fall_back_when_the_chosen_folder_is_gone() {
        let places = [Place {
            kind: PlaceKind::Home,
            path: PathBuf::from("/home/ana"),
        }];
        let at = |new_windows_show, folder: &str| {
            Preferences {
                new_windows_show,
                new_window_folder: PathBuf::from(folder),
                ..Preferences::default()
            }
            .new_window_folder(&places)
        };
        assert_eq!(at(4, ""), Some(PathBuf::from(sidebar::RECENTS)));
        assert_eq!(at(1, ""), Some(PathBuf::from("/home/ana")));
        assert_eq!(at(2, ""), None);
        assert_eq!(at(CHOSEN_FOLDER, "/no/such/folder"), None);
        let temp = std::env::temp_dir();
        assert_eq!(at(CHOSEN_FOLDER, &temp.to_string_lossy()), Some(temp));
    }
}
