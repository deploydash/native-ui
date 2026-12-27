# Release and support

This project starts at version 0.1.0. Use the same release of the core and its
renderers. On macOS, use the matching SwiftUI package revision as well.

The desktop examples target Windows 11 x64, Linux with GTK 4.18+ and
libadwaita 1.4+ on x64, and macOS 14 or later. CI builds and checks the
documentation, portable crates, and desktop renderers. It exercises the
Linux example through AT-SPI and builds the Windows and macOS fixtures.
Windows and macOS desktop automation runs in interactive sessions.

## API reference

Browse the [public Rust modules](https://github.com/deploydash/native-ui#workspace)
from the workspace index. After registry publication, versioned Rust API
references are built by [docs.rs](https://docs.rs/) from the released crates.

To build the core reference locally:

```sh
cargo doc --locked -p native-ui --no-deps --open
```

## Release verification

Before publishing, inspect the archives with `cargo package --list`.
Verify packages on their target platforms and publish the core before the
renderer crates. Keep the two Reading Settings crates for example use inside
the source repo.

Use [GitHub issues](https://github.com/deploydash/native-ui/issues) for bugs
and feature requests. Include the operating system, native toolkit version,
and a small reproduction.
