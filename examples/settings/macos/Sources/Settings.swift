import Foundation
import NativeUI
import SwiftUI

@main
struct ReadingSettingsApp: App {
    var body: some Scene {
        WindowGroup("Reading Settings") { SettingsWindow() }
            .defaultSize(width: 650, height: 700)
    }
}

private struct SettingsWindow: View {
    @StateObject private var settings = SettingsSession()
    @FocusState private var focus: String?

    var body: some View {
        Group {
            if let snapshot = settings.snapshot(),
               let view = try? NativeView(
                   snapshot: snapshot.bytes(), focus: $focus,
                   onAction: { settings.apply($0, snapshot: snapshot) },
                   onTextChanged: { token, text in settings.edit(token, text: text, snapshot: snapshot) },
                   onNumberChanged: { token, value in settings.number(token, value: value, snapshot: snapshot) },
                   onSecretChanged: { token, text in settings.edit(token, text: text, snapshot: snapshot, secret: true) }
               ) {
                view.frame(maxWidth: .infinity, alignment: .leading)
            } else {
                Text("Settings are unavailable.")
            }
        }
        .padding(24)
    }
}

private final class SettingsSession: ObservableObject {
    private let session = ReadingSession()

    func snapshot() -> SettingsSnapshot? {
        session.snapshot()
    }

    func apply(_ token: UInt64, snapshot: SettingsSnapshot) {
        if session.activate(snapshot: snapshot, token: token) {
            objectWillChange.send()
        }
    }

    func edit(_ token: UInt64, text: String, snapshot: SettingsSnapshot, secret: Bool = false) {
        let changed = secret
            ? session.editSecret(snapshot: snapshot, token: token, value: text)
            : session.edit(snapshot: snapshot, token: token, value: text)
        if changed {
            objectWillChange.send()
        }
    }

    func number(_ token: UInt64, value: Int32, snapshot: SettingsSnapshot) {
        if session.editNumber(snapshot: snapshot, token: token, value: value) {
            objectWillChange.send()
        }
    }
}
