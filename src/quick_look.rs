use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use bk::app::{COPY, OpenWindowAction, Publisher, use_dismiss_window, use_published};
use bk::buttons::MenuButton;
use bk::pasteboard::Pasteboard;
use bk::prelude::*;
use torin::prelude::Gaps;

use crate::folder::{self, Item};
use crate::localize::tr;
use crate::{format, icons, platform, toolbar};

/// The window group of Finder's Quick Look panel.
pub const ID: &str = "quick-look";

// docs/finder-behavior/quick-look.md: the generic layout's 256 pt icon, the content inset, the text and
// generic panels' content, and how much of a text file the panel reads.
const ICON: f32 = 256.0;
const INSET: f32 = 5.0;
const TEXT: (f32, f32) = (806.0, 806.0);
const GENERIC: (f32, f32) = (584.0, 285.0);
const TEXT_BYTES: u64 = 256 * 1024;
const PICTURE_MIN_WIDTH: f32 = 360.0;
// shortcut: a picture stops at 1024 pt and a thumbnail shows in an 800 pt square, where Finder fits the screen;
// upgrade once BK reports the screen's visible frame.
const PICTURE_MAX: f32 = 1024.0;
const THUMBNAIL: f32 = 800.0;
// The thumbnail spec's xx-large flavor.
const THUMBNAIL_PIXELS: u32 = 1024;

/// The value Fushi's Quick Look window opens with: one panel serves every window, as Finder's.
#[derive(Clone, PartialEq)]
pub struct QuickLook;

// The panel shows the selection of the window that opened it, and sends that window its arrow keys.
thread_local! {
    static SHOWN: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
    static PANEL: RefCell<Option<Publisher<Vec<PathBuf>>>> = const { RefCell::new(None) };
    static OWNER: Cell<Option<u64>> = const { Cell::new(None) };
    static WINDOWS: RefCell<HashMap<u64, Publisher<(u64, isize)>>> = RefCell::new(HashMap::new());
    static NEXT_WINDOW: Cell<u64> = const { Cell::new(0) };
}

/// A browser window's key for the panel, and the steps (serial, ±1) the panel's arrow keys ask for.
pub fn use_steps() -> (u64, State<(u64, isize)>) {
    let key = use_hook(|| {
        let key = NEXT_WINDOW.get();
        NEXT_WINDOW.set(key + 1);
        key
    });
    let steps = use_published((0, 0), move |publisher| {
        WINDOWS.with(|windows| windows.borrow_mut().insert(key, publisher));
    });
    use_drop(move || {
        WINDOWS.with(|windows| windows.borrow_mut().remove(&key));
    });
    (key, steps)
}

pub fn is_open() -> bool {
    PANEL.with(|panel| panel.borrow().is_some())
}

/// Opens the panel on `items` for the window `owner`, or shows them if it is open.
pub fn show(open_window: &OpenWindowAction, owner: u64, items: Vec<PathBuf>) {
    OWNER.set(Some(owner));
    SHOWN.with(|shown| *shown.borrow_mut() = items.clone());
    let sent = PANEL.with(|panel| {
        panel
            .borrow()
            .as_ref()
            .map(|publisher| publisher.send(items))
            .is_some()
    });
    if !sent {
        open_window.open_value(QuickLook);
    }
}

/// Follows the selection of `owner` while the panel is open for it.
pub fn follow(owner: u64, items: Vec<PathBuf>) {
    if is_open() && OWNER.get() == Some(owner) && !items.is_empty() {
        SHOWN.with(|shown| *shown.borrow_mut() = items.clone());
        PANEL.with(|panel| {
            if let Some(publisher) = panel.borrow().as_ref() {
                publisher.send(items);
            }
        });
    }
}

fn step(by: isize) {
    let Some(owner) = OWNER.get() else {
        return;
    };
    WINDOWS.with(|windows| {
        if let Some(publisher) = windows.borrow().get(&owner) {
            thread_local!(static SERIAL: Cell<u64> = const { Cell::new(0) });
            let serial = SERIAL.with(|serial| {
                serial.set(serial.get() + 1);
                serial.get()
            });
            publisher.send((serial, by));
        }
    });
}

#[derive(PartialEq)]
pub struct QuickLookPanel;

