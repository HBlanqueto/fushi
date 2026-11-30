# Fushi

Fushi is a 1:1 recreation of the macOS Finder, written in Rust on
[BarrierKit](https://github.com/HBlanqueto/barrierkit) (BK). It is the file
manager of the Malaysia desktop and ships as a Linux app. App id:
`org.malaysia.Fushi`.

**Goal:** build, run and find your way in Fushi.
**Reader:** a new contributor. The rules for every change are in
[`AGENTS.md`](AGENTS.md).

## Status

What works today:

- One Finder window: sidebar, toolbar, icon view and list view, path bar and
  status bar (`src/main.rs`).
- Sidebar Favorites from the user dirs (Desktop, Documents, Downloads; on
  macOS also Applications) and Locations: home and `/`.
- Back, Forward and Enclosing Folder, in the toolbar and the Go menu. Go also
  reaches Documents, Desktop, Downloads, Home, Computer, and on macOS
  Applications and Utilities.
- View as Icons (⌘1) or as List (⌘2), from the View menu or the toolbar
  pop-up. The list shows Name, Size and Kind; Date Modified is empty.
- Double click or ⌘O opens a folder in the window and a file in its app
  (`open` on macOS, `xdg-open` on Linux).
- Dot files, names listed in a folder's `.hidden` file and, on macOS, files
  with `UF_HIDDEN` are hidden. Names sort in Finder's natural order.
- Select All, and the toggles for the sidebar, path bar and status bar. The
  status bar shows the item count and the free space.
- Finder's menu bar (`docs/finder-menus.md`); items not built yet are disabled.
  Go ▸ Recent Folders keeps the last ten folders.
- The Settings window (General, Sidebar, Advanced): where new windows open,
  which places the sidebar shows, and folders on top. The main window follows
  it live.
- A folder passed on the command line (`%U`: a path or a `file://` URI) opens
  first.
- English and Spanish (`i18n/`).

On Linux every file shows a BK symbol, and Kind is only Folder or Document.
The Trash place lists the trash's files; emptying and putting back are not
built.
Not built yet: Recents, Get Info, rename, new folder, file
copy and paste, Open With, thumbnails, Quick Look, tags, search, volumes and
eject, the FileManager1 D-Bus service, column and gallery views. Apple-only
services (AirDrop, iCloud Drive, Shared, Share) are left out on purpose.
What BK still lacks for Finder is in
[`docs/barrierkit-gaps.md`](docs/barrierkit-gaps.md).

## Build and run

Run from the repository root.

1. Make the local BK patch below, if you work on BK too.
2. Build and check as [`AGENTS.md`](AGENTS.md#build-run-and-check) says.
3. Open the window:
   - **macOS:** `./src/platform/macos/run.sh`. It builds, bundles
     `target/Fushi.app` with an ad-hoc signature, and opens it.
   - **Linux:** `nix develop ../barrierkit`, then `cargo run`. A window needs
     a Wayland session.

## Local BK patch

`Cargo.toml` follows BK's `main` and `Cargo.lock` pins its rev. To build
against a sibling BK checkout, create `.cargo/config.toml` (git-ignored):

```toml
[patch."https://github.com/HBlanqueto/barrierkit"]
bk = { path = "../barrierkit/crates/bk" }
```

Fushi needs the kit changes in the "Done in BK" table of
[`docs/barrierkit-gaps.md`](docs/barrierkit-gaps.md). Until BK pushes them,
Fushi builds only with this patch.

## Source layout

| File | What it holds |
|---|---|
| `src/main.rs` | The Finder window: sidebar, toolbar, icon and list views, path bar, status bar |
| `src/menus.rs` | Finder's menu bar as BK `Commands` and its `Action`s |
| `src/folder.rs` | Folder listing, hidden names, natural sort, free space |
| `src/format.rs` | Byte counts as Finder writes them |
| `src/icons.rs` | Cache of file icons at 2x |
| `src/places.rs` | The sidebar places (`Place`, `PlaceKind`) |
| `src/xdg.rs` | freedesktop parsers: `user-dirs.dirs` |
| `src/localize.rs` | The `tr!` macro over `i18n/` |
| `src/platform/mod.rs` | Picks the Linux or macOS body; the only `cfg(target_os)` |
| `src/platform/linux.rs` | Linux places, open, names, kind and icons |
| `src/platform/macos/mod.rs` | macOS places, open, names, kind, icons and the hidden flag |
| `src/platform/macos/run.sh` | Builds, bundles and opens `Fushi.app` |
| `i18n/{en,es}/fushi.ftl` | Visible text |
| `data/` | Desktop entry and AppStream metainfo; the `org.malaysia.Fushi` icon is not drawn yet |

## Docs

- [`AGENTS.md`](AGENTS.md): rules, build and check.
- [`docs/finder-window.md`](docs/finder-window.md): the Finder window, measured.
- [`docs/finder-menus.md`](docs/finder-menus.md): the Finder menu bar.
- [`docs/linux-integration.md`](docs/linux-integration.md): the Linux spec
  behind each Finder feature, and the files Fushi ships.
- [`docs/barrierkit-gaps.md`](docs/barrierkit-gaps.md): what Finder needs from
  BK.

## License

MIT. See [LICENSE](LICENSE).
