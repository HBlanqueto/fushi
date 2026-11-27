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

pub fn toolbar(
    title: String,
    mut history: State<History<PathBuf>>,
    mode: ViewMode,
    has_selection: bool,
    on_action: Callback<String, ()>,
) -> Titlebar {
    Titlebar::new()
        .title(title)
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
                .child(view_menu(mode, on_action.clone())),
        ))
        .toolbar(ToolbarItem::new(
            ToolbarItemPlacement::PrimaryAction,
            ToolGroup::new()
                .style(|style: ToolGroupStyle| ToolGroupStyle {
                    separator: style.separator.map(|_| StateValue::new(ShapeStyle::Clear)),
                    ..style
                })
                .child(
                    IconButton::new(Symbol::SquareAndArrowUp, tr!("share"))
                        .disabled(!has_selection),
                )
                .child(IconButton::new(Symbol::Tag, tr!("edit-tags")).disabled(!has_selection))
                .child(action_menu(on_action)),
        ))
        .toolbar(ToolbarItem::new(
            ToolbarItemPlacement::PrimaryAction,
            IconButton::new(Symbol::MagnifyingGlass, tr!("search")),
        ))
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
