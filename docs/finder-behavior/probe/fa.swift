// fa: frame analyzer for cap2 captures (OUT.bin/.hdr/.ev, optional OUT.axt from ax with AXT=OUT.axt).
// Times are ms from the first AX call in OUT.axt when present, else from the first action in OUT.ev.
// fa info OUT                         action and AX-call times, frame count, frames that differ from the previous one
// fa diff OUT [x y w h] [T]           per frame: n0 (px differing from frame 0), nL (from the last), p (mean progress first->last)
// fa png OUT k FILE [x y w h] [zoom]  one frame (k<0 counts from the end) as PNG
// fa strip OUT FILE x y w h zoom k... frames k... stacked top to bottom, 2 px gray gap
// fa row OUT y x0 x1                  per frame that changed: luma along row y (x0..x1)
// fa col OUT x y0 y1                  per frame that changed: luma along column x
// fa stat OUT x y w h                 per frame: mean R G B, min and max luma in the box
// fa bbox OUT x y w h ref T           per frame: box of pixels differing from frame ref by > T (max channel)
import Foundation
import ImageIO
import UniformTypeIdentifiers

let A = CommandLine.arguments
func die(_ s: String) -> Never { FileHandle.standardError.write((s + "\n").data(using: .utf8)!); exit(1) }
guard A.count >= 3 else { die("see header") }
let cmd = A[1], out = A[2]
let hdr = (try? String(contentsOfFile: out + ".hdr", encoding: .utf8))?.split(whereSeparator: { $0 == " " || $0 == "\n" }).compactMap { Int($0) } ?? []
guard hdr.count >= 2 else { die("no header") }
let W = hdr[0], H = hdr[1], C = hdr.count > 2 ? hdr[2] : 1
let FS = W * H * C
let raw = try! Data(contentsOf: URL(fileURLWithPath: out + ".bin"), options: .alwaysMapped)
let N = raw.count / (8 + FS)
let evs = ((try? String(contentsOfFile: out + ".ev", encoding: .utf8)) ?? "").split(separator: "\n").map { $0.split(separator: " ", maxSplits: 1).map(String.init) }
let axts = ((try? String(contentsOfFile: out + ".axt", encoding: .utf8)) ?? "").split(separator: "\n").map { $0.split(separator: " ", maxSplits: 2).map(String.init) }
let T0: Double = axts.first.flatMap { Double($0[0]) } ?? evs.first.flatMap { Double($0[0]) } ?? 0
var pts = [Double](repeating: 0, count: N)
raw.withUnsafeBytes { (b: UnsafeRawBufferPointer) in for i in 0..<N { pts[i] = b.loadUnaligned(fromByteOffset: i * (8 + FS), as: Double.self) } }
func ms(_ t: Double) -> Double { (t - T0) * 1000 }
func frame(_ k: Int) -> Int { let k = k < 0 ? N + k : k; return k * (8 + FS) + 8 }
func I(_ i: Int) -> Int { Int(A[i])! }
func luma(_ b: UnsafeRawBufferPointer, _ o: Int) -> Int {
  if C == 1 { return Int(b[o]) }
  return (Int(b[o]) * 77 + Int(b[o + 1]) * 150 + Int(b[o + 2]) * 29) >> 8
}
func px(_ x: Int, _ y: Int) -> Int { (y * W + x) * C }
func delta(_ b: UnsafeRawBufferPointer, _ f: Int, _ g: Int, _ o: Int) -> Int {
  var m = 0; for c in 0..<C { m = max(m, abs(Int(b[f + o + c]) - Int(b[g + o + c]))) }; return m
}
func box() -> (Int, Int, Int, Int) { A.count >= 7 ? (I(3), I(4), I(5), I(6)) : (0, 0, W, H) }

func writePNG(_ file: String, _ w: Int, _ h: Int, _ rgb: [UInt8]) {
  let cs = CGColorSpace(name: CGColorSpace.sRGB)!
  let prov = CGDataProvider(data: Data(rgb) as CFData)!
  let img = CGImage(width: w, height: h, bitsPerComponent: 8, bitsPerPixel: 24, bytesPerRow: w * 3, space: cs, bitmapInfo: CGBitmapInfo(rawValue: 0), provider: prov, decode: nil, shouldInterpolate: false, intent: .defaultIntent)!
  let d = CGImageDestinationCreateWithURL(URL(fileURLWithPath: file) as CFURL, UTType.png.identifier as CFString, 1, nil)!
  CGImageDestinationAddImage(d, img, nil); CGImageDestinationFinalize(d)
}
func crop(_ b: UnsafeRawBufferPointer, _ k: Int, _ x0: Int, _ y0: Int, _ w: Int, _ h: Int, _ z: Int) -> [UInt8] {
  let f = frame(k); var o = [UInt8](repeating: 0, count: w * z * h * z * 3)
  for y in 0..<(h * z) { for x in 0..<(w * z) {
    let s = f + px(x0 + x / z, y0 + y / z), d = (y * w * z + x) * 3
    for c in 0..<3 { o[d + c] = b[s + (C == 1 ? 0 : c)] }
  } }
  return o
}

