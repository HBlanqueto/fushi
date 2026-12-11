use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bk::WindowGlass;
use bk::app::{COPY, OpenWindowAction, Publisher, use_dismiss_window, use_published};
use bk::buttons::MenuButton;
use bk::pasteboard::Pasteboard;
use bk::platform::{Timers, WindowControls};
use bk::prelude::*;
use bk::traffic::WindowButton;
use bk::views::table::Visibility;
use torin::prelude::{Gaps, Position};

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
// The generic layout's icon at (15, 10) in the content, its text 22 pt to the right and centered on it.
const GENERIC_PADDING: Gaps = Gaps::new(10.0, 0.0, 19.0, 15.0);
const GENERIC_GAP: f32 = 22.0;
// Finder's text sits 10 pt above the icon's middle.
const GENERIC_TEXT_RAISE: Gaps = Gaps::new(0.0, 0.0, 20.0, 0.0);
const TEXT_BYTES: u64 = 256 * 1024;
// The close and full-screen buttons' gap, and the content's corner: the window's 20 pt less the inset (quick-look.md).
const BUTTON_GAP: f32 = 6.0;
const CONTENT_RADIUS: f32 = 15.0;
const PICTURE_MIN_WIDTH: f32 = 360.0;
// shortcut: a picture stops at 1024 pt and a thumbnail shows in an 800 pt square, where Finder fits the screen;
// upgrade once BK reports the screen's visible frame.
const PICTURE_MAX: f32 = 1024.0;
const THUMBNAIL: f32 = 800.0;
// The thumbnail spec's xx-large flavor.
const THUMBNAIL_PIXELS: u32 = 1024;
// shortcut: the slideshow's pace was not measured in Finder (quick-look.md leaves full screen unentered).
const SLIDE_EVERY: std::time::Duration = std::time::Duration::from_secs(3);
// Finder's full-screen controls: 72 pt over the screen's foot, gone 1–2 s after the pointer stops (quick-look.md "Full screen").
const HUD_BOTTOM: f32 = 72.0;
const HUD_HIDES_AFTER: std::time::Duration = std::time::Duration::from_millis(1500);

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
    static FULL_SCREEN: Cell<bool> = const { Cell::new(false) };
    static SLIDESHOW: Cell<bool> = const { Cell::new(false) };
    static PLAY: RefCell<Option<Publisher<u64>>> = const { RefCell::new(None) };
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

/// Finder's slideshow (⌥⌘Y): the panel opens on `items` in full screen and plays them from the first.
pub fn slideshow(open_window: &OpenWindowAction, owner: u64, items: Vec<PathBuf>) {
    SLIDESHOW.set(true);
    full_screen(open_window, owner, items);
}

