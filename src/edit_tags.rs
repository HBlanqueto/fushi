use std::path::PathBuf;

use bk::popover::Popover;
use bk::prelude::*;
use bk::token_field::TokenField;
use torin::prelude::{Area, Gaps};

use crate::localize::tr;
use crate::settings::tag_dot;
use crate::tags::{self, TagColor};
use crate::{icons, platform};

// Finder's popover, measured: 252 × 251, title 17 in, field 218 × 27, list 226 × 162 of 19-point rows (toolbar-buttons.md §5).
const SIZE: (f32, f32) = (252.0, 251.0);
const FIELD_WIDTH: f32 = 218.0;
const LIST: (f32, f32) = (226.0, 162.0);
const ROW_HEIGHT: f32 = 19.0;
const DOT: f32 = 14.0;

/// Edit Tags for `paths` at `anchor`: the list starts with `favorites`, and Show All lists `all`.
#[derive(Clone, PartialEq)]
pub struct Request {
    pub paths: Vec<PathBuf>,
    pub favorites: Vec<(String, Option<TagColor>)>,
    pub all: Vec<(String, Option<TagColor>)>,
    pub anchor: Area,
}

/// A request the window opens from its own render, as `customize::use_customize_folder` does.
pub fn use_edit_tags() -> State<Option<Request>> {
    let mut request = use_state(|| None::<Request>);
    use_side_effect(move || {
        let Some(Request {
            paths,
            favorites,
            all,
            anchor,
        }) = request.read().clone()
        else {
            return;
        };
        request.set(None);
        Popover::new(SIZE, move || {
            EditTags {
                paths: paths.clone(),
                favorites: favorites.clone(),
                all: all.clone(),
            }
            .into_element()
        })
        .show(anchor);
    });
    request
}

#[derive(PartialEq)]
struct EditTags {
    paths: Vec<PathBuf>,
    favorites: Vec<(String, Option<TagColor>)>,
    all: Vec<(String, Option<TagColor>)>,
}

impl Component for EditTags {
    fn render(&self) -> impl IntoElement {
        let paths = self.paths.clone();
        let mut tokens = use_state({
            let paths = paths.clone();
            move || tags::common(&paths)
        });
        let mut written = use_state(|| tokens.peek().clone());
        let mut showing_all = use_state(|| false);
        use_side_effect({
            let paths = paths.clone();
            move || {
                let chosen = tokens.read().clone();
                let before = written.peek().clone();
                if chosen == before {
                    return;
                }
                for path in &paths {
                    let own = tags::tags(path);
                    // shortcut: an item that cannot hold tags keeps its own; the field then shows what stuck.
                    let _ = tags::set_tags(path, &tags::merged(&own, &before, &chosen));
                }
                icons::restyle(&paths);
                let stuck = tags::common(&paths);
                written.set(stuck.clone());
                tokens.set_if_modified(stuck);
            }
        });
        let title = match &paths[..] {
            [one] => tr!("assign-tags-to", name = platform::display_name(one)),
            several => tr!("assign-tags-to-items", count = several.len()),
        };
        let shown = match *showing_all.read() {
            true => &self.all,
            false => &self.favorites,
        };
        let row = |dot: Element, name: String| {
            rect()
                .width(Size::fill())
                .height(Size::px(ROW_HEIGHT))
                .direction(Direction::Horizontal)
                .cross_align(Alignment::Center)
                .padding(Gaps::new(0.0, 0.0, 0.0, 15.0))
                .spacing(4.0)
                .child(rect().width(Size::px(18.0)).center().child(dot))
                .child(Text::new(name).line_limit(1))
        };
        let rows = shown.iter().map(|(name, color)| {
            let tag = name.clone();
            row(tag_dot(*color, DOT).size(DOT).into_element(), name.clone())
                .on_press(move |_| {
                    if !tokens.peek().contains(&tag) {
                        tokens.write().push(tag.clone());
                    }
                })
                .into_element()
        });
        let show_all = (!*showing_all.read()).then(|| {
            row(
                Image::system(Symbol::CircleBadge2).size(DOT).into_element(),
                tr!("show-all-tags").to_string(),
            )
            .on_press(move |_| showing_all.set(true))
        });

        rect()
            .expanded()
            .padding(Gaps::new(17.0, 0.0, 0.0, 0.0))
            .direction(Direction::Vertical)
            .cross_align(Alignment::Center)
            .child(Text::new(title).font(FOOTNOTE).line_limit(1))
            .child(
                rect()
                    .margin(Gaps::new(4.0, 0.0, 0.0, 0.0))
                    .child(TokenField::new(tokens, "").width(Size::px(FIELD_WIDTH))),
            )
            .child(
                rect()
                    .margin(Gaps::new(6.0, 0.0, 0.0, 0.0))
                    .width(Size::px(LIST.0))
                    .height(Size::px(LIST.1))
                    .child(
                        ScrollView::new().expanded().child(
                            rect()
                                .width(Size::fill())
                                .padding(Gaps::new(10.0, 0.0, 0.0, 0.0))
                                .children(rows)
                                .maybe_child(show_all),
                        ),
                    ),
            )
    }
}
