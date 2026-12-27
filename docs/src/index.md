# Native UI for Rust

Define a screen and its actions in Rust. Render it with WinUI 3 on Windows,
GTK4/libadwaita on Linux, or SwiftUI on macOS. The app supplies its state,
handles typed actions, and can provide a light and dark palette. The
platform renderers manage native controls, focus, accessibility, and
clipboard behavior.

Start with the [Reading Settings example](getting-started.md). It uses one
Rust implementation for reading preferences, advanced editing, and profile
selection on all three platforms.

[Source and issues](https://github.com/deploydash/native-ui) ·
[Platform requirements](platforms.md) · [App themes](themes.md)