/// Finder's ⌥Space: the panel opens on `items` in full screen.
pub fn full_screen(open_window: &OpenWindowAction, owner: u64, items: Vec<PathBuf>) {
    FULL_SCREEN.set(true);
    PLAY.with(|play| {
        if let Some(publisher) = play.borrow().as_ref() {
            thread_local!(static SERIAL: Cell<u64> = const { Cell::new(0) });
            publisher.send(SERIAL.with(|serial| serial.replace(serial.get() + 1) + 1));
        }
    });
    show(open_window, owner, items);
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
        let play = use_published(0u64, |publisher| {
            PLAY.with(|play| *play.borrow_mut() = Some(publisher));
        });
        use_drop(|| {
            PANEL.with(|panel| *panel.borrow_mut() = None);
            PLAY.with(|play| *play.borrow_mut() = None);
        });
        let dismiss = use_dismiss_window();
        // QuickLook's thumbnails arrive off the UI thread, and a rotated picture restyles its icon.
        let _ = icons::use_icon_updates().read();
        // Holding Option turns Finder's Rotate Left into Rotate Right.
        let mut option_held = use_state(|| false);
        // Finder previews the item selected last first (Apple's Mac User Guide, Quick Look); with several, the
        // arrows and Back/Forward step through them, and the index sheet shows them all.
        let (at, sheet, zoom) = (
            use_state(|| usize::MAX),
            use_state(|| false),
            use_state(|| 1.0f32),
        );
        use_side_effect(move || {
            let _ = items.read();
            let (mut at, mut sheet) = (at, sheet);
            at.set(usize::MAX);
            sheet.set(false);
        });
        let count = items.read().len();
        let index = (*at.read()).min(count.saturating_sub(1));
        use_side_effect(move || {
            let _ = at.read();
            let mut zoom = zoom;
            zoom.set(1.0);
        });
        let playing = use_state(|| false);
        let fullscreen = WindowControls::get();
        use_side_effect(move || {
            let _ = play.read();
            if FULL_SCREEN.replace(false) {
                if SLIDESHOW.replace(false) {
                    let (mut at, mut playing) = (at, playing);
                    at.set(0);
                    playing.set(true);
                }
                if !fullscreen.status.peek().fullscreen {
                    fullscreen.toggle_fullscreen();
                }
            }
        });
        let hud_shown = use_state(|| true);
        let hud_serial = use_hook(|| Rc::new(Cell::new(0u64)));
        // A hide still pending when the panel closes would write `hud_shown` after it is dropped, which panics.
        use_drop({
            let serial = hud_serial.clone();
            move || serial.set(serial.get() + 1)
        });
        let reveal_hud = {
            let (timers, serial) = (Timers::get(), hud_serial.clone());
            move || {
                let mut hud = hud_shown;
                hud.set_if_modified(true);
                let shown = serial.get() + 1;
                serial.set(shown);
                let serial = serial.clone();
                timers.after(HUD_HIDES_AFTER, move || {
                    if serial.get() == shown {
                        let mut hud_shown = hud_shown;
                        hud_shown.set(false);
                    }
                });
            }
        };
        let ticker = use_hook(move || {
            Timers::get().every(SLIDE_EVERY, move || {
                if !*playing.peek() {
                    return;
                }
                let (mut at, mut playing) = (at, playing);
                let count = items.peek().len();
                let next = (*at.peek()).min(count.saturating_sub(1)) + 1;
                match next {
                    next if next < count => at.set(next),
                    _ => playing.set(false),
                }
            })
        });
        use_drop(move || ticker.invalidate());
        let shown = items.read().get(index).cloned();
        let item = shown.as_deref().and_then(folder::item);
        let open_label = use_memo(move || {
            let items = items.read();
            items
                .get((*at.read()).min(items.len().saturating_sub(1)))
                .and_then(|path| open_label(path))
        });
        let go = move |by: isize| {
            let mut at = at;
            let next = index as isize + by;
            if count > 1 && (0..count as isize).contains(&next) {
                at.set(next as usize);
            }
        };
        let (width, preview, titled) = match *sheet.read() {
            true => index_sheet(&items.read(), index, at, sheet),
            false => item.as_ref().map_or((0.0, None, false), |item| {
                let (width, preview, titled) = preview(item, *zoom.read());
                (width, Some(preview), titled)
            }),
        };
        // Finder's 38 pt bar; the generic icon layout shows no title (quick-look.md "Title bar").
        let bar = Titlebar::new()
            .toolbar_style(WindowToolbarStyle::UnifiedCompact)
            .toolbar_background_visibility(Visibility::Hidden)
            .title(
                item.as_ref()
                    .filter(|_| titled)
                    .map_or_else(String::new, |item| item.display.clone()),
            );
        // Finder's panel has no traffic lights: close and full screen are grey circles; the index sheet drops full screen
        // (quick-look.md "Title bar").
        let in_sheet = *sheet.read();
        let bar = bar.toolbar(bar_item(
            ToolbarItemPlacement::Navigation,
            HStack::new()
                .spacing(BUTTON_GAP)
                .child(WindowButton::close())
                .maybe_child((!in_sheet).then(WindowButton::full_screen)),
        ));
        let play = move || {
            match *playing.read() {
                true => IconButton::new(Symbol::Pause, tr!("quick-look-pause")),
                false => IconButton::new(Symbol::Play, tr!("quick-look-play")),
            }
            .on_press(move |_| {
                let (mut at, mut playing) = (at, playing);
                // Play on the last item starts over from the first.
                if !*playing.peek() && index + 1 >= count {
                    at.set(0);
                }
                playing.toggle();
            })
        };
        // Back/Forward and the index sheet join the bar for several items.
        let bar = match count > 1 {
            true => bar
                .toolbar(bar_item(
                    ToolbarItemPlacement::Navigation,
                    ToolGroup::new().children(arrows(index, count, *sheet.read(), go)),
                ))
                .toolbar(bar_item(
                    ToolbarItemPlacement::Navigation,
                    play().disabled(*sheet.read()),
                ))
                .toolbar(bar_item(
                    ToolbarItemPlacement::PrimaryAction,
                    IconButton::new(Symbol::SquareGrid, tr!("quick-look-index-sheet")).on_press(
                        move |_| {
                            let mut sheet = sheet;
                            sheet.toggle();
                        },
                    ),
                )),
            false => bar,
        };
        // In the index sheet Finder's bar keeps only Back/Forward and the sheet's button (quick-look.md).
        let item = item.filter(|_| !in_sheet);
        // Finder's Rotate Left turns the file itself, between the index sheet and Share.
        let rotatable = item
            .as_ref()
            .filter(|item| !item.is_dir && crate::rotate::rotatable(&item.path));
        let bar = match rotatable {
            Some(item) => {
                let (path, clockwise) = (item.path.clone(), *option_held.read());
                let (symbol, label) = match clockwise {
                    true => (Symbol::RotateRight, tr!("rotate-right")),
                    false => (Symbol::RotateLeft, tr!("rotate-left")),
                };
                bar.toolbar(bar_item(
                    ToolbarItemPlacement::PrimaryAction,
                    IconButton::new(symbol, label).on_press(move |_| {
                        if crate::rotate::rotate(&path, clockwise).is_ok() {
                            icons::restyle(std::slice::from_ref(&path));
                        }
                    }),
                ))
            }
            None => bar,
        };
        // Mail starts from an effect: the menu's callback may run outside the window's tasks.
        let sharing = use_state(|| None::<Vec<PathBuf>>);
        use_side_effect(move || {
            if let Some(paths) = sharing.read().clone() {
                spawn(async move { bk::portal::compose_email(paths).await });
            }
        });
        // Finder's Share sits left of the open button, for every item (quick-look.md "Title bar").
        let bar = match &item {
            Some(item) => bar.toolbar(bar_item(
                ToolbarItemPlacement::PrimaryAction,
                share_button(item, sharing),
            )),
            None => bar,
        };
        let bar = match (open_label.read().clone(), &item) {
            (Some(label), Some(item)) => {
                let path = item.path.clone();
                bar.toolbar(bar_item(
                    ToolbarItemPlacement::PrimaryAction,
                    Button::new(label).on_press(move |_| platform::open(&path)),
                ))
            }
            _ => bar,
        };
        // Finder's full screen: black, the item as large as the screen fits it, and a capsule of controls that
        // shows while the pointer moves (quick-look.md "Full screen").
        let controls = WindowControls::get();
        let full = controls.status.read().fullscreen && !in_sheet;
        let full_screen = item.as_ref().filter(|_| full).map(|item| {
            let screen = *Platform::get().current_window().root_size.read();
            let shown = full_screen_preview(item, (screen.width, screen.height));
            let hud = rect()
                .position(Position::new_absolute().left(0.0).bottom(HUD_BOTTOM))
                .width(Size::fill())
                .direction(Direction::Horizontal)
                .main_align(Alignment::Center)
                .child(
                    ToolGroup::new()
                        // The bar is gone, so the capsule steps through and plays several items.
                        .maybe(count > 1, |group| {
                            group
                                .children(arrows(index, count, false, go))
                                .child(play())
                        })
                        .child(share_button(item, sharing))
                        .child(
                            IconButton::new(Symbol::Contract, tr!("quick-look-exit-full-screen"))
                                .on_press(move |_| controls.toggle_fullscreen()),
                        )
                        .child(
                            IconButton::new(Symbol::XMarkCircle, tr!("quick-look-close")).on_press(
                                {
                                    let dismiss = dismiss.clone();
                                    move |_| dismiss.dismiss()
                                },
                            ),
                        ),
                );
            rect()
                .expanded()
                .center()
                .background(Color::BLACK)
                .on_global_pointer_move(move |_| reveal_hud())
                .child(shown)
                .maybe_child(hud_shown.read().then_some(hud))
        });
        // The bar fills the window, so the panel takes its width from the preview.
        // Finder's panel is one material over what lies behind it, solid under Reduce Transparency.
        WindowGlass::new(
            VStack::new()
                .width(match full_screen.is_some() {
                    true => Size::fill(),
                    false => Size::px(width),
                })
                .a11y_focusable(true)
                .a11y_auto_focus(true)
                .on_global_key_down(move |event: Event<KeyboardEventData>| {
                    option_held.set_if_modified(
                        event.modifiers.contains(Modifiers::ALT)
                            || event.key == Key::Named(NamedKey::Alt),
                    )
                })
                .on_global_key_up(move |event: Event<KeyboardEventData>| {
                    option_held.set_if_modified(
                        event.modifiers.contains(Modifiers::ALT)
                            && event.key != Key::Named(NamedKey::Alt),
                    )
                })
                .on_key_down(move |event: Event<KeyboardEventData>| match &event.key {
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) if count > 1 => go(-1),
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) if count > 1 => go(1),
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowUp) => step(-1),
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowDown) => step(1),
                    // ⌘+ and ⌘− zoom a picture, as Finder's (the kit reads Command as Control).
                    Key::Character(typed)
                        if event.modifiers.contains(Modifiers::CONTROL)
                            && (typed == "+" || typed == "=") =>
                    {
                        let mut zoom = zoom;
                        let next = (*zoom.peek() * ZOOM_STEP).min(ZOOM_MAX);
                        zoom.set(next);
                    }
                    Key::Character(typed)
                        if event.modifiers.contains(Modifiers::CONTROL) && typed == "-" =>
                    {
                        let mut zoom = zoom;
                        let next = (*zoom.peek() / ZOOM_STEP).max(1.0);
                        zoom.set(next);
                    }
                    Key::Named(NamedKey::Escape) => dismiss.dismiss(),
                    Key::Character(typed) if typed == " " => dismiss.dismiss(),
                    _ => {}
                })
                .maybe(full_screen.is_none(), |stack| {
                    stack.child(bar).maybe_child(preview)
                })
                .maybe_child(full_screen),
        )
    }
}

