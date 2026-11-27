use std::path::{Path, PathBuf};

use bk::app::{SELECT_ALL, use_defaults, use_menu_action};
use bk::main_menu::{use_menu_checked, use_menu_enabled, use_menu_label, use_submenu_items};
use bk::menu::MenuItem;
use bk::prelude::*;
use bk::views::navigation::History;
use torin::prelude::Content;

use crate::folder::{self, Item};
use crate::localize::tr;
use crate::menus::*;
use crate::places::{Place, PlaceKind};
use crate::settings::{NEW_WINDOW_TARGETS, Preferences};
use crate::views::ViewMode;
use crate::{ID, bars, platform, sidebar, toolbar, views};

const RECENT_FOLDERS_KEPT: usize = 10;
const RECENT_FOLDER: &str = "recent-folder:";
const CLEAR_RECENT_FOLDERS: &str = "clear-recent-folders";

fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

// The desktop entry starts Fushi with `%U`: a folder as a file:// URI or a path.
fn launch_folder() -> Option<PathBuf> {
    let argument = std::env::args().nth(1)?;
    let path = bk::portal::file_path(&argument).unwrap_or_else(|| PathBuf::from(&argument));
    path.is_dir().then_some(path)
}

#[derive(PartialEq)]
pub struct FinderWindow;

impl Component for FinderWindow {
    fn render(&self) -> impl IntoElement {
        let home = use_hook(home);
        let places = use_hook(|| {
            let mut places = platform::places(&home);
            places.push(Place {
                kind: PlaceKind::Home,
                path: home.clone(),
            });
            places.push(Place {
                kind: PlaceKind::Computer,
                path: PathBuf::from("/"),
            });
            places
        });
        let preferences = use_defaults::<Preferences>(ID);
        let start = use_hook(|| {
            launch_folder()
                .or_else(|| {
                    NEW_WINDOW_TARGETS
                        .get(preferences.peek().new_window_target)
                        .and_then(|&kind| sidebar::place_of(&places, kind))
                })
                .unwrap_or_else(|| home.clone())
        });
        let mut history = use_state(|| History::new(start.clone()));
        let place = use_state(|| start.clone());
        let show_hidden = use_state(|| false);
        let mode = use_state(|| ViewMode::Icons);
        let selection = use_state(Vec::<usize>::new);
        let sidebar_shown = use_state(|| true);
        let path_bar_shown = use_state(|| true);
        let status_bar_shown = use_state(|| false);
        let items = use_memo(move || {
            let mut items =
                folder::list(history.read().current(), *show_hidden.read()).unwrap_or_default();
            if preferences.read().folders_on_top {
                items.sort_by_key(|item| !item.is_dir);
            }
            items
        });
        let current = history.read().current().clone();
        let recent_folders = use_app_storage("recent_folders", Vec::<PathBuf>::new());
        use_side_effect(move || {
            let (mut place, mut selection, mut recent_folders) = (place, selection, recent_folders);
            let current = history.read().current().clone();
            place.set_if_modified(current.clone());
            selection.set(Vec::new());
            let mut recent = recent_folders.peek().clone();
            recent.retain(|folder| *folder != current);
            recent.insert(0, current);
            recent.truncate(RECENT_FOLDERS_KEPT);
            recent_folders.set_if_modified(recent);
        });
        use_side_effect(move || {
            let chosen = place.read().clone();
            history.write().push(chosen);
        });

        let menu_places = places.clone();
        let menu_home = home.clone();
        let open_rows = move |rows: Vec<usize>| {
            let chosen: Vec<Item> = rows
                .iter()
                .filter_map(|&index| items.peek().get(index).cloned())
                .collect();
            for item in chosen {
                if item.is_dir {
                    let mut history = history;
                    history.write().push(item.path);
                } else {
                    platform::open(&item.path);
                }
            }
        };
        let handle = std::rc::Rc::new(move |id: &str| {
            let (mut history, mut mode, mut selection) = (history, mode, selection);
            let (mut sidebar_shown, mut path_bar_shown, mut status_bar_shown) =
                (sidebar_shown, path_bar_shown, status_bar_shown);
            let go = move |path: Option<PathBuf>| {
                if let Some(path) = path {
                    let mut history = history;
                    history.write().push(path);
                }
            };
            let place = |kind| sidebar::place_of(&menu_places, kind);
            match id {
                _ if id == AS_ICONS.id => mode.set(ViewMode::Icons),
                _ if id == AS_LIST.id => mode.set(ViewMode::List),
                _ if id == TOGGLE_SIDEBAR.id => sidebar_shown.toggle(),
                _ if id == TOGGLE_PATH_BAR.id => path_bar_shown.toggle(),
                _ if id == TOGGLE_STATUS_BAR.id => status_bar_shown.toggle(),
                _ if id == BACK.id => history.write().back(),
                _ if id == FORWARD.id => history.write().forward(),
                _ if id == ENCLOSING_FOLDER.id => {
                    let parent = history.read().current().parent().map(Path::to_path_buf);
                    go(parent);
                }
                _ if id == DOCUMENTS.id => go(place(PlaceKind::Documents)),
                _ if id == DESKTOP.id => go(place(PlaceKind::Desktop)),
                _ if id == DOWNLOADS.id => go(place(PlaceKind::Downloads)),
                _ if id == APPLICATIONS.id => go(place(PlaceKind::Applications)),
                _ if id == UTILITIES.id => go(platform::utilities()),
                _ if id == HOME.id => go(Some(menu_home.clone())),
                _ if id == COMPUTER.id => go(Some(PathBuf::from("/"))),
                _ if id == SELECT_ALL.id => selection.set((0..items.read().len()).collect()),
                _ if id == OPEN.id => open_rows(selection.peek().clone()),
                _ if id == CLEAR_RECENT_FOLDERS => {
                    let mut recent_folders = recent_folders;
                    recent_folders.set(Vec::new());
                }
                _ if id.starts_with(RECENT_FOLDER) => {
                    let folder = id[RECENT_FOLDER.len()..]
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| recent_folders.peek().get(index).cloned());
                    go(folder);
                }
                _ => {}
            }
        });
        let menu_handle = handle.clone();
        use_menu_action(move |id| menu_handle(id));
        let on_action = Callback::new(move |id: String| handle(&id));
        let has_selection = !selection.read().is_empty();
        use_menu_enabled(BACK.id, history.read().can_go_back());
        use_menu_enabled(FORWARD.id, history.read().can_go_forward());
        use_menu_enabled(ENCLOSING_FOLDER.id, current.parent().is_some());
        use_menu_enabled(OPEN.id, has_selection);
        use_menu_enabled(SELECT_ALL.id, !items.read().is_empty());
        use_menu_enabled(
            APPLICATIONS.id,
            sidebar::place_of(&places, PlaceKind::Applications).is_some(),
        );
        use_menu_enabled(UTILITIES.id, platform::utilities().is_some());
        use_submenu_items(RECENT_FOLDERS, recent_folder_items(&recent_folders.read()));
        use_menu_label(
            QUICK_LOOK.id,
            tr!("quick-look-item", name = platform::display_name(&current)),
        );
        use_menu_checked(AS_ICONS.id, *mode.read() == ViewMode::Icons);
        use_menu_checked(AS_LIST.id, *mode.read() == ViewMode::List);
        use_menu_label(
            TOGGLE_SIDEBAR.id,
            if *sidebar_shown.read() {
                tr!("hide-sidebar")
            } else {
                tr!("show-sidebar")
            },
        );
        use_menu_label(
            TOGGLE_PATH_BAR.id,
            if *path_bar_shown.read() {
                tr!("hide-path-bar")
            } else {
                tr!("show-path-bar")
            },
        );
        use_menu_label(
            TOGGLE_STATUS_BAR.id,
            if *status_bar_shown.read() {
                tr!("hide-status-bar")
            } else {
                tr!("show-status-bar")
            },
        );

