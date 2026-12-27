import AppKit
import ApplicationServices

struct TestFailure: Error, CustomStringConvertible {
    let description: String
    init(_ description: String) { self.description = description }
}

enum Value: Decodable {
    case bool(Bool)
    case number(Double)
    case text(String)

    init(from decoder: Decoder) throws {
        let value = try decoder.singleValueContainer()
        if let boolean = try? value.decode(Bool.self) { self = .bool(boolean) }
        else if let number = try? value.decode(Double.self) { self = .number(number) }
        else { self = .text(try value.decode(String.self)) }
    }

    var accessibilityValue: CFTypeRef {
        switch self {
        case let .bool(value): return NSNumber(value: value)
        case let .number(value): return NSNumber(value: value)
        case let .text(value): return value as CFString
        }
    }

    func matches(_ actual: CFTypeRef?) -> Bool {
        switch self {
        case let .bool(expected): return (actual as? NSNumber)?.boolValue == expected
        case let .number(expected): return (actual as? NSNumber)?.doubleValue == expected
        case let .text(expected): return (actual as? String) == expected
        }
    }
}

struct Selector: Decodable {
    let id: String?
    let name: String?
    let roles: [String]

    func matches(_ element: AXUIElement) -> Bool {
        if let id, attribute(element, kAXIdentifierAttribute) as? String != id { return false }
        if let name, !names(element, includeValue: true).contains(name) { return false }
        guard let role = attribute(element, kAXRoleAttribute) as? String else { return false }
        return roles.contains(role)
    }
}

struct Expectation: Decodable {
    let text: String?
    let value: Value?
    let enabled: Bool?
    let selected: Bool?
    let expanded: Bool?
    let subrole: String?
    let percent: Int?

    func matches(_ element: AXUIElement) -> Bool {
        if let text, !names(element, includeValue: true).contains(text) { return false }
        if let value, !value.matches(attribute(element, kAXValueAttribute)) { return false }
        for (key, expected) in [
            (kAXEnabledAttribute, enabled), (kAXSelectedAttribute, selected), (kAXExpandedAttribute, expanded)
        ] {
            if let expected, (attribute(element, key) as? NSNumber)?.boolValue != expected { return false }
        }
        if let subrole, attribute(element, kAXSubroleAttribute) as? String != subrole { return false }
        if let percent {
            let observed = attribute(element, kAXValueAttribute)
            if let current = (observed as? NSNumber)?.doubleValue {
                let maximum = (attribute(element, kAXMaxValueAttribute) as? NSNumber)?.doubleValue ??
                    (current > 1 ? 100 : 1)
                if maximum <= 0 || abs(current / maximum * 100 - Double(percent)) >= 0.6 { return false }
            } else if observed as? String != "\(percent)%" {
                return false
            }
        }
        return true
    }
}

enum Operation: String, Decodable {
    case verify, press, showMenu, setValue, increment, select, typeText, key, click
}

enum Key: String, Decodable {
    case tab, returnKey, escape, space, left, right, down, up

    var code: CGKeyCode {
        switch self {
        case .tab: return 48
        case .returnKey: return 36
        case .escape: return 53
        case .space: return 49
        case .left: return 123
        case .right: return 124
        case .down: return 125
        case .up: return 126
        }
    }
}

struct Step: Decodable {
    let op: Operation
    let target: String
    let expect: Expectation?
    let value: Value?
    let key: Key?
}

struct Scenario: Decodable {
    let name: String
    let steps: [Step]
}

struct Plan: Decodable {
    let version: Int
    let elements: [String: Selector]
    let scenarios: [Scenario]

    static func load(_ path: String) throws -> Plan {
        let data = try Data(contentsOf: URL(fileURLWithPath: path))
        let plan = try JSONDecoder().decode(Plan.self, from: data)
        guard plan.version == 1 else {
            throw TestFailure("Unsupported test plan version \(plan.version).")
        }
        guard !plan.scenarios.isEmpty else { throw TestFailure("The plan has no scenarios.") }
        for (name, selector) in plan.elements {
            guard (selector.id != nil || selector.name != nil), !selector.roles.isEmpty else {
                throw TestFailure("Element \(name) needs an ID or name and at least one AX role.")
            }
        }
        for scenario in plan.scenarios {
            guard !scenario.steps.isEmpty else { throw TestFailure("\(scenario.name) has no steps.") }
            for step in scenario.steps {
                guard plan.elements[step.target] != nil else {
                    throw TestFailure("\(scenario.name) references unknown element \(step.target).")
                }
                if step.op == .setValue && step.value == nil {
                    throw TestFailure("\(step.target) needs a value for setValue.")
                }
                if step.op == .typeText {
                    guard case .text? = step.value else {
                        throw TestFailure("\(step.target) needs text for typeText.")
                    }
                }
                if step.op == .key && step.key == nil {
                    throw TestFailure("\(step.target) needs a key for key.")
                }
            }
        }
        return plan
    }
}

