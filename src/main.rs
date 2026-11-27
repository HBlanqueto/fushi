mod folder;
mod format;
mod icons;
mod localize;
mod menus;
mod places;
mod platform;
mod settings;

use std::path::{Path, PathBuf};

use bk::app::{Action, SELECT_ALL, Settings, use_defaults, use_menu_action};
use bk::buttons::MenuButton;
use bk::main_menu::{use_menu_checked, use_menu_enabled, use_menu_label, use_submenu_items};
use bk::menu::{CheckState, MenuItem};
use bk::path_control::PathControl;
use bk::prelude::*;
use bk::sidebar::SidebarSection;
use bk::views::collection::CollectionView;
use bk::views::navigation::History;
use bk::views::table::Table;
use bk::views::table::Visibility;
use torin::prelude::Content;

use crate::folder::Item;
use crate::localize::tr;
use crate::menus::*;
use crate::places::{Place, PlaceKind};
use crate::settings::{NEW_WINDOW_TARGETS, Preferences, SettingsView};

const ID: &str = "org.malaysia.Fushi";
const RECENT_FOLDERS_KEPT: usize = 10;
const RECENT_FOLDER: &str = "recent-folder:";
const CLEAR_RECENT_FOLDERS: &str = "clear-recent-folders";
// Finder's view pop-up capsule, glass included (docs/finder-window.md, toolbar item 2).
const VIEW_POPUP_WIDTH: f32 = 47.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ViewMode {
    Icons,
    List,
}

fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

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
fn place_name(places: &[Place], path: &Path) -> String {
    match places.iter().find(|place| place.path == path) {
        Some(place) if place.kind == PlaceKind::Trash => place.kind.title().to_owned(),
        _ => platform::display_name(path),
    }
}

// The desktop entry starts Fushi with `%U`: a folder as a file:// URI or a path.
fn launch_folder() -> Option<PathBuf> {
    let argument = std::env::args().nth(1)?;
    let path = bk::portal::file_path(&argument).unwrap_or_else(|| PathBuf::from(&argument));
    path.is_dir().then_some(path)
}

fn place_of(places: &[Place], kind: PlaceKind) -> Option<PathBuf> {
    places
        .iter()
        .find(|place| place.kind == kind)
        .map(|place| place.path.clone())
}

#[derive(PartialEq)]
struct FinderWindow;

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
                        .and_then(|&kind| place_of(&places, kind))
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
            let place = |kind| place_of(&menu_places, kind);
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
            place_of(&places, PlaceKind::Applications).is_some(),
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

        let shown = |kinds: &[PlaceKind]| -> Vec<Place> {
            kinds
                .iter()
                .filter(|&&kind| preferences.read().shows(kind))
                .filter_map(|&kind| places.iter().find(|place| place.kind == kind).cloned())
                .collect()
        };
        let favorites = shown(&FAVORITES).into_iter().map(|entry| {
            SidebarItem::new(place_name(&places, &entry.path))
                .symbol(place_symbol(entry.kind))
                .tag(place, entry.path)
        });
        let locations = shown(&LOCATIONS)
            .into_iter()
            .map(|entry| location(place_name(&places, &entry.path), entry, place));
        let sidebar = Sidebar::new()
            .traffic_lights(true)
            .child(SidebarSection::new(tr!("favorites")).children(favorites))
            .child(SidebarSection::new(tr!("locations")).children(locations));

        let content = match *mode.read() {
            ViewMode::Icons => icon_view(&items.read(), selection, open_rows).into_element(),
            ViewMode::List => list_view(&items.read(), selection, open_rows).into_element(),
        };

        let detail = VStack::new()
            .expanded()
            .child(
                Titlebar::new()
                    .title(place_name(&places, &current))
                    .with_sidebar(true)
                    .left(
                        ToolGroup::new()
                            .style(|style: ToolGroupStyle| ToolGroupStyle {
                                separator: Some(StateValue::new(ShapeStyle::Role(Role::Separator))),
                                ..style
                            })
                            .child(
                                IconButton::new(Symbol::ChevronLeft, BACK.title())
                                    .disabled(!history.read().can_go_back())
                                    .on_press(move |_| history.write().back()),
                            )
                            .child(
                                IconButton::new(Symbol::ChevronRight, FORWARD.title())
                                    .disabled(!history.read().can_go_forward())
                                    .on_press(move |_| history.write().forward()),
                            ),
                    )
                    .toolbar(ToolbarItem::new(
                        ToolbarItemPlacement::PrimaryAction,
                        ToolGroup::new()
                            .style(|style: ToolGroupStyle| ToolGroupStyle {
                                item_size: (
                                    VIEW_POPUP_WIDTH - 2.0 * style.padding_alone,
                                    style.item_size.1,
                                ),
                                ..style
                            })
                            .child(view_menu(*mode.read(), on_action.clone())),
                    ))
                    .toolbar(ToolbarItem::new(
                        ToolbarItemPlacement::PrimaryAction,
                        ToolGroup::new()
                            .style(|style: ToolGroupStyle| ToolGroupStyle {
                                separator: style
                                    .separator
                                    .map(|_| StateValue::new(ShapeStyle::Clear)),
                                ..style
                            })
                            .child(
                                IconButton::new(Symbol::SquareAndArrowUp, tr!("share"))
                                    .disabled(!has_selection),
                            )
                            .child(
                                IconButton::new(Symbol::Tag, tr!("edit-tags"))
                                    .disabled(!has_selection),
                            )
                            .child(action_menu(on_action)),
                    ))
                    .toolbar(ToolbarItem::new(
                        ToolbarItemPlacement::PrimaryAction,
                        IconButton::new(Symbol::MagnifyingGlass, tr!("search")),
                    )),
            )
            .content(Content::flex())
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .child(content),
            )
            .maybe_child(path_bar_shown.read().then(|| path_bar(&current, history)))
            .maybe_child(
                status_bar_shown
                    .read()
                    .then(|| status_bar(&current, items.read().len())),
            );

        SplitView::new(sidebar, detail)
            .sidebar_width(229.0)
            .sidebar_visible(*sidebar_shown.read())
    }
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

