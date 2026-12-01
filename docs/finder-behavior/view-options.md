# Finder's View Options panel

## Goal and scope

This file records Finder's View Options panel (View ▸ Show View Options, ⌘J) on macOS 27.2.1, es-419, Dark mode: its window, the controls of each view with their frames, and what Fushi's `src/view_options.rs` builds from them. What each option does to a view is in the view's own document: [icon-view.md](icon-view.md#view-options-panel-icon-view), [list-view.md](list-view.md#available-columns-view-options), [column-view.md](column-view.md#view-options), [gallery-view.md](gallery-view.md#view-options). The options and their Linux mapping are rows of [feature-catalogue.md](feature-catalogue.md#c2-view-options-j-per-view-and-per-folder).

## Reader, inputs and outputs

- Reader: an engineer who changes `src/view_options.rs`, or a view that should honor one more option.
- Inputs: the panel read through Accessibility (frames, roles, values), window captures at backing scale 1, `es_419.lproj/ViewOptionsWindow.strings` and `LocalizableMerged.strings` (VO1, VO14–VO21, VO26, N35, N36).
- Outputs: this file and the captures [view-options-icons.png](../reference/finder-behavior/view-options-icons.png), [view-options-list.png](../reference/finder-behavior/view-options-list.png), [view-options-columns.png](../reference/finder-behavior/view-options-columns.png), [view-options-gallery.png](../reference/finder-behavior/view-options-gallery.png), all four taken once the panel had grown to 344 × 646.

Coordinates are points from the panel's top-left corner, title bar included.

## Steps

1. Made a lab folder `vo-lab` (two folders, a text file, a PNG) and opened it in a Finder window of its own, moved to a corner.
2. Set the window's view with Finder AppleScript (`set current view of Finder window id … to icon view`, then list, column and flow view).
3. Raised the window, checked that Finder's front window was the lab folder, and pressed View ▸ «Mostrar opciones de visualización» through Accessibility.
4. Dumped the panel (`AXSystemFloatingWindow`, identifier `ViewOptions`) with `probe/ax.swift tree` and captured it with `screencapture -l`, once per view. Other measuring sessions raised their Finder windows meanwhile, so each dump was kept only when the panel's title and checkboxes named the lab folder's view.
5. Read the separators and the title bar from the captures' pixels.
6. Closed the panel with View ▸ «Ocultar opciones de visualización» and closed the lab window.

## 1. The window

