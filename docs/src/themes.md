# App themes

Set the app's palette once at the window root. A `Theme` carries light and
dark palettes with optional overrides for pill text, fill, and border, card
borders, and the accent fill behind operation icons. Use `Theme::SYSTEM`
as a starting point. The renderer uses its defaults for roles you leave
unspecified and follows system high contrast.

```rust
use native_ui::{Palette, PillColors, Rgb, Theme};

const APP_THEME: Theme = Theme {
    light: Palette {
        positive: Some(PillColors {
            foreground: Rgb::new(19, 75, 64),
            background: Rgb::new(221, 243, 238),
            border: Rgb::new(74, 128, 111),
        }),
        ..Palette::SYSTEM
    },
    ..Theme::SYSTEM
};
```

Here the light palette customizes all `Tone::Positive` pills. Supply a matching
dark override when the design calls for one.

- WinUI accepts the theme through `with_theme` alongside `with_appearance`.
- GTK accepts it through `ThemeScope::new`. Keep the scope alive with the
  window or root widget.
- On SwiftUI, encode the Rust theme with `theme_json`, decode it as
  `NativeTheme`, and apply it with `.nativeUITheme` on the window content.

Pair foreground and fill colors that keep text readable. Check the named
states in light, dark, and high contrast on each platform.
