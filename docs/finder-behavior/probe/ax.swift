// ax: Finder Accessibility probe. It posts no mouse or keyboard events.
// Build: swiftc -O ax.swift -o ax. Usage: run it with no arguments.
// Every command holds an exclusive flock on $FX/finder.lock unless FINDER_LOCK_HELD=1.
import AppKit
import ApplicationServices

let FX = ProcessInfo.processInfo.environment["FX"] ?? NSTemporaryDirectory()
var args = Array(CommandLine.arguments.dropFirst())
if ProcessInfo.processInfo.environment["FINDER_LOCK_HELD"] == nil {
  let fd = open(FX + "/finder.lock", O_CREAT | O_RDWR, 0o644); flock(fd, LOCK_EX)
}
func axt(_ t0: Double, _ what: String) {  // env AXT=file: append host-clock seconds before and after the AX call
  guard let f = ProcessInfo.processInfo.environment["AXT"] else { return }
  let l = String(format: "%.6f %.6f %@\n", t0, CACurrentMediaTime(), what)
  if let h = FileHandle(forWritingAtPath: f) { h.seekToEndOfFile(); h.write(l.data(using: .utf8)!); h.closeFile() } else { try? l.write(toFile: f, atomically: false, encoding: .utf8) }
}
func die(_ s: String) -> Never { FileHandle.standardError.write((s + "\n").data(using: .utf8)!); exit(1) }
guard let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first else { die("no Finder") }
let app = AXUIElementCreateApplication(finder.processIdentifier)
AXUIElementSetMessagingTimeout(app, 2.0)

func a(_ e: AXUIElement, _ n: String) -> AnyObject? { var v: AnyObject?; return AXUIElementCopyAttributeValue(e, n as CFString, &v) == .success ? v : nil }
func s(_ e: AXUIElement, _ n: String) -> String? { a(e, n).map { "\($0)" } }
func kids(_ e: AXUIElement) -> [AXUIElement] { (a(e, "AXChildren") as? [AXUIElement]) ?? [] }
func pt(_ e: AXUIElement) -> CGPoint { var p = CGPoint.zero; if let v = a(e, "AXPosition") { AXValueGetValue(v as! AXValue, .cgPoint, &p) }; return p }
func sz(_ e: AXUIElement) -> CGSize { var p = CGSize.zero; if let v = a(e, "AXSize") { AXValueGetValue(v as! AXValue, .cgSize, &p) }; return p }
func names(_ e: AXUIElement) -> [String] { var n: CFArray?; AXUIElementCopyAttributeNames(e, &n); return (n as? [String]) ?? [] }
func actions(_ e: AXUIElement) -> [String] { var n: CFArray?; AXUIElementCopyActionNames(e, &n); return (n as? [String]) ?? [] }
func clip(_ x: String, _ n: Int = 60) -> String { let t = x.replacingOccurrences(of: "\n", with: "⏎"); return t.count > n ? String(t.prefix(n)) + "…" : t }

