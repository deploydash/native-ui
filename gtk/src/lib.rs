//! Render a Rust view tree as native GTK4 controls.

mod theme;
pub use theme::ThemeScope;

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
pub use native_ui::Event;
use native_ui::{
    ButtonStyle, CopyValue, Field, Icon, SecretText, Surface, Tab, TextRole, Tone, View,
};

/// Install the renderer's CSS on a GTK display.
pub fn install_styles(display: &gdk::Display) {
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        display,
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

/// Build native widgets and send their events back to the caller.
pub fn render<A: Clone + 'static>(
    node: &View<A>,
    dispatch: impl Fn(Event<A>) + 'static,
) -> gtk::Widget {
    let dispatch: Rc<dyn Fn(Event<A>)> = Rc::new(dispatch);
    render_node(node, &dispatch)
}

pub fn find_focused_action(widget: gtk::Widget) -> Option<String> {
    if widget.has_focus() && widget.is::<gtk::Button>() {
        return Some(widget.widget_name().into());
    }
    widget.focus_child().and_then(find_focused_action)
}

pub fn find_widget(widget: &gtk::Widget, id: &str) -> Option<gtk::Widget> {
    if widget.widget_name() == id {
        return Some(widget.clone());
    }
    let mut next = widget.first_child();
    while let Some(child) = next {
        next = child.next_sibling();
        if let Some(widget) = find_widget(&child, id) {
            return Some(widget);
        }
    }
    None
}

