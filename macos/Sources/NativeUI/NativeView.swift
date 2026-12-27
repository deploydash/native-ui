import Foundation
import SwiftUI

/// Display a snapshot produced by Rust and return action tokens to its owner.
public struct NativeView: View {
    private let content: RenderedNode

    public init(
        snapshot: Data,
        textScale: Double = 1,
        focus: FocusState<String?>.Binding,
        onAction: @escaping (UInt64) -> Void,
        onTextChanged: @escaping (UInt64, String) -> Void = { _, _ in },
        onNumberChanged: @escaping (UInt64, Int32) -> Void = { _, _ in },
        onSecretChanged: @escaping (UInt64, String) -> Void = { _, _ in }
    ) throws {
        let node = try JSONDecoder().decode(Node.self, from: snapshot)
        content = RenderedNode(node: node, textScale: textScale, focus: focus,
                               dispatch: onAction, textChanged: onTextChanged,
                               numberChanged: onNumberChanged, secretChanged: onSecretChanged)
    }

    public var body: some View { content }
}

private struct RenderedNode: View {
    let node: Node
    let textScale: Double
    let focus: FocusState<String?>.Binding
    let dispatch: (UInt64) -> Void
    let textChanged: (UInt64, String) -> Void
    let numberChanged: (UInt64, Int32) -> Void
    let secretChanged: (UInt64, String) -> Void