// Full screen fits every kind to the screen: a picture or the platform's thumbnail, the text as a page as tall as the
// screen, the generic layout as the panel shows it (quick-look.md "Full screen").
fn full_screen_preview(item: &Item, screen: (f32, f32)) -> Element {
    let file = (!item.is_dir).then_some(&item.path);
    if let Some(picture) = file
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| fitted_picture(bytes, screen))
    {
        return picture;
    }
    if let Some(text) = file.and_then(|path| text(path)) {
        let side = screen.0.min(screen.1);
        let grow = (side / TEXT.1).max(1.0);
        let font = Font { size: 11, ..MONO }.scaled(grow);
        return page(
            ScrollView::new()
                .expanded()
                .child(Text::new(text).font(font).padding(SPACE_1 * grow)),
            side,
            side,
        );
    }
    if let Some(picture) = file
        .and_then(|path| platform::thumbnail(path, THUMBNAIL_PIXELS))
        .and_then(|png| fitted_picture(png, screen))
    {
        return picture;
    }
    page(generic(item), GENERIC.0, GENERIC.1)
}

// A picture scaled to fit the screen, larger than its pixels when it is small.
fn fitted_picture(bytes: Vec<u8>, (width, height): (f32, f32)) -> Option<Element> {
    let (pixels_wide, pixels_high) = bk::symbol::pixel_size(&bytes)?;
    let scale = (width / pixels_wide as f32).min(height / pixels_high as f32);
    Some(
        Image::data(bytes)
            .frame(pixels_wide as f32 * scale, pixels_high as f32 * scale)
            .into_element(),
    )
}

