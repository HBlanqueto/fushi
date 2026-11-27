use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use bk::app::{COPY, PASTE, REDO, SELECT_ALL, UNDO, use_defaults, use_menu_action};
use bk::main_menu::{use_menu_checked, use_menu_enabled, use_menu_label, use_submenu_items};
use bk::menu::MenuItem;
use bk::pasteboard::Pasteboard;
use bk::prelude::*;
use bk::views::feedback::Alert;
use bk::views::navigation::History;
use bk::views::table::SortOrder;
use torin::prelude::Content;

use crate::folder::{self, Item};
use crate::localize::tr;
use crate::menus::*;
use crate::ops::{self, Change, Refusal, Rename, Step};
use crate::places::{Place, PlaceKind};
use crate::platform::trash;
use crate::settings::{NEW_WINDOW_TARGETS, Preferences};
use crate::views::ViewMode;
use crate::{ID, bars, platform, sidebar, toolbar, views};

const RECENT_FOLDERS_KEPT: usize = 10;
const RECENT_FOLDER: &str = "recent-folder:";
const CLEAR_RECENT_FOLDERS: &str = "clear-recent-folders";

fn home() -> PathBuf {
    std::env::var_os("HOME").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

// The desktop entry starts Fushi with `%U`: a folder as a file:// URI or a path.
fn launch_folder() -> Option<PathBuf> {
    let argument = std::env::args().nth(1)?;
    let path = bk::portal::file_path(&argument).unwrap_or_else(|| PathBuf::from(&argument));
    path.is_dir().then_some(path)
}

#[derive(PartialEq)]
pub struct FinderWindow;

impl Component for FinderWindow {
    fn render(&self) -> impl IntoElement {
        let home = use_hook(home);
        let places = use_hook(|| {
            let mut places = platform::places(&home);
            places.push(Place {
                kind: PlaceKind::Home,
                path: home.clone(),
            });
            places.push(Place {
                kind: PlaceKind::Computer,
                path: PathBuf::from("/"),
            });
            places
        });
        let preferences = use_defaults::<Preferences>(ID);
        let start = use_hook(|| {
            launch_folder()
                .or_else(|| {
                    NEW_WINDOW_TARGETS
                        .get(preferences.peek().new_window_target)
                        .and_then(|&kind| sidebar::place_of(&places, kind))
                })
                .unwrap_or_else(|| home.clone())
        });
        let mut history = use_state(|| History::new(start.clone()));
        let place = use_state(|| start.clone());
        let show_hidden = use_state(|| false);
        let mode = use_state(|| ViewMode::Icons);
        let selection = use_state(Vec::<usize>::new);
        let column_path = use_state(Vec::<usize>::new);
        let sort_order = use_state(|| {
            Some(SortOrder {
                column: views::NAME,
                ascending: true,
            })
        });
        let sidebar_shown = use_state(|| true);
        let path_bar_shown = use_state(|| true);
        let status_bar_shown = use_state(|| false);
        let toolbar_shown = use_state(|| true);
        let search = use_state(String::new);
        let icon_size = use_state(|| CollectionViewStyle::tengen().icon_size);
        let revision = use_state(|| 0u64);
        let items = use_memo(move || {
            revision.read();
            let mut items =
                folder::list(history.read().current(), *show_hidden.read()).unwrap_or_default();
            views::sort(&mut items, *sort_order.read());
            let by_name = sort_order
                .read()
                .is_none_or(|order| order.column == views::NAME);
            if preferences.read().folders_on_top && by_name {
                items.sort_by_key(|item| !item.is_dir);
            }
            items
        });
        use_side_effect(move || {
            items.read();
            let mut column_path = column_path;
            column_path.set(Vec::new());
        });
        use_side_effect(move || {
            sort_order.read();
            let mut selection = selection;
            selection.set(Vec::new());
        });
        // The browser chooses by path; an item of the first column is the window's selection, as the other views'.
        use_side_effect(move || {
            let path = column_path.read().clone();
            let mut selection = selection;
            if *mode.peek() == ViewMode::Columns {
                selection.set(if path.len() == 1 { path } else { Vec::new() });
            }
        });
        use_side_effect(move || {
            mode.read();
            let (mut selection, mut column_path) = (selection, column_path);
            selection.set(Vec::new());
            column_path.set(Vec::new());
        });
        let current = history.read().current().clone();
        let recent_folders = use_app_storage("recent_folders", Vec::<PathBuf>::new());
        use_side_effect(move || {
            let (mut place, mut selection, mut recent_folders) = (place, selection, recent_folders);
            let current = history.read().current().clone();
            place.set_if_modified(current.clone());
            selection.set(Vec::new());
            let mut recent = recent_folders.peek().clone();
            recent.retain(|folder| *folder != current);
            recent.insert(0, current);
            recent.truncate(RECENT_FOLDERS_KEPT);
            recent_folders.set_if_modified(recent);
        });
        use_side_effect(move || {
            let chosen = place.read().clone();
            history.write().push(chosen);
        });
        let files = Files {
            history,
            items,
            selection,
            revision,
            undo: use_state(Vec::new),
            redo: use_state(Vec::new),
            reveal: use_state(|| None),
            renaming: use_state(|| None),
            rename_text: use_state(String::new),
            prompt: use_state(|| Prompt::Notice(String::new(), String::new())),
            alert_shown: use_state(|| false),
        };
        // The listing refreshes in its own task, so the items an operation touched are selected once it lands.
        use_side_effect(move || {
            let listed = items.read();
            let (mut reveal, mut selection, mut renaming) =
                (files.reveal, selection, files.renaming);
            if renaming
                .peek()
                .as_ref()
                .is_some_and(|path| !listed.iter().any(|item| item.path == *path))
            {
                renaming.set(None);
            }
            let wanted = reveal.peek().clone();
            if let Some(wanted) = wanted {
                selection.set(
                    listed
                        .iter()
                        .enumerate()
                        .filter(|(_, item)| wanted.contains(&item.path))
                        .map(|(index, _)| index)
                        .collect(),
                );
                reveal.set(None);
            }
        });
        let trash_folder = sidebar::place_of(&places, PlaceKind::Trash);
        let in_trash = trash_folder.as_ref() == Some(history.read().current());

        let menu_places = places.clone();
        let menu_home = home.clone();
        let menu_trash = trash_folder.clone();
        let open_rows = move |rows: Vec<usize>| {
            let chosen: Vec<Item> = rows
                .iter()
                .filter_map(|&index| items.peek().get(index).cloned())
                .collect();
            for item in chosen {
                if item.is_dir {
                    let mut history = history;
                    history.write().push(item.path);
                } else {
                    platform::open(&item.path);
                }
            }
        };
        let handle = std::rc::Rc::new(move |id: &str| {
            let (mut history, mut mode, mut selection) = (history, mode, selection);
            let (mut sidebar_shown, mut path_bar_shown, mut status_bar_shown) =
                (sidebar_shown, path_bar_shown, status_bar_shown);
            let mut toolbar_shown = toolbar_shown;
            let go = move |path: Option<PathBuf>| {
                if let Some(path) = path {
                    let mut history = history;
                    history.write().push(path);
                }
            };
            let place = |kind| sidebar::place_of(&menu_places, kind);
            match id {
                _ if id == AS_ICONS.id => mode.set(ViewMode::Icons),
                _ if id == AS_LIST.id => mode.set(ViewMode::List),
                _ if id == AS_COLUMNS.id => mode.set(ViewMode::Columns),
                _ if views::sort_for(id).is_some() => {
                    let mut sort_order = sort_order;
                    sort_order.set(views::sort_for(id));
                }
                _ if id == TOGGLE_SIDEBAR.id => sidebar_shown.toggle(),
                _ if id == TOGGLE_PATH_BAR.id => path_bar_shown.toggle(),
                _ if id == TOGGLE_STATUS_BAR.id => status_bar_shown.toggle(),
                _ if id == TOGGLE_TOOLBAR.id => toolbar_shown.toggle(),
                _ if id == BACK.id => history.write().back(),
                _ if id == FORWARD.id => history.write().forward(),
                _ if id == ENCLOSING_FOLDER.id => {
                    let parent = history.read().current().parent().map(Path::to_path_buf);
                    go(parent);
                }
                _ if id == RECENTS.id => go(Some(PathBuf::from(sidebar::RECENTS))),
                _ if id == DOCUMENTS.id => go(place(PlaceKind::Documents)),
                _ if id == DESKTOP.id => go(place(PlaceKind::Desktop)),
                _ if id == DOWNLOADS.id => go(place(PlaceKind::Downloads)),
                _ if id == APPLICATIONS.id => go(place(PlaceKind::Applications)),
                _ if id == UTILITIES.id => go(platform::utilities()),
                _ if id == HOME.id => go(Some(menu_home.clone())),
                _ if id == COMPUTER.id => go(Some(PathBuf::from("/"))),
                _ if id == SELECT_ALL.id => selection.set((0..items.read().len()).collect()),
                _ if id == OPEN.id => open_rows(selection.peek().clone()),
                _ if id == CLEAR_RECENT_FOLDERS => {
                    let mut recent_folders = recent_folders;
                    recent_folders.set(Vec::new());
                }
                _ if id.starts_with(RECENT_FOLDER) => {
                    let folder = id[RECENT_FOLDER.len()..]
                        .parse::<usize>()
                        .ok()
                        .and_then(|index| recent_folders.peek().get(index).cloned());
                    go(folder);
                }
                _ if id == NEW_FOLDER.id => files.new_folder(),
                _ if id == NEW_FOLDER_WITH_SELECTION.id => files.new_folder_with_selection(),
                _ if id == RENAME.id => files.start_renaming(),
                _ if id == DUPLICATE.id => files.duplicate(),
                _ if id == MAKE_ALIAS.id => files.make_alias(),
                _ if id == SHOW_ORIGINAL.id => files.show_original(),
                _ if id == COPY.id => {
                    Pasteboard::general().copy(&files.selected());
                    let mut revision = files.revision;
                    *revision.write() += 1;
                }
                _ if id == PASTE.id => files.paste(),
                _ if id == MOVE_TO_TRASH.id && menu_trash.as_ref() == Some(&files.current()) => {
                    files.put_back()
                }
                _ if id == MOVE_TO_TRASH.id => files.move_to_trash(),
                _ if id == EMPTY_TRASH.id => {
                    if let Some(trash) = menu_trash.clone() {
                        if preferences.peek().warn_before_emptying_trash {
                            files.alert(Prompt::EmptyTrash(trash));
                        } else {
                            files.empty_trash(&trash);
                        }
                    }
                }
                _ if id == UNDO.id => files.revert(files.undo, files.redo),
                _ if id == REDO.id => files.revert(files.redo, files.undo),
                _ => {}
            }
        });
        let menu_handle = handle.clone();
        use_menu_action(move |id| menu_handle(id));
        let on_action = Callback::new(move |id: String| handle(&id));
        let has_selection = !selection.read().is_empty();
        use_menu_enabled(BACK.id, history.read().can_go_back());
        use_menu_enabled(FORWARD.id, history.read().can_go_forward());
        use_menu_enabled(ENCLOSING_FOLDER.id, current.parent().is_some());
        use_menu_enabled(OPEN.id, has_selection);
        use_menu_enabled(SELECT_ALL.id, !items.read().is_empty());
        use_menu_enabled(
            APPLICATIONS.id,
            sidebar::place_of(&places, PlaceKind::Applications).is_some(),
        );
        use_menu_enabled(UTILITIES.id, platform::utilities().is_some());
        use_submenu_items(RECENT_FOLDERS, recent_folder_items(&recent_folders.read()));
        use_menu_label(
            QUICK_LOOK.id,
            tr!("quick-look-item", name = platform::display_name(&current)),
        );
        use_menu_label(
            SLIDESHOW.id,
            tr!("slideshow", name = platform::display_name(&current)),
        );
        use_menu_label(
            COPY_PATHNAME.id,
            tr!("copy-pathname", name = platform::display_name(&current)),
        );
        let selected: Vec<Item> = {
            let listed = items.read();
            selection
                .read()
                .iter()
                .filter_map(|&index| listed.get(index).cloned())
                .collect()
        };
        let first_name = selected
            .first()
            .map_or_else(String::new, |item| item.display.clone());
        let rename = files.rename();
        let editing = rename.is_some();
        let writable = has_selection && !in_trash;
        use_menu_enabled(NEW_FOLDER_WITH_SELECTION.id, writable);
        use_menu_label(
            NEW_FOLDER_WITH_SELECTION.id,
            if has_selection {
                tr!(
                    "new-folder-with",
                    count = selected.len(),
                    name = first_name.clone()
                )
            } else {
                tr!("new-folder-with-selection").to_owned()
            },
        );
        // shortcut: Rename stays off and New Folder skips renaming until fushi-views draws `ops::Rename`, since a rename with no editor would block Move to Trash; then enable it for one selected item outside the Trash and call `edit_name` after both New Folders.
        use_menu_enabled(RENAME.id, false);
        use_menu_enabled(DUPLICATE.id, writable);
        use_menu_enabled(MAKE_ALIAS.id, writable);
        use_menu_enabled(
            SHOW_ORIGINAL.id,
            selected.iter().any(|item| item.path.is_symlink()),
        );
        use_menu_enabled(
            MOVE_TO_TRASH.id,
            !editing
                && if in_trash {
                    selected
                        .iter()
                        .any(|item| trash::original(&item.path).is_some())
                } else {
                    has_selection
                },
        );
        use_menu_label(
            MOVE_TO_TRASH.id,
            if in_trash {
                tr!("put-back")
            } else {
                tr!("move-to-trash")
            },
        );
        use_menu_enabled(
            EMPTY_TRASH.id,
            trash_folder.as_deref().is_some_and(trash::has_items),
        );
        use_menu_enabled(COPY.id, has_selection);
        use_menu_label(
            COPY.id,
            if has_selection {
                tr!("copy-items", count = selected.len(), name = first_name)
            } else {
                COPY.title().to_owned()
            },
        );
        // shortcut: the board is read on each render (Copy bumps `revision` to force one), so a copy made in another app shows once the window redraws; upgrade with a menu-will-open hook in BK.
        files.revision.read();
        let pasteable = Pasteboard::general()
            .paste::<Vec<PathBuf>>()
            .map_or(0, |paths| paths.len());
        use_menu_enabled(PASTE.id, pasteable > 0 && !in_trash);
        use_menu_label(
            PASTE.id,
            if pasteable > 0 {
                tr!("paste-items", count = pasteable)
            } else {
                PASTE.title().to_owned()
            },
        );
        for (action, steps, undo) in [(UNDO, files.undo, true), (REDO, files.redo, false)] {
            let steps = steps.read();
            use_menu_enabled(action.id, !steps.is_empty());
            use_menu_label(
                action.id,
                steps
                    .last()
                    .map_or_else(|| action.title().to_owned(), |step| step_title(undo, step)),
            );
        }
        use_menu_checked(AS_ICONS.id, *mode.read() == ViewMode::Icons);
        use_menu_checked(AS_LIST.id, *mode.read() == ViewMode::List);
        use_menu_enabled(AS_COLUMNS.id, true);
        use_menu_checked(AS_COLUMNS.id, *mode.read() == ViewMode::Columns);
        for (action, order) in views::SORT_MENU {
            use_menu_enabled(action.id, true);
            use_menu_checked(
                action.id,
                sort_order
                    .read()
                    .is_some_and(|sorted| sorted.column == order.column),
            );
        }
        use_menu_label(
            TOGGLE_SIDEBAR.id,
            if *sidebar_shown.read() {
                tr!("hide-sidebar")
            } else {
                tr!("show-sidebar")
            },
        );
        use_menu_label(
            TOGGLE_PATH_BAR.id,
            if *path_bar_shown.read() {
                tr!("hide-path-bar")
            } else {
                tr!("show-path-bar")
            },
        );
        use_menu_label(
            TOGGLE_TOOLBAR.id,
            if *toolbar_shown.read() {
                tr!("hide-toolbar")
            } else {
                tr!("show-toolbar")
            },
        );
        use_menu_label(
            TOGGLE_STATUS_BAR.id,
            if *status_bar_shown.read() {
                tr!("hide-status-bar")
            } else {
                tr!("show-status-bar")
            },
        );

        let sidebar = sidebar::sidebar(&places, &preferences.read(), place);

        let content = views::content(
            *mode.read(),
            &items.read(),
            selection,
            open_rows,
            on_action.clone(),
            rename,
            Callback::new(move |index| files.start_renaming_at(index)),
            *icon_size.read(),
            sort_order,
            column_path,
        );

        let detail = VStack::new()
            .expanded()
            .child(toolbar::toolbar(
                sidebar::place_name(&places, &current),
                history,
                *mode.read(),
                has_selection,
                on_action,
                *toolbar_shown.read(),
                search,
            ))
            .content(Content::flex())
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .child(content),
            )
            .maybe_child(
                path_bar_shown
                    .read()
                    .then(|| bars::path_bar(&current, history)),
            )
            .maybe_child(status_bar_shown.read().then(|| {
                bars::status_bar(
                    &current,
                    items.read().len(),
                    (*mode.read() == ViewMode::Icons).then_some(icon_size),
                )
            }));

        rect()
            .width(Size::fill())
            .height(Size::fill())
            .child(
                SplitView::new(sidebar, detail)
                    .sidebar_width(229.0)
                    .sidebar_visible(*sidebar_shown.read() && *toolbar_shown.read()),
            )
            .alert(files.alert_shown, move || files.alert_view())
    }
}

