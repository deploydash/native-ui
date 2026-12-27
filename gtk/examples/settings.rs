use std::{cell::RefCell, rc::Rc};

use adw::prelude::*;
use gtk::{gdk, glib};
use native_ui_gtk::{Event, find_widget, install_styles, render};
use native_ui_settings_example::{Action, PROFILE_LIST, SAVE_SETTINGS, Settings};

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id("org.nativeui.settings")
        .build();
    app.connect_activate(|app| {
        if let Some(window) = app.active_window() {
            window.present();
            return;
        }
        install_styles(&gdk::Display::default().expect("GTK display"));
        let content = adw::ToolbarView::new();
        content.add_top_bar(&adw::HeaderBar::new());
        let window = adw::ApplicationWindow::builder()
            .application(app)
            .default_width(590)
            .default_height(680)
            .title("Reading Settings")
            .content(&content)
            .build();
        content.set_content(Some(&settings_content()));
        window.present();
    });
    app.run()
}

fn settings_content() -> gtk::Box {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 16);
    root.set_margin_top(24);
    root.set_margin_bottom(24);
    root.set_margin_start(24);
    root.set_margin_end(24);

    let summary = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let ui = SettingsUi {
        state: Rc::new(RefCell::new(Settings::default())),
        root: root.downgrade(),
        summary: summary.downgrade(),
    };
    let state = ui.state.borrow();
    root.append(&render(&state.title(), |_| {}));
    root.append(&render(&state.pages(), ui.dispatch()));
    root.append(&render(&state.save_button(), ui.dispatch()));
    update_summary(&summary, &state);
    root.append(&summary);
    root
}

#[derive(Clone)]
struct SettingsUi {
    state: Rc<RefCell<Settings>>,
    root: glib::WeakRef<gtk::Box>,
    summary: glib::WeakRef<gtk::Box>,
}

impl SettingsUi {
    fn dispatch(&self) -> impl Fn(Event<Action>) + 'static {
        let ui = self.clone();
        move |event| ui.apply(event)
    }

    fn apply(&self, event: Event<Action>) {
        let (Some(root), Some(summary)) = (self.root.upgrade(), self.summary.upgrade()) else {
            return;
        };
        let search_changed = matches!(
            &event,
            Event::TextChanged {
                action: Action::SearchProfiles,
                ..
            }
        );
        let mut state = self.state.borrow_mut();
        if !state.apply(event) {
            return;
        }
        if let Some(save) = find_widget(root.upcast_ref(), SAVE_SETTINGS) {
            save.set_sensitive(state.can_save());
        }
        if search_changed
            && let Some(wrapper) =
                find_widget(root.upcast_ref(), PROFILE_LIST).and_then(|list| list.parent())
            && let Some(parent) = wrapper.parent().and_downcast::<gtk::Box>()
        {
            // Replace the results while keeping the native search editor and its focus.
            let results = render(&state.profile_list(), self.dispatch());
            parent.insert_child_after(&results, wrapper.prev_sibling().as_ref());
            parent.remove(&wrapper);
        }
        update_summary(&summary, &state);
    }
}

fn update_summary(summary: &gtk::Box, state: &Settings) {
    if let Some(child) = summary.first_child() {
        summary.remove(&child);
    }
    summary.append(&render(&state.summary(), |_| {}));
}
