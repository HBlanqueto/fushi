# Folder colour, symbols and custom icons

## Goal

Describe how Finder gives a folder a colour, a symbol or an emoji («Personalizar carpeta…», Customize Folder…) and how it gives any item a custom image icon. The doc covers where each record is stored, what survives a copy, how other Linux file managers store the same things, and what Fushi and BK need to rebuild it.

## Reader and scope

The reader is an engineer who builds Fushi's icons, the Customize Folder popover or Get Info. The scope covers:

- the popover and the menus that open it;
- how a customized folder is drawn at each size and in each view;
- the classic custom icon;
- the storage on macOS and on Linux, and a proposal for Fushi and BK.

Tags themselves are in [feature-catalogue.md](feature-catalogue.md) part D. The Get Info window is in [get-info.md](get-info.md).

## Inputs and outputs

- Inputs:
  - Finder on a lab folder: Accessibility, window captures and a few guarded clicks.
  - `xattr` on the lab items.
  - IconServices' own reader, `ISFolderIconConfiguration`, called from a probe.
  - Finder's strings and binary.
  - Source reading for the Linux file managers.
- Outputs: this document. The captures `00`–`15` are in the `folder-custom/` folder of the sessions' shared notes, not in the repository.

## System

macOS 27.2.1 (26B131), language es-419, Dark appearance, one 2560 × 1440 display at 1x. Lab data was on an external APFS SSD; the second volume was the internal APFS disk.

## How it was measured

The shared method and the `ax` probe are in [README.md](README.md#method). This doc departs from it in one way: the popover's colour and symbol buttons are SwiftUI views that ignore `AXPress`, so five short bursts posted real clicks.

1. **Lab.** Folders `Tinte`, `Simbolo`, `Emoji`, `Etiqueta`, `Imagen`, `Referencia` (each with one file inside) and `Vacia` (empty), plus `nota.txt` and a 512 px orange PNG. Later steps added `doc.txt`, `WS`, `SinBandera`, `DosA`, `DosB` and `Gris`.
2. **Menus.** `ax` opened the context menu of each lab item with `AXShowMenu`, read it, and pressed «Personalizar carpeta…» inside the tag row with `AXPress`.
3. **Popover.** `ax tree` dumped the popover. `screencapture -l` captured it; this works while other windows cover it.
4. **Clicks.** Each burst:
   - activated Finder and checked that the front Finder window showed the lab folder;
   - posted a click only if the topmost window at that point was the lab popover or Info window;
   - put the pointer back and gave the front back to Claude.

   The clicks chose the tag Azul, the symbols `hand.thumbsup.fill`, `dog.fill` and `cat.fill`, the tag Verde, and the emoji 😍. They also selected the Get Info header icon. The clipboard was saved before each paste and restored after it.
5. **Records.** `xattr -l` and `xattr -px` after every change. FinderInfo flags are the big-endian `UInt16` at bytes 8–9.
6. **Reader.** A probe loaded `IconServices.framework` and called `-[ISFolderIconConfiguration initWithURL:]` on each item. Candidate xattr values were written to a scratch folder until the reader parsed one. Candidates were binary and XML plists, and JSON with several key names.
7. **Drawing.** A probe drew `NSWorkspace.icon(forFile:)` at 16, 32, 64, 128, 256 and 512 pt and measured the pixels. Finder's own icon, list and column views were captured in Dark appearance.
8. **Survival.** The customized items went through:
   - Finder `duplicate` (AppleScript), `cp -R`, `ditto` and `rsync -a`, on the same volume;
   - Finder `duplicate`, `cp -R` and `mv` onto the internal volume;
   - Finder Compress, `ditto -c -k --sequesterRsrc`, `ditto --keepParent` and `zip -ry`, then `ditto -x -k` and `unzip`.
9. **Settings.** System Settings ▸ Appearance was opened and read by AX, then quit; nothing was changed.
10. **Linux.** Source of Nautilus 45–51 and main, GVfs, Nemo, Caja, KIO, Dolphin, folder-color-switcher, Costales' folder-color and the icon themes, read at pinned commits. Every Linux fact below cites its source.

## 1. Customize Folder

### Where it is offered

The item is not a menu entry. It is the button under the tag dots in the tag row (`cmdSetLabel:`, a custom view of 49 pt), where «Etiquetas…» (Tags…) is for other selections.

| Place | Selection | Button in the tag row | Source |
|---|---|---|---|
| Item context menu | one folder | «Personalizar carpeta…» | AX dump, capture `00` |
| Item context menu | one file, two folders, or a folder and a file | «Etiquetas…» | AX dump |
| File menu («Archivo») | one folder | «Personalizar carpeta…» | AX dump with Finder active |
| Toolbar Action menu («Acción») | one folder | «Personalizar carpeta…» | AX dump |
| Path bar item menu, sidebar row menu | — | not offered | AX dump |
| Get Info | — | not offered; the header icon has no AX action | AX dump |

- Strings: `LocalizableMerged.strings N160.2` gives "Customize Folder…" / «Personalizar carpeta…»; `N160` gives "Tags…" / «Etiquetas…».
- Action: `-[TBaseBrowserViewController cmdCustomizeFolderPopover:]`, validated by `validateCustomizeFolderPopover:` (Finder binary).
- The button is 137 × 18 pt at x = 39 of the menu, beside an 18 × 18 tag glyph at x = 15. It sits 28 pt below the dots.
- There is no keyboard shortcut.
- [finder-menus.md](../finder-menus.md) lists the item as hidden because AX does not show it as a menu item.

### The popover

The popover is attached to the item's icon (an `AXPopover` child of the row's `AXImage`), with its arrow pointing at the icon. In list view it opened to the right of the icon and was moved down to stay below the menu bar. Its frame is 346 × 696 pt. The content is a 320 × 670 hosting view inset 13 pt; coordinates below are inside that view.