fn render_node<A: Clone + 'static>(node: &View<A>, dispatch: &Rc<dyn Fn(Event<A>)>) -> gtk::Widget {
    match node {
        View::Column { gap, children } => {
            let stack = gtk::Box::new(gtk::Orientation::Vertical, i32::from(*gap));
            for child in children {
                stack.append(&render_node(child, dispatch));
            }
            stack.upcast()
        }
        View::Row {
            gap,
            stretch,
            children,
        } => {
            let row = gtk::Box::new(gtk::Orientation::Horizontal, i32::from(*gap));
            for (index, child) in children.iter().enumerate() {
                let child = render_node(child, dispatch);
                child.set_valign(gtk::Align::Center);
                child.set_hexpand(*stretch == Some(index));
                row.append(&child);
            }
            row.upcast()
        }
        View::Surface { style, content } => {
            let frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
            match style {
                Surface::Card => frame.add_css_class("card"),
                Surface::Ruled => frame.add_css_class("nui-ruled"),
                Surface::ListItem => frame.add_css_class("nui-list-item"),
            }
            if *style == Surface::Card {
                frame.add_css_class("nui-summary-card");
            }
            frame.append(&render_node(content, dispatch));
            frame.upcast()
        }
        View::Scroll { content } => gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .child(&render_node(content, dispatch))
            .build()
            .upcast(),
        View::Text {
            role,
            value,
            id,
            copy,
        } => {
            let heading = matches!(role, TextRole::PageTitle | TextRole::Heading);
            let label = if let Some(id) = id {
                let properties = if heading {
                    r#"<property name="accessible-role">heading</property>"#
                } else {
                    ""
                };
                named_widget::<gtk::Label>("GtkLabel", id, properties)
            } else if heading {
                gtk::Label::builder()
                    .accessible_role(gtk::AccessibleRole::Heading)
                    .build()
            } else {
                gtk::Label::new(None)
            };
            label.set_label(value);
            label.set_xalign(0.0);
            label.set_wrap(true);
            label.set_wrap_mode(gtk::pango::WrapMode::WordChar);
            let class = match role {
                TextRole::PageTitle => "title-1",
                TextRole::Heading => "title-3",
                TextRole::Caption => "caption",
                TextRole::Body => "body",
                TextRole::Value | TextRole::RowTitle => "heading",
                TextRole::RowDetail => "nui-row-detail",
            };
            if heading {
                // GTK exposes heading level via its accessible properties.
                let level = if *role == TextRole::PageTitle { 1 } else { 2 };
                label.update_property(&[gtk::accessible::Property::Level(level)]);
            }
            label.add_css_class(class);
            if let Some(value) = copy {
                label.set_selectable(true);
                copy_menu(&label, std::slice::from_ref(value));
            }
            label.upcast()
        }
        View::Pill {
            label,
            tone,
            checkmark,
            selectable,
            id,
        } => {
            let pill = gtk::Box::new(gtk::Orientation::Horizontal, 4);
            pill.set_halign(gtk::Align::Start);
            pill.set_valign(gtk::Align::Center);
            pill.add_css_class("nui-status-pill");
            pill.add_css_class(match tone {
                Tone::Accent => "accent",
                Tone::Positive => "positive",
                Tone::Warning => "warning",
                Tone::Negative => "negative",
                Tone::Neutral => "neutral",
            });
            if *checkmark {
                pill.append(&decorative_icon("object-select-symbolic"));
            }
            let text = named_widget::<gtk::Label>("GtkLabel", id, "");
            text.set_label(label);
            text.set_wrap(true);
            text.set_selectable(*selectable);
            pill.append(&text);
            pill.upcast()
        }
        View::Icon { icon } => {
            let glyph = decorative_icon(match icon {
                Icon::Terminal => "utilities-terminal-symbolic",
                Icon::Disclosure => "go-next-symbolic",
            });
            glyph.add_css_class(match icon {
                Icon::Terminal => "nui-row-icon",
                Icon::Disclosure => "nui-disclosure",
            });
            glyph.upcast()
        }
        View::Button {
            style,
            label,
            description,
            tooltip,
            id,
            enabled,
            action,
            copy,
            content,
        } => {
            let button = named_widget::<gtk::Button>("GtkButton", id, "");
            button.set_child(Some(&render_node(content, dispatch)));
            button.update_property(&[
                gtk::accessible::Property::Label(label),
                gtk::accessible::Property::Description(description),
            ]);
            button.set_tooltip_text(tooltip.as_deref());
            button.set_sensitive(*enabled);
            match style {
                ButtonStyle::Row => {
                    button.add_css_class("flat");
                    button.add_css_class("nui-detail-row");
                    button.set_hexpand(true);
                }
                ButtonStyle::Standard => button.set_halign(gtk::Align::Start),
                ButtonStyle::Primary => {
                    button.set_halign(gtk::Align::Start);
                    button.add_css_class("suggested-action");
                }
            }
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            button.connect_clicked(move |_| dispatch(Event::Action(action.clone())));
            if !copy.is_empty() {
                copy_menu(&button, copy);
            }
            button.upcast()
        }
        View::Toggle {
            field,
            is_on,
            on_action,
            off_action,
        } => {
            let switch = named_widget::<gtk::Switch>("GtkSwitch", &field.id, "");
            switch.set_active(*is_on);
            switch.set_halign(gtk::Align::Start);
            let dispatch = Rc::clone(dispatch);
            let on_action = on_action.clone();
            let off_action = off_action.clone();
            switch.connect_active_notify(move |switch| {
                let action = if switch.is_active() {
                    &on_action
                } else {
                    &off_action
                };
                dispatch(Event::Action(action.clone()));
            });
            labelled_field(field, &switch)
        }
        View::TextField {
            field,
            value,
            placeholder,
            action,
        } => {
            let entry = named_widget::<gtk::Entry>("GtkEntry", &field.id, "");
            entry.set_placeholder_text(Some(placeholder));
            entry.set_text(value);
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            entry.connect_changed(move |entry| {
                dispatch(Event::TextChanged {
                    action: action.clone(),
                    value: entry.text().into(),
                });
            });
            labelled_field(field, &entry)
        }
        View::Picker {
            field,
            choices,
            selected,
        } => {
            let picker = named_widget::<gtk::DropDown>("GtkDropDown", &field.id, "");
            let labels: Vec<_> = choices.iter().map(|choice| choice.label.as_str()).collect();
            let model = gtk::StringList::new(&labels);
            picker.set_model(Some(&model));
            picker.set_selected(
                selected
                    .filter(|index| *index < choices.len())
                    .and_then(|index| u32::try_from(index).ok())
                    .unwrap_or(gtk::INVALID_LIST_POSITION),
            );
            let dispatch = Rc::clone(dispatch);
            let actions: Vec<_> = choices.iter().map(|choice| choice.action.clone()).collect();
            picker.connect_selected_notify(move |picker| {
                if let Some(action) = actions.get(picker.selected() as usize) {
                    dispatch(Event::Action(action.clone()));
                }
            });
            let widget = labelled_field(field, &picker);
            picker.set_sensitive(field.enabled && !choices.is_empty());
            widget
        }
        View::CheckBox {
            field,
            checked,
            on_action,
            off_action,
        } => {
            let checkbox = named_widget::<gtk::CheckButton>("GtkCheckButton", &field.id, "");
            checkbox.set_label(Some(&field.label));
            checkbox.set_active(*checked);
            describe_field(field, &checkbox);
            let dispatch = Rc::clone(dispatch);
            let on_action = on_action.clone();
            let off_action = off_action.clone();
            checkbox.connect_toggled(move |checkbox| {
                let action = if checkbox.is_active() {
                    &on_action
                } else {
                    &off_action
                };
                dispatch(Event::Action(action.clone()));
            });
            checkbox.upcast()
        }
        View::TextArea {
            field,
            value,
            action,
        } => {
            let editor = named_widget::<gtk::TextView>("GtkTextView", &field.id, "");
            editor.set_wrap_mode(gtk::WrapMode::WordChar);
            let buffer = editor.buffer();
            buffer.set_text(value);
            describe_field(field, &editor);
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            buffer.connect_changed(move |buffer| {
                let (start, end) = buffer.bounds();
                dispatch(Event::TextChanged {
                    action: action.clone(),
                    value: buffer.text(&start, &end, true).into(),
                });
            });
            let scroll = gtk::ScrolledWindow::builder()
                .has_frame(true)
                .min_content_height(90)
                .max_content_height(180)
                .propagate_natural_height(true)
                .child(&editor)
                .build();
            labelled_control(&field.label, &scroll)
        }
        View::SearchField {
            field,
            value,
            placeholder,
            action,
        } => {
            let editor = named_widget::<gtk::SearchEntry>("GtkSearchEntry", &field.id, "");
            editor.set_placeholder_text(Some(placeholder));
            editor.set_text(value);
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            editor.connect_changed(move |editor| {
                dispatch(Event::TextChanged {
                    action: action.clone(),
                    value: editor.text().into(),
                });
            });
            labelled_field(field, &editor)
        }
        View::PasswordField {
            field,
            placeholder,
            action,
        } => {
            let editor = named_widget::<gtk::PasswordEntry>("GtkPasswordEntry", &field.id, "");
            editor.set_property("placeholder-text", placeholder.as_str());
            editor.set_show_peek_icon(false);
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            editor.connect_changed(move |editor| {
                dispatch(Event::SecretChanged {
                    action: action.clone(),
                    value: SecretText::new(editor.text().into()),
                });
            });
            labelled_field(field, &editor)
        }
        View::Slider {
            field,
            range,
            value,
            action,
        } => {
            let slider = named_widget::<gtk::Scale>("GtkScale", &field.id, "");
            slider.set_orientation(gtk::Orientation::Horizontal);
            slider.set_range(f64::from(range.min()), f64::from(range.max()));
            slider.set_increments(f64::from(range.step()), f64::from(range.step()));
            slider.set_digits(0);
            slider.set_draw_value(true);
            slider.set_value(f64::from(range.normalize(*value)));
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            let range = *range;
            slider.connect_value_changed(move |slider| {
                let current = slider.value();
                let Some(value) = range.from_native(current) else {
                    return;
                };
                if current != f64::from(value) {
                    // GTK can land between steps during a pointer drag or an AT-SPI edit.
                    slider.set_value(f64::from(value));
                    return;
                }
                dispatch(Event::NumberChanged {
                    action: action.clone(),
                    value,
                });
            });
            labelled_field(field, &slider)
        }
        View::Stepper {
            field,
            range,
            value,
            action,
        } => {
            let stepper = named_widget::<gtk::SpinButton>("GtkSpinButton", &field.id, "");
            stepper.set_range(f64::from(range.min()), f64::from(range.max()));
            stepper.set_increments(f64::from(range.step()), f64::from(range.step()));
            stepper.set_digits(0);
            stepper.set_numeric(true);
            stepper.set_snap_to_ticks(true);
            stepper.set_value(f64::from(range.normalize(*value)));
            stepper.set_halign(gtk::Align::Start);
            let dispatch = Rc::clone(dispatch);
            let action = action.clone();
            let range = *range;
            stepper.connect_value_changed(move |stepper| {
                if let Some(value) = range.from_native(stepper.value()) {
                    dispatch(Event::NumberChanged {
                        action: action.clone(),
                        value,
                    });
                }
            });
            labelled_field(field, &stepper)
        }
        View::RadioGroup {
            field,
            choices,
            selected,
        } => {
            let group = named_widget::<gtk::Box>(
                "GtkBox",
                &field.id,
                r#"<property name="accessible-role">radio-group</property>"#,
            );
            group.set_orientation(gtk::Orientation::Vertical);
            group.set_spacing(4);
            let mut buttons = Vec::with_capacity(choices.len());
            for choice in choices {
                let button = gtk::CheckButton::builder()
                    .label(&choice.label)
                    .accessible_role(gtk::AccessibleRole::Radio)
                    .build();
                if let Some(first) = buttons.first() {
                    button.set_group(Some(first));
                }
                group.append(&button);
                buttons.push(button);
            }
            if let Some(button) = selected.and_then(|index| buttons.get(index)) {
                button.set_active(true);
            }
            for (button, choice) in buttons.into_iter().zip(choices) {
                let dispatch = Rc::clone(dispatch);
                let action = choice.action.clone();
                button.connect_toggled(move |button| {
                    if button.is_active() {
                        dispatch(Event::Action(action.clone()));
                    }
                });
            }
            let layout = labelled_field(field, &group);
            group.set_sensitive(field.enabled && !choices.is_empty());
            layout
        }
        View::Disclosure {
            id,
            label,
            description,
            expanded,
            expand_action,
            collapse_action,
            content,
        } => {
            let expander = named_widget::<gtk::Expander>("GtkExpander", id, "");
            expander.set_label(Some(label));
            expander.update_property(&[
                gtk::accessible::Property::Label(label),
                gtk::accessible::Property::Description(description),
            ]);
            expander.set_child(Some(&render_node(content, dispatch)));
            expander.set_expanded(*expanded);
            let dispatch = Rc::clone(dispatch);
            let expand_action = expand_action.clone();
            let collapse_action = collapse_action.clone();
            expander.connect_expanded_notify(move |expander| {
                let action = if expander.is_expanded() {
                    &expand_action
                } else {
                    &collapse_action
                };
                dispatch(Event::Action(action.clone()));
            });
            expander.upcast()
        }
        View::SelectionList {
            field,
            items,
            selected,
        } => {
            let list = named_widget::<gtk::ListBox>("GtkListBox", &field.id, "");
            list.set_selection_mode(gtk::SelectionMode::Single);
            for item in items {
                let row = named_widget::<gtk::ListBoxRow>("GtkListBoxRow", &item.id, "");
                row.update_property(&[gtk::accessible::Property::Label(&item.label)]);
                let label = gtk::Label::builder()
                    .label(&item.label)
                    .xalign(0.0)
                    .wrap(true)
                    .margin_top(7)
                    .margin_bottom(7)
                    .margin_start(8)
                    .margin_end(8)
                    .build();
                row.set_child(Some(&label));
                list.append(&row);
                if selected.as_ref() == Some(&item.id) {
                    list.select_row(Some(&row));
                }
            }
            let dispatch = Rc::clone(dispatch);
            let actions: Vec<_> = items.iter().map(|item| item.action.clone()).collect();
            list.connect_row_selected(move |_, row| {
                if let Some(action) = row.and_then(|row| actions.get(row.index() as usize)) {
                    dispatch(Event::Action(action.clone()));
                }
            });
            labelled_field(field, &list)
        }
        View::ActionMenu { field, commands } => {
            let button = named_widget::<gtk::MenuButton>("GtkMenuButton", &field.id, "");
            button.set_label(&field.label);
            button.set_halign(gtk::Align::Start);
            describe_field(field, &button);
            let model = gio::Menu::new();
            let group = gio::SimpleActionGroup::new();
            for (index, item) in commands.iter().enumerate() {
                let name = format!("command-{index}");
                model.append(Some(&item.label), Some(&format!("native-menu.{name}")));
                let command = gio::SimpleAction::new(&name, None);
                if let Some(action) = item.action.clone() {
                    let dispatch = Rc::clone(dispatch);
                    command.connect_activate(move |_, _| dispatch(Event::Action(action.clone())));
                } else {
                    command.set_enabled(false);
                }
                group.add_action(&command);
            }
            button.insert_action_group("native-menu", Some(&group));
            let menu = gtk::PopoverMenu::from_model(Some(&model));
            let labels: Vec<_> = commands.iter().map(|item| item.label.clone()).collect();
            menu.connect_map(move |menu| {
                // GTK's GMenu exposes native item roles but can omit the AT-SPI names.
                label_menu_items(menu.upcast_ref(), &mut labels.iter().map(String::as_str));
            });
            button.set_popover(Some(&menu));
            button.set_sensitive(field.enabled && !commands.is_empty());
            button.upcast()
        }
        View::Tabs {
            id,
            label,
            selected,
            tabs,
        } => {
            let notebook = named_widget::<gtk::Notebook>("GtkNotebook", id, "");
            notebook.update_property(&[gtk::accessible::Property::Label(label)]);
            notebook.set_scrollable(true);
            notebook.set_vexpand(true);
            for tab in tabs {
                let name = named_widget::<gtk::Label>("GtkLabel", &tab.id, "");
                name.set_label(&tab.label);
                notebook.append_page(&render_node(&tab.content, dispatch), Some(&name));
            }
            if let Some(index) =
                Tab::selected_index(tabs, selected).and_then(|index| u32::try_from(index).ok())
                && notebook.current_page() != Some(index)
            {
                notebook.set_current_page(Some(index));
            }
            let dispatch = Rc::clone(dispatch);
            let actions: Vec<_> = tabs.iter().map(|tab| tab.action.clone()).collect();
            notebook.connect_switch_page(move |_, _, index| {
                if let Some(action) = actions.get(index as usize) {
                    dispatch(Event::Action(action.clone()));
                }
            });
            notebook.upcast()
        }
        View::Progress {
            id,
            label,
            percentage,
        } => {
            let indicator: gtk::Widget = if let Some(percent) = percentage {
                let progress = named_widget::<gtk::ProgressBar>("GtkProgressBar", id, "");
                progress.set_fraction(percent.fraction());
                progress.upcast()
            } else {
                let spinner = named_widget::<gtk::Spinner>("GtkSpinner", id, "");
                spinner.set_spinning(true);
                spinner.set_halign(gtk::Align::Start);
                spinner.upcast()
            };
            indicator.update_property(&[gtk::accessible::Property::Label(label)]);
            labelled_control(label, &indicator)
        }
    }
}