// The panel's content on black: its own background keeps the text readable in Light as in Dark.
fn page(content: impl IntoElement, width: f32, height: f32) -> Element {
    rect()
        .width(Size::px(width))
        .height(Size::px(height))
        .corner_radius(CONTENT_RADIUS)
        .overflow(Overflow::Clip)
        .background_style(ShapeStyle::Role(Role::WindowBackground))
        .child(content)
        .into_element()
}

// Finder's Back and Forward through several items, in the bar and in full screen's capsule.
fn arrows(
    index: usize,
    count: usize,
    disabled: bool,
    go: impl Fn(isize) + Copy + 'static,
) -> [IconButton; 2] {
    [
        IconButton::new(Symbol::ChevronLeft, tr!("quick-look-back"))
            .disabled(disabled || index == 0)
            .on_press(move |_| go(-1)),
        IconButton::new(Symbol::ChevronRight, tr!("quick-look-forward"))
            .disabled(disabled || index + 1 >= count)
            .on_press(move |_| go(1)),
    ]
}

// Finder's Share: Mail through the Email portal and Copy, as the toolbar's (toolbar-buttons.md §4).
fn share_button(item: &Item, sharing: State<Option<Vec<PathBuf>>>) -> MenuButton {
    let paths = vec![item.path.clone()];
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
    }))
}

