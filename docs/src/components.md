# Components and actions

A `View<A>` describes content and application actions. A renderer creates
native controls and emits typed `Event<A>` values. Keep the view code shared
and keep APIs from the native toolkits at the renderer or host boundary.

See the [same Reading pane on all three platforms](index.md#one-rust-component-three-native-renderers).

| Primitive | WinUI 3 | GTK4 | SwiftUI |
|---|---|---|---|
| Button | Button | GtkButton | Button |
| Text field | TextBox | GtkEntry | TextField |
| Password field | PasswordBox | GtkPasswordEntry | SecureField |
| Search | AutoSuggestBox | GtkSearchEntry | TextField with a clear command |
| Multiline text | TextBox | GtkTextView | TextEditor |
| Switch and checkbox | ToggleSwitch and CheckBox | GtkSwitch and GtkCheckButton | Toggle |
| Picker and radio group | ComboBox and RadioButtons | GtkDropDown and GtkCheckButton group | Picker |
| Slider and stepper | Slider and NumberBox | GtkScale and GtkSpinButton | Slider and Stepper |
| Progress | ProgressBar or ProgressRing | GtkProgressBar or GtkSpinner | ProgressView |
| Disclosure | Expander | GtkExpander | DisclosureGroup |
| Tabs | TabView | GtkNotebook | TabView |
| Selectable list | ListView | GtkListBox | List |
| Command menu | DropDownButton and MenuFlyout | GtkMenuButton and GtkPopoverMenu | Menu |

Compose cards, rows, and columns from shared surfaces and layout. Use native
text and glyphs for status pills and expose the status in words. A row with
an action remains one button when its content includes an icon, text, and
a pill.

Use `Event::Action` for activations and selections, `Event::TextChanged`
for text edits, and `Event::NumberChanged` for numeric controls. Protected
edits use `Event::SecretChanged`. Rust wraps their copies in `SecretText`,
which redacts its debug output and clears its buffer when dropped. Password
values are absent from the serialized view.

[Core API source](https://github.com/deploydash/native-ui/blob/main/core/src/lib.rs) ·
[Shared example](https://github.com/deploydash/native-ui/blob/main/examples/settings/src/lib.rs)
