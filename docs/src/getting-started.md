# Getting started

The core library exports `View<A>`, `Event<A>`, and `Theme`. Use an app-defined
action type and pass the resulting view tree to a platform renderer.

```rust
use native_ui::{ButtonStyle, TextRole, View};

#[derive(Clone)]
enum Action {
    Save,
}

fn settings_view() -> View<Action> {
    View::Button {
        style: ButtonStyle::Primary,
        label: "Save settings".into(),
        description: "Save the reading preferences".into(),
        tooltip: None,
        id: "Settings.Save".into(),
        enabled: true,
        action: Action::Save,
        copy: vec![],
        content: Box::new(View::text(TextRole::Body, "Save settings")),
    }
}
```

Your application handles `Event::Action(Action::Save)`, updates state, and
supplies the next view. The [component catalog](components.md) covers
the event variants used by text editors and number inputs.

## Run the example from source

```sh
git clone https://github.com/deploydash/native-ui.git
cd native-ui
```

Run the build for your host from [Platform setup](platforms.md). The example
and all local dependencies live inside this repository.

## Add the library to a Rust app

The source packages can be used as Git dependencies. Pin a tag or commit
for reproducible builds. These are the core package and the Linux renderer.

```toml
[dependencies]
native-ui = { git = "https://github.com/deploydash/native-ui.git" }

[target.'cfg(target_os = "linux")'.dependencies]
native-ui-gtk = { git = "https://github.com/deploydash/native-ui.git" }
```

Use `native-ui-winui` for Windows or `native-ui-macos` for the Apple
snapshot bridge. On macOS, also add the SwiftUI package to the native
host. See [Platform setup](platforms.md) for the build and binding steps.
