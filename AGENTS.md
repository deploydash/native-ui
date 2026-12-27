# Native UI for Rust

This workspace is a product-neutral library. Keep application state,
content, and branding outside the framework. The core crate owns view,
event, and theme contracts. GTK, WinUI, and SwiftUI own toolkit behavior,
focus, clipboard access, and the platform accessibility mapping.

First-party Rust forbids unsafe code. Keep accessible names, roles, focus,
and stable automation IDs in release builds. Apply the app palette where
supported and let system high contrast take precedence.

Run `cargo fmt --all -- --check` and `cargo test --locked` from the repo root.
Check affected target packages with Clippy and exercise the Reading Settings
release fixture using the native automation guide in the README. Keep public
API changes in sync with the example and the mdBook under `docs/`.