func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success ? value : nil
}

func names(_ element: AXUIElement, includeValue: Bool = false) -> [String] {
    var keys = [kAXTitleAttribute, kAXDescriptionAttribute, "AXLabel"]
    if includeValue { keys.append(kAXValueAttribute) }
    return keys.compactMap { attribute(element, $0) as? String }
}

func children(_ element: AXUIElement) -> [AXUIElement] {
    attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
}

func parent(_ element: AXUIElement) -> AXUIElement? {
    guard let value = attribute(element, kAXParentAttribute),
          CFGetTypeID(value) == AXUIElementGetTypeID() else { return nil }
    return (value as! AXUIElement)
}

struct Driver {
    let pid: pid_t
    let app: AXUIElement

    init(pid: pid_t) throws {
        let fixture = Bundle.main.bundleURL.deletingLastPathComponent()
            .appendingPathComponent("Reading Settings.app").resolvingSymlinksInPath()
        guard let running = NSRunningApplication(processIdentifier: pid),
              running.bundleIdentifier == "org.nativeui.settings",
              running.bundleURL?.resolvingSymlinksInPath().path == fixture.path else {
            throw TestFailure("The PID must belong to the Reading Settings fixture beside this runner.")
        }
        guard AXIsProcessTrusted() else {
            throw TestFailure("Grant this runner Accessibility access in System Settings.")
        }
        self.pid = pid
        app = AXUIElementCreateApplication(pid)
        AXUIElementSetMessagingTimeout(app, 1)
    }

    func find(_ selector: Selector, expecting expectation: Expectation? = nil) throws -> AXUIElement {
        let deadline = ProcessInfo.processInfo.systemUptime + 6
        repeat {
            var queue = [app]
            var matches: [AXUIElement] = []
            while let element = queue.popLast() {
                if selector.matches(element) { matches.append(element) }
                queue.append(contentsOf: children(element).reversed())
            }
            if selector.id != nil && matches.count > 1 {
                throw TestFailure("Duplicate Accessibility ID \(selector.id!).")
            }
            if let element = matches.first, expectation?.matches(element) ?? true { return element }
            Thread.sleep(forTimeInterval: 0.08)
        } while ProcessInfo.processInfo.systemUptime < deadline
        let description = selector.id ?? selector.name ?? "control"
        throw TestFailure("Timed out waiting for \(description) with role \(selector.roles).")
    }

    func run(_ plan: Plan) throws {
        for scenario in plan.scenarios {
            for (index, step) in scenario.steps.enumerated() {
                do {
                    let selector = plan.elements[step.target]!
                    let element = try find(selector, expecting: step.op == .verify ? step.expect : nil)
                    try apply(step, to: element)
                } catch {
                    throw TestFailure("\(scenario.name), step \(index + 1) (\(step.op.rawValue) \(step.target)): \(error)")
                }
            }
            print("PASS \(scenario.name)")
        }
    }

    func apply(_ step: Step, to element: AXUIElement) throws {
        switch step.op {
        case .verify: return
        case .press: try perform(kAXPressAction, on: element)
        case .showMenu: try perform(kAXShowMenuAction, on: element)
        case .increment: try perform(kAXIncrementAction, on: element)
        case .setValue:
            try check(AXUIElementSetAttributeValue(element, kAXValueAttribute as CFString,
                                                  step.value!.accessibilityValue), "Set value")
        case .select: try select(element)
        case .typeText:
            guard case let .text(text)? = step.value else { throw TestFailure("Missing text.") }
            try focus(element)
            try sendKey(0, flags: .maskCommand)
            for (index, line) in text.split(separator: "\n", omittingEmptySubsequences: false).enumerated() {
                if index > 0 { try sendKey(Key.returnKey.code) }
                if !line.isEmpty { try sendKey(0, text: String(line)) }
            }
            if text.isEmpty { try sendKey(51) }
        case .key:
            try focus(element)
            try sendKey(step.key!.code)
        case .click: try click(element)
        }
    }

