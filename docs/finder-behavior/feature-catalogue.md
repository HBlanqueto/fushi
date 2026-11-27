# Finder feature catalogue

## Goal

This file lists Finder's functions, including the hidden ones that only Apple's guides, Finder's own resources or expert pages reveal, one row per feature, so the people building Fushi can build every one. Each row says how the feature is reached, what it does, where that is documented, how it maps to Linux, and how far Fushi has it today.

## Reader and scope

The reader is an engineer who picks Fushi's next feature: views, file operations, window chrome, Linux integration or icons. The scope is Finder on macOS 27: the menu bar and its hidden alternates, shortcuts, modifier clicks and drags, the window chrome, the four views and their options, the item panels, search and Smart Folders, tags, services, archives, servers and disks, file operations with their Undo, `defaults` keys, and the Settings window. Measured look and timing are elsewhere and are linked from the rows: the menus in [finder-menus.md](../finder-menus.md), the window in [finder-window.md](../finder-window.md), and behavior in the other files of this folder ([README.md](README.md)).

## Inputs and outputs

- Inputs: Apple's Mac User Guide (https://support.apple.com/guide/mac-help/) and "Mac keyboard shortcuts" (https://support.apple.com/en-us/102650); Finder's resources (`Base.lproj/*.nib` through `strings -a`, `en.lproj` and `es_419.lproj` `.strings` through `plutil -p`) and the Finder binary's strings; `defaults read com.apple.finder` (key names only); community references for undocumented keys, named in each part; [linux-integration.md](../linux-integration.md) and the freedesktop specs for the Linux column; Fushi's code (`src/`) and BarrierKit's for the status column.
- Output: this file.

## System

macOS 27.2.1 (26B131), es-419. Fushi as of `31b4dfe` unless a part names another commit.

## How it was built

