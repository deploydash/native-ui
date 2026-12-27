//! Toolkit-neutral component primitives. Renderers own native widgets and focus.

use serde::Serialize;
use std::fmt;
use zeroize::Zeroizing;

mod theme;
pub use theme::{Palette, PillColors, Rgb, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Accent,
    Positive,
    Warning,
    Negative,
    Neutral,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TextRole {
    PageTitle,
    Heading,
    Caption,
    Value,
    Body,
    RowTitle,
    RowDetail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    Terminal,
    Disclosure,
}

/// Visual grouping applied to content by the native renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    Card,
    Ruled,
    ListItem,
}

/// Native button presentation. Both styles preserve button semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonStyle {
    Standard,
    Primary,
    Row,
}

/// Application actions and the text supplied by a native editor.
#[derive(Clone, Debug)]
pub enum Event<A> {
    Action(A),
    TextChanged { action: A, value: String },
    NumberChanged { action: A, value: i32 },
    SecretChanged { action: A, value: SecretText },
}

/// A password edit whose Rust buffer is cleared on drop and redacted in Debug.
#[derive(Clone)]
pub struct SecretText(Zeroizing<String>);

impl SecretText {
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    /// Borrow the secret for an application operation such as authentication.
    pub fn expose(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Debug for SecretText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretText([redacted])")
    }
}

/// Whole-number bounds and step shared by sliders and steppers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct IntegerRange {
    min: i32,
    max: i32,
    step: u32,
}

impl IntegerRange {
    /// Both endpoints must be reachable with complete steps.
    pub const fn new(min: i32, max: i32, step: u32) -> Option<Self> {
        let span = max as i64 - min as i64;
        if span <= 0 || step == 0 || span % step as i64 != 0 {
            return None;
        }
        Some(Self { min, max, step })
    }

    pub const fn min(self) -> i32 {
        self.min
    }
    pub const fn max(self) -> i32 {
        self.max
    }
    pub const fn step(self) -> u32 {
        self.step
    }

    pub fn normalize(self, value: i32) -> i32 {
        let step = i64::from(self.step);
        let min = i64::from(self.min);
        let offset = i64::from(value.clamp(self.min, self.max)) - min;
        (min + ((offset + step / 2) / step) * step) as i32
    }

    pub fn from_native(self, value: f64) -> Option<i32> {
        if !value.is_finite() {
            return None;
        }
        let min = f64::from(self.min);
        let step = f64::from(self.step);
        let offset = value.clamp(min, f64::from(self.max)) - min;
        Some((min + (offset / step).round() * step) as i32)
    }
}

/// Metadata common to interactive form controls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Field {
    /// Stable identity supplied by the app for accessibility and automation.
    pub id: String,
    /// The app's visible label, also used as the native control's accessible name.
    pub label: String,
    /// Supplementary guidance for assistive technology.
    pub description: String,
    /// Whether the user can change this control.
    pub enabled: bool,
}

impl Field {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: String::new(),
            enabled: true,
        }
    }
}

/// A visible choice and the action selected with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Choice<A> {
    pub label: String,
    pub action: A,
}

/// A named item in a native single-selection list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ListOption<A> {
    pub id: String,
    pub label: String,
    pub action: A,
}

/// A command in a native menu. A missing action disables the command.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MenuCommand<A> {
    pub id: String,
    pub label: String,
    pub action: Option<A>,
}

/// A native tab, keyed and named by the app.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Tab<A> {
    pub id: String,
    pub label: String,
    pub action: A,
    pub content: View<A>,
}

impl<A> Tab<A> {
    pub fn selected_index(tabs: &[Self], selected: &str) -> Option<usize> {
        tabs.iter()
            .position(|tab| tab.id == selected)
            .or_else(|| (!tabs.is_empty()).then_some(0))
    }
}

/// A bounded progress value expressed as a whole percentage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Percent(u8);

impl Percent {
    /// Clamp a whole percentage to the native progress range.
    pub const fn new(percent: u8) -> Self {
        Self(if percent > 100 { 100 } else { percent })
    }

    pub const fn value(self) -> u8 {
        self.0
    }

    pub fn fraction(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

/// Clipboard command label and exact payload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CopyValue {
    /// Name of the copied item, such as “job ID” in “Copy job ID”.
    pub name: String,
    /// Text placed on the native clipboard.
    pub value: String,
}

impl CopyValue {
    pub fn new(name: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
        }
    }
}