    @Environment(\.colorSchemeContrast) private var contrast
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.nativeUITheme) private var theme

    private var palette: NativePalette {
        theme.palette(dark: colorScheme == .dark, highContrast: contrast == .increased)
    }

    private func child(_ node: Node) -> some View {
        RenderedNode(node: node, textScale: textScale, focus: focus,
                     dispatch: dispatch, textChanged: textChanged,
                     numberChanged: numberChanged, secretChanged: secretChanged)
    }

    @ViewBuilder
    var body: some View {
        switch node {
        case let .column(gap, children):
            VStack(alignment: .leading, spacing: CGFloat(gap)) {
                ForEach(children.indices, id: \.self) { index in child(children[index]) }
            }
        case let .row(gap, stretch, children):
            HStack(spacing: CGFloat(gap)) {
                ForEach(children.indices, id: \.self) { index in
                    if index == stretch {
                        child(children[index]).frame(maxWidth: .infinity, alignment: .leading)
                    } else {
                        child(children[index])
                    }
                }
            }
        case let .surface(style, content):
            switch style {
            case .card:
                child(content)
                    .padding(.horizontal, 18)
                    .padding(.vertical, 14)
                    .frame(maxWidth: 450, alignment: .leading)
                    .background(.primary.opacity(0.05), in: RoundedRectangle(cornerRadius: 12))
                    .overlay {
                        RoundedRectangle(cornerRadius: 12)
                            .strokeBorder(palette.cardBorder?.color
                                ?? Color.primary.opacity(contrast == .increased ? 0.7 : 0.18))
                            .allowsHitTesting(false)
                    }
            case .ruled:
                VStack(spacing: 0) {
                    Divider()
                    child(content)
                    Divider()
                }
            case .listItem:
                child(content)
                    .padding(.horizontal, 12)
                    .frame(minHeight: 66)
            }
        case let .scroll(content):
            ScrollView { child(content).frame(maxWidth: .infinity, alignment: .leading) }
        case let .text(role, value, id, copy):
            let text = Text(value).font(font(for: role))
                .foregroundStyle(.primary.opacity(isSecondary(role) && contrast != .increased ? 0.78 : 1))
                .accessibilityIdentifier(id ?? "")
            if role == .pageTitle || role == .heading {
                text.accessibilityAddTraits(.isHeader)
            } else if let copy {
                text.textSelection(.enabled).contextMenu { CopyActions(values: [copy]) }
            } else {
                text
            }
        case let .pill(label, tone, checkmark, selectable, id):
            let colors = palette.pill(tone)
            let pill = HStack(spacing: 4) {
                if checkmark { Image(systemName: "checkmark").accessibilityHidden(true) }
                Text(label).accessibilityIdentifier(id)
            }
            .font(.system(size: 11 * textScale, weight: .semibold))
            .foregroundStyle(colors?.foreground.color ?? .primary)
            .padding(.horizontal, 9)
            .padding(.vertical, 4)
            .background(
                colors?.background.color ?? (contrast == .increased ? .clear : tint(for: tone).opacity(0.18)),
                in: Capsule()
            )
            .overlay {
                Capsule().strokeBorder(colors?.border.color
                    ?? Color.primary.opacity(contrast == .increased ? 0.75 : 0.32))
                    .allowsHitTesting(false)
            }
            if selectable {
                pill.textSelection(.enabled)
            } else {
                pill
            }
        case let .icon(glyph):
            switch glyph {
            case .terminal:
                let accent = palette.accent
                Image(systemName: "terminal")
                    .frame(width: 32, height: 32)
                    .background {
                        RoundedRectangle(cornerRadius: 7)
                            .fill(accent.map { AnyShapeStyle($0.background.color) }
                                ?? AnyShapeStyle(.quaternary))
                    }
                    .accessibilityHidden(true)
            case .disclosure:
                Image(systemName: "chevron.right")
                    .padding(.horizontal, 8)
                    .accessibilityHidden(true)
            }
        case let .button(props, content):
            let button = Button {
                dispatch(props.action)
            } label: {
                if props.style == .row {
                    child(content)
                        .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                        .padding(.horizontal, 12)
                        .padding(.vertical, 9)
                        .contentShape(Rectangle())
                } else {
                    child(content)
                }
            }
            .accessibilityLabel(props.label)
            .accessibilityHint(props.description)
            .accessibilityIdentifier(props.id)
            .help(props.tooltip ?? "")
            .disabled(!props.enabled)
            if props.style == .row {
                button.buttonStyle(DetailButtonStyle())
                    .focused(focus, equals: props.id)
                    .contextMenu { CopyActions(values: props.copy) }
            } else if props.style == .primary {
                button.buttonStyle(.borderedProminent)
                    .focused(focus, equals: props.id)
            } else {
                button.buttonStyle(.bordered)
                    .focused(focus, equals: props.id)
            }
        case let .toggle(field, on, onAction, offAction):
            Toggle(field.label, isOn: Binding(
                get: { on },
                set: { dispatch($0 ? onAction : offAction) }
            )).toggleStyle(.switch)
                .modifier(FieldAccessibility(field: field, focus: focus))
        case let .textField(field, value, placeholder, action):
            LabeledContent(field.label) {
                TextField(field.label, text: Binding(
                    get: { value },
                    set: { textChanged(action, $0) }
                ), prompt: Text(placeholder))
                    .textFieldStyle(.roundedBorder)
                    .modifier(FieldAccessibility(field: field, focus: focus))
            }
        case let .searchField(field, value, placeholder, action):
            LabeledContent(field.label) {
                SearchEditor(field: field, value: value, placeholder: placeholder, focus: focus) {
                    textChanged(action, $0)
                }
            }
        case let .picker(field, choices, selection):
            Picker(field.label, selection: Binding<Int?>(
                get: { selection.flatMap { choices.indices.contains($0) ? $0 : nil } },
                set: { index in
                    if let index, choices.indices.contains(index) {
                        dispatch(choices[index].action)
                    }
                }
            )) {
                ForEach(choices.indices, id: \.self) { index in
                    Text(choices[index].label).tag(Optional(index))
                }
            }.pickerStyle(.menu)
                .modifier(FieldAccessibility(field: field, focus: focus))
                .disabled(choices.isEmpty)
        case let .checkBox(field, checked, onAction, offAction):
            Toggle(field.label, isOn: Binding(
                get: { checked },
                set: { dispatch($0 ? onAction : offAction) }
            ))
            #if os(macOS)
                .toggleStyle(.checkbox)
            #endif
                .modifier(FieldAccessibility(field: field, focus: focus))
        case let .textArea(field, value, action):
            VStack(alignment: .leading, spacing: 6) {
                Text(field.label)
                TextEditor(text: Binding(get: { value }, set: { textChanged(action, $0) }))
                    .scrollContentBackground(.hidden)
                    .padding(.vertical, 5)
                    .background(.background)
                    .frame(minHeight: 90, idealHeight: 130, maxHeight: 180)
                    .modifier(FieldAccessibility(field: field, focus: focus))
            }
        case let .passwordField(field, placeholder, action):
            PasswordEditor(field: field, placeholder: placeholder, focus: focus) {
                secretChanged(action, $0)
            }.id(field.id)
        case let .slider(field, range, value, action):
            Slider(value: Binding<Double>(
                get: { Double(range.normalize(value)) },
                set: { numberChanged(action, range.normalize(Int32($0.rounded()))) }
            ), in: Double(range.min)...Double(range.max), step: Double(range.step)) {
                Text(field.label)
                    .padding(.trailing, 8)
            }
            .modifier(FieldAccessibility(field: field, focus: focus))
        case let .stepper(field, range, value, action):
            Stepper(value: Binding<Int>(
                get: { Int(range.normalize(value)) },
                set: { numberChanged(action, range.normalize(Int32($0))) }
            ), in: Int(range.min)...Int(range.max), step: Int(range.step)) {
                Text("\(field.label)  \(range.normalize(value))")
            }
            .modifier(FieldAccessibility(field: field, focus: focus))
            .accessibilityValue(String(range.normalize(value)))
        case let .radioGroup(field, choices, selection):
            Picker(field.label, selection: Binding<Int?>(
                get: { selection.flatMap { choices.indices.contains($0) ? $0 : nil } },
                set: { index in
                    if let index, choices.indices.contains(index) { dispatch(choices[index].action) }
                }
            )) {
                ForEach(choices.indices, id: \.self) { index in
                    Text(choices[index].label).tag(Optional(index))
                }
            }
            #if os(macOS)
            .pickerStyle(.radioGroup)
            #endif
            .modifier(FieldAccessibility(field: field, focus: focus))
            .disabled(choices.isEmpty)
        case let .disclosure(id, label, description, expanded, expandAction, collapseAction, content):
            let expansion = Binding(
                get: { expanded },
                set: { dispatch($0 ? expandAction : collapseAction) }
            )
            DisclosureGroup(isExpanded: expansion) {
                child(content)
            } label: {
                // Attach the identifier to the header so the content keeps its own IDs.
                Text(label)
                    .contentShape(Rectangle())
                    .onTapGesture { expansion.wrappedValue.toggle() }
                    .accessibilityHint(description)
                    .accessibilityIdentifier(id)
            }
        case let .selectionList(field, items, selected):
            VStack(alignment: .leading, spacing: 6) {
                Text(field.label)
                List(selection: Binding<String?>(
                    get: { items.contains(where: { $0.id == selected }) ? selected : nil },
                    set: { id in
                        if let item = items.first(where: { $0.id == id }) { dispatch(item.action) }
                    }
                )) {
                    ForEach(items, id: \.id) { item in
                        Text(item.label)
                            .accessibilityIdentifier(item.id)
                            .tag(item.id)
                    }
                }
                .frame(minHeight: 110, idealHeight: 160)
                .accessibilityLabel(field.label)
                .accessibilityHint(field.description)
                .accessibilityIdentifier(field.id)
                .disabled(!field.enabled)
            }
        case let .actionMenu(field, commands):
            Menu(field.label) {
                ForEach(commands, id: \.id) { command in
                    Button(command.label) {
                        if let action = command.action { dispatch(action) }
                    }
                    .disabled(command.action == nil)
                    .accessibilityIdentifier(command.id)
                }
            }
            .modifier(FieldAccessibility(field: field, focus: focus))
            .disabled(commands.isEmpty)
        case let .tabs(id, label, selected, tabs):
            if let first = tabs.first {
                TabView(selection: Binding<String>(
                    get: { tabs.contains(where: { $0.id == selected }) ? selected : first.id },
                    set: { id in
                        if let tab = tabs.first(where: { $0.id == id }) { dispatch(tab.action) }
                    }
                )) {
                    ForEach(tabs, id: \.id) { tab in
                        child(tab.content)
                            .tabItem { Text(tab.label).accessibilityIdentifier(tab.id) }
                            .tag(tab.id)
                    }
                }
                .accessibilityLabel(label)
                .accessibilityIdentifier(id)
            }
        case let .progress(id, label, percentage):
            if let percentage {
                ProgressView(label, value: Double(percentage), total: 100)
                    .accessibilityIdentifier(id)
            } else {
                ProgressView(label)
                    .accessibilityIdentifier(id)
            }
        }
    }

    private func font(for role: TextRole) -> Font {
        switch role {
        case .pageTitle: return .system(size: 26 * textScale, weight: .bold)
        case .heading: return .system(size: 17 * textScale, weight: .semibold)
        case .caption, .rowDetail: return .system(size: 11 * textScale)
        case .value, .rowTitle: return .system(size: 13 * textScale, weight: .semibold)
        case .body: return .system(size: 13 * textScale)
        }
    }

    private func isSecondary(_ role: TextRole) -> Bool {
        role == .caption || role == .rowDetail
    }

    private func tint(for tone: Tone) -> Color {
        switch tone {
        case .accent: return .accentColor
        case .positive: return .green
        case .warning: return .orange
        case .negative: return .red
        case .neutral: return .gray
        }
    }
}

