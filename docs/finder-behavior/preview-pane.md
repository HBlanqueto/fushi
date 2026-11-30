# Finder's preview pane

## Goal and scope

This file records Finder's preview pane (View ▸ «Mostrar vista previa», ⇧⌘P) in icon view on one Mac: its geometry, text styles, colours, values, and how it changes with the pane's height and the selection. An engineer rebuilds it 1:1 in Fushi from it. The column view's preview column shows the same content in a 203 pt column; it is in [column-view.md](column-view.md) "Preview column". The Quick Actions buttons are there too.

## Reader, inputs and outputs

- Reader: an engineer who builds Fushi's preview pane (`views::preview_pane`, `views::Preview`).
- Inputs: a lab window on a scratch folder filled by [probe/populate.sh](probe/populate.sh), plus a 3 MB file in `Fotos/Sub`; the AX probe [probe/ax.swift](probe/ax.swift); 1x captures of the lab window alone (`screencapture -l`).
- Output: this file.

## System

macOS 27.2.1 (26B131), es-419 interface, es_MX region, Dark appearance, 1x display.

## How it was measured

1. Opened the lab folder, then set icon view and bounds {40, 300, 1040, 1000} (1000 × 700) with Finder's AppleScript.
2. Showed the pane with ⇧⌘P, posted only while Finder was frontmost and AX named the lab window focused. Finder's View menu lists no items in AX until it opens, so `AXPress` on the item was not possible.
3. Selected items with `ax isel` (the icon view's `AXSelectedChildren`).
4. Read frames with `ax tree <window> 0.2.4 4`.
5. Matched each text's ink width in the capture to the system font's advance width at sizes 11–15 and four weights; every match is within 2 pt.
6. Read colours from the capture's pixels. The opaque look comes from a screenshot of an inactive Finder window, which the owner took.
7. Repeated the frames with the window 500 and 420 pt tall.

## Layout

Window 1000 × 700 pt, pane 250 pt wide. Frames are in window points.

| Part | Frame | Notes |
|---|---|---|
| Pane | x 750–1000 | A 1 pt divider at its left. |
| Scroll area (`previewPaneScrollView`) | (750,52) 250 × 578 | Content 10 pt in and 230 pt wide; it scrolls. |
| Picture box (`previewPaneQLPreview`) | (760,62) 230 × 302 | A folder's 230 × 230 icon centred; a text file's text; an image's picture. |
| Name | bottom edge at y=410 | One line: (760,390) 230 × 20. Two lines: (760,366) 230 × 44, then cut at the end with «…». |
| Kind and size (`sizeAndKind`) | (759,412) 232 × 18 | «Carpeta - 3.1 MB», «Texto sin formato - 2 bytes». |
| «Información» | (759,436) 78 × 18 | Images add «Mostrar más» (906,438) 85 × 16 at its right. |
| Rows | 230 × 22 from y=458, pitch 23 | Created, Modified, Last opened. Title left, value right; a hairline between rows, none after the last. |
| «Etiquetas» (Tags) | (759,537) 62 × 18 | |
| Tag field | (760,560) 230 × 33 | A token field, placeholder «Agregar etiquetas…». |
| Quick Actions band | y 630–700, 70 pt | Opaque in the content's colour, no hairline. |

## Picture box and pane height

The picture box gives up height when the pane is short. The rest of the content keeps its size and scrolls.

| Scroll area height | Picture box | Folder icon |
|---|---|---|
| 578 | 230 × 302 | 230 × 230 |
| 378 | 213 × 230 | 213 × 213 |
| 298 | 213 × 192 | 192 × 192 |

The content narrows to 213 pt when it scrolls, beside the scroller. Fushi models the box as `clamp(height − 148, 192, 302)`, which gives all three rows.

## Text

Everything is left-aligned except the row values, which are right-aligned.

| Text | Font | Colour |
|---|---|---|
| Name | 15 pt regular (title 3) | Label |
| Kind and size | 11 pt regular (subheadline) | Secondary |
| «Información», «Etiquetas» | 12 pt bold (callout, bold) | Label |
| Row titles | 11 pt regular | Secondary |
| Row values | 11 pt regular | Label |

## Values

- **Folder size.** The kind line ends with the folder's total, «Carpeta - 3.1 MB». A 3 MB folder showed its size at once. The owner's screenshot shows «Carpeta - 1.58 GB» for a larger folder.
- **Dates.** The list view's formatter ([list-view.md](list-view.md) "Width-adaptive format"), with the level picked per field width. Created (176 pt field) and Modified (155 pt) are medium, «22 nov 2026, 10:56 pm». Last opened (140 pt) is short, «27/11/26, 10:55 am». Today and yesterday stay relative at both levels, «hoy, 10:17 am». In the 203 pt preview column, a 149 pt field is medium and a 113 pt field is short.
- **Last opened** is Spotlight's `kMDItemLastUsedDate` (`mdls -raw -name kMDItemLastUsedDate`), not the file's access time. Every lab item showed the `mdls` value, 16:17 UTC, as «hoy, 10:17 am». In the owner's screenshot a folder reads «27/11/26, 10:55 am» in Finder, while a reader of the access time shows «hoy» after merely listing it.

## Selections

| Selection | Pane |
|---|---|
| One item | As above. |
| An image | Adds «Mostrar más»; the band holds Rotate Left, Markup and More… ([column-view.md](column-view.md) "Quick Actions by file type"). |
| Three items (2 files, 1 folder) | A stacked icon (`previewPaneIcon`, 232 × 304); name «3 elementos»; «2 documentos, 1 carpeta - 3.1 MB»; each date a range, «29 – 30 de nov de 2026»; Tags. |
| None | An empty scroll area 250 × 648, with no Quick Actions band. |

## Colours (Dark)

- In the key window the pane is glass, like the sidebar: what lies behind the window shows through it, blurred.
- In an inactive window it is opaque: pane (37,38,42) beside content (32,32,34), with a (63,64,68) divider.
- The Quick Actions band is the content colour in both states.
- Row hairlines: (70,77,78) over the glass.
- The tag field is inset in the content colour; its placeholder is secondary.

## What could not be measured

- The «--» a folder shows while Finder counts it: the lab folder counted at once.
- The tag field focused or holding tags.
- «Mostrar más» and the rows it adds for images.
- Light appearance.
- Font sizes are inferred from widths, not read from AX.
