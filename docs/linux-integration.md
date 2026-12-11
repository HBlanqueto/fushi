# Linux integration

## Goal

This file names, for each Finder feature, the freedesktop spec or D-Bus
service a Linux file manager uses, what Nautilus, Dolphin and COSMIC Files do,
and the smallest way Fushi does it in Rust on BarrierKit (BK).

## Scope

It starts at the files and buses of a Linux session and ends at Fushi's
packaging. It covers Malaysia only: Wayland, a systemd user session, a session
bus, and an unsandboxed Fushi. The look of Finder is in `finder-window.md` and
`finder-menus.md`. macOS is a test platform and is out of scope.

## Reader

The engineer who writes Fushi. They know Rust and BK, not the Linux desktop
specs.

## Inputs and outputs

- **Inputs:** the freedesktop specs, the portal and UDisks2 docs, and the code of
  Nautilus, Dolphin/KIO, Thunar, Nemo, Caja, libfm-qt and COSMIC Files on
  their default branches, read on 2026-11-27. GPL code was read for behavior
  only. BK's `Cargo.toml`, `crates/bk/src/portal.rs`, `crates/bk/src/platform/linux/`
  and `docs/barrierkit/18-platform.md`. Malaysia's `README.md` and `ROADMAP.md`.
- **Outputs:** one decision per feature, the files Fushi ships, and the list of
  pieces that move into BK.

## Ground rules

- No GLib, GIO or GVfs. COSMIC Files links GIO only behind its `gvfs` feature
  and falls back to "not supported" without it ([C-trash-fallback]); Fushi
  reads the spec'd files and calls D-Bus itself.
- Crates: `zbus` 5 and `nix` 0.31 are already in Fushi's `Cargo.lock` through
  `bk`. Add them as direct deps when the first feature needs them. `nix` needs
  the features `fs` (`statvfs`, `renameat2`, `utimensat`), `user`
  (`User::from_uid`) and `poll`, besides `inotify` ([nix]). `nix` has no xattr
  calls; use `libc::{lgetxattr, lsetxattr, llistxattr}` ([getxattr]).
