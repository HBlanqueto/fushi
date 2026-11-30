// The test bench's macOS helper: window lookup, resize, menu dump and image diff (docs/testing.md).
// Build: swiftc -O scripts/bench.swift -o <dir>/bench. Needs the Accessibility permission of the terminal.
import AVFoundation
import AppKit
import ApplicationServices
import CoreGraphics
import Foundation

func fail(_ message: String) -> Never {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    exit(1)
}

func attribute(_ element: AXUIElement, _ name: String) -> AnyObject? {
    var value: AnyObject?
    return AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success ? value : nil
}

func children(_ element: AXUIElement) -> [AXUIElement] {
    attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
}

// `BENCH_TITLE` pins the window with that title and nothing else is touched, as the user may have other Finder windows open; without it, the main window.
let pinnedTitle = ProcessInfo.processInfo.environment["BENCH_TITLE"]
// `BENCH_WINDOW` pins the window of that number in the app that owns it (Finder's AppleScript `id` is that number); with
// it no other window of the app, not even one of the same title, is touched (fushi-lab/README.md, «Incidents»).
let pinnedNumber = ProcessInfo.processInfo.environment["BENCH_WINDOW"].flatMap { CGWindowID($0) }

func frame(_ window: AXUIElement) -> CGRect {
    var origin = CGPoint.zero, size = CGSize.zero
    if let value = attribute(window, kAXPositionAttribute) { AXValueGetValue(value as! AXValue, .cgPoint, &origin) }
    if let value = attribute(window, kAXSizeAttribute) { AXValueGetValue(value as! AXValue, .cgSize, &size) }
    return CGRect(origin: origin, size: size)
}

// The bounds of window `number` when `pid` owns it; Accessibility gives no window number, so the window is matched by them.
func bounds(of number: CGWindowID, in pid: pid_t) -> CGRect? {
    let info = (CGWindowListCopyWindowInfo([.optionIncludingWindow], number) as? [[String: Any]])?.first
    guard (info?[kCGWindowOwnerPID as String] as? pid_t) == pid, let b = info?[kCGWindowBounds as String] as? [String: Double]
    else { return nil }
    return CGRect(x: b["X"]!, y: b["Y"]!, width: b["Width"]!, height: b["Height"]!)
}

func mainWindow(_ pid: pid_t) -> AXUIElement {
    let app = AXUIElementCreateApplication(pid)
    let windows = attribute(app, kAXWindowsAttribute) as? [AXUIElement] ?? []
    if let number = pinnedNumber, let bounds = bounds(of: number, in: pid) {
        // The window keeps its number when it opens another folder; a title only breaks a tie between equal frames.
        let framed = windows.filter { frame($0) == bounds }
        let titled = framed.first { attribute($0, kAXTitleAttribute) as? String == pinnedTitle }
        guard let pinned = titled ?? framed.first else { fail("pid \(pid) shows window \(number) as no Accessibility window") }
        return pinned
    }
    if let title = pinnedTitle {
        // Finder's View Options panel takes the folder's title too; only a standard window is the browser.
        guard let pinned = windows.first(where: {
            attribute($0, kAXTitleAttribute) as? String == title
                && attribute($0, kAXSubroleAttribute) as? String == kAXStandardWindowSubrole
        })
        else { fail("pid \(pid) has no window titled \(title)") }
        return pinned
    }
    guard let window = windows.first(where: { attribute($0, kAXMainAttribute) as? Bool == true }) ?? windows.first
    else { fail("pid \(pid) has no window") }
    return window
}

// Prints `id x y width height` of the pid's frontmost normal window, in screen points with a top-left origin.
func window(_ pid: pid_t) {
    let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
    // CoreGraphics names windows only for apps with Screen Recording, so the pinned window is matched by its frame.
    let pinnedFrame = pinnedTitle == nil && pinnedNumber == nil ? nil : frame(mainWindow(pid))
    let titled = { (info: [String: Any]) -> Bool in
        guard let frame = pinnedFrame, let bounds = info[kCGWindowBounds as String] as? [String: Double] else { return true }
        return CGRect(x: bounds["X"]!, y: bounds["Y"]!, width: bounds["Width"]!, height: bounds["Height"]!) == frame
    }
    guard let info = list.first(where: { ($0[kCGWindowOwnerPID as String] as? pid_t) == pid && ($0[kCGWindowLayer as String] as? Int) == 0 && titled($0) }),
          let id = info[kCGWindowNumber as String] as? Int,
          let bounds = info[kCGWindowBounds as String] as? [String: Double]
    else { fail("pid \(pid) shows no window") }
    print(id, Int(bounds["X"]!), Int(bounds["Y"]!), Int(bounds["Width"]!), Int(bounds["Height"]!))
}

