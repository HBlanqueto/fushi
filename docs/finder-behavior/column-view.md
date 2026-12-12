# Finder column view

## Goal

Describe Finder's column view («visualización como columnas», column view) closely enough to rebuild it 1:1 in Fushi: the column chain, rows, chevrons, resize handles, selection, the preview column, and the view options.

## Reader and scope

For engineers who build Fushi's column view. This doc covers the content column in column view. The window frame, toolbar, sidebar and path bar are in [finder-window.md](../finder-window.md). Menu items («Como columnas» ⌘3) are in [finder-menus.md](../finder-menus.md). Date, size and kind formatting is shared with list view and is described in [list-view.md](list-view.md).

## Inputs and outputs

- Input: the `populate.sh` lab folder at `…/scratchpad/lab/fx-list`, nine levels below the volume root.
- Output: the facts below, the AX dumps they come from, and screenshots in `docs/reference/finder-behavior/`.

## System

macOS 27.2.1 (26B131), language es-419, region es_MX, Dark appearance, default accent, 2560 × 1440 at 1x.

## How it was measured

Shared method, probe tool and lab folder: [README.md](README.md#method).

1. Window 1100 × 820 at (200,140), as in [list-view.md](list-view.md). The sidebar is 222 pt wide. All x/y are window points.
2. Switch the view: `osascript -e 'tell application "Finder" to set current view of (Finder window id 1910) to column view'`.
3. Read the layout: `ax tree <win> 0.2.0 6` (`AXBrowser` → `AXScrollArea` per column → `AXList` → `AXGroup` rows).
4. Select: `ax select <win> nota.txt` (also imagen.png, foto.jpg, documento.pdf, Calculadora, README.md, vacio.txt, Fotos). Then read the last column: `ax tree <win> 0.2.0.0.9 4`.
5. «Mostrar más»: `ax act <win> 0.2.0.0.9.4 AXPress`, pressed twice.
6. View options: with my window in front (helper `$FX/tools/fx-list/front.sh` holds the Finder lock), press the panel's checkboxes and the text size popup items with `AXPress`. Each change was undone in the same locked sequence, and `defaults read com.apple.finder StandardViewOptions` was identical before and after.
7. Horizontal scroll: `ax set <win> 0.2.0.0.10 AXValue num:1`.
8. Pixels: `ax shot` plus `$FX/tools/fx-list/png.py`.
9. Strings: `plutil -p es_419.lproj/{ColumnPreview,ColumnView,ViewOptionsWindow,LocalizableMerged}.strings` and `en.lproj/LocalizableMerged.strings`. English nib text: `strings -a Base.lproj/ColumnPreview.nib`.

Window `<win>` was resolved by CG window id under the lock (`$FX/tools/fx-list/axw`). Screenshots are cropped to the content column: subtract 222 from x to find a point in them.

## Structure

- The view is an `AXBrowser` (id `ColumnView`, description «visualización como columnas», key `ColumnView.strings` `28.ibExternalAccessibilityDescription`) at (−1,51) 1102 × 770. It spans the whole window, sidebar included.
- Columns scroll under the translucent sidebar and show through it, blurred. Source: [column-view-multi.png](../reference/finder-behavior/column-view-multi.png) (left edge) and the AX frame.
- There is one column per folder from the volume root to the open folder: 9 folder columns for this path. A preview column follows when a file is selected. The browser scrolls horizontally so the last column ends at the window's right edge (scroller `AXValue` 1).
- Each column is an `AXScrollArea` 245 × 740 (y=52–792). It holds an `AXList` 230 wide and a vertical `AXScrollBar` 19 × 710.
- The default column width is 245 (`ColumnWidth` in `FK_StandardViewOptions2 > ColumnViewOptions` and in the user's `StandardViewOptions`).
- The horizontal scroller is at (221,774) 880 × 19.
- The background is rgb(31,31,32), with no stripes.

## Rows (text 13)

Source: AX frames of column 8 (the lab folder) and [column-view-folder-active.png](../reference/finder-behavior/column-view-folder-active.png).

| Part | Value |
|---|---|
| Row (`AXGroup`) | 190 × 25, pitch 24; first row at y=57 (5 pt below the column top) |
| Icon | 18 × 18 at column x + 16, y=row+3 |
| Name text | column x + 38 (icon + 4), field at most 165 wide, height 18 |
| Truncation | middle: «archivo-con…-truncado.txt», «Informe trim…l revisada.txt» |
| Folder chevron | «›», 3 × 6 px glyph at column x + 208 to x + 210, rgb(108,108,109); rgb(187,194,233) on an accent row |
| Selection band | column x + 10 to column x + 217 (208 wide), 24 tall, corner radius ≈ 6 |

- Chevrons appear only on folders (`ColumnShowFolderArrow` = 1). Packages such as Calculadora.app have none.

| Text size | Row pitch | Row height | Icon |
|---|---|---|---|
| 10 | 22 | 23 | 16 |
| 13 (default) | 24 | 25 | 18 |
| 16 | 26 | 27 | 20 |

Source: AX after picking 10, 16 and then 13 in «Tamaño del texto:».

Pixels of the 2026-12-10 Finder captures (`fushi-lab/compare-2026-12-10`, raw pixels), text 13, with the column's frame from the end of the previous divider strip:

- The selection band is 13 px from each divider strip (column x + 10 to x + 217). The icon's 18 pt box starts 6 px into the band; the name starts 4 px after the box. Names that do not fit are shortened in the middle («finder-defau…-before.plist»).
- The folder chevron's ink is 3 × 7 px, its centre 7 px before the band's end: rgb(108,107,108) dark, rgb(174,174,175) light.
- With nothing chosen in the open folder's column, typing, Tab and the arrows act in that column: «Proy» chose Proyecto there, then → went into it.

## Column divider and resize handle

- Each column ends in a rounded vertical strip 11 px wide at column x + 231 to x + 241. It is rgb(42,42,42) and runs y≈55–771.
- At its bottom (y=762–766) a grip of two 2 px bars (rgb(95,95,95) and rgb(69,69,69)) marks the drag handle. Source: [column-view-grip.png](../reference/finder-behavior/column-view-grip.png).
- Column widths cannot be set through AX: `AXSize` on a column returns -25200. Drag-resizing was not measured.

## Selection

| Where | Window active | Window inactive |
|---|---|---|
| Selected item in the focused column | rgb(70,89,201) (accent), white text | rgb(70,70,70) |
| Parent folders on the path (other columns) | rgb(70,70,70) | rgb(70,70,70) |

Source: [column-view-folder-active.png](../reference/finder-behavior/column-view-folder-active.png) (Fotos in accent, fx-list in gray) and the inactive capture.

- Adjacent selected rows merge into one block (y=130–177 for carta.rtf and comprimido.zip) with a 1 px lighter line between them, rgb(92,92,92) when inactive. This matches list view. A non-adjacent selected row gets its own band. Source: [column-view-multi.png](../reference/finder-behavior/column-view-multi.png).

## Selecting a folder vs a file

| Action | Result (AX and screenshot) |
|---|---|
| Select a folder (Fotos) | A new column with its contents is added on the right. No preview column. The window title changes to «Fotos». The path bar extends to Fotos. The view scrolls so the new column is fully visible. |
| Select a file (nota.txt) | A preview column is added on the right. The window title stays «fx-list». The path bar extends to the file name («nota.txt»). |
| Select several files | The preview column shows a stack of icons, «3 elementos» (3 items) and «3 documentos - 28 KB» (3 documents – 28 KB). The info rows show date ranges («25 – 27 de nov de 2026»). |

- The window's target is the deepest chosen folder (a chosen file's folder). Go ▸ Enclosing Folder (⌘↑) chooses one column to the left and the columns stay: from specimen ▸ Proyecto ▸ Notas, ⌘↑ chooses Proyecto, then specimen (2026-12-10 lab, `fushi-lab/compare-2026-12-10/specimen`). Fushi does the same; past the window's own folder it opens the parent folder with the folder it left chosen.
- Fushi's Back and Forward still step through the window's folders, not through the choices in its columns: whether Finder's history records each choice was not measured.
- «^0 elementos» / «^0 items»: `LocalizableMerged.strings` `I_ITEMS_V1`. «^0 documentos» / «^0 documents»: `I_DOC_V1`.
- Selection carries over when switching views: three files selected in list view were still selected in column view.

## Preview column

The column has the default column width (245). When scrolled to the end, it shows 240 pt (x=860–1100). Content is inset 10 pt and 203 wide. Source: `ax tree <win> 0.2.0.0.9 4`, [column-view-image.png](../reference/finder-behavior/column-view-image.png).

| Part | Frame (window pt) | Content |
|---|---|---|
| Preview (`previewPaneQLPreview`) | (870,62) 203 × 269 | Quick Look: a 203 × 203 image centred at y=95 for images, PDFs and apps; a scrollable text view for plain text |
| Name | (870,357) 203 × 20 | bold, «nota.txt» |
| Kind and size (`sizeAndKind`) | (869,379) 205 × 18 | «Texto sin formato - 5 bytes» (medium kind `KIND_FORMATTER_4_1`, " - ", size; Fushi shows the LaunchServices kind, «Documento de texto sin formato», as [list-view.md](list-view.md#kind-strings) explains); 13 pt (cap height 10 px in the 2026-12-10 Finder captures (`fushi-lab/compare-2026-12-10`, raw pixels)), where the preview pane's is 11 pt |
| «Información» (Information) | (869,403) | section title, 13 pt bold like «Etiquetas» (cap height 10 px); `ColumnPreview.strings` `W7L-LA-s4a` |
| «Mostrar más» / «Mostrar menos» (Show More / Show Less) | (989,405) 85 × 16, right-aligned, accent colour | `AXToggle`; images only; `4jc-Hy-JNJ.title` / `.alternateTitle` |
| Metadata rows | 203 × 22, pitch 23, from y=425 | title left (secondary), value right-aligned, hairline between rows |
| «Etiquetas» (Tags) | title; token field 203 × 33 below | placeholder «Agregar etiquetas…» (Add Tags…), `2wl-9C-wUI` |
| Quick Actions | buttons centred at y≈736–778 | see the next table |

- The text view is framed: a 2 px rgb(41,41,41) line with corners of radius ≈5, 1 px outside the AX frame (x 869–1073, y 61–331), the text 9 px in from the line's outer edge, and an always-shown scroller track (x 1059–1069). Source: raw pixels of `rt-dark-3columns-finder.png` (2026-12-10 captures).

- In a short window the band stays and the rest scrolls. At a 920 × 436 pt window, the column's scroll area is (680,52) 240 × 297: the column's 367 pt minus the 70 pt Quick Actions band pinned at its foot (buttons at y 363–364). The picture box shrinks to 203 × 191 at (690,62), the pane's rule ([preview-pane.md](preview-pane.md)) with a 297 pt viewport; the name follows at y 279 and «Información» at y 325, and the rows scroll under the band (scroller (902,51) 19 × 267). Source: `ax tree` of the lab window `vo-lab` with `imagen.png` selected, 2026-12-12 (`fushi-lab/scratch/vo-finder/vl6-tree.txt`, `vl6-b.png`).

Metadata rows: «Creación» (Created, `3le-R7-Qpt`), «Modificación» (Modified, `QS2-p8-Khf`) and «Última apertura» (Last opened, `Vn0-3M-3gY`) for every file. Apps add «Versión» (Version, `lph-Ck-t1E`), «1.0». After «Mostrar más», images add «Creación del contenido» (Content Created; read from AX, no Finder key found).

- Values use the width-adaptive date formatter from [list-view.md](list-view.md). The 149 pt Created field shows «15 ene 2025, 12:00 pm». The 113 pt Last opened field shows «15/01/25, 12:00 pm».

### Quick Actions by file type

Source: AX buttons in the preview column after each `ax select`.

| Selection | Buttons, left to right |
|---|---|
| imagen.png, foto.jpg | «Girar a la izquierda» (Rotate Left) 74 × 56 (label on two lines), «Marcado» (Markup) 52 × 41, «Más…» (More…) 37 × 41 |
| documento.pdf | «Marcado», «Más…» |
| nota.txt, vacio.txt, README.md, Calculadora.app, 3 files | «Más…» only |

- Strings: «Girar a la izquierda» `LocalizableMerged.strings` `N271` (Rotate Left); «Marcado» `QK4` (Markup); «Más…» `QK8` (More…).
- Button ids: `APPEXTENSION-com.apple.finder.RotateQuickAction`, `…MarkupQuickAction`, `QuickActionMoreButton`.
- The set is not stable for one file. imagen.png twice showed «Marcado», «Crear PDF» (Create PDF; `…CreatePDFQuickAction`, string from the extension) and «Más…» instead of Rotate. Source: [column-view-image.png](../reference/finder-behavior/column-view-image.png). What decides the set was not determined.

## View options

The View Options panel shows these for a column-view window. Source: AX dump of the panel.

| Control | es-419 | English | Default | Key (`ViewOptionsWindow.strings`) |
|---|---|---|---|---|
| Checkbox | «Abrir siempre en visualización como columnas» | Always open in column view | off | `531` |
| Popup | «Agrupar por:» | Group By: | «Ninguno» (None) | `bS5-J6-Rxh` |
| Popup | «Ordenar por:» | Sort By: | «Nombre» (Name) | `g8b-xI-Hb0` |
| Popup | «Tamaño del texto:» | Text size: | 13 (choices 10–16) | `52`/`101`/`191`/`396` (same text) |
| Checkbox | «Mostrar íconos» | Show icons | on | `203` |
| Checkbox | «Mostrar ícono de vista previa» | Show icon preview | on | `41`/`104`/`205`/`402`/`bd2-C8-PiN` (same text) |
| Checkbox | «Mostrar columna de vista previa» | Show preview column | on | `207`/`dEQ-69-vHl` (same text) |
| Checkbox | «Ajustar tamaño de columnas al nombre de los archivos» | Resize columns to fit filenames | off | `0bx-9v-NAr` |

- There is no «Usar como predeterminado» (Use as Defaults) button for column view. Source: panel AX dump; Apple: "isn't available for Column view" (https://support.apple.com/guide/mac-help/change-folders-displayed-finder-mac-mchldaafb302/mac).
- The options are global, not per folder. They live in `com.apple.finder` `StandardViewOptions > ColumnViewOptions` (`FontSize`, `ColumnShowIcons`, `ShowIconThumbnails`, `ShowPreview`, `ColumnShowFolderArrow`, `ColumnWidth`, `ArrangeBy` = `dnam`).
- «Mostrar íconos» off: the name text moves to column x + 15, where the icon was.
- «Mostrar columna de vista previa» off: selecting a file adds no column. The lab folder's column becomes the last one.
- «Ajustar tamaño de columnas…» on: each column takes the width of its longest name. Here the widths were 274, 274, 274, 274, 371, 164, 174, 164, 439. The longest name still truncated at 439, so there is a cap. Source: AX frames, [column-view-fit-names.png](../reference/finder-behavior/column-view-fit-names.png). Turning it off left the browser scrolled to the far left, with a blank strip right of the preview column until the window was reopened.

## What could not be measured

- Keyboard behaviour. No key events were allowed. **(not measured)**: Up/Down Arrow move within a column; Right Arrow enters the selected folder's column and Left Arrow returns to the parent column (general macOS behaviour; Apple's shortcut list documents Right/Left Arrow only for list view, https://support.apple.com/en-us/102650). Command-3 switches to column view (same page).
- Drag-resizing a column (normal drag resizes one column; Option-drag is commonly documented as resizing all, and a double click on the divider as fitting the column, Option-double-click every column: [TidBITS](https://tidbits.com/2026/01/29/make-finder-window-columns-resize-to-fit-filenames/)) **(not measured)**: they need pointer input, and AX cannot set column widths.
- What «Más…» in Quick Actions opens. Pressing it would leave a menu open. The strings «Personalizar…» (Customize…, `N274`) and «Menú de acciones rápidas» (Quick Actions, `QK1`) suggest a menu with more actions and a Customize item **(not measured)**.
- Hover, click and drag behaviour. These need the pointer.
- Light mode.