- `flate2`, `crc32fast` and `quick-xml` are in Fushi's `Cargo.lock` already
  (BK's tree). They need no new vetting.
- No new crate is required. The one worth adding later is `xdg-mime`
  (Apache-2.0, COSMIC uses it) if MIME magic sniffing is needed before Fushi
  writes it ([xdg-mime], [C-mime-icon]).
- Malaysia facts used below: the session will export `XDG_CURRENT_DESKTOP=X-Malaysia`
  ([M-roadmap]); shell parts start as systemd user units by D-Bus name and
  call system services through `zbus` directly ([M-readme]); Malaysia writes its
  own portal ([M-readme]). Fushi's app id is `org.malaysia.Fushi` (`AGENTS.md`).
- Owner rule 2 of `AGENTS.md` holds: a generic piece is written in Fushi first,
  then moved into BK. A gap inside BK's own backends goes straight into BK.

## Summary

| # | Finder feature | Linux mechanism | Nautilus / Dolphin / COSMIC | Fushi | Into BK? |
|---|---|---|---|---|---|
| 1 | Sidebar: Favorites, Locations, Recents, Trash | `user-dirs.dirs`; GTK `bookmarks`; UDisks2; `/proc/self/mountinfo`; `recently-used.xbel` | GLib user dirs, GTK bookmarks, GIO volume monitor / KIO places in `user-places.xbel`, Solid / own config, GIO | Parse user dirs and GTK bookmarks; UDisks2 over `zbus`; mountinfo with GLib's display rule | Yes: user dirs, recents writer |
| 2 | Trash, Put Back, Empty Trash | Trash spec 1.0 | GIO + GVfs `trash:///` / KIO trash worker / GIO only | Write the spec: home trash, `.Trash-$uid`, `O_EXCL` info, `rename` | Yes |
| 3 | Kind and icons | shared-mime-info 0.21; Icon Theme 0.13; Icon Naming 0.8.90 | GIO content types / `QMimeDatabase` / `xdg-mime` crate | Read `globs2`, `aliases`, `subclasses`, `generic-icons`; theme lookup; BK symbols in the sidebar | MIME: yes. Icon lookup: no (ADR 0081) |
| 4 | Thumbnails, Quick Look | Thumbnail spec 0.9.0; `.thumbnailer` files; `Thumbnailer1`; `NautilusPreviewer2` | gnome-desktop factory in bwrap, Sushi / Thunar: tumbler / runs `.thumbnailer` itself | Cache per spec; images through Skia; `.thumbnailer` under bwrap; own Quick Look panel | No (one `file_uri` fix) |
| 5 | Open, Open With, defaults | Desktop Entry 1.5; mimeapps 1.0.1; xdg-activation; OpenURI portal | `GDesktopAppInfo` / – / `cosmic-mime-apps` + own `Exec` | Parse `.desktop` and `mimeapps.list`; launch by D-Bus or `Exec` with a token | Yes |
| 6 | Reveal in Fushi | `org.freedesktop.FileManager1` | Served by Nautilus, Dolphin, Thunar; COSMIC spawns itself | Serve it on `zbus`; ship its D-Bus service file | Client yes, server no |
| 7 | Copy, move, rename, duplicate, new folder, compress, undo, live updates | syscalls; clipboard MIME conventions; FileTransfer portal; inotify | GIO jobs, autoar, one undo step / KIO jobs, Ark, undo stack / own jobs, `zip`, notify | `std` + `renameat2` + xattr copy; ZIP with `flate2`; command undo; one inotify watch per open folder | Yes: clipboard types, FileTransfer, command undo |
| 8 | Tags, comments | `user.xdg.tags` (KDE), `user.xdg.comment` | Stars in a TinySPARQL DB / KFileMetaData xattrs / none | Tags in `user.xdg.tags`; colors in Fushi's config | No |
| 9 | Search | LocalSearch (`Tracker3.Endpoint`); Baloo (no D-Bus query) | LocalSearch + walk / Baloo / parallel walk | LocalSearch for names and contents, then a walk of names | No |
| 10 | Get Info | `statx`, `chmod`, `chown`, POSIX ACL xattrs, `statvfs` | No ACLs / ACL editor | `std` + `nix`; ACL shown, not edited | No |
| 11 | Connect to Server | GVfs, reachable only through GIO | GIO / KIO workers / GIO | v1: omit, show existing mounts; v2: `gio mount` | No |
| 12 | AirDrop, iCloud, Share | none; Email portal | none | Omit AirDrop and iCloud; Share is Email + Copy | Yes: Email portal |
| 13 | Eject, burn, Services | UDisks2 `Unmount`, `PowerOff`, `Eject`; no burn or Services standard | GIO eject; scripts / service menus | Eject via UDisks2; omit burning and Services | No |
| 14 | Packaging | Desktop Entry, D-Bus activation, systemd unit, AppStream, hicolor | 1 desktop file, 2 D-Bus services, 1 unit, metainfo | Ship 7 files; default through `x-malaysia-mimeapps.list` | Yes: service start, argv to `Open` |

## 1. Sidebar: Favorites, Locations, Recents, Trash

**Favorites.**

- **Spec.** `$XDG_CONFIG_HOME/user-dirs.dirs` holds lines `XDG_<NAME>_DIR="$HOME/Path"`
  or `"/Path"`; the man page lists DESKTOP, DOWNLOAD, TEMPLATES, PUBLICSHARE,
  DOCUMENTS, MUSIC, PICTURES and VIDEOS ([user-dirs.5]). A folder set to
  `$HOME` is disabled ([xdg-user-dirs]). Nautilus also maps a Projects folder
  ([N-icons]), so read every `XDG_*_DIR` key, not a fixed list.
- **Fushi today.** `src/xdg.rs` `user_dirs` parses the file;
  `src/platform/linux.rs` `places` keeps Desktop, Documents and Downloads.

**Applications.** Linux has no folder of apps, so Fushi lists them.

- **Spec.** Each `applications/` dir of `$XDG_DATA_HOME` and `$XDG_DATA_DIRS`
  holds desktop entries. The first file of a desktop file ID wins; `Hidden`
  deletes the entry and `NoDisplay` keeps it out of menus ([desktop-entry]).
- **Fushi today.** `applications:///` is a place of its own, first in
  Favorites and in Go ▸ Applications. `desktop_entry::listed` keeps each ID's
  first entry that is not `Hidden` or `NoDisplay`, by name, and
  `src/platform/linux.rs` `installed_apps` drops the ones that cannot launch.
  An entry shows its app's `Name` and `Icon`, and opening it launches the app,
  as Finder opens an app bundle.
- **BK.** `ctappearance::xdg` already has `config_home`, `data_home` and
  `data_dirs`. User dirs belong next to them (Foundation's
  `FileManager.urls(for:)`).

**Bookmarks.** Malaysia uses the GTK file.

- **Spec.** There is none. `$XDG_CONFIG_HOME/gtk-3.0/bookmarks` holds one URI
  per line with an optional space and label. GTK 4 still reads that path
  ([GTK-bookmarks]).
- **Readers.** Nautilus ([N-bookmarks]), Thunar ([T-util]), Nemo
  ([Nemo-bookmarks]), Caja ([Caja-bookmarks]), libfm-qt ([libfm-bookmarks]),
  and every GTK file chooser.
- **KDE.** KIO keeps its places in `$XDG_DATA_HOME/user-places.xbel`
  ([K-places]). Only Qt/KDE dialogs read it.
- **COSMIC.** It keeps favorites in its own config ([C-config]).
- **Why GTK's.** It has the most readers and the smallest format. Fushi writes
  it with a temp file and `rename`, and watches its directory with inotify.

**Locations: volumes and drives.**

- **UDisks2** ([udisks]). The bus is `org.freedesktop.UDisks2`. Read
  `org.freedesktop.DBus.ObjectManager.GetManagedObjects` at
  `/org/freedesktop/UDisks2`, then follow `InterfacesAdded` and
  `InterfacesRemoved`.
  - Show a `Block` with a `Filesystem` interface unless `HintIgnore` is true.
    Use `HintName`, `IdLabel` and `HintSymbolicIconName` ([udisks-block]).
  - `Filesystem.Mount(a{sv})` returns the mount path; `MountPoints` is `aay`
    ([udisks-fs]).
  - UDisks2 checks authorization. `auth.no_user_interaction` false lets a
    polkit agent ask ([udisks-opts], [polkit]). Malaysia needs that agent.
- **Other mounts** (NFS, CIFS, sshfs, the GVfs FUSE bridge) are only in
  `/proc/self/mountinfo`. Its fields escape spaces as octal, and `poll` marks
  the file `POLLPRI` on every mount change ([mountinfo]).
- **Which to show.** GLib's rule: mounts under `/run/media/$USER/`, `/media/`
  or `$HOME/`, none inside a dot path, none of the system's own
  ([G-unixmounts]). Fushi uses the same rule.
- **Fushi.** `src/platform/volumes.rs` parses mountinfo and applies the rule;
  `src/platform/udisks.rs` lists, mounts and ejects. A `HintSystem` block
  shows only when it is mounted where the rule allows. `platform::watch_volumes`
  merges both and hands the list over again after each mount change (`poll` on
  mountinfo) and each disk UDisks2 adds or removes; it mounts a disk whose
  `HintAuto` asks for it, as a desktop without GVfs must.
- **A volume that does not answer.** A dead NFS server or a USB card that
  stopped responding blocks every read of its mount. `src/live.rs`
  `use_silent_volumes` reads each volume's `statvfs` off the UI thread each
  time the list changes; one that does not answer within 2 s shows dimmed in
  the sidebar and cannot be selected, and Fushi does not list, watch, name or
  draw the icons of what lies on it. A read that never returns holds only its
  own thread, which nothing joins; the kernel still waits for a read already
  sent to the disk before the process ends.
- **Connected servers.** A mount that only mountinfo lists (sshfs, NFS, CIFS,
  the GVfs FUSE folders) is a connected server with an eject button.
  `platform::eject` unmounts it with `fusermount3 -u` ([fusermount3]), then
  `umount` for a mount `fstab` marks `user` ([umount.8]); `-z` and `-l` force
  it after the busy alert.
- **Reference FMs.** Nautilus reads volumes through GIO's volume monitors,
  which GVfs implements ([gvfs]); COSMIC calls `gio::VolumeMonitor`
  ([C-gvfs]); Dolphin uses Solid inside KIO's places model ([K-places]).

**Network.** Browsing `network:///` is a GVfs backend ([gvfs]). Fushi's Network
place (Go ▸ Network, the Computer view's Network item) lists it with
`gio list -a standard::display-name,standard::target-uri network:///` off the UI
thread (`platform::network_items`, parsed in `src/platform/gvfs.rs`); an entry
opens through Connect to Server's `gio mount` (section 11). Without GVfs the
place is empty.

**Recents.**

- **Spec.** The Desktop Bookmark spec 0.8.5 defines
  `$XDG_DATA_HOME/recently-used.xbel`: XBEL 1.0, one `bookmark` per URI with
  `added`, `modified` and `visited`, a mandatory `mime:mime-type` and
  `bookmark:applications` ([bookmark-spec]). GTK 4 writes that file
  ([GTK-recent]).
- **Writers.** Nautilus adds each file it opens ([N-program-choosing]).
- **COSMIC.** It reads it with the `recently-used-xbel` crate ([C-recents]).
- **Fushi.** `src/platform/recents.rs` reads and rewrites it as GLib's
  GBookmarkFile does, with GTK's 1000-item and 30-day limits. `platform::open`
  adds each file it opens; `platform::recents()` lists them. Adding the files
  Fushi opens is a writer that every BK document app needs, so it belongs in BK.

**Trash item.** Count entries of every `info/` directory (section 2). The icon
is `user-trash` or `user-trash-full` ([icon-naming]), as COSMIC does
([C-trash]).

**Sidebar glyphs.** BK's `Symbol` already has `House`, `Folder`, `Document`,
`Clock`, `ArrowDownCircle`, `DesktopComputer`, `InternalDrive`,
`ExternalDrive`, `Network`, `Trash`, `Tag` and `Eject`
(`crates/bk/src/symbol.rs`). The sidebar draws those and needs no icon theme.

## 2. Trash

**Spec.** Trash spec 1.0 (2014) ([trash]).

- The home trash is `$XDG_DATA_HOME/Trash` with `files/` and `info/`.
- A file on another device goes to `$topdir/.Trash/$uid` if `$topdir/.Trash`
  has the sticky bit and is not a symlink; otherwise to `$topdir/.Trash-$uid`,
  created at once without a prompt.
- If neither works, the implementation trashes into the home trash or refuses.
  It **must** warn on refusal and **must not** delete without confirmation.
- The `.trashinfo` file is created first, atomically, with `O_EXCL`. It holds
  `[Trash Info]`, `Path=` (URL-escaped bytes; relative to `$topdir` under a
  top directory) and `DeletionDate=YYYY-MM-DDThh:mm:ss` in local time. The
  spec's own example drops the dashes, so read both.
- `directorysizes` (new in 1.0) caches `[size] [mtime of the .trashinfo] [escaped name]`
  per trashed directory. It is written to a temp file and renamed.

**Reference FMs.**

- Nautilus trashes through GIO and lists `trash:///`, a GVfs backend
  ([gvfs]).
- KIO has its own trash worker ([K-trash]).
- COSMIC uses `gio` `trash:///` behind its `gvfs` feature. Without it, every
  trash call returns "not supported" ([C-trash-gvfs], [C-trash-fallback]).
- The Trash portal is for sandboxed apps only ([P-trash]).

**Fushi.** About 250 lines with tests, no crate:

1. Find the trash: same `st_dev` as `$HOME` → home trash; else walk up the
   ancestors while `st_dev` stays the same to find `$topdir`. Try
   `.Trash/$uid`, then `.Trash-$uid`.
2. Neither works (a read-only or FAT stick without rights) → ask "Delete
   immediately?", as Finder does.
3. `OpenOptions::create_new` the `info/<name>.trashinfo`, adding a counter to
   `name` on `EEXIST`. Then `rename(2)` the file into `files/<name>`. If that
   fails, remove the info file.
4. `Path=` reuses the escaping of `ctappearance::file_uri` without its
   `file://`. `DeletionDate` uses `libc::localtime_r`.
5. **Put Back** reads `Path`, renames back with `renameat2(RENAME_NOREPLACE)`
   ([rename.2]), opens the conflict dialog on `EEXIST`, then removes the info
   file.
6. **Empty Trash** removes `files/<name>` first and the info file last in each
   trash dir. A crash leaves only a stale info file, which listing skips.
7. Write `directorysizes` only when Fushi computes a trash size anyway (Empty
   Trash dialog, Get Info on the Trash). The spec says SHOULD.
8. Watch every `info/` with inotify for the Trash window and the full or empty
   icon.
9. Delete Immediately takes Shift+Delete, the key of Nautilus and Dolphin
   (`platform::DELETE_IMMEDIATELY_SHORTCUT`). Finder's ⌥⌘⌫ would be
   Ctrl+Alt+Backspace, which Malaysia's compositor takes to end the session.
   macOS keeps ⌥⌘⌫. A focused text field keeps Backspace and Delete under any
   modifier (BK's Linux seat), so neither deletes a file while a name is edited.

**BK.** Yes. It is `NSWorkspace.recycle` and `FileManager.trashItem`, which
BK's gap list marks absent (`docs/research/appkit-gap.md`).

## 3. File type and icons

**Spec.** shared-mime-info 0.21 (2018) ([smi]).

- **Files.** `update-mime-database` writes, under each `mime/` of
  `$XDG_DATA_HOME` and `$XDG_DATA_DIRS`: `globs2` (`weight:type:glob[:flags]`),
  `magic` (binary, starts with `MIME-Magic\0\n`), `subclasses`, `aliases`,
  `icons`, `generic-icons`, one `MEDIA/SUBTYPE.xml` per type with its
  translated `comment`, and `mime.cache`, a binary copy of all of them.
- **Order.** The `user.mime_type` xattr MAY set the type ([smi], [cea]). Then:
  the glob match with the biggest weight and longest pattern; magic only when
  no glob or conflicting globs match; with no magic, `text/plain` if the first
  128 bytes have no control characters, else `application/octet-stream`.
  Non-regular files are `inode/directory`, `inode/symlink` and so on.
- **Icon name.** The `icons` entry, or the type with `/` turned into `-`; then
  `generic-icons`, or the media type plus `-x-generic` (`video-x-generic`)
  ([smi]).

**Reference FMs.** Nautilus uses GIO content types ([gio-content-type]).
Dolphin uses Qt's `QMimeDatabase`, which reads the same database
([qmimedatabase]). COSMIC uses the `xdg-mime` crate and falls back to
`mime_guess` ([C-mime-icon]).

**Fushi.**

- `src/platform/mime.rs` reads `globs2`, `magic`, `aliases`, `subclasses`,
  `icons` and `generic-icons`, with one test per rule. `platform::kind` uses it.
- The Get Info "Kind" is the `comment` of `MEDIA/SUBTYPE.xml`, read with
  `quick-xml` in the user's language.
- Magic runs only when the globs fail or conflict, in the spec's checking
  order. The `magic` file parser is short, so Fushi needs no `xdg-mime`.
- **BK.** Yes: it is the `UTType` gap D13 of `docs/research/appkit-gap.md`.

**Icon theme.** Icon Theme spec 0.13 and Icon Naming spec 0.8.90
([icon-theme], [icon-naming]).

- **Lookup.** Base dirs are `$HOME/.icons`, `$XDG_DATA_DIRS/icons` and
  `/usr/share/pixmaps`, in that order. `index.theme` lists directories with
  `Size`, `Scale`, `Type` (`Fixed`, `Scaled`, `Threshold`) and `Inherits`.
  `hicolor` is the last fallback.
- **Theme.** Malaysia's theme is `malaysia-icon-theme` (BK ADR 0081). Fushi
  reads its `index.theme`, follows `Inherits`, then `hicolor`.
- **Fushi.** `src/platform/icon_theme.rs` does the lookup for `platform::icon`.
  The theme name is GTK's `gtk-icon-theme-name` in `settings.ini`, which
  Malaysia's settings and KDE Plasma write; else GNOME's GSettings key
  `org.gnome.desktop.interface icon-theme`, read with `gsettings`; else
  `Adwaita`, GTK 4's default ([gtk-settings]). The base dirs add
  `$XDG_DATA_HOME/icons` after `~/.icons`, as GTK does. XPM is skipped: BK decodes only PNG and SVG.
  BK's `use_artwork(path)` loads the chosen file off the main thread with a
  cache (`crates/bk/src/media.rs`).
- **BK.** Not now: ADR 0081 says the kit does not read the theme. Moving this
  into BK reopens ADR 0081 (gap D13 already notes it).

**Special folders.**

- Nautilus maps the user dirs to `folder-documents`, `folder-download`,
  `folder-music`, `folder-pictures`, `folder-projects`, `folder-publicshare`,
  `folder-templates` and `folder-videos`, plus `-symbolic` forms; home is
  `user-home` ([N-file-utilities], [N-icons]).
- COSMIC adds `user-desktop` for the desktop ([C-item]).
- Fushi uses the same names, `folder` otherwise, `folder-remote` for network
  mounts, and UDisks2's `HintIconName` for drives.

## 4. Thumbnails and Quick Look

**Spec.** Thumbnail Managing Standard ([thumb]). Its history lists 0.9.0
(2020, x-large and xx-large); its header still says 0.8.0.

- **Dirs.** `$XDG_CACHE_HOME/thumbnails/{normal,large,x-large,xx-large}` hold
  128, 256, 512 and 1024 px PNGs ([thumb-dir]).
- **Name.** The MD5 of the canonical URI, in hex, plus `.png`.
- **Keys.** `Thumb::URI` and `Thumb::MTime` (seconds) are required tEXt keys. A
  thumbnail is valid only when `Thumb::MTime` equals the file's mtime.
- **Writes.** Write a temp file in the same dir and `rename` it. Dirs are 700,
  files 600 ([thumb-save]).
- **Failures.** An empty PNG with the same keys goes in
  `fail/<app>-<version>/` ([thumb-fail]).

**Thumbnailers.**

- **Files.** A `.thumbnailer` file in `$XDG_DATA_DIRS/thumbnailers` has a
  `[Thumbnailer Entry]` group with `TryExec`, `Exec` (`%u` URI, `%i` path,
  `%o` output, `%s` size) and `MimeType` ([G-thumbnail]).
- **Nautilus.** gnome-desktop runs them inside `bwrap` with seccomp
  ([G-thumbnail-script], [N-thumbnails]).
- **Thunar.** It asks tumbler on D-Bus: `org.freedesktop.thumbnails.Thumbnailer1`
  at `/org/freedesktop/thumbnails/Thumbnailer1`,
  `Queue(as uris, as mime_types, s flavor, s scheduler, u handle_to_unqueue) → u`,
  with `Ready`, `Error` and `Finished` signals ([tumbler], [T-thumbnailer]).
  Tumbler also runs `.thumbnailer` files ([tumbler-desktop]).
- **libfm-qt** runs `.thumbnailer` files itself ([libfm-thumbnailer]).
- **COSMIC.** It runs them itself without a sandbox, writes the cache with the
  `md-5` and `png` crates, and ships its own thumbnailer for `.exe` files
  ([C-thumbnailer], [C-thumbnail-cacher], [C-thumbnailer-file]).

**Fushi.** `platform::thumbnail` on Linux (`src/platform/linux.rs`), with the
pure rules in `src/platform/thumbnail.rs`, tested on every OS.

1. Look in the cache first, in the flavor at or above the pixels the grid needs
   at the window's scale. A thumbnail counts only when its `Thumb::URI` and
   `Thumb::MTime` both match the file (`thumbnail::is_current`).
2. On a miss, queue the file for one worker thread, so the UI thread never
   decodes. The views draw the type icon meanwhile; `changed_icons` and the icon
   wakers redraw them when the thumbnail lands.
3. The worker skips a file that has a current failure record in any
   `fail/<app>/` dir, so neither Fushi nor another app's failure is retried
   until the file changes.
4. Pictures Skia reads (PNG, JPEG, WebP, GIF, BMP, ICO, SVG): BK's
   `symbol::fit_png` decodes them and scales them down. `thumbnail::with_keys` writes `Thumb::URI` and
   `Thumb::MTime` as tEXt chunks right after the header.
5. Other types, other pictures included: the first `.thumbnailer` for the MIME type in
   `$XDG_DATA_HOME/thumbnailers`, then `$XDG_DATA_DIRS/thumbnailers` (a file
   name hides the same name later), whose `TryExec` is installed. It runs in
   `bwrap` with `--unshare-all` (no network), no environment but `PATH`, a
   private `/proc`, the system
   dirs and the program read-only, the file at `/tmp/input.<extension>` and an
   output dir, and is killed after 30 s. A probe runs `true` in the same
   sandbox first, so a `bwrap` that cannot build it marks no file as failed. A thumbnailer parses untrusted files, so it never runs unsandboxed:
   without a working `bwrap` the file keeps its type icon.
6. Writes follow the spec: a temp file renamed in place, dirs 0700, files 0600.
   A failure writes a 1×1 PNG with the keys to `fail/fushi-<version>/`.
7. MD5: written from RFC 1321 in `src/platform/thumbnail.rs` and tested with the
   RFC's own vectors ([rfc1321]).
8. The URI must match GLib's byte for byte, or GTK apps and Fushi keep two
   thumbnails per file. GLib's file URIs escape `;` ([G-gconvert]), and so does
   `ctappearance::file_uri` since BK's fix.

**Quick Look.**

- **Sushi.** Nautilus calls Sushi: bus `org.gnome.NautilusPreviewer`, path
  `/org/gnome/NautilusPreviewer`, interface `org.gnome.NautilusPreviewer2`
  ([N-previewer]). Its methods are
  `ShowFile(s uri, s windowHandle, b closeIfAlreadyShown, s activationToken)`
  and `Close()`, with `SelectionEvent`, `NavigateTo`, `Rename` and `Trash`
  signals ([sushi]).
- **Window handle.** It is an exported Wayland handle. BK does not bind
  xdg-foreign ([BK-platform]).
- **Fushi.** It draws its own panel: images through `use_artwork`, text from the
  first 64 KiB, everything else as the `xx-large` thumbnail with name, kind and
  size. This needs no GNOME stack and no new protocol.

## 5. Open, Open With, default apps

**Desktop entries.** Desktop Entry spec 1.5 ([desktop-entry]).

- **IDs.** The ID is the path under `applications/` with `/` as `-`. The first
  one found in `$XDG_DATA_HOME`, then `$XDG_DATA_DIRS`, wins ([de-naming]).
- **Keys.** `Type`, `Name`, `Exec`, `TryExec`, `Icon`, `MimeType`,
  `NoDisplay`, `Hidden`, `OnlyShowIn`/`NotShowIn`, `Terminal`,
  `DBusActivatable` and `Actions` ([de-keys]).
- **Exec, in order** ([de-exec]):
  1. Undo the string escapes (`\s`, `\n`, `\t`, `\r`, `\\`).
  2. Split on spaces, keeping double-quoted arguments and their `\"`, `` \` ``,
     `\$`, `\\` escapes.
  3. Expand the field codes. At most one of `%f %u %F %U` appears. `%F`,
     `%U` and `%i` stand alone. `%f` with several files launches one process
     per file.

**Associations.** mimeapps spec 1.0.1 ([mimeapps]).

- **Files.** The lookup order is `$XDG_CONFIG_HOME/$desktop-mimeapps.list`,
  `$XDG_CONFIG_HOME/mimeapps.list`, the same two in `$XDG_CONFIG_DIRS`, then
  the deprecated `$XDG_DATA_HOME/applications` ones, then `$XDG_DATA_DIRS/applications`
  ones ([mimeapps-file]). `$desktop` is each part of `XDG_CURRENT_DESKTOP` in
  lowercase: `x-malaysia` on Malaysia.
- **Groups.** `[Added Associations]`, `[Removed Associations]` and
  `[Default Applications]` ([mimeapps-assoc], [mimeapps-default]). Walk from
  the most specific type to the least, using `subclasses` and `aliases` from
  section 3.
- **Setting a default** writes `[Default Applications]` in
  `$XDG_CONFIG_HOME/mimeapps.list`. The app must also be associated with the
  type, so add it to `[Added Associations]` when its `MimeType` lacks it
  ([mimeapps-default]). Keep every other line; other tools share the file.

**Launching.**

- **D-Bus.** `DBusActivatable=true`: call `org.freedesktop.Application.Open(as uris, a{sv} platform_data)`
  on the bus name equal to the ID, at the path made from it (`.` to `/`, `-` to
  `_`) ([de-dbus]).
- **Exec.** Otherwise spawn the expanded `Exec`.
- **Focus.** Either way, pass an xdg-activation token: `activation-token` in
  `platform_data`, or `XDG_ACTIVATION_TOKEN` in the child's environment
  ([xdg-activation]). BK's `portal::activation_token(app_id)` asks for one
  tied to the latest key press or click. Fushi sets it as `activation-token`
  and `desktop-startup-id`, or `XDG_ACTIVATION_TOKEN` and `DESKTOP_STARTUP_ID`,
  as GLib's launch context does.
- **systemd.** Desktops should put each launched app in
  `app-<launcher>-<id>@<random>.service` ([systemd-de]). That is a later step.
- **Terminal apps.** `Terminal=true` needs a terminal. The Terminal Intent spec
  (draft 0.1) finds one through `Implements=org.freedesktop.Terminal1`
  ([terminal-intent], [intent-apps]). v1 hides those apps from Open With.

**Reference FMs.**

- Nautilus launches with `g_app_info_launch` and a GDK launch context, and adds
  the file to recents ([N-program-choosing]).
- COSMIC splits `Exec` with `shlex`, expands the codes itself, and edits
  `mimeapps.list` through `cosmic-mime-apps` ([C-mime-app]).

**Portal and xdg-open.**

- **Portal.** The OpenURI portal (version 5) is the sandboxed path. `OpenURI`
  refuses `file://`; local files go through `OpenFile(s, h fd, a{sv})`
  ([P-openuri]). BK's `portal::open_file(path, ask)` calls `OpenFile`
  (`platform/linux/portal.rs`). Fushi itself is not sandboxed and launches
  directly; Open With ▸ Other… asks the desktop's chooser through `open_file`
  with `ask`.
- **xdg-open.** On an unknown desktop it runs its generic path,
  `xdg-mime query default`, which reads `mimeapps.list` ([xdg-open]). When
  Fushi writes that file, `xdg-open` agrees with it.
- **Fushi.** `src/platform/desktop_entry.rs` and `src/platform/mimeapps.rs`
  back `platform::open`, `open_with_apps`, `open_with` and Get Info's Change
  All… (`set_default_app`, which writes `[Default Applications]` in
  `$XDG_CONFIG_HOME/mimeapps.list`). A desktop-specific
  list only sets defaults. Terminal apps are hidden until the Terminal Intent
  spec settles.

**BK.** Yes: desktop entries, `mimeapps.list`, launch with a token, and
`open_file`. They are `NSWorkspace.open(_:withApplicationAt:)` and
`urlForApplication(toOpen:)`, which the gap list marks missing.

## 6. org.freedesktop.FileManager1

**Spec.** Bus name and interface `org.freedesktop.FileManager1`, path
`/org/freedesktop/FileManager1` ([fm1]).

- `ShowFolders(as URIs, s StartupId)` opens each folder.
- `ShowItems(as URIs, s StartupId)` opens each parent and selects the item.
- `ShowItemProperties(as URIs, s StartupId)` opens a properties window.
- The OpenURI portal's `OpenDirectory` calls `ShowItems`, so every sandboxed
  app's "Show in folder" reaches it ([P-openuri]).

**Reference FMs.**

- **Nautilus** serves all three. `ShowItems` opens the parent with the file
  selected ([N-fdo-dbus], [N-fdo-xml]). It adds an `OpenLocations` property and
  `org.gnome.Nautilus.FileOperations2` (`CopyURIs`, `TrashURIs`, `Undo`…) for
  GNOME's own shell ([N-ops2]).
- **Dolphin** queues for the name (`QueueService`) ([D-dbus]).
- **Thunar** serves it too ([T-dbus]).
- **COSMIC** serves it from its applet process and only spawns `cosmic-files`
  with the URIs, so nothing gets selected ([C-fm1]).

**Fushi.**

- Serve the interface with `zbus` on its own connection.
- `ShowFolders` opens a window per folder (BK `WindowGroup::for_value`).
  `ShowItems` opens the parent and selects. `ShowItemProperties` opens Get Info.
- A non-empty `StartupId` is the activation token for the new window.
- Ship the D-Bus service file of section 14, so a call starts Fushi.
- **Today.** `src/main.rs` serves it before any window opens, and each call goes
  through BK's `Instance::open` to the window's `on_open_url`, as a second
  `fushi` does. `data/org.freedesktop.FileManager1.service` starts plain `fushi`
  until the windowless start is checked on Linux.
- **BK.** The server stays in Fushi. The client
  (`NSWorkspace.activateFileViewerSelecting`, one `ShowItems` call) goes into
  BK.

## 7. File operations and live updates

**Copy.**

- `std::fs::copy` uses `copy_file_range`, `sendfile` or `splice` and copies the
  permission bits only ([std-copy]).
- Fushi also copies the times with `File::set_times` ([std-file]) and the
  `user.*` xattrs (tags, comments) with `llistxattr`, `lgetxattr` and
  `lsetxattr` ([xattr.7]).
- Symlinks are copied as links. Directories are walked with `read_dir`.

**Move, rename, duplicate, new folder.**

- **Move.** `rename(2)`. On `EXDEV`, copy, then delete the source after the
  whole copy succeeds.
- **Rename.** `renameat2(RENAME_NOREPLACE)` never replaces a file. `EEXIST`
  opens the conflict dialog ([rename.2]). `nix` has `renameat2` ([nix]).
- **Duplicate** copies to "name copy". **New Folder** creates "untitled folder".
  Both are Finder's names and use `create_new` or `create_dir` in a counter
  loop.

**Compress and extract.**

- **Nautilus** uses gnome-autoar (libarchive) and offers ZIP, encrypted ZIP,
  `.tar.xz` and `.7z` ([N-compress], [autoar]).
- **Dolphin** gets Compress from Ark's file item action ([ark]).
- **COSMIC** links `zip`, `tar`, `flate2`, `bzip2` and `lzma-rust2`
  ([C-cargo], [C-archive]).
- **Fushi Compress** writes a ZIP as Finder does: local headers, `deflate`
  from `flate2`, CRC-32 from `crc32fast`, the central directory, the UTF-8 name
  flag and Unix modes ([appnote]). Skip ZIP64 at first and refuse inputs over
  4 GiB; that limit gets a `shortcut:` comment.
- **Fushi Extract** opens the archive with its default app (section 5) in v1.
  In-process ZIP and `.tar.gz` use the same two crates later.

**Undo.**

- Nautilus keeps one undo step ([N-undo-manager]) for create, rename, batch
  rename, trash, permissions, extract, compress and copy/move
  ([N-undo-ops]).
- KIO keeps undo and redo stacks ([K-undo]).
- COSMIC undoes only a trash, from a toast ([C-app]).
- Finder undoes many steps. Fushi keeps a stack of inverse operations: copy →
  trash the copies; move and rename → move back; trash → put back; new folder
  → trash it.
- **BK.** BK's `UndoManager<T>` stores value snapshots
  (`crates/bk/src/app/undo.rs`) and cannot undo a file system. Fushi reuses its
  `UNDO` and `REDO` actions. Command undo (`NSUndoManager.registerUndo`) is a
  BK piece.

**Progress and conflicts.** Run each job on a worker thread. Show BK's
`ProgressView`, and ask Replace, Keep Both, Skip or Stop with "Apply to All" in
BK's `Alert`.

**Clipboard and drag.**

- **Clipboard MIME types.** `text/uri-list` everywhere.
  `x-special/gnome-copied-files` holds `copy` or `cut`, then the URIs
  ([N-clipboard]). KDE marks a cut with `application/x-kde-cutselection`
  ([K-paste]).
- **Sandboxed receivers** get a key under `application/vnd.portal.filetransfer`
  from the FileTransfer portal: `StartTransfer`, `AddFiles(key, ah fds)`
  ([P-filetransfer]). KDE adds it in `KUrlMimeData::exportUrlsToPortal`
  ([K-urlmimedata]).
- **BK.** BK's Linux pasteboard holds text only and its drag offers
  `text/uri-list` ([BK-platform]). File clipboard types and the FileTransfer
  key are BK backend work; they go straight into BK.

**Live updates.**

- **Kernel.** inotify watches one directory, not its subtree. A full queue
  sends `IN_Q_OVERFLOW`, and `max_user_watches` limits the number of watches
  ([inotify.7]).
- **Reference FMs.** Nautilus monitors each open folder through GIO
  ([N-monitor]). COSMIC uses `notify-debouncer-full` ([C-cargo], [C-app]).
- **Fushi.** One `nix` inotify watch per open folder, as
  `ctappearance/src/watch.rs` does for appearance files. Coalesce events for
  about 100 ms and rescan on `IN_Q_OVERFLOW`. Also watch `user-dirs.dirs`, the
  bookmarks file, `mimeapps.list`, every `Trash/info` and `recently-used.xbel`.
  Mount changes come from `poll` on mountinfo (section 1).
- **Today.** `platform::watch` (`src/platform/inotify.rs`; kqueue on macOS)
  watches the folders a window shows: the current one, expanded list rows and
  open columns (`src/live.rs`). A burst of 100 ms (`src/platform/burst.rs`)
  lists them again. It also watches GTK's settings folders, so an icon theme
  change shows at once. The other files above are not watched yet.

## 8. Tags and comments

**Spec.**

- The Common Extended Attributes page defines `user.xdg.comment`,
  `user.xdg.origin.url` and `user.mime_type`. It does not define tags ([cea]).
- KDE stores tags in `user.xdg.tags`, comma-separated, a rating in
  `user.baloo.rating` and the comment in `user.xdg.comment`
  ([K-usermetadata]).
- Nautilus has no tags. Its Starred list lives in its own TinySPARQL database
  at `$XDG_DATA_HOME/nautilus/tags` ([N-tag-manager]). COSMIC has none.

**Limits.** `user.*` attributes exist only on regular files and directories.
On ext4 all names and values of a file share one block. Not every file system
has them ([xattr.7]).

**Fushi.**

- Tags are names in `user.xdg.tags`, so Dolphin shows the same tags. The
  comment is `user.xdg.comment`.
- Linux has no tag color. Fushi keeps Finder's colors per tag name (Red,
  Orange, Yellow, Green, Blue, Purple, Gray) in its own config.
- Copies keep the attributes (section 7). On a file system without them, tags
  are lost; Fushi says so once.
- The sidebar's tag list finds files with the search walk of section 9.
- Customize Folder keeps a folder's figure or emoji in `user.fushi.folder`; the
  color is its last color tag. For Dolphin, Nautilus and Nemo, Fushi also
  names the look in `.directory` `Icon=` and GVfs `metadata::custom-icon-name`
  (through `gio`), and a folder's own image is `.folder.png` named in both
  ([folder-customization.md](finder-behavior/folder-customization.md#6-proposal-for-fushi-and-bk)).

## 9. Search

**GNOME: LocalSearch.**

- Nautilus has four engines: LocalSearch, a simple walk, recents and the open
  folder ([N-search-engine]).
- It reaches LocalSearch through TinySPARQL on the bus name
  `org.freedesktop.Tracker3.Miner.Files` ([N-localsearch]).
- The endpoint is `org.freedesktop.Tracker3.Endpoint` at
  `/org/freedesktop/Tracker3/Endpoint` ([tinysparql-endpoint]).
  `Query(s query, h output_stream, a{sv} arguments) → as` writes rows to the
  pipe. Each row is host-endian: `i32` column count, `i32` types, `i32`
  offsets, then NUL-terminated strings ([tinysparql-src]).
- Nautilus queries with `fts:match` ([N-search-localsearch]).

**KDE: Baloo.** It has no D-Bus query API. Baloo's search store opens the index
in-process ([baloo-searchstore]). Fushi cannot use it without KDE's library.

**COSMIC.** A parallel walk with `ignore::WalkBuilder` and a regex
([C-search]).

**Fushi.**

- **v1.** A worker thread walks from the current folder (or home for "This
  Mac"). It matches names case-insensitively, skips dot entries, stays on one
  device, and streams results.
- **Today.** `platform::search` (`src/platform/search.rs`) asks LocalSearch's
  `Endpoint.Query` first when `org.freedesktop.Tracker3.Miner.Files` runs, then
  walks for what the index left out, as Nautilus pairs its LocalSearch and
  simple engines. The query matches names, and contents through `fts:match`;
  `search::fts_terms` turns each typed word into a prefix term, so no FTS
  operator reaches the index. macOS asks Spotlight (`mdfind -onlyin`, names and
  contents). The window shows the results of the typed text for This Mac in
  place of the folder; tokens are not built.
- **Keywords.** `search::parse` reads Finder's `kind:`, `tag:`, `name:`,
  `date:`/`modified:` and `created:` out of the typed text. LocalSearch gets
  the remaining words; its rows and the walk's entries must meet every
  criterion (`platform::search::meets`): the kind by the file's shared-mime-info
  type, the tag by `user.xdg.tags`, the dates by `statx` times. macOS turns
  them into a Spotlight predicate (`kMDItemContentTypeTree`, `kMDItemUserTags`,
  `kMDItemFSName`, `kMDItemFSContentChangeDate`, `kMDItemFSCreationDate`).
  `OR` between keywords and `-` before one make Any groups and negations;
  Linux checks them on every row and entry, as the other criteria.
- **Saved searches.** Fushi's own `.fushi-search` key files (desktop-entry
  syntax: group `[Fushi Search]`, `Version`, `Query` with the field's text and
  keywords, `Scope` as a file URI) under `$XDG_DATA_HOME/fushi/saved-searches`;
  Nautilus dropped its saved searches and Dolphin keeps `baloosearch:` URLs in
  `user-places.xbel`, so there is no shared format. The sidebar lists them from
  Fushi's settings (`saved_searches`), not GTK's bookmarks.

## 10. Get Info

- **Times and size.** `std::fs::Metadata` gives size, blocks, mode, uid, gid
  and times. `created()` is `statx`'s birth time on Linux 4.11 and later
  ([std-metadata], [statx.2]).
- **Owner and group.** `nix::unistd::User::from_uid` and `Group::from_gid`
  give names ([nix]). Only root changes the owner. The owner may move a file to
  any group it belongs to ([chown.2]). Fushi shows the owner read-only and lets
  the group change.
- **Permissions.** `std::fs::set_permissions`.
- **ACLs.** They live in `system.posix_acl_access` and `system.posix_acl_default`
  ([acl.5], [xattr.7]); the binary layout is in the kernel header
  ([posix-acl-xattr]). Dolphin edits them with KIO's ACL widget
  ([K-acl]); Nautilus's properties window has no ACL code
  ([N-properties]). Fushi shows "Custom access" when the attribute exists and
  does not edit it.
- **Kind** comes from section 3. **Tags and comments** from section 8.
- **Free space** comes from `statvfs` (`src/folder.rs` `available_space`),
  read off the UI thread (`src/live.rs` `use_free_space`).
- **Open with.** Linux has no per-file app association. "Change All…" sets the
  type's default as in section 5, as COSMIC's `set_default` does
  ([C-mime-app]). Fushi omits the per-file choice.
- **Omitted.** Hide extension has no Linux equivalent.
- **Disabled.** Locked and Stationery pad show in General, disabled. Stationery
  pad has no Linux equivalent. The nearest lock, `FS_IMMUTABLE_FL`
  (`chattr +i`), needs `CAP_LINUX_IMMUTABLE` ([ioctl_iflags.2]), which a file
  manager does not hold. On macOS they set FinderInfo's `kIsStationery` and
  BSD's `UF_IMMUTABLE`.

## 11. Connect to Server

- **GVfs.** It is the virtual file system of GIO, with SFTP, SMB, DAV and other
  backends. A FUSE daemon shows active mounts to non-GIO programs ([gvfs]),
  at `$XDG_RUNTIME_DIR/gvfs` ([gvfsd-fuse]).
- **Reference FMs.** Nautilus mounts through GIO and GVfs ([gvfs]). Dolphin
  uses the SMB and SFTP workers of kio-extras ([kio-extras]). COSMIC calls
  `mount_enclosing_volume` with a GIO mount operation for the password
  ([C-gvfs]).
- **What Fushi does.** Without GIO there is no supported client API, so Fushi
  runs GLib's `gio mount <uri>`, which asks for credentials on stdin
  ([gio-mount]). A Rust SMB or SFTP client is out of scope.

**Fushi.** `src/connect.rs` (the sheet), `platform::connect` and
`platform::can_connect` (`src/platform/linux.rs`), the prompt and share rules in
`src/platform/gvfs.rs`, tested on every OS.

1. **Enable.** Go ▸ Connect to Server (⌘K) and the toolbar palette's Connect
   item turn on when `gio` is installed and GVfs's FUSE folder exists.
2. **Sheet.** The Server Address field takes a URI (`smb://`, `sftp://`,
   `dav://`, `davs://`, `ftp://`); a bare name means `smb://`, as Finder
   assumes. Connect closes it and the window shows "Connecting to …".
3. **Mount.** A worker thread runs `gio mount <uri>` in the C locale with piped
   stdin. When gio waits for `User`, `Domain` or `Password`, the sheet asks for
   it: each time, in a secure field for the password. The answer goes to gio's
   stdin only, never to a file or a log. A question, such as an unknown host
   key, shows its choices as buttons. Cancel kills gio.
4. **Open.** On success the share is the new folder of
   `$XDG_RUNTIME_DIR/gvfs/` ([gvfsd-fuse]), such as
   `sftp:host=example.org,user=ana`, or the one that names the host when it was
   mounted already. The window opens it.
5. **Show.** Each share folder is a volume: under Locations with an eject
   button, as the start of the path bar, and named as Finder names a server's
   volume, an SMB share by its share and the others by their host
   (`gvfs::share_label`). The volume watcher reads the FUSE dir every 2 s, as a
   GVfs mount adds no mountinfo line.
6. **Eject.** `gio mount -u <uri>`, the URI rebuilt from the folder name
   (`gvfs::share_uri`).
7. **macOS.** The test platform hands the URI to `open`, so Finder's own sheet
   asks and mounts.

**Not yet.** The favorite servers with + and −, a keyring for passwords, and the
URI's path inside the share (the window opens the share's top).

## 12. AirDrop, iCloud and Share

- **AirDrop.** Linux has none. KDE Connect and LocalSend are separate apps
  ([kdeconnect], [localsend]). Fushi omits it (`AGENTS.md` rule 6).
- **iCloud Drive.** Linux has none. Fushi omits it.
- **Share.** The desktop portals have no share sheet; their interfaces are
  listed in [P-index]. The Email portal (version 4) takes
  `ComposeEmail(s parent_window, a{sv} options)` with `attachment_fds`
  ([P-email]).
  - Fushi's Share menu has Email (through the portal) and Copy.
  - Malaysia's own portal needs an Email backend for it.
  - **BK.** `portal::compose_email` belongs next to `portal::open_uri`.

## 13. Eject, burning and Services

**Eject.** Through UDisks2 ([udisks-fs], [udisks-drive]).

1. `Filesystem.Unmount(a{sv})` on every mounted filesystem whose `Block.Drive`
   is the drive. A busy one fails with `DeviceBusy`. Offer Force, which is the
   `force` option.
2. Then `Drive.PowerOff` when `CanPowerOff` (a USB stick, safe to remove), or
   `Drive.Eject` when `Ejectable` (an optical disc).
3. COSMIC does the same through GIO's `eject_with_operation` and
   `unmount_with_operation` ([C-gvfs]).
4. Locked LUKS drives (`Encrypted.Unlock`) come after v1 ([udisks]).

**Burning.** Brasero and K3b are separate apps ([brasero], [k3b]). Fushi omits
burning.

**Services.** Linux has no system-wide Services menu.

- Nautilus runs scripts from `$XDG_DATA_HOME/nautilus/scripts`
  ([N-file-utilities]).
- Dolphin reads service menus: `Type=Service` desktop files with `MimeType`
  and `Actions` in `~/.local/share/kio/servicemenus`. A local one must be
  executable ([D-servicemenus]).
- Fushi's Services submenu has one item, for a single picture: Set Desktop
  Picture, which calls BK's `portal::set_desktop_image`, the Wallpaper portal's
  `SetWallpaperFile` with `set-on` `background` and no preview ([P-wallpaper]).
  KDE's service menus show under Quick Actions (section 5).
- **Open in Terminal**, in a path bar folder's menu, runs the terminal
  xdg-terminal-exec picks ([xdg-terminal-exec], a proposal; the Terminal
  Intent spec is a draft D-Bus interface, [terminal-intent]). The first
  installed entry named in `<desktop>-xdg-terminals.list` or
  `xdg-terminals.list` (config dirs, then each data dir's `xdg-terminal-exec/`)
  wins; else the first installed `TerminalEmulator` with `X-TerminalArgExec`.
  It opens at the folder through `X-TerminalArgDir`, or starts there without
  it (`src/platform/linux.rs` `open_in_terminal`).

## 14. Packaging

Nautilus ships a desktop file with `DBusActivatable=true` and
`MimeType=inode/directory;…`, two D-Bus service files (its id and
`org.freedesktop.FileManager1`), both with `SystemdService=`, a `Type=dbus`
user unit, metainfo, and hicolor icons ([N-desktop], [N-fm1-service],
[N-service], [N-unit], [N-data-meson]). COSMIC ships a desktop file without
D-Bus activation, metainfo, icons and a `.thumbnailer` ([C-desktop],
[C-justfile]).

Fushi ships these files:

1. `/usr/share/applications/org.malaysia.Fushi.desktop`:
   ```ini
   [Desktop Entry]
   Type=Application
   Name=Fushi
   Exec=fushi %U
   Icon=org.malaysia.Fushi
   Terminal=false
   StartupNotify=true
   DBusActivatable=true
   Categories=System;FileTools;FileManager;
   MimeType=inode/directory;
   Actions=new-window;

   [Desktop Action new-window]
   Name=New Window
   Exec=fushi --new-window
   ```
   `FileManager` requires `System` or `FileTools` ([menu-categories]). The
   file name is the app id, as D-Bus activation requires ([de-dbus]).
2. `/usr/share/dbus-1/services/org.malaysia.Fushi.service`:
   `[D-BUS Service]`, `Name=org.malaysia.Fushi`, `Exec=/usr/bin/fushi --gapplication-service`,
   `SystemdService=fushi.service` ([dbus-activation], [dbus-daemon]).
3. `/usr/share/dbus-1/services/org.freedesktop.FileManager1.service`: the
   same with `Name=org.freedesktop.FileManager1`. Only one package can own that
   path; Malaysia installs Fushi's instead of Nautilus's.
4. `/usr/lib/systemd/user/fushi.service`: `Type=dbus`,
   `BusName=org.malaysia.Fushi`, `ExecStart=/usr/bin/fushi --gapplication-service`,
   `PartOf=graphical-session.target`, as Nautilus's unit does ([N-unit]), plus
   `Restart=on-failure` and `WantedBy=graphical-session.target`. This
   matches Malaysia's "systemd user units started by D-Bus name" ([M-readme]).
5. `/usr/share/metainfo/org.malaysia.Fushi.metainfo.xml`: `component
   type="desktop-application"` with `id`, `name`, `summary`, `description`,
   `metadata_license` and `<launchable type="desktop-id">` ([appstream]).
6. `/usr/share/icons/hicolor/scalable/apps/org.malaysia.Fushi.svg` and
   `hicolor/symbolic/apps/org.malaysia.Fushi-symbolic.svg`, Nautilus's layout
   ([N-data-meson], [icon-theme]).
7. Malaysia, not Fushi, ships `/usr/share/applications/x-malaysia-mimeapps.list`
   with `[Default Applications]` and `inode/directory=org.malaysia.Fushi.desktop`.
   It is the distribution's desktop-specific default ([mimeapps-file]).
   It works once the session exports `X-Malaysia` ([M-roadmap],
   [onlyshowin]).

**Fonts.** Customize Folder's emoji glyphs need a colour emoji font that
fontconfig finds; without one they draw blank. A package depends on Noto Color
Emoji (nixpkgs `noto-fonts-color-emoji`, Debian `fonts-noto-color-emoji`,
Fedora `google-noto-color-emoji-fonts`), and Malaysia's image ships it among
its system fonts. BK's dev shell has it since barrierkit 7357a2e7.

**Disk.** A build from source of Fushi and BarrierKit needs about 6 GB for a
debug target with `CARGO_INCREMENTAL=0` (Skia's build included; measured
5.6 GB in the Linux box on 2026-12-01) and about 1.5 GB for a release one
(1.2 GB measured), plus the nix store of BK's dev shell. The box's
`check` keeps one such target per session and removes it past 8 GB
([testing.md](testing.md#in-the-linux-box), step 6).

**Start-up.** BK's `launch` (barrierkit 5dea78f7, `docs/barrierkit/13-app.md`,
single instance) covers both start-up needs.

- **Second run.** `src/main.rs` calls `launch`; a second `fushi ~/Downloads`
  sends `Open` with the folder, and the window shows it through `on_open_url`,
  as a FileManager1 `ShowFolders` does.
- **In the background, as Finder.** `src/main.rs` sets BK's
  `should_terminate_after_last_window_closed(false)`: closing the last window
  leaves the process running, with no idle expiry, and each `Activate` or
  `Open` (a second `fushi`, `gapplication launch org.malaysia.Fushi`, a
  `DBusActivatable` launch) opens a window again. Fushi has no Quit, as Finder.
- **Start without a window.** With `--gapplication-service`, as the unit and
  both D-Bus service files start it, `run` opens no window until a request
  asks. The unit (`data/fushi.service`) is `WantedBy=graphical-session.target`,
  so an enabled unit starts Fushi with the session.
- **End.** Stopping the unit or ending the session (`PartOf=`) sends SIGTERM,
  whose default action ends the process; systemd counts that a clean stop.
  Settings and folder views are written when they change, so nothing waits to
  be saved; a copy in progress stops where it is.

**Later.** Nautilus also serves `org.freedesktop.impl.portal.FileChooser` at
`/org/freedesktop/portal/desktop` on its own name ([N-portal]). Malaysia's own
portal can route FileChooser to Fushi the same way. Every BK `FileDialog` would
then show Fushi.

## Into BarrierKit

Each piece starts in Fushi and moves after it settles (`AGENTS.md` rule 2),
except the backend items, which go straight into BK. Each one gets its row in
BK's "Who provides what" table ([BK-platform]).

| Piece | BK place | Path |
|---|---|---|
| User dirs (`user-dirs.dirs`) | `ctappearance::xdg` | Fushi first (`src/xdg.rs` exists) |
| Trash (put, list, put back, empty) | new `trash` module | Fushi first |
| MIME type and comment from shared-mime-info | new module (`UTType`) | Fushi first |
| Desktop entries, `mimeapps.list`, launch with a token | `portal` / `platform/linux` | Fushi first |
| `portal::open_file` (OpenURI `OpenFile`) and `portal::compose_email` | `platform/linux/portal.rs` | Straight into BK |
| FileManager1 client (`ShowItems`) | `portal` | Straight into BK |
| File clipboard types and FileTransfer key in drags | `platform/linux/pasteboard.rs`, drag | Straight into BK |
| Command undo (`registerUndo`) | `app/undo.rs` | Fushi first |
| Recents writer (`recently-used.xbel`) | `document.rs` | Fushi first |
| `file_uri` escapes `;` as GLib does | `ctappearance` | Straight into BK |
| Second run forwards argv URIs; D-Bus-activated start without a window | `platform/linux/instance.rs`, app | Done (barrierkit 5dea78f7) |

## Order of work

1. Section 3 (kind and icons) and section 5 (Open, Open With) replace the three
   shortcuts in `src/platform/linux.rs`.
2. Section 1 adds bookmarks, UDisks2 volumes and mountinfo to the sidebar.
3. Section 7 adds copy, move, rename and live updates. Then section 2 (Trash)
   and its undo.
4. Section 14 packages Fushi, with section 6 (FileManager1) and the two BK
   start-up gaps.
5. Section 4 (thumbnails, Quick Look) and section 10 (Get Info).
6. Section 8 (tags), section 9 (search), Compress, and Eject.
7. Each piece that settled moves into BK (table above).

## Sources

<!-- Specs -->
[trash]: https://specifications.freedesktop.org/trash/1.0/
[thumb]: https://specifications.freedesktop.org/thumbnail/latest/
[thumb-dir]: https://specifications.freedesktop.org/thumbnail/latest/directory.html
[thumb-save]: https://specifications.freedesktop.org/thumbnail/latest/thumbsave.html
[thumb-fail]: https://specifications.freedesktop.org/thumbnail/latest/failures.html
[smi]: https://specifications.freedesktop.org/shared-mime-info/latest/
[icon-theme]: https://specifications.freedesktop.org/icon-theme/latest/
[icon-naming]: https://specifications.freedesktop.org/icon-naming/latest/
[desktop-entry]: https://specifications.freedesktop.org/desktop-entry/latest/
[de-naming]: https://specifications.freedesktop.org/desktop-entry/latest/file-naming.html
[de-keys]: https://specifications.freedesktop.org/desktop-entry/latest/recognized-keys.html
[de-exec]: https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html
[de-dbus]: https://specifications.freedesktop.org/desktop-entry/latest/dbus.html
[mimeapps]: https://specifications.freedesktop.org/mime-apps/latest/
[mimeapps-file]: https://specifications.freedesktop.org/mime-apps/latest/file.html
[mimeapps-assoc]: https://specifications.freedesktop.org/mime-apps/latest/associations.html
[mimeapps-default]: https://specifications.freedesktop.org/mime-apps/latest/default.html
[menu-categories]: https://specifications.freedesktop.org/menu/latest/additional-category-registry.html
[onlyshowin]: https://specifications.freedesktop.org/menu/latest/onlyshowin-registry.html
[xdg-terminal-exec]: https://github.com/Vladimir-csp/xdg-terminal-exec
[P-wallpaper]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Wallpaper.html
[terminal-intent]: https://specifications.freedesktop.org/terminal-intent/latest/
[intent-apps]: https://specifications.freedesktop.org/intent-apps/latest/
[bookmark-spec]: https://wiki.freedesktop.org/Specifications/desktop-bookmark-spec/
[fm1]: https://wiki.freedesktop.org/Specifications/file-manager-interface/
[cea]: https://wiki.freedesktop.org/CommonExtendedAttributes/
[xdg-user-dirs]: https://wiki.freedesktop.org/Software/xdg-user-dirs/
[user-dirs.5]: https://man.archlinux.org/man/user-dirs.dirs.5
[appstream]: https://www.freedesktop.org/software/appstream/docs/sect-Metadata-Application.html
[dbus-activation]: https://dbus.freedesktop.org/doc/dbus-specification.html#message-bus-starting-services
[dbus-daemon]: https://dbus.freedesktop.org/doc/dbus-daemon.1.html
[systemd-de]: https://systemd.io/DESKTOP_ENVIRONMENTS/
[xdg-activation]: https://wayland.app/protocols/xdg-activation-v1
[polkit]: https://www.freedesktop.org/software/polkit/docs/latest/polkit.8.html
[appnote]: https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT
[rfc1321]: https://www.rfc-editor.org/rfc/rfc1321

<!-- Services -->
[udisks]: https://storaged.org/doc/udisks2-api/latest/
[udisks-block]: https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Block.html
[udisks-fs]: https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Filesystem.html
[udisks-drive]: https://storaged.org/doc/udisks2-api/latest/gdbus-org.freedesktop.UDisks2.Drive.html
[udisks-opts]: https://storaged.org/doc/udisks2-api/latest/udisks-std-options.html
[P-index]: https://flatpak.github.io/xdg-desktop-portal/docs/api-reference.html
[P-openuri]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.OpenURI.html
[P-trash]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Trash.html
[P-email]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Email.html
[P-filetransfer]: https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileTransfer.html
[tumbler]: https://gitlab.xfce.org/xfce/tumbler/-/blob/master/tumblerd/tumbler-service-dbus.xml.in
[tumbler-desktop]: https://gitlab.xfce.org/xfce/tumbler/-/blob/master/plugins/desktop-thumbnailer/desktop-thumbnailer-provider.c
[sushi]: https://gitlab.gnome.org/GNOME/sushi/-/blob/main/data/org.gnome.NautilusPreviewer2.xml
[tinysparql-endpoint]: https://gnome.pages.gitlab.gnome.org/tinysparql/class.EndpointDBus.html
[tinysparql-src]: https://gitlab.gnome.org/GNOME/tinysparql/-/blob/main/src/libtinysparql/tracker-endpoint-dbus.c
[gvfs]: https://gitlab.gnome.org/GNOME/gvfs/-/blob/master/README.md
[gtk-settings]: https://docs.gtk.org/gtk4/property.Settings.gtk-icon-theme-name.html
[gvfsd-fuse]: https://man.archlinux.org/man/gvfsd-fuse.1
[gio-mount]: https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gio-tool-mount.c
[G-unixmounts]: https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gunixmounts.c
[G-gconvert]: https://gitlab.gnome.org/GNOME/glib/-/blob/main/glib/gconvert.c
[G-thumbnail]: https://gitlab.gnome.org/GNOME/gnome-desktop/-/blob/master/libgnome-desktop/gnome-desktop-thumbnail.c
[G-thumbnail-script]: https://gitlab.gnome.org/GNOME/gnome-desktop/-/blob/master/libgnome-desktop/gnome-desktop-thumbnail-script.c
[GTK-bookmarks]: https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkbookmarksmanager.c
[GTK-recent]: https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkrecentmanager.c
[xdg-open]: https://gitlab.freedesktop.org/xdg/xdg-utils/-/blob/master/scripts/xdg-open.in
[gio-content-type]: https://docs.gtk.org/gio/func.content_type_guess.html
[qmimedatabase]: https://doc.qt.io/qt-6/qmimedatabase.html
[kio-extras]: https://invent.kde.org/network/kio-extras
[autoar]: https://gitlab.gnome.org/GNOME/gnome-autoar

<!-- Nautilus (main) -->
[N-desktop]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.gnome.Nautilus.desktop.in.in
[N-fm1-service]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.freedesktop.FileManager1.service.in
[N-service]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/org.gnome.Nautilus.service.in
[N-unit]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/nautilus.service.in
[N-data-meson]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/meson.build
[N-fdo-xml]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/freedesktop-dbus-interfaces.xml
[N-ops2]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/data/dbus-interfaces2.xml
[N-fdo-dbus]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-freedesktop-dbus.c
[N-portal]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-portal.c
[N-icons]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-icon-names.h
[N-file-utilities]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-utilities.c
[N-bookmarks]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-bookmark-list.c
[N-tag-manager]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-tag-manager.c
[N-thumbnails]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-thumbnails.c
[N-previewer]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-previewer.c
[N-search-engine]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-search-engine.c
[N-search-localsearch]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-search-engine-localsearch.c
[N-localsearch]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-localsearch-utilities.c
[N-undo-manager]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-undo-manager.c
[N-undo-ops]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-file-undo-operations.c
[N-compress]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-compress-dialog.c
[N-clipboard]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-clipboard.c
[N-monitor]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-monitor.c
[N-program-choosing]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-program-choosing.c
[N-properties]: https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-properties.c

<!-- KDE (master) -->
[K-places]: https://invent.kde.org/frameworks/kio/-/blob/master/src/filewidgets/kfileplacesmodel.cpp
[K-trash]: https://invent.kde.org/frameworks/kio/-/tree/master/src/kioworkers/trash
[K-undo]: https://invent.kde.org/frameworks/kio/-/blob/master/src/widgets/fileundomanager_p.h
[K-paste]: https://invent.kde.org/frameworks/kio/-/blob/master/src/widgets/paste.cpp
[K-acl]: https://invent.kde.org/frameworks/kio/-/blob/master/src/widgets/kacleditwidget.cpp
[K-urlmimedata]: https://invent.kde.org/frameworks/kcoreaddons/-/blob/master/src/lib/io/kurlmimedata.cpp
[K-usermetadata]: https://invent.kde.org/frameworks/kfilemetadata/-/blob/master/src/usermetadata.cpp
[baloo-searchstore]: https://invent.kde.org/frameworks/baloo/-/blob/master/src/lib/searchstore.cpp
[D-dbus]: https://invent.kde.org/system/dolphin/-/blob/master/src/dbusinterface.cpp
[D-servicemenus]: https://develop.kde.org/docs/apps/dolphin/service-menus/
[ark]: https://invent.kde.org/utilities/ark/-/blob/master/app/compressfileitemaction.cpp

<!-- Thunar, Nemo, Caja, libfm-qt -->
[T-util]: https://gitlab.xfce.org/xfce/thunar/-/blob/master/thunar/thunar-util.c
[T-thumbnailer]: https://gitlab.xfce.org/xfce/thunar/-/blob/master/thunar/thunar-thumbnailer.c
[T-dbus]: https://gitlab.xfce.org/xfce/thunar/-/blob/master/thunar/thunar-dbus-service.c
[Nemo-bookmarks]: https://github.com/linuxmint/nemo/blob/master/src/nemo-bookmark-list.c
[Caja-bookmarks]: https://github.com/mate-desktop/caja/blob/master/src/caja-bookmark-list.c
[libfm-bookmarks]: https://github.com/lxqt/libfm-qt/blob/master/src/core/bookmarks.cpp
[libfm-thumbnailer]: https://github.com/lxqt/libfm-qt/blob/master/src/core/thumbnailer.cpp

<!-- COSMIC Files (master) -->
[C-cargo]: https://github.com/pop-os/cosmic-files/blob/master/Cargo.toml
[C-app]: https://github.com/pop-os/cosmic-files/blob/master/src/app.rs
[C-config]: https://github.com/pop-os/cosmic-files/blob/master/src/config.rs
[C-item]: https://github.com/pop-os/cosmic-files/blob/master/src/item/mod.rs
[C-trash]: https://github.com/pop-os/cosmic-files/blob/master/src/trash/mod.rs
[C-trash-gvfs]: https://github.com/pop-os/cosmic-files/blob/master/src/trash/gvfs.rs
[C-trash-fallback]: https://github.com/pop-os/cosmic-files/blob/master/src/trash/fallback.rs
[C-mime-icon]: https://github.com/pop-os/cosmic-files/blob/master/src/mime_icon.rs
[C-mime-app]: https://github.com/pop-os/cosmic-files/blob/master/src/mime_app.rs
[C-thumbnailer]: https://github.com/pop-os/cosmic-files/blob/master/src/thumbnailer.rs
[C-thumbnail-cacher]: https://github.com/pop-os/cosmic-files/blob/master/src/thumbnail_cacher.rs
[C-thumbnailer-file]: https://github.com/pop-os/cosmic-files/blob/master/res/com.system76.CosmicFiles.thumbnailer
[C-gvfs]: https://github.com/pop-os/cosmic-files/blob/master/src/mounter/gvfs.rs
[C-recents]: https://github.com/pop-os/cosmic-files/blob/master/src/scan/recents.rs
[C-search]: https://github.com/pop-os/cosmic-files/blob/master/src/scan/search.rs
[C-archive]: https://github.com/pop-os/cosmic-files/blob/master/src/archive.rs
[C-fm1]: https://github.com/pop-os/cosmic-files/blob/master/cosmic-files-applet/src/file_manager.rs
[C-desktop]: https://github.com/pop-os/cosmic-files/blob/master/res/com.system76.CosmicFiles.desktop
[C-justfile]: https://github.com/pop-os/cosmic-files/blob/master/justfile

<!-- Kernel, libc, Rust -->
[inotify.7]: https://man7.org/linux/man-pages/man7/inotify.7.html
[mountinfo]: https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html
[fusermount3]: https://man7.org/linux/man-pages/man1/fusermount3.1.html
[umount.8]: https://man7.org/linux/man-pages/man8/umount.8.html
[xattr.7]: https://man7.org/linux/man-pages/man7/xattr.7.html
[getxattr]: https://man7.org/linux/man-pages/man2/getxattr.2.html
[acl.5]: https://man7.org/linux/man-pages/man5/acl.5.html
[ioctl_iflags.2]: https://man7.org/linux/man-pages/man2/ioctl_iflags.2.html
[posix-acl-xattr]: https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/tree/include/uapi/linux/posix_acl_xattr.h
[statx.2]: https://man7.org/linux/man-pages/man2/statx.2.html
[rename.2]: https://man7.org/linux/man-pages/man2/rename.2.html
[chown.2]: https://man7.org/linux/man-pages/man2/chown.2.html
[nix]: https://docs.rs/nix/0.31.3/nix/
[std-copy]: https://doc.rust-lang.org/std/fs/fn.copy.html
[std-metadata]: https://doc.rust-lang.org/std/fs/struct.Metadata.html#method.created
[std-file]: https://doc.rust-lang.org/std/fs/struct.File.html#method.set_times
[xdg-mime]: https://crates.io/crates/xdg-mime

<!-- Apps -->
[kdeconnect]: https://kdeconnect.kde.org/
[localsend]: https://localsend.org/
[brasero]: https://gitlab.gnome.org/GNOME/brasero
[k3b]: https://apps.kde.org/k3b/

<!-- Malaysia and BarrierKit -->
[M-readme]: https://github.com/HBlanqueto/malaysia/blob/main/README.md#design
[M-roadmap]: https://github.com/HBlanqueto/malaysia/blob/main/ROADMAP.md#known-gaps
[BK-platform]: https://github.com/HBlanqueto/barrierkit/blob/main/docs/barrierkit/18-platform.md#who-provides-what-on-each-platform