// Makes the pid's app frontmost and its main window key, so a capture shows the active look.
func activate(_ pid: pid_t) {
    AXUIElementSetAttributeValue(AXUIElementCreateApplication(pid), kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    let window = mainWindow(pid)
    AXUIElementSetAttributeValue(window, kAXMainAttribute as CFString, kCFBooleanTrue)
    AXUIElementPerformAction(window, kAXRaiseAction as CFString)
}

// The View menu's first four items are the four views in Finder and in Fushi: `view PID` prints the checked one, `view PID N` picks one.
func view(_ pid: pid_t, _ index: Int?) {
    guard let bar = attribute(AXUIElementCreateApplication(pid), kAXMenuBarAttribute) else { fail("pid \(pid) has no menu bar") }
    let tops = children(bar as! AXUIElement)
    guard tops.count > 4, let menu = children(tops[4]).first else { fail("pid \(pid) has no View menu") }
    let items = Array(children(menu).prefix(4))
    if let index {
        AXUIElementPerformAction(items[index], kAXPressAction as CFString)
    } else {
        print(items.firstIndex { !(attribute($0, "AXMenuItemMarkChar") as? String ?? "").isEmpty } ?? 0)
    }
}

// The front window's title, and Go ▸ Enclosing Folder (the Go menu's third item in Finder and Fushi).
func title(_ pid: pid_t) {
    print(attribute(mainWindow(pid), kAXTitleAttribute) as? String ?? "")
}

// Asks that one process to quit as Cmd-Q would (applicationShouldTerminate, then exit), never another instance of its app.
func quit(_ pid: pid_t) {
    guard let app = NSRunningApplication(processIdentifier: pid), app.terminate() else { fail("pid \(pid) did not take the quit request") }
}

// Presses item `index` of the Go menu: 0 Back, 1 Forward, 2 Enclosing Folder.
func go(_ pid: pid_t, _ index: Int) {
    guard let bar = attribute(AXUIElementCreateApplication(pid), kAXMenuBarAttribute) else { fail("pid \(pid) has no menu bar") }
    let tops = children(bar as! AXUIElement)
    guard tops.count > 5, let menu = children(tops[5]).first, children(menu).count > index else { fail("pid \(pid) has no Go menu") }
    AXUIElementPerformAction(children(menu)[index], kAXPressAction as CFString)
}

func frame(_ pid: pid_t, _ x: Double, _ y: Double, _ width: Double, _ height: Double) {
    let window = mainWindow(pid)
    var origin = CGPoint(x: x, y: y)
    var size = CGSize(width: width, height: height)
    AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, AXValueCreate(.cgPoint, &origin)!)
    AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, AXValueCreate(.cgSize, &size)!)
}

// Prints the main window's AX tree: role, identifier, title or description, and the frame relative to the window.
func tree(_ pid: pid_t) {
    let window = mainWindow(pid)
    func point(_ element: AXUIElement, _ name: String) -> CGPoint {
        var point = CGPoint.zero
        if let value = attribute(element, name) { AXValueGetValue(value as! AXValue, .cgPoint, &point) }
        return point
    }
    func size(_ element: AXUIElement) -> CGSize {
        var size = CGSize.zero
        if let value = attribute(element, kAXSizeAttribute) { AXValueGetValue(value as! AXValue, .cgSize, &size) }
        return size
    }
    let origin = point(window, kAXPositionAttribute)
    func walk(_ element: AXUIElement, _ depth: Int) {
        let role = attribute(element, kAXRoleAttribute) as? String ?? "?"
        let id = attribute(element, kAXIdentifierAttribute) as? String ?? ""
        let name = [kAXTitleAttribute, kAXDescriptionAttribute, kAXValueAttribute]
            .compactMap { attribute(element, $0) as? String }.first { !$0.isEmpty } ?? ""
        let at = point(element, kAXPositionAttribute), extent = size(element)
        print(String(repeating: "  ", count: depth) + "\(role) \(id) \"\(name)\" (\(Int(at.x - origin.x)),\(Int(at.y - origin.y))) \(Int(extent.width))×\(Int(extent.height))")
        children(element).forEach { walk($0, depth + 1) }
    }
    walk(window, 0)
}

let glyphs: [Int: String] = [23: "⌫", 10: "⌦", 104: "↑", 106: "↓", 100: "←", 101: "→", 2: "⇥", 4: "⌤", 11: "↩", 27: "⎋"]