impl Component for QuickLookPanel {
    fn render(&self) -> impl IntoElement {
        let shown = SHOWN.with(|shown| shown.borrow().clone());
        let items = use_published(shown, |publisher| {
            PANEL.with(|panel| *panel.borrow_mut() = Some(publisher));
        });
        use_drop(|| PANEL.with(|panel| *panel.borrow_mut() = None));
        let dismiss = use_dismiss_window();
        // QuickLook's thumbnails arrive off the UI thread.
        icons::use_icon_updates();
        // Finder previews the item selected last first (Apple's Mac User Guide, Quick Look).
        let item = items.read().last().and_then(|path| folder::item(path));
        let open_label = use_memo(move || items.read().last().and_then(|path| open_label(path)));
        // Finder's 38 pt bar.
        let bar = Titlebar::new()
            .toolbar_style(WindowToolbarStyle::UnifiedCompact)
            .title(
                item.as_ref()
                    .map_or_else(String::new, |item| item.display.clone()),
            );
        // Mail starts from an effect: the menu's callback may run outside the window's tasks.
        let sharing = use_state(|| None::<Vec<PathBuf>>);
        use_side_effect(move || {
            if let Some(paths) = sharing.read().clone() {
                spawn(async move { bk::portal::compose_email(paths).await });
            }
        });
        // Finder's Share sits left of the open button, for every item (quick-look.md "Title bar").
        let bar = match &item {
            Some(item) => {
                let paths = vec![item.path.clone()];
                bar.toolbar(ToolbarItem::new(
                    ToolbarItemPlacement::PrimaryAction,
                    MenuButton::system_image(
                        tr!("share"),
                        Symbol::SquareAndArrowUp,
                        toolbar::share_items(std::slice::from_ref(item)),
                    )
                    .on_activate(Callback::new(move |id: String| {
                        if id == toolbar::SHARE_MAIL {
                            let mut sharing = sharing;
                            sharing.set(Some(paths.clone()));
                        } else if id == COPY.id {
                            Pasteboard::general().copy(&paths);
                        }
                    })),
                ))
            }
            None => bar,
        };
        let bar = match (open_label.read().clone(), &item) {
            (Some(label), Some(item)) => {
                let path = item.path.clone();
                bar.toolbar(ToolbarItem::new(
                    ToolbarItemPlacement::PrimaryAction,
                    Button::new(label).on_press(move |_| platform::open(&path)),
                ))
            }
            _ => bar,
        };
        let (width, preview) = item.map_or((0.0, None), |item| {
            let (width, preview) = preview(&item);
            (width, Some(preview))
        });
        // The bar fills the window, so the panel takes its width from the preview.
        VStack::new()
            .width(Size::px(width))
            .a11y_focusable(true)
            .a11y_auto_focus(true)
            .on_key_down(move |event: Event<KeyboardEventData>| match &event.key {
                Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => step(-1),
                Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => step(1),
                Key::Named(NamedKey::Escape) => dismiss.dismiss(),
                Key::Character(typed) if typed == " " => dismiss.dismiss(),
                _ => {}
            })
            .child(bar)
            .maybe_child(preview)
    }
}

// Finder's open button: «Abrir con» the default app, «Abrir» an app itself, none for a folder.
fn open_label(path: &Path) -> Option<String> {
    if platform::is_package(path) {
        return Some(tr!(
            "quick-look-open-app",
            app = platform::display_name(path)
        ));
    }
    if path.is_dir() {
        return None;
    }
    platform::open_with_apps(path)
        .into_iter()
        .find(|app| app.is_default)
        .map(|app| tr!("quick-look-open-with", app = app.name))
}

fn preview(item: &Item) -> (f32, Element) {
    let extension = item
        .path
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase());
    let image = matches!(
        extension.as_deref(),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp")
    );
    if !item.is_dir
        && image
        && let Ok(bytes) = fs::read(&item.path)
        && let Some((width, height)) = bk::symbol::pixel_size(&bytes)
    {
        // One pixel a point, as Finder shows a picture, scaled down to fit.
        let scale = (PICTURE_MAX / width.max(height) as f32).min(1.0);
        let (width, height) = (width as f32 * scale, height as f32 * scale);
        return framed(
            Image::data(bytes).frame(width, height),
            width.max(PICTURE_MIN_WIDTH),
            height,
        );
    }
    if let Some(text) = text(&item.path).filter(|_| !item.is_dir) {
        return framed(
            ScrollView::new().expanded().child(
                Text::new(text)
                    .font(Font { size: 11, ..MONO })
                    .padding(SPACE_1),
            ),
            TEXT.0,
            TEXT.1,
        );
    }
    // A PDF's page, a movie's frame: what the platform's thumbnailer drew, as large as the panel shows it.
    match platform::thumbnail(&item.path, THUMBNAIL_PIXELS).filter(|_| !item.is_dir) {
        Some(png) => framed(Image::data(png).size(THUMBNAIL), THUMBNAIL, THUMBNAIL),
        None => framed(generic(item), GENERIC.0, GENERIC.1),
    }
}

// The content under the bar, `width` × `height` points inside Finder's 5 pt inset, and the panel's width.
fn framed(content: impl IntoElement, width: f32, height: f32) -> (f32, Element) {
    let element = rect()
        .padding(Gaps::new(0.0, INSET, INSET, INSET))
        .child(
            rect()
                .width(Size::px(width))
                .height(Size::px(height))
                .center()
                .child(content),
        )
        .into_element();
    (width + 2.0 * INSET, element)
}

/// A file read as UTF-8 text, as far as `TEXT_BYTES`; `None` for anything else.
pub fn text(path: &Path) -> Option<String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .ok()?
        .take(TEXT_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    let text = String::from_utf8(bytes).ok()?;
    (!text.contains('\0')).then_some(text)
}

// docs/finder-behavior/quick-look.md, "Generic icon layout": the icon, then the name and gray lines.
fn generic(item: &Item) -> impl IntoElement {
    let details = if item.is_dir {
        let count = folder::list(&item.path, false).map_or(0, |items| items.len());
        tr!(
            "quick-look-folder",
            size = format::byte_count(item.size),
            count = count
        )
    } else {
        format::byte_count(item.size)
    };
    let image = match icons::icon(&item.path, ICON) {
        Some(png) => Image::data(png),
        None => Image::system(if item.is_dir {
            Symbol::Folder
        } else {
            Symbol::Document
        }),
    }
    .size(ICON);
    HStack::new()
        .expanded()
        .padding(SPACE_3)
        .spacing(SPACE_3)
        .child(image)
        .child(
            VStack::new()
                .cross_align(Alignment::Start)
                .spacing(SPACE_1)
                .child(Text::new(item.display.clone()).font(Font {
                    weight: HEADLINE.weight,
                    ..TITLE
                }))
                .child(Text::new(details).foreground_style(ShapeStyle::Role(Role::SecondaryLabel)))
                .maybe_child((!item.is_dir).then(|| {
                    Text::new(platform::kind(&item.path, false))
                        .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                }))
                .maybe_child(item.modified.map(|modified| {
                    Text::new(tr!(
                        "quick-look-modified",
                        date = format::date_absolute(modified)
                    ))
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                })),
        )
}