#[derive(Clone, PartialEq)]
enum Prompt {
    EmptyTrash(PathBuf),
    Notice(String, String),
}

fn step_title(undo: bool, step: &Step) -> String {
    let (action, count, name) = (step.action, step.count, step.name.clone());
    if undo {
        tr!("undo-title", action = action, count = count, name = name)
    } else {
        tr!("redo-title", action = action, count = count, name = name)
    }
}

fn copy_stem(stem: &str, n: u32) -> String {
    tr!("copy-name", name = stem, number = n)
}

fn alias_stem(stem: &str, n: u32) -> String {
    tr!("alias-name", name = stem, number = n)
}

fn name_and_kind(path: &Path) -> io::Result<(String, bool)> {
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    Ok((
        name.to_string_lossy().into_owned(),
        fs::symlink_metadata(path)?.is_dir(),
    ))
}

/// The window state that file operations read and change; each operation is one undo step.
#[derive(Clone, Copy)]
struct Files {
    history: State<History<PathBuf>>,
    items: Memo<Vec<Item>>,
    selection: State<Vec<usize>>,
    revision: State<u64>,
    undo: State<Vec<Step>>,
    redo: State<Vec<Step>>,
    reveal: State<Option<Vec<PathBuf>>>,
    renaming: State<Option<PathBuf>>,
    rename_text: State<String>,
    prompt: State<Prompt>,
    alert_shown: State<bool>,
}