func shortcut(_ item: AXUIElement) -> String {
    let char = attribute(item, "AXMenuItemCmdChar") as? String ?? ""
    let virtualKeys: [Int: String] = [126: "↑", 125: "↓", 123: "←", 124: "→", 51: "⌫", 117: "⌦", 36: "↩", 48: "⇥", 53: "⎋"]
    let glyph = (attribute(item, "AXMenuItemCmdGlyph") as? Int).flatMap { glyphs[$0] }
        ?? (attribute(item, "AXMenuItemCmdVirtualKey") as? Int).flatMap { virtualKeys[$0] } ?? ""
    let printable = char.unicodeScalars.allSatisfy { $0.value >= 0x20 && $0.value != 0x7f && !(0xF700...0xF8FF).contains($0.value) }
    let key = char.isEmpty || !printable ? glyph : char.uppercased()
    if key.isEmpty { return "" }
    let mods = attribute(item, "AXMenuItemCmdModifiers") as? Int ?? 0
    var text = ""
    if mods & 4 != 0 { text += "⌃" }
    if mods & 16 != 0 { text += "🌐" }
    if mods & 2 != 0 { text += "⌥" }
    if mods & 1 != 0 { text += "⇧" }
    if mods & 8 == 0 { text += "⌘" }
    return text + key
}

// One line per item, `Menu > Item\tShortcut`; a separator is `---`. Submenus nest with ` > `; the app menu is `App`, so Finder's and Fushi's compare.
func dumpMenu(_ menu: AXUIElement, _ path: String, depth: Int) {
    for item in children(menu) {
        let title = attribute(item, kAXTitleAttribute) as? String ?? ""
        if title.isEmpty {
            if attribute(item, kAXEnabledAttribute) as? Bool == false, children(item).isEmpty { print("\(path) > ---") }
            continue
        }
        print("\(path) > \(title)\t\(shortcut(item))")
        if depth < 2, let submenu = children(item).first { dumpMenu(submenu, "\(path) > \(title)", depth: depth + 1) }
    }
}

func menus(_ pid: pid_t) {
    let app = AXUIElementCreateApplication(pid)
    guard let bar = attribute(app, kAXMenuBarAttribute) else { fail("pid \(pid) has no menu bar") }
    for (index, top) in children(bar as! AXUIElement).dropFirst().enumerated() {
        let title = index == 0 ? "App" : attribute(top, kAXTitleAttribute) as? String ?? ""
        print(title)
        if let menu = children(top).first { dumpMenu(menu, title, depth: 0) }
    }
}

// Prints docs/finder-menus.md in the format of `menus`, from its es-419 column (`es`) or its English one.
func docMenus(_ path: String, _ language: String) {
    guard let text = try? String(contentsOfFile: path, encoding: .utf8) else { fail("cannot read \(path)") }
    let column = language == "es" ? 3 : 2
    var top = "", parent = ""
    for line in text.components(separatedBy: "\n") {
        if let heading = line.wholeMatch(of: #/## [1-9][0-9]*\. (.+) \((.+)\)/#) {
            top = heading.1 == "Finder" ? "App" : String(language == "es" ? heading.2 : heading.1)
            parent = top
            print(top)
        } else if let submenu = line.wholeMatch(of: #/> \*\*Submenu of #\d+ “(.+)” \((.+)\)\*\*/#) {
            parent = "\(top) > \(language == "es" ? submenu.2 : submenu.1)"
        } else if line.hasPrefix("## ") {
            top = ""
        } else if !top.isEmpty {
            let quoted = line.hasPrefix("> |")
            let cells = (quoted ? String(line.dropFirst(2)) : line).split(separator: "|", omittingEmptySubsequences: false)
                .map { $0.trimmingCharacters(in: .whitespaces) }
            guard cells.count > 6, Int(cells[1]) != nil else { continue }
            let path = quoted ? parent : top
            let kind = cells[5]
            if kind == "separator" { print("\(path) > ---") } else if kind != "view" { print("\(path) > \(cells[column])\t\(cells[4])") }
        }
    }
}

func image(_ path: String) -> CGImage {
    guard let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: path) as CFURL, nil),
          let image = CGImageSourceCreateImageAtIndex(source, 0, nil)
    else { fail("cannot read \(path)") }
    return image
}

