#!/bin/sh
set -eu

app_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
build="$app_dir/build"
fixture="$build/Reading Settings.app"
fixture_executable="$fixture/Contents/MacOS/ReadingSettings"
runner="$build/Reading Settings Test Runner.app"
plan=${1:-"$app_dir/../tests/macos.json"}
if [ "$#" -gt 1 ]; then
    printf 'Usage: %s [test-plan.json]\n' "$0" >&2
    exit 2
fi
if [ ! -x "$fixture_executable" ] || [ ! -d "$runner" ]; then
    printf '%s\n' 'Build the Reading Settings app and install the Accessibility runner first.' >&2
    exit 1
fi
"$runner/Contents/MacOS/reading-settings-e2e" --check "$plan"
plan_dir=$(CDPATH= cd -- "$(dirname -- "$plan")" && pwd)
plan="$plan_dir/$(basename -- "$plan")"
previous=$(pgrep -n -x ReadingSettings || true)
pid=
ready=false
logs=$(mktemp -d)
cleanup() {
    if [ -n "$pid" ] && [ "$(ps -p "$pid" -o comm= 2>/dev/null || true)" = "$fixture_executable" ]; then
        kill "$pid" 2>/dev/null || true
    fi
    rm -rf "$logs"
}
trap cleanup EXIT
open -n -a "$fixture"
for attempt in 1 2 3 4 5 6 7 8 9 10; do
    candidate=$(pgrep -n -x ReadingSettings || true)
    if [ -n "$candidate" ] && [ "$candidate" != "$previous" ] &&
       [ "$(ps -p "$candidate" -o comm= 2>/dev/null || true)" = "$fixture_executable" ]; then
        pid=$candidate
        foreground=$(/usr/bin/osascript -l JavaScript -e \
            'ObjC.import("AppKit"); String($.NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier)' \
            2>/dev/null || true)
        if [ "$pid" = "$foreground" ]; then
            ready=true
            break
        fi
    fi
    sleep .5
done
if [ "$ready" != true ]; then
    printf '%s\n' 'Reading Settings did not start a fresh foreground instance.' >&2
    exit 1
fi
: > "$logs/stdout"
: > "$logs/stderr"
open -g -n -W --stdout "$logs/stdout" --stderr "$logs/stderr" \
    -a "$runner" --args "$pid" "$plan" || true
cat "$logs/stdout"
cat "$logs/stderr" >&2
grep -qx 'PASS Reading Settings Accessibility' "$logs/stdout"
