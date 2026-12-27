#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use native_ui_settings_example::{Action, Settings};
use native_ui_winui::{AccessibilityPreferences, Appearance, Event, Renderer, with_appearance};
use windows_reactor::*;

#[derive(Clone)]
enum Message {
    Setting(Event<Action>),
    Scheme(ColorScheme),
    Accessibility(AccessibilityPreferences),
}

struct SettingsApp {
    settings: Settings,
    scheme: ColorScheme,
    accessibility: AccessibilityPreferences,
}

impl Component for SettingsApp {
    type Input = ();
    type Message = Message;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self {
            settings: Settings::default(),
            scheme: ColorScheme::default(),
            accessibility: AccessibilityPreferences::read(),
        }
    }

    fn update(&mut self, message: Message, _: &ComponentContext<Self>) {
        match message {
            Message::Setting(event) => {
                self.settings.apply(event);
            }
            Message::Scheme(scheme) => self.scheme = scheme,
            Message::Accessibility(accessibility) => self.accessibility = accessibility,
        }
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        context.window_title("Reading Settings");
        context.window_visuals(WindowVisuals::new().client_size(650.0, 690.0));
        context.on_color_scheme(context.callback(Message::Scheme));
        AccessibilityPreferences::observe(context, Message::Accessibility);
        let renderer = Renderer {
            compact: self.accessibility.large_text,
            narrow: true,
            dispatch: context.callback(Message::Setting),
            copy_menu: None,
            focus_target: None,
        };
        let view = Grid::new()
            .rows([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .row_spacing(12.0)
            .children((
                renderer.render(&self.settings.title()),
                Border::new()
                    .grid_column(0)
                    .grid_row(1)
                    .content(renderer.render(&self.settings.pages())),
                Border::new()
                    .grid_column(0)
                    .grid_row(2)
                    .content(renderer.render(&self.settings.footer())),
            ));
        with_appearance(
            Appearance {
                scheme: self.scheme,
                high_contrast: self.accessibility.high_contrast,
                large_text: self.accessibility.large_text,
                compact: self.accessibility.large_text,
            },
            Border::new()
                .padding(Thickness::uniform(24.0))
                .content(view)
                .into(),
        )
    }
}

fn main() {
    if let Err(error) = App::run_component::<SettingsApp>(()) {
        eprintln!("Could not open Reading Settings: {error}");
        std::process::exit(1);
    }
}
