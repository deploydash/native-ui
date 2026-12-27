# Contributing

Build and check each affected renderer using the
[platform guide](https://deploydash.github.io/native-ui/platforms.html).
Run `cargo fmt --all -- --check` and `cargo test --locked` at the repo root.
For changes to control behavior, exercise the Reading Settings example on the
affected platforms through their accessibility APIs.

Keep first-party Rust safe, including examples and the Swift binding entry
points. The workspace forbids `unsafe_code`. The core owns typed view, event,
and theme contracts. The renderers own toolkit behavior and map the accessible
names, descriptions, focus, and IDs supplied by the application.

Build the documentation locally with `mdbook build docs`. Changes to a view
or native action should keep the usage guide and examples in sync.
