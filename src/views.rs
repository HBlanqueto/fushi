use bk::prelude::*;
use bk::views::collection::CollectionView;
use bk::views::table::Table;

use crate::folder::Item;
use crate::localize::tr;
use crate::{format, icons, platform};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Icons,
    List,
}

pub fn content(
    mode: ViewMode,
    items: &[Item],
    selection: State<Vec<usize>>,
    open: impl Fn(Vec<usize>) + 'static,
    _rename: Option<crate::ops::Rename>,
    _on_start_rename: Callback<usize, ()>,
) -> Element {
    match mode {
        ViewMode::Icons => icon_view(items, selection, open).into_element(),
        ViewMode::List => list_view(items, selection, open).into_element(),
    }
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
