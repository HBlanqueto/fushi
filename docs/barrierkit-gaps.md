# BarrierKit gaps

## Goal

This file lists what Finder needs and BarrierKit (BK) lacks, what BK already
gained for Fushi, and the order in which each gap moves into BK.

## Scope

It starts at Fushi's code (`src/`) and BK's working tree, and ends at the BK
name of each gap. The BK glossary rows and chapters of the done items are
written in BK, not here. The Linux services are decided in
[`linux-integration.md`](linux-integration.md); this file only names their BK
side.

## Reader

The engineer who closes a gap in Fushi or in BK.

## Inputs and outputs

- **Inputs:** `src/`, `git -C ../barrierkit diff` read on 2026-11-27,
  [`finder-menus.md`](finder-menus.md), [`finder-window.md`](finder-window.md),
  [`linux-integration.md`](linux-integration.md), and BK's naming rule
  ([How names are chosen](https://github.com/HBlanqueto/barrierkit/blob/main/docs/barrierkit/20-glossary.md#how-names-are-chosen)).
- **Outputs:** the "Done in BK" table, the "Pending" table, and the order of
  work.

## Done in BK

These changes are uncommitted in `../barrierkit` on 2026-11-27. They went
straight into BK under the exception of `AGENTS.md` owner rule 2. Fushi builds
with them only through the local patch (`README.md`, "Local BK patch").
Paths are relative to BK's root.

| Item | SwiftUI / AppKit name | File | Why Finder needs it |
|---|---|---|---|
| The macOS app menu is built from the app's own app-menu items. AppKit's Services, Hide, Hide Others and Show All go before Quit, or last when the app has no Quit | SwiftUI `CommandGroup(after: .appSettings)`, `CommandGroup(replacing: .appTermination)`; AppKit `NSApplication.servicesMenu`, `hide(_:)`, `hideOtherApplications(_:)`, `unhideAllApplications(_:)` | `crates/bk/src/platform/macos/menu.rs` | Finder's app menu has Empty Trash… after Settings… and no Quit ([finder-menus.md §1](finder-menus.md#1-finder-finder)). Fushi adds it in `menus::commands`. |
| `CommandGroupPlacement::Toolbar` | SwiftUI `CommandGroupPlacement.toolbar` | `crates/bk/src/app/commands.rs` | Finder's View menu holds as Icons … Show Preview Options above Enter Full Screen ([finder-menus.md §4](finder-menus.md#4-view-visualización)). |
| `CollectionView::primary_action`, `Table::primary_action`: run on a double click with the selection | SwiftUI `contextMenu(forSelectionType:menu:primaryAction:)`; AppKit `NSTableView.doubleAction` | `crates/bk/src/views/collection.rs`, `crates/bk/src/views/table.rs` | A double click opens a folder in the window or a file in its app; icon items carry `AXOpen` ([finder-window.md, Icon view](finder-window.md#icon-view-grouped-by-kind)). Fushi passes `open_rows`. |
| `MenuButton::menu_indicator(Visibility)`; toolbar metrics for `MenuButton`: `MenuButtonStyle::icon_size`, and height and ink from the toolbar | SwiftUI `menuIndicator(_:)`; AppKit `NSMenuToolbarItem.showsIndicator` | `crates/bk/src/buttons.rs`, `crates/bk/src/styles/menu_button.rs` | The View pop-up and the Group button show a glyph and a chevron in 36 pt capsules ([finder-window.md, Toolbar](finder-window.md#toolbar), items 2 and 3). |
| `CollectionView` names wrap to `COLLECTION.label_lines` (2) lines inside the tile, then end in an ellipsis | SwiftUI `lineLimit(_:)`; AppKit `NSTextField.maximumNumberOfLines` | `crates/ctdesign/tengen/components.json`, `crates/ctdesign/src/lib.rs`, `crates/bk/src/views/collection.rs`, and `--bk-collection-label-lines` in `docs/barrierkit/tengen.css` | A name stays under its icon in Finder's 128 pt column pitch ([finder-window.md, Icon view](finder-window.md#icon-view-grouped-by-kind)). |

## Pending

Each proposed name follows BK's rule: the SwiftUI name first, then the AppKit
name without `NS`, then plain English. "BK" in the notes means the gap is
inside BK's internals or a backend and goes straight into BK. "Fushi first"
means it is written in Fushi and moved later. A Finder fact marked "not
captured" has no reference yet; capture it before you build it
([finder-window.md, What could not be read](finder-window.md#what-could-not-be-read)).

| Gap | What Finder shows | Proposed BK name | Notes |
|---|---|---|---|
| Option-key alternate menu items | An item that replaces the one above it while a modifier is held: Empty Trash (⌥⇧⌘⌫) under Empty Trash…, Show Inspector under Get Info, and more ([finder-menus.md, Conventions](finder-menus.md#conventions)) | `MenuItem::modifier_key_alternate(Modifiers, MenuItem)` (SwiftUI `modifierKeyAlternate(_:_:)`; AppKit `NSMenuItem.isAlternate`) | BK. `MenuItem` has no alternate flag (`crates/bk/src/menu/model.rs`). dbusmenu has no alternate either: the Linux export keeps the primary. BK's own menus can swap the row while the modifier is held. |
| Menu item icons in the macOS menu bar | Symbols on Settings… (gear), Empty Trash… (trash), as Icons … as Gallery, Eject, Full Screen Tile and the window list ([finder-menus.md](finder-menus.md) §1, §2, §4, §6) | Existing `MenuItem::with_icon` and `MenuIcon` (SwiftUI `Label`; AppKit `NSMenuItem.image`) | BK. `platform/macos/menu.rs` ignores the icon; it must set `NSMenuItem.image`. The dbusmenu export in `platform/linux/dbusmenu/` drops icons too. BK's own menus draw them. |
| Tag-dot row | Seven tag color dots above Tags… in File ([finder-menus.md §2](finder-menus.md#2-file-archivo), item 39); probably also in the Action menu ([finder-window.md, Action menu](finder-window.md#action-menu-toolbar-item-6), items 14–15, not verified) | Existing `MenuItem::palette` of `MenuIcon::Swatch` items (SwiftUI `ControlGroup` in a menu; AppKit `NSMenu.palette(images:titles:)`); if that look is not enough, `MenuItem::view` (AppKit `NSMenuItem.view`) | BK. BK's own menus, such as the Action `MenuButton`, draw palettes today. The macOS menu bar drops `MenuItem::Palette` (`platform/macos/menu.rs`, `entries`). Finder draws a custom view, so compare a palette with the screenshot before adding `MenuItem::view`. |
| Symbols for Group and Columns | The Group button's glyph ([finder-window.md, Toolbar](finder-window.md#toolbar), item 3); as Columns' icon ([finder-menus.md §4](finder-menus.md#4-view-visualización)) | `Symbol::SquareGrid3x1BelowLineGrid1x2` (`square.grid.3x1.below.line.grid.1x2`), `Symbol::RectangleSplit3x1` (`rectangle.split.3x1`) | BK (`crates/bk/src/symbol.rs`). BK draws its own paths; Apple artwork is never copied (`AGENTS.md` owner rule 6). |
| Symbols for Gallery and Applications | as Gallery's icon ([finder-menus.md §4](finder-menus.md#4-view-visualización)); the Applications row of the sidebar ([finder-window.md, Sidebar](finder-window.md#sidebar)) | A `Symbol` named after its SF Symbol, once the symbol is identified | BK. Fushi draws `Symbol::SquareGrid` for Applications (`place_symbol` in `src/main.rs`). |
| Toolbar pop-up with the ⌃⌄ indicator | The View pop-up: a grid glyph and an up/down chevron, 47 pt wide ([finder-window.md, Toolbar](finder-window.md#toolbar), item 2) | `PopUpButton::system_image(label, Symbol, selection)` (SwiftUI `Picker` with `.pickerStyle(.menu)` and `.labelStyle(.iconOnly)` in `.toolbar`; AppKit `NSPopUpButton.imagePosition`) | BK (an option on an existing control). Fushi uses `MenuButton` with `menu_indicator(Visibility::Visible)`, which draws `Symbol::ChevronDown` (⌄). `Symbol::ChevronUpDown` exists and `PopUpButton` draws it, but `PopUpButton` has no icon-only label. |
| Image icons in rows | Each list or column row starts with the file's icon (not captured) | `Table::icons` and `TreeNode::icon` take an `Image` (`Image::system` or `Image::data`) (SwiftUI `Label { } icon: { }`; AppKit `NSTableCellView.imageView`) | BK. Today they take only a `Symbol` (`views/table.rs`, `views/tree.rs`), and so do `OutlineView` and `Browser` rows. Fushi's list view shows no icon. |
| Lazily filled `Browser` | Column view: each column lists the folder selected in the column before it (not captured) | `Browser::children(Fn(&[usize]) -> Vec<TreeNode>)` (SwiftUI `OutlineGroup(_:children:)`; AppKit `NSBrowserDelegate.browser(_:child:ofItem:)`) | BK. `Browser::new` takes the whole tree up front (`views/tree.rs`); a disk cannot be read that way. It unblocks as Columns, disabled in `src/menus.rs`. |
| `CollectionView`: centered multi-line names | The name is centered under the icon ([finder-window.md, Icon view](finder-window.md#icon-view-grouped-by-kind)) | No new name (SwiftUI `multilineTextAlignment(.center)`; AppKit `NSTextField.alignment`) | BK. Freya offsets a centered paragraph that has a max width, so the wrapped lines stay left-aligned. |
| `CollectionView`: middle truncation | A long name keeps its start and its end (not captured) | `truncation_mode(TruncationMode::Middle)` (SwiftUI `truncationMode(_:)`; AppKit `NSLineBreakMode.byTruncatingMiddle`) | BK. The tile label ends in `TextOverflow::Ellipsis` (`views/collection.rs`). |
| `CollectionView`: item context menus | A secondary click on an item opens its menu; items carry `AXShowMenu` ([finder-window.md, Icon view](finder-window.md#icon-view-grouped-by-kind)) | `CollectionView::context_menu(Fn(Vec<usize>) -> Vec<MenuItem>)` (SwiftUI `contextMenu(forSelectionType:menu:primaryAction:)`; AppKit `NSView.menu`) | BK. `ViewModifiers::context_menu` serves one view, not an item with the selection. `Table` needs the same. |
| `CollectionView`: rubber-band selection | A drag on empty space selects the tiles it covers (not captured) | No new name: part of `CollectionView::selection` (AppKit `NSCollectionView.isSelectable`) | BK. |
| `CollectionView`: arrow keys and type-select | The arrows move the selection; typing a name selects it (not captured) | No new name: part of `CollectionView::selection` (AppKit `NSTableView.allowsTypeSelect`) | BK. `Table` already reads the arrow keys (`views/table.rs`). |
| `CollectionView`: Return | Return starts renaming the selected item (not captured) | `CollectionView::rename_action` (SwiftUI `renameAction(_:)`) | BK. Rename is not built in Fushi yet (`RENAME` is disabled in `src/menus.rs`). |
| `CollectionView`: drag and drop | Items drag to move or copy, and folders take drops (not captured) | `CollectionView::draggable`, `drop_destination` (SwiftUI `draggable(_:)`, `dropDestination(for:action:)`; AppKit `NSCollectionViewDelegate`) | BK. `drag::DragSource` and `pasteboard::Transferable` for `Vec<PathBuf>` exist; the view does not use them. |
| `CollectionView`: group sections ("Use Groups") | Icon view grouped by Kind: a 32 pt header with a bold label, Show Less, and a hairline ([finder-window.md, Icon view](finder-window.md#icon-view-grouped-by-kind)) | `CollectionView::section(title)` (SwiftUI `Section(_:)` in a `LazyVGrid`; AppKit `NSCollectionView` section headers) | Fushi first: one `CollectionView` per group under a header, then into BK as `List::section` is. `USE_GROUPS` is disabled in `src/menus.rs`. |
| Window tabs | New Tab ⌘T, Show Tab Bar, Show All Tabs, Show Previous Tab, Show Next Tab, Move Tab to New Window, Merge All Windows ([finder-menus.md](finder-menus.md) §2, §4, §6) | `tabbing_mode` on the window options (AppKit `NSWindow.tabbingMode`, `addTabbedWindow(_:ordered:)`) | BK. On macOS, AppKit adds the tab items of the Window menu itself. |
| Cycle Through Windows | Window ▸ Cycle Through Windows, ⌘` ([finder-menus.md §6](finder-menus.md#6-window-ventana)) | `CYCLE_THROUGH_WINDOWS`, an `Action` beside `BRING_ALL_TO_FRONT` (plain English from Finder's title) | BK. |
| Trash | The Trash row of the sidebar, Move to Trash ⌘⌫, Empty Trash… ([finder-window.md, Sidebar](finder-window.md#sidebar); [finder-menus.md](finder-menus.md) §1, §2) | A `trash` module with `trash_item` (Foundation `FileManager.trashItem(at:resultingItemURL:)`) | Fushi first ([linux-integration.md §2](linux-integration.md#2-trash)). |
| MIME detection | Each item's kind: View ▸ Group By ▸ Kind ([finder-menus.md §4](finder-menus.md#4-view-visualización)) and the Kind column of list view (not captured) | `UTType` (SwiftUI and Foundation `UTType`) | Fushi first ([§3](linux-integration.md#3-file-type-and-icons)). On Linux, Kind is only Folder or Document (`src/platform/linux.rs`). |
| Desktop entries, `mimeapps.list` and launch | Open, Open With ▸ ([finder-menus.md §2](finder-menus.md#2-file-archivo)) | `urls_for_applications` and `open_with` (AppKit `NSWorkspace.urlsForApplications(toOpen:)`, `open(_:withApplicationAt:configuration:)`) | Fushi first ([§5](linux-integration.md#5-open-open-with-default-apps)). Linux opens with `xdg-open` today (`src/platform/linux.rs`). |
| FileManager1 client | Other apps' "Show in Finder" | `activate_file_viewer_selecting` (AppKit `NSWorkspace.activateFileViewerSelecting(_:)`) | BK ([§6](linux-integration.md#6-orgfreedesktopfilemanager1)). The server stays in Fushi. |
| File clipboard types | Copy and Paste of files ([finder-menus.md §3](finder-menus.md#3-edit-edición)) | No new name: `Pasteboard::copy` and `paste` of `Vec<PathBuf>` write and read the file types (AppKit `NSPasteboard.PasteboardType.fileURL`) | BK, `platform/linux/pasteboard.rs` ([§7](linux-integration.md#7-file-operations-and-live-updates)). |
| User dirs | Desktop, Documents and Downloads in Favorites ([finder-window.md, Sidebar](finder-window.md#sidebar)) | `ctappearance::xdg::user_dirs` (Foundation `FileManager.url(for:in:appropriateFor:create:)`) | Fushi first; `src/xdg.rs` parses `user-dirs.dirs` and has its test ([§1](linux-integration.md#1-sidebar-favorites-locations-recents-trash)). |
| Recents writer | Recents, the first sidebar row, and Go ▸ Recents ⇧⌘F ([finder-window.md, Sidebar](finder-window.md#sidebar)) | `note_new_recent_document_url` in `document.rs` (AppKit `NSDocumentController.noteNewRecentDocumentURL(_:)`) | Fushi first ([§1](linux-integration.md#1-sidebar-favorites-locations-recents-trash)). |

The other BK pieces of the Linux side are in
[linux-integration.md, Into BarrierKit](linux-integration.md#into-barrierkit).

## Order of work

This is `AGENTS.md` owner rule 2, applied to one row of "Pending".

1. Search BK's glossary and chapters for the concept. It may exist already,
   as `MenuItem::palette` and `Symbol::ChevronUpDown` do.
2. If the notes say "BK", go to step 5.
3. Implement it in Fushi.
4. Clean and optimize it in Fushi.
5. Move it into BK, or write it there, following BK's `AGENTS.md`: glossary
   row, chapter, recipe, `./dev.sh check`. Push BK to `main`.
6. Run `cargo update -p bk` in Fushi and rewrite Fushi's part to call BK. The
   Fushi commit names the BK change.
7. In the same commit, move the row from "Pending" to "Done in BK". Delete a
   "Done in BK" row once BK has pushed it and its glossary row exists.