| Element | AX | Frame (content coords) | Notes |
|---|---|---|---|
| Preview | — | folder 80 × 64 at (120, 31) | The folder as it will look; it updates live. |
| Name | `AXStaticText` `folderName` | centred, y = 116, 16 tall | The folder name. |
| Remove tags | `AXButton` `RemoveAllTagsButton` «Borrar todas las etiquetas» | 20 × 20 at (12, 147) | Tag glyph with a slash; disabled when there are no tags. |
| Colour dots | `AXButton` `tag-Rojo` … `tag-Gris`, help «Agregar etiqueta a carpeta» | 26 × 26, x = 42 + 34 n, y = 144 | Red, orange, yellow, green, blue, purple, gray. |
| More tags | `AXMenuButton` `tagOverflowMenuButton` «Agregar» | 28 × 28 at (280, 143) | A «+» circle. Its menu lists the tags without a colour (here Trabajo, Importante, Casa), a separator, then «Editar etiquetas…» and «Editar todas las etiquetas…». |
| Symbol grid | `AXScrollArea` `symbolScrollView` | 320 × 426 at (0, 203) | 6 columns of 44 × 44 buttons from x = 20. A 16 pt group heading sits above each group, with 10 pt before the next heading. |
| Clear | `AXButton` `clearButton` «Borrar» | 147 × 24 at (8, 638) | Disabled until the folder has a symbol or emoji. |
| Emoji | `AXButton` `emojiButton` «Emojis» | 147 × 24 at (165, 638) | Help «Seleccionar emoji para la carpeta». After a pick, its glyph is the chosen emoji. |

Captures: `01` (initial), `02` (blue tag and a symbol), `03` (after an emoji).

**Applied tags.** An applied colour moves to the front of the dot row. It gets a check mark and the help text «Eliminar etiqueta de la carpeta»; pressing it again removes the tag. A 16 pt gap with a thin divider separates applied dots from the rest.

