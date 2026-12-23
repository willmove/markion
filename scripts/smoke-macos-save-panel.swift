// Opt-in, interactive macOS regression. Run in a dedicated GUI session with
// Accessibility already enabled for the terminal and the Save panel expanded.
//   swift scripts/smoke-macos-save-panel.swift target/debug/markion ~/Coding
// Choose a writable folder already listed once under Recent Places.
// This moves the mouse, switches between two disposable windows, and creates
// and removes uniquely named Markdown fixtures. Do not use the mouse during the test.
import AppKit
import ApplicationServices

struct Failure: Error, CustomStringConvertible {
    let description: String
    init(_ message: String) { description = message }
}

func check(_ ok: Bool, _ message: String) throws {
    if !ok { throw Failure(message) }
}

func wait(_ seconds: Double) {
    RunLoop.current.run(until: Date().addingTimeInterval(seconds))
}

typealias Element = AXUIElement
func attribute(_ element: Element, _ key: String) -> CFTypeRef? {
    var value: CFTypeRef?
    AXUIElementCopyAttributeValue(element, key as CFString, &value)
    return value
}

func text(_ element: Element, _ key: String) -> String {
    attribute(element, key) as? String ?? ""
}

func find(_ root: Element, depth: Int = 0, _ matches: (Element) -> Bool) -> [Element] {
    if matches(root) { return [root] }
    let role = text(root, kAXRoleAttribute)
    if depth > 24 || ["AXOutline", "AXTable", "AXBrowser", "AXList", "AXMenuBar"].contains(role) {
        return []
    }
    let children = attribute(root, kAXChildrenAttribute) as? [Element] ?? []
    return children.flatMap { find($0, depth: depth + 1, matches) }
}

