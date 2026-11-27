use std::cmp::Ordering;
use std::rc::Rc;

use bk::app::{Action, COPY};
use bk::menu::MenuItem;
use bk::prelude::*;
use bk::views::collection::CollectionView;
use bk::views::table::{SortOrder, Table};
use bk::views::tree::{Browser, TreeNode};

use crate::folder::{self, Item};
use crate::localize::tr;
use crate::menus::{
    DUPLICATE, GET_INFO, MAKE_ALIAS, MOVE_TO_TRASH, NEW_FOLDER, OPEN, QUICK_LOOK, RENAME,
    SHOW_VIEW_OPTIONS, SORT_BY_KIND, SORT_BY_MODIFIED, SORT_BY_NAME, SORT_BY_SIZE,
};
use crate::{format, icons, platform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Icons,
    List,
    Columns,
}

pub const NAME: usize = 0;
pub const DATE_MODIFIED: usize = 1;
pub const SIZE: usize = 2;
pub const KIND: usize = 3;

// Finder's list view, measured at its 16 pt icons: 20 pt rows; Date Modified, Size and Kind start
// 181, 97 and 121 wide, and Name takes the rest (docs/finder-behavior/list-view.md).
const LIST_ROW_HEIGHT: f32 = 20.0;
const LIST_COLUMN_WIDTHS: [(usize, f32); 3] = [(DATE_MODIFIED, 181.0), (SIZE, 97.0), (KIND, 121.0)];
// Finder's column view, measured: 245 pt columns; the preview shows a 203 pt picture of the item.
const BROWSER_COLUMN_WIDTH: f32 = 245.0;
const PREVIEW_SIZE: f32 = 203.0;

#[allow(clippy::too_many_arguments)]
pub fn content(
    mode: ViewMode,
    items: &[Item],
    selection: State<Vec<usize>>,
    open: impl Fn(Vec<usize>) + 'static,
    on_action: Callback<String, ()>,
    _rename: Option<crate::ops::Rename>,
    _on_start_rename: Callback<usize, ()>,
    icon_size: f32,
    sort_order: State<Option<SortOrder>>,
    column_path: State<Vec<usize>>,
) -> Element {
    match mode {
        ViewMode::Icons => icon_view(items, selection, open, on_action, icon_size).into_element(),
        ViewMode::List => list_view(items, selection, open, sort_order).into_element(),
        ViewMode::Columns => column_view(items, column_path, *sort_order.read()).into_element(),
    }
}

/// View ▸ Sort By's items with a list view column, and the order each asks for: names and kinds
/// A to Z, the newest and the largest first.
pub const SORT_MENU: [(Action, SortOrder); 4] = [
    (
        SORT_BY_NAME,
        SortOrder {
            column: NAME,
            ascending: true,
        },
    ),
    (
        SORT_BY_KIND,
        SortOrder {
            column: KIND,
            ascending: true,
        },
    ),
    (
        SORT_BY_MODIFIED,
        SortOrder {
            column: DATE_MODIFIED,
            ascending: false,
        },
    ),
    (
        SORT_BY_SIZE,
        SortOrder {
            column: SIZE,
            ascending: false,
        },
    ),
];

pub fn sort_for(id: &str) -> Option<SortOrder> {
    SORT_MENU
        .iter()
        .find(|(action, _)| action.id == id)
        .map(|&(_, order)| order)
}

/// Sorts `items`, listed in name order, by a list view column; ties keep the name order.
pub fn sort(items: &mut [Item], order: Option<SortOrder>) {
    let Some(SortOrder { column, ascending }) = order else {
        return;
    };
    let ordered = |order: Ordering| if ascending { order } else { order.reverse() };
    match column {
        DATE_MODIFIED => items.sort_by(|a, b| ordered(a.modified.cmp(&b.modified))),
        SIZE => items.sort_by(|a, b| ordered(size_key(a).cmp(&size_key(b)))),
        KIND => {
            let kinds: Vec<String> = items
                .iter()
                .map(|item| platform::kind(&item.path, item.is_dir).to_lowercase())
                .collect();
            let mut order: Vec<usize> = (0..items.len()).collect();
            order.sort_by(|&a, &b| ordered(kinds[a].cmp(&kinds[b])));
            let sorted: Vec<Item> = order.iter().map(|&index| items[index].clone()).collect();
            items.clone_from_slice(&sorted);
        }
        _ if !ascending => items.reverse(),
        _ => {}
    }
}

