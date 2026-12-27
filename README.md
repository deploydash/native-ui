# Native UI for Rust

[Documentation](https://deploydash.github.io/native-ui/) · [crates.io](https://crates.io/crates/native-ui) · [Issues](https://github.com/deploydash/native-ui/issues)

Write a view tree in Rust and render it with WinUI 3 on Windows,
GTK4/libadwaita on Linux, or SwiftUI on macOS. The framework owns
native layout, styling, focus, accessibility, and clipboard behavior.
Your app owns its state and handles its own action types.

## Workspace

| Package | Responsibility |
|---|---|
| [`native-ui`](core/src/lib.rs) | Typed `View<A>` primitives for forms, buttons, progress, tabs, disclosures, text, pills, cards, icons, and layout. |
| [`native-ui-winui`](winui/src/lib.rs) | WinUI 3 renderer for Windows Reactor. Integrates native actions, accessibility preferences, and the Windows clipboard. |
| [`native-ui-gtk`](gtk/src/lib.rs) | GTK4 renderer for a GTK or libadwaita app. Exposes accessibility IDs through AT-SPI. |
| [`native-ui-macos`](macos/src/lib.rs) and [`NativeUI`](macos/Sources/NativeUI/NativeView.swift) | The Rust snapshot bridge and a SwiftUI library. The Swift host renders the snapshot and returns action tokens to the Rust caller. |
| [Reading Settings](examples/settings/src/lib.rs) | One Rust settings screen and state transition used by all three native examples. |

This directory is a complete workspace with its own toolchain and dependency
lockfile. To use it from another app, reference the core crate and the
renderer for the target platform. A renderer can also be embedded in a
larger native app using that platform's window lifecycle.

## View and action contract

The app builds a `View<A>` from its state and handles `Event<A>`.
`Action` carries activations, choice changes, and disclosure or tab changes.
`TextChanged` carries single-line and multiline edits. Multiline edits use
LF line endings. `NumberChanged` carries an integer from an `IntegerRange`
whose endpoints align to its step. Apply the event to app state and supply
the new view state. Keep native GTK editors mounted during edits to preserve
the caret, selection, and focus. [Shared settings implementation](examples/settings/src/lib.rs)

`SecretChanged` is separate from ordinary text editing. The native protected
editor holds its draft. The Rust event wraps its copy in `SecretText`, which
redacts its debug output and zeroizes its buffer on drop. The app can read
the value explicitly with `expose()`. A password field contributes only its
metadata, prompt, and action to the serialized view.

The app supplies each form control's `Field.id`, `Field.label`,
and optional `Field.description`. The label provides the visible text
and the accessible name. The description provides additional guidance to
assistive technology. Keep the identifier independent of copy and locale
so external automation can use the same selector after translations.

On macOS, SwiftUI holds the Rust snapshot while it displays the view. The
app's UniFFI bindings pass the action token and typed event payload back
to Rust with the snapshot that created the token. The build generates the
Swift bindings from the host library. All first-party Rust crates forbid
`unsafe_code`, including the host bridge and the binding generator entry point.
[Mac host example](examples/settings/macos/Sources/Settings.swift)

## App themes

An app can supply a [`Theme`](core/src/theme.rs) with light and dark palettes.
A palette can set status pill text, fill, and border for each `Tone`, the card
border, and the accent fill for operation icons. Each toolkit follows its
appearance. Use `Theme::SYSTEM` or leave individual roles unspecified to use
renderer defaults. High contrast uses the platform palette.

- On WinUI, wrap the window view with `with_theme` alongside `with_appearance`.
- On GTK, create a `ThemeScope` on the window or root widget after installing
  the base styles. Keep the scope alive while that root is displayed.
- On SwiftUI, encode the Rust theme with `theme_json`, decode it as
  `NativeTheme`, and apply `.nativeUITheme` to the window content.

Use the status label to convey the state. Test supplied foreground and fill
colors together, and exercise light, dark, and system high-contrast modes on
the installed app.

## Native component catalog

| Shared primitive | WinUI 3 | GTK4 | SwiftUI |
|---|---|---|---|
| `Button` | Button | GtkButton | Button |
| `TextField` | TextBox | GtkEntry | TextField |
| `SearchField` | AutoSuggestBox | GtkSearchEntry | SwiftUI TextField with a search trait and a clear button |
| `TextArea` | Multiline TextBox | GtkTextView | TextEditor |
| `PasswordField` | PasswordBox | GtkPasswordEntry | SecureField |
| `Toggle` | ToggleSwitch | GtkSwitch | Switch-style Toggle |
| `CheckBox` | CheckBox | GtkCheckButton | Checkbox-style Toggle |
| `Picker` | ComboBox | GtkDropDown | Menu-style Picker |
| `RadioGroup` | RadioButtons | Grouped GtkCheckButtons with radio semantics | Radio-group Picker |
| `SelectionList` | ListView | GtkListBox | List with single selection |
| `ActionMenu` | DropDownButton and MenuFlyout | GtkMenuButton and GtkPopoverMenu | Menu |
| `Slider` | Slider | GtkScale | Slider |
| `Stepper` | NumberBox | GtkSpinButton | Stepper |
| `Progress` | ProgressBar or ProgressRing | GtkProgressBar or GtkSpinner | ProgressView |
| `Disclosure` | Expander | GtkExpander | DisclosureGroup |
| `Tabs` | TabView | GtkNotebook | TabView |
| `Scroll` | ScrollViewer | GtkScrolledWindow | ScrollView |

`Tabs` associates each page with its own stable ID, visible label, and
typed selection action. On GTK, the tab label carries the ID and its
parent is the selectable page tab. Use a switch for an on/off setting and
a checkbox for an explicit selection. Use a stepper when users need
precise integer changes and a slider when they benefit from adjusting within
a range. `Progress` exposes a bounded percentage when supplied and an
indeterminate indicator otherwise.

`SearchField` emits text edits for the caller to apply to its search state.
`SelectionList` receives the visible rows and the selected row's stable ID.
The app can retain that ID while a filter hides its row. Keep the search
editor mounted while updating the results. `ActionMenu` uses the platform's
command menu and supports disabled commands. WinUI and GTK command keys
route actions internally. Their current native menus expose command labels
for automation, scoped under the menu trigger.

The Apple renderer composes its views in SwiftUI. macOS uses its checkbox
and radio-group styles. On iOS those controls use SwiftUI's default styles.
The copy menus call a [platform clipboard service](macos/Sources/NativeUI/PlatformClipboard.swift)
to write the exact requested text through AppKit on macOS or UIKit on iOS.

`Column`, `Row`, and `Surface` compose native layout containers. `Text`
provides headings and selectable text. `Pill` combines styled readable
status text with an optional decorative checkmark. `Icon` uses native glyphs.

Use stable automation IDs for interactive controls and state readouts.
Choose controls that retain their roles across toolkits. Layout containers
group content, and a button stays a native button when its label includes
icons, text, or a status pill. Add explicit row, column, and header
semantics when introducing a table. Keep IDs in ordinary release builds
and run E2E tests through the operating system's accessibility interface.

## Build the Reading Settings example

Run these commands from this workspace root.

**Windows 11.** Use an x64 Visual Studio Developer Command Prompt with the
MSVC tools, Windows SDK, and Windows App Runtime 2.6.4 or later in the 2.x series.

```powershell
cargo build --locked --release -p native-ui-winui --example settings
.\examples\settings\tests\windows.ps1 -Executable .\target\release\examples\settings.exe
```

**Linux.** Install GTK 4.18+, libadwaita 1.4+, their development packages, and
`pkg-config`. The standalone E2E test also uses a session D-Bus, AT-SPI,
PyGObject, Xvfb, and `xdotool` for native keyboard input.

```sh
cargo build --locked --release -p native-ui-gtk --example settings
GTK_A11Y=atspi GDK_BACKEND=x11 xvfb-run -a dbus-run-session -- \
  /usr/bin/python3 examples/settings/tests/gtk.py target/release/examples/settings
```

**macOS 14 or later.** Use Xcode or its command line tools. The SwiftUI
renderer also provides a [Swift package](Package.swift).

```sh
examples/settings/macos/build.sh
open 'examples/settings/macos/build/Reading Settings.app'
```

The examples use Reading, Advanced, and Profiles pages from the same Rust view.
The tests change the profile and save it, then open Advanced, change the
checkbox, slider, stepper, and radio selection, expand the notes editor, and
verify the saved result. They also inspect the native secure editor. On
Profiles they filter and select a list item, then invoke a native menu
command and check that an unavailable command is disabled. The
Windows and Linux tests launch the release executable. The macOS script
opens a fresh release instance in the foreground and attaches to it through
Accessibility.

```sh
examples/settings/macos/build-test-runner.sh
examples/settings/macos/run-test.sh
```

Grant **Reading Settings Test Runner.app** access once under **System Settings →
Privacy & Security → Accessibility** in the signed-in test session. The
[JSON test plan](examples/settings/tests/macos.json) lives outside the
runner bundle. Edit it or pass a different plan to `run-test.sh` to change
what the same approved runner tests. Each scenario uses native AX roles,
stable IDs or labels, and waits for expected state changes before continuing.

Rebuild Reading Settings in place as needed. The runner installer reuses an
installed runner by default. Use `build-test-runner.sh --rebuild` when
upgrading the old runner or changing the driver itself. That replaces the
ad hoc signed binary and requires approval for the replacement. The driver
targets the Reading Settings fixture beside its bundle.

## Check changes

```sh
cargo fmt --all -- --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

The default packages cover the portable API, snapshot bridge, and shared
example. Build or lint the WinUI and GTK packages explicitly on their target
platforms. Build the SwiftUI example on macOS when changing the view schema.

## License

[Apache-2.0](LICENSE).
