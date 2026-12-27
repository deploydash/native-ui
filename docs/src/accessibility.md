# Accessibility and testing

Give each interactive control a stable ID, a meaningful name, and an optional
description that helps users understand its purpose. Keep IDs stable across
themes and display sizes. Platform renderers expose them in release builds:
UI Automation on Windows, AT-SPI on Linux, and Accessibility on macOS.

Use the operating system's accessibility API to test the built application.
Check keyboard navigation, text scaling, status feedback, focus after
navigation, and the behavior of disabled controls. Exercise theme changes
with platform contrast settings and keep visible labels for status values.

## Reading Settings tests

**Linux.** With the release example, install PyGObject, AT-SPI, Xvfb and
xdotool. Launch the test in a separate display and D-Bus session.

```sh
GTK_A11Y=atspi GDK_BACKEND=x11 xvfb-run -a dbus-run-session -- \
  /usr/bin/python3 examples/settings/tests/gtk.py target/release/examples/settings
```

**Windows.** Use an interactive Windows session with the Windows App Runtime
installed.

```powershell
.\examples\settings\tests\windows.ps1 -Executable .\target\release\examples\settings.exe
```

**macOS.** Build the release fixture and the test runner. Approve the runner
under **System Settings → Privacy & Security → Accessibility**, then run the
scenario file. The JSON plan is external to the approved runner.

```sh
examples/settings/macos/build-test-runner.sh
examples/settings/macos/run-test.sh
```

The [example README](https://github.com/deploydash/native-ui#build-the-reading-settings-example)
contains runner setup and usage.