impl Files {
    fn current(&self) -> PathBuf {
        self.history.peek().current().clone()
    }

    fn selected(&self) -> Vec<PathBuf> {
        let items = self.items.peek();
        self.selection
            .peek()
            .iter()
            .filter_map(|&index| items.get(index).map(|item| item.path.clone()))
            .collect()
    }

    fn alert(mut self, prompt: Prompt) {
        self.prompt.set(prompt);
        self.alert_shown.set(true);
    }

    fn notice(self, title: impl Into<String>, message: impl Into<String>) {
        self.alert(Prompt::Notice(title.into(), message.into()));
    }

    fn alert_view(self) -> Alert {
        match self.prompt.read().clone() {
            Prompt::EmptyTrash(trash) => {
                Alert::new(tr!("empty-trash-question"), tr!("cannot-undo"))
                    .destructive()
                    .confirm(tr!("empty-trash-button"), move |_| self.empty_trash(&trash))
            }
            // shortcut: BK's Alert always draws Cancel beside OK; upgrade when it gains NSAlert's single-button form.
            Prompt::Notice(title, message) => Alert::new(title, message).confirm(tr!("ok"), |_| {}),
        }
    }

    /// Lists the folder again and selects `paths` once the new listing lands.
    fn refresh(mut self, paths: Vec<PathBuf>) {
        self.reveal.set(Some(paths));
        *self.revision.write() += 1;
    }

