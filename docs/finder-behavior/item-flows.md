# Finder item flows: create, rename, duplicate, alias, trash

## Goal

This file records what Finder does when the user creates, renames, duplicates, aliases and trashes items: the default names and their numbering, the inline rename editor, the alerts for invalid names, and the Undo titles. An engineer rebuilds these flows 1:1 in Fushi from it.

## Reader and scope

The reader is an engineer who implements Fushi's file operations and inline rename. The scope is the File menu commands New Folder, New Folder with Selection, Rename, Duplicate, Make Alias and Move to Trash, their Undo/Redo titles, the Empty Trash and Put Back strings, and drag-and-drop modifiers. Menu items themselves are in [docs/finder-menus.md](../finder-menus.md); context menus are in [context-menus.md](context-menus.md).

## Inputs and outputs

- Inputs: the running Finder (Accessibility, Finder AppleScript `select`), the lab folder `$FX/lab/fx-flows`, `Finder.app/Contents/Resources/{es_419,en}.lproj/LocalizableMerged.strings`, `defaults read -g`, Apple's Mac User Guide.
- Output: this file and the screenshots `docs/reference/finder-behavior/item-flows-*.png`.

## System

macOS 27.2.1 (26B131), es-419, Dark appearance, 1x display; other automation used Finder at the same time.

## How it was measured

