use std::path::PathBuf;
use std::time::Duration;

use bk::app::use_timeline;
use bk::pasteboard::Pasteboard;
use bk::platform::WindowControls;
use bk::prelude::*;
use torin::prelude::{Content, Gaps};

use crate::localize::tr;
use crate::panels;

pub const ID: &str = "clipboard";

/// The value of Finder's clipboard window (Edit ▸ Show Clipboard): one window shows the system clipboard.
#[derive(Clone, PartialEq)]
pub struct Clipboard;

#[derive(PartialEq)]
pub struct ClipboardWindow;

impl Component for ClipboardWindow {
    fn render(&self) -> impl IntoElement {
        panels::use_panel(ID);
        // shortcut: reads the board every second while open, as Finder follows it; watch the board's change count once BK publishes one.
        use_timeline(true, Duration::from_secs(1));
        let controls = WindowControls::get();
        use_hook(move || controls.set_title(tr!("clipboard")));
        let board = Pasteboard::general();
        // A file copy puts the files' names on Finder's board as text, and its window shows them.
        let text = board.paste::<String>().or_else(|| {
            board.paste::<Vec<PathBuf>>().map(|files| {
                files
                    .iter()
                    .filter_map(|file| file.file_name())
                    .map(|name| name.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
        });
        let kind = match text {
            Some(_) => tr!("clipboard-text"),
            None => tr!("clipboard-none"),
        };
        // Finder's window (macOS 27.2, 333 pt under the title bar): the text 5 pt from the edge, then a 20 pt footer.
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .content(Content::flex())
            .child(
                rect().width(Size::fill()).height(Size::flex(1.0)).child(
                    ScrollView::new().expanded().child(
                        Text::new(text.unwrap_or_default())
                            .width(Size::fill())
                            .padding(Gaps::new(2.0, 5.0, 2.0, 5.0)),
                    ),
                ),
            )
            .child(Divider::new())
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::px(20.0))
                    .padding(Gaps::new(3.0, 14.0, 0.0, 14.0))
                    .child(Text::new(tr!("clipboard-contents", kind = kind)).font(SUBHEADLINE)),
            )
    }
}