    /// Records the changes that happened as one undo step, selects their items, and reports the error that stopped the rest.
    fn finish(mut self, step: Step, error: Option<(String, io::Error)>) {
        self.refresh(
            step.changes
                .iter()
                .map(|change| change.path().to_path_buf())
                .collect(),
        );
        if !step.changes.is_empty() {
            self.undo.write().push(step);
            self.redo.write().clear();
        }
        if let Some((title, error)) = error {
            self.notice(title, error.to_string());
        }
    }

    /// Runs `each` over `paths` until one fails, as one undo step named `action`; `failure` titles the alert for the failed path.
    fn apply(
        self,
        action: &'static str,
        paths: Vec<PathBuf>,
        failure: impl Fn(&Path) -> String,
        each: impl Fn(&Path) -> io::Result<Change>,
    ) {
        let Some(first) = paths.first() else {
            return;
        };
        let mut error = None;
        let changes: Vec<Change> = paths
            .iter()
            .map_while(|path| {
                each(path)
                    .map_err(|failed| error = Some((failure(path), failed)))
                    .ok()
            })
            .collect();
        self.finish(
            Step {
                action,
                name: platform::display_name(first),
                count: changes.len(),
                changes,
            },
            error,
        );
    }

    fn new_folder(self) {
        let made = ops::create_free(
            &self.current(),
            |n| ops::numbered(tr!("untitled-folder"), n),
            |path| fs::create_dir(path),
        );
        match made {
            Ok(folder) => {
                self.finish(
                    Step {
                        action: "new-folder",
                        name: String::new(),
                        count: 1,
                        changes: vec![Change::Created(folder)],
                    },
                    None,
                );
            }
            Err(error) => self.notice(tr!("operation-failed"), error.to_string()),
        }
    }

