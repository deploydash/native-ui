#!/bin/sh
set -eu

app_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
rebuild=false
if [ "${1:-}" = "--rebuild" ]; then
    rebuild=true
    shift
fi
if [ "$#" -gt 1 ]; then
    printf 'Usage: %s [--rebuild] [build-directory]\n' "$0" >&2
    exit 2
fi

build_dir=${1:-"$app_dir/build"}
runner="$build_dir/Reading Settings Test Runner.app"
if [ -d "$runner" ] && [ "$rebuild" = false ]; then
    if [ "$(/usr/libexec/PlistBuddy -c 'Print CFBundleVersion' "$runner/Contents/Info.plist")" != 2 ]; then
        printf '%s\n' 'The installed runner predates external test plans. Install the new runner with --rebuild.' >&2
        exit 1
    fi
    codesign --verify "$runner"
    printf '%s\n' "$runner"
    exit 0
fi

mkdir -p "$build_dir"
stage=$(mktemp -d "$build_dir/.runner-build.XXXXXX")
trap 'rm -rf "$stage"' EXIT
staged="$stage/Reading Settings Test Runner.app"
executable="$staged/Contents/MacOS/reading-settings-e2e"
mkdir -p "$staged/Contents/MacOS"
xcrun swiftc "$app_dir/../tests/macos.swift" -o "$executable"
cat > "$staged/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>org.nativeui.settings.e2e</string>
  <key>CFBundleName</key><string>Reading Settings Test Runner</string>
  <key>CFBundleDisplayName</key><string>Reading Settings Test Runner</string>
  <key>CFBundleExecutable</key><string>reading-settings-e2e</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleVersion</key><string>2</string>
  <key>LSUIElement</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$staged"
codesign --verify "$staged"
"$executable" --check "$app_dir/../tests/macos.json"

backup="$stage/Previous.app"
if [ -d "$runner" ]; then mv "$runner" "$backup"; fi
if ! mv "$staged" "$runner"; then
    if [ -d "$backup" ] && ! mv "$backup" "$runner"; then
        trap - EXIT
        printf 'Could not restore the previous runner. It is available at %s\n' "$backup" >&2
    fi
    exit 1
fi
printf '%s\n' "$runner"