// Folders have no size in the list view ("--"), so they sort before the smallest file.
fn size_key(item: &Item) -> Option<u64> {
    (!item.is_dir).then_some(item.size)
}

fn item_image(item: &Item, size: f32) -> Image {
    match icons::icon(&item.path, size) {
        Some(png) => Image::data(png),
        None => Image::system(if item.is_dir {
            Symbol::Folder
        } else {
            Symbol::Document
        }),
    }
    .size(size)
}

// Finder's context menus for items and for the folder's background (docs/finder-menus.md).
fn context_menu(mut selection: State<Vec<usize>>, targets: Vec<usize>) -> Vec<MenuItem> {
    if targets.is_empty() {
        return vec![
            NEW_FOLDER.item(true),
            MenuItem::Separator,
            GET_INFO.item(false),
            MenuItem::Separator,
            SHOW_VIEW_OPTIONS.item(false),
        ];
    }
    selection.set_if_modified(targets);
    // shortcut: Rename stays off until the views draw the inline name editor (BK TextField gap).
    vec![
        OPEN.item(true),
        MenuItem::Separator,
        MOVE_TO_TRASH.item(true),
        MenuItem::Separator,
        GET_INFO.item(false),
        RENAME.item(false),
        DUPLICATE.item(true),
        MAKE_ALIAS.item(true),
        QUICK_LOOK.item(false),
        MenuItem::Separator,
        COPY.item(true),
    ]
}

// Finder's grid, measured with its icon size slider: columns stay 112 pt apart up to 80 pt icons,
// then grow with the icon; rows are 112 pt apart at the default 64 pt icon and grow with it too.
fn grid_pitch(icon_size: f32) -> (f32, f32) {
    let style = CollectionViewStyle::tengen();
    let grown = icon_size * 1.125;
    (
        style.tile_width.max(grown + 9.0),
        grown + style.tile_height - style.icon_size * 1.125,
    )
}

fn icon_view(
    items: &[Item],
    selection: State<Vec<usize>>,
    open: impl Fn(Vec<usize>) + 'static,
    on_action: Callback<String, ()>,
    icon_size: f32,
) -> impl IntoElement {
    let (tile_width, tile_height) = grid_pitch(icon_size);
    items
        .iter()
        .fold(
            CollectionView::new(tr!("contents")).style(move |style| CollectionViewStyle {
                icon_size,
                tile_width,
                tile_height,
                ..style
            }),
            |view, item| view.item(item_image(item, icon_size), item.display.clone()),
        )
        .selection(selection)
        .primary_action(open)
        .context_menu(move |targets| context_menu(selection, targets), on_action)
}

fn list_view(
    items: &[Item],
    selection: State<Vec<usize>>,
    open: impl Fn(Vec<usize>) + 'static,
    sort_order: State<Option<SortOrder>>,
) -> impl IntoElement {
    let sizes: Rc<Vec<String>> = Rc::new(
        items
            .iter()
            .map(|item| {
                if item.is_dir {
                    tr!("no-size").to_string()
                } else {
                    format::byte_count(item.size)
                }
            })
            .collect(),
    );
    let icon_size = TableStyle::tengen().icon_size;
    let rows = items
        .iter()
        .zip(sizes.iter())
        .map(|(item, size)| {
            vec![
                item.display.clone(),
                item.modified.map(format::date_modified).unwrap_or_default(),
                size.clone(),
                platform::kind(&item.path, item.is_dir),
            ]
        })
        .collect();
    LIST_COLUMN_WIDTHS
        .into_iter()
        .fold(
            Table::new(
                tr!("contents"),
                [tr!("name"), tr!("date-modified"), tr!("size"), tr!("kind")],
            ),
            |table, (column, width)| table.column_width(column, width),
        )
        .style(|style| TableStyle {
            row_height: LIST_ROW_HEIGHT,
            header_label: StateValue::new(ShapeStyle::Role(Role::SecondaryLabel)),
            ..style
        })
        .rows(rows)
        .icons(
            items
                .iter()
                .map(|item| item_image(item, icon_size))
                .collect(),
        )
        .cell(SIZE, move |row| {
            HStack::new()
                .width(Size::fill())
                .child(Spacer::new())
                .child(Text::new(sizes[row].clone()))
        })
        .sort_order(sort_order)
        .selection(selection)
        .primary_action(open)
}