**Symbol grid.** There are 527 SF Symbols in seven groups, read by scrolling the grid through AX. The counts below are lower bounds: 30 symbols fell between headings during the scroll.

| Group (es-419) | AX id | Symbols | First ones |
|---|---|---|---|
| Personas | `group-key-people` | 41 | `person.fill`, `person.2.fill`, `person.crop.circle` |
| Animales y naturaleza | `group-key-animals_and_nature` | 45 | `hare.fill`, `tortoise.fill`, `dog.fill` |
| Alimentos y bebidas | `group-key-food_and_drink` | 13 | `fork.knife`, `cup.and.saucer.fill` |
| Actividad | `group-key-activity` | 106 | `soccerball`, `baseball`, `basketball.fill` |
| Viajes y lugares | `group-key-travel_and_places` | 37 | `airplane`, `car.fill` |
| Objetos | `group-key-objects` | 174 | `pencil`, `scissors`, `ruler.fill` |
| Símbolos | `group-key-symbols` | 81 | `heart.fill`, `star.fill`, `globe` |

- Each button's identifier is the SF Symbol name, its description the symbol's spoken name, and its help «Seleccionar símbolo para la carpeta».
- The chosen symbol is `selected` and drawn on a filled blue circle with a ring (capture `02`).

**Behaviour** (clicked and read back):

1. A colour dot adds that tag to the folder at once. The popover stays open.
2. A symbol applies at once and replaces any emoji.
3. «Emojis» opens a second popover below the button: the system emoji picker. Picking an emoji applies it at once, replaces any symbol and closes the picker; the first popover stays.
4. «Borrar» removes the symbol or emoji only. Tags stay.
5. Apple's guide adds that folders that come with the Mac cannot be customized, except the home folder ([Mac User Guide](https://support.apple.com/guide/mac-help/change-icons-for-files-or-folders-on-mac-mchlp2313/mac)); not measured here.

**Emoji picker.** It is the system Character Viewer in a 346 × 470 popover (capture `04`). Inside the 320 × 444 content:

- a search field («Buscar») 300 × 28 at (10, 10);
- a grid of 36 × 38 cells at 48 pt across and 44 pt down, six per row, starting with «Usados frecuentemente»;
- a bottom bar of category buttons: Usados frecuentemente, Caras y personas, Animales y naturaleza, Alimentos y bebidas, Actividad, Viajes y lugares, Objetos, Símbolos, Banderas, then «Adelante» to symbol sets such as Letterlike Symbols and Pictographs.

**A classic custom icon blocks a symbol.** Choosing a symbol or emoji on a folder with a pasted image icon opens a 304 × 258 critical alert (capture `05`):

- text `AL15`: «Para mostrar el emoji o símbolo seleccionado, primero debes eliminar el ícono actual. Esta acción no se puede deshacer.»;
- buttons `AL15.1` «Eliminar y personalizar» (destructive, red) and `AL15.2` «Mantener ícono actual» (the default).

«Eliminar y personalizar» deletes the folder's `Icon\r` file and writes the symbol.

## 2. How a customized folder is drawn

### Colour comes from tags

The colour is the folder's **last** colour tag:

- a folder tagged [Rojo, Azul] is blue, and [Azul, Rojo] is red;
- a folder with only colourless tags keeps the default blue.

Finder tints the folder in its views even when the folder has no other customization. `NSWorkspace.icon(forFile:)` returns the tinted icon only when the folder also has the custom-icon flag (§4). Captures: `06`, `07`, `08`.

IconServices maps each tag to a system colour, `ISFolderIconConfiguration.systemTintColor`. Values are from `resolvedTintColorForAppearance:`, light / dark:

