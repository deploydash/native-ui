use std::fmt::Write;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use gtk::prelude::*;
use gtk::{gdk, glib};
use native_ui::{Palette, Rgb, Theme, Tone};

/// Applies a theme under one GTK root and follows libadwaita appearance changes.
#[must_use = "keep the scope alive while its root is displayed"]
pub struct ThemeScope {
    display: gdk::Display,
    root: glib::WeakRef<gtk::Widget>,
    style: adw::StyleManager,
    signals: [Option<glib::SignalHandlerId>; 2],
    css: gtk::CssProvider,
    class: Rc<str>,
}

impl ThemeScope {
    /// Install scoped overrides. Install the base renderer styles as usual.
    pub fn new(root: &impl IsA<gtk::Widget>, theme: Theme) -> Self {
        static NEXT_SCOPE: AtomicU64 = AtomicU64::new(0);

        let class: Rc<str> =
            format!("nui-theme-{}", NEXT_SCOPE.fetch_add(1, Ordering::Relaxed)).into();
        let display = root.display();
        let style = adw::StyleManager::for_display(&display);
        let css = gtk::CssProvider::new();
        let refresh = {
            let css = css.clone();
            let class = Rc::clone(&class);
            move |style: &adw::StyleManager| {
                let palette = theme.palette(style.is_dark(), style.is_high_contrast());
                css.load_from_string(&stylesheet(&class, palette));
            }
        };
        refresh(&style);
        let dark_changed = style.connect_dark_notify(refresh.clone());
        let contrast_changed = style.connect_high_contrast_notify(refresh);
        root.add_css_class(&class);
        gtk::style_context_add_provider_for_display(
            &display,
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
        );
        Self {
            display,
            root: root.as_ref().downgrade(),
            style,
            signals: [Some(dark_changed), Some(contrast_changed)],
            css,
            class,
        }
    }
}

impl Drop for ThemeScope {
    fn drop(&mut self) {
        for signal in self.signals.iter_mut().filter_map(Option::take) {
            self.style.disconnect(signal);
        }
        gtk::style_context_remove_provider_for_display(&self.display, &self.css);
        if let Some(root) = self.root.upgrade() {
            root.remove_css_class(&self.class);
        }
    }
}

fn stylesheet(class: &str, palette: Palette) -> String {
    let mut css = String::new();
    for (name, tone) in [
        ("accent", Tone::Accent),
        ("positive", Tone::Positive),
        ("warning", Tone::Warning),
        ("negative", Tone::Negative),
        ("neutral", Tone::Neutral),
    ] {
        if let Some(pill) = palette.pill(tone) {
            let _ = writeln!(
                css,
                ".{class} .nui-status-pill.{name} {{ color: {}; background: {}; border-color: {}; }}",
                hex(pill.foreground),
                hex(pill.background),
                hex(pill.border)
            );
        }
    }
    if let Some(border) = palette.card_border {
        let _ = writeln!(
            css,
            ".{class} .nui-summary-card {{ border: 1px solid {}; }}",
            hex(border)
        );
    }
    if let Some(accent) = palette.accent {
        let _ = writeln!(
            css,
            ".{class} .nui-row-icon {{ background: {}; }}",
            hex(accent.background)
        );
    }
    css
}

fn hex(color: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
}