// Only the folders on the selected path are read, so a column fills when it opens.
fn column_nodes(items: &[Item], path: &[usize], order: Option<SortOrder>) -> Vec<TreeNode> {
    let icon_size = TableStyle::tengen().icon_size;
    items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let node = TreeNode::new(item.display.clone())
                .icon(item_image(item, icon_size))
                .expandable(item.is_dir);
            match path.split_first() {
                Some((&chosen, rest)) if chosen == index && item.is_dir => {
                    column_nodes(&listed(&item.path, order), rest, order)
                        .into_iter()
                        .fold(node, TreeNode::child)
                }
                _ => node,
            }
        })
        .collect()
}

fn listed(folder: &std::path::Path, order: Option<SortOrder>) -> Vec<Item> {
    let mut items = folder::list(folder, false).unwrap_or_default();
    sort(&mut items, order);
    items
}

fn item_at(items: &[Item], path: &[usize], order: Option<SortOrder>) -> Option<Item> {
    let (&first, rest) = path.split_first()?;
    let item = items.get(first)?.clone();
    if rest.is_empty() {
        return Some(item);
    }
    item_at(&listed(&item.path, order), rest, order)
}

fn preview(item: &Item) -> impl IntoElement {
    let size = if item.is_dir {
        tr!("no-size").to_string()
    } else {
        format::byte_count(item.size)
    };
    VStack::new()
        .width(Size::fill())
        .padding(SPACE_3)
        .spacing(SPACE_1)
        .child(item_image(item, PREVIEW_SIZE))
        .child(Text::new(item.display.clone()).font(HEADLINE))
        .child(
            Text::new(tr!(
                "kind-and-size",
                kind = platform::kind(&item.path, item.is_dir),
                size = size
            ))
            .foreground_style(ShapeStyle::Role(Role::SecondaryLabel)),
        )
        .maybe_child(item.modified.map(|modified| {
            Text::new(tr!("modified-at", date = format::date_modified(modified)))
                .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
        }))
}

fn column_view(
    items: &[Item],
    column_path: State<Vec<usize>>,
    order: Option<SortOrder>,
) -> impl IntoElement {
    let path = column_path.read().clone();
    let items = items.to_vec();
    Browser::new(tr!("contents"), column_nodes(&items, &path, order))
        .style(|style| OutlineViewStyle {
            column_width: BROWSER_COLUMN_WIDTH,
            ..style
        })
        .selection(column_path)
        .preview(move |path| {
            item_at(&items, &path, order).map_or_else(
                || rect().into_element(),
                |item| preview(&item).into_element(),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    fn item(name: &str, is_dir: bool, size: u64, age: u64) -> Item {
        Item {
            name: name.to_owned(),
            display: name.to_owned(),
            path: PathBuf::from(name),
            is_dir,
            size,
            modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000 - age)),
        }
    }

    fn names(items: &[Item]) -> Vec<&str> {
        items.iter().map(|item| item.name.as_str()).collect()
    }

    #[test]
    fn sort_orders_by_date_and_size_and_reverses_when_descending() {
        let mut items = vec![
            item("a", false, 30, 1),
            item("b", true, 0, 3),
            item("c", false, 10, 2),
        ];
        sort(
            &mut items,
            Some(SortOrder {
                column: DATE_MODIFIED,
                ascending: true,
            }),
        );
        assert_eq!(names(&items), ["b", "c", "a"]);
        sort(
            &mut items,
            Some(SortOrder {
                column: SIZE,
                ascending: false,
            }),
        );
        assert_eq!(names(&items), ["a", "c", "b"]);
        let mut folders = vec![
            item("x", true, 0, 1),
            item("y", true, 0, 2),
            item("z", false, 5, 3),
        ];
        sort(
            &mut folders,
            Some(SortOrder {
                column: SIZE,
                ascending: false,
            }),
        );
        assert_eq!(names(&folders), ["z", "x", "y"]);
    }
}
