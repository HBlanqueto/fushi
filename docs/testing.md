# Comparing Fushi with Finder

## Goal and scope

This document runs the test bench: one command opens Finder and Fushi on the
same scratch folder at the same window size, captures both windows, and diffs both
menu bars. It starts with a built checkout and ends with images and text diffs
in a scratch folder. It does not judge the result; a person or an agent reads
the images.

## Reader

An engineer or agent who changes Fushi's window or menus and wants to see what
still differs from Finder. macOS only: the bench drives Finder.

## Inputs and outputs

- **Inputs:** a window width and height (default
  907 × 859, the size of `docs/reference/finder-window-dark.png`), and
  `docs/finder-menus.md`.
- **Outputs**, in `$BENCH_OUT` (default `$TMPDIR/fushi-bench`):

| File | What it holds |
|---|---|
| `finder.png`, `fushi.png` | Each window, captured with `screencapture -l` (no shadow) |
| `side-by-side.png` | Finder on the left, Fushi on the right |
| `view1-…` to `view4-…` | The same four files in each view, View ▸ as Icons, as List, as Columns and as Gallery |
| `narrow-…` | The same four files with both windows 745 pt wide, where toolbar items move into the » menu |
| `diff.png` | Pixels that differ by more than 24 levels in red, the rest dimmed |
| `finder-menus.txt`, `fushi-menus.txt` | Each menu bar read through Accessibility, one line per item: `Menu > Item⇥Shortcut`, `---` for a separator |
| `reference-menus.txt` | `docs/finder-menus.md` in the same format, from its es-419 column when the system language is Spanish, else from its English column |
| `menus-vs-reference.diff`, `menus-vs-finder.diff` | Unified diffs of Fushi's menu bar against the document and against the live Finder |

The command also prints the share of differing pixels and how many menu lines
differ.

## Steps

1. Give the terminal that runs the bench the **Accessibility** and **Screen
   Recording** permissions (System Settings ▸ Privacy & Security). The bench
   reads and resizes windows through Accessibility and posts no mouse or
   keyboard events.
2. Run it from the repository root:

   ```sh
   scripts/bench.sh 907 859
   ```

   It compiles `scripts/bench.swift` into the output folder once, builds
   Fushi, bundles it there as `Fushi.app` (with the `Info.plist` of
   `src/platform/macos/run.sh`), makes its own folder `fushi-bench` in the
   output folder (five folders and three files), starts that copy on it and
   quits it when it ends.
3. It opens that folder in a Finder window of its own (`open -a Finder`),
   which it closes when it ends, then sets both windows to
   the same size through `AXSize`: Finder at (40, 60), Fushi to its right.
   Both apps title the window with the folder's name, so the helper works on
   the window of that title (`BENCH_TITLE`) only and fails rather than touch
   another of Finder's windows.
4. It raises each window (frontmost app, key window) before capturing it, so
   both show the active look, and converts each capture from the display's
   profile to sRGB, so pixel values compare with the kit's tokens. It writes
   `side-by-side.png` and `diff.png`, dumps both menu bars and the document,
   and writes the two diffs.
5. It switches both windows through the four views (the first four items of
   the View menu, pressed through Accessibility), captures each, and goes
   back to icon view. Column and gallery views select the first folder and the
   window follows it, so the bench then goes back up with Go ▸ Enclosing
   Folder. Then it narrows both windows to 745 pt and captures them again.
6. Read `side-by-side.png` first, then `diff.png` for small offsets. Finder's
   sidebar items and default view settings are the user's, so a
   difference there may be a setting, not a bug.

## The helper on its own

`scripts/bench.swift` also works alone (`swiftc -O scripts/bench.swift -o
bench`):

| Command | Does |
|---|---|
| `bench window PID` | Prints `id x y width height` of the pid's frontmost window |
| `bench frame PID X Y W H` | Moves and resizes the pid's main window |
| `bench view PID [N]` | Prints the checked view (0–3), or picks view N from the View menu |
| `bench title PID`, `bench up PID`, `bench close PID` | Prints the front window's title; presses Go ▸ Enclosing Folder; closes the pinned window |
| `bench raise PID` | Makes the pid's app frontmost and raises its main window |
| `bench tree PID` | Prints the main window's Accessibility tree with frames relative to the window |
| `bench menus PID` | Prints the menu bar as in `fushi-menus.txt` |
| `bench docmenus FILE es\|en` | Prints `docs/finder-menus.md` as in `reference-menus.txt` |
| `bench compose LEFT RIGHT SIDE DIFF` | Writes the side-by-side and diff images of two PNGs |
| `bench clip MOV Y X0 X1 THRESHOLD` | Prints, per frame of a recording, the time and the edges and brightest pixel of a span of one row |

## Comparing an animation

1. Put Finder's bench window and Fushi's side by side at the same size and
   raise the one to record (`bench raise PID`).
2. Record the part that moves, for example the toolbar, while one real click or
   key starts the animation: `screencapture -v -V 3 -R X,Y,W,H clip.mov`.
   Record each app in its own clip, with the same click.
3. Read the moving edge frame by frame: `bench clip clip.mov Y X0 X1 THRESHOLD`
   prints each frame's time in ms, the first and last x on row `Y` brighter than
   `THRESHOLD`, and the brightest pixel there. A glass edge reads at a
   threshold just above the bar (about 37 in Dark), a glyph's fade from the
   brightest pixel.
4. Turn each edge into a fraction of its travel and compare the two curves at
   the same times from the first changed frame (±17 ms at 60 fps). Chapter 14
   of BarrierKit records the curve each token was fitted to.

`bench tree` is the quickest check of a layout bug: Fushi's AccessKit tree
gives each control's frame, so a control drawn away from its frame shows at
once.