// Quick Look's bar draws its items without the toolbar's glass (quick-look.md "Title bar").
fn bar_item<V: IntoElement + 'static>(placement: ToolbarItemPlacement, view: V) -> ToolbarItem {
    ToolbarItem::new(placement, view).shared_background_visibility(Visibility::Hidden)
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

// The panel's width, the preview, and whether the bar titles it: Finder's generic icon layout has no title.
fn preview(item: &Item, zoom: f32) -> (f32, Element, bool) {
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
        // Zoom grows the picture inside the panel, which keeps its size, and scrolls it.
        let zoomed = ScrollView::new()
            .expanded()
            .child(Image::data(bytes).frame(width * zoom, height * zoom));
        return titled(framed(zoomed, width.max(PICTURE_MIN_WIDTH), height));
    }
    if let Some(text) = text(&item.path).filter(|_| !item.is_dir) {
        return titled(framed(
            ScrollView::new().expanded().child(
                Text::new(text)
                    .font(Font { size: 11, ..MONO })
                    .padding(SPACE_1),
            ),
            TEXT.0,
            TEXT.1,
        ));
    }
    // A PDF's page, a movie's frame: what the platform's thumbnailer drew, as large as the panel shows it.
    match platform::thumbnail(&item.path, THUMBNAIL_PIXELS).filter(|_| !item.is_dir) {
        Some(png) => titled(framed(
            Image::data(png).size(THUMBNAIL),
            THUMBNAIL,
            THUMBNAIL,
        )),
        None => {
            let (width, element) = framed(generic(item), GENERIC.0, GENERIC.1);
            (width, element, false)
        }
    }
}

fn titled((width, element): (f32, Element)) -> (f32, Element, bool) {
    (width, element, true)
}

// The content under the bar, `width` × `height` points inside Finder's inset and rounded as the window, and the panel's width.
fn framed(content: impl IntoElement, width: f32, height: f32) -> (f32, Element) {
    let element = rect()
        .padding(Gaps::new(0.0, INSET, INSET, INSET))
        .child(
            rect()
                .width(Size::px(width))
                .height(Size::px(height))
                .corner_radius(CONTENT_RADIUS)
                .overflow(Overflow::Clip)
                .center()
                .child(content),
        )
        .into_element();
    (width + 2.0 * INSET, element)
}

