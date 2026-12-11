# Finder gallery view

## Goal

Describe Finder's gallery view («visualización como galería», gallery view) closely enough to rebuild it 1:1 in Fushi: the large preview, the thumbnail strip, the preview pane with Quick Actions, and the view options.

## Reader and scope

For engineers who build Fushi's gallery view. This doc covers the content column in gallery view. The window frame, toolbar, sidebar and path bar are in [finder-window.md](../finder-window.md). Menu items («Como galería» ⌘4, «Mostrar vista previa» ⇧⌘P) are in [finder-menus.md](../finder-menus.md). The preview pane reuses the column view preview; its rows and strings are in [column-view.md](column-view.md).

## Inputs and outputs

- Input: the `populate.sh` lab folder (17 items).
- Output: the facts below, the AX dumps they come from, and screenshots in `docs/reference/finder-behavior/`.

## System

macOS 27.2.1 (26B131), language es-419, region es_MX, Dark appearance, default accent, 2560 × 1440 at 1x.

## How it was measured

Shared method, probe tool and lab folder: [README.md](README.md#method).

1. Window 1100 × 820 at (200,140), as in [list-view.md](list-view.md). The sidebar is 222 pt wide. All x/y are window points.
2. Switch the view: `ax act <win> 1.1.0.3 AXPress`. That is the toolbar segment «visualización como galería», which needs no menu bar or activation. `ax mouse` was the same before and after.
3. Read the layout: `ax tree <win> 0.2 5`.
4. Select: `ax select` and `AXSelected` do not work on gallery items. The selection was set in list view (`ax act <win> 1.1.0.1 AXPress`, `ax select <win> imagen.png`) and carried over when switching back to gallery.
5. View options: with my window in front (helper `$FX/tools/fx-list/front.sh` under the Finder lock), press the panel's radios and checkboxes with `AXPress`, read the window, capture it, and undo in the same sequence. `defaults read com.apple.finder StandardViewOptions` was identical before and after.
6. Pixels: `ax shot` plus `$FX/tools/fx-list/png.py`.

Screenshots are cropped to the content column: subtract 222 from x to find a point in them.

## Layout (preview pane off, medium thumbnails)

Source: `ax tree <win> 0.2 5`, [gallery-view-default.png](../reference/finder-behavior/gallery-view-default.png), [gallery-view-image.png](../reference/finder-behavior/gallery-view-image.png).

| Part | Frame (window pt) | Notes |
|---|---|---|
| Scroll area | (222,52) 878 × 740 | holds an `AXList` (`AXCollectionList`, id `GalleryView`) |
| Large preview | (254,84) 814 × 617 | 32 pt inset from the content column's left, top and right; bottom at y=701 |
| Thumbnail strip | band (227,716) × 54 tall | one `AXSectionList`; items are `AXGroup` → `AXImage` named after the file |
| Thumbnails | 48 × 48 at y=719, first at x=230, pitch 59 (gap 11) | |
| Horizontal scroller | (221,774) 880 × 19 | scrolls the strip |
| Path bar | from y=791 | unchanged |

- The large preview is Quick Look. A text file shows a scrollable text view inside a rounded box (2 px border rgb(42,42,42) on rgb(30,30,30)). An image fills the area, scaled to fit. In the 1100 × 700 windows of the 2026-12-10 captures a 600 × 400 PNG shows ≈784 × 523 and the Sonoma picture ≈525 × 524: scaled up to the area's height, past the square of its shorter side.
- With nothing selected, the preview area is empty.
- Thumbnails are content previews when «Mostrar ícono de vista previa» is on. Text files appear as white pages; other files show their icon.
- Background rgb(31,31,32).

## Thumbnail sizes

«Tamaño de miniatura:» (Thumbnail size:, `ViewOptionsWindow.strings` `JYR-uY-VZK`) has three radios. Source: AX frames after each radio press; [gallery-view-thumb-large.png](../reference/finder-behavior/gallery-view-thumb-large.png).

| Radio (AX description) | Thumbnail | Pitch | Strip band |
|---|---|---|---|
| «tamaño de miniatura pequeño» (small) | 32 × 32 | 41 | y=751, 36 tall |
| «tamaño de miniatura mediano» (medium, default) | 48 × 48 | 59 | y=716, 54 tall |
| «tamaño de miniatura grande» (large) | 64 × 64 | 77 | y=698, 72 tall |

- The default is medium: `GalleryViewSettings > iconSize` = 48 in `StandardViewSettings`.
- The large preview frame stayed (254,84) 814 × 617 in AX at every size. With large thumbnails the strip band starts at y=698, which overlaps the preview's bottom (701). How the preview reflows was not measured.
- Changing the thumbnail size cleared the selection. The preview went empty and the path bar went back to the folder.

## Filenames under thumbnails

«Mostrar nombre de archivo» (Show filename, `NoM-mj-iwp`) is off by default. On, it changes the strip:

- Band at y=685, 88 tall. Thumbnails stay 48 × 48 at y=688, and the pitch grows to 95.
- Labels sit under each thumbnail, at most two lines, truncated in the middle: «archivo-con-un-nombre…ado.txt».
- Source: AX and [gallery-view-filenames.png](../reference/finder-behavior/gallery-view-filenames.png).
- The setting is global: `StandardViewOptions > GalleryViewOptions > ShowTitles` (0 here).

## Selected thumbnail

- A rounded rectangle rgb(86,86,87) sits behind the thumbnail, extending 3 pt on each side (54 × 54 for a 48 pt thumbnail).
- It looks the same in active and inactive windows; no accent colour is used. Source: pixels of the active and inactive captures, [gallery-view-image.png](../reference/finder-behavior/gallery-view-image.png).
- On a white thumbnail (a text file) only the 3 pt ring shows.
- In the 2026-12-10 Finder captures (`fushi-lab/compare-2026-12-10`, raw pixels) the backing is rgb(86,86,86) dark and rgb(189,189,189) light, the tertiary label's ink, radius about 7. The strip's thumbnails are the pictures themselves, filling 48 × 48 (a text file is a full white square). The large preview is the picture itself too: corner radius about 4, no rim, no shadow, a transparent PNG kept transparent. The overlay scroller takes no room: the backing ends 5 px above the window's foot.

## Preview pane

«Mostrar columna de vista previa» (Show preview column, `ViewOptionsWindow.strings` `207` or `dEQ-69-vHl`, same text) shows a metadata pane on the right. View > «Mostrar vista previa» (Show Preview, ⇧⌘P; [finder-menus.md](../finder-menus.md)) is probably the same toggle (not verified). For this user it is off (`StandardViewOptions > GalleryViewOptions > ShowPreviewPane` = 0); the factory default was not read. Source: AX with imagen.png selected, [gallery-view-preview-pane.png](../reference/finder-behavior/gallery-view-preview-pane.png).

| Part | Frame (window pt) | Content |
|---|---|---|
| Splitter | x=806, 1 pt | `AXSplitter` value 806 |
| Pane (`previewPaneScrollView`) | (806,52) 294 × 698 | translucent: the thumbnail strip continues underneath, blurred |
| Header | icon 50 × 50 at (815,71); name (874,76); kind and size (873,98) | «imagen.png», «Imagen PNG - 28 KB» |
| «Información» + «Mostrar más» | (815,139); toggle (1006,141) 85 × 16 | as in column view |
| Metadata rows | 274 × 22, pitch 23, from y=161 | «Creación», «Modificación», «Última apertura» |
| «Etiquetas» | (815,240); token field 274 × 33 | «Agregar etiquetas…» |
| Quick Actions | bottom of the pane, y=764–820 | below the pane, over a blurred band |

- With the pane on, the large preview shrinks to 520 × 617 and the path bar to 570 wide. Both stay left of the splitter.
- Unlike column view, the pane puts a small icon next to the name instead of a large preview on top. The rows, strings and keys are in [column-view.md](column-view.md).

### Quick Actions

| Selection | Buttons, left to right |
|---|---|
| imagen.png | «Girar a la izquierda» (Rotate Left, `N271`) 74 × 56, «Marcado» (Markup, `QK4`) 52 × 41, «Más…» (More…, `QK8`) 37 × 41 |

- With the preview pane off, gallery view shows no Quick Actions buttons. Source: AX tree with imagen.png selected and the pane off.
- The buttons for other file types were measured in column view, which uses the same buttons: PDF gets Markup and More; text, apps and multiple selections get More only. See [column-view.md](column-view.md).

## View options

Source: AX dump of the View Options panel with a gallery-view window in front; [gallery-view-options-panel.png](../reference/finder-behavior/gallery-view-options-panel.png).

| Control | es-419 | English | Default |
|---|---|---|---|
| Checkbox | «Abrir siempre en visualización como galería» | Always open in gallery view | off |
| Popup | «Ordenar por:» | Sort By: | «Nombre» (Name) |
| Radios | «Tamaño de miniatura:» | Thumbnail size: | medium |
| Checkbox | «Mostrar columna de vista previa» | Show preview column | off (this user) |
| Checkbox | «Mostrar ícono de vista previa» | Show icon preview | on |
| Checkbox | «Mostrar nombre de archivo» | Show filename | off |
| Button | «Usar como predeterminado» | Use as Defaults | present but disabled |

- Gallery view has no «Agrupar por:» (Group By:) popup.
- English labels come from `strings -a Base.lproj/ViewOptionsWindow.nib`: "Sort By:", "Thumbnail size:", "Show preview column", "Show icon preview", "Show filename", "Use as Defaults".

## What could not be measured

- Keyboard behaviour. Apple: "press the Left or Right Arrow key" to browse the row (https://support.apple.com/guide/mac-help/change-folders-displayed-finder-mac-mchldaafb302/mac) **(not measured)**. Command-4 switches to gallery view (https://support.apple.com/en-us/102650) **(not measured)**.
- Selecting a thumbnail through AX. Gallery items expose no settable selection.
- How the large preview reflows with large thumbnails or filenames on. The AX frame did not change while the preview was loading.
- Quick Actions in gallery view for file types other than images.
- Click, scroll and swipe behaviour. These need the pointer.
- Light mode.
