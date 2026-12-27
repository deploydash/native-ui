import Foundation

struct CopyValue: Decodable {
    let name: String
    let value: String
}

enum TextRole: String, Decodable {
    case pageTitle = "page_title"
    case heading, caption, value, body
    case rowTitle = "row_title"
    case rowDetail = "row_detail"
}

enum Tone: String, Decodable {
    case accent, positive, warning, negative, neutral
}

enum Glyph: String, Decodable {
    case terminal, disclosure
}

enum Surface: String, Decodable {
    case card, ruled
    case listItem = "list_item"
}

enum ActionStyle: String, Decodable {
    case standard, primary, row
}

struct Field: Decodable {
    let id: String
    let label: String
    let description: String
    let enabled: Bool
}

struct Choice: Decodable {
    let label: String
    let action: UInt64
}

struct ListOption: Decodable {
    let id: String
    let label: String
    let action: UInt64
}

struct MenuCommand: Decodable {
    let id: String
    let label: String
    let action: UInt64?
}

struct TabPage: Decodable {
    let id: String
    let label: String
    let action: UInt64
    let content: Node
}

struct IntegerRange: Decodable {
    let min: Int32
    let max: Int32
    let step: UInt32

    private enum Key: String, CodingKey { case min, max, step }

    init(from decoder: Decoder) throws {
        let data = try decoder.container(keyedBy: Key.self)
        min = try data.decode(Int32.self, forKey: .min)
        max = try data.decode(Int32.self, forKey: .max)
        step = try data.decode(UInt32.self, forKey: .step)
        guard max > min, step > 0, (Int64(max) - Int64(min)) % Int64(step) == 0 else {
            throw DecodingError.dataCorruptedError(forKey: .step, in: data, debugDescription: "Invalid integer range")
        }
    }

    func normalize(_ value: Int32) -> Int32 {
        let offset = Int64(Swift.min(Swift.max(value, min), max)) - Int64(min)
        let stride = Int64(step)
        return Int32(Int64(min) + ((offset + stride / 2) / stride) * stride)
    }
}

struct ButtonProperties {
    let style: ActionStyle
    let label: String
    let description: String
    let tooltip: String?
    let id: String
    let enabled: Bool
    let action: UInt64
    let copy: [CopyValue]
}

