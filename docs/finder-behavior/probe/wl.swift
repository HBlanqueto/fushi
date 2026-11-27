// wl: on-screen windows front to back (layer 0..25): layer, owner, id, bounds; no titles (privacy).
// wl check WID: "clear" when no window of another app in front of WID (layer 0) intersects it; else lists the ones that do.
import CoreGraphics
let l = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as! [[String: Any]]
func rect(_ i: [String: Any]) -> CGRect { let b = i[kCGWindowBounds as String] as! [String: Double]; return CGRect(x: b["X"]!, y: b["Y"]!, width: b["Width"]!, height: b["Height"]!) }
let a = CommandLine.arguments
if a.count >= 2, a[1] == "check" { guard a.count == 3, let wid = Int(a[2]) else { print("usage: wl check WID"); exit(2) }
  guard let k = l.firstIndex(where: { ($0[kCGWindowNumber as String] as! Int) == wid }) else { print("window \(wid) not on screen"); exit(1) }
  let r = rect(l[k]); var bad = 0
  let pid = l[k][kCGWindowOwnerPID as String] as! Int  // the target's own app is skipped: slot.sh raises the window above the app's other windows, so what is left in front is its own menus and popovers
  for i in l[..<k] where (i[kCGWindowLayer as String] as! Int) == 0 && rect(i).intersects(r) && (i[kCGWindowOwnerPID as String] as! Int) != pid { print("covered by", i[kCGWindowOwnerName as String] ?? "?", i[kCGWindowNumber as String]!, rect(i)); bad += 1 }
  print(bad == 0 ? "clear" : "covered"); exit(bad == 0 ? 0 : 1)
}
for i in l {
  let layer = i[kCGWindowLayer as String] as! Int; if layer > 25 { continue }
  let r = rect(i); print(layer, i[kCGWindowOwnerName as String] ?? "?", i[kCGWindowNumber as String]!, Int(r.minX), Int(r.minY), Int(r.width), Int(r.height))
}
