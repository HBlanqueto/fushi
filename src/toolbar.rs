use std::path::PathBuf;

use bk::app::Action;
use bk::buttons::MenuButton;
use bk::menu::{CheckState, MenuItem};
use bk::prelude::*;
use bk::views::navigation::History;
use bk::views::table::Visibility;

use crate::localize::tr;
use crate::menus::*;
use crate::views::ViewMode;

// Finder's view pop-up capsule, glass included (docs/finder-window.md, toolbar item 2).
const VIEW_POPUP_WIDTH: f32 = 47.0;
// Finder's Group pull-down capsule (docs/finder-window.md, toolbar item 3).
const GROUP_MENU_WIDTH: f32 = 49.0;
// Finder's Back/Forward and Share/Tags/Action capsules (docs/finder-window.md, toolbar items 1 and 4–6).
const BACK_FORWARD_WIDTH: f32 = 75.0;
const SHARE_CAPSULE_WIDTH: f32 = 113.0;

// The slot that makes a group of `count` items `width` wide, separators included.
fn slot_width(style: &ToolGroupStyle, width: f32, count: usize) -> f32 {
    let count = count as f32;
    (width - 2.0 * style.padding - (count - 1.0) * style.separator_size.0) / count
}

pub fn toolbar(
    title: String,
    mut history: State<History<PathBuf>>,
    mode: ViewMode,
    has_selection: bool,
    on_action: Callback<String, ()>,
    shown: bool,
    search: State<String>,
) -> Titlebar {
    // Finder's Hide Toolbar leaves a plain title bar and hides the sidebar with it.
    if !shown {
        return Titlebar::new().title(title);
    }
    Titlebar::new()
        .title(title)
        .with_sidebar(true)
        .left(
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
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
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
                    .child(group_menu()),
            )
            .menu_form(
                vec![MenuItem::submenu(tr!("group-by"), group_items())],
                on_action.clone(),
            ),
        )
        .toolbar(
            ToolbarItem::new(
                ToolbarItemPlacement::PrimaryAction,
                ToolGroup::new()
                    .style(|style: ToolGroupStyle| ToolGroupStyle {
                        separator: style
                            .separator
                            .as_ref()
                            .map(|_| StateValue::new(ShapeStyle::Clear)),
                        item_size: (
                            slot_width(&style, SHARE_CAPSULE_WIDTH, 3),
                            style.item_size.1,
                        ),
                        ..style
                    })
                    .child(
                        IconButton::new(Symbol::SquareAndArrowUp, tr!("share"))
                            .disabled(!has_selection),
                    )
                    .child(
                        IconButton::new(Symbol::Tag, tr!("toolbar-edit-tags"))
                            .disabled(!has_selection),
                    )
                    .child(action_menu(on_action.clone())),
            )
            .menu_form(
                vec![
                    MenuItem::action("share", tr!("share")).with_enabled(has_selection),
                    MenuItem::action(EDIT_TAGS.id, tr!("toolbar-edit-tags"))
                        .with_enabled(has_selection),
                    MenuItem::submenu(tr!("action"), action_items()),
                ],
                on_action,
            ),
        )
        .toolbar(ToolbarItem::new(
            ToolbarItemPlacement::PrimaryAction,
            ToolbarSearch::new(search, tr!("search")).collapsed(true),
        ))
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

fn view_menu(mode: ViewMode, on_action: Callback<String, ()>) -> MenuButton {
    let symbol = match mode {
        ViewMode::Icons => Symbol::SquareGrid,
        ViewMode::List => Symbol::ListBullet,
        ViewMode::Columns => Symbol::RectangleSplit3x1,
        ViewMode::Gallery => Symbol::Photo,
    };
    MenuButton::system_image(tr!("view"), symbol, view_items(mode))
        .menu_indicator(Visibility::Visible)
        .pulls_down(false)
        .on_activate(on_action)
}

// Finder's Group menu (docs/finder-window.md, "Group menu"); Fushi does not group yet, so None stays checked.
fn group_items() -> Vec<MenuItem> {
    let by = |id: &str, label: &'static str| MenuItem::action(id, label).with_enabled(false);
    vec![
        MenuItem::action("group-none", tr!("none")).with_check(CheckState::Checkbox(true)),
        MenuItem::Separator,
        by("group-name", tr!("name")),
        by("group-kind", tr!("kind")),
        by("group-application", tr!("application")),
        by("group-last-opened", tr!("date-last-opened")),
        by("group-added", tr!("date-added")),
        by("group-modified", tr!("date-modified")),
        by("group-created", tr!("date-created")),
        by("group-size", tr!("size")),
        by("group-tags", tr!("tags")),
    ]
}

fn group_menu() -> MenuButton {
    MenuButton::system_image(
        tr!("group"),
        Symbol::SquareGrid3x1BelowLineGrid1x2,
        group_items(),
    )
    .menu_indicator(Visibility::Visible)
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