private struct SearchEditor: View {
    let field: Field
    let value: String
    let placeholder: String
    let focus: FocusState<String?>.Binding
    let onEdit: (String) -> Void

    var body: some View {
        HStack(spacing: 6) {
            Image(systemName: "magnifyingglass")
                .foregroundStyle(.secondary)
                .accessibilityHidden(true)
            TextField(field.label, text: Binding(get: { value }, set: onEdit), prompt: Text(placeholder))
                .textFieldStyle(.roundedBorder)
                .modifier(FieldAccessibility(field: field, focus: focus))
                .accessibilityAddTraits(.isSearchField)
                .onKeyPress(.escape) {
                    guard !value.isEmpty else { return .ignored }
                    onEdit("")
                    return .handled
                }
            if !value.isEmpty {
                Button {
                    onEdit("")
                    focus.wrappedValue = field.id
                } label: {
                    Image(systemName: "xmark.circle.fill")
                        .foregroundStyle(.secondary)
                        .frame(minWidth: 24, minHeight: 24)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Clear search")
                .accessibilityIdentifier("\(field.id).Clear")
                .disabled(!field.enabled)
            }
        }
    }
}

private struct PasswordEditor: View {
    let field: Field
    let placeholder: String
    let focus: FocusState<String?>.Binding
    let onEdit: (String) -> Void
    @State private var draft = ""