fn view_menu(mode: ViewMode, on_action: Callback<String, ()>) -> MenuButton {
    let symbol = match mode {
        ViewMode::Icons => Symbol::SquareGrid,
        ViewMode::List => Symbol::ListBullet,
    };
    let checked = |action: Action, shown: bool| {
        action
            .item_with(shown, CheckState::Checkbox(false))
            .with_shortcut("")
    };
    MenuButton::system_image(
        tr!("view"),
        symbol,
        vec![
            AS_ICONS
                .item_with(true, CheckState::Checkbox(mode == ViewMode::Icons))
                .with_shortcut(""),
            AS_LIST
                .item_with(true, CheckState::Checkbox(mode == ViewMode::List))
                .with_shortcut(""),
            checked(AS_COLUMNS, false),
            checked(AS_GALLERY, false),
        ],
    )
    .menu_indicator(Visibility::Visible)
    .on_activate(on_action)
}

// Finder's Action menu (docs/finder-window.md, "Action menu"), without the Apple-only and tag rows.
fn action_menu(on_action: Callback<String, ()>) -> MenuButton {
    MenuButton::system_image(
        tr!("action"),
        Symbol::Ellipsis,
        vec![
            NEW_FOLDER.item(true).with_shortcut(""),
            MenuItem::Separator,
            GET_INFO.item(false).with_shortcut(""),
            QUICK_LOOK.item(false).with_shortcut(""),
            MenuItem::Separator,
            USE_GROUPS.item(false).with_shortcut(""),
            SHOW_VIEW_OPTIONS.item(false).with_shortcut(""),
        ],
    )
    .on_activate(on_action)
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

fn path_bar(current: &Path, mut history: State<History<PathBuf>>) -> Element {
    let ancestors: Vec<PathBuf> = current
        .ancestors()
        .map(Path::to_path_buf)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let targets = ancestors.clone();
    let control = ancestors
        .iter()
        .fold(PathControl::new(tr!("path")), |control, path| {
            let symbol = if path.parent().is_none() {
                Symbol::InternalDrive
            } else {
                Symbol::Folder
            };
            control.item(symbol, platform::display_name(path))
        });
    rect()
        .width(Size::fill())
        .height(Size::px(30.0))
        .padding((0.0, SPACE_2))
        .main_align(Alignment::Center)
        .child(control.on_select(move |index: usize| {
            if let Some(path) = targets.get(index) {
                history.write().push(path.clone());
            }
        }))
        .into_element()
}

fn status_bar(current: &Path, count: usize) -> Element {
    let space = folder::available_space(current).map_or_else(String::new, format::byte_count);
    rect()
        .width(Size::fill())
        .height(Size::px(28.0))
        .center()
        .child(Text::new(tr!("status", count = count, space = space)).font(FOOTNOTE))
        .into_element()
}

fn item_icon(item: &Item, size: f32) -> Element {
    match icons::icon(&item.path, size) {
        Some(png) => Image::data(png).frame(size, size).into_element(),
        None => Image::system(if item.is_dir {
            Symbol::Folder
        } else {
            Symbol::Document
        })
        .size(size)
        .into_element(),
    }
}

fn icon_view(
    items: &[Item],
    selection: State<Vec<usize>>,
    open: impl Fn(Vec<usize>) + 'static,
) -> impl IntoElement {
    ScrollView::new().expanded().child(
        items
            .iter()
            .fold(
                CollectionView::new(tr!("contents")).style(|style: CollectionViewStyle| {
                    CollectionViewStyle {
                        font: CALLOUT,
                        ..style
                    }
                }),
                |view, item| view.item(item_icon(item, 64.0), item.display.clone()),
            )
            .selection(selection)
            .primary_action(open),
    )
}

fn list_view(
    items: &[Item],
    selection: State<Vec<usize>>,
    open: impl Fn(Vec<usize>) + 'static,
) -> impl IntoElement {
    Table::new(
        tr!("contents"),
        [tr!("name"), tr!("date-modified"), tr!("size"), tr!("kind")],
    )
    .rows(
        items
            .iter()
            .map(|item| {
                vec![
                    item.display.clone(),
                    String::new(),
                    if item.is_dir {
                        "--".to_owned()
                    } else {
                        format::byte_count(item.size)
                    },
                    platform::kind(&item.path, item.is_dir),
                ]
            })
            .collect(),
    )
    .selection(selection)
    .primary_action(open)
}

fn main() -> Result<(), RunError> {
    bk::i18n::use_app_language(ID);
    Application::new(ID)
        .window("Fushi", || FinderWindow)
        .options(|window| {
            window
                .size((920, 436))
                .window_style(WindowStyle::HiddenTitleBar)
        })
        .scene(Settings::new(|| SettingsView).options(|window| window.size((377, 527))))
        .commands(menus::commands())
        .run()
}