const ZOOM_STEP: f32 = 1.25;
const ZOOM_MAX: f32 = 8.0;
// docs/finder-behavior/quick-look.md "Several items": the index sheet's two columns of square previews.
const SHEET_COLUMNS: usize = 2;
const SHEET_CELL: f32 = 390.0;
const SHEET_RING: f32 = 3.0;

/// The index sheet: every item in two columns of square previews; a press shows that item.
fn index_sheet(
    items: &[PathBuf],
    current: usize,
    at: State<usize>,
    sheet: State<bool>,
) -> (f32, Option<Element>, bool) {
    let rows = items.chunks(SHEET_COLUMNS).enumerate().map(|(row, chunk)| {
        HStack::new()
            .spacing(SPACE_2)
            .children(chunk.iter().enumerate().map(|(column, path)| {
                let index = row * SHEET_COLUMNS + column;
                let picture = icons::icon(path, SHEET_CELL - 2.0 * SPACE_3)
                    .map_or_else(|| Image::system(Symbol::Document), Image::data)
                    .size(SHEET_CELL - 2.0 * SPACE_3);
                VStack::new()
                    .width(Size::px(SHEET_CELL))
                    .cross_align(Alignment::Center)
                    .spacing(SPACE_1)
                    .padding(SPACE_1)
                    .corner_radius(SPACE_2)
                    // Finder rings the item it showed last in the focus ring color.
                    .maybe(index == current, |cell| {
                        cell.border(
                            Border::new()
                                .width(SHEET_RING)
                                .fill(bk::prelude::color(bk::theme::resolved().focus_ring)),
                        )
                    })
                    .a11y_role(AccessibilityRole::Button)
                    .a11y_alt(platform::display_name(path))
                    .on_press(move |_| {
                        let (mut at, mut sheet) = (at, sheet);
                        at.set(index);
                        sheet.set(false);
                    })
                    .child(picture)
                    .child(Text::new(platform::display_name(path)).line_limit(1))
                    .into_element()
            }))
            .into_element()
    });
    let width = SHEET_COLUMNS as f32 * SHEET_CELL + SPACE_2;
    let (width, grid) = framed(
        ScrollView::new()
            .expanded()
            .child(VStack::new().spacing(SPACE_2).children(rows)),
        width,
        THUMBNAIL,
    );
    (width, Some(grid), true)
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
    // shortcut: BK's Text draws nothing past an empty line (Linux, 2026-12-11), so each holds a space; drop the map
    // once Text draws empty lines.
    (!text.contains('\0')).then(|| {
        text.split('\n')
            .map(|line| if line.is_empty() { " " } else { line })
            .collect::<Vec<_>>()
            .join("\n")
    })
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
    let kind = (!item.is_dir).then(|| platform::kind(&item.path, false));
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
        .padding(GENERIC_PADDING)
        .spacing(GENERIC_GAP)
        .main_align(Alignment::Start)
        .child(image)
        .child(
            VStack::new()
                .cross_align(Alignment::Start)
                .spacing(SPACE_1)
                .padding(GENERIC_TEXT_RAISE)
                .child(Text::new(item.display.clone()).font(Font {
                    weight: HEADLINE.weight,
                    ..TITLE
                }))
                .maybe_child(kind.map(|kind| {
                    Text::new(kind).foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                }))
                .child(Text::new(details).foreground_style(ShapeStyle::Role(Role::SecondaryLabel)))
                .maybe_child(item.modified.map(|modified| {
                    Text::new(tr!(
                        "quick-look-modified",
                        date = format::date_absolute_seconds(modified)
                    ))
                    .foreground_style(ShapeStyle::Role(Role::SecondaryLabel))
                })),
        )
}