1. One floating utility panel serves every window: it follows Finder's main window and swaps its controls when that window's view changes. Its title is the folder's name, 11 pt, centered, in the title bar's secondary color. The View menu item reads «Ocultar opciones de visualización» while it is open (N36).
2. Title bar 25 tall (#272929, a 1 px line at y 24), with only a close button (12 × 12 at (7, 7)); the content is #1f2122. Separators are full-width 1 px lines, #3a3c3d.
3. Text is 11 pt (AX label frames: «Agrupar por:» 68 wide, «Espaciado de la cuadrícula:» 146; the system font's widths at 11 pt are 66 and 143). Checkboxes, radio buttons and pop-ups are 16, 16 and 22 tall.
4. Size: 286 × 632 when it first opened in icon view, 286 × 646 after list view, 344 × 646 after column view, whose longest checkbox needs the width. It grows to fit each view it shows and never shrinks: icon and gallery view stayed 344 × 646 afterwards. At 344 wide the pop-ups and the sliders move or stretch with the right margin (19); everything else keeps its x.
5. Column and gallery view alone were not seen at their own height: the panel had already grown when they were measured.

## 2. Controls

Every view starts with «Abrir siempre en visualización como …» (VO14–VO17, checkbox at (19, 35), 16 tall) and «Explorar con visualización como …» (VO18–VO21, at (29, 57), disabled until the first is checked), then a separator at y 79.

### Icon view (286 × 632)

| y | Control | Frame |
|---|---|---|
| 88 | «Agrupar por:» label (19, 91); pop-up | (94, 88) 173 × 22 |
| 116 | «Ordenar por:» label (19, 119); pop-up | (94, 116) 173 × 22 |
| 144 | separator | |
| 153 | «Tamaño de íconos:» and «104 × 104» | (19, 153), (126, 153) |
| 170 | small icon 18 × 18 at (19, 171); slider 0–112 with 9 tick marks; large icon 34 × 34 at (233, 163) | (43, 170) 184 × 20 |
| 198 | «Espaciado de la cuadrícula:» | (19, 198) |
| 215 | small grid image; slider 1–100 with 8 tick marks; large grid image | (43, 215) 184 × 20 |
| 248 | separator | |
| 257 | «Tamaño del texto:» label (19, 260); pop-up 10–16 | (121, 257) 66 × 22 |
| 285 | «Posición de la etiqueta:»; radios «Abajo» (19, 306), «Derecha» (75, 306) | (19, 285) |
| 328 | separator | |
| 337 | «Mostrar información», «Mostrar ícono de vista previa», 20 apart | (19, 337), (19, 357) |
| 399 | separator | |
| 408 | «Fondo:»; radios «Predeterminado», «Color», «Imagen», 18 apart | (19, 408), (19, 425) |
| 483 | separator | |
| 591 | «Usar como predeterminado», centered | (60, 591) 166 × 22 |

### List view (286 × 646)

| y | Control | Frame |
|---|---|---|
| 88, 116, 144 | as icon view: «Agrupar por:», «Ordenar por:», separator | |
| 153 | «Tamaño de íconos:» label (19, 171); small icon (142, 169) 18 × 18 and large icon (179, 153) 34 × 34, each a button over its radio | radios (143, 193), (188, 193) 16 × 16 |
| 217 | «Tamaño del texto:» label (19, 220); pop-up | (121, 217) 66 × 22 |
| 245 | «Mostrar columnas:», then 12 checkboxes 20 apart: Estado de iCloud, Última modificación por, Compartido por (disabled outside iCloud Drive), Fecha de modificación, Fecha de creación, Fecha de última apertura, Fecha en que se agregó, Tamaño, Clase, Versión, Comentarios, Etiquetas | (19, 245); first box (19, 263) |
| 505 | separator | |
| 514 | «Usar fechas relativas», «Calcular todos los tamaños», «Mostrar ícono de vista previa», 20 apart | (19, 514) |
| 596 | separator | |
| 605 | «Usar como predeterminado» | (60, 605) 166 × 22 |

### Column view (344 wide)

| y | Control | Frame |
|---|---|---|
| 88, 116, 144 | as icon view, pop-ups at x 152 | |
| 153 | «Tamaño del texto:» label (19, 156); pop-up | (121, 153) 66 × 22 |
| 181 | «Mostrar íconos», «Mostrar ícono de vista previa», «Mostrar columna de vista previa», «Ajustar tamaño de columnas al nombre de los archivos», 20 apart | (19, 181), last 306 wide |

No «Usar como predeterminado»: Apple says it "isn't available for Column view" ([Mac User Guide](https://support.apple.com/guide/mac-help/change-folders-displayed-finder-mac-mchldaafb302/mac)).

### Gallery view (344 wide)

| y | Control | Frame |
|---|---|---|
| 88 | «Ordenar por:» label (19, 91); pop-up (no «Agrupar por:») | (152, 88) 173 × 22 |
| 116 | separator | |
| 125 | «Tamaño de miniatura:» | (19, 125) |
| 147–201 | three pictures, bottom-aligned at y 201, equal gaps: 34 × 28 at x 19, 50 × 41 at x 131, 66 × 54 at x 259; a radio centered under each at y 207 | |
| 229 | separator | |
| 238 | «Mostrar columna de vista previa», «Mostrar ícono de vista previa», «Mostrar nombre de archivo», 20 apart | (19, 238) |
| 605 | «Usar como predeterminado» | (89, 605) 166 × 22 |

«Usar como predeterminado» was disabled in icon and gallery view, whose options matched the defaults, and enabled in list view, whose did not.

## 3. Fushi

1. `src/view_options.rs` builds the panel as the scene `view-options`, opened and closed by View ▸ Show View Options (`window.rs`), which reads «Ocultar opciones de visualización» while it is open, and by the same item in the empty-space context menu and the Action menu. The scene is a BK panel (`WindowOptions::panel(PanelBehavior::UTILITY)`): it floats over the browser windows, hides while Fushi is inactive and opens without the keyboard, so the browser window keeps the menu bar (sweep C15); on macOS it has AppKit's utility title bar with only a close button, 286 × 631. It lays each control at Finder's frame less Finder's 25-point title bar, and grows like Finder's from each view's own size; column and gallery view's own heights are estimated (§1.5).
2. The browser window that was active last is the panel's: `view_options::use_front` shows its folder name, view and own-view flag, and applies what the panel asks. The panel keeps following that window while it holds the keyboard itself.
3. These options drive the view through what `views::FolderView` and Settings ▸ Visualización already store:
   - «Abrir siempre en visualización como …» shows whether the folder keeps a view of its own (`folder_views_v2`). Unchecking drops it and the folder takes the defaults again; checking keeps the current view. Fushi gives a folder its own view as soon as its view changes there, so the box checks itself then.
   - «Agrupar por:» lists «Ninguno» and «Clase»: Fushi's views group by kind only (`grouped`).
   - «Ordenar por:» lists Fushi's sort keys (Nombre, Clase, Fecha de modificación, Tamaño); in icon view it is the arrangement, «Ninguno» first.
   - «Tamaño de íconos:» in icon view (`icon_size`, the status bar slider's range).
   - The rest are fields of `view_options::Options`, kept with the folder's view in `folder_views_v2` and in `view_defaults`: icon view's two sliders with Finder's small and large end glyphs and an unfilled, ticked track (BK `Slider::minimum_value_label`, `maximum_value_label`), «Espaciado de la cuadrícula:» (`views.rs` `grid_pitch`: above 65 the columns widen 1.2 pt a step, below 27 the rows shorten 0.6 pt, as icon-view.md "Grid spacing" measures), «Tamaño del texto:» and «Mostrar ícono de vista previa»; list view's «Tamaño de íconos:» (16 pt icons in 20–23 pt rows, or 32 pt icons in 36 pt rows), «Tamaño del texto:», «Usar fechas relativas» and «Mostrar ícono de vista previa»; column view's «Tamaño del texto:», «Mostrar íconos», «Mostrar ícono de vista previa» and «Mostrar columna de vista previa»; gallery view's «Tamaño de miniatura:» (32, 48, 64 pt) and «Mostrar ícono de vista previa». With icon preview off a file shows its kind's icon (`icons::kind_icon`). Icon view's «Posición de la etiqueta: Derecha» sets the name right of the icon in Finder's 230 × 124 cell at 104 pt (BK's `label_position: Edge::Trailing`), and «Mostrar información» adds Finder's info line (BK's `CollectionView::item_info`): a folder's item count («Ningún elemento», «1 elemento», «N elementos»), an archive's or disk image's size, and a picture's pixel size «W × H» as Get Info writes it (read from the header and cached, `view_options::pixel_size`; Apple's guide names image dimensions, the format is not paired on this Mac); documents and apps get none (`view_options::item_info`). Icon view's «Fondo: Color» paints the folder's icon view in the colour its well picks (white first, as Finder's) and turns the labels black on a light colour (`view_options::ink_on`). Gallery view's «Mostrar nombre de archivo» writes each name under its thumbnail in two lines, the strip 34 pt taller and its pitch 95, and «Mostrar columna de vista previa» is the folder's own: View ▸ Show Preview toggles it in gallery view, while the other views keep the window's. List view's «Calcular todos los tamaños» measures each folder's total on a thread (`view_options::use_folder_sizes`, `folder_bytes`), writes it as each is known («0 bytes», «2 bytes», as list-view.md measured) and stops the walk when the listing or the option changes; sorted by size, a folder takes its place by its total once known and sorts as «--» until then (`views::sort_by_folder_sizes`). List view's «Mostrar columnas» shows and hides Date Modified, Date Created (the file system's birth time), Date Last Opened (`platform::last_opened`), Date Added and Version (Spotlight on macOS; Linux has no source, so «--»), Size, Kind, Comments (`user.xdg.comment`) and Tags; it and the header's secondary-click menu edit the same hidden columns (`Options::list_columns`, BK's `Table::column_customization`), and Name always shows. The columns stand in Finder's default order (Name, Date Modified, Date Created, Size, Kind, Tags, Version, Comments, Date Last Opened, Date Added); a folder saved before that order keeps its Size or Kind sort (`FolderView` reads its older indices). Dragging a header moves its column (Name stays first) and a double click on a divider fits a column to its widest cell; the order and widths are kept with the folder's view (`Options::list_order`, `list_widths`, BK's `Table::column_order` and `column_widths`). Column view's five are the app's, as Finder's `ColumnViewOptions`: one set under the key `column_view` (`view_options::ColumnView`), which the panel writes and every window draws with; a folder keeps none of them.
   - «Usar como predeterminado» writes `view_defaults`: icon view gives its arrangement, icon size, groups and Snap to Grid; the other views give their sort and groups. The default view stays the one Settings ▸ Visualización chose. It is enabled while that would change the defaults.
4. Drawn disabled in Finder's default state: «Fondo: Imagen». Its placement and scaling were not measured, because they need Finder's panel, which writes Finder's app-wide settings; it waits for the owner's go-ahead. «Explorar con …», enabled once «Abrir siempre en …» is on, opens every folder below that keeps no view of its own in this folder's view (`Options::browses_in`, `views::stored_view`), as Apple's [Change how folders are displayed](https://support.apple.com/guide/mac-help/change-folders-displayed-finder-mac-mchldaafb302/27/mac/27) says of subfolders; the nearest folder above that keeps a view decides. «Ajustar tamaño de columnas…» sizes each column to its longest name (BK's `Browser::sizes_columns_to_fit`).
5. Left out: list view's «Estado de iCloud», «Última modificación por» and «Compartido por» (iCloud), so the rows below them move up 60 points; the other Sort By and Group By keys (BK's pop-up has no disabled item).
6. Departures from Finder's look, all BK gaps: the sliders' and list view's icon images are missing (BK has no `doc.fill` or 3 × 3 grid symbol), and gallery view's pictures are BK's `photo` symbol.
