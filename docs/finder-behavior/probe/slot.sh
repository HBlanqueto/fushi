#!/bin/sh
# slot.sh WID CMD: runs CMD (one sh -c string) with Finder window WID (CG window id, digits) moved into a clear
# screen area at (1300, 815). Holds $FX/slot.lock for the whole run, so one recording uses the area at a time.
# The window must be at most 1240 x 600. Before CMD it raises the window and checks that no other app's window
# covers it (an occluded window is redrawn at 15-30 Hz instead of 180 Hz); after CMD it moves the window back.
# Needs ax and wl built next to this script. Exit 3 = area covered by another window (retry later), 4 = no window.
FX=${FX:?set FX to the lab scratch directory}
D=$(cd "$(dirname "$0")" && pwd)
case "$1" in ''|*[!0-9]*) echo "slot.sh: WID must be a number" >&2; exit 2;; esac
exec lockf -k "$FX/slot.lock" sh -c '
  ax=$1/ax; wl=$1/wl; wid=$2
  old=$($ax wins | grep "wid=$wid\( \|$\)" | grep -o "([0-9-]*,[0-9-]*)" | tr -d "()")
  [ -n "$old" ] || { echo "slot.sh: no Finder window $wid" >&2; exit 4; }
  $ax move wid:$wid 1300 815 >/dev/null; $ax raise wid:$wid >/dev/null; sleep 0.4
  if ! $wl check $wid >&2; then $ax move wid:$wid ${old%,*} ${old#*,} >/dev/null; exit 3; fi
  sh -c "$3"; rc=$?
  $ax move wid:$wid ${old%,*} ${old#*,} >/dev/null
  exit $rc' sh "$D" "$1" "$2"