func windows() -> [AXUIElement] { (a(app, "AXWindows") as? [AXUIElement]) ?? [] }
func win(_ q: String) -> AXUIElement {
  let ws = windows()
  if q.hasPrefix("wid:"), let n = Int(q.dropFirst(4)), let w = ws.first(where: { wid($0) == n }) { return w }
  if let i = Int(q), i < ws.count { return ws[i] }
  if let w = ws.first(where: { (s($0, "AXTitle") ?? "") == q }) { return w }
  if let w = ws.first(where: { (s($0, "AXTitle") ?? "").contains(q) }) { return w }
  die("no window \(q)")
}
func line(_ e: AXUIElement, _ o: CGPoint) -> String {
  var f = [s(e, "AXRole") ?? "?"]
  if let x = s(e, "AXSubrole") { f.append("sub=\(x)") }
  if let x = s(e, "AXIdentifier"), !x.isEmpty { f.append("id=\(x)") }
  for k in ["AXTitle", "AXDescription", "AXValue", "AXHelp", "AXRoleDescription"] { if let x = s(e, k), !x.isEmpty, !(k == "AXRoleDescription") { f.append("\(k.dropFirst(2).lowercased())=\"\(clip(x))\"") } }
  if let x = a(e, "AXEnabled") as? Bool, !x { f.append("disabled") }
  if let x = a(e, "AXSelected") as? Bool, x { f.append("selected") }
  if let x = a(e, "AXFocused") as? Bool, x { f.append("focused") }
  let p = pt(e), z = sz(e)
  f.append(String(format: "@(%.0f,%.0f) %.0fx%.0f", p.x - o.x, p.y - o.y, z.width, z.height))
  let ac = actions(e).filter { $0 != "AXScrollToVisible" }; if !ac.isEmpty { f.append("[" + ac.map { $0.replacingOccurrences(of: "AX", with: "") }.joined(separator: ",") + "]") }
  return f.joined(separator: " ")
}
func dump(_ e: AXUIElement, _ o: CGPoint, _ path: String, _ d: Int, _ max: Int) {
  print(String(repeating: "  ", count: d) + path + " " + line(e, o))
  if d < max { for (i, k) in kids(e).enumerated() { dump(k, o, path.isEmpty ? "\(i)" : "\(path).\(i)", d + 1, max) } }
}
// element: "" = window, "0.2.1" = child path, "@Role" or "@Role=text" = first DFS match (text in title/desc/value/identifier)
func matches(_ e: AXUIElement, _ q: String) -> Bool {
  if q.isEmpty { return true }
  let p = q.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
  if !p[0].isEmpty && s(e, "AXRole") != p[0] && s(e, "AXSubrole") != p[0] { return false }
  if p.count == 1 { return true }
  return ["AXTitle", "AXDescription", "AXValue", "AXIdentifier", "AXFilename"].contains { (s(e, $0) ?? "") == p[1] }
}
func findAll(_ e: AXUIElement, _ q: String, _ path: String, _ out: inout [(String, AXUIElement)], _ d: Int = 0) {
  if d > 0 && matches(e, q) { out.append((path, e)) }
  if d < 40 { for (i, k) in kids(e).enumerated() { findAll(k, q, path.isEmpty ? "\(i)" : "\(path).\(i)", &out, d + 1) } }
}
func el(_ root: AXUIElement, _ p: String) -> AXUIElement {
  if p.isEmpty || p == "." { return root }
  if p.hasPrefix("@") { var o: [(String, AXUIElement)] = []; findAll(root, String(p.dropFirst()), "", &o); guard let f = o.first else { die("no match \(p)") }; return f.1 }
  var e = root
  for c in p.split(separator: ".") { let k = kids(e); guard let i = Int(c), i < k.count else { die("bad path \(p)") }; e = k[i] }
  return e
}
// Visible items only: hidden items have height 0; an Option alternate shares the y of the item before it.
// AXMENU_ALL=1 also prints hidden items and alternates (marked); AXMENU_FRAMES=1 prints y and height.
func dumpMenu(_ m: AXUIElement, _ d: Int) {
  let env = ProcessInfo.processInfo.environment
  let all = env["AXMENU_ALL"] != nil, frames = env["AXMENU_FRAMES"] != nil
  var lastY: CGFloat = -1
  let pad = String(repeating: "  ", count: d)
  for it in kids(m) {
    let t = s(it, "AXTitle") ?? ""
    let y = pt(it).y, h = sz(it).height
    let untitled = t.isEmpty && (a(it, "AXMenuItemCmdChar") == nil) && kids(it).isEmpty
    let fr = frames ? String(format: "  @y=%.0f h=%.0f", y, h) : ""
    if untitled && h > 12 { if all { print(pad + "(untitled view item)" + fr) }; continue }  // placeholder/custom-view items, not drawn as rows
    let hidden = h == 0, alt = !hidden && y == lastY
    if (hidden || alt) && !all { continue }
    if !hidden && !alt { lastY = y }
    if untitled { print(pad + "—————" + (hidden ? "  (hidden)" : "") + fr); continue }
    var f = [t]
    if let c = s(it, "AXMenuItemCmdChar"), !c.isEmpty {
      let m = (a(it, "AXMenuItemCmdModifiers") as? Int) ?? 0
      var k = ""; if m & 4 != 0 { k += "⌃" }; if m & 2 != 0 { k += "⌥" }; if m & 1 != 0 { k += "⇧" }; if m & 8 == 0 { k += "⌘" }
      let vk = (a(it, "AXMenuItemCmdVirtualKey") as? Int) ?? 0
      f.append("  " + k + (c == "\u{7f}" || vk == 51 ? "⌫" : c))
    } else if let g = a(it, "AXMenuItemCmdGlyph") as? Int, g > 0 { f.append("  glyph=\(g) mods=\((a(it, "AXMenuItemCmdModifiers") as? Int) ?? 0)") }
    if let mk = s(it, "AXMenuItemMarkChar"), !mk.isEmpty { f.append("  mark=\(mk)") }
    if let x = a(it, "AXEnabled") as? Bool, !x { f.append("  (disabled)") }
    if hidden { f.append("  (hidden)") }
    if alt { f.append("  (⌥ alternate)") }
    print(pad + f.joined() + fr)
    for sub in kids(it) where s(sub, "AXRole") == "AXMenu" { dumpMenu(sub, d + 1) }
  }
}
func openMenu(_ root: AXUIElement, _ w: AXUIElement? = nil) -> AXUIElement? {
  for k in kids(root) where s(k, "AXRole") == "AXMenu" { return k }
  if let w = w { var o: [(String, AXUIElement)] = []; findAll(w, "AXMenu", "", &o); if let f = o.first(where: { sz($0.1).width > 0 }) { return f.1 } }
  for k in kids(app) where s(k, "AXRole") == "AXMenu" { return k }
  return nil
}
func wid(_ w: AXUIElement) -> Int {
  let p = pt(w), z = sz(w)
  let l = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String: Any]]
  for i in l where (i[kCGWindowOwnerPID as String] as? Int32) == finder.processIdentifier {
    let b = i[kCGWindowBounds as String] as! [String: Double]
    if Int(b["X"]!) == Int(p.x) && Int(b["Y"]!) == Int(p.y) && Int(b["Width"]!) == Int(z.width) && Int(b["Height"]!) == Int(z.height) { return i[kCGWindowNumber as String] as! Int }
  }
  return -1
}
func menubarItem(_ path: String) -> AXUIElement {
  guard let mb = a(app, "AXMenuBar") else { die("no menubar") }
  var e = mb as! AXUIElement
  for name in path.split(separator: ">").map(String.init) {
    var next: AXUIElement? = nil
    for k in kids(e) {
      if s(k, "AXRole") == "AXMenu" { for it in kids(k) where s(it, "AXTitle") == name { next = it } }
      else if s(k, "AXTitle") == name { next = k }
    }
    guard let n = next else { die("no menu item \(name)") }; e = n
  }
  return e
}
func cfval(_ v: String) -> AnyObject {
  if v == "true" { return kCFBooleanTrue }; if v == "false" { return kCFBooleanFalse }
  if v.hasPrefix("range:") { let p = v.dropFirst(6).split(separator: ",").map { Int($0)! }; var r = CFRange(location: p[0], length: p[1]); return AXValueCreate(.cfRange, &r)! }
  if v.hasPrefix("size:") { let p = v.dropFirst(5).split(separator: ",").map { Double($0)! }; var r = CGSize(width: p[0], height: p[1]); return AXValueCreate(.cgSize, &r)! }
  if v.hasPrefix("point:") { let p = v.dropFirst(6).split(separator: ",").map { Double($0)! }; var r = CGPoint(x: p[0], y: p[1]); return AXValueCreate(.cgPoint, &r)! }
  if v.hasPrefix("num:") { return NSNumber(value: Double(v.dropFirst(4))!) }
  return v as NSString
}
func pause(_ t: Double) { RunLoop.current.run(until: Date().addingTimeInterval(t)) }

