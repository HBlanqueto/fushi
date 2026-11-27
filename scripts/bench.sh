#!/bin/sh
# Opens Finder and Fushi on one folder at one window size, captures and diffs both windows and menu bars (docs/testing.md).
# Usage: scripts/bench.sh [folder] [width] [height]   (macOS; the terminal needs Accessibility and Screen Recording)
set -eu
cd "$(dirname "$0")/.."
folder=$(cd "${1:-$HOME}" && pwd)
width=${2:-907}
height=${3:-859}
out=${BENCH_OUT:-${TMPDIR:-/tmp}/fushi-bench}
# Finder and Fushi title the window with the folder's name; the helper works on that window only.
BENCH_TITLE=$(basename "$folder")
export BENCH_TITLE
mkdir -p "$out"
helper=$out/bench
[ "$helper" -nt scripts/bench.swift ] || swiftc -O scripts/bench.swift -o "$helper"

cargo build --quiet
app=$out/Fushi.app
mkdir -p "$app/Contents/MacOS"
cp target/debug/fushi "$app/Contents/MacOS/Fushi"
sed -n '/^<?xml/,/^<\/dict><\/plist>/p' src/platform/macos/run.sh >"$app/Contents/Info.plist"
codesign --force --sign - "$app" >/dev/null 2>&1
# Fushi hands a second launch to the running instance through a lock in $TMPDIR; a private one makes this its own.
mkdir -p "$out/tmp"
TMPDIR="$out/tmp" "$app/Contents/MacOS/Fushi" "$folder" >"$out/fushi.log" 2>&1 &
fushi=$!
trap 'kill $fushi 2>/dev/null || true' EXIT
open -a Finder "$folder"
finder=$(pgrep -x Finder)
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

# The four views (View ▸ as Icons … as Gallery); Finder's own choice for the folder is put back.
finder_view=$("$helper" view "$finder")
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
# A View menu item acts on the frontmost window, so Finder comes forward before its view is put back.
"$helper" raise "$finder"
sleep 0.5
"$helper" view "$finder" "$finder_view"
# Column and gallery views select the first folder, and Finder's window follows it; it goes back up to the folder.
sleep 0.5
[ "$("$helper" title "$finder")" = "$BENCH_TITLE" ] || "$helper" up "$finder"
"$helper" view "$fushi" 0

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
echo "results in $out"
