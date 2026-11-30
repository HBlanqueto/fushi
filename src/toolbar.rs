use std::path::PathBuf;

use bk::app::Action;
use bk::buttons::MenuButton;
use bk::menu::{CheckState, MenuItem};
use bk::prelude::*;
use bk::views::navigation::History;
use bk::views::table::Visibility;

use crate::localize::tr;
use crate::location::Location;
use crate::menus::*;
use crate::views::ViewMode;

// Finder's view pop-up capsule, glass included (docs/finder-window.md, toolbar item 2).
const VIEW_POPUP_WIDTH: f32 = 47.0;
// Finder's Group pull-down capsule (docs/finder-window.md, toolbar item 3).
const GROUP_MENU_WIDTH: f32 = 49.0;
// Finder's Back/Forward capsule (docs/finder-window.md, toolbar item 1).
const BACK_FORWARD_WIDTH: f32 = 75.0;

// The slot that makes a group of `count` items `width` wide, separators included.
fn slot_width(style: &ToolGroupStyle, width: f32, count: usize) -> f32 {
    let count = count as f32;
    (width - 2.0 * style.padding - (count - 1.0) * style.separator_size.0) / count
}

#[allow(clippy::too_many_arguments)]
pub fn toolbar(
    title: String,
    mut history: State<History<Location>>,
    mode: ViewMode,
    has_selection: bool,
    on_action: Callback<String, ()>,
    shown: bool,
    search: State<String>,
    grouped: bool,
    search_presented: State<bool>,
) -> Titlebar {
    // Finder's Hide Toolbar leaves a plain title bar and hides the sidebar with it.
    if !shown {
        return Titlebar::new().title(title);
    }
    let current = history.read().current().clone();
    Titlebar::new()
        .title(title)
        .with_sidebar(true)
        .toolbar_removing(ToolbarDefaultItemKind::SidebarToggle)
        // Finder's browser toolbar: its context menu changes the display mode, kept across launches.
        .toolbar_id("browser")
        // Finder's Back/Forward leaves last for the «»» menu, as a disabled "Back/Forward" row.
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::Navigation,
                ToolGroup::new()
                    .style(|style: ToolGroupStyle| ToolGroupStyle {
                        separator: Some(StateValue::new(ShapeStyle::Role(Role::Separator))),
                        item_size: (slot_width(&style, BACK_FORWARD_WIDTH, 2), style.item_size.1),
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
            .id("back-forward")
            .menu_form(
                vec![MenuItem::action("back-forward", tr!("back-forward")).with_enabled(false)],
                on_action.clone(),
            ),
        )
        // Finder's View control: four segments while the bar has room, its pop-up when it does not.
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                ViewControl {
                    mode,
                    on_action: on_action.clone(),
                },
            )
            .collapsed(
                ToolGroup::new()
                    .style(|style: ToolGroupStyle| ToolGroupStyle {
                        item_size: (
                            VIEW_POPUP_WIDTH - 2.0 * style.padding_alone,
                            style.item_size.1,
                        ),
                        ..style
                    })
                    .child(view_menu(mode, on_action.clone())),
            )
            .id("view")
            .menu_form(
                vec![MenuItem::submenu(tr!("view"), view_items(mode))],
                on_action.clone(),
            ),
        )
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                ToolGroup::new()
                    .style(|style: ToolGroupStyle| ToolGroupStyle {
                        item_size: (
                            GROUP_MENU_WIDTH - 2.0 * style.padding_alone,
                            style.item_size.1,
                        ),
                        ..style
                    })
                    .child(group_menu(grouped, on_action.clone())),
            )
            .label(tr!("group"))
            .id("group")
            .menu_form(
                vec![MenuItem::submenu(tr!("group-by"), group_items(grouped))],
                on_action.clone(),
            ),
        )
        // Finder's Share, Edit Tags and Action are three items in one capsule, and overflow one at a time.
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                IconButton::new(Symbol::SquareAndArrowUp, tr!("share")).disabled(!has_selection),
            )
            .id("share")
            .menu_form(
                vec![MenuItem::action("share", tr!("share")).with_enabled(has_selection)],
                on_action.clone(),
            ),
        )
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                IconButton::new(Symbol::Tag, tr!("toolbar-edit-tags")).disabled(!has_selection),
            )
            .id("edit-tags")
            .menu_form(
                vec![
                    MenuItem::action(EDIT_TAGS.id, tr!("toolbar-edit-tags"))
                        .with_enabled(has_selection),
                ],
                on_action.clone(),
            ),
        )
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                action_menu(on_action.clone()),
            )
            .id("action")
            .menu_form(
                vec![MenuItem::submenu(tr!("action"), action_items())],
                on_action.clone(),
            ),
        )
        .toolbar(palette_item(
            NEW_FOLDER,
            Symbol::Folder,
            tr!("new-folder"),
            true,
            &on_action,
        ))
        .toolbar(palette_item(
            MOVE_TO_TRASH,
            Symbol::Trash,
            tr!("toolbar-delete"),
            has_selection,
            &on_action,
        ))
        .toolbar(palette_item(
            CONNECT_TO_SERVER,
            Symbol::Display,
            tr!("toolbar-connect"),
            true,
            &on_action,
        ))
        .toolbar(palette_item(
            GET_INFO,
            Symbol::InfoCircle,
            tr!("get-info"),
            has_selection,
            &on_action,
        ))
        .toolbar(palette_item(
            EJECT,
            Symbol::Eject,
            tr!("eject"),
            true,
            &on_action,
        ))
        .toolbar(palette_item(
            TOGGLE_PREVIEW,
            Symbol::SidebarRight,
            tr!("toolbar-preview"),
            true,
            &on_action,
        ))
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                ToolbarSearch::new(search, tr!("search"))
                    .collapsed(true)
                    .is_presented(search_presented),
            )
            .id("search")
            .label(tr!("search")),
        )
        // Finder's title opens the folder's path, up to the disk, on a secondary click.
        .title_menu(crate::bars::path_menu(&current), move |path: String| {
            history.write().push(Location::Local(PathBuf::from(path)))
        })
}

