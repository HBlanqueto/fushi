// bbox FILE x y w h: bounds of pixels brighter than the background inside the rect.
import AppKit
let a = CommandLine.arguments, r = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: a[1])))!
let (x0, y0, w, h) = (Int(a[2])!, Int(a[3])!, Int(a[4])!, Int(a[5])!)
var mx = 9999, my = 9999, Mx = -1, My = -1
for y in y0..<(y0+h) { for x in x0..<(x0+w) { var p = [Int](repeating: 0, count: 4); r.getPixel(&p, atX: x, y: y); if p[0] > 0x50 { mx = min(mx, x); my = min(my, y); Mx = max(Mx, x); My = max(My, y) } } }
print("x \(mx)..\(Mx) (\(Mx-mx+1)) y \(my)..\(My) (\(My-my+1))")
