use std::path::{Path, PathBuf};

use bk::choices::IconPicker;
use bk::popover::Popover;
use bk::prelude::*;
use bk::views::feedback::Alert;
use torin::prelude::{Area, Gaps};

use crate::folder_style::{Adornment, FIGURES};
use crate::localize::tr;
use crate::tags::{self, COLORS, TagColor};
use crate::{icons, platform};

// Finder's popover: 346 × 696 with its content 13 in; the rows' tops are measured (folder-customization.md §1).
const SIZE: (f32, f32) = (346.0, 696.0);
const INSET: f32 = 13.0;
const PREVIEW: f32 = 80.0;
const DOT: f32 = 26.0;
const DOT_PITCH: f32 = 34.0;
const GRID_HEIGHT: f32 = 426.0;
const BUTTON_WIDTH: f32 = 147.0;

/// Customize Folder for `folder` at `anchor`; `color_tags` names the tag of each of `tags::COLORS`.
#[derive(Clone, PartialEq)]
pub struct Request {
    pub folder: PathBuf,
    pub color_tags: Vec<String>,
    pub anchor: Area,
}

/// A request the window opens from its own render: opened from a context menu's callback, the popover would
/// belong to the menu and close with it.
pub fn use_customize_folder() -> State<Option<Request>> {
    let mut request = use_state(|| None::<Request>);
    use_side_effect(move || {
        let Some(Request {
            folder,
            color_tags,
            anchor,
        }) = request.read().clone()
        else {
            return;
        };
        request.set(None);
        Popover::new(SIZE, move || {
            CustomizeFolder {
                folder: folder.clone(),
                color_tags: color_tags.clone(),
            }
            .into_element()
        })
        .show(anchor);
    });
    request
}

#[derive(PartialEq)]
struct CustomizeFolder {
    folder: PathBuf,
    color_tags: Vec<String>,
}

impl Component for CustomizeFolder {
    fn render(&self) -> impl IntoElement {
        icons::use_icon_updates();
        let folder = self.folder.clone();
        let mut folder_tags = use_state({
            let folder = folder.clone();
            move || tags::tags(&folder)
        });
        let recorded = use_state({
            let folder = folder.clone();
            move || platform::folder_adornment(&folder)
        });
        let chosen = use_state(|| figure_index(recorded.peek().as_ref()));
        // A choice that waits for AL15: the folder's own image goes first.
        let mut waiting = use_state(|| None::<Adornment>);
        let alert_shown = use_state(|| false);

        let apply = {
            let folder = folder.clone();
            move |adornment: Option<Adornment>| {
                let mut recorded = recorded;
                if platform::set_folder_adornment(&folder, adornment.as_ref()).is_ok() {
                    recorded.set(adornment);
                    icons::restyle(std::slice::from_ref(&folder));
                }
            }
        };
        use_side_effect({
            let apply = apply.clone();
            let folder = folder.clone();
            move || {
                let figure =
                    (*chosen.read()).map(|index| Adornment::Figure(FIGURES[index].0.to_owned()));
                if figure.is_none() || figure == *recorded.peek() {
                    return;
                }
                match platform::has_custom_icon(&folder) {
                    true => {
                        waiting.set(figure);
                        let mut alert_shown = alert_shown;
                        alert_shown.set(true);
                    }
                    false => apply(figure),
                }
            }
        });

        let applied: Vec<TagColor> = folder_tags
            .read()
            .iter()
            .filter_map(|tag| {
                COLORS
                    .into_iter()
                    .find(|&color| self.color_tags[color as usize] == *tag)
            })
            .collect();
        let dot = |color: TagColor| {
            let name = self.color_tags[color as usize].clone();
            let on = applied.contains(&color);
            let folder = folder.clone();
            tag_dot(color, on).on_press(move |_| {
                if tags::toggle(std::slice::from_ref(&folder), &name).is_ok() {
                    folder_tags.set(tags::tags(&folder));
                    icons::restyle(std::slice::from_ref(&folder));
                }
            })
        };
        let rest: Vec<TagColor> = COLORS
            .into_iter()
            .filter(|color| !applied.contains(color))
            .collect();
        let remove_tags = {
            let folder = folder.clone();
            let colored: Vec<String> = self.color_tags.clone();
            move |_| {
                let kept: Vec<String> = tags::tags(&folder)
                    .into_iter()
                    .filter(|tag| !colored.contains(tag))
                    .collect();
                if tags::set_tags(&folder, &kept).is_ok() {
                    folder_tags.set(kept);
                    icons::restyle(std::slice::from_ref(&folder));
                }
            }
        };
        let dots = rect()
            .width(Size::fill())
            .height(Size::px(DOT))
            .direction(Direction::Horizontal)
            .cross_align(Alignment::Center)
            .padding(Gaps::new(0.0, 0.0, 0.0, 12.0))
            .spacing(DOT_PITCH - DOT)
            .child(
                rect().margin(Gaps::new(0.0, 2.0, 0.0, 0.0)).child(
                    IconButton::new(Symbol::Tag, tr!("remove-all-tags"))
                        .disabled(applied.is_empty())
                        .on_press(remove_tags),
                ),
            )
            .children(applied.iter().map(|&color| dot(color).into_element()))
            .maybe_child((!applied.is_empty()).then(|| {
                rect()
                    .width(Size::px(1.0))
                    .height(Size::px(18.0))
                    .background_style(ShapeStyle::Role(Role::Separator))
            }))
            .children(rest.into_iter().map(|color| dot(color).into_element()));

        let picker = FIGURES.chunk_by(|a, b| a.1 == b.1).fold(
            IconPicker::new(tr!("folder-symbols"), chosen),
            |picker, group| {
                picker.group(
                    group[0].1.title(),
                    group.iter().map(|(name, _)| {
                        let image = match icons::figure(name, 32.0) {
                            Some(svg) => Image::data(svg),
                            None => Image::system(Symbol::Folder),
                        };
                        // shortcut: a screen reader says the theme's icon name; translate the figures' names.
                        (name.to_string(), image)
                    }),
                )
            },
        );
        let clear = {
            let apply = apply.clone();
            move |_| {
                let mut chosen = chosen;
                chosen.set(None);
                apply(None);
            }
        };
        let preview = match icons::icon(&folder, PREVIEW) {
            Some(bytes) => Image::data(bytes),
            None => Image::system(Symbol::Folder),
        }
        .size(PREVIEW);
        let name = folder
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());

