import Carbon
// Compile with swiftc macos.swift -o probe. Only controls the requested PID.
import Cocoa

let args = Array(CommandLine.arguments.dropFirst())
guard args.count >= 2, let pid = pid_t(args[0]),
  let app = NSRunningApplication(processIdentifier: pid)
else { exit(2) }
let ax = AXUIElementCreateApplication(pid)
func foreground() -> Bool { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }
func us() -> Int64 { Int64(Date().timeIntervalSince1970 * 1e6) }
func send(_ code: CGKeyCode, flags: CGEventFlags) {
  guard foreground() else { exit(3) }
  for down in [true, false] {
    let e = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down)!
    e.flags = flags
    e.post(tap: .cghidEventTap)
    usleep(9000)
  }
}
func counters() {
  var info = rusage_info_v6()
  let result = withUnsafeMutablePointer(to: &info) {
    $0.withMemoryRebound(to: rusage_info_t?.self, capacity: 1) {
      proc_pid_rusage(pid, RUSAGE_INFO_V6, $0)
    }
  }
  guard result == 0 else { exit(4) }
  var scale = mach_timebase_info_data_t()
  mach_timebase_info(&scale)
  let cpuNs =
    Double(info.ri_user_time + info.ri_system_time) * Double(scale.numer) / Double(scale.denom)
  let line = [
    us(), Int64(cpuNs), Int64(info.ri_interrupt_wkups), Int64(info.ri_pkg_idle_wkups),
    Int64(info.ri_resident_size), Int64(info.ri_phys_footprint), Int64(info.ri_energy_nj),
    foreground() ? 1 : 0,
  ]
  print(line.map(String.init).joined(separator: ","))
}
for op in args.dropFirst() {
  let pair = op.split(separator: ":")
  switch pair[0] {
  case "front", "ensureFront":
    if op == "ensureFront" && foreground() { continue }
    if op == "ensureFront" {
      FileHandle.standardError.write(Data("Reactivated test window before a command\n".utf8))
    }
    if app.isHidden {
      app.unhide()
      usleep(250000)
    }
    AXUIElementSetAttributeValue(ax, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    app.activate(options: [.activateAllWindows])
    for _ in 0..<200 where !foreground() { usleep(10000) }
    guard foreground() else { exit(3) }
  case "sample": counters()
  case "hide": app.hide()
  case "wait": usleep(UInt32(pair[1])! * 1000)
  case "key", "cmd", "ctrl", "shift", "alt", "cmdshift":
    let map: [String: CGEventFlags] = [
      "cmd": .maskCommand, "ctrl": .maskControl, "shift": .maskShift, "alt": .maskAlternate,
      "cmdshift": [.maskCommand, .maskShift],
    ]
    let sent = us()
    send(CGKeyCode(pair[1])!, flags: map[String(pair[0])] ?? [])
    print(sent)
  case "input", "abc":
    let s = TISCopyCurrentKeyboardInputSource().takeRetainedValue()
    let source =
      Unmanaged<CFString>.fromOpaque(TISGetInputSourceProperty(s, kTISPropertyInputSourceID)!)
      .takeUnretainedValue() as String
    if op == "abc" {
      guard source.hasSuffix("keylayout.ABC") else { exit(5) }
    } else {
      print(source)
    }
  case "paste":
    guard foreground() else { exit(3) }
    let pb = NSPasteboard.general
    let old = (pb.pasteboardItems ?? []).map { item in
      item.types.compactMap { t in item.data(forType: t).map { (t, $0) } }
    }
    pb.clearContents()
    pb.setString("paste中", forType: .string)
    let stamp = pb.changeCount
    print(us())
    send(9, flags: .maskCommand)
    usleep(600000)
    if pb.changeCount == stamp {
      pb.clearContents()
      pb.writeObjects(
        old.map { items in
          let item = NSPasteboardItem()
          for (t, d) in items { item.setData(d, forType: t) }
          return item
        })
    }
  default: exit(1)
  }
}
