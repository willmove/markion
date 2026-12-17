"""Build the foreground-checked Swift sender, capture tool and memory sampler."""

import subprocess
import sys
from pathlib import Path

tools = Path(__file__).resolve().parents[1]
root = Path(sys.argv[1]).resolve()
root.mkdir(parents=True, exist_ok=True)
source = (tools / "phase4/macos.swift").read_text()
source = source.replace("import Carbon", "import CryptoKit\nimport Carbon")
source = source.replace(
    '  case "paste":',
    r"""
  case "digest":
    var sum = SHA256()
    for item in NSPasteboard.general.pasteboardItems ?? [] {
      for type in item.types.sorted(by: {$0.rawValue < $1.rawValue}) {
        sum.update(data: Data(type.rawValue.utf8))
        if let data = item.data(forType:type) {sum.update(data:data)}
      }
    }
    print(sum.finalize())
  case "viewport", "resize", "wheel":
    guard foreground() else { exit(3) }
    var obj:CFTypeRef?
    guard AXUIElementCopyAttributeValue(ax, kAXFocusedWindowAttribute as CFString, &obj) == .success
    else {exit(6)}
    let win = obj as! AXUIElement
    if pair[0] == "resize" {
      var size = CGSize(width:Int(pair[1])!,height:Int(pair[2])!)
      guard AXUIElementSetAttributeValue(win,kAXSizeAttribute as CFString,
             AXValueCreate(.cgSize,&size)!) == .success else {exit(6)}
      usleep(360000)
    }
    var point = CGPoint.zero, size = CGSize.zero
    AXUIElementCopyAttributeValue(win, kAXPositionAttribute as CFString,&obj)
    AXValueGetValue(obj as! AXValue, .cgPoint, &point)
    AXUIElementCopyAttributeValue(win, kAXSizeAttribute as CFString,&obj)
    AXValueGetValue(obj as! AXValue, .cgSize, &size)
    if pair[0] == "wheel" {
      let target = CGPoint(x:point.x+size.width*0.65,y:point.y+size.height*0.6)
      let prior = CGEvent(source:nil)!.location
      CGEvent(mouseEventSource:nil,mouseType:.mouseMoved,mouseCursorPosition:target,mouseButton:.left)!.post(tap:.cghidEventTap)
      usleep(120000)
      defer { CGEvent(mouseEventSource:nil,mouseType:.mouseMoved,mouseCursorPosition:prior,mouseButton:.left)!.post(tap:.cghidEventTap) }
      for _ in 0..<Int(pair[1])! {
        guard foreground() else {exit(3)}
        let e = CGEvent(scrollWheelEvent2Source:nil,units:.pixel,wheelCount:1,wheel1:Int32(pair[2])!,wheel2:0,wheel3:0)!
        e.location = target
        print(us())
        e.post(tap:.cghidEventTap)
        usleep(17000)
      }
    } else { print(Int(size.width),Int(size.height)) }
  case "burst":
    for _ in 0..<Int(pair[1])! {
      guard foreground() else {exit(3)}
      let preparing = us()
      for down in [true,false] {
        let e=CGEvent(keyboardEventSource:nil,virtualKey:7,keyDown:down)!
        e.flags=[]
        if down { stamp(start:preparing) }
        e.post(tap:.cghidEventTap)
        usleep(UInt32(pair[2])!/2)
      }
    }
  case "paste", "bulk":
""",
).replace(
    'pb.setString("paste中",',
    'pb.setString(op == "bulk" ? String(repeating:"paste中\\n",count:2048) : "paste中",',
)
# First event construction may initialize system services. Report that cost
# separately. Buffer event times until all key events have been posted.
source = (
    source.replace(
        "func send(_ code:",
        r"""
var posts: [(Int64,Int64)] = []
func stamp(start: Int64) {
    let t = us()
    posts.append((t,t-start))
}
func send(_ code:""",
    )
    .replace(
        "  guard foreground() else { exit(3) }\n  for down",
        "  let preparing = us()\n  guard foreground() else { exit(3) }\n  for down",
    )
    .replace(
        "    e.flags = flags\n    e.post",
        "    e.flags = flags\n    if down { stamp(start:preparing) }\n    e.post",
    )
    .replace("    let sent = us()\n", "")
    .replace("    print(sent)", "    print(posts.last!.0)")
    .replace(
        "    print(us())\n    send(9, flags: .maskCommand)",
        "    send(9, flags: .maskCommand)\n    print(posts.last!.0)",
    )
    .replace('  case "burst":', '  case "burst":\n    let first = posts.count')
    .replace(
        '  case "paste", "bulk":',
        '    for (t,_) in posts.dropFirst(first) { print(t) }\n  case "paste", "bulk":',
    )
)
source += r"""
if !posts.isEmpty, let path=ProcessInfo.processInfo.environment["MARKION_SEND_TIMES"] {
    let file = try FileHandle(forWritingTo:URL(fileURLWithPath:path))
    try file.seekToEnd()
    try file.write(contentsOf:Data(posts.map { "\($0.0),\($0.1)\n" }.joined().utf8))
    try file.close()
}
"""
(root / "probe.swift").write_text(source)
subprocess.run(["swiftc", root / "probe.swift", "-o", root / "probe"], check=True)
subprocess.run(
    ["swiftc", "-O", "-parse-as-library", tools / "phase5/display.swift", "-o", root / "display"],
    check=True,
)
subprocess.run(["clang", "-O2", tools / "phase5/private.c", "-o", root / "private"], check=True)
