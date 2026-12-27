//! Product-neutral settings screens shared by all three native examples.

use native_ui::{
    ButtonStyle, Choice, Event, Field, IntegerRange, ListOption, MenuCommand, Percent, Surface,
    Tab, TextRole, View,
};

pub const READING_TAB: &str = "Settings.Tab.Reading";
pub const ADVANCED_TAB: &str = "Settings.Tab.Advanced";
pub const PROFILES_TAB: &str = "Settings.Tab.Profiles";
pub const LINE_WRAPPING: &str = "Settings.LineWrapping";
pub const PROFILE_NAME: &str = "Settings.ProfileName";
pub const PAGE_DENSITY: &str = "Settings.PageDensity";
pub const SAVE_SETTINGS: &str = "Settings.Save";
pub const SAVED_PROFILE: &str = "Settings.SavedProfile";
pub const SAVED_FIELDS: &str = "Settings.SavedFields";
pub const ADVANCED_SAVED: &str = "Settings.AdvancedSaved";
pub const HIGHLIGHT_LINE: &str = "Settings.HighlightLine";
pub const FONT_SIZE: &str = "Settings.FontSize";
pub const PARAGRAPH_SPACING: &str = "Settings.ParagraphSpacing";
pub const ALIGNMENT: &str = "Settings.Alignment";
pub const DETAILS: &str = "Settings.Details";
pub const NOTES: &str = "Settings.Notes";
pub const SAMPLE_PASSPHRASE: &str = "Settings.SamplePassphrase";
pub const PASSPHRASE_STATUS: &str = "Settings.PassphraseStatus";
pub const PROFILE_SEARCH: &str = "Settings.ProfileSearch";
pub const PROFILE_LIST: &str = "Settings.ProfileList";
pub const PROFILE_ACTIONS: &str = "Settings.ProfileActions";

const FONT_RANGE: IntegerRange = IntegerRange::new(12, 24, 2).unwrap();
const SPACING_RANGE: IntegerRange = IntegerRange::new(0, 16, 2).unwrap();

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Reading,
    Advanced,
    Profiles,
}

