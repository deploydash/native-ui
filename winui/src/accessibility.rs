use windows::{
    Foundation::TypedEventHandler,
    UI::ViewManagement::{AccessibilitySettings, UISettings},
};
use windows_reactor::{Component, ViewContext};

#[derive(Clone, Copy, Default)]
pub struct AccessibilityPreferences {
    pub high_contrast: bool,
    pub large_text: bool,
}

impl AccessibilityPreferences {
    pub fn read() -> Self {
        Self {
            high_contrast: AccessibilitySettings::new()
                .and_then(|settings| settings.HighContrast())
                .unwrap_or_default(),
            large_text: UISettings::new()
                .and_then(|settings| settings.TextScaleFactor())
                .is_ok_and(|scale| scale >= 1.4),
        }
    }

    pub fn observe<C: Component>(context: &mut ViewContext<C>, to_message: fn(Self) -> C::Message) {
        let completion = context.completion();
        context.use_effect("system accessibility preferences", (), move || {
            let contrast = AccessibilitySettings::new().ok().and_then(|settings| {
                let changed = completion.clone();
                let handler = TypedEventHandler::new(move |_, _| {
                    _ = changed
                        .clone()
                        .complete_with(move || to_message(Self::read()));
                    Ok(())
                });
                let token = settings.HighContrastChanged(&handler).ok()?;
                Some((settings, token))
            });
            let ui_settings = UISettings::new().ok().map(|settings| {
                let changed = completion.clone();
                let handler = TypedEventHandler::new(move |_, _| {
                    _ = changed
                        .clone()
                        .complete_with(move || to_message(Self::read()));
                    Ok(())
                });
                let scale_token = settings.TextScaleFactorChanged(&handler).ok();
                let color_token = settings.ColorValuesChanged(&handler).ok();
                (settings, scale_token, color_token)
            });
            _ = completion.complete_with(move || to_message(Self::read()));
            Some(Box::new(move || {
                if let Some((settings, token)) = contrast {
                    _ = settings.RemoveHighContrastChanged(token);
                }
                if let Some((settings, scale_token, color_token)) = ui_settings {
                    if let Some(token) = scale_token {
                        _ = settings.RemoveTextScaleFactorChanged(token);
                    }
                    if let Some(token) = color_token {
                        _ = settings.RemoveColorValuesChanged(token);
                    }
                }
            }))
        });
    }
}
