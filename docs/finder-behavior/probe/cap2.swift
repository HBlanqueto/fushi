// cap2: ScreenCaptureKit RGB frame capture, no synthetic input (derived from barrierkit/scripts/macos-probes/anim/cap.swift, event code removed).
// usage: cap2 OUT TARGET x y w h secs action...
//   TARGET "w:<wid>"  one window alone (desktopIndependentWindow); x y w h in window points
//   TARGET "f:<wid>"  the display, only Finder's windows (so its menus and popovers show); x y w h are window points of <wid>
// actions: "sh:CMD" runs CMD with /bin/sh and waits; "s:MS" sleeps MS milliseconds.
// output: OUT.bin = per frame [Double pts host-clock s] + w*h*3 RGB bytes; OUT.ev = host-clock action log; OUT.hdr = "w h 3"
import AppKit
import ScreenCaptureKit
import CoreMedia

_ = NSApplication.shared
let a = CommandLine.arguments
guard a.count >= 8 else { print("usage: cap2 OUT w:WID|f:WID x y w h secs action..."); exit(2) }
let outPath = a[1], target = a[2]
let wid = CGWindowID(target.dropFirst(2))!
var src = CGRect(x: Double(a[3])!, y: Double(a[4])!, width: Double(a[5])!, height: Double(a[6])!)
let OW = Int(src.width), OH = Int(src.height)
let secs = Double(a[7])!
let actions = Array(a.dropFirst(8))
FileManager.default.createFile(atPath: outPath + ".bin", contents: nil)
let fh = FileHandle(forWritingAtPath: outPath + ".bin")!
var evlog = ""
func hostNow() -> Double { CMTimeGetSeconds(CMClockGetTime(CMClockGetHostTimeClock())) }

final class Out: NSObject, SCStreamOutput {
  var n = 0
  func stream(_ s: SCStream, didOutputSampleBuffer sb: CMSampleBuffer, of t: SCStreamOutputType) {
    guard t == .screen, let atts = CMSampleBufferGetSampleAttachmentsArray(sb, createIfNecessary: false) as? [[SCStreamFrameInfo: Any]],
          let st = atts.first?[.status] as? Int, st == SCFrameStatus.complete.rawValue,
          let pb = CMSampleBufferGetImageBuffer(sb) else { return }
    CVPixelBufferLockBaseAddress(pb, .readOnly); defer { CVPixelBufferUnlockBaseAddress(pb, .readOnly) }
    let w = min(CVPixelBufferGetWidth(pb), OW), h = min(CVPixelBufferGetHeight(pb), OH), bpr = CVPixelBufferGetBytesPerRow(pb)
    let p = CVPixelBufferGetBaseAddress(pb)!.assumingMemoryBound(to: UInt8.self)
    var g = [UInt8](repeating: 0, count: OW * OH * 3)
    for y in 0..<h { for x in 0..<w { let o = y * bpr + x * 4, q = (y * OW + x) * 3; g[q] = p[o + 2]; g[q + 1] = p[o + 1]; g[q + 2] = p[o] } }
    var tt = CMTimeGetSeconds(CMSampleBufferGetPresentationTimeStamp(sb))
    var d = Data(bytes: &tt, count: 8); d.append(contentsOf: g)
    fh.write(d); n += 1
  }
}

func run(_ act: String) async {
  let parts = act.split(separator: ":", maxSplits: 1).map(String.init)
  let arg = parts.count > 1 ? parts[1] : ""
  evlog += String(format: "%.6f %@\n", hostNow(), act)
  switch parts[0] {
  case "sh": let p = Process(); p.launchPath = "/bin/sh"; p.arguments = ["-c", arg]; try? p.run(); p.waitUntilExit()
  case "s": try? await Task.sleep(nanoseconds: UInt64((Double(arg) ?? 0) * 1_000_000))
  default: print("bad action", act)
  }
  evlog += String(format: "%.6f end\n", hostNow())
}

let out = Out()
let sem = DispatchSemaphore(value: 0)
var failed = false
Task {
  do {
    let c = try await SCShareableContent.excludingDesktopWindows(false, onScreenWindowsOnly: false)
    guard let win = c.windows.first(where: { $0.windowID == wid }) else { print("error: no window \(wid)"); failed = true; sem.signal(); return }
    let f: SCContentFilter
    if target.hasPrefix("f:") {
      guard let app = win.owningApplication, let disp = c.displays.first(where: { $0.frame.intersects(win.frame) }) else { print("error: no display"); failed = true; sem.signal(); return }
      f = SCContentFilter(display: disp, including: [app], exceptingWindows: [])
      src = src.offsetBy(dx: win.frame.minX - disp.frame.minX, dy: win.frame.minY - disp.frame.minY)
    } else { f = SCContentFilter(desktopIndependentWindow: win) }
    let cfg = SCStreamConfiguration()
    cfg.pixelFormat = kCVPixelFormatType_32BGRA; cfg.sourceRect = src; cfg.width = OW; cfg.height = OH
    cfg.minimumFrameInterval = CMTime(value: 1, timescale: 240); cfg.queueDepth = 8; cfg.showsCursor = false
    let s = SCStream(filter: f, configuration: cfg, delegate: nil)
    try s.addStreamOutput(out, type: .screen, sampleHandlerQueue: DispatchQueue(label: "q"))
    try await s.startCapture()
    let start = Date()
    try await Task.sleep(nanoseconds: 400_000_000)
    for act in actions { await run(act) }
    let left = secs - Date().timeIntervalSince(start)
    if left > 0 { try await Task.sleep(nanoseconds: UInt64(left * 1e9)) }
    try await s.stopCapture()
  } catch { print("error", error); failed = true }
  sem.signal()
}
sem.wait()
try! evlog.write(toFile: outPath + ".ev", atomically: true, encoding: .utf8)
try! "\(OW) \(OH) 3\n".write(toFile: outPath + ".hdr", atomically: true, encoding: .utf8)
print("frames", out.n)
exit(failed ? 1 : 0)