    fn new_folder_with_selection(self) {
        let selected = self.selected();
        let Some(first) = selected.first() else {
            return;
        };
        let made = ops::create_free(
            &self.current(),
            |n| ops::numbered(tr!("folder-with-items"), n),
            |path| fs::create_dir(path),
        );
        let folder = match made {
            Ok(folder) => folder,
            Err(error) => return self.notice(tr!("operation-failed"), error.to_string()),
        };
        let mut error = None;
        let moved = selected.iter().map_while(|from| {
            let to = folder.join(from.file_name()?);
            ops::move_item(from, &to)
                .map(|()| Change::Moved(from.clone(), to))
                .map_err(|failed| error = Some((tr!("operation-failed").to_owned(), failed)))
                .ok()
        });
        let changes: Vec<Change> = [Change::Created(folder.clone())]
            .into_iter()
            .chain(moved)
            .collect();
        self.finish(
            Step {
                action: "new-folder-with",
                name: platform::display_name(first),
                count: changes.len() - 1,
                changes,
            },
            error,
        );
    }

    fn duplicate(self) {
        self.apply(
            "duplicate",
            self.selected(),
            |_| tr!("duplicate-failed").to_owned(),
            |from| {
                let (name, is_dir) = name_and_kind(from)?;
                let parent = from.parent().ok_or(io::ErrorKind::InvalidInput)?;
                ops::create_free(
                    parent,
                    |n| ops::renamed(&name, is_dir, n, copy_stem),
                    |to| ops::copy_item(from, to),
                )
                .map(Change::Created)
            },
        );
    }

