//! WinUI implementation of the shared UI primitives.

use crate::components::Card;
use crate::{
    ROW_MIN_HEIGHT, StatusPill, Tone, clipboard_menu, row_chevron, row_detail, row_icon,
    row_padding, row_title,
};
use native_ui::{
    ButtonStyle as SharedButtonStyle, CopyValue, Event, Icon, SecretText, Surface, Tab, TextRole,
    View as Node,
};
use windows_reactor::*;

pub type CopyMenu<'a> = dyn Fn(&[CopyValue]) -> Menu + 'a;

pub struct Renderer<'a, A> {
    pub compact: bool,
    pub narrow: bool,
    pub dispatch: Callback<Event<A>>,
    pub copy_menu: Option<&'a CopyMenu<'a>>,
    pub focus_target: Option<(&'a str, &'a ElementRef<Button>)>,
}

impl<A: Clone + 'static> Renderer<'_, A> {
    pub fn render(&self, node: &Node<A>) -> View {
        match node {
            Node::Column { gap, children } => StackPanel::new()
                .spacing(f64::from(*gap))
                .children(self.children(children))
                .into(),
            Node::Row {
                gap,
                stretch,
                children,
            } => {
                if let Some(stretch) = stretch {
                    let columns = (0..children.len()).map(|column| {
                        if column == *stretch {
                            GridLength::STAR
                        } else {
                            GridLength::Auto
                        }
                    });
                    Grid::new()
                        .columns(columns.collect::<Vec<_>>())
                        .column_spacing(f64::from(*gap))
                        .children(
                            children
                                .iter()
                                .enumerate()
                                .map(|(column, child)| {
                                    Border::new()
                                        .grid_column(column as i32)
                                        .vertical_alignment(VerticalAlignment::Center)
                                        .content(self.render(child))
                                        .into()
                                })
                                .collect::<Vec<View>>(),
                        )
                        .into()
                } else {
                    horizontal(self.children(children))
                        .spacing(f64::from(*gap))
                        .into()
                }
            }
            Node::Surface { style, content } => {
                let content = self.render(content);
                match style {
                    Surface::Card => View::component::<Card>((content, self.narrow)),
                    Surface::Ruled => Border::new()
                        .content(content)
                        .border_brush(Tone::Slate.wash(52))
                        .border_thickness(Thickness::new(0.0, 1.0, 0.0, 1.0))
                        .into(),
                    Surface::ListItem => Border::new()
                        .content(content)
                        .min_height(ROW_MIN_HEIGHT)
                        .padding(row_padding(self.compact))
                        .into(),
                }
            }
            Node::Scroll { content } => ScrollViewer::new()
                .vertical_scroll_bar_visibility(ScrollBarVisibility::Auto)
                .content(self.render(content))
                .into(),
            Node::Text {
                role,
                value,
                id,
                copy,
            } => {
                let text = match role {
                    TextRole::PageTitle => heading(value, 34.0)
                        .automation_heading_level(AutomationHeadingLevel::Level1),
                    TextRole::Heading => heading(value, 22.0)
                        .automation_heading_level(AutomationHeadingLevel::Level2)
                        .vertical_alignment(VerticalAlignment::Center),
                    TextRole::Caption => muted(value),
                    TextRole::Value => heading(value, 16.0),
                    TextRole::Body => app_detail_text(value),
                    TextRole::RowTitle => row_title(value),
                    TextRole::RowDetail => row_detail(value),
                };
                let text = if let Some(id) = id {
                    text.automation_id(id)
                } else {
                    text
                };
                if let Some(copy) = copy {
                    text.is_text_selection_enabled(true)
                        .menu(self.menu(std::slice::from_ref(copy)))
                } else {
                    text.into()
                }
            }
            Node::Pill {
                label,
                tone,
                checkmark,
                selectable,
                id,
            } => StatusPill::new(label, (*tone).into())
                .checkmark(*checkmark)
                .selectable(*selectable)
                .automation_id(id)
                .into(),
            Node::Icon {
                icon: Icon::Terminal,
            } => row_icon(Symbol::DockBottom, Tone::Accent),
            Node::Icon {
                icon: Icon::Disclosure,
            } => row_chevron(),
            Node::Button {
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
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                let button = Button::new()
                    .automation_id(id)
                    .automation_name(label)
                    .automation_help_text(description)
                    .is_enabled(*enabled)
                    .content(self.render(content))
                    .on_click(move || dispatch.call(Event::Action(action.clone())));
                let button = match style {
                    SharedButtonStyle::Standard => button,
                    SharedButtonStyle::Primary => button.style(ButtonStyle::Accent),
                    SharedButtonStyle::Row => button
                        .style(ButtonStyle::Subtle)
                        .min_width(0.0)
                        .min_height(ROW_MIN_HEIGHT)
                        .horizontal_alignment(HorizontalAlignment::Stretch)
                        .horizontal_content_alignment(HorizontalAlignment::Stretch)
                        .padding(row_padding(self.compact)),
                };
                let button = match self.focus_target {
                    Some((target, reference)) if target == id => button.element_ref(reference),
                    _ => button,
                };
                let view: View = if let Some(tooltip) = tooltip {
                    button.tooltip(tooltip.as_str())
                } else {
                    button.into()
                };
                if copy.is_empty() {
                    view
                } else {
                    Border::new().content(view).menu(self.menu(copy))
                }
            }
            Node::Toggle {
                field,
                is_on,
                on_action,
                off_action,
            } => {
                let dispatch = self.dispatch.clone();
                let on_action = on_action.clone();
                let off_action = off_action.clone();
                ToggleSwitch::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .is_on(*is_on)
                    .on_toggled(move |on| {
                        let action = if on { &on_action } else { &off_action };
                        dispatch.call(Event::Action(action.clone()));
                    })
                    .into()
            }
            Node::TextField {
                field,
                value,
                placeholder,
                action,
            } => {
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                TextBox::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .placeholder_text(placeholder)
                    .text(value)
                    .on_text_changed(move |value: std::rc::Rc<str>| {
                        dispatch.call(Event::TextChanged {
                            action: action.clone(),
                            value: value.to_string(),
                        });
                    })
                    .into()
            }
            Node::Picker {
                field,
                choices,
                selected,
            } => {
                let dispatch = self.dispatch.clone();
                let actions: Vec<_> = choices.iter().map(|choice| choice.action.clone()).collect();
                ComboBox::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled && !choices.is_empty())
                    .items_source(choices.iter().map(|choice| choice.label.as_str()))
                    .selected_index(selected.filter(|index| *index < choices.len()))
                    .on_selection_changed(move |index: Option<usize>| {
                        if let Some(action) = index.and_then(|index| actions.get(index)) {
                            dispatch.call(Event::Action(action.clone()));
                        }
                    })
                    .into()
            }
            Node::SearchField {
                field,
                value,
                placeholder,
                action,
            } => {
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                AutoSuggestBox::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .placeholder_text(placeholder)
                    .query_icon(Symbol::Find)
                    .text(value)
                    .on_text_changed(move |value: std::rc::Rc<str>| {
                        dispatch.call(Event::TextChanged {
                            action: action.clone(),
                            value: value.to_string(),
                        });
                    })
                    .into()
            }
            Node::CheckBox {
                field,
                checked,
                on_action,
                off_action,
            } => {
                let dispatch = self.dispatch.clone();
                let on_action = on_action.clone();
                let off_action = off_action.clone();
                CheckBox::new()
                    .content(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .is_checked(*checked)
                    .on_is_checked_changed(move |value: Option<bool>| {
                        if let Some(checked) = value {
                            dispatch.call(Event::Action(if checked {
                                on_action.clone()
                            } else {
                                off_action.clone()
                            }));
                        }
                    })
                    .into()
            }
            Node::TextArea {
                field,
                value,
                action,
            } => {
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                TextBox::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .accepts_return(true)
                    .text_wrapping(TextWrapping::Wrap)
                    .min_height(94.0)
                    .text(value.replace('\n', "\r"))
                    .on_text_changed(move |value: std::rc::Rc<str>| {
                        dispatch.call(Event::TextChanged {
                            action: action.clone(),
                            value: value.replace("\r\n", "\n").replace('\r', "\n"),
                        });
                    })
                    .into()
            }
            Node::PasswordField {
                field,
                placeholder,
                action,
            } => {
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                PasswordBox::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .password_reveal_mode(PasswordRevealMode::Hidden)
                    .placeholder_text(placeholder)
                    .on_password_changed(move |value: std::rc::Rc<str>| {
                        dispatch.call(Event::SecretChanged {
                            action: action.clone(),
                            value: SecretText::new(value.to_string()),
                        });
                    })
                    .into()
            }
            Node::Slider {
                field,
                range,
                value,
                action,
            } => {
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                let range = *range;
                Slider::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .minimum(f64::from(range.min()))
                    .maximum(f64::from(range.max()))
                    .step_frequency(f64::from(range.step()))
                    .value(f64::from(range.normalize(*value)))
                    .on_value_changed(move |value| {
                        if let Some(value) = range.from_native(value) {
                            dispatch.call(Event::NumberChanged {
                                action: action.clone(),
                                value,
                            });
                        }
                    })
                    .into()
            }
            Node::Stepper {
                field,
                range,
                value,
                action,
            } => {
                let dispatch = self.dispatch.clone();
                let action = action.clone();
                let range = *range;
                NumberBox::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .minimum(f64::from(range.min()))
                    .maximum(f64::from(range.max()))
                    .small_change(f64::from(range.step()))
                    .value(f64::from(range.normalize(*value)))
                    .spin_button_placement_mode(NumberBoxSpinButtonPlacementMode::Inline)
                    .on_value_changed(move |value: Option<f64>| {
                        if let Some(value) = value.and_then(|value| range.from_native(value)) {
                            dispatch.call(Event::NumberChanged {
                                action: action.clone(),
                                value,
                            });
                        }
                    })
                    .into()
            }
            Node::RadioGroup {
                field,
                choices,
                selected,
            } => {
                let dispatch = self.dispatch.clone();
                let actions: Vec<_> = choices.iter().map(|choice| choice.action.clone()).collect();
                RadioButtons::new()
                    .header(
                        TextBlock::new()
                            .text(&field.label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled && !choices.is_empty())
                    .items_source(choices.iter().map(|choice| choice.label.as_str()))
                    .selected_index(selected.filter(|index| *index < choices.len()))
                    .on_selection_changed(move |index: Option<usize>| {
                        if let Some(action) = index.and_then(|index| actions.get(index)) {
                            dispatch.call(Event::Action(action.clone()));
                        }
                    })
                    .into()
            }
            Node::Disclosure {
                id,
                label,
                description,
                expanded,
                expand_action,
                collapse_action,
                content,
            } => {
                let dispatch = self.dispatch.clone();
                let expand_action = expand_action.clone();
                let collapse_action = collapse_action.clone();
                Expander::new()
                    .header(
                        TextBlock::new()
                            .text(label)
                            .text_wrapping(TextWrapping::Wrap),
                    )
                    .automation_id(id)
                    .automation_name(label)
                    .automation_help_text(description)
                    .is_expanded(*expanded)
                    .horizontal_content_alignment(HorizontalAlignment::Stretch)
                    .content(self.render(content))
                    .on_is_expanded_changed(move |expanded| {
                        let action = if expanded {
                            &expand_action
                        } else {
                            &collapse_action
                        };
                        dispatch.call(Event::Action(action.clone()));
                    })
                    .into()
            }
            Node::SelectionList {
                field,
                items,
                selected,
            } => {
                let dispatch = self.dispatch.clone();
                let actions: Vec<_> = items.iter().map(|item| item.action.clone()).collect();
                let selected = items
                    .iter()
                    .position(|item| Some(&item.id) == selected.as_ref());
                ListView::new()
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled)
                    .selection_mode(ListViewSelectionMode::Single)
                    .selected_index(selected)
                    .items(items.iter().map(|item| {
                        DataItem::new(item.id.as_str(), &item.label).content(
                            TextBlock::new()
                                .text(&item.label)
                                .automation_id(&item.id)
                                .text_wrapping(TextWrapping::Wrap),
                        )
                    }))
                    .on_selection_changed(move |index: Option<usize>| {
                        if let Some(action) = index.and_then(|index| actions.get(index)) {
                            dispatch.call(Event::Action(action.clone()));
                        }
                    })
                    .into()
            }
            Node::ActionMenu { field, commands } => {
                let dispatch = self.dispatch.clone();
                let actions: Vec<_> = commands
                    .iter()
                    .filter_map(|command| Some((command.id.clone(), command.action.clone()?)))
                    .collect();
                let items = commands.iter().map(|command| {
                    if command.action.is_some() {
                        MenuItem::item(command.id.as_str(), command.label.as_str())
                    } else {
                        MenuItem::disabled(command.id.as_str(), command.label.as_str())
                    }
                });
                DropDownButton::new()
                    .automation_id(&field.id)
                    .automation_name(&field.label)
                    .automation_help_text(&field.description)
                    .is_enabled(field.enabled && !commands.is_empty())
                    .horizontal_alignment(HorizontalAlignment::Left)
                    .content(field.label.as_str())
                    .menu(Menu::new(items, move |key: Key| {
                        if let Some((_, action)) =
                            actions.iter().find(|(id, _)| key.as_str() == Some(id))
                        {
                            dispatch.call(Event::Action(action.clone()));
                        }
                    }))
            }
            Node::Tabs {
                id,
                label,
                selected,
                tabs,
            } => {
                let dispatch = self.dispatch.clone();
                let actions: Vec<_> = tabs.iter().map(|tab| tab.action.clone()).collect();
                TabView::new()
                    .automation_id(id)
                    .automation_name(label)
                    .can_reorder_tabs(false)
                    .is_add_tab_button_visible(false)
                    .selected_index(Tab::selected_index(tabs, selected))
                    .keyed_tab_items(tabs.iter().map(|tab| {
                        KeyedView::new(
                            tab.id.as_str(),
                            TabViewItem::new()
                                .automation_id(&tab.id)
                                .automation_name(&tab.label)
                                .header(&tab.label)
                                .is_closable(false)
                                .content(self.render(&tab.content)),
                        )
                    }))
                    .on_selection_changed(move |index: Option<usize>| {
                        if let Some(action) = index.and_then(|index| actions.get(index)) {
                            dispatch.call(Event::Action(action.clone()));
                        }
                    })
                    .into()
            }
            Node::Progress {
                id,
                label,
                percentage,
            } => StackPanel::new()
                .spacing(6.0)
                .children((
                    TextBlock::new()
                        .text(label)
                        .text_wrapping(TextWrapping::Wrap),
                    ProgressBar::new()
                        .automation_id(id)
                        .automation_name(label)
                        .maximum(100.0)
                        .value(percentage.map_or(0.0, |percent| f64::from(percent.value())))
                        .is_indeterminate(percentage.is_none()),
                ))
                .into(),
        }
    }

