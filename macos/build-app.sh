#!/bin/sh
set -eu

renderer_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
app=$1
plist=$2
rust_library=$3
shift 3
name=$(/usr/libexec/PlistBuddy -c 'Print CFBundleExecutable' "$plist")
swift_build="$(dirname -- "$app")/swift"
bindings="$swift_build/bindings"
rust_target=$(dirname -- "$(dirname -- "$rust_library")")
bridge_name=${rust_library##*/lib}
bridge_name=${bridge_name%.a}
case "$(uname -m)" in
    arm64) arch=arm64 ;;
    x86_64) arch=x86_64 ;;
    *) printf 'Unsupported Mac architecture: %s\n' "$(uname -m)" >&2; exit 1 ;;
esac
target="$arch-apple-macos14.0"
mkdir -p "$swift_build" "$app/Contents/MacOS"
cp "$plist" "$app/Contents/Info.plist"

cargo run --locked --release --manifest-path "$renderer_dir/../Cargo.toml" \
    --package native-ui-macos --features swift-bindgen --bin native-ui-swift-bindgen \
    --target-dir "$rust_target" -- "$rust_library" "$bindings" \
    --swift-sources --headers --modulemap --module-name "${bridge_name}FFI" \
    --modulemap-filename module.modulemap \
    --metadata-no-deps

xcrun swiftc -parse-as-library -target "$target" -module-name NativeUI \
    -emit-module -emit-module-path "$swift_build/NativeUI.swiftmodule" \
    -emit-library -static "$renderer_dir"/Sources/NativeUI/*.swift \
    -o "$swift_build/libNativeUI.a"

xcrun swiftc -parse-as-library -target "$target" -module-name NativeUIHost \
    -I "$swift_build" -I "$bindings" \
    "$bindings"/*.swift "$@" "$swift_build/libNativeUI.a" "$rust_library" \
    -framework CoreFoundation -framework Security \
    -o "$app/Contents/MacOS/$name"
printf '%s\n' "$app"
