use serde::Serialize;

use crate::Tone;

/// An opaque sRGB color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Rgb {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Rgb {
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }
}

/// Colors applied together to keep status text legible against its fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct PillColors {
    pub foreground: Rgb,
    pub background: Rgb,
    pub border: Rgb,
}

/// Optional decoration overrides for one system appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Palette {
    pub accent: Option<PillColors>,
    pub positive: Option<PillColors>,
    pub warning: Option<PillColors>,
    pub negative: Option<PillColors>,
    pub neutral: Option<PillColors>,
    pub card_border: Option<Rgb>,
}

impl Palette {
    pub const SYSTEM: Self = Self {
        accent: None,
        positive: None,
        warning: None,
        negative: None,
        neutral: None,
        card_border: None,
    };

    pub const fn pill(self, tone: Tone) -> Option<PillColors> {
        match tone {
            Tone::Accent => self.accent,
            Tone::Positive => self.positive,
            Tone::Warning => self.warning,
            Tone::Negative => self.negative,
            Tone::Neutral => self.neutral,
        }
    }
}

/// App-supplied decorations. Unspecified colors use renderer defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Theme {
    pub light: Palette,
    pub dark: Palette,
}

impl Theme {
    pub const SYSTEM: Self = Self {
        light: Palette::SYSTEM,
        dark: Palette::SYSTEM,
    };

    /// High contrast uses the platform's own colors.
    pub const fn palette(self, dark: bool, high_contrast: bool) -> Palette {
        if high_contrast {
            Palette::SYSTEM
        } else if dark {
            self.dark
        } else {
            self.light
        }
    }
}
