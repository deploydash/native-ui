# Platform setup

The published package metadata and CI use Rust 1.100.1. The repository's
`rust-toolchain.toml` selects it when built with rustup.

| Platform | Native toolkit | Package | Example build |
|---|---|---|---|
| Windows 11 x64 | WinUI 3 via Windows Reactor | `native-ui-winui` | `cargo build --locked --release -p native-ui-winui --example settings` |
| Linux | GTK 4.18+ and libadwaita 1.4+ | `native-ui-gtk` | `cargo build --locked --release -p native-ui-gtk --example settings` |
| macOS 14+ | SwiftUI | `native-ui-macos` and Swift package `NativeUI` | `examples/settings/macos/build.sh` |

## Windows

Use an x64 Visual Studio Developer Command Prompt with MSVC and the Windows
SDK. Install Windows App Runtime 2.6.4 or a compatible later release in the
2.x series before launching `target/release/examples/settings.exe`.

Create the window and event loop using Windows Reactor. The
[renderer example](https://github.com/deploydash/native-ui/blob/main/winui/examples/settings.rs)
shows how to render Rust nodes, observe display preferences, and dispatch
events back to application state.

## Linux

Install the GTK and libadwaita development packages and `pkg-config`. On a
distribution that ships GTK 4.18 or later, these packages are called
`libgtk-4-dev` and `libadwaita-1-dev` on Debian and Ubuntu. Run
`target/release/examples/settings` after building the example.

The [GTK host](https://github.com/deploydash/native-ui/blob/main/gtk/examples/settings.rs)
creates the GTK widgets, dispatches events, and preserves focus while users edit text.

## macOS

Install Xcode or its command-line tools. Build the
[Reading Settings host](https://github.com/deploydash/native-ui/tree/main/examples/settings/macos)
and open its bundle.

```sh
examples/settings/macos/build.sh
open 'examples/settings/macos/build/Reading Settings.app'
```

For your own app, add `https://github.com/deploydash/native-ui.git` as a Swift
package at tag `v0.1.0` and select the `NativeUI` product. In Rust, build a static library
containing your UniFFI bindings. The bindings expose the snapshot data
and return action tokens from SwiftUI to their original Rust snapshot.
The [example bridge](https://github.com/deploydash/native-ui/tree/main/examples/settings/macos/bridge)
and [build script](https://github.com/deploydash/native-ui/blob/main/macos/build-app.sh)
show how to generate bindings and link the host. Use the same repository
revision for the Rust bridge and Swift renderer.