    fn menu(&self, values: &[CopyValue]) -> Menu {
        self.copy_menu
            .map_or_else(|| clipboard_menu(values), |menu| menu(values))
    }

    fn children(&self, children: &[Node<A>]) -> Vec<View> {
        children.iter().map(|child| self.render(child)).collect()
    }
}

fn heading(text: impl AsRef<str>, size: f64) -> TextBlock {
    let line_height = match size {
        14.0 => 20.0,
        20.0 => 28.0,
        28.0 => 36.0,
        34.0 => 41.0,
        40.0 => 49.0,
        _ => size + 8.0,
    };
    TextBlock::new()
        .text(text)
        .font_family(if size >= 24.0 {
            "Segoe UI Variable Display"
        } else {
            "Segoe UI Variable Text"
        })
        .font_size(size)
        .line_height(line_height)
        .font_weight(FontWeight::SEMI_BOLD)
        .text_wrapping(TextWrapping::Wrap)
}

fn muted(text: impl AsRef<str>) -> TextBlock {
    TextBlock::new()
        .text(text)
        .font_size(12.0)
        .line_height(16.0)
        .opacity(0.84)
        .text_wrapping(TextWrapping::Wrap)
}

fn horizontal(children: impl IntoViews) -> StackPanel {
    StackPanel::new()
        .orientation(Orientation::Horizontal)
        .spacing(8.0)
        .children(children)
}

fn app_detail_text(text: impl AsRef<str>) -> TextBlock {
    muted(text).font_size(15.0).line_height(22.0)
}