Shared method, probe tool and lab folder: [README.md](README.md#method).

1. Opened the lab window: `open "$FX/lab/fx-flows"`, `ax move fx-flows 60 590`, `ax resize fx-flows 1100 820`, icon view by `tell application "Finder" to set current view of (Finder window "fx-flows") to icon view`.
2. Every flow ran inside one `lockf -k $FX/finder.lock env FINDER_LOCK_HELD=1 sh -c '…'`, because the Undo stack is app-wide and an action in another window ends an open editor.
3. Each step: `osascript -e 'tell application "Finder" to activate'`, `ax raise`, select with Finder AppleScript (`tell application "Finder" to select {POSIX file "…/nota.txt" as alias}`), open the File menu once with `AXPress` (`$FX/tools/fx-menus/mbopen Archivo`) so AppKit validates it, then `ax menubar 'Archivo>…' <win>`.
4. The editor was read with a focused-element tool (`$FX/tools/fx-menus/fe show|set|act`, built on `AXFocusedUIElement`) and `ax focused`; window captures with `ax shot fx-flows`.
5. Undo/Redo titles were read by opening the Edit menu with `AXPress` and closing it with `AXCancel` (`mbopen 'Edición' 2`). A closed menu reports stale titles ("Deshacer", disabled).
6. Alerts were read with `ax wins`, `ax tree 0 '' 2` and a dialog reader (`$FX/tools/fx-menus/dlg`, prints `AXDefaultButton`), captured with `screencapture -x -R<frame>`, and dismissed with `ax act <dialog> <button> AXPress`.
7. Names on disk were checked with `ls "$FX/lab/fx-flows"` before and after each step.

Two preconditions showed up. Menu bar commands stay disabled unless Finder is the active app (Duplicate read "(disabled)" with nota.txt selected while another app was frontmost). The Undo stack is shared by all Finder windows: once it showed «Deshacer renombrar» for a rename made in another window.

## New Folder

Source: `ax menubar 'Archivo>Nueva carpeta' fx-flows` three times, then `fe show` / `ax focused`.

| Fact | Value | Source |
|---|---|---|
| First name | «carpeta sin título» (untitled folder) | N2 / FI13 |
| Second, third | «carpeta sin título 2», «carpeta sin título 3» | `ls`; a space and the lowest free number |
| After a gap | "carpeta sin título 3" was renamed away; the next New Folder took «carpeta sin título 3» again | `ls` |
| Editor | Opens inline at once, focused | `ax focused`: AXTextField id `ShrinkToFit Text Field` |
| Selection | Whole name: range (0, 19) for "carpeta sin título", (0, 21) for "… 2" | `AXSelectedTextRange` |
| Placement, icon view, Sort By None | Next free grid slot after the last item | editor at window (877, 497), after "vacio.txt" in row 3 |
| Placement, list view | Its sorted row (by name) | editor at window y=214 among rows |
| Undo | «Deshacer nueva carpeta» (Undo New Folder); Redo string «Rehacer nueva carpeta» (NF1, not read) | NF2, open Edit menu |
| Undo effect | The empty folder disappears; it is not put in the Trash | `stat ~/.Trash/<name>` → no such file |

The context menu's «Nueva carpeta» (`cmdNewFolderAtMouseLocation:`) places the folder at the click point instead ([context-menus.md](context-menus.md)).

Screenshot: [item-flows-newfolder-editor.png](../reference/finder-behavior/item-flows-newfolder-editor.png) (editor right after New Folder).

## New Folder with Selection

Source: nota.txt + README.md selected, `mbopen Archivo 4`, `ax menubar 'Archivo>Nueva carpeta con la selección (2 elementos)' fx-flows`.

| Fact | Value | Source |
|---|---|---|
| Menu title, 2 items | «Nueva carpeta con la selección (2 elementos)» (New Folder with Selection (2 Items)) | GF2_V2 |
| Menu title, 1 item | «Nueva carpeta con “fxlab-basurero.txt”» (New Folder with “^1”) | GF2_V1, File menu with one file selected |
| Folder name | «Nueva carpeta con elementos» (New Folder With Items) | GF9 |
| Editor | Opens inline with the whole name selected, range (0, 27) | `fe show` |
| Contents | The selected items move into the new folder | `ls` |
| Undo | «Deshacer nueva carpeta con la selección de 2 elementos» (Undo New Folder with Selection of ^0 Items); Redo «Rehacer nueva carpeta con la selección de 2 elementos» | GF5_V2 / GF4_V2; one item: GF5_V1 «Deshacer nueva carpeta con “^1”» |
| Undo effect | Items move back; the folder disappears | `ls` |

## Duplicate

Source: `ax menubar 'Archivo>Duplicar' fx-flows` per selection, `ls` diff.

| Original | Copy name | Source |
|---|---|---|
| nota.txt | «Copia de nota.txt» | N4_V1 «Copia de ^=1» / English "^=1 copy" |
| nota.txt (2nd, 3rd) | «Copia de nota 2.txt», «Copia de nota 3.txt» | N4_V2 «Copia de ^=1 ^=0» / "^=1 copy ^=0"; the number goes before the extension |
| Copia de nota.txt | «Copia de nota 4.txt» (the prefix is recognized; no "Copia de Copia de") | `ls` |
| Alias de nota.txt | «Copia de Alias de nota.txt» (the alias prefix is kept) | `ls` |
| Carpeta vacía (folder) | «Copia de Carpeta vacía», then «Copia de Carpeta vacía 2» | `ls` |
| fxlab.tar.gz | «Copia de fxlab.tar.gz», then «Copia de fxlab 2.tar.gz» (".tar.gz" is one extension) | `ls` |
| fxlab.v1.2.txt | «Copia de fxlab.v1.2.txt», then «Copia de fxlab.v1.2 2.txt» (only the last dot) | `ls` |
| README.md + carta.rtf | «Copia de README.md», «Copia de carta.rtf» | `ls` |

- The copy becomes the selection; no editor opens (`selnames` after each step).
- In icon view with Sort By None the copy lands next to the original and may overlap a neighbor (visible in [item-flows-rename-editor-file.png](../reference/finder-behavior/item-flows-rename-editor-file.png)).
- Undo: «Deshacer duplicado de “nota.txt”» (Undo Duplicate of “^1”, DU2_V1); two items: «Deshacer duplicado de 2 elementos» (DU2_V2). Redo DU1_V1 / DU1_V2.
- English naming is inferred from the en strings; the system language is es-419, so English names were not seen.

## Make Alias

Source: `ax menubar 'Archivo>Crear alias' fx-flows`.

| Original | Alias name | Source |
|---|---|---|
| nota.txt | «Alias de nota.txt», then «Alias de nota 2.txt» | N3_V1 «Alias de ^=1» / "^=1 alias"; N3_V2 «Alias de ^=1 ^=0» / "^=1 alias ^=0" |
| Carpeta vacía | «Alias de Carpeta vacía», then «Alias de Carpeta vacía 2» | `ls` |
| fxlab.tar.gz | «Alias de fxlab.tar.gz», then «Alias de fxlab 2.tar.gz» | `ls` |
| README.md + carta.rtf | «Alias de README.md», «Alias de carta.rtf» | `ls` |

- The alias becomes the selection; no editor opens.
- Undo after Make Alias reads «Deshacer», disabled: making an alias is not undoable and clears the stack. No alias Undo string exists in `LocalizableMerged.strings`.
- An alias's context menu has «Mostrar original» (Show Original) ([context-menus.md](context-menus.md)).

## Inline rename editor

Source: `ax menubar 'Archivo>Renombrar' fx-flows` with one item selected, `fe show`, `fe actions`, `ax focused`, screenshots.

### Selected text

| Item | Editor value | Selected range | Selected text |
|---|---|---|---|
| nota.txt | nota.txt | (0, 4) | nota |
| fxlab.tar.gz | fxlab.tar.gz | (0, 5) | fxlab |
| fxlab.v1.2.txt | fxlab.v1.2.txt | (0, 10) | fxlab.v1.2 |
| fxlab-valor (folder) | fxlab-valor | (0, 11) | all |
| Carpeta vacía (folder) | Carpeta vacía | (0, 13) | all |
| Calculadora.app | Calculadora | (0, 11) | all (the hidden ".app" is not in the editor) |

The base name is selected and the extension is not. Finder treats ".tar.gz" as one extension.

### Element

| Attribute | Value |
|---|---|
| Role, id | AXTextField, `ShrinkToFit Text Field`, role description «campo de texto» |
| AXWindow, AXTopLevelUIElement | nil (a field editor outside the window tree) |
| Actions | none |
| Settable | AXValue, AXSelectedTextRange, AXSelectedText, AXFocused, AXVisibleCharacterRange |
| Frame, icon view | 15 pt tall; width fits the text: 46 ("nota.txt"), 97 ("carpeta sin título"), 108 ("carpeta sin título 2") |
| Frame, list view | 17 pt tall at the name column (window x 268): 49 × 17 for "nota.txt", 116 × 17 for "carpeta sin título 3" |

### Look

Pixel reads of `ax shot` captures; Finder was not the active app, so these are the inactive colors.

| View | Drawn box | Colors | Screenshot |
|---|---|---|---|
| Icon view | AX frame outset by 3 pt on each side, rounded (114 × 21 for a 108 × 15 field) | outer ring #4b638b, 1 pt inner line #6484bf, selected text #526287, unselected text on the dark field, white glyphs | [item-flows-newfolder-editor.png](../reference/finder-behavior/item-flows-newfolder-editor.png), [item-flows-rename-editor-file.png](../reference/finder-behavior/item-flows-rename-editor-file.png) |
| List view | Exactly the AX frame, 1 pt border #4a628a | field #1e1e1e, selected text #526287; the row keeps its selection fill #5e80df behind | [item-flows-rename-editor-list.png](../reference/finder-behavior/item-flows-rename-editor-list.png) |

The icon's rounded highlight square (#353536) stays behind the icon while editing.

### Commit and cancel through AX

| Attempt | Result |
|---|---|
| `AXConfirm` on the field | error −25206 (action unsupported); editor stays open |
| `AXCancel` on the field | error −25206 |
| `AXFocused` = false | error −25201 (illegal argument) |
| `AXValue` = "fxlab-valor" | ok; text replaced, caret at the end, range (11, 0); not committed yet |
| Another Finder window becomes main (`ax raise fx-menus`) | commits the current text: the folder became "fxlab-valor" on disk |
| Commit with the text unchanged | no rename, no new Undo entry |

Cancel has no AX path. Setting `AXValue` back to the original name and committing leaves the item unchanged.

Per Apple's guide, Return commits ("Select the item, then press Return… Type the new name. Press Return.", [Rename files, folders, and disks](https://support.apple.com/guide/mac-help/rename-files-folders-and-disks-mchlp1144/mac)). Escape cancels and clicking elsewhere commits **(not measured; not in that guide)**.

### Invalid names

Each alert is an app-modal AXDialog (description «alerta»), not a sheet, 304 pt wide, horizontally centered on the screen (x = 1128 on a 2560 pt screen, y ≈ 324). Layout: icon «Finder aviso crítico» 66 × 66 at (19, 19); message at (21, 99), 262 pt wide; informative text below it; buttons 30 pt tall, 15 pt from the sides and bottom (one button 274 wide; two buttons 134 wide with a 6 pt gap). After the alert closes, the editor is gone and the name is unchanged.

| Input | Alert message | Informative text | Buttons | Dialog height |
|---|---|---|---|---|
| "fx:dos.txt" (colon) | «No se puede utilizar el nombre “fx:dos.txt”.» / The name “^0” can’t be used. (RN31) | «Intenta utilizar un nombre con menos caracteres o sin signos de puntuación.» / Try using a name with fewer characters, or with no punctuation marks. (RN32) | «OK» (AL4) | 234 |
| ".fxpunto.txt" (leading dot) | «No puedes utilizar un nombre que comience por un punto “.” porque este tipo de nombres están reservados para el sistema. Elige otro nombre.» / You can’t use a name that begins with a dot “.”, because these names are reserved for the system. Please choose another name. (RN4) | none | «OK» | 224 |
| "nota.txt" (taken) | «El nombre “nota” con la extensión “.txt” ya existe. Elige otro.» / The name “^0” with extension “^1” is already taken. Please choose a different name. (RN18; without extension RN17) | none | «OK» | 192 |
| "Copia de nota.md" (extension change) | «¿Quieres cambiar la extensión “.txt” por “.md”?» / Are you sure you want to change the extension from “^0” to “^1”? (RN12) | «Si guardas este cambio, el documento se abrirá con otra aplicación.» / If you make this change, your document may open in a different application. (RN13) | «Utilizar .md» / Use ^0 (RN19, left) · «Conservar .txt» / Keep ^0 (RN20, right, `AXDefaultButton`) | 234 |
| "fx/barra.txt" (slash) | no alert; accepted | | | |

- A "/" is shown in Finder and stored as ":" on disk: `ls` shows "fx:barra.txt".
- In the extension alert capture the keyboard focus ring is on «Utilizar .md»; `AXCancelButton` is nil.
- `defaults read com.apple.finder FXEnableExtensionChangeWarning` has no value here (the warning is on by default).

Screenshots: [item-flows-alert-dot.png](../reference/finder-behavior/item-flows-alert-dot.png), [item-flows-alert-exists.png](../reference/finder-behavior/item-flows-alert-exists.png), [item-flows-alert-extension.png](../reference/finder-behavior/item-flows-alert-extension.png).

## Move to Trash

Source: one lock hold on `fxlab-basurero.txt`: select, `ax menubar 'Archivo>Transferir al basurero' fx-flows`, `mbopen 'Edición' 2`, then `ax menubar 'Edición>Deshacer transferencia de “fxlab-basurero.txt”' fx-flows`.

| Fact | Value | Source |
|---|---|---|
| Confirmation | None; the item leaves the folder at once | `ls` |
| Selection after | Empty | `selnames` |
| Undo | «Deshacer transferencia de “fxlab-basurero.txt”» (Undo Move of “^1”, MV2_V1; n items MV2_V2) | open Edit menu |
| Undo effect | The item returns to the folder and becomes the selection | `ls`, `selnames` |
| Redo | «Rehacer transferencia de “fxlab-basurero.txt”» (MV1_V1) | open Edit menu |
| Option alternate in the File menu | «Eliminar permanentemente…» (Delete Immediately…, N153.2) | `mbopen Archivo` |

The Trash window was never opened and the Trash was never emptied. These strings come from `LocalizableMerged.strings` only:

| Use | es-419 | English | Key |
|---|---|---|---|
| Empty Trash menu item | Vaciar basurero… | Empty Trash… | A3 |
| Empty Trash alert, message | ¿Quieres borrar permanentemente los elementos del basurero? | Are you sure you want to permanently erase the items in the Trash? | A15 |
| Empty Trash alert, informative | Esta acción no se puede deshacer. | You can’t undo this action. | A16 |
| Empty Trash alert, buttons | Vaciar basurero · Cancelar | Empty Trash · Cancel | AL10 · AL1 |
| Empty Trash progress | Vaciando el basurero… | Emptying the Trash… | ET2 |
| Put Back (Trash item menu) | Sacar del basurero | Put Back | N153.1 |
| Put Back failure | No se pudo sacar “^1” del basurero. | “^1” could not be put back. | PE130_V1 |
| Delete Immediately alert, informative | Este elemento se eliminará permanentemente. Esta acción no se puede deshacer. | This item will be deleted immediately. You can’t undo this action. | MT18_V1 (n items MT18_V2) |
| Locked item | El elemento “^0” está bloqueado. ¿Quieres transferirlo al basurero de todos modos? | Item “^0” is locked. Do you want to move it to the Trash anyway? | MT15 |
| Finder setting | Mostrar avisos antes de vaciar el basurero | Show warning before emptying the Trash | Localizable.strings |

Put Back is «Sacar del basurero», not «Recuperar». The Delete Immediately alert's title and buttons were not found as a unit; «Eliminar» (Delete, AL7) and «Cancelar» are the likely buttons **(not measured)**.

## Undo titles by flow

All read from the open Edit menu right after the action, in the same lock hold.

| Flow | Undo (es-419) | English | Key |
|---|---|---|---|
| New Folder | Deshacer nueva carpeta | Undo New Folder | NF2 |
| New Folder with Selection (2) | Deshacer nueva carpeta con la selección de 2 elementos | Undo New Folder with Selection of 2 Items | GF5_V2 |
| Rename | Deshacer renombrar | Undo Rename | RN2 |
| Duplicate (1 / 2) | Deshacer duplicado de “nota.txt” / Deshacer duplicado de 2 elementos | Undo Duplicate of “^1” / of ^0 Items | DU2_V1 / DU2_V2 |
| Make Alias | Deshacer (disabled) | Undo | ME13 |
| Compress (1 file) | Deshacer (disabled); the archive is «uno.txt.zip» (read 2026-11-27) | Undo | ME13 |
| Move to Trash | Deshacer transferencia de “fxlab-basurero.txt” | Undo Move of “^1” | MV2_V1 |
| Move by drag | Deshacer transferencia de “^1” (strings only) | Undo Move of “^1” | MV2_V1 / MV2_V2 **(not measured)** |
| Copy by drag | Deshacer copia de “^1” (strings only) | Undo Copy of “^1” | CP2_V1 / CP2_V2 **(not measured)** |
| Paste Item (non-file clipboard) | Deshacer pegado | Undo Paste | ME16 |

Redo uses the matching «Rehacer …» key (NF1, GF4, RN1, DU1, MV1, CP1). A Paste Item with non-file clipboard content created clipping files named «Pegado <fecha> a la(s) <hora>.fileloc», numbered " 2", " 3" …; Undo removed them (they were not read).

## Drag and drop (not measured)

Drags need the pointer, which the measurement did not use, so this section comes from Apple's pages.

| Gesture | Effect | Source |
|---|---|---|
| Drag to a folder on the same disk | Moves the item | [Organize files in folders](https://support.apple.com/guide/mac-help/organize-files-with-folders-mh26885/mac) |
| Drag to another disk | Copies the item | same page |
| ⌘ while dragging to another volume | Moves instead of copying | [Mac keyboard shortcuts](https://support.apple.com/en-us/102650) |
| ⌥ while dragging | Copies the item | same pages |
| ⌥⌘ while dragging | Makes an alias at the drop point; the original stays | same pages |
| Hold a dragged item over a folder | Spring-loading opens the folder | [Pointer Control settings](https://support.apple.com/guide/mac-help/unac899/mac) |

- Spring-loading on this Mac: `defaults read -g com.apple.springing.enabled` = 1, `defaults read -g com.apple.springing.delay` = 0.5 (seconds). The setting lives in System Settings > Accessibility > Pointer Control (Spring-loading, Spring-loading speed).
- The copy cursor shows a green "+" badge and the alias cursor a curved arrow; Escape cancels a drag **(not measured; general macOS behavior, not in the pages above)**.

## What could not be measured

- **Keyboard paths.** Return, Escape, Tab and click-away in the editor need synthetic events. Commit was measured only through a window change.
- **Active-app colors.** Another app was often frontmost, so editor and alert captures show the inactive look (no accent-filled default button).
- **English names.** The system runs es-419; English copy and alias names are inferred from the en templates.
- **Drag and drop, spring-loading and the green + badge.** Need the pointer; taken from Apple's pages and marked.
- **Empty Trash, Put Back and Delete Immediately alerts.** Not opened by rule; strings only.
- **Bulk rename window** («Renombrar…» with several items) was not opened.