| Tag | Finder label index | IconServices tint | RGB light | RGB dark |
|---|---|---|---|---|
| Rojo | 6 | 0 `red` | 255, 56, 60 | 255, 66, 69 |
| Naranja | 7 | 1 `orange` | 255, 141, 40 | 255, 146, 48 |
| Amarillo | 5 | 2 `yellow` | 255, 204, 0 | 255, 214, 0 |
| Verde | 2 | 3 `green` | 52, 199, 89 | 48, 209, 88 |
| Azul | 4 | 7 `blue` | 0, 136, 255 | 0, 145, 255 |
| Morado | 3 | 9 `purple` | 203, 48, 224 | 219, 52, 242 |
| Gris | 1 | 13 `gray` | 142, 142, 147 | 152, 152, 157 |

- The tint enum also has teal 4, mint 5, cyan 6, indigo 8, pink 10, white 11, black 12 and brown 14; tags never use them.
- The tint keeps the folder's shading. Finder's dark-appearance icon view at 64 pt gave these front-face colours, top to bottom (capture `06`):
  - default 156, 198, 239 → 130, 174, 221;
  - Verde 145, 218, 122 → 122, 194, 97;
  - Azul 125, 154, 246 → 100, 130, 220.
- The switch is Settings ▸ Tags ▸ «Teñir las carpetas según las etiquetas», key `AppleDisableTagBasedIconTinting` ([feature-catalogue.md](feature-catalogue.md)).

**System Settings ▸ Appearance ▸ «Color de carpetas»** (Folder color) is a separate, system-wide default, not Finder's (capture `15`):

- It sits under «Estilo de íconos y widgets».
- Its pop-up offers «Automático» (the default here), Rojo, Naranja, Amarillo, Verde, Azul, Morado, Rosa, Grafito, a separator and «Elegir color…».
- The Appearance extension applies it through SkyLight (`SLSIconAppearanceTheme`, `SLSIconAppearanceTintColorName`).
- It was not changed, so how it combines with a tag tint was not measured.

### Symbol and emoji

Measured on IconServices renders at 512 pt (captures `12`, `13`, `14`), and checked against Finder's views (captures `06`–`09`):

| Fact | Value |
|---|---|
| Position | Centred on the front face: x = 0.50, y ≈ 0.56 of the icon from the top. At 512 pt the face spans y = 137–445. |
| Symbol size | Fitted to about 0.46 × 0.39 of the icon edge: `dog.fill` 236 × 198 at 512, 118 × 102 at 256. A tall symbol is narrower: `hand.thumbsup.fill` 174 × 180. |
| Symbol colour | The face colour darkened to about 85 % (light: 99, 195, 239 → 83, 166, 204), with a light inner edge: a deboss. It follows the tint, so it is darker blue on a blue folder. |
| Emoji size | About 0.32 of the icon edge (164 × 162 at 512, 82 × 82 at 256), drawn in full colour, not debossed. |
| Small sizes | Both are still drawn at 32 and 16 pt (capture `11`); at 16 pt the symbol is a few pixels wide. |
| Paper sheet | A folder drawn through a configuration (tinted, symbol or emoji) shows a white sheet between the back panel and the front face when it is not empty (y ≈ 115–135 at 512). An empty folder (`Vacia`) has no sheet. A plain folder has no sheet either way. |
| Icon box | A configured folder fills x = 4–507, y = 58–469 of 512. A plain folder fills x = 13–498, y = 63–456. |

Every view uses the same icon:

- icon view at 64 pt;
- list and column views at 16 pt;
- the path bar item;
- the Get Info header at 32 pt and its title-bar proxy icon (capture `09`);
- the popover preview.

The sidebar was not tested, because adding a folder would change the owner's sidebar.

## 3. Classic custom icon

**Set:** select the header icon in Get Info (one click), then Edit ▸ «Pegar» (⌘V) with an image on the clipboard. Measured on folders:

- With the icon selected, Edit shows «Copiar» and «Pegar» enabled. «Cortar» was enabled only on a folder that already had a custom icon (here a symbol). After a paste, Undo reads «Deshacer pegado».
- On `nota.txt` two clicks did not select the header icon, and «Pegar» stayed disabled. The file case was rebuilt with `NSWorkspace.setIcon(_:forFile:options:)` instead (§4).