        rect()
            .expanded()
            .padding(Gaps::new(INSET + 23.0, INSET, INSET + 8.0, INSET))
            .direction(Direction::Vertical)
            .cross_align(Alignment::Center)
            .child(preview)
            .child(
                rect()
                    .height(Size::px(41.0))
                    .center()
                    .child(Text::new(name)),
            )
            .child(dots)
            .child(
                rect()
                    .margin(Gaps::new(33.0, 0.0, 0.0, 0.0))
                    .width(Size::fill())
                    .height(Size::px(GRID_HEIGHT))
                    .child(ScrollView::new().expanded().child(picker)),
            )
            .child(
                rect()
                    .margin(Gaps::new(9.0, 0.0, 0.0, 0.0))
                    .width(Size::fill())
                    .direction(Direction::Horizontal)
                    .main_align(Alignment::SpaceBetween)
                    .child(
                        Button::new(tr!("clear-folder-symbol"))
                            .width(Size::px(BUTTON_WIDTH))
                            .disabled(recorded.read().is_none())
                            .on_press(clear),
                    )
                    // Linux has no system emoji picker to call (folder-customization.md §6).
                    .child(
                        Button::new(tr!("folder-emojis"))
                            .width(Size::px(BUTTON_WIDTH))
                            .disabled(true),
                    ),
            )
            .alert(alert_shown, move || {
                let (apply, folder) = (apply.clone(), folder.clone());
                Alert::new(tr!("remove-icon-to-customize"), "")
                    .critical()
                    .confirm(tr!("remove-and-customize"), move |_| {
                        if platform::set_custom_icon(&folder, None).is_ok() {
                            apply(waiting.peek().clone());
                        }
                    })
                    .destructive()
                    .cancel(tr!("keep-current-icon"), move |_| {
                        let mut chosen = chosen;
                        chosen.set(figure_index(recorded.peek().as_ref()));
                    })
            })
    }
}

fn figure_index(adornment: Option<&Adornment>) -> Option<usize> {
    match adornment {
        Some(Adornment::Figure(name)) => FIGURES.iter().position(|(figure, _)| figure == name),
        _ => None,
    }
}

// Finder's 26-point tag dot: its color with a 1-point rim, and a check mark once the folder has the tag.
fn tag_dot(color: TagColor, applied: bool) -> Rect {
    let help = match applied {
        true => tr!("remove-tag-from-folder"),
        false => tr!("add-tag-to-folder"),
    };
    rect()
        .width(Size::px(DOT))
        .height(Size::px(DOT))
        .corner_radius(DOT / 2.0)
        .background(bk::prelude::color(color.rgba()))
        .border(
            Border::new()
                .width(1.0)
                .alignment(BorderAlignment::Inner)
                .fill(bk::prelude::color(color.rim())),
        )
        .center()
        .a11y_role(AccessibilityRole::Button)
        .a11y_alt(format!("{} – {help}", color.name()))
        .maybe_child(applied.then(|| {
            Image::system(Symbol::Checkmark)
                .rendering_mode(TemplateRenderingMode::Template)
                .size(14.0)
        }))
}

/// Whether Customize Folder is offered for `path`: one folder, not a package.
pub fn offered(path: &Path) -> bool {
    path.is_dir() && !platform::is_package(path)
}