indirect enum Node: Decodable {
    case column(Int, [Node])
    case row(Int, Int?, [Node])
    case surface(Surface, Node)
    case scroll(Node)
    case text(TextRole, String, String?, CopyValue?)
    case pill(String, Tone, Bool, Bool, String)
    case icon(Glyph)
    case button(ButtonProperties, Node)
    case toggle(Field, Bool, UInt64, UInt64)
    case textField(Field, String, String, UInt64)
    case searchField(Field, String, String, UInt64)
    case picker(Field, [Choice], Int?)
    case progress(String, String, UInt8?)
    case checkBox(Field, Bool, UInt64, UInt64)
    case textArea(Field, String, UInt64)
    case passwordField(Field, String, UInt64)
    case slider(Field, IntegerRange, Int32, UInt64)
    case stepper(Field, IntegerRange, Int32, UInt64)
    case radioGroup(Field, [Choice], Int?)
    case selectionList(Field, [ListOption], String?)
    case actionMenu(Field, [MenuCommand])
    case disclosure(String, String, String, Bool, UInt64, UInt64, Node)
    case tabs(String, String, String, [TabPage])

    private enum Kind: String, Decodable {
        case column, row, surface, scroll, text, pill, icon, button, toggle, picker, progress, slider, stepper, disclosure, tabs
        case textField = "text_field"
        case searchField = "search_field"
        case checkBox = "check_box"
        case textArea = "text_area"
        case passwordField = "password_field"
        case radioGroup = "radio_group"
        case selectionList = "selection_list"
        case actionMenu = "action_menu"
    }

    private enum Key: String, CodingKey {
        case kind, gap, children, stretch, style, content, role, value, id, copy
        case label, tone, checkmark, selectable, icon, description, tooltip, action, enabled
        case field, placeholder, choices, selected, percentage, checked, range, expanded, tabs, items, commands
        case isOn = "is_on"
        case onAction = "on_action"
        case offAction = "off_action"
        case expandAction = "expand_action"
        case collapseAction = "collapse_action"
    }

    init(from decoder: Decoder) throws {
        let data = try decoder.container(keyedBy: Key.self)
        switch try data.decode(Kind.self, forKey: .kind) {
        case .column:
            self = .column(try data.decode(Int.self, forKey: .gap),
                           try data.decode([Node].self, forKey: .children))
        case .row:
            self = .row(try data.decode(Int.self, forKey: .gap),
                        try data.decodeIfPresent(Int.self, forKey: .stretch),
                        try data.decode([Node].self, forKey: .children))
        case .surface:
            self = .surface(try data.decode(Surface.self, forKey: .style),
                            try data.decode(Node.self, forKey: .content))
        case .scroll:
            self = .scroll(try data.decode(Node.self, forKey: .content))
        case .text:
            self = .text(try data.decode(TextRole.self, forKey: .role),
                         try data.decode(String.self, forKey: .value),
                         try data.decodeIfPresent(String.self, forKey: .id),
                         try data.decodeIfPresent(CopyValue.self, forKey: .copy))
        case .pill:
            self = .pill(try data.decode(String.self, forKey: .label),
                         try data.decode(Tone.self, forKey: .tone),
                         try data.decode(Bool.self, forKey: .checkmark),
                         try data.decode(Bool.self, forKey: .selectable),
                         try data.decode(String.self, forKey: .id))
        case .icon:
            self = .icon(try data.decode(Glyph.self, forKey: .icon))
        case .button:
            let props = try ButtonProperties(
                style: data.decode(ActionStyle.self, forKey: .style),
                label: data.decode(String.self, forKey: .label),
                description: data.decode(String.self, forKey: .description),
                tooltip: data.decodeIfPresent(String.self, forKey: .tooltip),
                id: data.decode(String.self, forKey: .id),
                enabled: data.decodeIfPresent(Bool.self, forKey: .enabled) ?? true,
                action: data.decode(UInt64.self, forKey: .action),
                copy: data.decode([CopyValue].self, forKey: .copy)
            )
            self = .button(props, try data.decode(Node.self, forKey: .content))
        case .toggle:
            self = .toggle(try data.decode(Field.self, forKey: .field),
                           try data.decode(Bool.self, forKey: .isOn),
                           try data.decode(UInt64.self, forKey: .onAction),
                           try data.decode(UInt64.self, forKey: .offAction))
        case .textField:
            self = .textField(try data.decode(Field.self, forKey: .field),
                              try data.decode(String.self, forKey: .value),
                              try data.decode(String.self, forKey: .placeholder),
                              try data.decode(UInt64.self, forKey: .action))
        case .searchField:
            self = .searchField(try data.decode(Field.self, forKey: .field),
                                try data.decode(String.self, forKey: .value),
                                try data.decode(String.self, forKey: .placeholder),
                                try data.decode(UInt64.self, forKey: .action))
        case .picker:
            self = .picker(try data.decode(Field.self, forKey: .field),
                           try data.decode([Choice].self, forKey: .choices),
                           try data.decodeIfPresent(Int.self, forKey: .selected))
        case .checkBox:
            self = .checkBox(try data.decode(Field.self, forKey: .field),
                             try data.decode(Bool.self, forKey: .checked),
                             try data.decode(UInt64.self, forKey: .onAction),
                             try data.decode(UInt64.self, forKey: .offAction))
        case .textArea:
            self = .textArea(try data.decode(Field.self, forKey: .field),
                             try data.decode(String.self, forKey: .value),
                             try data.decode(UInt64.self, forKey: .action))
        case .passwordField:
            self = .passwordField(try data.decode(Field.self, forKey: .field),
                                  try data.decode(String.self, forKey: .placeholder),
                                  try data.decode(UInt64.self, forKey: .action))
        case .slider, .stepper:
            let kind = try data.decode(Kind.self, forKey: .kind)
            let field = try data.decode(Field.self, forKey: .field)
            let range = try data.decode(IntegerRange.self, forKey: .range)
            let value = try data.decode(Int32.self, forKey: .value)
            let action = try data.decode(UInt64.self, forKey: .action)
            self = kind == .slider ? .slider(field, range, value, action) : .stepper(field, range, value, action)
        case .radioGroup:
            self = .radioGroup(try data.decode(Field.self, forKey: .field),
                               try data.decode([Choice].self, forKey: .choices),
                               try data.decodeIfPresent(Int.self, forKey: .selected))
        case .selectionList:
            self = .selectionList(try data.decode(Field.self, forKey: .field),
                                  try data.decode([ListOption].self, forKey: .items),
                                  try data.decodeIfPresent(String.self, forKey: .selected))
        case .actionMenu:
            self = .actionMenu(try data.decode(Field.self, forKey: .field),
                               try data.decode([MenuCommand].self, forKey: .commands))
        case .disclosure:
            self = .disclosure(try data.decode(String.self, forKey: .id),
                               try data.decode(String.self, forKey: .label),
                               try data.decode(String.self, forKey: .description),
                               try data.decode(Bool.self, forKey: .expanded),
                               try data.decode(UInt64.self, forKey: .expandAction),
                               try data.decode(UInt64.self, forKey: .collapseAction),
                               try data.decode(Node.self, forKey: .content))
        case .tabs:
            self = .tabs(try data.decode(String.self, forKey: .id),
                         try data.decode(String.self, forKey: .label),
                         try data.decode(String.self, forKey: .selected),
                         try data.decode([TabPage].self, forKey: .tabs))
        case .progress:
            self = .progress(try data.decode(String.self, forKey: .id),
                             try data.decode(String.self, forKey: .label),
                             try data.decodeIfPresent(UInt8.self, forKey: .percentage))
        }
    }
}