func context(_ width: Int, _ height: Int) -> CGContext {
    CGContext(data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
              space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
}

func save(_ context: CGContext, _ path: String) {
    let destination = CGImageDestinationCreateWithURL(URL(fileURLWithPath: path) as CFURL, "public.png" as CFString, 1, nil)!
    CGImageDestinationAddImage(destination, context.makeImage()!, nil)
    CGImageDestinationFinalize(destination)
}

// Writes `left | right` side by side and a diff where equal pixels are dim and differing ones red; prints the share that differs.
func compose(_ leftPath: String, _ rightPath: String, _ sidePath: String, _ diffPath: String) {
    let (left, right) = (image(leftPath), image(rightPath))
    let gap = 16
    let height = max(left.height, right.height)
    let side = context(left.width + gap + right.width, height)
    side.draw(left, in: CGRect(x: 0, y: height - left.height, width: left.width, height: left.height))
    side.draw(right, in: CGRect(x: left.width + gap, y: height - right.height, width: right.width, height: right.height))
    save(side, sidePath)

    let (width, tall) = (min(left.width, right.width), min(left.height, right.height))
    let a = context(width, tall), b = context(width, tall)
    a.draw(left, in: CGRect(x: 0, y: tall - left.height, width: left.width, height: left.height))
    b.draw(right, in: CGRect(x: 0, y: tall - right.height, width: right.width, height: right.height))
    let pa = a.data!.bindMemory(to: UInt8.self, capacity: width * tall * 4)
    let pb = b.data!.bindMemory(to: UInt8.self, capacity: width * tall * 4)
    let diff = context(width, tall)
    let pd = diff.data!.bindMemory(to: UInt8.self, capacity: width * tall * 4)
    var differing = 0
    for i in stride(from: 0, to: width * tall * 4, by: 4) {
        let delta = (0..<3).map { abs(Int(pa[i + $0]) - Int(pb[i + $0])) }.max()!
        let gray = UInt8((Int(pa[i]) + Int(pa[i + 1]) + Int(pa[i + 2])) / 12)
        if delta > 24 {
            differing += 1
            (pd[i], pd[i + 1], pd[i + 2]) = (255, 40, 40)
        } else {
            (pd[i], pd[i + 1], pd[i + 2]) = (gray, gray, gray)
        }
        pd[i + 3] = 255
    }
    save(diff, diffPath)
    print(String(format: "%.1f%% of pixels differ", 100.0 * Double(differing) / Double(width * tall)))
}

// For each frame of a screen recording: its time in ms, then the first and last x in [x0, x1) on row y brighter
// than `threshold`, and the brightest pixel in that span; a glass capsule's edges and a glyph's fade read off it.
func clip(_ path: String, _ y: Int, _ x0: Int, _ x1: Int, _ threshold: Int) {
    let asset = AVURLAsset(url: URL(fileURLWithPath: path))
    guard let track = asset.tracks(withMediaType: .video).first, let reader = try? AVAssetReader(asset: asset) else { fail("cannot read \(path)") }
    let output = AVAssetReaderTrackOutput(track: track, outputSettings: [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA])
    reader.add(output)
    reader.startReading()
    var start: Double?
    while let sample = output.copyNextSampleBuffer(), let buffer = CMSampleBufferGetImageBuffer(sample) {
        let time = CMSampleBufferGetPresentationTimeStamp(sample).seconds
        start = start ?? time
        CVPixelBufferLockBaseAddress(buffer, .readOnly)
        let base = CVPixelBufferGetBaseAddress(buffer)!.assumingMemoryBound(to: UInt8.self)
        let row = base + y * CVPixelBufferGetBytesPerRow(buffer)
        let width = CVPixelBufferGetWidth(buffer)
        var first = -1, last = -1, brightest = 0
        for x in max(0, x0)..<min(width, x1) {
            let luma = (Int(row[x * 4]) + Int(row[x * 4 + 1]) + Int(row[x * 4 + 2])) / 3
            if luma > threshold { if first < 0 { first = x }; last = x }
            brightest = max(brightest, luma)
        }
        CVPixelBufferUnlockBaseAddress(buffer, .readOnly)
        print(Int((time - start!) * 1000), first, last, brightest)
    }
}

let args = CommandLine.arguments
switch (args.count > 1 ? args[1] : "", args.count) {
case ("window", 3): window(pid_t(args[2])!)
case ("frame", 7): frame(pid_t(args[2])!, Double(args[3])!, Double(args[4])!, Double(args[5])!, Double(args[6])!)
case ("menus", 3): menus(pid_t(args[2])!)
case ("tree", 3): tree(pid_t(args[2])!)
case ("raise", 3): activate(pid_t(args[2])!)
case ("title", 3): title(pid_t(args[2])!)
case ("up", 3): go(pid_t(args[2])!, 2)
case ("back", 3): go(pid_t(args[2])!, 0)
case ("forward", 3): go(pid_t(args[2])!, 1)
case ("quit", 3): quit(pid_t(args[2])!)
case ("view", 3): view(pid_t(args[2])!, nil)
case ("view", 4): view(pid_t(args[2])!, Int(args[3])!)
case ("docmenus", 4): docMenus(args[2], args[3])
case ("compose", 6): compose(args[2], args[3], args[4], args[5])
case ("clip", 7): clip(args[2], Int(args[3])!, Int(args[4])!, Int(args[5])!, Int(args[6])!)
default: fail("usage: bench window PID | frame PID X Y W H | menus PID | tree PID | raise PID | title PID | up PID | back PID | forward PID | quit PID | view PID [N] | docmenus FILE es|en | compose LEFT RIGHT SIDE DIFF | clip MOV Y X0 X1 THRESHOLD")
}
