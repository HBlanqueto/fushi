#!/bin/sh
# Opens Finder and Fushi on one folder at one window size, captures and diffs both windows and menu bars (docs/testing.md).
# Usage: scripts/bench.sh [folder] [width] [height]   (macOS; the terminal needs Accessibility and Screen Recording)
set -eu
cd "$(dirname "$0")/.."
folder=$(cd "${1:-$HOME}" && pwd)
width=${2:-907}
height=${3:-859}
out=${BENCH_OUT:-${TMPDIR:-/tmp}/fushi-bench}
mkdir -p "$out"
helper=$out/bench
[ "$helper" -nt scripts/bench.swift ] || swiftc -O scripts/bench.swift -o "$helper"

cargo build --quiet
app=$out/Fushi.app
mkdir -p "$app/Contents/MacOS"
cp target/debug/fushi "$app/Contents/MacOS/Fushi"
sed -n '/^<?xml/,/^<\/dict><\/plist>/p' src/platform/macos/run.sh >"$app/Contents/Info.plist"
codesign --force --sign - "$app" >/dev/null 2>&1
"$app/Contents/MacOS/Fushi" "$folder" >"$out/fushi.log" 2>&1 &
fushi=$!
trap 'kill $fushi 2>/dev/null || true' EXIT
open -a Finder "$folder"
finder=$(pgrep -x Finder)
sleep 2

"$helper" frame "$finder" 40 60 "$width" "$height"
"$helper" frame "$fushi" $((64 + width)) 60 "$width" "$height"
sleep 1
for side in finder fushi; do
    eval pid=\$$side
    "$helper" raise "$pid"
    sleep 1
    set -- $("$helper" window "$pid")
    screencapture -x -o -l "$1" "$out/$side.png"
    "$helper" menus "$pid" >"$out/$side-menus.txt"
done
"$helper" compose "$out/finder.png" "$out/fushi.png" "$out/side-by-side.png" "$out/diff.png"

language=$(defaults read -g AppleLanguages | sed -n '2s/[^a-z]*\([a-z][a-z]\).*/\1/p')
[ "$language" = es ] || language=en
"$helper" docmenus docs/finder-menus.md "$language" >"$out/reference-menus.txt"
diff -u "$out/reference-menus.txt" "$out/fushi-menus.txt" >"$out/menus-vs-reference.diff" || true
diff -u "$out/finder-menus.txt" "$out/fushi-menus.txt" >"$out/menus-vs-finder.diff" || true
echo "menus: $(grep -c '^[-+][^-+]' "$out/menus-vs-reference.diff" || true) lines differ from docs/finder-menus.md, $(grep -c '^[-+][^-+]' "$out/menus-vs-finder.diff" || true) from the live Finder"
echo "results in $out"