// An item of Finder's Customize Toolbar palette that runs one action; it shows once the user adds it.
fn palette_item(
    action: Action,
    symbol: Symbol,
    label: &'static str,
    enabled: bool,
    on_action: &Callback<String, ()>,
) -> ToolbarItem {
    let run = on_action.clone();
    ToolbarItem::new(
        ToolbarItemPlacement::PrimaryAction,
        IconButton::new(symbol, label)
            .disabled(!enabled)
            .on_press(move |_| run.call(action.id.to_string())),
    )
    .id(action.id)
    .label(label)
    .shows_by_default(false)
    .menu_form(
        vec![MenuItem::action(action.id, label).with_enabled(enabled)],
        on_action.clone(),
    )
}

fn view_items(mode: ViewMode) -> Vec<MenuItem> {
    let item = |action: Action, shown: Option<ViewMode>| {
        action
            .item_with(shown.is_some(), CheckState::Checkbox(shown == Some(mode)))
            .with_shortcut("")
    };
    vec![
        item(AS_ICONS, Some(ViewMode::Icons)),
        item(AS_LIST, Some(ViewMode::List)),
        item(AS_COLUMNS, Some(ViewMode::Columns)),
        item(AS_GALLERY, Some(ViewMode::Gallery)),
    ]
}

const VIEWS: [(ViewMode, Action, Symbol); 4] = [
    (ViewMode::Icons, AS_ICONS, Symbol::SquareGrid),
    (ViewMode::List, AS_LIST, Symbol::ListBullet),
    (ViewMode::Columns, AS_COLUMNS, Symbol::RectangleSplit3x1),
    (ViewMode::Gallery, AS_GALLERY, Symbol::SquaresBelowRectangle),
];

fn view_index(mode: ViewMode) -> usize {
    VIEWS
        .iter()
        .position(|(shown, ..)| *shown == mode)
        .unwrap_or_default()
}

#[derive(PartialEq)]
struct ViewControl {
    mode: ViewMode,
    on_action: Callback<String, ()>,
}

impl Component for ViewControl {
    fn render(&self) -> impl IntoElement {
        let shown = use_reactive(&view_index(self.mode));
        let mut selection = use_state(|| *shown.peek());
        let on_action = self.on_action.clone();
        use_side_effect(move || {
            let chosen = *selection.read();
            if chosen != *shown.peek() {
                on_action.call(VIEWS[chosen].1.id.to_string());
            }
        });
        use_side_effect(move || selection.set_if_modified(*shown.read()));
        VIEWS.iter().fold(
            SegmentedControl::new(tr!("view"), selection),
            |control, (_, action, symbol)| control.segment_image(*symbol, action.title()),
        )
    }
}

fn view_menu(mode: ViewMode, on_action: Callback<String, ()>) -> MenuButton {
    MenuButton::system_image(tr!("view"), VIEWS[view_index(mode)].2, view_items(mode))
        .menu_indicator(Visibility::Visible)
        .pulls_down(false)
        .on_activate(on_action)
}

// Finder's Group menu (docs/finder-window.md, "Group menu"); Fushi does not group yet, so None stays checked.
pub const GROUP_NONE: &str = "group-none";
pub const GROUP_KIND: &str = "group-kind";

fn group_items(grouped: bool) -> Vec<MenuItem> {
    let by = |id: &str, label: &'static str| MenuItem::action(id, label).with_enabled(false);
    vec![
        MenuItem::action(GROUP_NONE, tr!("none")).with_check(CheckState::Checkbox(!grouped)),
        MenuItem::Separator,
        by("group-name", tr!("name")),
        MenuItem::action(GROUP_KIND, tr!("kind")).with_check(CheckState::Checkbox(grouped)),
        by("group-application", tr!("application")),
        by("group-last-opened", tr!("date-last-opened")),
        by("group-added", tr!("date-added")),
        by("group-modified", tr!("date-modified")),
        by("group-created", tr!("date-created")),
        by("group-size", tr!("size")),
        by("group-tags", tr!("tags")),
    ]
}

fn group_menu(grouped: bool, on_action: Callback<String, ()>) -> MenuButton {
    MenuButton::system_image(
        tr!("group"),
        Symbol::SquareGrid3x1BelowLineGrid1x2,
        group_items(grouped),
    )
    .menu_indicator(Visibility::Visible)
    .on_activate(on_action)
}

// Finder's Action menu (docs/finder-window.md, "Action menu"), without the Apple-only and tag rows.
fn action_items() -> Vec<MenuItem> {
    vec![
        NEW_FOLDER.item(true).with_shortcut(""),
        MenuItem::Separator,
        GET_INFO.item(false).with_shortcut(""),
        QUICK_LOOK.item(false).with_shortcut(""),
        MenuItem::Separator,
        USE_GROUPS.item(false).with_shortcut(""),
        SHOW_VIEW_OPTIONS.item(false).with_shortcut(""),
    ]
}

fn action_menu(on_action: Callback<String, ()>) -> MenuButton {
    MenuButton::system_image(tr!("action"), Symbol::Ellipsis, action_items()).on_activate(on_action)
}
