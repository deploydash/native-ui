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

Add the core and the renderer from crates.io. For example, a Linux app can
declare the following dependencies.

```toml
[dependencies]
native-ui = "0.1.0"

[target.'cfg(target_os = "linux")'.dependencies]
native-ui-gtk = "0.1.0"
```

Use `native-ui-winui` for Windows or `native-ui-macos` for the Apple
snapshot bridge. On macOS, also add the SwiftUI package to the native
host. See [Platform setup](platforms.md) for the build and binding steps.