fn label_menu_items<'a>(widget: &gtk::Widget, labels: &mut impl Iterator<Item = &'a str>) {
    if widget.accessible_role() == gtk::AccessibleRole::MenuItem {
        if let Some(label) = labels.next() {
            widget.reset_relation(gtk::AccessibleRelation::LabelledBy);
            widget.update_property(&[gtk::accessible::Property::Label(label)]);
        }
        return;
    }

    let mut child = widget.first_child();
    while let Some(widget) = child {
        label_menu_items(&widget, labels);
        child = widget.next_sibling();
    }
}

fn describe_field(field: &Field, widget: &(impl IsA<gtk::Widget> + IsA<gtk::Accessible>)) {
    widget.set_sensitive(field.enabled);
    widget.update_property(&[
        gtk::accessible::Property::Label(&field.label),
        gtk::accessible::Property::Description(&field.description),
    ]);
}

fn labelled_field(
    field: &Field,
    widget: &(impl IsA<gtk::Widget> + IsA<gtk::Accessible>),
) -> gtk::Widget {
    describe_field(field, widget);
    labelled_control(&field.label, widget)
}

fn labelled_control(label: &str, widget: &impl IsA<gtk::Widget>) -> gtk::Widget {
    let layout = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let caption = gtk::Label::builder()
        .label(label)
        .xalign(0.0)
        .wrap(true)
        .build();
    caption.set_mnemonic_widget(Some(widget));
    layout.append(&caption);
    layout.append(widget);
    layout.upcast()
}

