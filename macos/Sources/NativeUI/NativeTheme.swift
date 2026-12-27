import Foundation
import SwiftUI

/// A theme supplied by the app's Rust layer.
public struct NativeTheme: Decodable, Sendable {
    public static let system = Self(light: NativePalette(), dark: NativePalette())

    let light: NativePalette
    let dark: NativePalette

    func palette(dark: Bool, highContrast: Bool) -> NativePalette {
        if highContrast { return NativePalette() }
        return dark ? self.dark : light
    }
}

extension NativeTheme {
    public init(json: Data) throws {
        self = try JSONDecoder().decode(Self.self, from: json)
    }
}

struct NativePalette: Decodable, Sendable {
    var accent: NativePillColors?
    var positive: NativePillColors?
    var warning: NativePillColors?
    var negative: NativePillColors?
    var neutral: NativePillColors?
    var cardBorder: NativeColor?

    func pill(_ tone: Tone) -> NativePillColors? {
        switch tone {
        case .accent: accent
        case .positive: positive
        case .warning: warning
        case .negative: negative
        case .neutral: neutral
        }
    }
}

struct NativePillColors: Decodable, Sendable {
    let foreground: NativeColor
    let background: NativeColor
    let border: NativeColor
}

struct NativeColor: Decodable, Sendable {
    let red: UInt8
    let green: UInt8
    let blue: UInt8

    var color: Color {
        Color(.sRGB, red: Double(red) / 255, green: Double(green) / 255, blue: Double(blue) / 255)
    }
}

private struct ThemeKey: EnvironmentKey {
    static let defaultValue = NativeTheme.system
}

extension EnvironmentValues {
    var nativeUITheme: NativeTheme {
        get { self[ThemeKey.self] }
        set { self[ThemeKey.self] = newValue }
    }
}

public extension View {
    /// Apply one Rust theme to all NativeUI views in this subtree.
    func nativeUITheme(_ theme: NativeTheme) -> some View {
        environment(\.nativeUITheme, theme)
    }
}