/// Toolkit-neutral UI tree whose controls emit actions of type `A`.
///
/// Render each node using the corresponding native control or layout
/// container. The renderer owns platform styling, focus, and clipboard access.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum View<A> {
    Column {
        gap: u8,
        children: Vec<Self>,
    },
    Row {
        gap: u8,
        /// Zero-based index of the child that takes the remaining width.
        stretch: Option<usize>,
        children: Vec<Self>,
    },
    Surface {
        style: Surface,
        content: Box<Self>,
    },
    Scroll {
        content: Box<Self>,
    },
    Text {
        role: TextRole,
        value: String,
        /// Stable identifier for platform accessibility and automation.
        id: Option<String>,
        /// Selectable text with a native copy command when supplied.
        copy: Option<CopyValue>,
    },
    /// A visible status label with a semantic color tone and optional checkmark.
    Pill {
        label: String,
        tone: Tone,
        checkmark: bool,
        selectable: bool,
        id: String,
    },
    /// Decorative glyph. Its enclosing control supplies any action and name.
    Icon {
        icon: Icon,
    },
    /// One native button, regardless of the visual complexity of its content.
    Button {
        style: ButtonStyle,
        /// Accessible name for the button.
        label: String,
        /// Additional accessible context for the action.
        description: String,
        tooltip: Option<String>,
        id: String,
        enabled: bool,
        action: A,
        copy: Vec<CopyValue>,
        content: Box<Self>,
    },
    /// Binary setting presented as a native switch.
    Toggle {
        field: Field,
        is_on: bool,
        on_action: A,
        off_action: A,
    },
    CheckBox {
        field: Field,
        checked: bool,
        on_action: A,
        off_action: A,
    },
    /// Single-line editor. Changes emit the field action and its current text.
    TextField {
        field: Field,
        value: String,
        placeholder: String,
        action: A,
    },
    SearchField {
        field: Field,
        value: String,
        placeholder: String,
        action: A,
    },
    TextArea {
        field: Field,
        value: String,
        action: A,
    },
    /// The native password editor owns its draft, which stays out of snapshots.
    PasswordField {
        field: Field,
        placeholder: String,
        action: A,
    },
    Slider {
        field: Field,
        range: IntegerRange,
        value: i32,
        action: A,
    },
    Stepper {
        field: Field,
        range: IntegerRange,
        value: i32,
        action: A,
    },
    /// Single-choice selector. The selection is a zero-based index into the choices.
    Picker {
        field: Field,
        choices: Vec<Choice<A>>,
        selected: Option<usize>,
    },
    RadioGroup {
        field: Field,
        choices: Vec<Choice<A>>,
        selected: Option<usize>,
    },
    /// A single-selection list. Item IDs stay stable when items are filtered.
    SelectionList {
        field: Field,
        items: Vec<ListOption<A>>,
        selected: Option<String>,
    },
    /// A native menu button that invokes commands.
    ActionMenu {
        field: Field,
        commands: Vec<MenuCommand<A>>,
    },
    /// Native expandable group with app-owned expansion state.
    Disclosure {
        id: String,
        label: String,
        description: String,
        expanded: bool,
        expand_action: A,
        collapse_action: A,
        content: Box<Self>,
    },
    /// Native tab control. Selection uses IDs so it survives reordering.
    Tabs {
        id: String,
        label: String,
        selected: String,
        tabs: Vec<Tab<A>>,
    },
    /// Native progress indicator. An unknown percentage represents indeterminate progress.
    Progress {
        id: String,
        label: String,
        percentage: Option<Percent>,
    },
}