    func perform(_ action: String, on element: AXUIElement) throws {
        try check(AXUIElementPerformAction(element, action as CFString), action)
    }

    func focus(_ element: AXUIElement) throws {
        try check(AXUIElementSetAttributeValue(element, kAXFocusedAttribute as CFString, kCFBooleanTrue),
                  "Focus control")
    }

    func check(_ result: AXError, _ action: String) throws {
        guard result == .success else {
            throw TestFailure("\(action) failed with macOS Accessibility error \(result.rawValue).")
        }
    }

    func select(_ element: AXUIElement) throws {
        var current: AXUIElement? = element
        while let item = current, !CFEqual(item, app) {
            if (attribute(item, kAXRoleAttribute) as? String) == kAXRowRole {
                if AXUIElementSetAttributeValue(item, kAXSelectedAttribute as CFString, kCFBooleanTrue) == .success {
                    return
                }
                if let table = parent(item),
                   AXUIElementSetAttributeValue(table, kAXSelectedRowsAttribute as CFString, [item] as CFArray) == .success {
                    return
                }
            }
            current = parent(item)
        }
        try click(element)
    }

    func sendKey(_ code: CGKeyCode, flags: CGEventFlags = [], text: String? = nil) throws {
        for down in [true, false] {
            guard let event = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: down) else {
                throw TestFailure("Could not create the keyboard event.")
            }
            event.flags = flags
            if let text {
                let characters = Array(text.utf16)
                characters.withUnsafeBufferPointer {
                    event.keyboardSetUnicodeString(stringLength: $0.count, unicodeString: $0.baseAddress)
                }
            }
            event.postToPid(pid)
        }
    }

    func click(_ element: AXUIElement) throws {
        guard let rawPosition = attribute(element, kAXPositionAttribute),
              let rawSize = attribute(element, kAXSizeAttribute),
              CFGetTypeID(rawPosition) == AXValueGetTypeID(),
              CFGetTypeID(rawSize) == AXValueGetTypeID() else {
            throw TestFailure("The control has no Accessibility bounds.")
        }
        var position = CGPoint.zero
        var size = CGSize.zero
        guard AXValueGetValue(rawPosition as! AXValue, .cgPoint, &position),
              AXValueGetValue(rawSize as! AXValue, .cgSize, &size), size.width > 0, size.height > 0 else {
            throw TestFailure("The control has invalid Accessibility bounds.")
        }
        let center = CGPoint(x: position.x + size.width / 2, y: position.y + size.height / 2)
        for kind: CGEventType in [.leftMouseDown, .leftMouseUp] {
            guard let event = CGEvent(mouseEventSource: nil, mouseType: kind, mouseCursorPosition: center,
                                      mouseButton: .left) else {
                throw TestFailure("Could not create the pointer event.")
            }
            event.postToPid(pid)
        }
    }

    func inspect() {
        var queue = [(app, 0)]
        var remaining = 200
        while remaining > 0, let (element, depth) = queue.popLast() {
            let role = attribute(element, kAXRoleAttribute) as? String ?? "?"
            let subrole = attribute(element, kAXSubroleAttribute) as? String ?? ""
            let id = attribute(element, kAXIdentifierAttribute) as? String ?? ""
            let labels = names(element).map(\.debugDescription).joined(separator: " ")
            print("\(String(repeating: "  ", count: depth))\(role) \(subrole) \(id) \(labels)")
            remaining -= 1
            queue.append(contentsOf: children(element).reversed().map { ($0, depth + 1) })
        }
    }
}

func main(_ arguments: [String]) throws {
    if arguments.count == 2 && arguments[0] == "--check" {
        let plan = try Plan.load(arguments[1])
        print("Valid plan with \(plan.scenarios.count) scenarios.")
        return
    }
    guard arguments.count == 2 else {
        throw TestFailure("Usage: reading-settings-e2e PID PLAN, --check PLAN, or --inspect PID")
    }
    if arguments[0] == "--inspect", let pid = pid_t(arguments[1]), pid > 0 {
        try Driver(pid: pid).inspect()
        return
    }
    guard let pid = pid_t(arguments[0]), pid > 0 else { throw TestFailure("Invalid fixture PID.") }
    let plan = try Plan.load(arguments[1])
    try Driver(pid: pid).run(plan)
    print("PASS Reading Settings Accessibility")
}

do {
    try main(Array(CommandLine.arguments.dropFirst()))
} catch {
    FileHandle.standardError.write(Data("\(error)\n".utf8))
    exit(1)
}