    // Finder's alias is a bookmark file; a freedesktop file manager makes a symlink, which Fushi also makes on macOS.
    fn make_alias(self) {
        self.apply(
            "alias",
            self.selected(),
            |_| tr!("operation-failed").to_owned(),
            |from| {
                let (name, is_dir) = name_and_kind(from)?;
                let parent = from.parent().ok_or(io::ErrorKind::InvalidInput)?;
                ops::create_free(
                    parent,
                    |n| ops::renamed(&name, is_dir, n, alias_stem),
                    |to| symlink(from, to),
                )
                .map(Change::Created)
            },
        );
    }

    fn show_original(mut self) {
        let Some(alias) = self.selected().into_iter().find(|path| path.is_symlink()) else {
            return;
        };
        let Some((original, folder)) = fs::canonicalize(&alias).ok().and_then(|original| {
            let folder = original.parent()?.to_path_buf();
            Some((original, folder))
        }) else {
            return self.notice(
                tr!("original-missing", name = platform::display_name(&alias)),
                "",
            );
        };
        if folder == self.current() {
            let index = self
                .items
                .peek()
                .iter()
                .position(|item| item.path == original);
            self.selection.set(index.into_iter().collect());
        } else {
            self.reveal.set(Some(vec![original]));
            self.history.write().push(folder);
        }
    }