impl<A> View<A> {
    /// Transform the actions while keeping the view and its native semantics.
    pub fn map_actions<B>(self, map: &mut impl FnMut(A) -> B) -> View<B> {
        match self {
            Self::Column { gap, children } => View::column(
                gap,
                children.into_iter().map(|child| child.map_actions(map)),
            ),
            Self::Row {
                gap,
                stretch,
                children,
            } => View::row(
                gap,
                stretch,
                children.into_iter().map(|child| child.map_actions(map)),
            ),
            Self::Surface { style, content } => View::surface(style, content.map_actions(map)),
            Self::Scroll { content } => View::Scroll {
                content: Box::new(content.map_actions(map)),
            },
            Self::Text {
                role,
                value,
                id,
                copy,
            } => View::Text {
                role,
                value,
                id,
                copy,
            },
            Self::Pill {
                label,
                tone,
                checkmark,
                selectable,
                id,
            } => View::Pill {
                label,
                tone,
                checkmark,
                selectable,
                id,
            },
            Self::Icon { icon } => View::Icon { icon },
            Self::Button {
                style,
                label,
                description,
                tooltip,
                id,
                enabled,
                action,
                copy,
                content,
            } => View::Button {
                style,
                label,
                description,
                tooltip,
                id,
                enabled,
                action: map(action),
                copy,
                content: Box::new(content.map_actions(map)),
            },
            Self::Toggle {
                field,
                is_on,
                on_action,
                off_action,
            } => View::Toggle {
                field,
                is_on,
                on_action: map(on_action),
                off_action: map(off_action),
            },
            Self::CheckBox {
                field,
                checked,
                on_action,
                off_action,
            } => View::CheckBox {
                field,
                checked,
                on_action: map(on_action),
                off_action: map(off_action),
            },
            Self::TextField {
                field,
                value,
                placeholder,
                action,
            } => View::TextField {
                field,
                value,
                placeholder,
                action: map(action),
            },
            Self::SearchField {
                field,
                value,
                placeholder,
                action,
            } => View::SearchField {
                field,
                value,
                placeholder,
                action: map(action),
            },
            Self::TextArea {
                field,
                value,
                action,
            } => View::TextArea {
                field,
                value,
                action: map(action),
            },
            Self::PasswordField {
                field,
                placeholder,
                action,
            } => View::PasswordField {
                field,
                placeholder,
                action: map(action),
            },
            Self::Slider {
                field,
                range,
                value,
                action,
            } => View::Slider {
                field,
                range,
                value,
                action: map(action),
            },
            Self::Stepper {
                field,
                range,
                value,
                action,
            } => View::Stepper {
                field,
                range,
                value,
                action: map(action),
            },
            Self::Picker {
                field,
                choices,
                selected,
            } => View::Picker {
                field,
                choices: choices
                    .into_iter()
                    .map(|choice| Choice {
                        label: choice.label,
                        action: map(choice.action),
                    })
                    .collect(),
                selected,
            },
            Self::RadioGroup {
                field,
                choices,
                selected,
            } => View::RadioGroup {
                field,
                choices: choices
                    .into_iter()
                    .map(|choice| Choice {
                        label: choice.label,
                        action: map(choice.action),
                    })
                    .collect(),
                selected,
            },
            Self::SelectionList {
                field,
                items,
                selected,
            } => View::SelectionList {
                field,
                items: items
                    .into_iter()
                    .map(|item| ListOption {
                        id: item.id,
                        label: item.label,
                        action: map(item.action),
                    })
                    .collect(),
                selected,
            },
            Self::ActionMenu { field, commands } => View::ActionMenu {
                field,
                commands: commands
                    .into_iter()
                    .map(|command| MenuCommand {
                        id: command.id,
                        label: command.label,
                        action: command.action.map(&mut *map),
                    })
                    .collect(),
            },
            Self::Disclosure {
                id,
                label,
                description,
                expanded,
                expand_action,
                collapse_action,
                content,
            } => View::Disclosure {
                id,
                label,
                description,
                expanded,
                expand_action: map(expand_action),
                collapse_action: map(collapse_action),
                content: Box::new(content.map_actions(map)),
            },
            Self::Tabs {
                id,
                label,
                selected,
                tabs,
            } => View::Tabs {
                id,
                label,
                selected,
                tabs: tabs
                    .into_iter()
                    .map(|tab| Tab {
                        id: tab.id,
                        label: tab.label,
                        action: map(tab.action),
                        content: tab.content.map_actions(map),
                    })
                    .collect(),
            },
            Self::Progress {
                id,
                label,
                percentage,
            } => View::Progress {
                id,
                label,
                percentage,
            },
        }
    }

    pub fn column(gap: u8, children: impl IntoIterator<Item = Self>) -> Self {
        Self::Column {
            gap,
            children: children.into_iter().collect(),
        }
    }

    pub fn row(gap: u8, stretch: Option<usize>, children: impl IntoIterator<Item = Self>) -> Self {
        Self::Row {
            gap,
            stretch,
            children: children.into_iter().collect(),
        }
    }

    pub fn surface(style: Surface, content: Self) -> Self {
        Self::Surface {
            style,
            content: Box::new(content),
        }
    }

    pub fn text(role: TextRole, value: impl Into<String>) -> Self {
        Self::Text {
            role,
            value: value.into(),
            id: None,
            copy: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_ranges_clamp_and_snap_without_double_rounding() {
        assert!(IntegerRange::new(10, 10, 1).is_none());
        assert!(IntegerRange::new(10, 0, 1).is_none());
        assert!(IntegerRange::new(0, 10, 0).is_none());
        assert!(IntegerRange::new(0, 10, 3).is_none());

        let range = IntegerRange::new(12, 24, 2).unwrap();
        assert_eq!(range.from_native(16.9), Some(16));
        assert_eq!(range.from_native(17.0), Some(18));
        assert_eq!(range.from_native(25.0), Some(24));
        assert_eq!(range.from_native(f64::INFINITY), None);
        assert_eq!(range.from_native(f64::NAN), None);
        assert_eq!(range.normalize(0), 12);
        assert_eq!(range.normalize(23), 24);
    }

    #[test]
    fn secret_events_redact_debug_output() {
        let event = Event::SecretChanged {
            action: "edit",
            value: SecretText::new("sample sensitive value".into()),
        };
        assert_eq!(
            format!("{event:?}"),
            "SecretChanged { action: \"edit\", value: SecretText([redacted]) }"
        );
    }
}
