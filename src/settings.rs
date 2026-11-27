use bk::platform::WindowControls;
use bk::prelude::*;
use serde::Deserialize;

use crate::localize::tr;
use crate::places::PlaceKind;

/// Where a new window opens, in the order of the General pop-up.
pub const NEW_WINDOW_TARGETS: [PlaceKind; 5] = [
    PlaceKind::Home,
    PlaceKind::Desktop,
    PlaceKind::Documents,
    PlaceKind::Downloads,
    PlaceKind::Computer,
];

/// The settings the main window reads; each field is a key the Settings window saves with `use_app_storage`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Preferences {
    pub new_window_target: usize,
    pub sidebar_applications: bool,
    pub sidebar_desktop: bool,
    pub sidebar_documents: bool,
    pub sidebar_downloads: bool,
    pub sidebar_movies: bool,
    pub sidebar_music: bool,
    pub sidebar_pictures: bool,
    pub sidebar_home: bool,
    pub sidebar_computer: bool,
    pub sidebar_trash: bool,
    pub warn_before_emptying_trash: bool,
    pub folders_on_top: bool,
}

// Finder's defaults on a new account (docs/finder-window.md and Finder Settings).
impl Default for Preferences {
    fn default() -> Self {
        Self {
            new_window_target: 0,
            sidebar_applications: true,
            sidebar_desktop: true,
            sidebar_documents: true,
            sidebar_downloads: true,
            sidebar_movies: false,
            sidebar_music: false,
            sidebar_pictures: false,
            sidebar_home: false,
            sidebar_computer: false,
            sidebar_trash: true,
            warn_before_emptying_trash: true,
            folders_on_top: false,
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
}

fn heading(title: &'static str) -> Text {
    Text::new(title).font(HEADLINE)
}

fn checkbox(label: &'static str, key: &'static str, default: bool) -> Checkbox {
    Checkbox::new(label, use_app_storage(key, default))
}

#[derive(PartialEq)]
pub struct SettingsView;

impl Component for SettingsView {
    fn render(&self) -> impl IntoElement {
        use_hook(|| WindowControls::get().set_title(tr!("settings-title")));
        let defaults = Preferences::default();
        let target = use_app_storage("new_window_target", defaults.new_window_target);
        let general = VStack::new()
            .padding(SPACE_4)
            .spacing(SPACE_2)
            .cross_align(Alignment::Start)
            .child(heading(tr!("new-windows-show")))
            .child(NEW_WINDOW_TARGETS.iter().fold(
                PopUpButton::new(tr!("new-windows-show"), target),
                |popup, kind| popup.item(kind.title()),
            ));
        let sidebar = VStack::new()
            .padding(SPACE_4)
            .spacing(SPACE_2)
            .cross_align(Alignment::Start)
            .child(heading(tr!("show-in-sidebar")))
            .child(Text::new(tr!("favorites")).font(SUBHEADLINE))
            .child(checkbox(
                tr!("applications"),
                "sidebar_applications",
                defaults.sidebar_applications,
            ))
            .child(checkbox(
                tr!("desktop"),
                "sidebar_desktop",
                defaults.sidebar_desktop,
            ))
            .child(checkbox(
                tr!("documents"),
                "sidebar_documents",
                defaults.sidebar_documents,
            ))
            .child(checkbox(
                tr!("downloads"),
                "sidebar_downloads",
                defaults.sidebar_downloads,
            ))
            .child(checkbox(
                tr!("movies"),
                "sidebar_movies",
                defaults.sidebar_movies,
            ))
            .child(checkbox(
                tr!("music"),
                "sidebar_music",
                defaults.sidebar_music,
            ))
            .child(checkbox(
                tr!("pictures"),
                "sidebar_pictures",
                defaults.sidebar_pictures,
            ))
            .child(Text::new(tr!("locations")).font(SUBHEADLINE))
            .child(checkbox(tr!("home"), "sidebar_home", defaults.sidebar_home))
            .child(checkbox(
                tr!("hard-disks"),
                "sidebar_computer",
                defaults.sidebar_computer,
            ))
            .child(checkbox(
                tr!("trash"),
                "sidebar_trash",
                defaults.sidebar_trash,
            ));
        let advanced = VStack::new()
            .padding(SPACE_4)
            .spacing(SPACE_2)
            .cross_align(Alignment::Start)
            .child(checkbox(
                tr!("warn-before-emptying-trash"),
                "warn_before_emptying_trash",
                defaults.warn_before_emptying_trash,
            ))
            .child(heading(tr!("keep-folders-on-top")))
            .child(checkbox(
                tr!("in-windows-sorting-by-name"),
                "folders_on_top",
                defaults.folders_on_top,
            ));
        TabView::new(tr!("settings-title"))
            .style(|_| TabViewStyle::toolbar())
            .tab(Symbol::GearShape, tr!("general"), general)
            .tab(Symbol::SidebarLeft, tr!("sidebar"), sidebar)
            .tab(Symbol::GearShape2, tr!("advanced"), advanced)
    }
}