impl Section {
    fn id(self) -> &'static str {
        match self {
            Self::Reading => READING_TAB,
            Self::Advanced => ADVANCED_TAB,
            Self::Profiles => PROFILES_TAB,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    pub id: &'static str,
    pub label: &'static str,
}

const PROFILES: [Profile; 3] = [
    Profile {
        id: "Settings.Profile.Evening",
        label: "Evening Reader",
    },
    Profile {
        id: "Settings.Profile.Research",
        label: "Research Notes",
    },
    Profile {
        id: "Settings.Profile.Weekend",
        label: "Weekend Reading",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Comfortable,
    Compact,
}

impl Density {
    const OPTIONS: [Self; 2] = [Self::Comfortable, Self::Compact];
    fn label(self) -> &'static str {
        match self {
            Self::Comfortable => "Comfortable",
            Self::Compact => "Compact",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Centered,
}

impl Alignment {
    const OPTIONS: [Self; 2] = [Self::Left, Self::Centered];
    fn label(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Centered => "Centered",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Action {
    ShowSection(Section),
    SetLineWrapping(bool),
    EditName,
    SetDensity(Density),
    SetHighlight(bool),
    ChangeFontSize,
    ChangeSpacing,
    SetAlignment(Alignment),
    SetDetails(bool),
    EditNotes,
    EditPassphrase,
    SearchProfiles,
    SelectProfile(Profile),
    ShowProfileHelp,
    Save,
}

#[derive(Clone, PartialEq, Eq)]
struct Preferences {
    wrap: bool,
    name: String,
    density: Density,
    highlight: bool,
    font_size: i32,
    spacing: i32,
    alignment: Alignment,
    notes: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            wrap: false,
            name: "Reader".into(),
            density: Density::Comfortable,
            highlight: false,
            font_size: 16,
            spacing: 4,
            alignment: Alignment::Left,
            notes: String::new(),
        }
    }
}

#[derive(Default)]
pub struct Settings {
    draft: Preferences,
    saved: Preferences,
    section: Section,
    details_expanded: bool,
    has_passphrase: bool,
    search: String,
    selected_profile: Option<Profile>,
    profile_help: bool,
}

impl Settings {
    pub fn apply(&mut self, event: Event<Action>) -> bool {
        match event {
            Event::Action(Action::ShowSection(section)) => {
                set_if_changed(&mut self.section, section)
            }
            Event::Action(Action::SetLineWrapping(wrap)) => {
                set_if_changed(&mut self.draft.wrap, wrap)
            }
            Event::TextChanged {
                action: Action::EditName,
                value,
            } => set_if_changed(&mut self.draft.name, value),
            Event::Action(Action::SetDensity(density)) => {
                set_if_changed(&mut self.draft.density, density)
            }
            Event::Action(Action::SetHighlight(highlight)) => {
                set_if_changed(&mut self.draft.highlight, highlight)
            }
            Event::NumberChanged {
                action: Action::ChangeFontSize,
                value,
            } => set_if_changed(&mut self.draft.font_size, FONT_RANGE.normalize(value)),
            Event::NumberChanged {
                action: Action::ChangeSpacing,
                value,
            } => set_if_changed(&mut self.draft.spacing, SPACING_RANGE.normalize(value)),
            Event::Action(Action::SetAlignment(alignment)) => {
                set_if_changed(&mut self.draft.alignment, alignment)
            }
            Event::Action(Action::SetDetails(open)) => {
                set_if_changed(&mut self.details_expanded, open)
            }
            Event::TextChanged {
                action: Action::EditNotes,
                value,
            } => set_if_changed(&mut self.draft.notes, value),
            Event::SecretChanged {
                action: Action::EditPassphrase,
                value,
            } => set_if_changed(&mut self.has_passphrase, !value.expose().is_empty()),
            Event::TextChanged {
                action: Action::SearchProfiles,
                value,
            } => set_if_changed(&mut self.search, value),
            Event::Action(Action::SelectProfile(profile)) => {
                set_if_changed(&mut self.selected_profile, Some(profile))
            }
            Event::Action(Action::ShowProfileHelp) => set_if_changed(&mut self.profile_help, true),
            Event::Action(Action::Save) if self.can_save() => {
                self.saved = self.draft.clone();
                true
            }
            _ => false,
        }
    }

    pub fn can_save(&self) -> bool {
        !self.draft.name.trim().is_empty() && self.draft != self.saved
    }

    pub fn view(&self) -> View<Action> {
        View::column(12, [self.title(), self.pages(), self.footer()])
    }

    pub fn title(&self) -> View<Action> {
        View::text(TextRole::PageTitle, "Reading settings")
    }

    pub fn pages(&self) -> View<Action> {
        View::Tabs {
            id: "Settings.Pages".into(),
            label: "Settings sections".into(),
            selected: self.section.id().into(),
            tabs: [
                (Section::Reading, "Reading", self.form()),
                (Section::Advanced, "Advanced", self.advanced_form()),
                (Section::Profiles, "Profiles", self.profiles_form()),
            ]
            .into_iter()
            .map(|(section, label, content)| Tab {
                id: section.id().into(),
                label: label.into(),
                action: Action::ShowSection(section),
                content: View::Scroll {
                    content: Box::new(content),
                },
            })
            .collect(),
        }
    }

    fn matching_profiles(&self) -> impl Iterator<Item = Profile> + use<> {
        let query = self.search.trim().to_lowercase();
        PROFILES
            .into_iter()
            .filter(move |profile| profile.label.to_lowercase().contains(&query))
    }

    pub fn profile_list(&self) -> View<Action> {
        View::SelectionList {
            field: Field::new(PROFILE_LIST, "Reading profiles"),
            items: self
                .matching_profiles()
                .map(|profile| ListOption {
                    id: profile.id.into(),
                    label: profile.label.into(),
                    action: Action::SelectProfile(profile),
                })
                .collect(),
            selected: self.selected_profile.map(|profile| profile.id.into()),
        }
    }

    fn profiles_form(&self) -> View<Action> {
        View::surface(
            Surface::Card,
            View::column(
                12,
                [
                    View::SearchField {
                        field: Field::new(PROFILE_SEARCH, "Search profiles"),
                        value: self.search.clone(),
                        placeholder: "Filter by profile name".into(),
                        action: Action::SearchProfiles,
                    },
                    self.profile_list(),
                    View::ActionMenu {
                        field: Field::new(PROFILE_ACTIONS, "Profile actions"),
                        commands: vec![
                            MenuCommand {
                                id: "Settings.Profile.Help".into(),
                                label: "Show profile help".into(),
                                action: Some(Action::ShowProfileHelp),
                            },
                            MenuCommand {
                                id: "Settings.Profile.Import".into(),
                                label: "Import profile".into(),
                                action: None,
                            },
                        ],
                    },
                ],
            ),
        )
    }

    // ANCHOR: reading-pane
    pub fn form(&self) -> View<Action> {
        View::surface(
            Surface::Card,
            View::column(
                14,
                [
                    View::text(TextRole::Heading, "Reading pane"),
                    View::TextField {
                        field: Field::new(PROFILE_NAME, "Profile name"),
                        value: self.draft.name.clone(),
                        placeholder: "Name this profile".into(),
                        action: Action::EditName,
                    },
                    View::Toggle {
                        field: Field::new(LINE_WRAPPING, "Line wrapping"),
                        is_on: self.draft.wrap,
                        on_action: Action::SetLineWrapping(true),
                        off_action: Action::SetLineWrapping(false),
                    },
                    View::Picker {
                        field: Field::new(PAGE_DENSITY, "Page density"),
                        choices: Density::OPTIONS
                            .into_iter()
                            .map(|density| Choice {
                                label: density.label().into(),
                                action: Action::SetDensity(density),
                            })
                            .collect(),
                        selected: Density::OPTIONS
                            .iter()
                            .position(|option| *option == self.draft.density),
                    },
                ],
            ),
        )
    }
    // ANCHOR_END: reading-pane

    pub fn advanced_form(&self) -> View<Action> {
        View::surface(Surface::Card, View::column(12, [
            View::CheckBox {
                field: Field::new(HIGHLIGHT_LINE, "Highlight the current line"),
                checked: self.draft.highlight,
                on_action: Action::SetHighlight(true),
                off_action: Action::SetHighlight(false),
            },
            View::Slider {
                field: Field::new(FONT_SIZE, "Text size"),
                range: FONT_RANGE,
                value: self.draft.font_size,
                action: Action::ChangeFontSize,
            },
            View::Stepper {
                field: Field::new(PARAGRAPH_SPACING, "Paragraph spacing"),
                range: SPACING_RANGE,
                value: self.draft.spacing,
                action: Action::ChangeSpacing,
            },
            View::RadioGroup {
                field: Field::new(ALIGNMENT, "Text alignment"),
                choices: Alignment::OPTIONS.into_iter().map(|alignment| Choice {
                    label: alignment.label().into(),
                    action: Action::SetAlignment(alignment),
                }).collect(),
                selected: Alignment::OPTIONS.iter().position(|option| *option == self.draft.alignment),
            },
            View::Disclosure {
                id: DETAILS.into(),
                label: "Preview details".into(),
                description: "Show the example notes and password editors.".into(),
                expanded: self.details_expanded,
                expand_action: Action::SetDetails(true),
                collapse_action: Action::SetDetails(false),
                content: Box::new(View::column(10, [
                    View::TextArea {
                        field: Field::new(NOTES, "Reading notes"),
                        value: self.draft.notes.clone(),
                        action: Action::EditNotes,
                    },
                    View::PasswordField {
                        field: Field {
                            description: "Use sample text. The preview records only whether anything was entered.".into(),
                            ..Field::new(SAMPLE_PASSPHRASE, "Sample passphrase")
                        },
                        placeholder: "Enter sample text".into(),
                        action: Action::EditPassphrase,
                    },
                ])),
            },
        ]))
    }

    pub fn footer(&self) -> View<Action> {
        View::column(8, [self.save_button(), self.summary()])
    }

    pub fn save_button(&self) -> View<Action> {
        View::Button {
            style: ButtonStyle::Primary,
            label: "Save settings".into(),
            description: "Apply changes to the reading profile.".into(),
            tooltip: None,
            id: SAVE_SETTINGS.into(),
            enabled: self.can_save(),
            action: Action::Save,
            copy: vec![],
            content: Box::new(View::text(TextRole::Value, "Save settings")),
        }
    }

    pub fn summary(&self) -> View<Action> {
        let fields = [
            self.draft.wrap == self.saved.wrap,
            self.draft.name == self.saved.name,
            self.draft.density == self.saved.density,
            self.draft.highlight == self.saved.highlight,
            self.draft.font_size == self.saved.font_size,
            self.draft.spacing == self.saved.spacing,
            self.draft.alignment == self.saved.alignment,
            self.draft.notes == self.saved.notes,
        ];
        let unchanged = fields.iter().filter(|matches| **matches).count();
        let wrap = if self.saved.wrap { "on" } else { "off" };
        let mut summary = vec![View::Text {
            role: TextRole::Body,
            value: format!(
                "{} · {} · Line wrapping {wrap}",
                self.saved.name,
                self.saved.density.label()
            ),
            id: Some(SAVED_PROFILE.into()),
            copy: None,
        }];
        if self.section == Section::Advanced {
            let highlight = if self.saved.highlight { "on" } else { "off" };
            summary.push(View::Text {
                role: TextRole::Body,
                value: format!(
                    "{} pt · {} px · {} · Highlight {highlight} · {} note lines",
                    self.saved.font_size,
                    self.saved.spacing,
                    self.saved.alignment.label(),
                    self.saved.notes.lines().count()
                ),
                id: Some(ADVANCED_SAVED.into()),
                copy: None,
            });
            summary.push(View::Text {
                role: TextRole::Caption,
                value: if self.has_passphrase {
                    "Sample passphrase entered"
                } else {
                    "Sample passphrase empty"
                }
                .into(),
                id: Some(PASSPHRASE_STATUS.into()),
                copy: None,
            });
        }
        if self.section == Section::Profiles {
            let matches = self.matching_profiles().count();
            summary.push(View::Text {
                role: TextRole::Body,
                value: match matches {
                    0 => "No matching profiles".into(),
                    1 => "1 matching profile".into(),
                    count => format!("{count} matching profiles"),
                },
                id: Some("Settings.ProfileMatches".into()),
                copy: None,
            });
            summary.push(View::Text {
                role: TextRole::Body,
                value: self.selected_profile.map_or_else(
                    || "No profile selected".into(),
                    |profile| format!("Selected profile: {}", profile.label),
                ),
                id: Some("Settings.ProfileSelection".into()),
                copy: None,
            });
            if self.profile_help {
                summary.push(View::Text {
                    role: TextRole::Caption,
                    value: "Choose a profile to preview its reading preferences.".into(),
                    id: Some("Settings.ProfileHelp".into()),
                    copy: None,
                });
            }
        }
        summary.push(View::Progress {
            id: SAVED_FIELDS.into(),
            label: "Saved fields".into(),
            percentage: Some(Percent::new((unchanged * 100 / fields.len()) as u8)),
        });
        View::column(6, summary)
    }
}

fn set_if_changed<T: PartialEq>(current: &mut T, next: T) -> bool {
    if *current == next {
        return false;
    }
    *current = next;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_ui::SecretText;

    fn percentage(settings: &Settings) -> u8 {
        let View::Column { children, .. } = settings.summary() else {
            panic!("expected summary");
        };
        let View::Progress {
            percentage: Some(percent),
            ..
        } = children.last().unwrap()
        else {
            panic!("expected determinate progress");
        };
        percent.value()
    }

    #[test]
    fn edits_update_progress_and_save_the_same_draft() {
        let mut settings = Settings::default();
        assert_eq!(percentage(&settings), 100);
        assert!(!settings.can_save());
        assert!(settings.apply(Event::TextChanged {
            action: Action::EditName,
            value: "River Reader".into()
        }));
        assert_eq!(percentage(&settings), 87);
        assert!(settings.apply(Event::Action(Action::SetLineWrapping(true))));
        assert_eq!(percentage(&settings), 75);
        assert!(settings.apply(Event::Action(Action::SetDensity(Density::Compact))));
        assert_eq!(percentage(&settings), 62);
        assert!(settings.apply(Event::Action(Action::Save)));
        assert_eq!(percentage(&settings), 100);
        assert!(!settings.can_save());
        assert!(settings.saved.wrap);
        assert!(settings.saved.density == Density::Compact);
        assert_eq!(settings.saved.name, "River Reader");
    }

    #[test]
    fn empty_profile_names_cannot_be_saved() {
        let mut settings = Settings::default();
        assert!(settings.apply(Event::TextChanged {
            action: Action::EditName,
            value: " ".into()
        }));
        assert!(!settings.apply(Event::Action(Action::Save)));
        assert_eq!(settings.saved.name, "Reader");
    }

    #[test]
    fn password_edits_never_become_saved_preferences() {
        let mut settings = Settings::default();
        assert!(settings.apply(Event::SecretChanged {
            action: Action::EditPassphrase,
            value: SecretText::new("demo input".into()),
        }));
        assert!(settings.has_passphrase);
        assert!(!settings.can_save());
        assert_eq!(percentage(&settings), 100);
        assert!(settings.apply(Event::SecretChanged {
            action: Action::EditPassphrase,
            value: SecretText::new(String::new()),
        }));
        assert!(!settings.has_passphrase);
    }
}
