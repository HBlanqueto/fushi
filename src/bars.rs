use std::path::{Path, PathBuf};

use bk::path_control::PathControl;
use bk::prelude::*;
use bk::views::navigation::History;

use crate::localize::tr;
use crate::{folder, format, platform};

pub fn path_bar(current: &Path, mut history: State<History<PathBuf>>) -> Element {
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

pub fn status_bar(current: &Path, count: usize) -> Element {
    let space = folder::available_space(current).map_or_else(String::new, format::byte_count);
    rect()
        .width(Size::fill())
        .height(Size::px(28.0))
        .center()
        .child(Text::new(tr!("status", count = count, space = space)).font(FOOTNOTE))
        .into_element()
}