let usage = """
ax wins | tree W [EL] [depth] | find W QUERY | attrs W EL | get W EL ATTR | set W EL ATTR VAL
   act W EL ACTION | menu W EL (ShowMenu, dump, Cancel) | menubar 'Menu>Item' [W to raise first] | mbdump 'Menu' [W]
   select W name... | focused | mouse | resize W w h | move W x y | raise W | wid W | shot W file
VAL: true|false|num:N|range:loc,len|size:w,h|point:x,y|string.  EL: '' | 0.1.2 | @Role | @Role=text
"""
guard let cmd = args.first else { print(usage); exit(0) }
let r = Array(args.dropFirst())
func arg(_ i: Int) -> String { i < r.count ? r[i] : "" }
switch cmd {
case "wins":
  for (i, w) in windows().enumerated() { let p = pt(w), z = sz(w); print(i, "\"\(s(w, "AXTitle") ?? "")\"", s(w, "AXSubrole") ?? "", String(format: "(%.0f,%.0f) %.0fx%.0f", p.x, p.y, z.width, z.height), "wid=\(wid(w))", (a(w, "AXMain") as? Bool) == true ? "main" : "") }
case "tree": let w = win(arg(0)); let e = el(w, arg(1)); dump(e, pt(w), arg(1).hasPrefix("@") ? "" : arg(1), 0, Int(arg(2)) ?? 30)
case "find": let w = win(arg(0)); var o: [(String, AXUIElement)] = []; findAll(w, arg(1), "", &o); for (p, e) in o { print(p, line(e, pt(w))) }
case "attrs": let w = win(arg(0)); let e = el(w, arg(1)); for n in names(e) { print(n, "=", clip(s(e, n) ?? "nil", 200)) }; print("actions:", actions(e))
case "get": let w = win(arg(0)); print(s(el(w, arg(1)), arg(2)) ?? "nil")
case "set": let w = win(arg(0)); let e = el(w, arg(1)); let v = cfval(arg(3)); let t0 = CACurrentMediaTime(); let err = AXUIElementSetAttributeValue(e, arg(2) as CFString, v); axt(t0, "set \(arg(1)) \(arg(2))"); print(err == .success ? "ok" : "err \(err.rawValue)")
case "act": let w = win(arg(0)); let e = el(w, arg(1)); let t0 = CACurrentMediaTime(); let err = AXUIElementPerformAction(e, arg(2) as CFString); axt(t0, "act \(arg(1)) \(arg(2))"); print(err == .success ? "ok" : "err \(err.rawValue)")
case "menu":
  let w = win(arg(0)); let e = el(w, arg(1)); AXUIElementSetMessagingTimeout(e, 0.5)
  _ = AXUIElementPerformAction(e, "AXScrollToVisible" as CFString); pause(0.2)
  // Finder implements AXShowMenu as a right click at the element's center: it must be visible and unobscured.
  let err = AXUIElementPerformAction(e, (ProcessInfo.processInfo.environment["AXMENU_ACTION"] ?? "AXShowMenu") as CFString); pause(0.4)
  guard let m = openMenu(e, w) else { print("ShowMenu err \(err.rawValue); app kids:", kids(app).map { s($0, "AXRole") ?? "?" }, "focused:", a(app, "AXFocusedUIElement").map { line($0 as! AXUIElement, .zero) } ?? "none"); die("no menu appeared") }
  dumpMenu(m, 0); _ = AXUIElementPerformAction(m, "AXCancel" as CFString)
case "menubar":
  if !arg(1).isEmpty { _ = AXUIElementPerformAction(win(arg(1)), "AXRaise" as CFString); pause(0.2) }
  let e = menubarItem(arg(0)); AXUIElementSetMessagingTimeout(e, 1.0); let err = AXUIElementPerformAction(e, "AXPress" as CFString); print(err == .success ? "ok" : "err \(err.rawValue)")
case "mbdump":
  if !arg(1).isEmpty { _ = AXUIElementPerformAction(win(arg(1)), "AXRaise" as CFString); pause(0.2) }
  let e = menubarItem(arg(0)); for k in kids(e) where s(k, "AXRole") == "AXMenu" { dumpMenu(k, 0) }
case "select":
  let w = win(arg(0)); let want = Set(r.dropFirst())
  var o: [(String, AXUIElement)] = []; findAll(w, "", "", &o)
  // the item container is the element whose AXSelectedChildren is settable and whose children carry the names
  var done = false
  for (_, c) in o where names(c).contains("AXSelectedChildren") || names(c).contains("AXSelectedRows") {
    let attr = names(c).contains("AXSelectedRows") ? "AXSelectedRows" : "AXSelectedChildren"
    let pool = attr == "AXSelectedRows" ? ((a(c, "AXRows") as? [AXUIElement]) ?? []) : kids(c)
    func label(_ x: AXUIElement) -> [String] { var l = ["AXTitle", "AXDescription", "AXValue", "AXFilename", "AXIdentifier"].compactMap { s(x, $0) }; for k in kids(x) where s(k, "AXRole") != "AXList" && s(k, "AXRole") != "AXGroup" { l += ["AXTitle", "AXDescription", "AXValue"].compactMap { s(k, $0) }; for kk in kids(k) where s(kk, "AXRole") == "AXStaticText" || s(kk, "AXRole") == "AXTextField" { l += ["AXValue"].compactMap { s(kk, $0) } } }; return l }
    let pick = pool.filter { !Set(label($0)).isDisjoint(with: want) }
    if pick.isEmpty && !want.isEmpty { continue }
    let err = AXUIElementSetAttributeValue(c, attr as CFString, pick as CFArray)
    print(err == .success ? "selected \(pick.count) via \(attr) on \(s(c, "AXRole") ?? "")" : "err \(err.rawValue)"); done = true; break
  }
  if !done { die("no container with matching items") }
case "isel":  // isel W name...: sets IconView AXSelectedChildren to the item groups whose AXIdentifier is one of the names (sections included)
  let w = win(arg(0)); let want = Set(r.dropFirst())
  var o: [(String, AXUIElement)] = []; findAll(w, "AXList=IconView", "", &o)
  guard let iv = o.first?.1 else { die("no IconView") }
  var g: [(String, AXUIElement)] = []; findAll(iv, "AXGroup", "", &g)
  let pick = g.map { $0.1 }.filter { want.contains(s($0, "AXIdentifier") ?? "") }
  let err = AXUIElementSetAttributeValue(iv, "AXSelectedChildren" as CFString, pick as CFArray)
  print(err == .success ? "selected \(pick.count)" : "err \(err.rawValue)")
case "focused": if let f = a(app, "AXFocusedUIElement") { let e = f as! AXUIElement; print(line(e, .zero)); for n in names(e) { print(" ", n, "=", clip(s(e, n) ?? "nil", 200)) }; print(" actions:", actions(e)) } else { print("none") }
case "resize": let w = win(arg(0)); print(AXUIElementSetAttributeValue(w, "AXSize" as CFString, cfval("size:\(arg(1)),\(arg(2))")).rawValue)
case "move": let w = win(arg(0)); print(AXUIElementSetAttributeValue(w, "AXPosition" as CFString, cfval("point:\(arg(1)),\(arg(2))")).rawValue)
case "raise": print(AXUIElementPerformAction(win(arg(0)), "AXRaise" as CFString).rawValue)
case "wid": print(wid(win(arg(0))))
case "mouse": let m = NSEvent.mouseLocation; print(String(format: "%.1f %.1f", m.x, m.y))
case "shot":
  let id = wid(win(arg(0))); let p = Process(); p.launchPath = "/usr/sbin/screencapture"; p.arguments = ["-x", "-o", "-l", "\(id)", arg(1)]; try! p.run(); p.waitUntilExit(); print("wid=\(id) -> \(arg(1))")
default: print(usage)
}