func run() throws {
    let args = CommandLine.arguments
    try check(args.count == 3, "Pass the Markion binary and a recent folder.")
    try check(AXIsProcessTrusted(), "This test needs an Accessibility-enabled terminal.")
    let files = FileManager.default
    let folder = URL(fileURLWithPath: args[2], isDirectory: true).resolvingSymlinksInPath()
    let name = "Markion-保存-\(UUID().uuidString).md"
    let root = files.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    let config = root.appendingPathComponent("config/markion")
    let source = root.appendingPathComponent(name)
    let target = folder.appendingPathComponent(name)
    let bytes = Data("# Native Save As\n\n\(name)\n".utf8)
    let attrs = try files.attributesOfItem(atPath: folder.path)
    try check(attrs[.type] as? FileAttributeType == .typeDirectory
              && files.isWritableFile(atPath: folder.path) && !files.fileExists(atPath: target.path),
              "Need a writable directory and an unused destination.")
    try files.createDirectory(at: config, withIntermediateDirectories: true)
    defer { try? files.removeItem(at: root) }
    try bytes.write(to: source, options: .withoutOverwriting)
    try "single_instance = false\ncheck_for_updates_on_startup = false\n".write(
        to: config.appendingPathComponent("config.toml"), atomically: true, encoding: .utf8)

    let controller = NSApplication.shared
    controller.setActivationPolicy(.regular)
    controller.finishLaunching()
    let window = NSWindow(contentRect: NSRect(x: 100, y: 100, width: 680, height: 400),
                          styleMask: [.titled], backing: .buffered, defer: false)
    window.title = "Markion Save As focus test"
    window.makeKeyAndOrderFront(nil)
    let process = Process()
    process.executableURL = URL(fileURLWithPath: args[1])
    process.arguments = [source.path]
    var env = ProcessInfo.processInfo.environment
    env["HOME"] = root.path
    env["XDG_CONFIG_HOME"] = root.appendingPathComponent("config").path
    env["XDG_CACHE_HOME"] = root.appendingPathComponent("cache").path
    process.environment = env
    try process.run()
    defer {
        if process.isRunning { process.terminate(); process.waitUntilExit() }
        if (try? Data(contentsOf: target)) == bytes { try? files.removeItem(at: target) }
    }
    let pid = process.processIdentifier
    let host = AXUIElementCreateApplication(pid)
    func activate(_ id: pid_t) throws {
        AXUIElementSetAttributeValue(AXUIElementCreateApplication(id),
                                     kAXFrontmostAttribute as CFString, kCFBooleanTrue)
        wait(0.5)
        try check(NSWorkspace.shared.frontmostApplication?.processIdentifier == id,
                  "Could not activate the test window.")
    }
    func foreground() throws {
        try check(process.isRunning && NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
                  "Lost the isolated Markion window.")
    }
    func sheets() -> [Element] {
        find(host) { text($0, kAXIdentifierAttribute) == "save-panel" }
    }
    // AXPress can succeed even when a real click does nothing. Only use AX
    // to locate controls. Send a single mouse down/up at the control center.
    func click(_ nodes: [Element], _ label: String) throws {
        guard nodes.count == 1, let item = nodes.first,
              attribute(item, kAXEnabledAttribute) as? Bool == true,
              let origin = attribute(item, kAXPositionAttribute),
              let size = attribute(item, kAXSizeAttribute) else {
            throw Failure("Expected one enabled \(label).")
        }
        var p = CGPoint.zero
        var s = CGSize.zero
        try check(AXValueGetValue(origin as! AXValue, .cgPoint, &p)
               && AXValueGetValue(size as! AXValue, .cgSize, &s)
               && s.width > 0 && s.height > 0, "Missing \(label) bounds.")
        p.x += s.width / 2
        p.y += s.height / 2
        try foreground()
        for type: CGEventType in [.mouseMoved, .leftMouseDown, .leftMouseUp] {
            if type == .leftMouseDown { try foreground() }
            let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: p,
                                mouseButton: .left)!
            if type != .mouseMoved { event.setIntegerValueField(.mouseEventClickState, value: 1) }
            event.post(tap: .cghidEventTap)
            wait(0.08)
        }
        wait(0.5)
    }

    wait(2)
    try activate(pid)
    for button in ["CancelButton", "OKButton"] {
        try foreground()
        try check(find(host) { text($0, kAXRoleAttribute) == "AXWindow"
                  && text($0, kAXTitleAttribute).contains(name) }.count == 1 && sheets().isEmpty,
                  "Expected the disposable source window.")
        for down in [true, false] {
            let key = CGEvent(keyboardEventSource: nil, virtualKey: 1, keyDown: down)!
            key.flags = [.maskCommand, .maskShift]
            key.post(tap: .cghidEventTap)
        }
        wait(1)
        guard let sheet = sheets().first else { throw Failure("Missing native sheet.") }
        func control(_ id: String) -> [Element] {
            find(sheet) { text($0, kAXIdentifierAttribute) == id }
        }
        try click(control("where popup"), "location popup")
        let recent = find(sheet) {
            text($0, kAXRoleAttribute) == "AXMenuItem"
                && text($0, kAXIdentifierAttribute) == "retargetFromMenuItem:"
                && text($0, kAXTitleAttribute) == folder.lastPathComponent
        }
        try click(recent, "recent folder")
        try activate(ProcessInfo.processInfo.processIdentifier)
        try activate(pid)
        try check(control("where popup").map { text($0, kAXValueAttribute) } == [folder.lastPathComponent]
               && control("saveAsNameTextField").map { text($0, kAXValueAttribute) } == [name]
               && !files.fileExists(atPath: target.path), "Unexpected destination.")
        try click(control(button), button)
        wait(0.7)
        try check(sheets().isEmpty, "Native panel ignored a single \(button) click.")
        let save = button == "OKButton"
        let expected = (save ? target : source).resolvingSymlinksInPath()
        // Markion records the physical parent, including /private for /var aliases.
        guard let physical = realpath(expected.path, nil) else { throw Failure("Missing expected file.") }
        defer { free(physical) }
        let session = try String(contentsOf: config.appendingPathComponent("session.toml"), encoding: .utf8)
        let active = session.split(separator: "\n").first { $0.hasPrefix("active_file = ") }
        try check(files.fileExists(atPath: target.path) == save
               && active == "active_file = \"\(String(cString: physical))\""
               && (try? Data(contentsOf: expected)) == bytes
               && (try? Data(contentsOf: source)) == bytes, "Disk or session mismatch.")
        print("PASS \(button) after Recent Places and focus loss")
    }
}

do { try run() } catch { print("FAIL", error); exit(1) }