        let sidebar = sidebar::sidebar(&places, &preferences.read(), place);

        let content = views::content(*mode.read(), &items.read(), selection, open_rows);

        let detail = VStack::new()
            .expanded()
            .child(toolbar::toolbar(
                sidebar::place_name(&places, &current),
                history,
                *mode.read(),
                has_selection,
                on_action,
            ))
            .content(Content::flex())
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .child(content),
            )
            .maybe_child(
                path_bar_shown
                    .read()
                    .then(|| bars::path_bar(&current, history)),
            )
            .maybe_child(
                status_bar_shown
                    .read()
                    .then(|| bars::status_bar(&current, items.read().len())),
            );

        SplitView::new(sidebar, detail)
            .sidebar_width(229.0)
            .sidebar_visible(*sidebar_shown.read())
    }
}

// Finder lists the recent folders by name, then "Clear Menu" (docs/finder-menus.md, Go ▸ Recent Folders).
fn recent_folder_items(folders: &[PathBuf]) -> Vec<MenuItem> {
    let mut named: Vec<(usize, String)> = folders
        .iter()
        .map(|folder| platform::display_name(folder))
        .enumerate()
        .collect();
    named.sort_by(|a, b| folder::natural_order(&a.1, &b.1));
    named
        .into_iter()
        .map(|(index, name)| MenuItem::action(format!("{RECENT_FOLDER}{index}"), name))
        .chain([
            MenuItem::Separator,
            MenuItem::action(CLEAR_RECENT_FOLDERS, tr!("clear-menu")),
        ])
        .collect()
}