    fn paste(self) {
        let Some(sources) = Pasteboard::general().paste::<Vec<PathBuf>>() else {
            return;
        };
        let folder = self.current();
        if let Some(source) = sources.iter().find(|source| ops::inside(&folder, source)) {
            return self.notice(
                tr!("paste-into-itself", name = platform::display_name(source)),
                "",
            );
        }
        // shortcut: a taken name keeps both items ("name 2") without Finder's Replace / Keep Both / Stop alert; upgrade with that alert.
        self.apply(
            "copy",
            sources,
            |_| tr!("copy-failed").to_owned(),
            |from| {
                let (name, is_dir) = name_and_kind(from)?;
                let here = from.parent() == Some(folder.as_path());
                ops::create_free(
                    &folder,
                    |n| match here {
                        true => ops::renamed(&name, is_dir, n, copy_stem),
                        false => ops::renamed(&name, is_dir, n, ops::numbered),
                    },
                    |to| ops::copy_item(from, to),
                )
                .map(Change::Created)
            },
        );
    }

    fn move_to_trash(self) {
        self.apply(
            "move",
            self.selected(),
            |_| tr!("trash-failed").to_owned(),
            |path| {
                platform::trash(path).map(|trashed| Change::Trashed {
                    original: path.to_path_buf(),
                    trashed,
                })
            },
        );
    }

    fn put_back(self) {
        self.apply(
            "move",
            self.selected(),
            |path| {
                tr!(
                    "put-back-failed",
                    count = 1,
                    name = platform::display_name(path)
                )
            },
            |trashed| {
                let original = trash::original(trashed).ok_or(io::ErrorKind::NotFound)?;
                ops::put_back(trashed, &original).map(|()| Change::Created(original))
            },
        );
    }