1. The catalogue was split into four parts (A–D below), each read from Apple's pages, Finder's resources, the binary and the code. Each part opens with its own source keys.
2. Each row's status was judged from Fushi's files at the commit its part names (`5d41de3` to `a69203e`). The rows that changed later (Show Inspector, `a673125`; Go to Folder, `5d41de3`) and every item in the top-missing list were re-checked against `31b4dfe`.
3. Nothing scripted Finder and no `defaults` key was written: a key's effect comes from its source and is marked untested. A key name found only in the Finder binary is marked undocumented.
4. Menu commands appear once in part A; parts B–D split some of them into their parts (Get Info's fields, the view options, each file operation) and may repeat the command.

## Row format and status words

`| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |`

- **done**: Fushi has it as Finder does. **partial**: some of it, and the row says what is missing. **missing**: not there. **omit**: Apple-only (AirDrop, iCloud, burn folders, Force Touch), left out by rule 6 of [AGENTS.md](../../AGENTS.md).
- Owner: **views** (views, selection, keyboard, view options, sort and group, Quick Look, rename editor, drag and drop in views), **file-ops** (file operations, Undo, Get Info, Open With, archives), **chrome** (window, toolbar, sidebar, path bar, status bar, tabs, search field, menu bar), **Linux** (freedesktop, D-Bus, GVfs, UDisks2, portals, volumes, servers, recents), **icons** (icon theme, thumbnails, previews).

## Counts

Counted from the tables; rows that two parts share are counted in both.

| Part | Rows | done | partial | missing | omit | other |
|---|---|---|---|---|---|---|
| A. Menus, shortcuts, `defaults`, Settings | 187 | 66 | 20 | 79 | 14 | 8 |
| B. Pointer, drags, window chrome | 91 | 12 | 12 | 64 | 3 | 0 |
| C. Views, view options, panels | 97 | 12 | 25 | 60 | 0 | 0 |
| D. Search, tags, services, archives, servers, file operations | 98 | 15 | 18 | 55 | 8 | 2 |

"Other" rows hold a status that is none of the four, such as "not checked".

## Top missing by user impact

Ranked by how often a Finder user meets the gap. Each names its rows and its owner.

1. **Search finds nothing.** ⌘F opens the toolbar field, but nothing reads the typed text: no results, no scopes («Esta Mac» This Mac / the current folder), no tokens or criteria, no Smart Folders. Linux: LocalSearch/Tracker (GNOME) or Baloo (KDE) over D-Bus, with a recursive walk as the fallback. Owners: chrome (field), Linux (backend), views (results). Rows D1, D2.
2. **No drag and drop anywhere.** Moving, ⌥-drag copy, ⌘-drag move across volumes, ⌘⌥-drag alias, dragging out to other apps, drops on the sidebar, path bar and tabs, and spring-loaded folders. BarrierKit has a drag source and file drops; the views use neither. Owner: views (chrome for the sidebar and path bar). Rows B2.
3. **No file Copy and Paste on Linux.** BarrierKit's Linux pasteboard holds text only; it needs `text/uri-list` and `x-special/gnome-copied-files`. Owner: file-ops, in BarrierKit. Row D7. Done in BarrierKit 1e69e2f7.
4. **No progress window, background copies or conflict alert.** Copy, move, compress and trash run on the UI thread and cannot be stopped; a taken name always becomes "name 2" with no Replace / Keep Both / Stop / Apply to all. Owner: file-ops. Rows D7, D5. Done: the conflict alert since f876c54; the progress window and threads now.
5. **No per-folder view state or View Options (⌘J).** The command is disabled, and every window forgets its view, sort, groups, icon size, text size and columns. Linux: GVfs `metadata::` attributes, as Nautilus and Thunar keep them, or Fushi's own store. Owner: views. Rows C2, A1, A3.
6. **Keyboard in list, column and gallery views.** No → / ← to open and close folders in list view, no ⇧-arrow extension, no type-select; column and gallery views take no keys; ⌘↓ (Open) and ⌥⌘A (Deselect All) do nothing. Owner: views. Rows C1, A1.
7. **Context menus only in icon view.** None in list, column and gallery views, the sidebar, the path bar or the toolbar, and Open With is missing from the item menu. Owners: views, chrome. Rows B1, D7, [context-menus.md](context-menus.md).
8. **No window tabs.** ⌘T, ⇧⌘T, ⌃⇥, Merge All Windows, ⌘-double-click and "Open folders in tabs instead of new windows". Owner: chrome. Rows B4, A1, A4.
9. **No tags.** No storage, no color dots in the File and item menus, no Edit Tags popover, no Tags section in the sidebar or Settings, no tag search. Linux: the `user.xdg.tags` extended attribute. Owners: file-ops, chrome. Rows D3, A4.
10. **Disks and servers.** File ▸ Eject (⌘E) is missing, a busy disk fails silently and the sidebar reads volumes once; no Connect to Server (⌘K) or Network (⇧⌘K). Linux: UDisks2 and GVfs/GIO mounts. Owner: Linux. Rows D6, A1.
11. **The sidebar cannot be edited.** No Add to Sidebar (⌃⌘T, ⌘-drag), no Remove from Sidebar, no reordering. Linux: `~/.config/gtk-3.0/bookmarks`. Owner: chrome. Rows B5, A1.
12. **Get Info is read-only.** No name and extension field, comments, tags, Open with with Change All…, or permissions behind the lock; no Preview or More Info sections. Owner: file-ops. Row C4.
13. **No Preview pane or Quick Actions, and a bare Quick Look.** ⇧⌘P, the pane's metadata and Quick Actions are missing; Quick Look has no title-bar controls (Open with, Share, full screen, index sheet) and no PDF, audio or video preview. Owners: views, icons. Row C4.
14. **No batch Rename… window** (Replace Text, Add Text, Format with index, counter or date). Owner: file-ops. Row D7.
15. **Title bar and toolbar customization.** No ⌘-click path menu on the title, no draggable folder icon in the title bar, no Customize Toolbar sheet or ⌘-drag of toolbar items. Owner: chrome. Rows B1, B3.

Quick fixes found on the way: three items are enabled in `src/menus.rs` but nothing in `src/window.rs` handles them, so they do nothing: «Copiar “…” como ruta de acceso» (Copy as Pathname, ⌥⌘C), «Cerrar todo» (Close All, ⌥⌘W) and the ⌥⌘↑ alternate of «Carpeta contenedora» (Enclosing Folder) (part A).

## Part A. Menu bar commands, keyboard shortcuts, `defaults` keys and the Settings window

Fushi status is as of `a69203e` (plus an uncommitted diff that only adds menu icons in `src/menus.rs`). Shortcuts use the US layout of `MenuBar.nib`; `docs/finder-menus.md` lists the Spanish-ISO glyphs this Mac shows (⌘[ → ⌘Ñ and so on), titles, kinds and geometry. This file does not repeat that detail.

Short source names:

- **KB** = Apple, "Mac keyboard shortcuts", https://support.apple.com/en-us/102650, section "Finder and system shortcuts" (KB-F) or "Cut, copy, paste and other common shortcuts" (KB-C) or "Sleep, log out and shut down" (KB-S).
- **Nib** = `Finder.app/Contents/Resources/Base.lproj/MenuBar.nib`, as decoded in `docs/finder-menus.md` (§ = its menu section).
- **Settings page** = Apple, "Change Finder settings on Mac", https://support.apple.com/guide/mac-help/mchlp2803/mac.
- **bin** = `strings -a Finder.app/Contents/MacOS/Finder` on macOS 27.2 (the key name is in the binary; behaviour not tested). **cache** = the name is in the dyld shared cache (`/System/Volumes/Preboot/Cryptexes/OS/System/Library/dyld/`), so AppKit or DesktopServices still reference it.
- **mths** = mathiasbynens/dotfiles `.macos` (https://mths.be/macos). **mdc** = https://macos-defaults.com (tested there up to Sonoma).
- **LI §n** = `docs/linux-integration.md` section n.
- Status words: **done**, **partial**, **missing**, **omit** (Apple-only, left out by AGENTS.md rule 6).

### A1. Menu bar commands and shortcuts

#### Finder menu (Finder), `docs/finder-menus.md` §1

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Acerca del Finder» (About Finder) | Finder ▸ About Finder | Opens the About window with the version. | Nib §1 | Same in Fushi (BK `ABOUT`, AppInfo group). | **done**: BK standard group, not replaced in `menus.rs`. | chrome |
| «Configuración…» (Settings…) | Finder ▸ Settings… ⌘, | Opens Finder Settings (General, Tags, Sidebar, Advanced). | KB-C; Nib §1 | BK `Settings` scene; values in app storage. | **partial**: 3 of 4 tabs, few controls (see A4); `settings.rs`. | chrome |
| «Vaciar basurero…» (Empty Trash…) | Finder ▸ Empty Trash… ⇧⌘⌫ | Asks (unless the warning is off), then deletes the Trash. | KB-F; Nib §1 | Trash spec 1.0 (`platform/trash.rs`). | **done**: `window.rs` EMPTY_TRASH arm reads `warn_before_emptying_trash`. | file-ops |
| «Vaciar basurero» (Empty Trash, no alert) | Hold ⌥ in Finder menu; ⌥⇧⌘⌫ | Empties without the alert. | KB-F; Nib §1 (`cmdEmptyTrashSilently:`) | Trash spec. | **done**: EMPTY_TRASH_NOW. | file-ops |
| «Servicios» (Services) | Finder ▸ Services ▸ | Runs system services on the selection. | Nib §1 | No system-wide menu; KDE service menus are the cheapest path (LI §13). | **missing** (left out of v1 by LI §13). | Linux |
| «Ocultar Finder» / «Ocultar otros» / «Mostrar todo» (Hide, Hide Others, Show All) | ⌘H, ⌥⌘H, menu | Hides the app or the others. | KB-C; Nib §1 | Wayland has no app hiding: **Apple-only, omit** on Linux. | **done** on macOS (BK `platform/macos/menu.rs`); omit on Linux. | chrome |
| «Salir de Finder» (Quit Finder) | ⌘Q, only with `QuitMenuItem` (A3) | Quits Finder; desktop icons go away. | Nib §1 (hidden at runtime); mths | Fushi has no desktop, so Quit costs nothing; Nautilus has Quit (Ctrl+Q). | **done** as Finder's default: AppTermination group emptied in `menus.rs`. | chrome |

#### File menu (Archivo), §2

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Nueva ventana del Finder» (New Finder Window) | ⌘N | Opens a window on the "New Finder windows show" place. | KB-F; Nib §2 | Same in Fushi. | **done**: BK NEW_WINDOW; opens the New Window place (22f94cd). | chrome |
| «Nueva carpeta» (New Folder) | ⇧⌘N; context menu | Creates "untitled folder" and starts renaming it. | KB-F, KB-C; Nib §2 | `mkdir`; same in Fushi. | **done**: `files.new_folder`. | file-ops |
| «Nueva carpeta con la selección» (New Folder with Selection) | ⌃⌘N | Moves the selection into a new folder. | KB-C; Nib §2 | Same in Fushi. | **done**. | file-ops |
| «Nueva carpeta inteligente» (New Smart Folder) | File menu; KB says ⌥⌘N | Opens a search window whose query can be saved as a smart folder. | KB-F (⌥⌘N); Nib §2 shows no key, and its hidden ⌥⌘N item is "New Finder Window" (`cmdNewFinderWindowWithOption:`) | Saved query over the LI §9 search (walk, then LocalSearch/TinySPARQL); no spec for saved searches. | **missing**: item disabled, no arm. | Linux |
| «Nueva pestaña» (New Tab) | ⌘T | Opens a tab on the New Window place. | KB-C, KB-F; Nib §2 | Same in Fushi (needs tabs in BK). | **missing**: NEW_TAB disabled, no arm. | chrome |
| «Abrir» (Open) | ⌘O; ⌘↓; double-click | Opens the selection (folders in place). | KB-C; Nib §2 | `platform::open` (xdg default app, LI §5). | **done**. | file-ops |
| «Abrir en una pestaña nueva» / «…ventana nueva» (Open in New Tab / Window) | Hold ⌃: ⌃⌘O | Opens folders in a new tab (or window when the tabs setting is off). | Nib §2 (FV7/FV17) | Same in Fushi. | **missing**: alternate present, disabled, no arm. | chrome |
| «Abrir y cerrar ventana» (Open and Close Window) | Hold ⌥: ⌥⌘O | Opens the folder in a new window and closes this one. | Nib §2 (FV15/16/18) | Same in Fushi. | **done** (22f94cd). | chrome |
| «Abrir con» (Open With) ▸ | File menu; context menu | Lists apps for the selection, default first. | Nib §2 | mimeapps.list + `.desktop` (LI §5). | **done** (c29f47a); Other…/App Store left out. | file-ops |
| «Abrir siempre con» (Always Open With) ▸ | Hold ⌥ on Open With | Opens and makes the app the default for that file. | Nib §2 | Write `[Default Applications]` in `$XDG_CONFIG_HOME/mimeapps.list` (per type; Linux has no per-file default, LI §10). | **missing**: not in `menus.rs`. | file-ops |
| «Cerrar ventana» (Close Window) | ⌘W | Closes the front window. | KB-C; Nib §2 | Same in Fushi. | **done**: BK CLOSE_WINDOW. | chrome |
| «Cerrar todo» (Close All) | Hold ⌥: ⌥⌘W | Closes every Finder window. | KB-C; Nib §2 (`closeAll:`) | Same in Fushi. | **done**: closes every browser window. | chrome |
| «Obtener información» (Get Info) | ⌘I; context menu | Opens one Info window per item. | KB-F; Nib §2 | `std::fs::Metadata`, statx (LI §10). | **done** (`info.rs`); sections partial, see `docs/finder-behavior/get-info.md`. | file-ops |
| «Mostrar inspector» (Show Inspector) | Hold ⌥: ⌥⌘I | One Info window that follows the selection. | Nib §2 | Same in Fushi. | **done** (a673125). | file-ops |
| «Obtener resumen de información» (Get Summary Info) | Hold ⌃: ⌃⌘I | One Info window that totals the selection. | Nib §2 | Same in Fushi. | **done** (e688c23). | file-ops |
| «Renombrar» (Rename) | File ▸ Rename; Return; click the name | Starts the inline name editor. | Nib §2 | Same in Fushi. | **done** (7d8b515). | views |
| «Comprimir» (Compress) | File menu; context menu | Makes "Archive.zip" or "name.zip". | Nib §2 | ZIP in `zip.rs`. | **done** (34e7a51). | file-ops |
| «Comprimir … con contraseña…» (Compress with Password) | Hold ⌥ on Compress | Asks a password and makes an encrypted ZIP. | Nib §2 ("Compress with password"); `CompressionPasswordSheet.nib` | ZIP AES/ZipCrypto in `zip.rs`. | **missing**: not in `menus.rs`. | file-ops |
| «Duplicar» (Duplicate) | ⌘D | Makes "name copy". | KB-F; Nib §2 | Same in Fushi. | **done**. | file-ops |
| «Duplicar exactamente» (Duplicate Exactly) | Hold ⌥⇧: ⌥⇧⌘D | Duplicates keeping owner, permissions and dates. | Nib §2 | `chown` needs root; same limit as Paste Exactly. | **missing**: disabled, no arm. | file-ops |
| «Crear alias» (Make Alias) | ⌃⌘A; ⌥⌘-drag | Makes "name alias". | KB-F; Nib §2 | Symlink. | **done**. | file-ops |
| «Vista rápida» (Quick Look) | ⌘Y; Space | Opens the Quick Look panel on the selection. | KB-F, KB-C; Nib §2 | Same in Fushi; thumbnails per LI §4. | **done** (274109c, `quick_look.rs`). | views |
| «Presentación de diapositivas» (Slideshow) | Hold ⌥: ⌥⌘Y | Full-screen Quick Look slideshow. | KB-F; Nib §2 | Same in Fushi. | **missing**: label set, disabled, no arm. | views |
| «Compartir…» (Share…) | File menu; toolbar | Share sheet. | Nib §2 | Email portal `ComposeEmail` + Copy (LI §12). | **missing**: no menu item; toolbar button disabled. | Linux |
| «Administrar archivo compartido…» (Manage Shared File…) | File menu | iCloud sharing. | Nib §2 | **Apple-only, omit**. | **omit**. | — |
| «Mostrar original» (Show Original) | ⌘R | Selects an alias's target in its folder. | KB-F; Nib §2 | Symlink target. | **done**. | file-ops |
| «Agregar a la barra lateral» (Add to Sidebar) | ⌃⌘T; drag to sidebar | Adds the item to the sidebar Favorites. | KB-F; Nib §2 | Append the URI to `$XDG_CONFIG_HOME/gtk-3.0/bookmarks` (LI §1). | **missing**: disabled, no arm. | chrome |
| «Agregar al Dock» (Add to Dock) | Hold ⇧: ⌃⇧⌘T | Pins the item in the Dock. | KB-F; Nib §2 | Malaysia's dock; no freedesktop spec. | **missing**: not in `menus.rs`. | Linux |
| «Transferir al basurero» (Move to Trash) | ⌘⌫; drag to Trash | Moves the selection to the Trash. | KB-F; Nib §2 | Trash spec 1.0. | **done**. | file-ops |
| «Sacar del basurero» (Put Back) | Same item while in the Trash; ⌘⌫ | Returns trashed items to their folder. | `LocalizableMerged.strings` N153.1 | `.trashinfo` Path= (Trash spec). | **done** on Linux (`window.rs` label + `put_back`); macOS body has no origin (file-ops notes). | file-ops |
| «Eliminar permanentemente…» (Delete Immediately…) | Hold ⌥: ⌥⌘⌫ | Asks, then deletes without the Trash. | Nib §2 | `remove_file`/`remove_dir_all`. | **done** (22f94cd). | file-ops |
| «Expulsar» (Eject) | ⌘E; sidebar ⏏ | Unmounts and ejects the selected volume. | KB-F; Nib §2 | UDisks2 `Filesystem.Unmount` + `Drive.PowerOff`/`Eject` (LI §13). | **partial**: sidebar ⏏ works (`platform::eject`); File ▸ Eject disabled, no arm. | Linux |
| «Expulsar» (Eject One / Eject All) | Hold ⌃: ⌃⌘E (this partition only); hold ⌥: ⌥⌘E (all) | Ejects one volume of a disk, or every ejectable volume. | Nib §2 (N58.2) | UDisks2: unmount one filesystem without PowerOff / loop over drives. | **missing**: alternates present, no arms. | Linux |
| Tags row and «Etiquetas…» (Tags…) | File menu dots; context menu | Toggles a color tag; Tags… opens the tag editor. | Nib §2 (`cmdSetLabel:`, `cmdEditTags:`) | `user.xdg.tags` xattr; colors in Fushi config (LI §8). | **partial**: storage in `tags.rs` and the File menu dot row (96355d5; macOS's menu bar drops palettes); Tags… and the item menu's dots missing. | file-ops |
| «Imprimir» (Print) | ⌘P | Prints the selected documents through their apps. | KB-C; Nib §2 | Print portal (`org.freedesktop.portal.Print`) needs rendered pages; no file-manager convention (Nautilus has none). | **missing**: disabled. | file-ops |
| «Mostrar contenido del paquete» (Show Package Contents) | Context menu of a bundle (hidden in File) | Opens a package as a folder. | Nib §2 (hidden) | Same in Fushi (`platform::is_package`). | **done** (e688c23). | file-ops |
| «Personalizar carpeta…» (Customize Folder…) | File menu (macOS 26+, hidden here) | Popover to put a symbol or emoji on a folder icon. | Nib §2 (`cmdCustomizeFolderPopover:`) | GIO metadata `metadata::custom-icon` (gvfsd-metadata), as Nautilus. | **missing**. | icons |
| New Burn Folder, Burn Disc, Create/Copy iCloud Link | File menu (hidden here) | Disc burning; iCloud links. | Nib §2 | **Apple-only, omit** (LI §12–13). | **omit**. | — |

#### Edit menu (Edición), §3

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Deshacer» / «Rehacer» (Undo / Redo) | ⌘Z / ⇧⌘Z | Undoes the last file operation; title names it. | KB-C; Nib §3 | Same in Fushi (`ops.rs` Step). | **done**. | file-ops |
| «Cortar» (Cut) | ⌘X | Cuts text only; files cannot be cut in Finder. | KB-C; Nib §3 | Same in Fushi. | **done** (disabled for files, as Finder). | file-ops |
| «Copiar» (Copy) | ⌘C | Copies the selected items. | KB-C; Nib §3 | `text/uri-list` + `x-special/gnome-copied-files` (file-ops notes, BK Linux clipboard pending). | **done**; on Linux through BarrierKit 1e69e2f7. | file-ops |
| «Copiar … como ruta de acceso» (Copy as Pathname) | Hold ⌥: ⌥⌘C | Puts the POSIX path(s) on the clipboard as text. | Nib §3 (N48_V1..); `FXCopyAsPathnameQuoted` (bin) | Text on the clipboard. | **done**: one path per line; with nothing selected, the folder's. | file-ops |
| «Copiar como enlace» (Copy as Link) | Hold ⌃⌥: ⌃⌥⌘C | Copies the item as a link (new in macOS 26/27). | Nib §3 (N48.1) | `file://` URI as text and `text/uri-list`; exact Finder flavor not verified. | **missing**: disabled, no arm. | file-ops |
| «Pegar» (Paste) | ⌘V | Copies the clipboard items here. | KB-C; Nib §3 | Same in Fushi. | **done**. | file-ops |
| «Transferir elemento aquí» (Move Item Here) | Hold ⌥: ⌥⌘V | Moves the clipboard items here. | KB-F; Nib §3 | Same in Fushi. | **done**. | file-ops |
| «Pegar exactamente» (Paste Exactly) | Hold ⌥⇧: ⌥⇧⌘V | Pastes keeping owners (asks for an admin). | Nib §3 | polkit/pkexec for `chown`. | **partial**: pastes as Paste (`shortcut:` in `window.rs`). | file-ops |
| «Seleccionar todo» (Select All) | ⌘A | Selects every item. | KB-C; Nib §3 | Same in Fushi. | **done**. | views |
| «No seleccionar nada» (Deselect All) | Hold ⌥: ⌥⌘A | Clears the selection. | Nib §3 | Same in Fushi. | **missing**: disabled, no arm. | views |
| «Mostrar portapapeles» (Show Clipboard) | Edit menu | Window showing the clipboard content and type. | Nib §3 | BK `Pasteboard` read. | **missing**. | chrome |
| «Buscar» (Search) | ⌘F | Opens the search field and searches (scope from Settings). | KB-F; Nib §3 | LI §9 (walk, then LocalSearch). | **partial**: the field opens (7e6ee9a); typing lists no results. | chrome |
| «Buscar por nombre…» (Search by Name…) | Hold ⌃⇧: ⌃⇧⌘F | Search window with a Name criterion. | Nib §3 | LI §9 walk. | **missing**. | chrome |
| Set Focus to Search Field | ⌥⌘F (hidden) | Puts the cursor in the search field. | Nib §3 (hidden) | Same in Fushi. | **missing**. | chrome |
| Rotate Left / Rotate Right | ⌥⌘R / ⌘L (hidden; gallery, Quick Look) | Rotates the selected images. | Nib §3 (hidden) | Rewrite the image or EXIF Orientation. | **missing**. | views |
| Writing Tools, AutoFill, Start Dictation, Emoji & Symbols | Edit menu; 🌐E, ⌃⌘Space | AppKit text services. | Nib §3; KB-C | Input method (IBus emoji, GTK Ctrl+. picker): **Apple-only, omit**. | **omit** (AppKit adds them on macOS). | — |

#### View menu (Visualización), §4

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Como íconos» (as Icons) | ⌘1; toolbar | Icon view. | KB-F; Nib §4 | Same in Fushi. | **done**. | views |
| «Como lista» (as List) | ⌘2 | List view. | KB-F | Same in Fushi. | **done**. | views |
| «Como columnas» (as Columns) | ⌘3 | Column view. | KB-F | Same in Fushi. | **done**. | views |
| «Como galería» (as Gallery) | ⌘4 | Gallery view. | KB-F | Same in Fushi. | **done**. | views |
| «Usar grupos» (Use Groups) | ⌃⌘0; toolbar Group | Groups items (by the Group By choice). | Nib §4 | Same in Fushi. | **done** (by Kind only). | views |
| «Agrupar por» (Group By) ▸ | ⌃⌘1–⌃⌘7 (Name, Kind, Last Opened, Added, Modified, Size, Tags; None, Application, Created without keys) | Picks the grouping. | Nib §4 | Same in Fushi. | **missing**: no Group By submenu; only Kind via toolbar. | views |
| «Ordenar por» / «Ordenar grupos por» (Sort By / Sort Groups By) ▸ | ⌃⌥⌘1–⌃⌥⌘7; hold ⌥ on Group By | Sorts items (within groups). | Nib §4 | Same in Fushi. | **done** as a plain "Sort By" submenu; Finder's ⌥-alternate layout not copied. | views |
| «Alinear» / «Alinear selección» (Clean Up / Clean Up Selection) | View menu; hold ⌥ | Snaps free icons to the grid. | Nib §4 | Same in Fushi. | **partial**: present, always disabled (Fushi's grid is always arranged). | views |
| «Alinear por» (Clean Up By) ▸ | ⌥⌘1, ⌥⌘2, ⌥⌘5, ⌥⌘6, ⌥⌘7 (⌥⌘3, ⌥⌘4 hidden) | Arranges free icons once by a key. | Nib §4 | Same in Fushi. | **partial**: present, disabled (4bef197). | views |
| «Mostrar barra de pestañas» (Show Tab Bar) | ⇧⌘T | Shows the tab bar. | KB-F; Nib §4 | Same in Fushi. | **missing**. | chrome |
| «Mostrar todas las pestañas» (Show All Tabs) | ⇧⌘\ | Tab overview. | Nib §4 | Same in Fushi. | **missing**. | chrome |
| «Ocultar/Mostrar barra lateral» (Hide/Show Sidebar) | ⌃⌘S (menu); ⌥⌘S (KB, hidden nib item) | Toggles the sidebar. | KB-F (⌥⌘S); Nib §4 | Same in Fushi. | **partial**: ⌃⌘S done; ⌥⌘S missing. | chrome |
| «Mostrar vista previa» (Show Preview) | ⇧⌘P | Toggles the preview pane. | KB-F; Nib §4 | Same in Fushi. | **missing**: disabled. | views |
| «Ocultar barra de herramientas» (Hide Toolbar) | ⌥⌘T | Toggles the toolbar (and sidebar). | KB-F; Nib §4 | Same in Fushi. | **done**. | chrome |
| «Ocultar barra de ruta» (Hide Path Bar) | ⌥⌘P | Toggles the path bar. | KB-F; Nib §4 | Same in Fushi. | **done**. | chrome |
| «Mostrar barra de estado» (Show Status Bar) | ⌘/ | Toggles the status bar. | KB-F; Nib §4 | Same in Fushi. | **done**. | chrome |
| «Personalizar barra de herramientas…» (Customize Toolbar…) | View menu; toolbar context menu | Toolbar customization sheet. | Nib §4 | Same in Fushi. | **missing**. | chrome |
| «Mostrar opciones de visualización» (Show View Options) | ⌘J | Per-folder view options panel. | KB-F; Nib §4 | Same in Fushi; per-folder state in Fushi storage or GIO metadata. | **missing** (views notes: planned). | views |
| «Mostrar opciones de vista previa» (Show Preview Options) | View menu | Chooses the preview pane's metadata fields. | Nib §4 | Same in Fushi. | **missing**. | views |
| «Ver en pantalla completa» (Enter Full Screen) | ⌃⌘F (nib), 🌐F (shown) | Full screen. | KB-C; Nib §4 | xdg-toplevel `set_fullscreen`; F11 by GNOME/KDE convention. | **done**: BK TOGGLE_FULL_SCREEN (🌐F on macOS, F11 on Linux). | chrome |
| Increase / Decrease Icon Size | ⌘+ / ⌘- (hidden) | Steps the icon size. | Nib §4 (hidden) | Same in Fushi. | **missing** (only the status-bar slider). | views |
| Customize Touch Bar… | View menu | Touch Bar. | Nib §4 | **Apple-only, omit**. | **omit**. | — |

#### Go menu (Ir), §5

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Atrás» / «Adelante» (Back / Forward) | ⌘[ / ⌘]; toolbar; swipe | Window history. | KB-F; Nib §5 | Same in Fushi. | **done**. | chrome |
| «Carpeta contenedora» (Enclosing Folder) | ⌘↑ | Opens the parent and selects the folder. | KB-F; Nib §5 | Same in Fushi. | **done**. | chrome |
| «Carpeta contenedora» (⌥ alternate) | Hold ⌥: ⌥⌘↑ | Same action (`cmdOpenParent:`); likely opens the parent and closes this window (not verified). | Nib §5 | Same in Fushi. | **done**: opens the parent in a new window and closes this one. | chrome |
| «Carpeta contenedora en una ventana nueva» (… in New Window) | Hold ⌃: ⌃⌘↑ | Opens the parent in a new window. | KB-F; Nib §5 | Same in Fushi. | **done** (22f94cd). | chrome |
| «Seleccionar disco de arranque» (Select Startup Disk) | Hold ⇧: ⇧⌘↑ | Selects the startup disk on the desktop. | Nib §5 | Needs a desktop (Malaysia or a Fushi desktop window). | **missing**. | icons |
| «Abrir selección» (Open Selection) | ⌘↓, ⌥⌘↓ (hidden) | Opens the selection (⌥: and closes the window). | KB-F; Nib §5 | Same in Fushi. | **missing**: BK `CollectionView` treats ⌘↓ as ↓. | views |
| «Recientes» (Recents) | ⇧⌘F | Opens Recents. | KB-F; Nib §5 | `recently-used.xbel` (LI §1). | **done**. | chrome |
| «Documentos» (Documents) | ⇧⌘O | Opens Documents. | KB-F | XDG user dirs. | **done**. | chrome |
| «Escritorio» (Desktop) | ⇧⌘D | Opens Desktop. | KB-F | XDG user dirs. | **done**. | chrome |
| «Descargas» (Downloads) | ⌥⌘L | Opens Downloads. | KB-F | XDG user dirs. | **done**. | chrome |
| «Inicio» (Home) | ⇧⌘H | Opens home. | KB-F | `$HOME`. | **done**. | chrome |
| «Biblioteca» (Library) | Hold ⌥ in Go menu | Opens ~/Library. | Nib §5; Apple mchlp1236 | No equivalent; nearest is `$XDG_DATA_HOME`/`$XDG_CONFIG_HOME`; decide or omit. | **missing**. | chrome |
| «Computadora» (Computer) | ⇧⌘C | Computer view with volumes. | KB-F | Mounted volumes (LI §1). | **done** (opens `/`). | chrome |
| «AirDrop» | ⇧⌘R | AirDrop window. | KB-F | **Apple-only, omit** (LI §12). | **omit**. | — |
| «Red» (Network) | ⇧⌘K | Network browser. | KB-F | GVfs `network:///` (Fushi omits it, LI §1, §11). | **missing** (disabled). | Linux |
| «iCloud Drive» / «Compartido» / Cloud Storage | ⇧⌘I / ⇧⌘S / ⌥⇧⌘I | iCloud and File Provider places. | KB-F; Nib §5 | **Apple-only, omit** (GNOME Online Accounts mounts appear as GVfs volumes anyway). | **omit**. | — |
| «Aplicaciones» (Applications) | ⇧⌘A | Opens Applications. | KB-F | Fushi's Applications place (`.desktop` dirs). | **done**. | chrome |
| «Utilidades» (Utilities) | ⇧⌘U | Opens Utilities. | KB-F | `platform::utilities()`. | **done**. | chrome |
| «Carpetas recientes» (Recent Folders) ▸ + «Vaciar menú» | Go menu | Last opened folders; Clear Menu. | Nib §5; `FXRecentFolders` (bin) | Fushi storage `recent_folders`. | **done**. | chrome |
| «Ir a la carpeta…» (Go to Folder…) | ⇧⌘G; also typing `/` or `~` in a window (not verified on 27) | Sheet with a path field: Tab completes, ↑/↓ pick suggestions and recent paths, `~` expands, fuzzy match, a file opens selected. | KB-F; Apple mchlp1236; `GotoWindow.nib`; `GoToField`, `GoToFieldHistory` (bin) | Same in Fushi. | **done** (5d41de3); fuzzy matching not verified. | chrome |
| «Conectarse al servidor…» (Connect to Server…) | ⌘K | Dialog: server URL, Favorite Servers (+/−), Browse, Clear Recent Servers. | KB-F; `ConnectToWindow.strings`; `FXConnectToLastURL` (bin) | v2: `gio mount <uri>` with GVfs (LI §11). | **missing**: disabled. | Linux |

#### Window menu (Ventana), §6, and Help (Ayuda), §7

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Minimizar» / «Maximizar» (Minimize / Zoom) | ⌘M / menu | Minimize or zoom the window. | KB-C; §6 | xdg-toplevel `set_minimized` / `set_maximized`. | **done**: BK WindowSize group. | chrome |
| «Minimizar todo» / «Maximizar todo» (Minimize All / Zoom All) | Hold ⌥: ⌥⌘M | All windows. | KB-C; §6 (AppKit) | Loop over Fushi's windows. | **partial**: AppKit adds them on macOS; nothing on Linux. | chrome |
| Fill, Center, Move & Resize ▸, Full Screen Tile ▸ | ⌃🌐F, ⌃🌐C, ⌃🌐 arrows | System window tiling. | §6 (AppKit) | Compositor (Malaysia): **Apple-only, omit** in Fushi. | **omit**. | — |
| «Traer todo al frente» / «Traer a primer plano» (Bring All to Front / Arrange in Front) | Menu; hold ⌥ | Raises all Finder windows. | §6 | xdg-activation per window. | **partial**: Bring All to Front (BK); Arrange in Front only on macOS. | chrome |
| «Recorrer ventanas» (Cycle Through Windows) | ⌘` | Next window of the app. | KB-C; §6 | Compositor's switch-group key (GNOME Super+`). | **partial**: AppKit on macOS; Linux left to the compositor (not verified). | chrome |
| Remove Window from Set | Menu | Stage Manager. | §6 | **Apple-only, omit**. | **omit**. | — |
| Show Previous / Next Tab | ⌃⇧⇥ / ⌃⇥ (also ⌘⇧[ ⌘⇧], not verified on 27) | Switches tabs. | §6 (AppKit) | Same in Fushi. | **missing** (no tabs). | chrome |
| Move Tab to New Window / Merge All Windows | Menu | Tab management. | §6 (AppKit) | Same in Fushi. | **missing**. | chrome |
| «Mostrar ventana de progreso» (Show Progress Window) | Menu | Shows running copies. | §6 | Same in Fushi. | **done**: `progress.rs`; opens by itself after 1 s. | file-ops |
| Window list | Window menu | One checkable row per window. | §6 | Same in Fushi. | **done**: BK WindowList. | chrome |
| Help search field / «Consejos para tu Mac» (Tips) | Help menu | AppKit help search; Tips app. | §7 | **Apple-only, omit**. | **omit**. | — |
| «Manual de uso de la Mac» (Mac User Guide) | ⌘? | Opens the user guide. | §7 | OpenURI portal to Fushi's docs (or a `help:` URI for yelp). | **missing**: BK HELP item disabled. | chrome |

### A2. Modifier gestures and system shortcuts that reach Finder

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Show hidden files | ⇧⌘. | Toggles dot files in every window (writes `AppleShowAllFiles`). | Community (mdc `appleshowallfiles`); KB does not list it | GTK `show-hidden` (`org.gtk.gtk4.Settings.FileChooser`); `.hidden` lists as Nautilus/Dolphin. | **partial** (274109c): per window, not saved, `.hidden` not read. | views |
| Quick Look | Space | Toggles Quick Look. | KB-C | Same in Fushi. | **done**. | views |
| Option double-click | ⌥ + double-click | Opens the folder in a new window and closes the old one. | KB-F | Same in Fushi. | **missing**. | views |
| Command double-click | ⌘ + double-click | Opens the folder in a new tab or window. | KB-F | Same in Fushi. | **missing**. | views |
| Drag modifiers | ⌥-drag copy; ⌘-drag to another volume moves; ⌥⌘-drag makes an alias | Changes what a drop does. | KB-F | XDND/Wayland DnD actions (copy/move/ask). | **missing** (no drag and drop yet, views notes). | views |
| Option-click a disclosure triangle | ⌥-click | Opens all nested folders (list view). | KB-F | Same in Fushi. | **done** (274109c). | views |
| → / ← in list view | Right/Left arrow | Opens/closes the selected folder. | KB-F | Same in Fushi. | **missing** (views notes: still left). | views |
| Command-click the window title | ⌘-click title | Menu of the enclosing folders. | KB-F | Same in Fushi. | **missing**. | chrome |
| Multiple selection | ⌘-click, ⇧-click | Adds or extends the selection. | KB-F | Same in Fushi. | **done** (BK `CollectionView`). | views |
| Spotlight search in Finder | ⌥⌘Space | Opens a Finder window "Searching This Mac". | KB-C | Shell keybinding launching a Fushi search window; LI §9. | **missing**. | Linux |
| Spotlight, Log Out, Force Quit, app switcher | ⌘Space, ⇧⌘Q / ⌥⇧⌘Q, ⌥⌘Esc, ⌘⇥ | System actions, not Finder's. | KB-C, KB-S | Malaysia shell and logind; not Fushi. | **omit** (not Fushi's). | — |

### A3. Hidden and expert `defaults` keys

Trigger column: domain `com.apple.finder` unless noted; most need `killall Finder`. "27" = what this Mac's macOS 27.2 shows.

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Show hidden files | `AppleShowAllFiles -bool true` | Shows dot and hidden files everywhere; ⇧⌘. flips it live. 27: bin. | mths; mdc | GTK `show-hidden`; `.hidden` files. | **partial** (see A2). | views |
| Full path in title | `_FXShowPosixPathInTitle -bool true` | Window title shows the full POSIX path. 27: bin. | mths | Fushi setting in `settings.rs`. | **missing**. | chrome |
| Quit menu item | `QuitMenuItem -bool true` | Adds Finder ▸ Quit Finder (⌘Q); quitting hides desktop icons. 27: bin. | mths; mdc | None needed. | **done** as default off (no Quit item); key not offered. | chrome |
| Extension change warning | `FXEnableExtensionChangeWarning -bool false` | Turns off the "change the extension?" alert on rename. 27: bin; Settings ▸ Advanced. | mths; mdc; Settings page | Fushi setting; alert in the rename flow. | **missing**. | file-ops |
| Folders on top | `_FXSortFoldersFirst -bool true` | Folders first when sorting by name. 27: bin; Settings ▸ Advanced. | mths; mdc; Settings page | GTK/Nautilus `sort-directories-first` (GSettings). | **done**: `folders_on_top` (`window.rs:139`). | views |
| Folders on top on the desktop | `_FXSortFoldersFirstOnDesktop -bool true` | Same on the desktop. 27: bin; nib action `sortFoldersFirstOnDesktop:`. | mdc desktop; Settings page | Desktop owner (Malaysia or Fushi desktop). | **missing** (no desktop). | icons |
| Default search scope | `FXDefaultSearchScope -string SCev\|SCcf\|SCsp` | This Mac / current folder / previous scope. 27: bin (`FXLastSearchScope` holds the last one). | mths; mdc; Settings page | Fushi setting; LI §9. | **missing**. | chrome |
| Default view style | `FXPreferredViewStyle -string icnv\|Nlsv\|clmv\|glyv` | View for folders with no saved view. 27: bin (icnv, Nlsv, clmv as strings; glyv not found as a string). | mths; mdc | Nautilus `default-folder-viewer` (GSettings) as precedent; Fushi setting. | **missing**: every window starts in Icons (`window.rs:102`), no per-folder memory. | views |
| Default Group By | `FXPreferredGroupBy -string Kind\|None\|…` | Group By of new windows. 27: bin, set on this Mac. | bin (undocumented) | Fushi setting. | **missing**: `grouped` starts false. | views |
| Default sort within groups | `FXArrangeGroupViewBy -string Name\|…` | Sort key used with groups. 27: bin, set on this Mac. | bin (undocumented) | Fushi setting. | **missing**: sort is per window, not saved. | views |
| Column auto sizing | `_FXEnableColumnAutoSizing -bool true` | Column view widens columns to fit names. 27: bin, set on this Mac. | mdc | Same in Fushi. | **missing**: columns are 245 pt. | views |
| Bars for new windows | `ShowPathbar`, `ShowStatusBar`, `ShowSidebar`, `ShowToolbar`, `ShowTabView`, `ShowPreviewPane` (bool) | Finder writes them when you toggle a bar; new windows copy them. 27: bin. | mths, mdc (`ShowPathbar`, `ShowStatusBar`); others bin (undocumented) | Fushi app storage. | **partial**: bars toggle per window but start fixed (`window.rs:114–117`), not saved. | chrome |
| New window target | `NewWindowTarget -string PfHm\|PfDe\|PfDo\|PfCm\|PfVo\|PfID\|PfLo` + `NewWindowTargetPath -string file:///…/` | Folder of ⌘N; `PfLo` uses the path. 27: bin. | mths (`PfDe`, `PfLo`); other codes community, not verified | Fushi setting. | **partial**: 5 choices (`settings.rs` NEW_WINDOW_TARGETS); no Recents, startup disk or Other…. | chrome |
| Hard disks on desktop | `ShowHardDrivesOnDesktop -bool true` | Internal disks on the desktop. 27: bin. | mths; mdc; Settings page | GNOME DING `show-volumes` as precedent; desktop owner. | **missing** (no desktop). | icons |
| External disks on desktop | `ShowExternalHardDrivesOnDesktop -bool true` | External disks on the desktop. 27: bin. | mths; mdc | UDisks2 volumes on the desktop. | **missing**. | icons |
| Removable media on desktop | `ShowRemovableMediaOnDesktop -bool true` | CDs, DVDs and iOS devices on the desktop. 27: bin. | mths; mdc | UDisks2 removable media. | **missing**. | icons |
| Servers on desktop | `ShowMountedServersOnDesktop -bool true` | Mounted servers on the desktop. 27: bin. | mths; mdc | GVfs FUSE mounts (LI §11). | **missing**. | icons |
| No desktop | `CreateDesktop -bool false` | Finder stops drawing desktop icons. 27: bin. | mdc desktop | Whether Fushi draws a desktop (layer-shell) is Malaysia's call. | **missing** (no desktop at all). | icons |
| Trash after 30 days | `FXRemoveOldTrashItems -bool true` | Deletes Trash items 30 days old. 27: bin; Settings ▸ Advanced. | mdc; Settings page | GNOME `org.gnome.desktop.privacy remove-old-trash-files` + `old-files-age`, by `.trashinfo` DeletionDate. | **missing**. | file-ops |
| Empty Trash warning | `WarnOnEmptyTrash -bool false` | No alert on Empty Trash. 27: bin. | mths; Settings page | Fushi setting. | **done**: `warn_before_emptying_trash`. | file-ops |
| Get Info panes | `FXInfoPanesExpanded -dict General -bool true OpenWith -bool true Privileges -bool true` | Which Get Info sections start open. 27: bin, set on this Mac. Other section names not verified. | mths | Fushi app storage. | **missing**: sections fixed in `info.rs`. | file-ops |
| No animations | `DisableAllAnimations -bool true` | Turns off window and Get Info animations. 27: bin. | mths | `org.gnome.desktop.interface enable-animations` / `gtk-enable-animations`; BK should honor it. | **missing**. | chrome |
| Slow animations | `FXEnableSlowAnimation -bool true` | Slow-motion Finder animations (debug). 27: bin. | bin (undocumented) | BK debug flag. | **missing**. | chrome |
| Show all extensions | `NSGlobalDomain AppleShowAllExtensions -bool true` | Shows extensions even for "Hide extension" files. 27: bin + cache; Settings ▸ Advanced. | mths; mdc; Settings page | Linux has no hide-extension flag (LI §10), so names always show extensions. | **missing** (no checkbox; on Linux there is nothing to hide). | file-ops |
| Resize animation speed | `NSGlobalDomain NSWindowResizeTime -float 0.001` | Speed of Cocoa sheet/resize animations. 27: cache (AppKit), not in Finder. | mths | BK animation durations. | **missing** (BK; low value). | chrome |
| Sidebar size | `NSGlobalDomain NSTableViewDefaultSizeMode -int 1\|2\|3` | Small/medium/large sidebar rows and icons (System Settings ▸ Appearance). 27: cache. | mths; mdc | Fushi setting (no GTK equivalent). | **missing**: sidebar fixed. | chrome |
| No .DS_Store on network | `com.apple.desktopservices DSDontWriteNetworkStores -bool true` | Stops reading/writing `.DS_Store` on SMB shares. 27: cache. | Apple https://support.apple.com/en-us/102064 (HT208209); mths | Fushi never writes into folders; view state lives in Fushi storage. | **done** by design. | views |
| No .DS_Store on USB | `com.apple.desktopservices DSDontWriteUSBStores -bool true` | Same on USB volumes. 27: name absent from the shared cache, likely no effect (not verified). | mths | As above. | **done** by design. | views |
| Quick Look text selection | `QLEnableTextSelection -bool true` | Made text selectable in Quick Look. 27: absent from Finder and the shared cache, gone; text selection appears standard now (not verified). | Community (old mths versions) | Same in Fushi. | not verified in `quick_look.rs`. | views |
| Open folders in tabs | `FinderSpawnTab -bool true` | ⌘-double-click opens tabs instead of windows. 27: bin; Settings ▸ General. | mdc; Settings page | Fushi setting. | **missing** (no tabs). | chrome |
| Recent Tags in sidebar | `ShowRecentTags -bool true` | Sidebar Tags section shows recent tags. 27: bin. | bin (undocumented); `SD18` | Fushi setting; tags LI §8. | **missing**. | chrome |
| Favorite tags | `FavoriteTagNames` (array) | The 7 tags of the File and context menus. 27: set on this Mac. | `defaults read` (undocumented) | Fushi config with tag colors (LI §8). | **missing**. | file-ops |
| Tag tint on folders | `AppleDisableTagBasedIconTinting` (bool, inverted) | Off-switch for Settings ▸ Tags ▸ Tint folders. 27: bin. | bin (undocumented); nib `TintFoldersBasedOnTags` | Fushi setting; icon tint. | **missing**. | icons |
| Copy as Pathname quoted | `FXCopyAsPathnameQuoted -bool true` | Probably quotes paths that ⌥⌘C copies (not verified). 27: bin. | bin (undocumented) | Fushi setting. | **missing**. | file-ops |
| Open many items warning | `WarnOpeningItemsLimit -int N` | Probably the count above which Finder asks before opening (not verified). 27: bin. | bin (undocumented) | Fushi setting. | **missing**. | file-ops |
| Finder sounds | `FinderSounds -bool` | Trash and copy sounds (not verified). 27: bin. | bin (undocumented) | freedesktop sound theme (`trash-empty`) via the system's player. | **missing**. | Linux |
| Last server URL | `FXConnectToLastURL` | Prefills Connect to Server. 27: bin. | bin (undocumented) | Fushi storage. | **missing** (no Connect to Server). | Linux |
| Title bar folder icon | `com.apple.universalaccess showWindowTitlebarIcons -bool true`; `NSGlobalDomain NSToolbarTitleViewRolloverDelay -float 0` | Always show the folder proxy icon; hover delay before it appears. 27: rollover key in cache; universalaccess key not checked. | mdc | Same in Fushi. | **missing**. | chrome |

Also in the Finder binary, undocumented and not checked: `ShowEphemeralPathBar*`, `_FXDesktopFoldersPile`, `ShowCustomIconsForRemoteVolumes`, `ShowCustomIconsForRemovableVolumes`, `FXSidebarShowLessTagCount`, `RecentMoveAndCopyDestinations`, `FXInfoWindowWidth`, `EnableCompressWithOptions`, `FXDesktopVolumePositions`.

### A4. Settings window (Finder ▸ Settings… ⌘,)

`PreferencesWindow.nib` holds the Tags, Sidebar and Advanced panes and the window ("Finder Settings", toolbar tabs General, Tags, Sidebar, Advanced). Finder builds the General pane in code: its strings are in `Localizable.strings` and the desktop keys `SD13`–`SD17` in `LocalizableMerged.strings`.

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Settings window with 4 toolbar tabs | ⌘, | General, Tags, Sidebar, Advanced. | `PreferencesWindow.nib` (258/968/260/261.label) | BK `Settings` + `TabView::toolbar`. | **partial**: no Tags tab (`settings.rs`). | chrome |
| General ▸ «Mostrar estos elementos en el escritorio:» Hard disks / External disks / CDs, DVDs, and iPods / Connected servers | 4 checkboxes | Desktop volume icons (A3 keys). | `Localizable.strings`; Settings page | Desktop owner. | **missing**. | icons |
| General ▸ «Las nuevas ventanas del Finder muestran:» (New Finder windows show) | Pop-up: Recents, computer, startup disk, home, Desktop, Documents, iCloud Drive, Other… | Folder of ⌘N. Menu items on 27 not read from a nib (built in code; not verified). | `Localizable.strings` "New Finder windows show:", "Other…"; Settings page | Fushi setting. | **partial**: Home, Desktop, Documents, Downloads, Computer; no Recents or Other… (folder chooser portal). | chrome |
| General ▸ «Sincronizar las carpetas Escritorio y Documentos» | Checkbox / pop-up | iCloud Desktop & Documents. | `Localizable.strings`; Settings page | **Apple-only, omit**. | **omit**. | — |
| General ▸ «Abrir carpetas en pestañas en vez de en ventanas» | Checkbox | `FinderSpawnTab`. | `Localizable.strings`; Settings page | Fushi setting. | **missing**. | chrome |
| General ▸ «Sugerir nombres de archivos» (Suggest file names) | Checkbox | Apple Intelligence names. | `Localizable.strings`; Settings page | **Apple-only, omit**. | **omit**. | — |
| Tags ▸ «Mostrar estas etiquetas en la barra lateral:» | Table: checkbox, color dot, name; rename, + / − | Picks sidebar tags; edits names and colors. | nib 963.title; `TTagsPaneController` | `user.xdg.tags` + Fushi color map (LI §8). | **missing**. | file-ops |
| Tags ▸ Favorite tags area | Drag tags into the area under "Favorites" | Up to 7 tags for File and context menus (`FavoriteTagNames`). | nib 993/995; Settings page | Fushi config. | **missing**. | file-ops |
| Tags ▸ «Teñir las carpetas según las etiquetas» | Switch | Tints tagged folder icons. | nib Iw9-bR-cGW; Settings page | Fushi icon tint. | **missing**. | icons |
| Sidebar ▸ Favorites: Recents, AirDrop, Applications, Desktop, Documents, Downloads, Movies, Music, Pictures, home | Checkboxes | Sidebar items. | nib 330.title; `SD8.1`; Settings page | XDG user dirs; AirDrop omit. | **partial**: Recents missing; Fushi lists home under Locations. | chrome |
| Sidebar ▸ iCloud: iCloud Drive, Shared | Checkboxes | iCloud items. | `SD8.4`, `SD11`, `SD11.4` | **Apple-only, omit**. | **omit**. | — |
| Sidebar ▸ Locations: computer, Hard disks, External disks, CDs/DVDs/iOS Devices, Cloud Storage, Bonjour computers, Connected servers | Checkboxes | Volume and network rows. | `SD5`, `SD13`–`SD17`, `SD11.1`, `SD14` | UDisks2 volumes, GVfs mounts (LI §1, §11). | **partial**: only Hard disks (stored as `sidebar_computer`). | chrome |
| Sidebar ▸ Tags: Recent Tags | Checkbox | `ShowRecentTags`. | `SD18` | Fushi setting. | **missing**. | chrome |
| Sidebar ▸ Trash | Checkbox | Fushi-only: Finder has no Trash row (it lives in the Dock). | `settings.rs` | Linux has no Dock Trash. | Fushi addition. | chrome |
| Advanced ▸ «Mostrar extensiones de los nombres de archivo» | Checkbox | `AppleShowAllExtensions`. | nib N8C-4e-jxB | No per-file flag on Linux (LI §10). | **missing**. | file-ops |
| Advanced ▸ «Mostrar avisos antes de cambiar una extensión» | Checkbox | `FXEnableExtensionChangeWarning`. | nib g4X-Sx-bP3 | Fushi setting. | **missing**. | file-ops |
| Advanced ▸ «… antes de eliminar de iCloud Drive» | Checkbox | iCloud warning. | nib Ui2-Wu-dDc | **Apple-only, omit**. | **omit**. | — |
| Advanced ▸ «Mostrar avisos antes de vaciar el basurero» | Checkbox | `WarnOnEmptyTrash`. | nib CHg-Ry-U7Q | Fushi setting. | **done**. | file-ops |
| Advanced ▸ «Eliminar elementos del basurero después de 30 días» | Checkbox | `FXRemoveOldTrashItems`. | nib QWU-Xz-k5W | GNOME `remove-old-trash-files` precedent. | **missing**. | file-ops |
| Advanced ▸ «Conservar las carpetas en la parte superior:» In windows when sorting by name | Checkbox | `_FXSortFoldersFirst`. | nib gP0-PI-0Mt, rsr-XI-AaW | `sort-directories-first`. | **done**. | views |
| Advanced ▸ … On Desktop | Checkbox | `_FXSortFoldersFirstOnDesktop`. | nib epp-UH-WfY | Desktop owner. | **missing**. | icons |
| Advanced ▸ «Al realizar una búsqueda:» | Pop-up: Search This Mac / Search the Current Folder / Use the Previous Search Scope | `FXDefaultSearchScope`. | nib Czl-up-T3R, 0B4-yG-gYl, VLn-mf-Duw, vCe-IY-Aei | Fushi setting; LI §9. | **missing**. | chrome |

## Part B. Pointer gestures, modifier clicks and drags, and the window chrome

- **Fushi today** is judged from the files as of Fushi `a673125` and BarrierKit (BK) `a819e120`. Paths are relative to the Fushi repository unless they start with `bk/` (`barrierkit/crates/bk/src`).
- **Sources** are short keys; the URLs follow. A key found only in the Finder binary is marked *undocumented*. No Finder window was touched; `defaults read com.apple.finder` was read for key names only.
- Glyphs: ⌘ Command, ⌥ Option, ⇧ Shift, ⌃ Control. On Linux Fushi maps ⌘ to Ctrl (`src/menus.rs`, `COMMAND = Modifiers::CONTROL`), and BK's selection treats Ctrl and Super alike (`bk/views/collection.rs`, `select`).
- Two facts hold for every drag row: BK has a drag source that offers `text/uri-list` (`bk/drag.rs`, `DragSource`) and element-level file drops (`on_file_drop`, used by `bk/image_well.rs`), but `CollectionView`, `Table` and `Browser` use neither ([barrierkit-gaps.md](../barrierkit-gaps.md), Pending, "drag and drop"). So **no drag gesture works in Fushi today**.

Sources:

Apple:

- **[KS]** https://support.apple.com/en-us/102650
- **[Open]** https://support.apple.com/guide/mac-help/change-how-folders-open-in-the-finder-on-mac-mchlp1032/mac
- **[Sel]** https://support.apple.com/guide/mac-help/select-items-mchlp1378/mac
- **[Tabs]** https://support.apple.com/guide/mac-help/use-tabs-in-windows-mchla4695cce/mac
- **[Win]** https://support.apple.com/guide/mac-help/work-with-app-windows-mchlp2469/mac
- **[Tile]** https://support.apple.com/guide/mac-help/mac-window-tiling-icons-keyboard-shortcuts-mchl9674d0b0/mac
- **[TB]** https://support.apple.com/guide/mac-help/customize-the-finder-toolbar-on-mac-mchlp3011/mac
- **[SB]** https://support.apple.com/guide/mac-help/customize-the-finder-sidebar-on-mac-mchl83c9e8b8/mac
- **[Stacks]** https://support.apple.com/guide/mac-help/organize-files-on-your-desktop-mh35846/mac
- **[Ptr]** https://support.apple.com/guide/mac-help/unac899/mac
- **[Force]** https://support.apple.com/en-us/102309
- **[Path]** https://support.apple.com/guide/mac-help/get-file-folder-and-disk-information-on-mac-mchlp1774/mac
- **[Org]** https://support.apple.com/guide/mac-help/organize-files-with-folders-mh26885/mac
- **[DnD]** https://support.apple.com/guide/mac-help/drag-and-drop-items-mh35852/mac
- **[Rename]** https://support.apple.com/guide/mac-help/rename-files-folders-and-disks-on-mac-mchlp1144/mac
- **[Tags]** https://support.apple.com/guide/mac-help/tag-files-and-folders-mchlp15236/mac
- **[Eject]** https://support.apple.com/guide/mac-help/eject-cds-and-dvds-from-your-mac-mchl2f6b0645/mac
- **[Eject-10.15]** https://support.apple.com/guide/mac-help/use-external-storage-devices-with-mac-mchl027f1d66/10.15/mac/10.15
- **[AK-autoscroll]** https://developer.apple.com/documentation/appkit/nsview/autoscroll(with:)
- **[AK-promise]** https://developer.apple.com/documentation/appkit/nsfilepromisereceiver
- [KS] Mac keyboard shortcuts, "Finder and system shortcuts" (modifier clicks and drags at its end).
- [Open] Change how folders open in the Finder. [Sel] Select items. [Tabs] Use tabs in windows. [Win] Move and arrange app windows. [Tile] Window tiling. [TB] Customize the Finder toolbar. [SB] Customize the Finder sidebar. [Stacks] Use desktop stacks. [Ptr] Pointer Control settings. [Force] Force click. [Path] Get file information (path bar). [Org] Organize files in folders. [DnD] Drag and drop items. [Rename] Rename files. [Tags] Tag files. [Eject] / [Eject-10.15] Eject disks. [AK-*] AppKit reference.

Community (behavior not on an Apple page):

- **[MR-opt]** https://www.macrumors.com/guide/hidden-macos-features-option-key
- **[MR-tips]** https://www.macrumors.com/guide/top-tips-macos-finder/
- **[MTE-resize]** https://maketecheasier.com/resize-windows-like-a-pro-in-mac/
- **[MM-win]** https://macmost.com/window-arrangement-tips-every-mac-user-should-know.html
- **[MM-proxy]** https://macmost.com/10-tips-for-using-proxy-icons.html
- **[TB-proxy]** https://tidbits.com/2022/03/26/tipbits-always-show-window-proxy-icons/
- **[TidBITS-tabs]** https://tidbits.com/2013/10/31/using-tabs-in-the-mavericks-finder/
- **[iBoysoft-tabs]** https://iboysoft.com/tips/finder-tabs.html
- **[OR-kungfu]** https://www.oreilly.com/library/view/mac-kung-fu/9781941222799/f_0234.html
- **[OR-springing]** https://www.oreilly.com/library/view/os-x-mavericks/9781449372873/ch02s05.html
- **[TidBITS-columns]** https://tidbits.com/2026/01/29/make-finder-window-columns-resize-to-fit-filenames/
- **[Mutter-1205]** https://gitlab.gnome.org/GNOME/mutter/-/issues/1205
- [MR-opt] MacRumors, hidden Option-key features. [MR-tips] MacRumors, Finder tips (`_FXShowPosixPathInTitle`, ⌃-click title). [MTE-resize] Make Tech Easier, resizing windows. [MM-win] MacMost, window tips. [MM-proxy] MacMost, proxy icons. [TB-proxy] TidBITS, always show proxy icons. [TidBITS-tabs] TidBITS, Finder tabs. [iBoysoft-tabs] iBoysoft, Finder tabs. [OR-kungfu] Mac Kung Fu, tip 214 (spacebar spring). [OR-springing] OS X Mavericks: The Missing Manual, spring-loaded folders. [TidBITS-columns] TidBITS, column widths. [Mutter-1205] Mutter issue: resize from center.

Finder resources (read only, this Mac, macOS 27.2.1):

- `/System/Library/CoreServices/Finder.app/Contents/Resources/{en,es_419}.lproj/LocalizableMerged.strings` and `Localizable.strings` (keys named in the rows), through an es-419 ↔ English index of those files.
- `/System/Library/Frameworks/AppKit.framework/Resources/Toolbar.loctable`, `NSToolbarConfigPanel.loctable` (Customize Toolbar sheet, display modes, tab strings).
- `strings -a /System/Library/CoreServices/Finder.app/Contents/MacOS/Finder` (keys and selectors marked *undocumented*).
- `defaults read com.apple.finder` (key names only: `NSToolbar Configuration Browser`, `TB *`, `SidebarWidth2`, `Sidebar*SectionDisclosedState`, `DesktopViewSettings`, `ShowTabView`, `ShowToolbar`).

### B1. Clicks and modifier clicks

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Open by double click | Double-click an item; same as «Abrir» (Open) ⌘O / ⌘↓ | A folder opens in the same window, a file in its default app, a package as one item. | [Open]; [finder-window.md](../finder-window.md) (`AXOpen` on icons) | Same in Fushi; files launch through Desktop Entry + `mimeapps.list` ([linux-integration.md §5](../linux-integration.md)) | **done** in all four views: `views.rs` `primary_action(open)`, gallery `is_double()`; `window.rs` `open_rows` (ZIPs expand) | views |
| Double click with the toolbar hidden | Double-click a folder after «Ocultar barra de herramientas» (Hide Toolbar) ⌥⌘T | The folder opens in a **new window**, not in place. | [Open] ("If the Finder toolbar and sidebar are hidden…") | Same in Fushi | **missing**: `open_rows` always pushes history | chrome |
| Open in new tab or window | ⌘-double-click a folder | Opens the folder in a new tab, or a new window when tabs are off. | [KS] ("Command key while double-clicking"); [Open] | Same in Fushi; tabs need BK `tabbing_mode` | **missing**: `primary_action` carries no modifiers; no tabs | views |
| «Abrir carpetas en pestañas en vez de en ventanas» (Open folders in tabs instead of new windows) | Finder ▸ Settings ▸ General; `defaults write com.apple.finder FinderSpawnTab -bool false` | Chooses tab or window for ⌘-double-click, Open in New Tab/Window and FileManager1 opens; flips the titles FV7/FV17 of the File menu alternate. | [Open]; `Localizable.strings` "Open folders in tabs instead of new windows"; binary `FinderSpawnTab`, `FinderSpawnTab-immutable` (key name documented only by community) | Same in Fushi (own setting) | **missing**: no checkbox in `settings.rs` | chrome |
| Prefer tabs when opening documents (system setting) | System Settings ▸ Desktop & Dock ▸ Windows: Never / Always / In Full Screen | System-wide: folders open as tabs always, never, or only in full screen. | [Open]; [Tabs] | No freedesktop setting; a Malaysia setting | **missing** | chrome |
| Open and close the parent window | ⌥-double-click an item | Opens the item in a separate window, then closes the window it came from. | [KS] ("Option key while double-clicking") | Same in Fushi | **partial**: «Abrir y cerrar ventana» ⌥⌘O works (`window.rs` `OPEN_AND_CLOSE`); ⌥-double-click is not wired | views |
| Toggle one item in a selection | ⌘-click | Adds or removes the item without touching the rest. | [Sel]; [KS] | Ctrl-click (GTK/Qt convention); Fushi's ⌘ is Ctrl | **partial**: icons, list, columns done (`bk/views/collection.rs` `select`, `bk/views/table.rs` `on_select`, `bk/views/tree.rs`); gallery strip ignores modifiers (`views.rs` `gallery_view` sets `vec![index]`) | views |
| Range selection | ⇧-click | Selects everything between the anchor and the clicked item. | [Sel] | Same in Fushi | **partial**: same as ⌘-click; gallery missing. Icon-view semantics not verified (see Could not verify) | views |
| Contextual menu | ⌃-click, right click, two-finger click or tap (Trackpad ▸ Secondary click) | Opens the item, selection or background menu ([context-menus.md](context-menus.md)). | [Sel]; [context-menus.md](context-menus.md) | libinput sends `BTN_RIGHT` for clickfinger and button areas; long-press on touch | **partial**: icon view items and background only (`views.rs` `context_menu`); none in list, column, gallery, sidebar, path bar, toolbar, title. On macOS ⌃-left-click is not turned into a secondary click (BK reacts to `MouseButton::Right` only) | views |
| Force click | Force click a file / a file name / a folder while dragging | Quick Look preview / starts a rename / springs the folder open at once. | [Force] | **Apple-only, omit** (Force Touch hardware; libinput has no pressure click). Space, Return and the spacebar spring cover it | n/a | views |
| Three-finger tap Look Up | Trackpad "Look up & data detectors" set to three-finger tap | Same as Force click Quick Look on trackpads without Force Touch. | [Force] | **Apple-only, omit** (libinput maps three-finger tap to middle click) | n/a | views |
| Rename by clicking the name | Click a selected item's name, pause, (no double click) | Opens the inline editor on that name after a short delay. | General macOS behavior, listed as not measured in [list-view.md](list-view.md); Apple documents Return and Force click only ([Rename]) | Same in Fushi (Nautilus has no click-to-rename; GTK `GtkEditableLabel` does) | **missing**: BK `rename_action` runs on Return only (`bk/views/collection.rs`) | views |
| Expand all nested folders | ⌥-click a disclosure triangle (list view) | Opens or closes the folder and every folder inside it. | [KS] | Same in Fushi | **done**: `views.rs` `nested_folders`, `bk/views/table.rs` reads `Modifiers::ALT` (commit 274109c) | views |
| «Cerrar todo» (Close All) | ⌥-click a window's close button; File ▸ Close All ⌥⌘W | Closes every Finder window. | [Win] (⌥⌘W); [MR-opt] (⌥-click close) | Same in Fushi | **missing**: BK close light calls `controls.close()` only (`bk/titlebar.rs`); ⌥⌘W `CLOSE_ALL` is enabled in `menus.rs` but `window.rs` has no handler | chrome |
| «Minimizar todo» (Minimize All) | ⌥-click the minimize button; Window ▸ Minimize All ⌥⌘M | Minimizes every Finder window. | [finder-menus.md](../finder-menus.md) §6 #2; [MR-opt] (⌥-click) | `xdg_toplevel.set_minimized` per window | **missing** | chrome |
| Zoom instead of full screen | Hold ⌥ over the green button and click; ⌥-click again restores | Fills the screen (zoom) without entering full screen; again restores the size. | [Win] ("Option-click the button again to restore") | `xdg_toplevel.set_maximized` / `unset_maximized` | **done** in BK: `bk/traffic.rs` `zoom_instead` when ALT is held | chrome |
| Path pop-up menu | ⌘-click the window title (also ⌃-click / right click the title) | Shows a menu of the folders that contain this one; choosing one opens it in the window. | [KS] ("Command-click a window title"); [MR-tips] (⌃-click) | Same in Fushi | **missing**: BK `Titlebar` title has no press or menu | chrome |
| Proxy icon | Hover the window title (macOS 11+); always with Accessibility ▸ Display "Show window title icons" | Shows the folder's icon before the title; it can be dragged (row in §2). | [TB-proxy]; [MM-proxy] | Same in Fushi (pure UI) | **missing**: title text only; the plain title bar after Hide Toolbar shows no icon either (session notes `chrome-handover.md`) | chrome |
| Full path in the title | `defaults write com.apple.finder _FXShowPosixPathInTitle -bool true` (Terminal only) | The title shows the folder's whole POSIX path. | [MR-tips]; binary `_FXShowPosixPathInTitle` | Same in Fushi (own setting) | **missing** | chrome |
| Double-click the title bar | Double-click the title bar or empty toolbar; Desktop & Dock "Double-click a window's title bar to" Fill / Zoom / Minimize / Do Nothing (`AppleActionOnDoubleClick` in NSGlobalDomain, community key) | Runs the chosen action. | [Win] | GNOME `org.gnome.desktop.wm.preferences action-double-click-titlebar`, KDE `kwinrc`; Malaysia's own | **done** in BK: `bk/titlebar.rs` `use_window_drag` → `double_click_action(window_behavior())`. Which setting it reads on Linux was not checked | chrome |
| Move a background window | ⌘-drag the title bar of an inactive window | Moves the window without bringing it to the front. | [MTE-resize]; [MM-win] | Wayland: the compositor decides activation on `xdg_toplevel.move`; a Malaysia compositor rule | **missing**: `use_window_drag` → `controls.move_window()` | chrome |

### B2. Drags and drops

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Move by drag | Drag items to a folder on the same volume | Moves them. Undo: «Deshacer transferencia de “^1”» (MV2_V1/V2). | [Org]; [DnD]; [item-flows.md](item-flows.md) | `wl_data_device` / XDND with `text/uri-list`; Wayland DnD actions `copy`/`move`/`ask` (`wl_data_offer.set_actions`); same-volume test by `st_dev` | **missing** (no drag in views) | views |
| Copy across volumes | Drag to a folder on another volume | Copies them. Undo: «Deshacer copia de “^1”» (CP2). | [Org]; [KS] | Same rule by `st_dev` | **missing** | views |
| Copy by drag | ⌥-drag | Copies instead of moving; the pointer gets a green «+». | [KS]; [DnD] | GTK/Qt use Ctrl-drag for copy; Fushi keeps Finder's ⌥ (Alt) | **missing** | views |
| Move across volumes | ⌘-drag to another volume | Moves instead of copying (copy, then delete the source). | [KS]; [Org] | GTK/Qt use Shift-drag for move | **missing** | views |
| Make alias by drag | ⌥⌘-drag | Makes an alias at the drop point; the original stays; curved-arrow pointer. | [KS]; [Org] | Symlink ("Link here"; GTK Ctrl+Shift-drag) | **missing** | views |
| Cancel a drag | Esc while dragging, or drop back on the source | The items fly back; nothing changes. | General macOS (see Could not verify) | Wayland `wl_data_source.cancelled` | **missing** | views |
| Drop on the Trash | Drag items to the Dock's Trash (in Fushi: the sidebar Trash row) | Moves them to the Trash. A volume dragged there is **ejected**; the Trash turns into an Eject icon. | [Eject-10.15] ("drag the item… to the Trash") | Trash spec move ([linux-integration.md §2](../linux-integration.md)); eject through UDisks2 | **missing** | views |
| Drop on the Dock | Drag a file to an app's Dock icon; a folder into the Dock | Opens the file with that app; adds the folder or app to the Dock. | [KS] (⌃⇧⌘T Add to Dock); Dock behavior | The Malaysia dock reads `text/uri-list`; Fushi must be a drag source | **missing** (no drag source in views) | views |
| Drop on an app icon | Drag documents onto an app in a Finder window | Opens them with that app; the app highlights only if it accepts the type. | General Finder behavior (see Could not verify) | Desktop Entry `MimeType=` decides acceptance | **missing** | views |
| Spring-loaded folders | Hover a dragged item over a folder (icon, row, column, sidebar row, path bar segment, tab) | The folder blinks and opens after the delay; the window goes back when the drag leaves or ends. | [Ptr] (Spring-loading, Spring-loading speed); [item-flows.md](item-flows.md); binary `isSpringBlinkingOff`, `rememberSpringState`, `revertToPreviousSpringState` (undocumented) | No freedesktop setting; Nautilus hovers to open with its own timeout. Fushi's own setting, Malaysia-wide later | **missing** | views |
| Spring-loading settings | Accessibility ▸ Pointer Control; `defaults write -g com.apple.springing.enabled -bool true`, `defaults write -g com.apple.springing.delay -float 0.5` | Turns springing on or off and sets the delay (0.5 s here). Finder's Settings no longer has the checkbox. | [Ptr]; binary `com.apple.springing.delay`, `com.apple.springing.enabled`, `com.apple.springing.prefchanged`; binary `SpringingEnabled`, `SpringingDelayMilliseconds` (undocumented) | A Fushi or Malaysia setting | **missing** | views |
| Spring at once | Press Space while hovering a folder during a drag | Opens the folder now, even when spring-loading is off. | [OR-kungfu] (Tip 214); [OR-springing] | Same in Fushi | **missing** | views |
| Spring to front | Hold a drag over a background Finder window | Brings that window to the front after a delay. | binary `startSpringToFrontTimerAtLocation:`, `anyWindowIsSpringing` (undocumented) | Wayland: `xdg_activation` from the drag; compositor's call | **missing** | chrome |
| Drop on a sidebar row | Drop on a folder, volume or Trash row | Moves or copies into that place (Trash: trashes; volume: copies). The row springs open. | [SB]; binary `NSSpringLoadingDestination` | Same in Fushi | **missing**: BK `SidebarItem` has no drop target | chrome |
| Add to Favorites by drag | Drag a folder or disk into Favorites; ⌘-drag a file or app | Adds a sidebar alias; the original stays where it is. | [SB] | Write `$XDG_CONFIG_HOME/gtk-3.0/bookmarks` ([linux-integration.md §1](../linux-integration.md)) | **missing**: Favorites is the fixed `FAVORITES` list (`sidebar.rs`) | chrome |
| Remove by dragging out | Drag a sidebar item out until the remove sign shows | Removes the sidebar link only. | [SB] | Rewrite the bookmarks file | **missing** | chrome |
| Drop on a path bar segment | Drop items on a folder in the path bar | Moves or copies into that ancestor; the segment springs. | Not on Apple's path bar page ([Path]); see Could not verify | Same in Fushi | **missing**: `bars.rs` `PathControl` has no drop target | chrome |
| Drag a path bar segment | Drag a folder out of the path bar | Drags that folder like its icon (move, copy, alias by modifier). | See Could not verify | Drag source `text/uri-list` | **missing** | chrome |
| Drop on a tab | Drop items on a tab; hover a tab to switch to it; drop a folder on the tab bar «+» | Moves or copies into the tab's folder; the hovered tab springs to the front; the «+» opens the folder in a new tab. | [TidBITS-tabs]; [iBoysoft-tabs] | Same in Fushi | **missing** (no tabs) | chrome |
| Drag the proxy icon | Drag the title-bar folder icon (with ⌥ / ⌥⌘) | Moves, copies or aliases the window's folder like its icon; works into other apps. | [MM-proxy]; [TB-proxy] | Drag source `text/uri-list` | **missing** (no proxy icon) | chrome |
| Drop on the proxy icon | Drop items on the title-bar folder icon | Moves or copies them into the window's folder. | [MM-proxy] | Same in Fushi | **missing** | chrome |
| Rubber-band selection | Drag from empty space; ⇧-drag or ⌘-drag keeps the selection | Selects every item the rectangle touches; with a modifier it adds to the selection. | [Sel] ("especially useful in the Icon view") | Same in Fushi | **partial**: icon view done (`bk/views/collection.rs` `Band`, modifiers keep the selection); a ⌘-band does not toggle items already selected (not verified in Finder); list view has no band | views |
| Autoscroll while dragging | Drag a band or items to the view's edge | The view scrolls toward the pointer. | AppKit `NSView.autoscroll(with:)` [AK-autoscroll] | Same in Fushi | **missing**: no autoscroll in `bk/views/collection.rs` | views |
| Drag out to other apps | Drag items to a mail, editor or browser window | The receiver gets file URLs; images drop as files. | [DnD] | `wl_data_source` with `text/uri-list`; sandboxed receivers get `application/vnd.portal.filetransfer` ([linux-integration.md §7](../linux-integration.md)) | **missing** | views |
| Receive file promises | Drop a Photos photo, Mail attachment or browser image into a folder | Finder asks the source to write the file into the folder (`NSFilePromiseReceiver`). | [AK-promise] | X11 XDS (`XdndDirectSave0`); Wayland: accept `text/uri-list` plus the FileTransfer portal key | **missing** | Linux |

### B3. Toolbar

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Personalizar barra de herramientas…» (Customize Toolbar…) | View ▸ Customize Toolbar…; ⌃-click the toolbar ▸ Customize Toolbar… | A sheet with the item palette, «Arrastra tus elementos favoritos hasta la barra de herramientas…», «…o arrastra el conjunto predeterminado hasta la barra de herramientas.», a «Mostrar» pop-up and «OK». | [TB]; AppKit `Toolbar.loctable`, `NSToolbarConfigPanel.loctable` | Same in Fushi (pure UI); save in Fushi's config | **missing**: `CUSTOMIZE_TOOLBAR` is disabled (`menus.rs`) | chrome |
| Items in the palette | Customize sheet | Back/Forward, Path, View, Group, Action, Eject, Burn, New Folder, Delete, Connect, Get Info, Search, Quick Look, Share, Edit Tags, AirDrop, Preview (show/hide the Preview pane), Space, Flexible Space, plus the default set. | `LocalizableMerged.strings` TL1–TL45 and TL_HELP_* (ids ACTN, ARNG, BACK, BURN, CNCT, EJCT, INFO, LABL, NFLD, PATH, PTGL, QUIK, SHAR, SRCH, SWCH, TRSH, AirD); AppKit "Space", "Flexible Space" | Burn, AirDrop and iCloud: **Apple-only, omit** | **partial**: fixed set Back/Forward, View, Group, Share, Edit Tags, Action, Search (`toolbar.rs`) | chrome |
| Default set | Drag the default-set strip onto the toolbar in the sheet | Restores Finder's default items. Stored in `NSToolbar Configuration Browser` → `TB Default Item Identifiers`, `TB Item Identifiers`. | AppKit `Toolbar.loctable` "Use Default Set"; `defaults read com.apple.finder` key names | Same in Fushi | **missing** | chrome |
| Icon and Text / Icon Only / Text Only | ⌃-click the toolbar; the sheet's «Mostrar» pop-up | «Ícono y texto», «Sólo íconos», «Sólo texto»; stored as `TB Display Mode`, `TB Icon Size Mode`, `TB Size Mode`. | AppKit `Toolbar.loctable`; [TB] ("show text with the icons") | Same in Fushi | **missing** | chrome |
| Remove an item from its menu | ⌃-click a toolbar item ▸ «Eliminar elemento» (Remove Item) | Removes that item. | AppKit `Toolbar.loctable` "Remove Item"; [finder-window.md](../finder-window.md) (AX action «Eliminar de la barra de herramientas») | Same in Fushi | **missing** | chrome |
| Rearrange or remove without the sheet | ⌘-drag a toolbar item along the bar, or off it | Moves the item, or removes it (poof). | [TB] | Same in Fushi | **missing** | chrome |
| Add a file, folder or app | ⌘-drag it onto the toolbar until the green «+» shows | Adds a button that opens it. | [TB] | Launch through Desktop Entry; store the path | **missing** | chrome |
| Hide Toolbar | «Ocultar barra de herramientas» ⌥⌘T (FV1/FV2) | Hides toolbar **and** sidebar; a plain title bar with folder icon and title stays; the status bar moves to the **top**; folders then open in new windows. | [TB]; [Open]; session notes `chrome-handover.md` | Same in Fushi | **partial**: toolbar and sidebar hide (`toolbar.rs` `if !shown`, `window.rs` `sidebar_visible`); no folder icon, status bar stays at the bottom, double click still opens in place | chrome |
| Overflow «»» menu | Narrow the window | Items that do not fit leave from the right into a «»» menu, one capsule part at a time. | [TB] ("More Toolbar Items"); session notes `finder-narrow-toolbar.md` | Same in Fushi | **done**: BK `Titlebar` more-items menu; `toolbar.rs` `menu_form` (commit 3221ac5) | chrome |
| Back/Forward history menu | Press and hold (or ⌃-click) Back or Forward | Lists the folders before or after this one; choose one to jump. | `LocalizableMerged.strings` TL_HELP_BACK «Mostrar las carpetas visualizadas previamente»; menu itself not measured | Same in Fushi | **missing**: `IconButton::on_press` only (`toolbar.rs`) | chrome |
| Group button with ⌥ | Hold ⌥ and click the Group button | Shows the sort menu (Sort Groups By / Sort By) instead of Group By. | `LocalizableMerged.strings` TL_HELP_ARNG «(mantener presionada la tecla Opción para cambiar el orden)» | Same in Fushi | **missing**: `group_menu` has no ⌥ variant (`toolbar.rs`) | chrome |
| Search field | Click the magnifier; ⌘F | The circle grows into a field. | [finder-window.md](../finder-window.md), toolbar item 8 | Same in Fushi | **done** (commit 7e6ee9a) | chrome |

### B4. Window, tabs, desktop

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Nueva pestaña» (New Tab) and the tab bar | ⌘T; the tab bar «+»; «Mostrar/Ocultar barra de pestañas» ⇧⌘T; click a tab; ⌃⇥ / ⌃⇧⇥ | Opens and switches tabs; with one tab the bar hides unless shown. | [Tabs]; [KS]; [finder-menus.md](../finder-menus.md) §2, §4, §6 | Same in Fushi; BK `tabbing_mode` ([barrierkit-gaps.md](../barrierkit-gaps.md), Pending) | **missing**: `NEW_TAB`, `TOGGLE_TAB_BAR` disabled (`menus.rs`) | chrome |
| Close tabs | Hover a tab ▸ its close button; ⌥-click a tab's close button | Closes the tab; with ⌥ closes **all other** tabs. Tab menu: «Cerrar pestaña», «Cerrar las otras pestañas», «Mover pestaña a una ventana nueva». | [Tabs]; AppKit `MenuCommands`/tab loctable strings | Same in Fushi | **missing** | chrome |
| «Mostrar todas las pestañas» (Show All Tabs) | ⇧⌘\ (⇧⌘Ç on Spanish ISO) | A grid overview of the window's tabs; click one; «Salir del resumen de pestañas» returns. | [Tabs]; [finder-menus.md](../finder-menus.md) §4 #14 | Same in Fushi | **missing**: `SHOW_ALL_TABS` disabled | chrome |
| «Unir todas las ventanas» (Merge All Windows) | Window ▸ Merge All Windows | Turns every Finder window into tabs of one window. | [Tabs]; [Win] | Same in Fushi | **missing** (AppKit adds it on macOS; nothing on Linux) | chrome |
| «Mover pestaña a una ventana nueva» (Move Tab to New Window) | Window menu; drag a tab out of the bar | Detaches the tab into its own window. | [Tabs]; [Win] | Same in Fushi | **missing** | chrome |
| Reorder and move tabs | Drag a tab along the bar; drag it into another window's tab bar | Reorders it, or moves it into that window. | [Tabs] (reorder); binary `tabBar:destinationWindowForDetachedTabBarViewItem:` (between windows, undocumented) | Same in Fushi | **missing** | chrome |
| Full screen | Green button; View ▸ «Ver en pantalla completa» 🌐F (⌃⌘F) | The window fills its own Space. | [Win]; [finder-menus.md](../finder-menus.md) §4 #28 | `xdg_toplevel.set_fullscreen` | **done** in BK: `bk/app/commands.rs` `TOGGLE_FULL_SCREEN`, `bk/traffic.rs` | chrome |
| Tiling and Split View | Hover the green button ▸ Move & Resize / Fill & Arrange; Window ▸ «Ventana en pantalla completa» (Full Screen Tile); drag to a screen edge; Fn-⌃F Fill | Puts the window in a half or quarter, or beside another full-screen app. | [Win]; [Tile]; [finder-menus.md](../finder-menus.md) §6 #9 | Compositor work (Malaysia); `xdg_toplevel` tiled states | **missing**: no hover menu in `bk/traffic.rs`, no Full Screen Tile in `menus.rs` | chrome |
| Resize a window | Drag an edge or corner; double-click an edge; ⌥-drag (from the center); ⇧-drag a corner (keep the ratio); ⇧⌥ both | Changes the size; a double-clicked edge jumps to the screen edge. | [Win] (edges, double-click edge); [MR-opt]; [MTE-resize] (⌥, ⇧) | `xdg_toplevel.resize(edges)`; ⌥ and ⇧ variants are compositor-only ([Mutter-1205]) | **partial**: edge resize through BK and the compositor; double-click edge, ⌥ and ⇧ missing | chrome |
| Resize and collapse the sidebar | Drag the sidebar divider; drag it past half its minimum | Resizes; collapses the sidebar in one frame. Width saved as `SidebarWidth2` (also `FK_SidebarWidth2`). | [SB]; `defaults read com.apple.finder` key names | Same in Fushi | **partial**: resize and collapse done (`bk/views/split.rs`, `resizable: true`); width resets to 229 pt each window (`window.rs` `sidebar_width(229.0)`) | chrome |
| Show/Hide Sidebar | «Ocultar barra lateral» ⌃⌘S (hidden ⌥⌘S) | Hides or shows the sidebar; dimmed while the toolbar is hidden. | [SB]; [finder-menus.md](../finder-menus.md) §4 #16 | Same in Fushi | **done**: `TOGGLE_SIDEBAR` (`window.rs`) | chrome |
| Path bar segments | Double-click a segment (Apple: click); ⌃-click ▸ «Abrir en una pestaña nueva» (⌥ «Abrir en una ventana nueva»), Copy “…” as Pathname | Opens that ancestor; the menu acts on it. | [Path]; [context-menus.md](context-menus.md) "Path bar item" | Same in Fushi | **partial**: double click opens (`bars.rs` `primary_action`); no menu | chrome |
| Path bar while ⌥ is held | Hold ⌥ with the path bar hidden | Shows the path bar until ⌥ is released. Keys `ShowEphemeralPathBar`, `ShowEphemeralPathBarAtTop`, `ShowEphemeralPathBarDelayedByMousePosition`, `ShowEphemeralPathBarOnKeyWindow` (undocumented). | [Path] ("press the Option key to show the path bar momentarily"); binary strings | Same in Fushi | **missing** | chrome |
| Path bar root at Home | `defaults write com.apple.finder PathBarRootAtHome -bool true` (Terminal only) | The path starts at the home folder instead of the startup disk. | binary `PathBarRootAtHome` (undocumented) | Same in Fushi | **missing** | chrome |
| Icon size slider | Status bar slider (icon view) | Sets the icon size live, 16–512 pt. | [finder-window.md](../finder-window.md), Status bar | Same in Fushi | **done**: `bars.rs` `status_bar` `Slider` | chrome |
| Recents place | Sidebar's first row; Go ▸ «Recientes» ⇧⌘F | Shows recently opened files, as a search. | [KS]; [finder-window.md](../finder-window.md) | `recently-used.xbel` ([linux-integration.md §1](../linux-integration.md)) | **done**: `sidebar.rs` `RECENTS`, `src/platform/recents.rs` | Linux |
| Desktop icons | Always on; `defaults write com.apple.finder CreateDesktop -bool false` hides them; Settings ▸ General «Mostrar estos elementos en el escritorio:» (`ShowHardDrivesOnDesktop`, `ShowExternalHardDrivesOnDesktop`, `ShowRemovableMediaOnDesktop`, `ShowMountedServersOnDesktop`) | Finder draws the Desktop folder and chosen volumes on the wallpaper. | `Localizable.strings` "Show these items on the desktop:"; binary `CreateDesktop` (community key) | `wlr-layer-shell` background surface; Malaysia desktop | **missing**: no desktop surface in `src/` | icons |
| «Apilar» (Use Stacks) | View ▸ Use Stacks ⌃⌘0 (desktop focused); ⌃-click the desktop ▸ Use Stacks | Piles desktop files into stacks; click a stack to fan it out, its Down Arrow icon to close it, two-finger swipe to scrub. | [Stacks]; `LocalizableMerged.strings` N148.1, AXPILE1; binary `StacksEnabled`, `_FXDesktopFoldersPile` (undocumented) | Same in Fushi's desktop | **missing** | icons |
| «Apilar por» (Group Stacks By) / «Ordenar contenido apilado por» (Sort Stacks By, ⌥) | View or desktop ⌃-click menu | Groups stacks by Kind, Date Last Opened, Date Added, Date Modified, Date Created or Tags; sorts inside them. | [Stacks]; N148.4, N148.6; binary `StackBy` | Same in Fushi | **missing** | icons |
| Desktop View Options | ⌘J with the desktop focused; ⌃-click ▸ Show View Options | Icon size, grid spacing, text size, label position, item info, icon preview, Sort By, «Apilar por:» (VO27), stack counts. Saved in `DesktopViewSettings`. | [Stacks]; `LocalizableMerged.strings` VO27; `defaults read` key names | Same in Fushi | **missing** | icons |
| «Alinear» (Clean Up) / «Alinear por» (Clean Up By) / ⌥ «Alinear selección» | View menu or desktop/background ⌃-click | Snaps icons to the grid, by name, kind, dates, size or tags. | [finder-menus.md](../finder-menus.md) §4 #9–11; N169.3, N169.3.1, N169.3.2 | Same in Fushi | **missing**: `CLEAN_UP`, `CLEAN_UP_BY` disabled (`menus.rs`); no desktop | views |

### B5. Sidebar

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Sections | Always: Recents (top row), «Favoritos», iCloud, «Ubicaciones», «Etiquetas» | Groups the rows; each section has its own disclosure state (`SidebarPlacesSectionDisclosedState`, `SidebarDevicesSectionDisclosedState`, `SidebarTagsSctionDisclosedState`). | [finder-window.md](../finder-window.md), Rows in order; `defaults read` key names | iCloud: **Apple-only, omit** | **partial**: Recents, Favorites, Locations done; Tags folded and empty (`sidebar.rs` `shortcut:` comment); disclosure not saved | chrome |
| Show or hide a section | Hover the heading ▸ click its chevron | Folds or unfolds the section. | [SB] | Same in Fushi | **done**: BK `SidebarSection` hover chevron (`bk/sidebar.rs`); state not persisted | chrome |
| Choose sidebar items | Finder ▸ Settings ▸ Sidebar checkboxes | Shows or hides Recents, each Favorites folder, «Discos duros» (SD15), «Discos externos» (SD16), «Discos CD, discos DVD y dispositivos iOS» (SD17), «Almacenamiento en la nube» (SD11.1), «Computadoras Bonjour» (SD14), «Servidores conectados» (SD13), «Etiquetas recientes» (SD18). | [SB]; `LocalizableMerged.strings` SD11.1–SD18 | AirDrop and iCloud: **Apple-only, omit** | **partial**: Favorites and Home/Hard disks/Trash checkboxes (`settings.rs`); no Recents, external disks, servers, Bonjour, Recent Tags | chrome |
| Reorder | Drag a row to a new place in its section | Moves the row; Favorites order is saved. | [SB]; binary `SidebarZoneOrder1` (undocumented) | Order of `gtk-3.0/bookmarks` lines | **missing** | chrome |
| «Agregar a la barra lateral» (Add to Sidebar) | File ▸ Add to Sidebar ⌃⌘T; drag to Favorites (§2) | Adds the selected folder, file or app to Favorites. | [KS] (⌃⌘T); [SB] | `gtk-3.0/bookmarks` | **missing**: `ADD_TO_SIDEBAR` disabled (`menus.rs`) | chrome |
| «Eliminar de la barra lateral» (Remove from Sidebar) | ⌃-click a row ▸ Remove from Sidebar; drag it out (§2) | Removes the link only. | `LocalizableMerged.strings` N169.2; [context-menus.md](context-menus.md) "Sidebar item"; [SB] | Rewrite the bookmarks file | **missing**: BK `SidebarItem` has no context menu | chrome |
| Sidebar row menu | ⌃-click a row | «Abrir en una pestaña nueva» (⌥ «Abrir en una ventana nueva»), «Eliminar de la barra lateral»; for folders also Get Info and «Mostrar en la carpeta contenedora» (not measured); for volumes «Expulsar “…”». | [context-menus.md](context-menus.md) "Sidebar item" | Same in Fushi | **missing** | chrome |
| «Mostrar en la carpeta contenedora» (Show in Enclosing Folder) | ⌃-click a sidebar favorite | Opens the favorite's parent folder with it selected. | `LocalizableMerged.strings` N162 | Same in Fushi | **missing** | chrome |
| Eject buttons | Click the ⏏ at the end of a volume or server row | Ejects or unmounts it; the row disappears. | [Eject] | UDisks2 `Filesystem.Unmount` + `Drive.Eject`; GVfs unmount for servers ([linux-integration.md §13](../linux-integration.md)) | **done** for local volumes: `sidebar.rs` `on_eject` → `platform::eject`; servers missing | Linux |
| Network and servers | Locations ▸ «Red» (Network); Go ▸ Network ⇧⌘K; Bonjour computers and connected servers as rows | Browses the local network; connected servers show with eject buttons. | [KS] (⇧⌘K); `LocalizableMerged.strings` FF22.1, FF22.2 | GVfs `network:///`, Avahi mDNS (`_smb._tcp`, `_sftp-ssh._tcp`), GVfs mounts ([linux-integration.md §11](../linux-integration.md)) | **missing**: `NETWORK` disabled (`menus.rs`) | Linux |
| Tag rows | Click a tag; drag items onto a tag (see Could not verify) | Shows every item with that tag; Settings ▸ Tags chooses which show. `FXSidebarShowLessTagCount` caps the list. | [Tags]; binary `FXSidebarShowLessTagCount` (undocumented) | `user.xdg.tags` xattr ([linux-integration.md §8](../linux-integration.md)) | **missing**: Tags section is empty | chrome |
| AirDrop | Sidebar row, ⇧⌘R | — | [KS] | **Apple-only, omit** | n/a (left out by `menus.rs` doc comment) | chrome |

## Part C. The four views, their options and keyboard use, and the item panels

Fushi status is as of `e688c23` plus the uncommitted edits in `src/window.rs` and `src/menus.rs` (other sessions are editing them), built against the BarrierKit checkout at `01db44d3` (`.cargo/config.toml` patches `bk` to `../barrierkit/crates/bk`). The BK files are `crates/bk/src/views/{collection,table,tree}.rs`. Measured detail lives in `docs/finder-behavior/*.md`; this file links to it and does not repeat it. ⌘1–⌘4, ⌥⌘P, ⌘/ and the other window commands belong to area a.

Short source names:

- **[KS]** Mac keyboard shortcuts, https://support.apple.com/en-us/102650 (sections "Finder and system", "Text-editing", "Accessibility")
- **[QL]** View and edit files with Quick Look, https://support.apple.com/guide/mac-help/view-and-edit-files-with-quick-look-mh14119/mac
- **[VW]** Change how folders are displayed, https://support.apple.com/guide/mac-help/change-folders-displayed-finder-mac-mchldaafb302/mac
- **[SORT]** Sort and arrange items, https://support.apple.com/guide/mac-help/mchlp1745/mac
- **[QA]** Perform Quick Actions, https://support.apple.com/guide/mac-help/mchl97ff9142/mac
- **[PP]** Use the Preview pane, https://support.apple.com/guide/mac-help/mchl1e4644c2/mac (from search results; not fetched)
- **[GI]** Get information about items, https://support.apple.com/guide/mac-help/mchlp1774/mac
- **[SEL]** Select items, https://support.apple.com/guide/mac-help/select-items-mchlp1378/mac
- **[REN]** Rename files, folders and disks, https://support.apple.com/guide/mac-help/rename-files-folders-and-disks-mchlp1144/mac
- **[ICON]** Change icons, https://support.apple.com/guide/mac-help/mchlp2313/mac
- **[TPL]** Create document templates, https://support.apple.com/guide/mac-help/mchlp1341/mac
- **[LOCK]** Lock files, https://support.apple.com/guide/mac-help/mchlp1342/mac
- **[PERM]** Change permissions, https://support.apple.com/guide/mac-help/change-permissions-for-files-folders-or-disks-mchlp1203/mac
- **[E10]** Engadget, "Mac 101: Keyboard tricks for Finder navigation" (2010), https://www.engadget.com/2010-10-14-mac-101-keyboard-tricks-for-finder-navigation.html (community)
- **[MM]** MacMost, "Quick Look in full screen", https://macmost.com/quick-look-in-full-screen.html (community, from search results)
- **Nib** `Finder.app/Contents/Resources/Base.lproj/MenuBar.nib`; **LMS** `LocalizableMerged.strings`; **VOW** `ViewOptionsWindow.strings`; **bin** a string found only in the Finder binary (undocumented).

### C1. Keyboard and selection in the views

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Arrows, icon view | ← → ↑ ↓ | Moves the selection to the next item; ↑ ↓ keep the column, and past the short last row go only to an item one column away | [KS] Accessibility "Arrow keys"; [icon-view.md "What AX says about arrow navigation"](icon-view.md) | same in Fushi | **done**: bk `collection.rs` `grid_step` (its tests match the AX sibling rule) | views |
| Arrows, list view | ↑ ↓ | Moves the selection one row and scrolls it into view | [KS] Accessibility | same in Fushi | **done**: bk `table.rs` `on_key_down` (↑ ↓ only) | views |
| Expand / collapse in list view | → / ← on a folder | → discloses the folder in place, ← closes it ("list view only") | [KS] Finder section | same in Fushi | **missing**: the Table key handler takes only ↑ ↓ Return; the chevron works by click (`views.rs` `disclosure_rows`) | views |
| Expand all nested | ⌥→ / ⌥←; ⌘A then ⌥→ expands every folder; ⌥-click the triangle | Opens or closes the folder and every folder inside it | ⌥-click: [KS] Finder; keys: [E10] | same in Fushi | **partial**: ⌥-click on the chevron opens nested folders (`views.rs` `nested_folders`, commit 274109c); the keys are missing | views |
| Arrows, column view | ↑ ↓ in a column; → enters the selected folder's column; ← returns to the parent column | Moves the selection and adds or drops columns | [column-view.md "What could not be measured"](column-view.md) (general macOS, not measured) | same in Fushi | **missing**: bk `tree.rs` `Browser` has no key handler | views |
| Arrows, gallery view | ← → | Steps through the thumbnail strip and the large preview | [VW] Gallery view | same in Fushi | **missing**: `views.rs` `gallery_view` has mouse handlers only | views |
| ⇧-arrows extend | ⇧ + arrow | Extends the selection from the anchor item | [KS] Text-editing ("extend selection"); [SEL] | same in Fushi | **partial**: icon view done (`collection.rs` `select(…, SHIFT)`); list, column and gallery ignore ⇧ | views |
| First / last item | ⌥↑ / ⌥↓ (⌥← / ⌥→ in icon view) | Selects the first or last item | general Finder behaviour, no Apple page | same in Fushi | **missing** | views |
| «Seleccionar todo» (Select All) | Edit ▸ ⌘A | Selects every item of the view | [KS] common shortcuts; [finder-menus.md](../finder-menus.md) Edit #11 | same in Fushi | **partial**: `window.rs` `SELECT_ALL` selects every index; column view's Browser keeps one path, so nothing shows there | views |
| «No seleccionar nada» (Deselect All) | Edit ▸ ⌥ alternate, ⌥⌘A | Clears the selection | Nib; finder-menus.md Edit #12 | same in Fushi | **missing**: item present but disabled (`menus.rs` `DESELECT_ALL`); no handler in `window.rs` | views |
| Next item alphabetically | Tab / ⇧Tab | Selects the next or previous item by name, whatever the sort order | general Finder behaviour ([icon-view.md Keyboard](icon-view.md)) | same in Fushi | **missing** | views |
| Scroll keys | Home, End, Page Up, Page Down (fn-arrows) | Scroll to the top, the bottom or by a page; the selection stays | [KS] Text-editing (Fn-arrows scroll) | same in Fushi | **missing**: no key handler in bk CollectionView, Table or Browser | views |
| Click modifiers and rubber band | ⌘-click toggles; ⇧-click extends; drag from empty space | Builds a selection with the pointer | [SEL] | same in Fushi | **partial**: icon view has all three (`collection.rs` `select`, band); list view ⌘/⇧-click only (`table.rs` l.392, no band); column view one path; gallery plain click | views |
| «Abrir selección» (Open Selection) | ⌘↓ (hidden Go item `cmdOpenWithDownArrow:`) | Opens the selection: a folder in the same window, a document in its app | [KS] Finder; finder-menus.md Go "not shown" | same in Fushi | **missing**: no hidden item or key; ⌘O works (`window.rs` `OPEN`) | views |
| Open and close window | ⌥⌘↓ (hidden `cmdOpenWithOptionDownArrow:`) | Opens the selection and closes the window, as ⌥⌘O | Nib; finder-menus.md Go "not shown" | same in Fushi | **missing** (⌥⌘O `OPEN_AND_CLOSE` is done) | views |
| «Carpeta contenedora» (Enclosing Folder) | Go ▸ ⌘↑; ⌥⌘↑ alternate; ⌃⌘↑ in a new window | Opens the parent folder | [KS] Finder; finder-menus.md Go #3–5 | same in Fushi | **partial**: ⌘↑ and ⌃⌘↑ done (`window.rs`); the ⌥⌘↑ alternate `ENCLOSING_FOLDER_ALONE` has no handler; ⌘↑ does not reselect the folder it came from (Finder's choice not measured) | views |
| Rename with Return | Return with one item selected | Opens the inline editor with the stem selected; Return commits | [REN]; [item-flows.md "Inline rename editor"](item-flows.md) | same in Fushi | **partial**: icon and list view (`rename_action`); column view only through File ▸ Rename (`Browser::editing`), gallery has no editor | views |
| Cancel or commit rename | Escape cancels; a click elsewhere commits | Restores the old name, or keeps the new one | item-flows.md l.155 (not measured) | same in Fushi | **done**: bk `collection.rs` `FieldEditor` (Escape → cancel, focus loss → commit; commit dffe546) | views |
| Click to rename | click the name of the selected item, then wait | Opens the editor without Return | general Finder behaviour, not measured | same in Fushi | **missing**: not found in bk `collection.rs` or `table.rs` | views |
| Type-select | type the first letters of a name | Selects the first item whose name starts with the typed text; the buffer resets after a pause | bin `TTypeSelectController`, `TTypeSelectCollator` (undocumented); icon-view.md Keyboard | same in Fushi | **partial**: icon view done (`collection.rs` `type_select`, 1000 ms reset from ctdesign `components.json` `type-select-ms`); list, column and gallery missing | views |
| Quick Look by key | Space; File ▸ «Vista rápida» ⌘Y | Opens the Quick Look panel on the selection; Space again closes it | [QL]; [KS] Finder | own panel ([linux-integration.md §4](../linux-integration.md)); Sushi `org.gnome.NautilusPreviewer2` exists | **done**: `window.rs` Space handler, `quick_look.rs` | views |
| Full-screen Quick Look | ⌥Space | Opens Quick Look directly in full screen | [MM] (community) | `xdg_toplevel.set_fullscreen` | **missing** | views |
| «Presentación de diapositivas» (Slideshow) | File ▸ ⌥ alternate of Quick Look, ⌥⌘Y | Full-screen slideshow of the selection with play controls | [KS] Finder; finder-menus.md File #24 | same in Fushi | **missing**: the label is set (`window.rs` `SLIDESHOW`), no handler | views |
| Arrows in Quick Look | ← → (↑ ↓) in the panel | Step through the selected items; with one item, they move the window's selection | [QL] | same in Fushi | **done**: `quick_look.rs` `step` sends ±1 to the owner window | views |
| Index sheet | title-bar button «Mostrar hoja de índice»; ⌘Return | Shows the selected items as a grid; the title bar keeps only Close | [QL]; [quick-look.md "Several items"](quick-look.md) | same in Fushi | **missing** | views |
| Zoom in Quick Look | ⌘+ / ⌘− in the panel | Zooms the preview | [QL] | same in Fushi | **missing** | views |
| Icon size by key | hidden View items «Aumentar / Reducir el tamaño de los íconos» ⌘+ / ⌘− (`cmdIncreaseIconSize:`) | Steps the icon size in icon view | Nib; finder-menus.md View "not shown" | same in Fushi | **missing**; the status bar slider is done (`bars.rs`) | views |

### C2. View Options (⌘J), per view and per folder

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Mostrar / Ocultar opciones de visualización» (Show / Hide View Options) | View ▸ ⌘J; background context menu; Action menu | Opens the panel for the front window's folder and view; the title flips to Hide while it is open | [VW]; finder-menus.md View #25; [context-menus.md](context-menus.md) #8 (LMS N35 / N36) | same in Fushi | **missing**: `SHOW_VIEW_OPTIONS` is disabled in the menu bar, the context menu and the Action menu; no panel | views |
| One shared panel | — | One floating panel (286 × 632, titled with the folder) follows the main window and swaps its controls with the view | [icon-view.md "View Options panel"](icon-view.md); [README "AX facts"](README.md) | a BK utility window with a parent (`xdg_toplevel.set_parent` on Wayland) | **missing** | views |
| «Abrir siempre en visualización como …» (Always open in …) | panel checkbox (icon, list, column, gallery) | The folder always opens in this view | [VW]; LMS VO14–VO17 | per-folder store (last row) | **missing**: the view is per-window `use_state` (`window.rs` `mode`) | views |
| «Explorar con visualización como …» (Browse in …) | panel checkbox, enabled with Always open in | Subfolders opened from here use the same view | [VW]; LMS VO18–VO21 | per-folder store | **missing** | views |
| Sort By and Group By popups | panel «Ordenar por:», «Agrupar por:» (no Group By in gallery) | Same choices as the View menu | [icon-view.md "Sort and groups"](icon-view.md); LMS FR11, VO26 | see section 3 | **missing** in the panel; see section 3 | views |
| «Tamaño de íconos:» (Icon size), icon view | slider and «104 × 104» text | Sets icon size, 16–512 pt | icon-view.md; [status-bar.md "Value to icon size"](status-bar.md) | same in Fushi | **partial**: the status bar slider sets it (`bars.rs`); not stored, no panel | views |
| «Espaciado de la cuadrícula:» (Grid spacing) | slider 1–100 | Changes the grid pitch | [icon-view.md "Grid spacing"](icon-view.md) | same in Fushi | **missing**: `views.rs` `grid_pitch` is fixed | views |
| «Tamaño del texto:» (Text size) | popup 10–16 (icon, list, column) | Sets the label font; list rows grow with it | icon-view.md; [list-view.md "Row height by option"](list-view.md) | same in Fushi | **missing** | views |
| «Posición de la etiqueta: Abajo / Derecha» (Label position) | radios, icon view | Puts labels under or right of the icons | [icon-view.md "Label position"](icon-view.md) | same in Fushi | **missing** | views |
| «Mostrar información» (Show item info) | checkbox, icon view | Adds a second line: item count for folders, pixel size for images | [icon-view.md "Show item info"](icon-view.md) | counts from `readdir`; image size from its header | **missing** | views |
| «Mostrar ícono de vista previa» (Show icon preview) | checkbox in all four views | Draws thumbnails instead of type icons | icon-view.md; [column-view.md "View options"](column-view.md) | Thumbnail spec 0.9.0 (linux-integration.md §4) | **missing**: no toggle; on Linux `platform::icon` draws theme icons only | icons |
| «Fondo: Predeterminado / Color / Imagen» (Background) | radios, colour well, picture well; icon view | Draws a colour or picture behind the icons | icon-view.md "View Options panel"; bin `IconViewOptions_BackgroundType`, `…_BackgroundColor`, `…_BackgroundPictureURL` | per-folder store; drawing is pure UI | **missing** | views |
| «Usar como predeterminado» (Use as Defaults) | panel button (icon, list, gallery; not column) | Makes these options the default for every folder in this view without its own | [VW] ("isn't available for Column view"); VOW | Fushi's own defaults in app storage | **missing** | views |
| «Mostrar columnas:» (Show Columns), list view | checkboxes: Date Modified, Date Created, Date Last Opened, Date Added, Size, Kind, Version, Comments, Tags; iCloud Status, Last Modified By, Shared By | Shows or hides list columns; Name cannot be hidden | [list-view.md "Available columns"](list-view.md) | Created: `statx` birth time; Last Opened: no reliable atime, use `recently-used.xbel`; Date Added: no Linux source; Comments `user.xdg.comment`, Tags `user.xdg.tags` (linux-integration.md §8); iCloud columns: **Apple-only, omit** | **partial**: Name, Date Modified, Size, Kind only (`views.rs` `list_view`); the header menu toggles those four and even hides Name (bk `table.rs` `toggle_column`); not stored | views |
| «Tamaño de íconos:» (Icon size), list view | radios small (16) / large (32) | Sets list icons and row height (20 or 36 pt) | list-view.md "Row height by option" | same in Fushi | **missing** | views |
| «Usar fechas relativas» (Use relative dates) | checkbox, list view | Writes «hoy» / «ayer» instead of the date | [list-view.md "Date formats"](list-view.md); bin `setUseRelativeDates:` | same in Fushi | **partial**: relative words always on (`format.rs` `date_modified`, commit 7e0039c); no toggle | views |
| «Calcular todos los tamaños» (Calculate all sizes) | checkbox, list view | Shows each folder's total size instead of «--» | list-view.md defaults `calculateAllSizes`; bin `ListViewOptions_CalculateAllSizes` | a walk on a worker thread (`info.rs` `measure` exists) | **missing**: folders always «--» | views |
| «Mostrar íconos» (Show icons), column view | checkbox | Hides row icons; names move left | column-view.md "View options" (VOW `203`) | same in Fushi | **missing** | views |
| «Mostrar columna de vista previa» (Show preview column), column view | checkbox | Adds or drops the preview column for a selected file | column-view.md (VOW `207`) | same in Fushi | **missing**: preview always on (`views.rs` `column_view`) | views |
| «Ajustar tamaño de columnas al nombre de los archivos» (Resize columns to fit filenames) | checkbox, column view; key `_FXEnableColumnAutoSizing` | Each column takes its longest name's width, up to a cap | column-view.md; `defaults read` key on this Mac; bin (undocumented) | same in Fushi | **missing**: fixed 245 pt (`BROWSER_COLUMN_WIDTH`) | views |
| Column options are global | — | Column view options live in `StandardViewOptions > ColumnViewOptions`, not per folder | column-view.md | app storage | **missing** (nothing stored) | views |
| «Tamaño de miniatura:» (Thumbnail size), gallery | radios | Sets the strip's thumbnail size | [gallery-view.md "Thumbnail sizes"](gallery-view.md) | same in Fushi | **missing**: fixed 48 pt (`THUMBNAIL`) | views |
| «Mostrar columna de vista previa», gallery | checkbox; same as View ▸ Show Preview | Adds the metadata pane on the right | [gallery-view.md "Preview pane"](gallery-view.md); key `GalleryViewOptions > ShowPreviewPane` | same in Fushi | **missing** | views |
| «Mostrar nombre de archivo» (Show filename), gallery | checkbox | Writes names under the thumbnails | [VW]; [gallery-view.md "Filenames under thumbnails"](gallery-view.md) | same in Fushi | **missing** | views |
| Per-folder view storage | automatic | Finder keeps each folder's view, options and icon positions in that folder's `.DS_Store`; defaults sit in `com.apple.finder` `StandardViewSettings`, `FK_StandardViewSettings`, `StandardViewOptions`, `FXPreferredViewStyle`, and per-place sets (`ComputerViewSettings`, `TrashViewSettings`, `SearchViewSettings`, `ICloudViewSettings`) | `defaults read com.apple.finder` key names; [list-view.md "Columns in a new folder"](list-view.md) | GVfs metadata: `metadata::` attributes kept by gvfsd-metadata. Nautilus keys `nautilus-icon-view-sort-by`, `nautilus-icon-view-sort-reversed`, `nautilus-list-view-sort-column`, `nautilus-list-view-sort-reversed`, `nautilus-list-view-visible-columns`, `nautilus-list-view-column-order` ([nautilus-metadata.h](https://github.com/GNOME/nautilus/blob/main/src/nautilus-metadata.h)); Thunar `metadata::thunar-view-type`, `thunar-sort-column` with "Remember view settings for each folder" ([Thunar preferences](https://docs.xfce.org/xfce/thunar/preferences)); Dolphin writes `.directory`. Fushi has no GIO, so it needs a store of its own keyed by path or gvfsd-metadata's D-Bus API; it must not write files into user folders | **missing**: view, sort, groups and icon size are per-window `use_state` (`window.rs` l.105–120) and are lost on close | views (store: Linux) |
| Downloads defaults | automatic | Downloads opens in list view sorted by Date Added (`FK_DefaultListViewSettings`, `DownloadsFolderListViewSettingsVersion`) | list-view.md "Columns in a new folder" (inferred) | no Date Added on Linux; Date Modified instead | **missing** | views |

### C3. Sort, arrange and group

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Ordenar por» (Sort By) | View ▸ Sort By ▸ None ⌃⌥⌘0, Snap to Grid, Name ⌃⌥⌘1, Kind ⌃⌥⌘2, Date Last Opened ⌃⌥⌘3, Date Added ⌃⌥⌘4, Date Modified ⌃⌥⌘5, Date Created, Size ⌃⌥⌘6, Tags ⌃⌥⌘7; panel popup | Orders the items in every view; kept per folder | [SORT]; icon-view.md "Sort and groups" (`ArrangeByMenu.strings`) | Last Opened from `recently-used.xbel`; Date Added: none; Tags from `user.xdg.tags` | **partial**: Name, Kind, Date Modified, Size with their shortcuts (`views.rs` `SORT_MENU`); the other four are disabled; no None, Snap to Grid or ⌃⌥⌘0 | views |
| «Ninguno» / «Alinear con cuadrícula» (None / Snap to Grid) | Sort By ▸ None, ▸ Snap to Grid | Icons stay where they are dropped; Snap to Grid snaps each drop to the grid | [icon-view.md "Two layout modes"](icon-view.md) | icon positions in the per-folder store | **missing**: arranged grid only (bk `CollectionView` wraps) | views |
| «Agrupar por» (Group By) | View ▸ Group By ▸ None, Name ⌃⌘1, Kind ⌃⌘2, Application, Date Last Opened ⌃⌘3, Date Added ⌃⌘4, Date Modified ⌃⌘5, Date Created, Size ⌃⌘6, Tags ⌃⌘7; toolbar Group button; panel popup | Splits the view into titled groups; the sort applies inside each group | finder-menus.md View #7; [SORT] ("click the Group button") | Application = the default app from `mimeapps.list` (linux-integration.md §5) | **partial**: Kind only, from the toolbar menu (`toolbar.rs` `group_items`, the rest disabled); the View menu has no Group By submenu | views |
| «Usar grupos» (Use Groups) | View ▸ ⌃⌘0; Action menu | Turns grouping on and off | finder-menus.md View #6 | same in Fushi | **partial**: toggles Kind groups (`window.rs` `USE_GROUPS`); headers show in icon view only; list view sorts by group without header rows | views |
| «Ordenar grupos por» (Sort Groups By) | hold ⌥ on View: alternate of Group By; with groups off a plain Sort By | Sorts inside the groups | finder-menus.md View #8 (not verified with groups off) | same in Fushi | **partial**: always a plain Sort By (`menus.rs` `sort_items`) | views |
| «Mostrar todo (n)» / «Mostrar menos» (Show All / Show Less) | group header button `groupDisclosureButton` | A group shows one row that scrolls sideways; the button shows all its rows; it works only in the key window | [icon-view.md "Groups in icon view"](icon-view.md); LMS GV_ALL_V1, GV6 | same in Fushi | **missing**: bk `collection.rs` `sectioned` wraps every row and has no button | views |
| Kind group order and titles | — | Folders, Applications, Documents, Images, Movies, Music… | icon-view.md (LMS `GROUP_*`) | MIME top-level types | **done**: `views.rs` `kind_group` with a test | views |
| «Alinear» (Clean Up) | View ▸ Clean Up (icon view, Sort By None) | Moves icons to the nearest grid points | [SORT]; LMS N169.3 | same in Fushi | **missing**: item disabled, no handler | views |
| «Alinear selección» (Clean Up Selection) | ⌥ alternate of Clean Up | Cleans up the selected icons only | LMS N169.3.1; finder-menus.md View #10 | same in Fushi | **missing** | views |
| «Alinear por» (Clean Up By) | View ▸ Clean Up By ▸ Name ⌥⌘1, Kind ⌥⌘2, Date Modified ⌥⌘5, Date Created, Size ⌥⌘6, Tags ⌥⌘7; hidden Last Opened ⌥⌘3, Date Added ⌥⌘4 | Sorts the icons into grid order once and leaves Sort By at None | [SORT]; finder-menus.md View #11 and "not shown" | same in Fushi | **missing**: submenu present and disabled (`menus.rs` `CLEAN_UP_BY`, commit 4bef197) | views |
| «Conservar las carpetas en la parte superior» (Keep folders on top) | Settings ▸ Advanced ▸ "In windows when sorting by name" / "On Desktop"; keys `_FXSortFoldersFirst`, `_FXSortFoldersFirstOnDesktop` | Lists folders before files when sorted by name | [SORT]; `Localizable.strings` "Keep folders on top:"; bin (undocumented; the community writes `defaults write com.apple.finder _FXSortFoldersFirst -bool true`) | same in Fushi (Nautilus and Dolphin have the same option) | **done** for windows: `settings.rs` `folders_on_top`, applied in `window.rs` items memo | views |
| Header click to sort and reverse | click a list column header | First click: Name and Kind ascending, dates and Size descending; a second click reverses; the chevron shows the direction | [SORT]; [list-view.md "Header click"](list-view.md) | same in Fushi | **done**: bk `table.rs` `next_sort`, `views.rs` `descending_first` | views |
| Resize list columns | drag the line between headers; double-click it to fit the names | Changes one column's width | [SORT] ("Columns") | same in Fushi | **partial**: drag done (bk `table.rs` resize handle); double-click fit missing; widths not stored | views |
| Reorder list columns | drag a header sideways | Moves the column; Name stays first | general NSTableView behaviour, not on an Apple page | Nautilus `nautilus-list-view-column-order` | **missing** | views |
| Column chooser on the header | ⌃-click / right-click a header | A checklist of columns to show or hide | [VW]; [SORT] | same in Fushi | **partial**: bk `table.rs` header menu with the four columns; Name can be hidden, unlike Finder | views |
| Resize column-view columns | drag the grip at a divider's foot; ⌥-drag resizes all; double-click fits | Changes column widths | [SORT] (double-click divider); column-view.md (not measured) | same in Fushi | **missing**: bk `Browser` has no grip | views |

### C4. Panels: Get Info, Inspector, Preview pane, Quick Look

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Obtener información» (Get Info) | File ▸ ⌘I; context menu; Action menu; with nothing selected, the window's folder | Opens one Info window per selected item | [GI]; [get-info.md](get-info.md) | linux-integration.md §10 | **done**: `window.rs` `get_info`, `info.rs` `InfoWindow` | file-ops |
| Info header | — | Icon, name, size, Modified date, and a tag field «Agregar etiquetas…» | [get-info.md "Header"](get-info.md) | tags from `user.xdg.tags` | **partial**: icon, name, size and date (`info.rs`); no tag field | file-ops |
| General section | — | Kind, Size (bytes and on disk; item count), Where, Created, Modified, Version for apps | [get-info.md "General"](get-info.md) | `statx`, `statvfs`; app version has no Desktop Entry key | **partial**: rows done (`info.rs`); no Version row | file-ops |
| «Nombre y extensión:» (Name & Extension) | text field; checkbox «Ocultar extensión» (Hide extension) | Renames the item; hides its extension | get-info.md "Other sections" | `rename(2)`; Hide extension: **Apple-only, omit** (linux-integration.md §10) | **partial**: shows the name as static text | file-ops |
| «Comentarios:» (Comments) | text area | Stores a comment that Spotlight indexes | get-info.md "Other sections" | `user.xdg.comment` (linux-integration.md §8) | **done**: `info.rs` field over `tags::comment` | file-ops |
| «Abrir con:» and «Cambiar todo…» (Open with, Change All…) | popup and button, documents only | Picks the app for this file; Change All makes it the type's default | get-info.md "Open with"; [Apple: change the app that opens files](https://support.apple.com/guide/mac-help/mh35597/mac) (from search results) | `mimeapps.list` `[Default Applications]`; no per-file choice (linux-integration.md §10) | **missing** in Info; File ▸ Open With is done (`window.rs` `open_with_items`) | file-ops |
| «Vista previa:» (Preview) | section | Quick Look preview of the item | get-info.md "Other sections" | Fushi's Quick Look renderer | **missing** | file-ops |
| «Más información:» (More Info) | section | Spotlight rows: Last opened, content dates, Dimensions, Resolution | get-info.md "Other sections" | image header parse; LocalSearch through TinySPARQL is optional (linux-integration.md §9) | **missing** | file-ops |
| «Compartir y permisos:» (Sharing & Permissions) | lock (authenticate), privilege popups, + / −, action menu (Apply to enclosed items…, Make owner, Revert changes) | Shows and edits owner, group and everyone access | [PERM]; [get-info.md "Sharing & Permissions"](get-info.md) | `chmod`, group change; ACLs shown, not edited (linux-integration.md §10) | **partial**: summary line and read-only table (`info.rs`); no lock, popups, + / − or action menu | file-ops |
| «Bloqueado» (Locked) | General checkbox | Protects the item from changes and trashing | [LOCK] | **Apple-only, omit** (linux-integration.md §10; `chattr +i` needs root) | **missing** (omitted by design) | file-ops |
| «Plantilla» (Stationery pad) | General checkbox, documents | Opening the file opens a copy | [TPL] | **Apple-only, omit** (the nearest Linux idea is `XDG_TEMPLATES_DIR`) | **missing** (omitted by design) | file-ops |
| Custom icon | select the header icon, then Edit ▸ Paste; Edit ▸ Cut or Delete removes it | Sets or removes a custom icon | [ICON] | GVfs `metadata::custom-icon` (Nautilus key `custom-icon` in nautilus-metadata.h) | **missing** | file-ops |
| Section state is remembered | toggle a section | Later Info windows open with the same sections expanded (`FXInfoPanesExpanded`) | get-info.md "Sections" | app storage | **missing**: fixed defaults, not stored | file-ops |
| Several items | ⌘I with several selected | One Info window per item | get-info.md | same in Fushi | **done**: `window.rs` `get_info` | file-ops |
| «Obtener resumen de información» (Get Summary Info) | File ▸ ⌃ alternate, ⌃⌘I | One window for all: count, kinds, total size, common Where, date ranges | [get-info.md "Summary window"](get-info.md) | same in Fushi | **done**: `info.rs` `SummaryWindow` (commit e688c23); live update not measured | file-ops |
| «Mostrar inspector» (Show Inspector) | File ▸ ⌥ alternate, ⌥⌘I; the item then reads «Ocultar inspector» | One floating Info window that follows the front window's selection, hides while Finder is inactive and stores `InspectorWindow.Location` | [get-info.md "Inspector"](get-info.md); [KS] Text-editing | BK floating window with a parent | **partial** (a673125): one Info window follows the selection, shows a summary for several items and the folder when nothing is selected, and the item reads «Ocultar inspector»; hiding while Fushi is inactive and the saved position not checked | file-ops |
| «Mostrar / Ocultar vista previa» (Show / Hide Preview) | View ▸ ⇧⌘P (FV23 / FV22) | Adds the preview pane on the right in icon, list and gallery views | [KS] Finder; [PP]; gallery-view.md "Preview pane" | same in Fushi | **missing**: `TOGGLE_PREVIEW` disabled, no handler | views |
| Preview pane and preview column content | — | Large preview, name, kind and size, «Información» rows (Created, Modified, Last opened; «Mostrar más» adds image rows), tag field, Quick Actions; keys `PreviewPaneInfoExpanded`, `PreviewPaneGalleryWidth` | [column-view.md "Preview column"](column-view.md); `defaults read` key names | `statx`; image header | **partial**, column view only: icon, name, kind and size, modified (`views.rs` `preview`); no info rows, Show More, tags or Quick Actions | views |
| «Mostrar opciones de vista previa» (Show Preview Options) | View ▸ item (LMS N208) | Per-type checkboxes for the metadata rows, and Show Quick Actions | [PP] | app storage | **missing**: disabled in `menus.rs` | views |
| Quick Actions | buttons at the foot of the pane; context menu «Acciones rápidas ▸» (QK1); «Más…» (QK8) | Rotate Left (⌥ Rotate Right), Markup, Create PDF, Convert Image, Remove Background; Trim for audio and video | [QA]; column-view.md "Quick Actions by file type"; context-menus.md "Quick Actions submenu" | Rotate and Convert Image through Skia in Fushi; Create PDF through Skia's PDF backend (not checked); Markup and Remove Background: **Apple-only, omit**; Trim needs a media stack (omit in v1) | **missing** | views |
| «Personalizar…» (Customize…) | Más… ▸ Customize (LMS N274) | Opens System Settings ▸ Extensions to choose Finder actions | [QA] | KDE service menus or Nautilus scripts (linux-integration.md §13) | **missing** | Linux |
| Quick Look panel | Space, ⌘Y | One floating panel for all windows; it becomes key, shows the last selected item first and follows the key window's selection; size fits the item | [QL]; [quick-look.md "Window", "Size per item type"](quick-look.md) | own panel (linux-integration.md §4) | **partial**: singleton that follows its owner window, last item first (`quick_look.rs`); fixed 594 × 328 (`main.rs`), not sized per item | views |
| Quick Look content | — | Text in Menlo 11, images at their size, PDF pages with a thumbnail column, audio and video player, the generic icon layout | quick-look.md "Size per item type" | thumbnailers for other types (linux-integration.md §4) | **partial**: text up to 256 KiB, images drawn at 256 pt, generic layout (`quick_look.rs`); no PDF, audio or video | icons |
| Quick Look title bar | Close, Full Screen, Back/Forward segment, index sheet, Markup, Rotate (⌥ Rotate Right), Share, «Abrir con <app>» | Controls per item type | [QL]; [quick-look.md "Title bar"](quick-look.md) | Open with: `mimeapps.list` default; Share: Email portal and Copy (linux-integration.md §12); full screen `xdg_toplevel.set_fullscreen`; Markup: **Apple-only, omit** | **missing**: the panel draws content only | views |
| Close Quick Look | Space again, Escape, Close button | Closes the panel | [QL]; quick-look.md "Closing" | same in Fushi | **done**: `quick_look.rs` (Escape and Space) | views |
| Quick Look zoom animation | open and close | The panel grows out of the item's icon and shrinks back | quick-look.md "Open and close animation" (not measured) | same in Fushi | **missing** | views |
| Copy Subject, Live Photos | ⌃-click an image in Quick Look ▸ Copy Subject | Copies the photo's subject without its background | [QL] | **Apple-only, omit** | **missing** (omit) | views |
| «Mostrar contenido del paquete» (Show Package Contents) | context menu on a bundle (LMS N158, `cmdShowPackageContents:`) | Browses inside an app or other bundle as a folder | [context-menus.md](context-menus.md) app row; finder-menus.md File "not shown" | Linux has no bundles (`platform::is_package` is false there); keep it for the macOS test build | **partial**: handler in `window.rs` (commit e688c23); the item is not in `views.rs` `context_menu` | views |

## Part D. Search, Smart Folders, tags, services, archives, servers and file operations

Fushi status as of `5d41de3` (working tree with uncommitted menu-icon edits in `src/menus.rs`; nothing in this area changed there). Finder: macOS 27.2.1, es-419. Read only: no Finder scripting, only resource files, the binary, `defaults read` and Apple's pages.

Short names for sources used in the tables:

- **LM** = `Finder.app/Contents/Resources/{en,es_419}.lproj/LocalizableMerged.strings`, followed by the key.
- **nib X** = `Finder.app/Contents/Resources/Base.lproj/X.nib` (`strings -a`), with `es_419.lproj/X.strings` for the Spanish.
- **bin** = `strings -a Finder.app/Contents/MacOS/Finder` (marked **undocumented** when the key appears nowhere else).
- **KS** = [Mac keyboard shortcuts, Finder and system](https://support.apple.com/en-us/102650).
- **LI §n** = [docs/linux-integration.md](../linux-integration.md) section n; **IF** = [docs/finder-behavior/item-flows.md](item-flows.md); **CM** = [docs/finder-behavior/context-menus.md](context-menus.md); **FM** = [docs/finder-menus.md](../finder-menus.md).

### D1. Search

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Buscar» (Search) | Edit ▸ Search ⌘F; click the toolbar magnifier | Opens the toolbar search field, focused, and starts a search in the window | FM §3 row 16; KS "Command-F" | same in Fushi (UI); engine below | **partial**: the field grows open (7e6ee9a, `toolbar.rs` `ToolbarSearch`), but typed text is never used: `search` in `window.rs:117` has no reader, so nothing is searched | chrome |
| «Buscar por nombre…» (Search by Name…) | ⌃⇧⌘F, ⌃⇧ alternate of Search | Starts a search limited to file names | FM §3 row 17 | name match in the walk (LI §9 v1) | **missing**: `SEARCH_BY_NAME` disabled, no arm in `window.rs` | chrome |
| «Colocar cursor en campo de búsqueda» (Set Focus to Search Field) | ⌥⌘F (hidden menu item) | Moves the focus into the window's search field | FM §3 "Not shown" (`cmdSetFocusToSearchField:`) | same in Fushi | **missing** (not in `menus.rs`) | chrome |
| Finder search window | ⌥⌘Space, system-wide (System Settings ▸ Keyboard ▸ Shortcuts ▸ Spotlight) | Opens a new Finder window already searching "This Mac" | KS ("Option–Command–Space bar") | global shortcut through the compositor or `org.freedesktop.portal.GlobalShortcuts`; Malaysia's own key bindings | **missing** | Linux |
| Live results while typing | typing in the field | Replaces the view with results that update as you type; window title «Buscando en “^0”» (Searching “^0”, FF31), status «Buscando…» (SB3) | LM FF31, SB3, SB37 | worker walk streaming results (LI §9 v1); LocalSearch `Query` with `fts:match` (LI §9 v2, [N-search-localsearch](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-search-engine-localsearch.c)) | **partial**: typed text lists This Mac's matches in place of the folder, streamed as found (`platform::search`: LocalSearch, then a walk; Spotlight on macOS); no «Buscando…» status or window title | Linux (engine), views (results) |
| Results view style | `FXPreferredSearchViewStyle` (`Nlsv` = list here), `SearchViewSettings` | Search results open in their own remembered view, list by default | `defaults read com.apple.finder FXPreferredSearchViewStyle`; bin | same in Fushi | **missing** | views |
| Scope bar: «Esta Mac» / “current folder” / «Compartido» | buttons under the toolbar while searching: This Mac (FF22), «Buscar en “^1”» (FF20.3), Shared (SD11.4); Network «Red» (FF22.1), Server Volumes (FF22.2) | Chooses where the search runs; the current folder button names the folder | LM FF20–FF28; nib SearchScopeSlice ("Search:", "Save") | This Mac → home walk or LocalSearch's indexed roots; current folder → walk from it; Shared → **Apple-only, omit** (iCloud) | **missing** | chrome |
| Default scope setting «Al realizar una búsqueda:» | Finder ▸ Settings ▸ Advanced: «Buscar en esta Mac» / «Buscar en la carpeta actual» / «Usar alcance de la búsqueda anterior»; `defaults write com.apple.finder FXDefaultSearchScope -string SCev\|SCcf\|SCsp` | Picks the scope a new search starts in; the previous one is kept in `FXLastSearchScope` (`SCcf` here) | nib PreferencesWindow; [macos-defaults.com FXDefaultSearchScope](https://macos-defaults.com/finder/fxdefaultsearchscope.html) (community); bin `FXLastSearchScope` | Fushi's own setting (`use_app_storage`) | **missing**: `settings.rs` Advanced has only the Trash warning and folders-on-top | chrome |
| Search suggestions and tokens | menu under the field while typing; Return or click turns a suggestion into a token (Name matches, Kinds, Tags, Dates…) | Narrows the search to one attribute; a tag name or color offers a tag token | [Use tags](https://support.apple.com/guide/mac-help/tag-files-and-folders-mchlp15236/mac) ("type a tag's color or name… pick it from suggestions"); token titles not in Finder's tables | BK `TokenField` (`crates/bk/src/token_field.rs`) for the tokens; suggestions from Fushi's kinds and tags | **missing**: `ToolbarSearch` has no tokens or suggestion menu | chrome |
| Spotlight keywords | type `kind:images`, `kind:pdf`, `tag:`, `name:`, `author:`, `from:`, `to:`, `title:`, `contains:`, `created:`, `modified:`, `date:` with `<` `<=` | Filters by kind, tag, name or date inside the query text | [Narrow your search results](https://support.apple.com/guide/mac-help/narrow-search-results-in-finder-mh15155/mac) | Fushi parses the prefixes; `kind:` maps to MIME families (LI §3), `tag:` to `user.xdg.tags` | **missing** | Linux |
| Boolean operators | `AND`, `OR`, `NOT`, `-word` (AND NOT) | Combines words in the query | same page | same in Fushi (query parser); SPARQL `fts:match` takes AND/OR natively | **missing** | Linux |
| Criteria rows (+ / −) | + button right of the scope bar; − removes a row | Adds a rule row: attribute pop-up (Kind, Last opened date, Last modified date, Created date, Name, Contents, Other…), operator, value; all rows must match | same page; LM `SlicesAttributeNameOverrides` (kMDItemDisplayName Name, kMDItemTextContent Contents, kMDItemLastUsedDate Last opened date…) | rows become walk filters (name, kind, mtime/btime via `statx`, size); Contents needs LocalSearch | **missing** | chrome (rows), Linux (matching) |
| Criteria operators and values | operator pop-ups of each row | Kind is Any/Application/Archive/Document/Executable/Folder/Image (All, BMP, GIF, HEIC, JPEG, PNG, TIFF)/Movie/Music/PDF/Presentation/Text (Plain, Rich, HTML, XML, Source Code)/Other; text: matches, contains, begins with, ends with, is, is not; dates: within last N days/weeks/months/years, exactly, before, after, today, yesterday, this week/month/year; sizes in KB/MB/GB | `en.lproj/SlicesStrings.strings` (full grammar) | same in Fushi; kinds from shared-mime-info supertypes | **missing** | chrome |
| Any / All / None groups | ⌥-click + (the button turns into "…") | Adds a nested group «Any/All/None of the following are true» | same page ("Hold Option and click…"); SlicesStrings `%[Any]@ of the following are true` | same in Fushi | **missing** | chrome |
| Other… attribute sheet | first pop-up ▸ «Otro…» | Sheet «Selecciona un atributo de búsqueda:» with Attribute, Description, In menu columns and a filter field; ticking In menu adds it to the pop-up | nib SearchCriteriaSheet; LM RV_OTHER_ATTRIBUTE_SLICE_MENU | list Fushi's own attributes (no Spotlight importers) | **missing** | chrome |
| Visibility, System files, Raw query rows | Other… ▸ File visibility (Visible / Invisible / Visible or Invisible), System files (are/aren't included), Spotlight items, Raw query | Includes hidden or system files; Raw query takes a Spotlight predicate | SlicesStrings; LM RV_SYSTEM_FILES_SLICE_NAME, RV_RAW_QUERY_SLICE_NAME, RV_SPOTLIGHT_ITEMS_SLICE_NAME | visibility and system files: dot entries and `/usr` etc. in the walk; Spotlight items (mail, contacts) and Raw query **Apple-only, omit** | **missing** | Linux |

### D2. Smart Folders and Recents

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Nueva carpeta inteligente» (New Smart Folder) | File ▸ New Smart Folder; ⌥⌘N per KS (the macOS 27 menu shows no shortcut, FM §2 row 4) | Opens a window titled «Nueva carpeta inteligente» (FF32) with the criteria bar and a Save button | [Create or change a Smart Folder](https://support.apple.com/guide/mac-help/create-or-change-a-smart-folder-on-mac-mchlp2804/mac); KS | same in Fushi | **missing**: `NEW_SMART_FOLDER` disabled, no arm | chrome |
| «Guardar» a search as a Smart Folder | Save in the scope bar | Save sheet «Especifica un nombre y una ubicación para la carpeta inteligente» (FF47) with «Agregar a la barra lateral» (Add To Sidebar, on) | same page; nib NavSaveSearch; LM FF47 | Fushi writes its own saved-search file and a sidebar row; Dolphin instead adds the search URL to Places (`slotSaveSearch` → `addPlace`, [dolphin src/search/bar.cpp](https://github.com/KDE/dolphin/blob/master/src/search/bar.cpp)); Nautilus has no saved searches | **missing** | chrome |
| `.savedSearch` file | written by Save; default folder `~/Library/Saved Searches` (community; not verified) | A plist: `RawQuery`, `RawQueryDict`, `SearchCriteria` { `FXCriteriaSlices` (rows), `FXScope` (OSType int, 1396925814 = 'SCev'), `FXScopeArrayOfPaths`, `CurrentFolderPath`, `AnyAttributeContains` }, `CompatibleVersion` 1; the folder lists its live results | `plutil -p Finder.app/…/MyLibraries/myDocuments.cannedSearch/Resources/search.savedSearch`; bin `.savedSearch` | Fushi's own TOML/plist with the same fields (rows + scope + paths); evaluated by the search engine | **missing** | Linux |
| «Mostrar criterios de búsqueda» (Show Search Criteria) | Action menu (or context menu) of an open Smart Folder; title flips to «Ocultar…» (N169.9) | Shows the criteria rows so the folder can be edited and saved again | Smart Folder page; LM N169.8 / N169.9, AXSB11 | same in Fushi | **missing** | chrome |
| Unsaved-changes prompt | closing a changed search or Smart Folder | «¿Quieres guardar esta carpeta inteligente?» (FF62) with «Si no guardas, se perderán…» (FF45 / FF46) | LM FF45, FF46, FF62 | same in Fushi | **missing** | chrome |
| Recents «Recientes» as a canned search | sidebar Recents; Go ▸ Recents ⇧⌘F | A built-in Smart Folder: `(kMDItemLastUsedDate = "*") && (content tree public.content \|\| com.microsoft.* \|\| public.archive)`, scope `kMDQueryScopeMyFiles`, files only | `myDocuments.cannedSearch` (above); FM §5 row 8 | `recently-used.xbel` (LI §1 Recents) | **partial**: `sidebar::RECENTS` + `platform::recents()` on a worker (c29f47a); the macOS body also lists folders, which Finder's does not (file-ops notes round 2); its view settings (`RecentsArrangeGroupViewBy`, bin) not kept | Linux |
| «Compartido» (Shared) canned search | Go ▸ Shared ⇧⌘S | iCloud shared documents (`SharedDocuments.cannedSearch`) | FM §5 row 18; bin | **Apple-only, omit** | omitted | — |

### D3. Tags

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Seven color tags | built in: «Rojo, Naranja, Amarillo, Verde, Azul, Morado, Gris» (Red, Orange, Yellow, Green, Blue, Purple, Gray) | Each color is a tag with a color index (TG_COLOR_6, 7, 5, 2, 4, 3, 1; 0 = «Sin color»); `FavoriteTagNames` lists them with a leading empty entry | LM TG_COLOR_0–7; `defaults read com.apple.finder FavoriteTagNames`; CM "Tags row" (dot colors) | tag names in `user.xdg.tags`; colors per name in Fushi's config (LI §8) | **missing** | file-ops |
| Custom tags | type a new name in any tag field: «Crear etiqueta nueva “^0”» (TG2) | Creates a named tag, optionally with a color; default extra names Work / Home / Important exist in the tables (TG_DEFAULT_1–3) | LM TG2, TG_DEFAULT_*; [Use tags](https://support.apple.com/guide/mac-help/tag-files-and-folders-mchlp15236/mac) | `user.xdg.tags` (comma-separated, as KDE, [K-usermetadata](https://invent.kde.org/frameworks/kfilemetadata/-/blob/master/src/usermetadata.cpp)) | **missing** | file-ops |
| Tag storage | file system | Finder stores an item's tags in the xattr `com.apple.metadata:_kMDItemUserTags` (binary plist array of "Name\nColorIndex"); Spotlight indexes `kMDItemUserTags` | bin `(kMDItemUserTags=*)`; xattr layout from community references (not verified here) | `user.xdg.tags`; not in the freedesktop Common Extended Attributes page, which defines only `user.xdg.comment` and origin keys ([CEA](https://wiki.freedesktop.org/CommonExtendedAttributes/)); GNOME/Nautilus has no tags, only Starred in its own database ([N-tag-manager](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-tag-manager.c)) | **missing**: `sidebar.rs:116` `shortcut:` notes the storage is missing; nothing reads xattrs | Linux |
| Tag row in File menu | File ▸ (7 dots) + «Etiquetas…» | A dot adds that tag to the selection, or removes it if every item has it (TG5 «Agregar “^0”» / N160.1 «Eliminar etiqueta “^0”»); Tags… opens the editor | FM §2 row 39 (`cmdSetLabel:`, `cmdEditTags:`) | same in Fushi; BK palette gap ([barrierkit-gaps.md](../barrierkit-gaps.md) "Tag-dot row") | **partial**: the dot row toggles tags with Finder's Add / Remove Tag titles (`window.rs`, `tags.rs`); `EDIT_TAGS` still disabled | file-ops |
| Tag row in the context menu | Control-click an item | Same 7 favorite dots and «Etiquetas…» (49 pt custom row) | CM "Tags row" | same in Fushi | **missing**: `views.rs` `context_menu` has no tag row | views |
| «Editar etiquetas» toolbar item and tag editor | toolbar Tag button; Tags…; Action menu | Popover «Asignar etiquetas a “^1”» / «…a ^0 elementos» (TG11) with a token field, favorites list and «Mostrar todo…» (TG1); Delete removes a token | LM TG11, TG1; nib TaggingPopoverContentView, TagEditorView, TagSuggestionsView | BK `TokenField` + a popover | **partial**: the button is drawn (`toolbar.rs:114`) and does nothing | file-ops |
| Keyboard tagging | ⌃1–⌃7 toggle favorite tag n; ⌃0 removes all tags | Toggles tags on the selection without a menu | [Use tags](https://support.apple.com/guide/mac-help/tag-files-and-folders-mchlp15236/mac) | same in Fushi | **missing** | file-ops |
| Tags in Get Info | Get Info header field «Agregar etiquetas…» | Shows and edits the item's tags | nib InfoWindowTaggingHeaderView | same in Fushi | **missing** (`info.rs` has no tag field; file-ops notes round 2) | file-ops |
| Drag onto a sidebar tag | drag items onto a tag row | Adds that tag to the dragged items | [Use tags](https://support.apple.com/guide/mac-help/tag-files-and-folders-mchlp15236/mac) (Get Info and sidebar-drag paths are not on that page; behavior from Finder use) | needs `CollectionView` drag (barrierkit-gaps "drag and drop") | **missing** | chrome |
| Sidebar Tags section | sidebar «Etiquetas»; «Todas las etiquetas…» (SD10) at the end; `SidebarTagsSctionDisclosedState`, `FXSidebarShowLessTagCount` (bin, **undocumented**) | Lists the tags chosen in Settings; clicking one shows every item with that tag (a tag search) | LM SD8.3, SD10, SD18 «Etiquetas recientes»; [finder-window.md](../finder-window.md) row 19 | the tag search walks `user.xdg.tags` (LI §8) | **partial**: section drawn folded and empty (`sidebar.rs:117`) | chrome |
| Settings ▸ Tags | Finder ▸ Settings ▸ Tags tab | «Mostrar estas etiquetas en la barra lateral:» checkboxes; rename, recolor, + / − (delete: «¿Quieres eliminar la etiqueta “^1” y borrarla de ^0 elementos?», TG13, button «Eliminar etiqueta», TG14 can't undo); «Etiquetas favoritas» strip: drag up to 7 tags for the menus | nib PreferencesWindow; LM TG4, TG8–TG16, PW34–PW42 (rename/delete progress) | same in Fushi; delete/rename rewrite every tagged file's xattr (walk) | **missing**: `settings.rs` has General, Sidebar, Advanced only | chrome |
| «Teñir las carpetas según las etiquetas» (Tint folders based on tags) | Settings ▸ Tags checkbox; `AppleDisableTagBasedIconTinting` (bin, **undocumented**) | Folder icons take the color of their tag (macOS 26+) | nib PreferencesWindow `TintFoldersBasedOnTags` | same in Fushi (icon tint) | **missing** | icons |
| Tags column, sort and group | list view Tags column; View ▸ Sort By ▸ Tags ⌃⌥⌘7; Group By ▸ Tags | Shows tag dots per row and orders by tag | [finder-window.md](../finder-window.md) (ListView.nib columns); [Use tags](https://support.apple.com/guide/mac-help/tag-files-and-folders-mchlp15236/mac) | same in Fushi | **partial**: Sort By ▸ Tags item exists (`menus.rs` `SORT_BY_TAGS`), no tag data, no column; Group By Tags disabled (`toolbar.rs:186`) | views |
| Tag Undo | ⌘Z after tagging | «Deshacer adición de etiqueta “^0”», «…eliminación de etiqueta “^0”», «…eliminación de todas las etiquetas», «Deshacer edición de etiquetas», «…establecer color de la etiqueta a ^0» | LM N68–N79.2 | add `Change::Tags` to `ops::Step` | **missing** | file-ops |

### D4. Services and Quick Actions

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| Finder ▸ «Servicios» | app menu | System-wide services for the frontmost selection, ending in «Configuración de los servicios…» | FM §1 row 8 | Linux has no system Services menu (LI §13) | **partial**: macOS only, AppKit adds it (barrierkit-gaps "Done in BK", app menu row); nothing on Linux | Linux |
| Context menu «Servicios ▸» | Control-click item, folder background or path bar item | Services that accept the selection's type, sorted by title (Set Desktop Picture for images; New Terminal at Folder for folders) | CM "Services submenu" | Dolphin service menus: `Type=Service` desktop files with `MimeType` and `Actions` in `~/.local/share/kio/servicemenus` ([D-servicemenus](https://develop.kde.org/docs/apps/dolphin/service-menus/)); Nautilus scripts in `$XDG_DATA_HOME/nautilus/scripts` ([N-file-utilities](https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-utilities.c)); `[Desktop Action]` groups ([desktop-entry](https://specifications.freedesktop.org/desktop-entry/latest/)), which `desktop_entry.rs` already parses | **missing** | Linux |
| «Menú de acciones rápidas ▸» (Quick Actions) | context menu; Preview pane buttons; Touch Bar | Per kind: images get Rotate Left (N271) / ⌥ Rotate Right (N272), Markup, Create PDF, Convert Image, Remove Background; PDFs get Markup; others only «Personalizar…» | CM "Quick Actions submenu"; [Perform quick actions](https://support.apple.com/guide/mac-help/perform-quick-actions-in-the-finder-on-mac-mchl97ff9142/mac); nib QuickActionsViewController | Rotate: Fushi rewrites the image or its EXIF orientation; Convert Image / Create PDF need an image/PDF writer; Markup opens the default editor; Remove Background **Apple-only, omit** | **missing** | Linux |
| Hidden Rotate commands | Edit ▸ Rotate Left ⌘L / ⌥⌘R, Rotate Right (hidden in nib) | Rotates selected images in place | FM §3 "Not shown" (`cmdRotateCounterclockwise:`, `cmdRotateClockwise:`) | as above | **missing** | Linux |
| «Personalizar…» (Customize…) | Quick Actions ▸ Customize…; Services ▸ Services Settings… | Opens System Settings ▸ Extensions / Keyboard Shortcuts ▸ Services | CM; Quick actions page | **Apple-only, omit** (no Linux settings pane; at most open the service-menu folder) | omitted | — |
| Shortcuts and Automator Quick Actions | user workflows as Finder extensions | Run user automations on the selection | Quick actions page | **Apple-only, omit**; closest: service menus and Nautilus scripts (above) | omitted | — |
| Finder's own services for other apps | Services «Finder/Abrir», «Finder/Mostrar en el Finder», «Finder/Mostrar información en el Finder» | Lets other apps open, reveal, or Get Info a path in Finder | `ServicesMenu.strings` | `org.freedesktop.FileManager1` ShowFolders / ShowItems / ShowItemProperties (LI §6) | **done**: `platform/file_manager1.rs`, f4bdb55, 22f94cd (window per folder) | Linux |
| «Abrir en Terminal» / New Terminal at Folder | path bar context menu (N67, `cmdOpenInTerminal:`); Terminal's services | Opens a terminal in that folder | CM "Path bar item"; Services submenu | Terminal Intent spec, still a draft ([terminal-intent](https://specifications.freedesktop.org/terminal-intent/latest/)) (LI §13) | **missing** | Linux |
| Set Desktop Picture | Services ▸ «Establecer como imagen del escritorio» for images | Makes the image the wallpaper | CM "Services submenu" | `org.freedesktop.portal.Wallpaper` `SetWallpaperFile` ([portal index](https://flatpak.github.io/xdg-desktop-portal/docs/api-reference.html)) | **missing** | Linux |
| Folder Actions Setup… | Services for folders | AppleScript folder actions | CM | **Apple-only, omit** | omitted | — |

### D5. Archives

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Comprimir» (Compress) | File ▸ Compress; context menu; titles «Comprimir “^1”» / «Comprimir ^0 elementos» (N168_V1–V3) | Writes a ZIP beside the items: one item → «nota.txt.zip»; several → «Archivo.zip», then «Archivo 2.zip» | [Zip and unzip files](https://support.apple.com/guide/mac-help/zip-and-unzip-files-and-folders-on-mac-mchlp2528/mac); LM N168, AR40 «Archivo» | in-process ZIP (LI §7 "Compress and extract") | **done**: 34e7a51, `zip.rs` `compress`, `window.rs` `compress` (`archive-name` = «Archivo», `ops::numbered`); no ZIP64 (`zip.rs:80` `shortcut:`); runs on the UI thread with no progress (`shortcut:`); Undo shows plain «Deshacer» (Finder's title not measured) | file-ops |
| Compress progress | long compressions | Progress row «Comprimiendo “^1” en “^2”» (AR3), «Preparando la compresión…» (AR1), stop button «Detener la compresión» (AR30) | LM AR1–AR5, AR30 | Fushi worker + progress window (§7 below) | **missing** | file-ops |
| «Comprimir…» with options | macOS 27 item (N168.2 «Comprimir…»), Option menu alternate | Sheet «Formato de compresión:» Zip archive / Apple Archive / CPGZ archive / CPIO archive | nib CompressWithOptions; LM N168.2; FM §2 row 19 | ZIP and `.tar.gz` (as Nautilus's autoar offers ZIP, `.tar.xz`, `.7z`, LI §7); Apple Archive **Apple-only, omit** | **missing** | file-ops |
| «Comprimir con contraseña…» | ⌥ alternate of Compress (N168.1) | Sheet «Selecciona una contraseña para el archivo.» with Password / Verify | nib CompressionPasswordSheet; CM row 6⌥ | encrypted ZIP (gnome-autoar offers it, LI §7 [N-compress]) | **missing** | file-ops |
| Expand by opening | double-click an archive (Archive Utility) | Expands beside the archive; one top item keeps its name, else a folder named after the archive; names free-numbered | Zip page ("Double-click the .zip file") | in-process ZIP; other formats open with their default app (LI §5) | **partial**: `.zip` only (`window.rs:393`, `ops::expand` stages and places, `__MACOSX` skipped, path-escape refused); `.tar.gz`, `.cpgz` and others go to `platform::open` | file-ops |
| Archive Utility settings, Keka | Archive Utility app; third-party | Where expanded files go, delete after expanding | — | **Apple-only, omit** (separate app); Keka omitted (third party) | omitted | — |

### D6. Servers, Network and disks

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Conectarse al servidor…» (Connect to Server) | Go ▸ Connect to Server ⌘K; toolbar item (FR15) | Window «Conectarse al servidor»: «Servidor» address field with a recent-servers pop-up, «Servidores favoritos:» list with + / − / Action, «Explorar» (Browse), «Conectar»; `FXConnectToLastURL`, `FXConnectToBounds` remember the last address and frame (bin, **undocumented**) | nib ConnectToWindow; [Connect to shared computers](https://support.apple.com/guide/mac-help/connect-mac-shared-computers-servers-mchlp1140/mac); KS "Command-K" | GIO `g_file_mount_enclosing_volume` with a `GMountOperation`, as Nautilus's network address bar ([nautilus-network-address-bar.c](https://github.com/GNOME/nautilus/blob/main/src/nautilus-network-address-bar.c)); without GIO, `gio mount <uri>` (LI §11 v2) | **missing**: `CONNECT_TO_SERVER` disabled, no arm | Linux |
| Address schemes | typed in Server Address | `smb://host/share`, `nfs://`, `ftp://`, `https://` (WebDAV); `afp://` and `vnc://` too | Connect page; [Connect to Windows](https://support.apple.com/guide/mac-help/connect-to-a-windows-computer-from-a-mac-mchlp1660/mac) (smb formats) | GVfs backends: smb, nfs, ftp/ftps, sftp/ssh, dav/davs (Nautilus shows only `g_vfs_get_supported_uri_schemes()`); `afp://`, `vnc://` **Apple-only, omit** | **missing** | Linux |
| Recent servers and Clear | address pop-up; Apple menu ▸ Recent Items; «Vaciar servidores recientes…» | Lists past addresses; clearing asks «¿Quieres borrar la lista de servidores recientes?» (MN3) | nib ConnectToWindow; LM MN3 | Nautilus keeps them in `$XDG_CONFIG_HOME/gtk-4.0/servers` (GBookmarkFile, [nautilus-recent-servers.c](https://github.com/GNOME/nautilus/blob/main/src/nautilus-recent-servers.c)); share it | **missing** | Linux |
| Favorite servers | + in Connect to Server; «No se puede agregar el servidor ^0 a tus favoritos.» (MN2) | Saves an address in the favorites list | Connect page; LM MN2 | Fushi's own list, or GTK bookmarks file entries with `smb://` URIs (LI §1 Bookmarks) | **missing** | Linux |
| Connecting and sign-in | Connect; «Conectar como…» (SN1) | «Conectándose a ^0 …» (MN1) with «Detener conexión» (MN7); sign in as Guest, Registered User or Apple Account; errors PE76 (not found), PE77 (wrong password), A20/A21 | Connect page; LM MN1, MN7, SN1, PE74–PE77 | `GMountOperation` ask-password; saved passwords through the Secret Service (libsecret); Apple Account **Apple-only, omit** | **missing** | Linux |
| «Red» (Network) and Browse | Go ▸ Network ⇧⌘K; sidebar Locations ▸ Network; Browse button | Window of computers and shares found on the network | KS "Shift-Command-K"; Connect page | GVfs `network:///` (dns-sd, smb browsing); omitted in v1 (LI §1 Network, §11) | **missing**: `NETWORK` disabled | Linux |
| Mounted servers in the sidebar | Locations, «Servidores conectados» (SD13) | A connected share shows with an eject button; ejecting unmounts it | LM SD13, TL_HELP_EJCT «Expulsar discos y desmontar servidores» | GVfs FUSE mounts in mountinfo (LI §11 v1); unmount with GIO or `fusermount3 -u` | **partial**: `volumes.rs` lists user-visible mounts; only UDisks2 volumes eject (`linux.rs:588` `shortcut:`) | Linux |
| «Expulsar» (Eject) | File ▸ Eject ⌘E (N57 «Expulsar “^0”», N58.1 «Expulsar ^0 volúmenes»); ⌃⌘E Eject Only «Expulsar sólo “^0”» (N58.2); ⌥⌘E Eject All; Action menu | Unmounts the selected volume(s); a disk with several volumes asks Eject / Eject All (N202, N203) | FM §2 rows 35–37; LM N57–N58.2, N199, N202–N203; KS "Command-E"; [Eject](https://support.apple.com/guide/mac-help/eject-cds-and-dvds-from-your-mac-mchl2f6b0645/mac) | UDisks2 `Filesystem.Unmount` per filesystem of the drive, then `Drive.PowerOff` or `Drive.Eject` (LI §13); Eject Only = unmount just that filesystem | **partial**: ⌘E ejects the volume the window shows, titled «Expulsar “^0”» (`window.rs` `Files::eject`); Eject Only and Eject All have no arms | Linux |
| Eject from the sidebar | eject button beside a volume | Same as File ▸ Eject for that volume | Eject page ("click the Eject button next to the item's name") | as above | **done** (Linux; macOS body via its platform): `sidebar.rs:84` `platform::eject`, `udisks.rs` | Linux |
| Eject errors and Force | ejecting a busy disk | «El disco “^0” está en uso y no se puede expulsar.» (NE31, NE66, NE79, NE80) with Force Eject | LM NE31, NE51, NE66, NE79, NE80; [Can't eject](https://support.apple.com/guide/mac-help/eject-a-disk-mac-solutions-mchlp1285/mac) | UDisks2 `DeviceBusy`; `force` option (LI §13) | **done**: NE31 «El disco “^0” está en uso y no se puede expulsar.» with Force Eject (UDisks2 `force`; `diskutil unmount force` on macOS) | Linux |
| Mount and unmount updates | inserting a drive, mounting a share | New volumes appear in the sidebar (and desktop, `ShowExternalHardDrivesOnDesktop`) without a refresh | bin `ShowExternalHardDrivesOnDesktop` (community-known key) | UDisks2 `InterfacesAdded` / `InterfacesRemoved`; `poll` POLLPRI on `/proc/self/mountinfo`; mounting an inserted drive is Fushi's job without GVfs (`Filesystem.Mount`) (LI §1) | **done**: `platform::watch_volumes` (mountinfo `poll`, UDisks2 signals; `/Volumes` on macOS) keeps the sidebar current off the UI thread and mounts `HintAuto` disks | Linux |
| Burn folders and Burn Disc, AirDrop, iCloud Drive | File ▸ New Burn Folder, Burn; Go ▸ AirDrop, iCloud Drive | Optical burning, Apple wireless sharing, Apple cloud | FM §2 "Not shown"; LM SD1, SD20 | **Apple-only, omit** (LI §12, §13) | omitted | — |

### D7. File operations and their Undo

| Feature | Trigger | What it does | Source | Linux mapping | Fushi today | Owner |
|---|---|---|---|---|---|---|
| «Nueva carpeta» (New Folder) | File ▸ New Folder ⇧⌘N; context menu; toolbar/Action | Creates «carpeta sin título» (lowest free " N") and opens the inline editor; Undo «Deshacer nueva carpeta» (NF2) deletes it | IF "New Folder"; KS | same in Fushi (`create_dir` loop) | **done**: a10faf5, `window.rs` `new_folder`, `ops::create_free`; the context menu's at-the-click placement does not apply (Fushi's grid is always arranged) | file-ops |
| «Nueva carpeta con la selección» | File ▸ ⌃⌘N; context menu with a selection | Moves the selection into «Nueva carpeta con elementos» (GF9), opens its editor; titles GF2_V1/V2; Undo GF5 moves them back | IF; KS | same in Fushi | **done**: `new_folder_with_selection`, `new-folder-with` labels | file-ops |
| «Duplicar» (Duplicate) | File ▸ Duplicate ⌘D; context menu | «Copia de nota.txt», «Copia de nota 2.txt» (number before the extension, `.tar.gz` one extension, "Copia de" not doubled); the copy is selected; Undo DU2 | IF "Duplicate" | copy with times and `user.*` xattrs (LI §7) | **done**: `duplicate`, `copy_stem`, `ops::copy_item` | file-ops |
| «Duplicar exactamente» | ⌥⇧⌘D, alternate | Duplicates keeping owner and permissions | FM §2 row 21 | needs root to keep a foreign owner (same limit as Paste Exactly) | **missing**: alternate disabled, no arm | file-ops |
| «Crear alias» (Make Alias) | File ▸ Make Alias ⌃⌘A; ⌥⌘-drag | «Alias de nota.txt»; selected; not undoable (Undo cleared) | IF "Make Alias"; KS | a symlink, as freedesktop file managers make | **done** as a symlink (`window.rs` `make_alias`, Undo cleared as Finder); ⌥⌘-drag **missing** (no drag in BK views) | file-ops |
| «Mostrar original» (Show Original) | File ▸ ⌘R; alias context menu | Reveals and selects the original; a broken alias says «El alias “^0” no se puede abrir porque no se encuentra el elemento original.» (N6) with «Corregir alias…» / «Eliminar alias» (N175, N176) | KS; LM N6, N175, N176, NE48 | `fs::canonicalize` of the link | **partial**: `show_original` reveals; a broken link gets a one-button notice, no Fix Alias / Delete Alias | file-ops |
| «Renombrar» (Rename one) | Return; File ▸ Rename; context menu | Inline editor with the stem selected; colon, leading dot and taken names refused (RN31, RN4, RN17/RN18); changing the extension asks «¿Quieres cambiar la extensión…?» (RN12, buttons «Utilizar .md» / «Conservar .txt») unless `FXEnableExtensionChangeWarning` is false or Settings ▸ Advanced «Mostrar avisos antes de cambiar una extensión» is off; Undo RN2 | IF "Inline rename editor", "Invalid names"; [Rename](https://support.apple.com/guide/mac-help/rename-files-folders-and-disks-mchlp1144/mac) | `renameat2(RENAME_NOREPLACE)` (LI §7) | **partial**: editor and refusals done (7d8b515, dffe546, `commit_rename`); the extension-change alert and its setting are missing | file-ops |
| «Renombrar…» batch window | select several, File ▸ Rename… / context «Renombrar…» (ME22) | Sheet «Renombrar elementos del Finder:» with «Reemplazar texto» (Buscar: / Reemplazar con:), «Agregar texto» (text + antes/después del nombre), «Formato» (Formato de nombre: Nombre e índice / Nombre y contador / Nombre y fecha; Ubicación: antes/después del nombre; Formato personalizado:; Iniciar números en el:), «Ejemplo: ^0» preview, Renombrar / Cancelar | nib BulkRenameWindow (en + es); LM BR1, BR3, BR5, ME22_V1–V3; Rename page | same in Fushi; Nautilus offers find-and-replace and templates with Original File Name, 1/01/001 numbering and creation date ([nautilus-batch-rename-utilities.c](https://github.com/GNOME/nautilus/blob/main/src/nautilus-batch-rename-utilities.c)) | **missing**: `RENAME` enabled only for one item (`window.rs` `use_menu_enabled(RENAME.id…)`) | file-ops |
| «Transferir al basurero» (Move to Trash) | ⌘⌫; File menu; context menu; drag to Trash | Moves at once, no confirmation; Undo «Deshacer transferencia de “^1”» (MV2) puts it back and selects it | IF "Move to Trash"; KS | freedesktop Trash spec 1.0, home and `$topdir` trashes (LI §2) | **done**: a10faf5, `platform/trash.rs`, `move_to_trash`; drag to Trash **missing** (no drag) | file-ops |
| Locked item to Trash | ⌘⌫ on a locked file | «El elemento “^0” está bloqueado. ¿Quieres transferirlo al basurero de todos modos?» (MT15) | LM MT15; [Lock a document](https://support.apple.com/guide/mac-help/lock-a-document-on-mac-mchlp1342/mac) | no Locked flag on Linux (below) | **missing** (follows Lock) | file-ops |
| «Sacar del basurero» (Put Back) | File ▸ Put Back (⌘⌫ in the Trash); context menu | Returns trashed items to where they were; failure «No se pudo sacar “^1” del basurero.» (PE130) | IF; [Delete files](https://support.apple.com/guide/mac-help/delete-files-and-folders-on-mac-mchlp1093/mac) | `.trashinfo` `Path=` (LI §2) | **partial**: done on Linux (`put_back`, `trash::original`); macOS Put Back not done (origin lives in `~/.Trash/.DS_Store`, file-ops notes) | file-ops |
| «Vaciar basurero…» (Empty Trash) | Finder ▸ Empty Trash… ⇧⌘⌫; Trash context menu; Settings «Mostrar avisos antes de vaciar el basurero» (`WarnOnEmptyTrash`) | Alert A15/A16 («Vaciar basurero» / «Cancelar»), then erases; progress «Vaciando el basurero…» (ET2) | IF strings table; KS; bin `WarnOnEmptyTrash` | remove `files/` and `info/` entries (LI §2) | **partial**: done for the home trash with the alert and the setting (`EMPTY_TRASH`, `warn_before_emptying_trash`); other mounts' trashes, progress and the Trash window's Empty button not done | file-ops |
| Empty Trash without warning | ⌥⇧⌘⌫; ⌥ held in the Finder menu (alternate) | Empties at once; ⌥ also removes locked items (PE13.1); otherwise locked items ask «Hay algunos elementos bloqueados…» (ET5, «Eliminar elementos desbloqueados» PE114) | FM §1 row 6; KS; LM PE13.1, ET5, PE114 | same in Fushi | **partial**: ⌥⇧⌘⌫ done (`EMPTY_TRASH_NOW`); locked-item handling missing | file-ops |
| Empty Trash Securely | — | Removed from Finder (no such string in LM on macOS 27) | LM (absence checked) | **Apple-only, omit** (gone) | omitted | — |
| «Eliminar elementos del basurero después de 30 días» | Settings ▸ Advanced; `FXRemoveOldTrashItems` (bin) | Deletes trashed items 30 days after they were trashed | [Delete files](https://support.apple.com/guide/mac-help/delete-files-and-folders-on-mac-mchlp1093/mac); nib PreferencesWindow | `.trashinfo` `DeletionDate=`; GNOME's equivalent is `org.gnome.desktop.privacy remove-old-trash-files` / `old-files-age` (gsettings; not verified here) | **missing** | file-ops |
| «Eliminar permanentemente…» (Delete Immediately) | ⌥⌘⌫; ⌥ alternate of Move to Trash | Alert (MT16 + MT18 «…se eliminará permanentemente. Esta acción no se puede deshacer.»), «Eliminar» / «Cancelar»; no Undo; progress MT12/MT13 | FM §2 row 34; IF | `remove_file` / `remove_dir_all` | **done**: 22f94cd, `delete_now`; Finder's title+message pairing not measured | file-ops |
| «Copiar» / «Pegar» (Copy, Paste of files) | ⌘C, ⌘V; context menu Copy | Copy puts the items on the board (title «Copiar “^1”» / «Copiar ^0 elementos», N47); Paste copies them here (N49); Undo «Deshacer copia de…» (CP2) trashes the copies | FM §3; IF Undo table | `text/uri-list` + `x-special/gnome-copied-files` (`copy`/`cut`) (LI §7 Clipboard) | **partial**: done on macOS (`COPY`, `paste`); on Linux BK's pasteboard holds text and HTML only (`barrierkit/crates/bk/src/platform/linux/pasteboard.rs` `write` returns false for files), so Paste stays off | file-ops |
| Cut of files | ⌘X | Disabled for files in Finder (move with ⌥⌘V instead) | FM §3 row 4 | Nautilus/Dolphin cut writes `cut` / `application/x-kde-cutselection`; Fushi should read those as a move | **done** (disabled, as Finder); reading another app's cut as a move **missing** | file-ops |
| «Transferir elemento aquí» (Move Item Here) | ⌥⌘V, alternate of Paste (N66) | Moves the copied items here; Undo MV2 | KS "Option-Command-V"; FM §3 row 9 | `rename(2)`, copy+delete on `EXDEV` (LI §7) | **done** on macOS (f876c54, `paste(true)`); Linux blocked by the clipboard as above | file-ops |
| «Pegar exactamente» | ⌥⇧⌘V | Paste keeping owners and permissions | FM §3 row 10 | needs root | **partial**: pastes as Paste (`window.rs` `shortcut:`) | file-ops |
| «Copiar “^1” como ruta de acceso» | ⌥⌘C, alternate of Copy (N48); `FXCopyAsPathnameQuoted` (bin, **undocumented**: likely quotes paths with spaces) | Puts the POSIX path(s) on the board as text | FM §3 row 6; CM | text on the board (works on Linux already) | **done**: one path per line; with nothing selected, the folder's | file-ops |
| «Copiar como enlace» (Copy as Link) | ⌃⌥⌘C (N48.1) | Copies a link to the item for other apps | FM §3 row 7 | `text/uri-list` + an HTML anchor | **missing** (disabled) | file-ops |
| Name conflict alert | Paste, Move Item Here, drops | «Reemplazar» (default) / «Conservar ambos» / «Omitir» / «Detener» (Escape), «Aplicar a todo» when more follow; newer/older wording (PE61–64, PE100–105); «Asociar» (Merge) for folders; Replace trashes the old item so Undo restores it | LM PE1, PE102, PE107–PE111, RN41; IF; [Organize files in folders](https://support.apple.com/guide/mac-help/organize-files-with-folders-mh26885/mac) (Merge) | same in Fushi | **done**: f876c54, 22f94cd (`Transfer`, `Choice`, `conflict_message`); Merge offered in the paste alert, where Finder offers it only on ⌥-drag; case-insensitive targets (PE81/PE82, FAT/exFAT) not handled | file-ops |
| Copy progress window | long copy/move/trash/delete; Window ▸ «Mostrar ventana de progreso»; sidebar «Mostrar progreso de copia» (SD24); `CopyProgressWindowLocation` (bin) | Row «Copiando “^1” en “^2”» (CP4) with «64.0 MB de 1.33 GB. Calculando tiempo restante…», a stop button («detener progreso», CP5 «Detener copia»), «Preparando la copia…» (CP3); same for move (MV3/MV4), duplicate (DU3–DU6), trash (MT7/MT8), delete (MT12–MT14); a pie on the destination icon | nib ProgressStatusView; LM CP3–CP5, MV3–MV8, DU3–DU6, MT7–MT14 | Fushi worker thread + BK `ProgressView` (LI §7 "Progress and conflicts") | **done** (`progress.rs`) for paste, move, duplicate, compress, expand and Empty Trash; Stop ends copies, duplicates and compression; expanding, emptying and a move across disks finish their item first; trash and delete stay on the UI thread (a rename on the item's disk); no pie on the icon | file-ops |
| Pause / resume a copy | progress row; interrupted copies | «Se pausó la copia de “^0”» (NE110), «Reanudar» (NE101), «Reanudar copia» (N158.1), resumable partial copies (NE111.1) | LM NE101, NE110, NE111.x, N158.1 | same in Fushi (worker keeps its plan) | **missing** | file-ops |
| Undo / Redo of file operations | Edit ▸ Undo ⌘Z / Redo ⇧⌘Z; titles «Deshacer ^0» (ME19) per flow | Reverts New Folder, New Folder with Selection, Rename, Duplicate, Copy, Move, Move to Trash, Put Back, Replace; one app-wide stack; Make Alias and Delete Immediately clear or skip it | IF "Undo titles by flow"; FM §3 rows 1–2 | Fushi's own stack (LI §7 Undo; Nautilus keeps one step, KIO a stack) | **done** for those flows (`ops::Step`, `Change`, `revert`; titles in `undo-title`); Compress/Expand show plain «Deshacer»; tags, batch rename and Get Info edits have no steps yet; the stack is per window, Finder's is app-wide (IF "preconditions") | file-ops |
| Lock «Bloqueado» | Get Info ▸ General ▸ Locked | Sets the user-immutable flag: lock badge, edits refused (NE17/NE18), Trash asks (MT15) | [Lock a document](https://support.apple.com/guide/mac-help/lock-a-document-on-mac-mchlp1342/mac); LM AXNODE1, NE17, NE18 | **Apple-only, omit**: `chattr +i` needs `CAP_LINUX_IMMUTABLE` (LI §10 "Omitted") | omitted | file-ops |
| Open «Abrir» / default app | double-click, ⌘O, ⌘↓ | Opens folders in the window and files in their default app | KS | `mimeapps.list` + desktop entries, xdg-activation token (LI §5) | **done**: `OPEN` arm, `platform::open`, `mimeapps.rs`, 828ecc7 | file-ops |
| «Abrir con ▸» (Open With) | File ▸ Open With; context menu | Default app «(predeterminada)», separator, other apps by name with icons, «App Store…», «Otro…» (app chooser «Seleccionar aplicación», N137/LA1) | CM "Open With submenu"; FM §2 row 9 | `mimeapps.list` + `MimeType=` of desktop entries (LI §5) | **partial**: File ▸ Open With done (c29f47a, on a worker); not in the context menu (`views.rs` `context_menu`); no app icons (BK `MenuIcon` bitmap gap); Other… missing; App Store… **Apple-only, omit** | file-ops |
| «Abrir siempre con» (Always Open With) | hold ⌥ in Open With (N161) | Opens with that app and remembers it for this file | FM §2 row 10; CM row 2⌥; LM LA21/LA22 (errors) | no per-file association on Linux; closest is setting the type default (LI §10 Open with) | **missing** | file-ops |
| «Imprimir» (Print) | File ▸ Print ⌘P | Asks each file's app to print it; «No hay una aplicación predeterminada para imprimir…» (N141.10–12) | FM §2 row 41; LM N141.10 | no generic Linux path: CUPS `lp` for PDF/text/images, or the Print portal for content Fushi renders | **missing** (disabled) | Linux |
| «Compartir…» (Share) | File ▸ Share…; toolbar Share; context menu | Share sheet | FM §2 row 26 | Email portal `ComposeEmail` with `attachment_fds` and Copy (LI §12); AirDrop, Messages **Apple-only, omit** | **partial**: toolbar button drawn (`toolbar.rs` "share" action has no arm) | file-ops |
| Show in Finder from other apps | other apps' "Show in Finder" / `open -R` | Opens the folder's window and selects the item | Finder `ServicesMenu.strings` «Finder/Mostrar en el Finder» | `org.freedesktop.FileManager1.ShowItems` (LI §6) | **done**: `platform/file_manager1.rs` (f4bdb55), one window per folder (22f94cd), a second `fushi <path>` hands over (f99bcb7) | Linux |
| Drag to move, copy, alias | drag; ⌥ copies; ⌘ moves across volumes; ⌥⌘ makes an alias; spring-loading | Moves within a volume, copies across volumes | IF "Drag and drop"; KS | same in Fushi; XDND/Wayland DnD with `text/uri-list` | **missing**: no drag in BK `CollectionView` (barrierkit-gaps) | views |

## Could not verify

### Part A

- ⌥⌘N: the KB says New Smart Folder; the nib binds ⌥⌘N to a hidden "New Finder Window" and the live menu shows New Smart Folder without a key.
- ⌥⌘↑ (same action as ⌘↑ in the nib): whether it closes the current window.
- Go to Folder opening when typing `/` or `~` in a window, and fuzzy matching on macOS 27.
- "New Finder windows show" pop-up items on macOS 27 (built in code, not in a nib). `NewWindowTarget` codes other than `PfDe`/`PfLo`.
- `DSDontWriteUSBStores` effect on macOS 27 (name absent from the shared cache). `QLEnableTextSelection` is gone; the replacement behavior was not tested. `OpenWindowForNewRemovableDisk` (mths) is not in the Finder binary.
- Meaning of undocumented binary keys: `FXCopyAsPathnameQuoted`, `WarnOpeningItemsLimit`, `FinderSounds`, `ShowEphemeralPathBar*`, `_FXDesktopFoldersPile`, `FXEnableSlowAnimation`.
- The pasteboard flavor of Copy as Link.
- No key was tested by writing it (rule 1: read only).

### Part B

- **⇧-click in icon view**: whether Finder selects a range in grid order (BK does) or toggles one item as ⌘-click does. Needs a pointer probe.
- **⌘-band rubber band**: whether Finder toggles items already selected (BK adds only), and whether list view starts a band from empty row space.
- **⌥-click a sidebar section heading** and **⌘⌥-click** anything in a Finder window: no Apple or community source found.
- **Click-to-rename timing**: the pause before the editor opens, and whether a second click inside the double-click interval opens instead.
- **Path bar**: Apple says a click opens a segment ([Path]); Fushi's code comment says Finder opens on a double click. Drops on segments, dragging a segment out, and ⌘-click on a segment were not sourced.
- **Drag files into the toolbar search field**: not sourced.
- **Drop documents on an app icon in a Finder window**, **Esc cancels a drag**, and the **green + / curved-arrow badges**: general macOS behavior; no Apple page found.
- **Drag items onto a sidebar tag to tag them** and ⌃-click a tag (rename, delete, color): [Tags] documents only Settings ▸ Tags.
- **Middle click** on a folder or sidebar row (Nautilus opens a new tab): Finder has no documented middle-click action.
- **Option-click minimize and close**, **⌘-drag a background window**, **⌥/⇧ resize**: from community pages only ([MR-opt], [MTE-resize], [MM-win]); no Apple page.
- **Which double-click-title setting BK reads on Linux** (`bk/titlebar.rs` `window_behavior`): not checked.
- **Drag a volume to the Trash to eject**: only the macOS 10.15 guide ([Eject-10.15]) says so; the current guide was not checked.
- **Column view resize gestures** (Option-drag a divider resizes all; double-click fits; Option-double-click fits each): community only ([TidBITS-columns]); Fushi's `Browser` has no column grip (`bk/views/tree.rs`). Views owner.

### Part C

- Tab / ⇧Tab alphabetical selection, ⌥↑ / ⌥↓ first and last item, Home / End / Page keys, and click-to-rename. These are general Finder behaviour with no current Apple page, and no keys could be posted.
- Finder's type-select timeout. The binary has `TTypeSelectController`, but no interval string was found. BK uses 1000 ms.
- ⌥→ vs ⌥⌘→ for "expand all nested". [E10] says ⌥→; one community list says ⌥⌘→.
- Whether ⌘↑ reselects the folder it came from.
- The rename editor's Tab behaviour. It may commit and move to the next item.
- Column-view ⌥-drag that resizes all columns.
- Whether Show Preview (⇧⌘P) and the gallery's «Mostrar columna de vista previa» are one setting (gallery-view.md, not verified).
- The [PP] and `mh35597` Apple URLs came from search results and were not fetched.
- gvfsd-metadata's D-Bus write interface (`org.gtk.vfs.Metadata`) was not checked. Thunar's `thunar-sort-order` and `thunar-zoom-level` keys come from forum posts. Dolphin's `.directory` / `view_properties` paths come from memory of its source.
- The Hide extension Apple page (likely `mchlp2304`) was not fetched.
- Whether the Summary Info window updates live.

### Part D

- Search suggestion titles (Name matches, Kinds, Dates, Sent by…): not in Finder's or FinderKit's string tables; they likely come from Spotlight frameworks. Not measured.
- New Smart Folder shortcut: Apple's KS page says ⌥⌘N, while the macOS 27 menu captured in FM §2 shows none (the nib's hidden ⌥⌘N belongs to "New Finder Window"). Test with a key press.
- Default Smart Folder location `~/Library/Saved Searches`: community knowledge; Finder's binary has `.savedSearch` and `savedSearchTarget` but no folder name.
- `com.apple.metadata:_kMDItemUserTags` value layout ("Name\nColorIndex" in a binary plist): community knowledge, not read here (that would mean reading the user's files).
- `FXCopyAsPathnameQuoted`, `AppleDisableTagBasedIconTinting`, `FXSidebarShowLessTagCount`, `FXConnectToLastURL`, `FXConnectToBounds`: found only in the binary; their effects are inferred from the names.
- Whether the Work / Home / Important default tags (TG_DEFAULT_1–3) appear on a new account.
- The Undo title after Compress and after expanding an archive; the batch-rename Undo title.
- "Dolphin `.search` files", a common assumption: Dolphin's Save adds the search URL to the Places panel (`user-places.xbel`) and writes no `.search` file (dolphin `src/search/bar.cpp`). Nautilus has no saved searches; the GNOME 2-era `.savedSearch` support was not checked.
- GNOME's `remove-old-trash-files` / `old-files-age` keys are from memory, not fetched.
- Empty Trash Securely: only its absence from LM was checked; Apple's page about its removal was not fetched.