**Remove:** Edit ▸ «Cortar» with the icon selected ([Mac User Guide](https://support.apple.com/guide/mac-help/change-icons-for-files-or-folders-on-mac-mchlp2313/mac); not measured here).

**Drawn as:** the pasted image scaled into the whole icon square, in every view. It ignores tag tints: the orange square stayed orange with a blue tag (captures `06`–`08`).

**Paste over a symbol:** pasting an image on a folder with a symbol deletes `com.apple.icon.folder#S` and writes `Icon\r`, without an alert. The reverse direction asks first (§1).

## 4. Storage

| What | Record | Value |
|---|---|---|
| Colour | `com.apple.metadata:_kMDItemUserTags` | Binary plist array of `"Name\nIndex"`, e.g. `["Azul\n4"]`. Finder also writes the label index into FinderInfo flag bits 1–3 (`0x0008` for blue, `0x0004` for green). |
| Symbol | `com.apple.icon.folder#S` | UTF-8 JSON, no newline: `{"sym":"hand.thumbsup.fill"}` |
| Emoji | `com.apple.icon.folder#S` | `{"emoji":"😍"}` |
| Symbol or emoji present | `com.apple.FinderInfo` (32 bytes) | flag `0x0400` (`kHasCustomIcon`), e.g. `04 08` with a blue tag |
| Folder image icon | `<folder>/Icon\r` | Empty data fork. FinderInfo type `icon`, creator `MACS`, flags `0x4010` (invisible). Resource fork with `'icns'` ID −16455; Finder's paste of a 512 px PNG built ten members (`ic04`, `ic05`, `ic07`–`ic14`), 37,120 bytes. The folder gets flag `0x0400`. |
| File image icon | the file's own `com.apple.ResourceFork` | `'icns'` −16455 and flag `0x0400` (from `NSWorkspace.setIcon`). |

Facts:

1. Of the values tried, IconServices parsed only JSON with the keys `sym` and `emoji`. Plists, other JSON keys (`symbol`, `symbolName`, `ISSymbolName`) and colour keys (`tint`, `color` and others) did not parse; the tint always comes from tags. Its in-memory form is `ISFolderIconConfiguration`: `symbolName`, `emoji`, `systemTintColor`, `folderEmpty`, `assetCatalogImageName`.
2. The `0x0400` flag is required. A folder with the `#S` xattr and no FinderInfo (`SinBandera`) is drawn plain.
3. Another program can write it. `xattr -w 'com.apple.icon.folder#S' '{"sym":"star.fill"}'` plus FinderInfo `0x0400` made Finder draw the star on `Vacia`.
4. `«Borrar»` deletes `#S` and clears `0x0400`. The tag and label bits stay. When no flag is left, FinderInfo is deleted.
5. The `#S` suffix marks the xattr syncable: `xattr_flags_from_name` returns `XATTR_FLAG_SYNCABLE`, and `xattr_preserve_for_intent` keeps it for both copy and sync (`xattr_flags.h`). FileProvider lists it with `_kMDItemUserTags` among the attributes it syncs (strings in the dyld shared cache).

Survival (`Tinte`: tag, symbol and flag; `Imagen`: `Icon\r`; `doc.txt`: resource fork):

| Operation | Result |
|---|---|
| Finder duplicate, `cp -R`, `ditto` (same volume) | all kept |
| Finder duplicate, `cp -R`, `mv` to another APFS volume | all kept |
| `rsync -a` (macOS) | all lost: no xattrs, FinderInfo or resource fork; `Icon\r` copied empty |
| Finder Compress, then `ditto -x -k` | all kept |
| Finder Compress, then `unzip` | lost. The records stay as AppleDouble files under `__MACOSX/` (`._Tinte` 326 B: FinderInfo and the xattrs; `._Icon\r` 37,240 B: the resource fork), and `Icon\r` is extracted as `Icon`. |
| `ditto -c -k --keepParent Tinte` | the folder's own records are not archived, only its children's |
| `zip -ry` | all lost; `Icon\r` stored as an empty file |

## 5. Linux equivalents

Each fact below was read in source, not run.

| File manager | Custom image | Theme icon name | Colour feature | Emblems |
|---|---|---|---|---|
| Nautilus 45–51 | GVfs `metadata::custom-icon`: a URI, or for a folder a path relative to it ([nautilus-file.c](https://gitlab.gnome.org/GNOME/nautilus/-/blob/49.0/src/nautilus-file.c#L4339-4355)); Properties writes it, folders only since 46 ([properties](https://gitlab.gnome.org/GNOME/nautilus/-/blob/49.0/src/nautilus-properties-window.c#L788-802)) | reads `metadata::custom-icon-name` with dash fallbacks (`folder-red` → `folder`); never writes it | none | reads `metadata::emblems` (stringv), draws `emblem-K` |
| Nemo 6.8 | `custom-icon` ([nemo-file.c](https://github.com/linuxmint/nemo/blob/25cc317061d708171d79a0ae5b5b39e95562829d/libnemo-private/nemo-file.c#L4385-4450)) | `custom-icon-name`, no fallback | folder-color-switcher writes `custom-icon` as a `file://` URI into a colour theme such as `Mint-Y-Red` ([source](https://github.com/linuxmint/folder-color-switcher/blob/22cbc6745fe2ade342475d7a0c29a75c7760e8ef/usr/share/nemo-python/extensions/nemo-folder-color-switcher.py#L193-245)) | `emblems` |
| Caja 1.29 | `custom-icon` ([caja-metadata.h](https://github.com/mate-desktop/caja/blob/8e1426dfa94da30d20b8d55d7876a4e4ed0c0793/libcaja-private/caja-metadata.h#L76-78)) | not read | Costales' folder-color writes `custom-icon` as a `file://` URI of the theme's `folder-<colour>` ([source](https://github.com/costales/folder-color/blob/af8dd5323c253740a0bc0a9ffea0af9e675f73ef/extension/folder-color.py#L170-205)) | `emblems`, with a Properties tab |
| Dolphin / KIO | `<folder>/.directory`, `[Desktop Entry] Icon=` a theme name, an absolute path or `./relative`; folders only ([kfileitem.cpp](https://invent.kde.org/frameworks/kio/-/blob/be4883bd816fa5737ee8cf5153936a771e8c8270/src/core/kfileitem.cpp#L1199-1231)) | the same key | Dolphin 25.08 «Set Folder Icon» writes `Icon=folder-red` and the like ([source](https://invent.kde.org/system/dolphin/-/blob/556b36b88e89f13a1ce362f8be3af3472d64fefb/src/itemactions/setfoldericonitemaction.cpp#L44-62)) | none set by the user |

GVfs storage:

- Metadata lives in binary tree files under `~/.local/share/gvfs-metadata/` ([metatree.c](https://gitlab.gnome.org/GNOME/gvfs/-/blob/cb179822b57661204d0d821cd0ace3bfaf34b806/metadata/metatree.c#L586)).
- It is written only through the D-Bus service `org.gtk.vfs.Metadata` ([interface](https://gitlab.gnome.org/GNOME/gvfs/-/blob/cb179822b57661204d0d821cd0ace3bfaf34b806/metadata/dbus-interface.xml)), which is internal to GVfs and has no stability promise found.
- It is keyed by path. Moves outside GIO (`mv`, KIO, `std::fs`) lose it ([gdaemonvfs.c](https://gitlab.gnome.org/GNOME/gvfs/-/blob/cb179822b57661204d0d821cd0ace3bfaf34b806/client/gdaemonvfs.c#L1371-1440)).
- On removable drives it stays in the user's database on that machine.

Themes and specs:

- The Icon Naming Spec has no coloured folders ([spec](https://specifications.freedesktop.org/icon-naming/latest/)).
- Breeze ships `folder-{black,blue,brown,cyan,green,grey,magenta,orange,red,violet,yellow}` ([tree](https://invent.kde.org/frameworks/breeze-icons/-/tree/af0eb77aee33c6a1b0f9ab18133e8085bc018868/icons/places/64)).
- Papirus ships 25 colours ([tree](https://github.com/PapirusDevelopmentTeam/papirus-icon-theme/tree/626182cfe885b7eb2dbb7bcae5cde6d8d1048f2f/Papirus/64x64/places)).
- Adwaita, upstream Yaru and Mint-Y ship none.
- No cross-desktop custom-icon attribute exists; the freedesktop extended-attribute list has none ([CommonExtendedAttributes](https://wiki.freedesktop.org/CommonExtendedAttributes/)).

**What a Linux Fushi should read**, in this order:

1. Fushi's own adornment record (below) and the tags.
2. `.directory` `Icon=` on folders. Fushi already parses desktop entries.
3. GVfs `metadata::custom-icon`, then `custom-icon-name`. Reading them means parsing the documented tree format ([file-format.txt](https://gitlab.gnome.org/GNOME/gvfs/-/blob/cb179822b57661204d0d821cd0ace3bfaf34b806/metadata/file-format.txt)), because [linux-integration.md](../linux-integration.md) rules out GIO.

**What it should write:**

| Finder action | Fushi's record | So that other file managers show it |
|---|---|---|
| Colour | the tag, in Fushi's tag store (`user.xdg.tags`), as Finder does | with no symbol or emoji, `.directory` `Icon=folder-<colour>`, as Dolphin's own action does. Map Rojo → `red`, Naranja → `orange`, Amarillo → `yellow`, Verde → `green`, Azul → `blue`, Morado → `violet` (Breeze has no `purple`), Gris → `grey`. |
| Symbol or emoji | xattr `user.fushi.folder` holding Finder's JSON (`{"sym":…}` / `{"emoji":…}`) | others cannot draw a symbol. Rendering a PNG into the folder and pointing `.directory` and GVfs at it is possible, but it writes a file into the user's folder: the owner's call. |
| Image icon on a folder | a hidden PNG inside the folder (Finder also keeps it inside, in `Icon\r`) | `.directory` `Icon=./<png>`, and GVfs `metadata::custom-icon` with the same relative path |
| Image icon on a file | GVfs `metadata::custom-icon`, a `file://` URI to a copy under `$XDG_DATA_HOME/fushi/` | Dolphin has no per-file icon; GTK file managers show it |

User xattrs travel with GNU `cp -a`, `mv` and `rsync -X`, not with a plain `cp`, and not to FAT or exFAT (not tested on Linux). Fushi's own copy must carry them: on Linux `std::fs::copy` copies permissions, not xattrs. The same holds for tags today.

## 6. Proposal for Fushi and BK

**The folder glyph.** Apple's folder art and SF Symbols are not copied. On Linux the base is the icon theme's `folder` (rule 6 of [AGENTS.md](../../AGENTS.md)). The look is built from four layers:

1. Base folder icon, from the theme or `NSWorkspace` for a plain folder.
2. Tint from the last colour tag. It must keep the shading: a luminance-to-colour ramp, not a flat fill.
3. Optional white sheet when the folder is not empty.
4. Adornment, centred at (0.50, 0.56) of the icon:
   - a symbol in the tint darkened to 85 %, fitted to 0.46 × 0.39 of the edge;
   - or an emoji at 0.32 of the edge, in full colour.

**Generic, into BK:**

- **A shading-preserving tint on `Image`.** Today `Template` is a flat `SrcIn` fill that loses shading (`crates/bk/src/symbol.rs` `tint()`), and `IconStyle::Tinted` takes its colour from the theme. The new tint (for example a per-image colour matrix) lives in `Image`'s treatment, inside BK, so it is the exception to owner rule 2 and goes straight to BK.
- **`Symbol` from an SF name.** The reverse of `system_name()`, so Fushi can read Finder's `{"sym":…}`. A name BK has no path for draws no adornment.
- **The deboss.** The darker tone is plain colour math. The light inner edge needs an inner shadow; check whether BK has one, and treat it as optional.
- **Already there:** layering with `overlay(alignment, content)` (`layout/layers.rs`); emoji as text with fontconfig fallback (not yet checked on Wayland).
- **Later: an emoji picker control.** It needs the Unicode emoji list and CLDR names for search: a data question for the owner's dependency rule.

**Fushi:**

- The popover layout from §1.
- The tag-row button that reads «Personalizar carpeta…» for one folder, in the context, File and Action menus.
- The `AL15` alert.
- Tag-to-colour mapping and the Settings switch `AppleDisableTagBasedIconTinting` (drawn disabled today).
- The symbol grid in Finder's seven groups, filled with the symbols BK has.
- Icon cache invalidation: `icons::icon` keys on `platform::icon_revision()`, which does not change when an xattr changes. Fushi's own writes must bump it, and watched folders must react to attribute changes.

**`platform` pair** (one name, two bodies). The JSON parse and the tag-to-colour map are pure logic in a `cfg`-free module with tests.

```rust
/// Finder's folder adornment JSON, `{"sym":…}` or `{"emoji":…}`.
pub fn folder_adornment(path: &Path) -> Option<String>;
/// `None` removes it.
pub fn set_folder_adornment(path: &Path, json: Option<&str>) -> std::io::Result<()>;
/// A PNG; `None` removes the custom icon.
pub fn set_custom_icon(path: &Path, png: Option<&[u8]>) -> std::io::Result<()>;
```

- **macOS bodies:**
  - `com.apple.icon.folder#S` plus setting or clearing FinderInfo `0x0400`, which Finder requires;
  - `NSWorkspace setIcon:forFile:options:` for the image.

  Fushi and Finder then read each other's folders on the test platform. `iconForFile` already draws the adornment when the flag is set, so Fushi should compose from the plain folder icon on both platforms to keep one drawing path.
- **Linux bodies:**
  - `user.fushi.folder` through the existing `platform::set_attribute`;
  - the hidden PNG, `.directory` and the GVfs `Set` call, written as §5 says.

**Omitted or disabled:**

| Part | On Linux | Why |
|---|---|---|
| Symbols BK lacks | left out of the grid | SF Symbols artwork cannot ship. |
| «Emojis» button | shown disabled until BK has a picker | Linux has no system emoji picker to call. |
| System Settings «Color de carpetas» | omitted | A macOS system setting, not Finder; on Linux the icon theme decides the folder colour. |
| Image icon on a file | «Pegar» disabled when GVfs is missing | GVfs is its only Linux store; KDE has none. |
| Syncing `#S` through iCloud | omitted | An Apple service. |

## What could not be measured

- The sidebar with a customized folder, because adding one changes the owner's sidebar.
- The Get Info paste on a file: the header icon of `nota.txt` did not take the selection, so the file case was rebuilt with `NSWorkspace.setIcon`.
- Removing a pasted icon with Cut, and dragging an image onto the Get Info icon. Apple's guide documents Cut, not the drag.
- Whether the main popover closes when Finder is deactivated: it stayed open in some runs and closed with the emoji picker in another.
- How «Color de carpetas» combines with tag tints; Light appearance; Finder's exact dark-icon variant (`NSWorkspace` drew the same pixels under both appearances).
- Copies to FAT or exFAT: attaching a disk image was denied in this environment.
- Typing in the emoji search, and keyboard use of the popover.
- Anything on Linux: §5 comes from reading source.