fn decorative_icon(name: &str) -> gtk::Image {
    gtk::Image::builder()
        .icon_name(name)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build()
}

fn named_widget<T: IsA<gtk::Widget> + IsA<glib::Object>>(
    class: &str,
    id: &str,
    properties: &str,
) -> T {
    let escaped_id = glib::markup_escape_text(id);
    let builder = gtk::Builder::from_string(&format!(
        "<interface><object class=\"{class}\" id=\"{escaped_id}\">{properties}</object></interface>"
    ));
    let widget: T = builder.object(id).expect("valid native control");
    widget.set_widget_name(id);
    widget
}

fn copy_menu(widget: &impl IsA<gtk::Widget>, values: &[CopyValue]) {
    let values: Rc<[CopyValue]> = Rc::from(values);
    let gesture = gtk::GestureClick::builder()
        .button(gdk::BUTTON_SECONDARY)
        .propagation_phase(gtk::PropagationPhase::Capture)
        .build();
    let pointer_values = Rc::clone(&values);
    gesture.connect_pressed(move |gesture, _, x, y| {
        if let Some(widget) = gesture.widget() {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            show_menu(&widget, &pointer_values, x as i32, y as i32);
        }
    });
    widget.add_controller(gesture);

    let keyboard = gtk::EventControllerKey::builder()
        .propagation_phase(gtk::PropagationPhase::Capture)
        .build();
    keyboard.connect_key_pressed(move |controller, key, _, state| {
        if (key == gdk::Key::Menu
            || key == gdk::Key::F10 && state.contains(gdk::ModifierType::SHIFT_MASK))
            && let Some(widget) = controller.widget()
        {
            show_menu(&widget, &values, 16, widget.height() / 2);
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    widget.add_controller(keyboard);
}

fn show_menu(widget: &gtk::Widget, values: &[CopyValue], x: i32, y: i32) {
    let menu = gtk::Popover::builder()
        .accessible_role(gtk::AccessibleRole::Menu)
        .has_arrow(false)
        .build();
    menu.add_css_class("menu");
    menu.update_property(&[gtk::accessible::Property::Label("Copy values")]);
    let items = gtk::Box::new(gtk::Orientation::Vertical, 0);
    for value in values {
        let name = format!("Copy {}", value.name);
        let label = gtk::Label::builder().label(&name).xalign(0.0).build();
        let item = gtk::Button::builder()
            .accessible_role(gtk::AccessibleRole::MenuItem)
            .child(&label)
            .build();
        item.update_property(&[gtk::accessible::Property::Label(&name)]);
        item.add_css_class("flat");
        let clipboard = widget.clipboard();
        let text = value.value.clone();
        let menu = menu.downgrade();
        item.connect_clicked(move |_| {
            clipboard.set_text(&text);
            if let Some(menu) = menu.upgrade() {
                menu.popdown();
            }
        });
        items.append(&item);
    }
    menu.set_child(Some(&items));
    menu.set_parent(widget);
    menu.set_pointing_to(Some(&gdk::Rectangle::new(x, y, 1, 1)));
    menu.connect_closed(|menu| menu.unparent());
    menu.popup();
    if let Some(first) = items.first_child() {
        first.grab_focus();
    }
}