raw.withUnsafeBytes { (b: UnsafeRawBufferPointer) in
  switch cmd {
  case "info":
    print("\(N) frames \(W)x\(H)x\(C); t0 = \(axts.isEmpty ? "first action" : "first AX call")")
    for e in evs where e.count == 2 { print(String(format: "  ev %8.1f %@", ms(Double(e[0])!), String(e[1].prefix(90)))) }
    for e in axts where e.count == 3 { print(String(format: "  ax %8.1f..%.1f %@", ms(Double(e[0])!), ms(Double(e[1])!), e[2])) }
    var line = ""
    for i in 0..<N {
      var n = 0
      if i > 0 { let f = frame(i), g = frame(i - 1); for k in stride(from: 0, to: W * H * C, by: C) where delta(b, f, g, k) > 8 { n += 1 } }
      line += String(format: "%d@%.1f:%d ", i, ms(pts[i]), n)
    }
    print(line)
  case "diff":
    let (x0, y0, w, h) = box(); let T = A.count >= 8 ? I(7) : 16
    let f0 = frame(0), fL = frame(N - 1)
    var mask: [Int] = []
    for y in y0..<(y0 + h) { for x in x0..<(x0 + w) { let o = px(x, y); if delta(b, f0, fL, o) > T { mask.append(o) } } }
    print("\(N) frames, box \(x0),\(y0),\(w),\(h), \(mask.count) px differ first->last")
    var last = (-1, -1), folded = 0, prev = pts.first ?? 0
    for i in 0..<N {
      let f = frame(i); var n0 = 0, nL = 0, p = 0.0
      for y in y0..<(y0 + h) { for x in x0..<(x0 + w) { let o = px(x, y); if delta(b, f, f0, o) > T { n0 += 1 }; if delta(b, f, fL, o) > T { nL += 1 } } }
      for o in mask { let a0 = luma(b, f0 + o), aL = luma(b, fL + o), a = luma(b, f + o); if aL != a0 { p += max(0, min(1, Double(a - a0) / Double(aL - a0))) } }
      p = mask.isEmpty ? 0 : p / Double(mask.count)
      if (n0, nL) == last && i != N - 1 { folded += 1; prev = pts[i]; continue }
      if folded > 0 { print("      ... \(folded) identical"); folded = 0 }
      print(String(format: "%4d t=%8.1f dt=%5.1f n0=%7d nL=%7d p=%.3f", i, ms(pts[i]), (pts[i] - prev) * 1000, n0, nL, p))
      last = (n0, nL); prev = pts[i]
    }
  case "png":
    let k = I(3), file = A[4]
    let (x0, y0, w, h) = A.count >= 9 ? (I(5), I(6), I(7), I(8)) : (0, 0, W, H); let z = A.count >= 10 ? I(9) : 1
    writePNG(file, w * z, h * z, crop(b, k, x0, y0, w, h, z))
  case "strip":
    let file = A[3], x0 = I(4), y0 = I(5), w = I(6), h = I(7), z = I(8); let ks = A.dropFirst(9).map { Int($0)! }
    var o: [UInt8] = []
    for (j, k) in ks.enumerated() { if j > 0 { o += [UInt8](repeating: 96, count: w * z * 2 * 3) }; o += crop(b, k, x0, y0, w, h, z) }
    writePNG(file, w * z, ks.count * h * z + (ks.count - 1) * 2, o)
  case "row", "col":
    let c0 = I(3), a0 = I(4), a1 = I(5); var prevS = ""
    for i in 0..<N {
      let f = frame(i)
      let v = (a0...a1).map { cmd == "row" ? luma(b, f + px($0, c0)) : luma(b, f + px(c0, $0)) }
      let s = v.map(String.init).joined(separator: " ")
      if s != prevS || i == N - 1 { print(String(format: "%d %.1f ", i, ms(pts[i])) + s); prevS = s }
    }
  case "stat":
    let (x0, y0, w, h) = box(); var prevS = ""
    for i in 0..<N {
      let f = frame(i); var r = 0, g = 0, bb = 0, lo = 255, hi = 0
      for y in y0..<(y0 + h) { for x in x0..<(x0 + w) { let o = f + px(x, y); let l = luma(b, o); lo = min(lo, l); hi = max(hi, l)
        if C == 3 { r += Int(b[o]); g += Int(b[o + 1]); bb += Int(b[o + 2]) } else { r += l; g += l; bb += l } } }
      let n = Double(w * h)
      let s = String(format: "rgb=(%.1f,%.1f,%.1f) luma %d..%d", Double(r) / n, Double(g) / n, Double(bb) / n, lo, hi)
      if s != prevS || i == N - 1 { print(String(format: "%4d t=%8.1f ", i, ms(pts[i])) + s); prevS = s }
    }
  case "bbox":
    let (x0, y0, w, h) = box(); let ref = frame(I(7)), T = I(8); var prevS = ""
    for i in 0..<N {
      let f = frame(i); var mx = Int.max, my = Int.max, Mx = -1, My = -1, n = 0
      for y in y0..<(y0 + h) { for x in x0..<(x0 + w) where delta(b, f, ref, px(x, y)) > T { n += 1; mx = min(mx, x); Mx = max(Mx, x); my = min(my, y); My = max(My, y) } }
      let s = n == 0 ? "none" : "x \(mx)..\(Mx) y \(my)..\(My) n=\(n)"
      if s != prevS || i == N - 1 { print(String(format: "%4d t=%8.1f ", i, ms(pts[i])) + s); prevS = s }
    }
  default: die("unknown command \(cmd)")
  }
}
