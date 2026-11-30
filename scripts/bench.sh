#!/bin/sh
# Opens Finder and Fushi on a scratch folder at one window size, captures and diffs both windows and menu bars (docs/testing.md).
# Usage: scripts/bench.sh [width] [height]   (macOS; the terminal needs Accessibility and Screen Recording)
set -eu
cd "$(dirname "$0")/.."
width=${1:-907}
height=${2:-859}
out=${BENCH_OUT:-${TMPDIR:-/tmp}/fushi-bench}
# The bench's own folder, so it never changes the view or folder of a Finder window the user has open.
folder=$out/fushi-bench
mkdir -p "$folder"
for name in Apps Documents Media Notes Projects; do mkdir -p "$folder/$name"; done
for name in readme.txt notes.md data.csv; do [ -e "$folder/$name" ] || echo "$name" >"$folder/$name"; done
# Finder and Fushi title the window with the folder's name; the helper works on that window only.
BENCH_TITLE=$(basename "$folder")
export BENCH_TITLE
helper=$out/bench
[ "$helper" -nt scripts/bench.swift ] || swiftc -O scripts/bench.swift -o "$helper"

cargo build --quiet
app=$out/Fushi.app
mkdir -p "$app/Contents/MacOS"
cp "${CARGO_TARGET_DIR:-target}/debug/fushi" "$app/Contents/MacOS/Fushi"
sed -n '/^<?xml/,/^<\/dict><\/plist>/p' src/platform/macos/run.sh >"$app/Contents/Info.plist"
codesign --force --sign - "$app" >/dev/null 2>&1
# Fushi hands a second launch to the running instance through a lock in $TMPDIR; a private one makes this its own.
mkdir -p "$out/tmp"
TMPDIR="$out/tmp" "$app/Contents/MacOS/Fushi" "$folder" >"$out/fushi.log" 2>&1 &
fushi=$!
# Its own Finder window, worked on and closed by its number, never by title: no other Finder window is touched
# (fushi-lab/README.md, «Incidents»). Finder's AppleScript id is the window number.
BENCH_WINDOW=$(osascript -e "tell application \"Finder\" to get id of (make new Finder window to (POSIX file \"$folder\" as alias))")
export BENCH_WINDOW
finder=$(pgrep -x Finder)
trap 'kill $fushi 2>/dev/null || true; osascript -e "tell application \"Finder\" to close Finder window id $BENCH_WINDOW" >/dev/null 2>&1 || true' EXIT
sleep 2

"$helper" frame "$finder" 40 60 "$width" "$height"
"$helper" frame "$fushi" $((64 + width)) 60 "$width" "$height"
sleep 1
# Captures carry the display's wide-gamut profile; converted to sRGB, their values compare with the kit's tokens.
capture() {
    prefix=$1
    label=${prefix%-}
    for side in finder fushi; do
        eval pid=\$$side
        "$helper" raise "$pid"
        sleep 1
        set -- $("$helper" window "$pid")
        screencapture -x -o -l "$1" "$out/$prefix$side.png"
        sips -m "/System/Library/ColorSync/Profiles/sRGB Profile.icc" "$out/$prefix$side.png" >/dev/null
    done
    "$helper" compose "$out/${prefix}finder.png" "$out/${prefix}fushi.png" "$out/${prefix}side-by-side.png" "$out/${prefix}diff.png" | sed "s/^/${label:-window}: /"
}
capture ""
for side in finder fushi; do
    eval pid=\$$side
    "$helper" menus "$pid" >"$out/$side-menus.txt"
done

# Navigation through the Go menu, ending back on the bench folder; a crash here (BK bd7b9450's hook panic did) fails the bench.
"$helper" raise "$fushi"
for step in up back forward back; do
    "$helper" "$step" "$fushi"
    sleep 1
    if ! kill -0 "$fushi" 2>/dev/null; then
        status=0
        wait "$fushi" || status=$?
        echo "navigation: Fushi ended at $step with status $status (log: $out/fushi.log)"
        exit 1
    fi
done
echo "navigation: ok"

# The four views (View ▸ as Icons … as Gallery).
for view in 1 2 3 4; do
    for side in finder fushi; do
        eval pid=\$$side
        "$helper" raise "$pid"
        sleep 0.5
        "$helper" view "$pid" $((view - 1))
    done
    sleep 1
    capture "view$view-"
done
# Column and gallery views select the first folder and the windows follow it; both go back up to the bench folder.
for side in finder fushi; do
    eval pid=\$$side
    "$helper" raise "$pid"
    sleep 0.5
    "$helper" view "$pid" 0
    sleep 0.5
    [ "$("$helper" title "$pid")" = "$BENCH_TITLE" ] || "$helper" up "$pid"
done

# A narrow window, where toolbar items move into the » menu.
"$helper" frame "$finder" 40 60 745 "$height"
"$helper" frame "$fushi" 809 60 745 "$height"
sleep 1
capture "narrow-"
"$helper" frame "$finder" 40 60 "$width" "$height"

language=$(defaults read -g AppleLanguages | sed -n '2s/[^a-z]*\([a-z][a-z]\).*/\1/p')
[ "$language" = es ] || language=en
"$helper" docmenus docs/finder-menus.md "$language" >"$out/reference-menus.txt"
diff -u "$out/reference-menus.txt" "$out/fushi-menus.txt" >"$out/menus-vs-reference.diff" || true
diff -u "$out/finder-menus.txt" "$out/fushi-menus.txt" >"$out/menus-vs-finder.diff" || true
echo "menus: $(grep -c '^[-+][^-+]' "$out/menus-vs-reference.diff" || true) lines differ from docs/finder-menus.md, $(grep -c '^[-+][^-+]' "$out/menus-vs-finder.diff" || true) from the live Finder"

# Fushi quits as Cmd-Q would; any status but 0 is a crash at exit, which also leaves a report in ~/Library/Logs/DiagnosticReports.
"$helper" quit "$fushi"
status=0
wait "$fushi" || status=$?
echo "exit: status $status"
echo "results in $out"