    fn empty_trash(mut self, trash: &Path) {
        if let Err(error) = trash::empty(trash) {
            self.notice(tr!("operation-failed"), error.to_string());
        }
        // A step that would put back an erased item could bring back another one trashed under its name.
        self.undo.write().retain(|step| !step.trashes());
        self.redo.write().retain(|step| !step.trashes());
        self.refresh(Vec::new());
    }

    /// Reverts the last step of `from` and keeps its inverse in `to`: Undo and Redo of the Edit menu.
    fn revert(self, mut from: State<Vec<Step>>, mut to: State<Vec<Step>>) {
        let Some(step) = from.write().pop() else {
            return;
        };
        let (inverse, failed) = step.revert();
        self.refresh(
            inverse
                .changes
                .iter()
                .map(|change| change.path().to_path_buf())
                .collect(),
        );
        if !inverse.changes.is_empty() {
            to.write().push(inverse);
        }
        if let Some((left, error)) = failed {
            from.write().push(left);
            self.notice(tr!("operation-failed"), error.to_string());
        }
    }

    fn edit_name(mut self, path: &Path) {
        self.rename_text.set(
            path.file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
        );
        self.renaming.set(Some(path.to_path_buf()));
    }

    fn start_renaming_at(self, index: usize) {
        let path = self.items.peek().get(index).map(|item| item.path.clone());
        if let Some(path) = path {
            self.edit_name(&path);
        }
    }

    fn start_renaming(self) {
        if let [index] = self.selection.peek()[..] {
            self.start_renaming_at(index);
        }
    }

    fn rename(self) -> Option<Rename> {
        let renaming = self.renaming.read();
        let items = self.items.read();
        let index = items
            .iter()
            .position(|item| Some(&item.path) == renaming.as_ref())?;
        Some(Rename {
            index,
            name: self.rename_text,
            stem: ops::stem_len(&items[index].name, items[index].is_dir),
            commit: Callback::new(move |()| self.commit_rename()),
            cancel: Callback::new(move |()| {
                let mut renaming = self.renaming;
                renaming.set(None);
            }),
        })
    }

    fn commit_rename(mut self) {
        let Some(from) = self.renaming.peek().clone() else {
            return;
        };
        self.renaming.set(None);
        let name = self.rename_text.peek().clone();
        let old = from
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        if name.is_empty() || name == old {
            return;
        }
        let unusable = || {
            self.notice(
                tr!("name-unusable", name = name.clone()),
                tr!("name-unusable-hint"),
            )
        };
        match ops::refusal(&name) {
            Some(Refusal::Dot) => return self.notice(tr!("name-begins-with-dot"), ""),
            Some(Refusal::Unusable) => return unusable(),
            None => {}
        }
        let to = from.with_file_name(&name);
        match ops::rename_item(&from, &to) {
            Ok(()) => self.finish(
                Step {
                    action: "rename",
                    name: old,
                    count: 1,
                    changes: vec![Change::Moved(from, to)],
                },
                None,
            ),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                self.notice(tr!("name-taken", name = name.clone()), "")
            }
            Err(error) if error.kind() == io::ErrorKind::InvalidFilename => unusable(),
            Err(error) => self.notice(tr!("rename-failed"), error.to_string()),
        }
    }
}

// Finder lists the recent folders by name, then "Clear Menu" (docs/finder-menus.md, Go ▸ Recent Folders).
fn recent_folder_items(folders: &[PathBuf]) -> Vec<MenuItem> {
    let mut named: Vec<(usize, String)> = folders
        .iter()
        .map(|folder| platform::display_name(folder))
        .enumerate()
        .collect();
    named.sort_by(|a, b| folder::natural_order(&a.1, &b.1));
    named
        .into_iter()
        .map(|(index, name)| MenuItem::action(format!("{RECENT_FOLDER}{index}"), name))
        .chain([
            MenuItem::Separator,
            MenuItem::action(CLEAR_RECENT_FOLDERS, tr!("clear-menu")),
        ])
        .collect()
}
