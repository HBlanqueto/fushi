// pix FILE col X | row Y | lines: pixel runs down column X, across row Y, or full-width separator rows.
import AppKit
let a = CommandLine.arguments
let rep = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: a[1])))!
func c(_ x: Int, _ y: Int) -> String { let p = rep.colorAt(x: x, y: y)!.usingColorSpace(.sRGB)!; return String(format: "%02x%02x%02x", Int(p.redComponent*255+0.5), Int(p.greenComponent*255+0.5), Int(p.blueComponent*255+0.5)) }
let w = rep.pixelsWide, h = rep.pixelsHigh
switch a[2] {
case "col": let x = Int(a[3])!; var last = ""; for y in 0..<h { let v = c(x, y); if v != last { print(y, v); last = v } }
case "row": let y = Int(a[3])!; var last = ""; for x in 0..<w { let v = c(x, y); if v != last { print(x, v); last = v } }
case "lines": for y in 0..<h { let v = c(10, y); if (10..<(w-10)).allSatisfy({ c($0, y) == v }) && v != c(10, max(y-1,0)) { print(y, v) } }
default: break
}