    var body: some View {
        LabeledContent(field.label) {
            SecureField(field.label, text: $draft, prompt: Text(placeholder))
                .textFieldStyle(.roundedBorder)
                .modifier(FieldAccessibility(field: field, focus: focus))
                .onChange(of: draft) { _, value in onEdit(value) }
        }
    }
}

private struct FieldAccessibility: ViewModifier {
    let field: Field
    let focus: FocusState<String?>.Binding

    func body(content: Content) -> some View {
        content.accessibilityLabel(field.label)
            .accessibilityHint(field.description)
            .accessibilityIdentifier(field.id)
            .focused(focus, equals: field.id)
            .disabled(!field.enabled)
    }
}

private struct DetailButtonStyle: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View {
        Label(configuration: configuration)
    }

    private struct Label: View {
        let configuration: ButtonStyle.Configuration
        @State private var hovered = false

        var body: some View {
            configuration.label
                .background {
                    RoundedRectangle(cornerRadius: 6)
                        .fill(.primary.opacity(configuration.isPressed ? 0.13 : hovered ? 0.07 : 0))
                }
                .onHover { hovered = $0 }
        }
    }
}

private struct CopyActions: View {
    let values: [CopyValue]

    var body: some View {
        ForEach(values.indices, id: \.self) { index in
            Button("Copy \(values[index].name)") {
                PlatformClipboard.copyText(values[index].value)
            }
        }
    }
}
