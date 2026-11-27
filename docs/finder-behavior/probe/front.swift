// front: "front" prints the frontmost app's pid; "front PID" activates that app (no input events).
import AppKit
let a = CommandLine.arguments
if a.count > 1, let pid = Int32(a[1]), let app = NSRunningApplication(processIdentifier: pid) { print(app.activate(options: []) ? "ok" : "failed") }
else { print(NSWorkspace.shared.frontmostApplication?.processIdentifier ?? -1) }
