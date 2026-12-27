#!/bin/sh
set -eu
app_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
workspace=$(CDPATH= cd -- "$app_dir/../../.." && pwd)
target="$app_dir/build/rust"
export MACOSX_DEPLOYMENT_TARGET=14.0
cd "$workspace"
cargo build --locked --release --manifest-path "$workspace/Cargo.toml" \
    --package native-ui-settings-macos-example --target-dir "$target"
"$workspace/macos/build-app.sh" "$app_dir/build/Reading Settings.app" "$app_dir/Info.plist" \
    "$target/release/libnative_ui_settings_macos_example.a" \
    "$app_dir"/Sources/*.swift
