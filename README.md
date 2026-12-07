# Fushi

Fushi is a 1:1 recreation of the macOS Finder, written in Rust on
[BarrierKit](https://github.com/HBlanqueto/barrierkit) (BK). It is the file
manager of the Malaysia desktop and ships as a Linux app. App id:
`org.malaysia.Fushi`.

**Goal:** build, run and find your way in Fushi.
**Reader:** a new contributor, or the owner on a Linux machine for the first
time. The rules for every change are in [`AGENTS.md`](AGENTS.md).

## Status

Fushi has Finder's window with its four views, sidebar, toolbar, path and
status bars, menu bar, window tabs and Settings. It copies, pastes, moves,
duplicates, renames (in place, or several items at once in the Rename window),
compresses and trashes items, with undo and a progress window, and drags and
drops them in icon and list views. It has Get Info, Quick Look, tags, search
by name and contents, thumbnails as icons on Linux, volumes and the
`org.freedesktop.FileManager1` service. The status of every Finder feature,
row by row, is in the
[feature catalogue](docs/finder-behavior/feature-catalogue.md).

Fushi has run on Linux only in the box of
[`docs/testing.md`](docs/testing.md#in-the-linux-box): headless sway, with
Mesa's lavapipe for Vulkan. The first launch on a Linux desktop follows the
checklist in [`docs/testing.md`](docs/testing.md#first-launch-on-linux).

## Build and run on Linux

Fushi needs a Wayland session (GNOME, KDE Plasma or Malaysia; X11 sessions do
not work) and a GPU with a Vulkan driver: BK draws with Vulkan through Skia.
There are two ways to build. BK's nix shell is the one BK supports; the
distro packages are the way to install Fushi as a desktop app.

### Way 1: BK's nix shell

1. Install Nix with flakes ([nixos.org/download](https://nixos.org/download)):

   ```sh
   sh <(curl --proto '=https' --tlsv1.2 -L https://nixos.org/nix/install) --daemon
   mkdir -p ~/.config/nix && echo 'experimental-features = nix-command flakes' >> ~/.config/nix/nix.conf
   ```

2. Clone both repositories side by side, enter the shell and run:

   ```sh
   git clone https://github.com/HBlanqueto/barrierkit.git
   git clone https://github.com/HBlanqueto/fushi.git
   cd fushi
   nix develop ../barrierkit
   cargo run --release
   ```

The first `nix develop` builds Skia from source once; later shells reuse it.
The binary finds its libraries and Mesa's Vulkan driver through that shell,
so run it from there. The desktop entry and the D-Bus service start Fushi
outside any shell: install them from a build of way 2.

### Way 2: distro packages

1. Install the build tools, the libraries BK links, and the services Fushi
   uses at run time:

   | Distro | Command |
   |---|---|
   | Fedora | `sudo dnf install gcc gcc-c++ clang clang-devel git curl python3 ninja-build pkgconf-pkg-config fontconfig-devel freetype-devel wayland-devel libxkbcommon-devel vulkan-loader mesa-vulkan-drivers shared-mime-info hicolor-icon-theme adwaita-icon-theme udisks2 fuse3` |
   | Debian, Ubuntu | `sudo apt install build-essential clang libclang-dev git curl python3 ninja-build pkg-config libfontconfig-dev libfreetype-dev libwayland-dev libxkbcommon-dev libvulkan1 mesa-vulkan-drivers shared-mime-info hicolor-icon-theme adwaita-icon-theme udisks2 fuse3` |
   | Arch | `sudo pacman -S --needed base-devel clang git curl python ninja pkgconf fontconfig freetype2 wayland libxkbcommon vulkan-icd-loader shared-mime-info hicolor-icon-theme adwaita-icon-theme udisks2 fuse3`, plus your GPU's Vulkan driver: `vulkan-radeon`, `vulkan-intel` or `nvidia-utils` |

   Clang, Python, ninja, git and curl build Skia (next step). Wayland,
   xkbcommon, fontconfig and freetype are what BK links. At run time Fushi
   reads the MIME database and an icon theme, mounts and ejects through
   UDisks2, and unmounts shares with `fusermount3`.
2. Install Rust with [rustup](https://rustup.rs). `rust-toolchain.toml`
   selects stable with clippy and rustfmt; distro `rustc` packages may be too
   old for edition 2024.

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. Clone, build and run:

   ```sh
   git clone https://github.com/HBlanqueto/fushi.git
   cd fushi
   cargo build --release
   ./target/release/fushi
   ```

   The first build compiles Skia from source, which takes a while. Freya's
   0.104.0 release has prebuilt Skia for two Linux feature sets, and neither
   is BK's (`ganesh`, `vulkan`, `svg`, `textlayout`, JPEG and WebP).

### Install the desktop entry, icon, metainfo, D-Bus services and user unit

After way 2, from the repository root. The paths in the desktop entry and the
service file point at the installed binary:

```sh
install -Dm755 target/release/fushi ~/.local/bin/fushi
mkdir -p ~/.local/share/applications ~/.local/share/dbus-1/services
sed "s|^Exec=fushi|Exec=$HOME/.local/bin/fushi|" data/org.malaysia.Fushi.desktop > ~/.local/share/applications/org.malaysia.Fushi.desktop
for service in org.freedesktop.FileManager1 org.malaysia.Fushi; do
  sed "s|^Exec=/usr/bin/fushi|Exec=$HOME/.local/bin/fushi|" data/$service.service > ~/.local/share/dbus-1/services/$service.service
done
mkdir -p ~/.config/systemd/user
sed "s|^ExecStart=/usr/bin/fushi|ExecStart=$HOME/.local/bin/fushi|" data/fushi.service > ~/.config/systemd/user/fushi.service
systemctl --user daemon-reload && systemctl --user enable --now fushi.service
install -Dm644 data/icons/hicolor/scalable/apps/org.malaysia.Fushi.svg -t ~/.local/share/icons/hicolor/scalable/apps
install -Dm644 data/icons/hicolor/symbolic/apps/org.malaysia.Fushi-symbolic.svg -t ~/.local/share/icons/hicolor/symbolic/apps
install -Dm644 data/org.malaysia.Fushi.metainfo.xml -t ~/.local/share/metainfo
busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig
```

- The service file in `~/.local/share` comes before the system's, so a
  "Show in Folder" from another app starts Fushi when no file manager runs.
  A file manager that already runs (Nautilus in a GNOME session, Dolphin)
  keeps `org.freedesktop.FileManager1`, and Fushi does not take it: quit it
  first (`nautilus -q`).
- To remove Fushi, delete the six files above.

### Without Malaysia

GNOME and KDE Plasma run Fushi's windows as Malaysia does. What the
compositor draws comes through Malaysia's private `limitless_*` protocols, so
other compositors show less
([BK chapter 18](https://github.com/HBlanqueto/barrierkit/blob/main/docs/barrierkit/18-platform.md#wayland-protocols)):

| Part | GNOME, KDE Plasma | Malaysia |
|---|---|---|
| Window, views, sidebar, file operations, Open With, volumes, tags, tabs, Settings | Yes | Yes |
| Sidebar glass, toolbar glass, Liquid Glass controls | A flat fill Fushi draws | The compositor's glass (`limitless_effects_v1`) |
| Scroll edge effect under the toolbar and the path bar | A flat fill | The compositor's (`limitless_effects_v1`) |
| Finder's menu bar | GNOME: none (use the shortcuts and context menus). KDE: in a Global Menu widget, if the panel has one | Malaysia's menu bar |
| Popover arrow, full screen focus bar | A plain popup; no focus bar | Yes (`limitless_window_style_v1`, `limitless_focus_manager_v1`) |
| Content search | GNOME: through LocalSearch. KDE: names only (Baloo has no D-Bus query) | As the session's indexer |

### Cargo.lock and `--locked`

A clean clone builds without `--locked`. `Cargo.lock` records `bk` as the
local path of the BK patch below, so on a clone without the patch cargo adds
BK's git source on the first build, and `--locked` or `--frozen` fail. That
build takes BK's `main` of that moment. To pin it, run
`cargo update -p bk --precise <rev>`.

## Build on macOS

macOS is the test platform. `./src/platform/macos/run.sh` builds, bundles
`target/Fushi.app` with an ad-hoc signature, and opens it. Build and check as
[`AGENTS.md`](AGENTS.md#build-run-and-check) says.

## Local BK patch

`Cargo.toml` follows BK's `main`. To build against a sibling BK checkout,
create `.cargo/config.toml` (git-ignored):

```toml
[patch."https://github.com/HBlanqueto/barrierkit"]
bk = { path = "../barrierkit/crates/bk" }
```

With the patch, cargo writes `bk` into `Cargo.lock` as a path, which is why a
clean clone cannot build with `--locked`.

## Source layout

| File | What it holds |
|---|---|
| `src/main.rs` | Startup: single instance, the FileManager1 server, the app and its scenes |
| `src/window.rs` | The Finder window: its state, commands and panes |
| `src/views.rs` | Icon, list, column and gallery views |
| `src/sidebar.rs`, `src/toolbar.rs`, `src/bars.rs` | The sidebar; the toolbar; the path, scope and status bars |
| `src/menus.rs` | Finder's menu bar as BK `Commands` |
| `src/settings.rs` | The Settings window and the preferences it saves |
| `src/info.rs`, `src/quick_look.rs`, `src/panels.rs`, `src/progress.rs` | Get Info, Quick Look, the single windows, the progress window |
| `src/ops.rs`, `src/batch_rename.rs`, `src/zip.rs` | File operations, the Rename window, Compress and expand |
| `src/tags.rs`, `src/live.rs` | Tags and comments; live updates of folders, volumes and search |
| `src/folder.rs`, `src/format.rs`, `src/go_to.rs`, `src/icons.rs`, `src/places.rs` | Listing and sort, numbers and dates, Go to Folder, the icon cache, the places |
| `src/localize.rs` | The `tr!` macro over `i18n/` |
| `src/platform/mod.rs` | Picks the Linux or macOS body; the only `cfg(target_os)` |
| `src/platform/linux.rs` | The Linux body, beside the freedesktop parsers and D-Bus clients it uses (`mime.rs`, `icon_theme.rs`, `udisks.rs`, `file_manager1.rs`…) |
| `src/platform/macos/` | The macOS test body and `run.sh` |
| `i18n/{en,es}/fushi.ftl` | Visible text |
| `data/` | Desktop entry, icons, AppStream metainfo and the FileManager1 D-Bus service |

## Docs

- [`AGENTS.md`](AGENTS.md): rules, build and check.
- [`docs/testing.md`](docs/testing.md): the bench against Finder, and the first
  launch on Linux.
- [`docs/finder-behavior/feature-catalogue.md`](docs/finder-behavior/feature-catalogue.md):
  every Finder feature and its status in Fushi.
- [`docs/finder-window.md`](docs/finder-window.md): the Finder window, measured.
- [`docs/finder-menus.md`](docs/finder-menus.md): the Finder menu bar.
- [`docs/linux-integration.md`](docs/linux-integration.md): the Linux spec
  behind each Finder feature, and the files Fushi ships.
- [`docs/barrierkit-gaps.md`](docs/barrierkit-gaps.md): what Finder needs from
  BK.

## License

MIT. See [LICENSE](LICENSE).
