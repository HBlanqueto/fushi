# Finder list view

## Goal

Describe Finder's list view («visualización como lista», list view) closely enough to rebuild it 1:1 in Fushi: columns, header, rows, stripes, selection, disclosure, sorting, and how dates, sizes and kinds are formatted.

## Reader and scope

For engineers who build Fushi's list view. This doc covers the content column in list view. The window frame, toolbar, sidebar and path bar are in [finder-window.md](../finder-window.md). The View menu items («Como lista» ⌘2, sorting, «Mostrar opciones de visualización» ⌘J) are in [finder-menus.md](../finder-menus.md).

## Inputs and outputs

- Input: a folder with 4 folders and 13 files made by `populate.sh`, plus `Proyectos 2026/Cliente A/plan.txt` (added for a second disclosure level).
- Output: the facts below, the AX dumps they come from, and screenshots in `docs/reference/finder-behavior/`.

## System

macOS 27.2.1 (26B131), language es-419, region es_MX, Dark appearance, default accent (no `AppleAccentColor` key), 2560 × 1440 at 1x.

## How it was measured

Shared method, probe tool and lab folder: [README.md](README.md#method).

1. Open and size the lab window: `open "$FX/lab/fx-list"`, `ax resize fx-list 1100 820`, `ax move fx-list 200 140`. The sidebar is 222 pt wide, so the content column is x=222–1100. All x/y below are window points.
2. Switch the view: `osascript -e 'tell application "Finder" to set current view of (Finder window "fx-list") to list view'`. Later runs used `Finder window id 1910`, because the title changes in column view.
3. Read the layout: `ax tree fx-list 0.2.0 4` (outline, rows, cells, `AXColumn`s, the `ListViewHeader` group).
4. Read the defaults (read only): `defaults export com.apple.finder` and compare `FK_StandardViewSettings`, `FK_DefaultListViewSettings` and `StandardViewSettings`.
5. Sort: `ax act fx-list 0.2.0.0.21.<n> AXPress` on each header button. Then read the header `AXValue` (`AXAscendingSortDirection` / `AXDescendingSortDirection`) and the row order.
6. Resize columns: `ax set fx-list 0.2.0.0.18 AXSize size:<w>,712`, in 2 pt steps from 76 to 420. After each step, read the date cells with `ax get … AXValue`. AppleScript `set width of column …` changes only the stored width, not the live column.
7. Disclosure: `ax set fx-list 0.2.0.0.<row> AXDisclosing true`.
8. Selection: `ax select fx-list carta.rtf comprimido.zip imagen.png`. Capture inactive, then active through a helper that holds the Finder lock, raises the window and activates Finder (`$FX/tools/fx-list/front.sh`).
9. View options: the View Options panel (`AXSystemFloatingWindow`, id `ViewOptions`) was already open and follows the front window. With my window in front, the checkboxes and radios were pressed with `ax act <panel> 6.<n> AXPress`. The text size popup was set with `AXPress` and then the menu item's `AXPress`. Each change was undone in the same locked sequence.
10. Pixels: `ax shot` (`screencapture -x -o -l <wid>`) and a minimal PNG reader in Python (`$FX/tools/fx-list/png.py`).
11. Strings: `plutil -p` on `Finder.app/Contents/Resources/es_419.lproj/{ListView,ViewOptionsWindow,LocalizableMerged}.strings` and `en.lproj/LocalizableMerged.strings`. English nib titles came from `strings -a Base.lproj/ListView.nib`.
12. Date formats: the Swift tool `$FX/tools/fx-list/datefmt.swift` prints `DateFormatter` output (date style × short time, relative on/off) for es_MX, es_419 and en_US. Its output was compared with the cells.

Screenshots are cropped to the content column: subtract 222 from x to find a point in them.

## Columns in a new folder

Factory defaults for standard folders are in `FK_StandardViewSettings > ExtendedListViewSettingsV2`. This user's `StandardViewSettings` is identical. Source: `defaults export com.apple.finder`.

| Order | Identifier | Header (es-419 / English) | Visible | Width | First-click direction |
|---|---|---|---|---|---|
| 1 | `name` | «Nombre» (Name) | yes | 300 | ascending |
| 2 | `dateModified` | «Fecha de modificación» (Date Modified) | yes | 181 | descending |
| 3 | `dateCreated` | «Fecha de creación» (Date Created) | no | 181 | descending |
| 4 | `size` | «Tamaño» (Size) | yes | 97 | descending |
| 5 | `kind` | «Clase» (Kind) | yes | 115 | ascending |
| 6 | `label` | «Etiquetas» (Tags) | no | 100 | ascending |
| 7 | `version` | «Versión» (Version) | no | 75 | ascending |
| 8 | `comments` | «Comentarios» (Comments) | no | 300 | ascending |
| 9 | `dateLastOpened` | «Fecha de última apertura» (Date Last Opened) | no | 200 | descending |
| 10 | `shareOwner` | «Compartido por» (Shared By) | no | 200 | descending |
| 11 | `shareLastEditor` | «Última modificación por» (Last Modified By) | no | 200 | descending |

- Other settings: `iconSize` 16, `textSize` 13, `sortColumn` name, `useRelativeDates` 1, `calculateAllSizes` 0, `showIconPreview` 1.
- `FK_DefaultListViewSettings` is a different set. Date Modified is hidden, a 12th column `dateAdded` («Fecha en que se agregó», Date Added, 181) is visible, and `sortColumn` is `dateAdded`. Which folders use it was not determined. The name and the `DownloadsFolderListViewSettingsVersion` key suggest Downloads.
- Header strings: `es_419.lproj/ListView.strings` keys `<id>.headerCell.title` with id `7`, `8`, `54`, `97`, `70`, `124`, `106`, `115`, `88`, `79`, `0lf-Vr-bzO`, `eOl-UP-pzg`. English titles: `Base.lproj/ListView.nib`. The nib also defines «Estado de la invitación» (Invitation Status, `Aqh-SS-bD5`) and «Estado de iCloud» (iCloud Status, `Ltv-rV-uXM`).

## Available columns (View Options)

- The header's context menu could not be opened. Header buttons support only `AXPress` (`AXShowMenu` returns -25200 on a button and -25206 on the header group). The list below is the «Mostrar columnas:» (Show Columns:) group of the View Options panel, top to bottom. Source: AX dump of the panel, [list-view-options-panel.png](../reference/finder-behavior/list-view-options-panel.png).

| es-419 | English | State in the lab folder |
|---|---|---|
| «Estado de iCloud» | iCloud Status | off, disabled |
| «Última modificación por» | Last Modified By | off, disabled |
| «Compartido por» | Shared By | off, disabled |
| «Fecha de modificación» | Date Modified | on |
| «Fecha de creación» | Date Created | off |
| «Fecha de última apertura» | Date Last Opened | off |
| «Fecha en que se agregó» | Date Added | off |
| «Tamaño» | Size | on |
| «Clase» | Kind | on |
| «Versión» | Version | off |
| «Comentarios» | Comments | off |
| «Etiquetas» | Tags | off |

- The first three are disabled outside iCloud Drive. «Nombre» cannot be hidden: it has no checkbox.
- With every column on, the table order is name, dateModified, dateCreated, size, kind, label, version, comments, dateLastOpened, dateAdded. Widths are as in the defaults table, and Date Added is 181. Source: AX header dump, [list-view-all-columns.png](../reference/finder-behavior/list-view-all-columns.png).
- The panel also has «Tamaño de íconos:» (Icon size:, two radios), «Tamaño del texto:» (Text size:, popup 10–16), «Usar fechas relativas» (Use relative dates), «Calcular todos los tamaños» (Calculate all sizes), «Mostrar ícono de vista previa» (Show icon preview), «Agrupar por:» (Group By:), «Ordenar por:» (Sort By:), «Abrir siempre en visualización como lista» (Always open in list view) and «Usar como predeterminado» (Use as Defaults). Strings: `ViewOptionsWindow.strings` keys `51`, `52`, `54`, `65`, `41`, `bS5-J6-Rxh`, `g8b-xI-Hb0`, `531`, `6` (several labels repeat under other keys for other views). English: `Base.lproj/ViewOptionsWindow.nib`.

## Anatomy and metrics (text 13, icons 16)

Source: `ax tree fx-list 0.2.0 4` and pixels of [list-view-default.png](../reference/finder-behavior/list-view-default.png).

| Part | Value |
|---|---|
| Scroll area | (222,52) 878 × 740; ends at y=792, where the path bar starts |
| Header (`ListViewHeader`) | (222,52) 878 × 28, y=52–80 |
| Header background | rgb(38,38,39) |
| Header bottom edge | 1 px rgb(64,64,64) at y=79, then 1 px rgb(47,47,48) at y=80 |
| Header separators | 1 px rgb(74,74,75), y=58–73 (16 px, centred), at each column's right edge minus 1 (x=690, 871, 968), plus one after the last column (x=1089) |
| Header titles | Left-aligned in every column, Size included. Unsorted: regular, rgb(163,163,163). Sorted: bold, white. Title x = column x + 5 (Date, Size, Kind); the Name title starts at x=277 (column x + 45) |
| Content background | rgb(31,31,32) |
| Gap header → first row | 5 pt (first row at y=85) |
| Row pitch | 20 pt |
| Row band (stripe, selection) | x=232–1089: 10 pt inset on each side of the 878 pt row; corner radius ≈ 6 px |
| Name column | starts x=232; cell from x=248 (16 pt for the disclosure triangle) |
| Disclosure triangle | AX (233, row−1) 15 × 22; glyph 5 × 9 px, rgb(155,154,155) |
| Icon | 16 × 16 at x=248, y=row+2 |
| Name text | x=268 (icon + 4), field height 18 at y=row+1 |
| Other cells | text inset 6 pt on each side (field = column − 12) |
| Size cell | right-aligned, right edge = column end − 6 |
| Name text colour | rgb(221,221,221) |
| Other column text | rgb(154,154,154) |

- The Name column fills the free width: 459 pt in a 1100 pt window (saved width 300). At window widths 900 / 700 it is 259 / 193, and below that a horizontal scroller appears at (221,774) 880 × 19. Source: AX after `ax resize`.
- With all 10 columns on, Name shrinks to 178 and the table scrolls horizontally.
- The last column's frame is 6 pt wider than its saved width (Kind: frame 121, cell 115).
- Date Modified accepts widths from 75 to 268 pt. `AXSize` requests outside that range are clamped.
- Names that do not fit truncate in the middle: «archivo-con-un-nombre-extrema…pacios-para-probar-truncado.txt», «Archivo…Binary», «Markdo…ument». Source: screenshot.
- With icon preview on (the default), image files show a thumbnail as their icon.

## Alternating rows

- Stripes start with the second row (rows 1, 3, 5…, 0-based). A stripe is a rounded band of rgb(42,42,42) on rgb(31,31,32), x=232–1089, 20 pt tall.
- Stripes continue below the last item to the bottom of the view.
- Stripes follow visible row order, so disclosed children take part. Source: [list-view-disclosure.png](../reference/finder-behavior/list-view-disclosure.png).
- Active and inactive windows draw the same stripe colours. Light mode was not measured.

## Selection

| State | Fill | Name text | Other text |
|---|---|---|---|
| Window active | rgb(70,89,201) (default accent) | white | rgb(200,205,239) |
| Window inactive | rgb(70,70,70) | rgb(221,221,221) | rgb(154,154,154) |

- A selected row uses the same band as a stripe (x=232–1089, radius ≈ 6) and hides the stripe.
- Adjacent selected rows merge into one block with rounded outer corners. A 1 px lighter line marks the boundary on the upper row's last pixel row: rgb(92,109,207) active, rgb(92,92,93) inactive, x=247–1083.
- Sources: [list-view-selection-active.png](../reference/finder-behavior/list-view-selection-active.png), [list-view-selection-inactive.png](../reference/finder-behavior/list-view-selection-inactive.png).

## Header click and sort indicator

- Pressing a header that is not the sort column sorts by it in that column's default direction: Name and Kind ascending; Date Modified and Size descending (the `ascending` flags in the defaults). Pressing the sort column again reverses it. Source: header `AXValue` and row order after each `AXPress`.
- The sorted column's title turns bold and white. No column background is tinted.
- The indicator is a chevron, 8 × 5 px, rgb(229,229,230), vertically centred (y=63–67). Its right edge is 6 px left of the column separator (Name x=677–684; Date x=858–865). Ascending is «⌃» and descending is «⌄». Sources: [list-view-header-name-asc.png](../reference/finder-behavior/list-view-header-name-asc.png), [list-view-header-date-desc.png](../reference/finder-behavior/list-view-header-date-desc.png).
- AppleScript reports `sort direction` `reversed` for a descending Date sort.
- Name order is case-insensitive: archivo-…, Calculadora, Carpeta vacía, carta.rtf, comprimido.zip…
- Size descending puts folders («--») last, after «0 bytes».
- Kind ascending puts folders first, then the rest by kind string: Carpeta ×4, Aplicación, Archivo MacBinary ×2, Archivo ZIP, Texto ×4 (full form «Documento de texto sin formato»), Documento PDF, Documento RTF, Imagen JPEG, Imagen PNG, Markdown Document.

## Row height by option

Source: AX row frames after each View Options change.

| Text size | Icon 16 (small) | Name field height |
|---|---|---|
| 10 | 20 | 15 |
| 11 | 20 | 16 |
| 12 | 20 | 17 |
| 13 | 20 | 18 |
| 14 | 21 | 19 |
| 15 | 22 | 21 |
| 16 | 23 | 21 |

- Large icons («tamaño de los íconos: grande», key `493`) at text 13: icon 32 × 32, row 36 pt, name text at x=286 (icon + 6). Source: [list-view-icon-large.png](../reference/finder-behavior/list-view-icon-large.png).
- The header stays 28 pt at every text size.

## Date formats

Finder uses the system date formatter: date style × short time style, with relative formatting on. The locale is the region (es_MX), not the language (es-419). Proof: es_MX output matches every cell, including «antier» and «pm». es_419 would give «anteayer» and «p.m.». No Finder strings key is involved. A narrow no-break space (U+202F) comes before am/pm (`xxd` of the AX value). Source: `datefmt.swift` output compared with the cells.

Cells at the default width (181), with relative dates on:

| File | es_MX (Finder cell) | en_US, same formatter |
|---|---|---|
| nota.txt (today 13:44) | «hoy, 1:44 pm» | «Today at 1:44 PM» |
| README.md (yesterday 15:30) | «ayer, 3:30 pm» | «Yesterday at 3:30 PM» |
| carta.rtf (2 days ago 09:05) | «antier, 9:05 am» | «Nov 25, 2026 at 9:05 AM» |
| documento.pdf (2025-01-15 12:00) | «15 ene 2025, 12:00 pm» | «Jan 15, 2025 at 12:00 PM» |
| datos.bin (2023-12-31 23:59) | «31 dic 2023, 11:59 pm» | «Dec 31, 2023 at 11:59 PM» |

- Relative words cover today and yesterday. es_MX also has «antier» for two days ago; English has no such word. Three or more days ago is always absolute.
- Relative dates can be turned off with «Usar fechas relativas» (Use relative dates; `useRelativeDates`). Unchecked, the cells read «27 nov 2026, 1:44 pm», «26 nov 2026, 3:30 pm», «25 nov 2026, 9:05 am». Source: AX after pressing the checkbox.

### Width-adaptive format

The column width picks one format for every row. All rows switch together. Measured in 2 pt steps on Date Modified; boundaries are ±1 pt.

| Column width | Level | Today | Yesterday | 2 days ago | 2025-01-15 |
|---|---|---|---|---|---|
| 264–268 (max) | long | «hoy a las 1:44 pm» | «ayer a las 3:30 pm» | «antier a las 9:05 am» | «15 de enero de 2025 a las 12:00 pm» |
| 156–262 | medium (default 181) | «hoy, 1:44 pm» | «ayer, 3:30 pm» | «antier, 9:05 am» | «15 ene 2025, 12:00 pm» |
| 136–154 | short | «hoy, 1:44 pm» | «ayer, 3:30 pm» | «antier, 9:05 am» | «15/01/25, 12:00 pm» |
| 75–134 (min) | compact | «1:44 pm» | «ayer» | «antier» | «15/01/25» |

- The long level gives «31 de diciembre de 2023 a las 11:59 pm» for datos.bin, which still fits at 264. The full style (with weekday) never appears, because the column cannot grow past 268.
- English uses the same levels. The en_US formatter gives long «Today at 1:44 PM» / «January 15, 2025 at 12:00 PM», medium as in the table above, and short «Today, 1:44 PM» / «1/15/25, 12:00 PM». The English width thresholds and the compact strings were not measured.
- The column view and gallery preview panes reuse this formatter: a 113 pt value field shows «15/01/25, 12:00 pm». See [column-view.md](column-view.md).

## Size formats

Source: AX cells, `stat` byte counts, and `ByteCountFormatter` (`.file` style) output from `$FX/tools/fx-list/bytes.swift`.

| Item | Bytes | Cell |
|---|---|---|
| vacio.txt | 0 | «0 bytes» |
| nota.txt | 5 | «5 bytes» |
| Calculadora.app (package) | 474 | «474 bytes» |
| foto.jpg | 10 877 | «11 KB» |
| imagen.png | 27 660 | «28 KB» |
| datos.bin | 1 536 000 | «1.5 MB» |
| grande.dmg.bin | 12 582 912 | «12.6 MB» |
| any folder | – | «--» |

- Units are decimal (1 KB = 1000 bytes), with one decimal from MB up. The decimal separator is «.» in es_MX. This matches `ByteCountFormatter` `.file`, except for zero: that formatter says «Zero KB», but Finder shows «0 bytes», never «Cero bytes».
- «byte» / «bytes» are `LocalizableMerged.strings` keys `SP27` / `SP28` (same text in English).
- Folders show «--» (in `LocalizableMerged.strings` as `U12`, `N169.41`, `N169.45` and `IN_B4`; which key the cell uses was not determined). Packages such as apps always show a size.
- With «Calcular todos los tamaños» on, folders show their size: «Carpeta vacía» «0 bytes», «Fotos» «2 bytes». The live view updates only through the View Options panel; AppleScript `calculates folder sizes` did not refresh the window.

## Kind strings

Finder starts from the LaunchServices kind and swaps it for shorter variants when the cell is too narrow. This is decided per cell, not per column. The variants are `LocalizableMerged.strings` keys `KIND_FORMATTER_<n>_<0…3>`, longest first. A kind with no variants (here the third-party «Markdown Document») truncates in the middle. Source: AX cells while setting the Kind column's `AXSize` from 300 down to 60.

Fushi shows one kind per file, the platform's, in the list, the preview pane and Get Info, and shortens it in the
middle in a narrow cell; it does not swap in Finder's shorter variants (L41), so the divider's double click fits the whole kind.

| Item | Cell at 300 | At 115 (default) | At 60 | Keys (es-419 → English) |
|---|---|---|---|---|
| .txt | «Documento de texto sin formato» | «Texto» | «Texto» | `4_0` → Plain Text Document; `4_1` «Texto sin formato» → Plain Text; `4_2` «Texto» → Text |
| .rtf | «Documento RTF» | «Documento RTF» | «RTF» | `5_1` → RTF Document; `5_2` «RTF» |
| .pdf | «Documento PDF» | «Documento PDF» | «PDF» | `7_2` → PDF Document; `7_3` «PDF» |
| .zip | «Archivo ZIP» | «Archivo ZIP» | «ZIP» | `9_0` → ZIP archive; `9_1` «ZIP» |
| .jpg | «Imagen JPEG» | «Imagen JPEG» | «JPEG» | `1_0` → JPEG image; `1_1` «JPEG» |
| .png | «Imagen PNG» | «Imagen PNG» | «PNG» | `3_1` → PNG image; `3_2` «PNG» |
| .app | «Aplicación» | «Aplicación» | «App» | `20_0` → Application; `20_1` «App» |
| folder | «Carpeta» | «Carpeta» | «Carpeta» | CoreTypes `InfoPlist.loctable` “Folder” |
| .bin | «Archivo MacBinary» | «Archivo…Binary» | truncated | CoreTypes “MacBinary archive” (no variants) |
| .md | «Markdown Document» | «Markdo…ument» | truncated | LaunchServices returns English; it does not match `36_0` «Documento Markdown» |

- Intermediate widths mix levels: at 100 pt, .rtf and .pdf are short while «Archivo ZIP» is still full.
- The English long kinds come from LaunchServices (`URLResourceValues.localizedTypeDescription` in an unlocalized tool): Plain Text Document, Rich Text Document, PDF document, ZIP archive, JPEG image, PNG image, Application, Folder, MacBinary archive, Markdown Document.

## Folder disclosure

- Folder rows have a disclosure triangle (`AXDisclosureTriangle`, `NSOutlineViewDisclosureButtonKey`, value 0/1). Files and packages have none. Collapsed is a «›» chevron and expanded is a «⌄» chevron.
- Each level indents by 15 pt: icon x=248 → 263 → 278 and triangle x=233 → 248. Source: AX after `AXDisclosing true` on Proyectos 2026 and Cliente A; [list-view-disclosure.png](../reference/finder-behavior/list-view-disclosure.png).
- Disclosing an empty folder adds no row. There is no "empty" placeholder.
- Child rows show their own dates, sizes and kinds, and they take part in the stripes.

## Keyboard

See "What could not be measured".

## What could not be measured

- Keyboard behaviour. No key events were allowed. From Apple's shortcut list (https://support.apple.com/en-us/102650) **(not measured)**: Right Arrow opens the selected folder in list view; Left Arrow closes it; Option-click on a disclosure triangle opens all nested folders; Command-Down Arrow opens the selected item; Command-Up Arrow opens the enclosing folder; Command-2 switches to list view; Command-J shows View Options. Type-select (typing a name prefix selects the first match) is general macOS behaviour **(not measured)**.
- The header context menu. Its contents are taken from the View Options column list. Apple: "Control-click any column header, then choose columns to show or hide" (https://support.apple.com/guide/mac-help/change-folders-displayed-finder-mac-mchldaafb302/mac) **(not measured)**.
- Hover, click-to-rename timing, drag and drop, and column resizing by dragging the header separator. These need the pointer.
- English date width thresholds and English compact date strings. The UI language could not be switched.
- The Name column's minimum width. It was 193 at a 700 pt window and 178 with all columns on, so it is not a constant.
- Light mode.
