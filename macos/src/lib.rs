//! Encode a native UI tree for the SwiftUI renderer and map its action tokens
//! back to the caller's Rust action type.

use native_ui::{Theme, View};

/// Encode an app's theme for SwiftUI's window environment.
pub fn theme_json(theme: &Theme) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(theme)
}

/// An immutable view snapshot. Action tokens are local to the snapshot that
/// produced them, so keep that snapshot alive while SwiftUI displays its view.
pub struct Snapshot<A> {
    json: Vec<u8>,
    actions: Vec<A>,
}

impl<A> Snapshot<A> {
    pub fn new(view: View<A>) -> Result<Self, serde_json::Error> {
        let mut actions = Vec::new();
        let view = view.map_actions(&mut |action| {
            let token = actions.len() as u64;
            actions.push(action);
            token
        });
        Ok(Self {
            json: serde_json::to_vec(&view)?,
            actions,
        })
    }

    pub fn json(&self) -> &[u8] {
        &self.json
    }

    pub fn action(&self, token: u64) -> Option<&A> {
        self.actions.get(usize::try_from(token).ok()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use native_ui::{ButtonStyle, Choice, Field, ListOption, MenuCommand, TextRole};

    #[test]
    fn maps_actions_from_their_own_snapshot() {
        let button = |value: String| View::Button {
            style: ButtonStyle::Standard,
            label: value.clone(),
            description: String::new(),
            tooltip: None,
            id: format!("Example.{value}"),
            enabled: true,
            action: value.clone(),
            copy: vec![],
            content: Box::new(View::text(TextRole::Body, value)),
        };
        let snapshot = Snapshot::new(View::column(
            0,
            [button("first".to_owned()), button("second".to_owned())],
        ))
        .unwrap();
        let json: serde_json::Value = serde_json::from_slice(snapshot.json()).unwrap();

        let token = json["children"][1]["action"].as_u64().unwrap();
        assert_eq!(snapshot.action(token).map(String::as_str), Some("second"));
        assert_eq!(snapshot.action(u64::MAX), None);
    }

    #[test]
    fn maps_form_actions_and_preserves_app_supplied_labels() {
        let mut name = Field::new("Example.Name", "Profile name");
        name.description = "Shown in the reading pane.".into();
        let snapshot = Snapshot::new(View::column(
            0,
            [
                View::TextField {
                    field: name,
                    value: "Reader".into(),
                    placeholder: "Name this profile".into(),
                    action: "edit-name",
                },
                View::Toggle {
                    field: Field::new("Example.Wrap", "Line wrapping"),
                    is_on: false,
                    on_action: "wrap",
                    off_action: "unwrap",
                },
                View::Picker {
                    field: Field::new("Example.Density", "Page density"),
                    choices: vec![Choice {
                        label: "Compact".into(),
                        action: "compact",
                    }],
                    selected: None,
                },
            ],
        ))
        .unwrap();
        let json: serde_json::Value = serde_json::from_slice(snapshot.json()).unwrap();
        let controls = &json["children"];
        assert_eq!(controls[0]["field"]["id"], "Example.Name");
        assert_eq!(controls[0]["field"]["label"], "Profile name");
        assert_eq!(
            controls[0]["field"]["description"],
            "Shown in the reading pane."
        );
        assert_eq!(
            snapshot.action(controls[0]["action"].as_u64().unwrap()),
            Some(&"edit-name")
        );
        assert_eq!(
            snapshot.action(controls[1]["on_action"].as_u64().unwrap()),
            Some(&"wrap")
        );
        assert_eq!(
            snapshot.action(controls[1]["off_action"].as_u64().unwrap()),
            Some(&"unwrap")
        );
        assert_eq!(
            snapshot.action(controls[2]["choices"][0]["action"].as_u64().unwrap()),
            Some(&"compact")
        );
    }

    #[test]
    fn keeps_list_identity_and_disables_menu_commands_without_allocating_a_token() {
        let snapshot = Snapshot::new(View::column(
            0,
            [
                View::SelectionList {
                    field: Field::new("List", "Profiles"),
                    items: vec![ListOption {
                        id: "Profile.Research".into(),
                        label: "Research".into(),
                        action: "select-profile",
                    }],
                    selected: Some("Profile.Research".into()),
                },
                View::ActionMenu {
                    field: Field::new("Menu", "Profile actions"),
                    commands: vec![
                        MenuCommand {
                            id: "Menu.Import".into(),
                            label: "Import".into(),
                            action: None,
                        },
                        MenuCommand {
                            id: "Menu.Help".into(),
                            label: "Help".into(),
                            action: Some("open-help"),
                        },
                    ],
                },
            ],
        ))
        .unwrap();
        let json: serde_json::Value = serde_json::from_slice(snapshot.json()).unwrap();
        let list = &json["children"][0];
        assert_eq!(list["selected"], list["items"][0]["id"]);
        assert_eq!(
            snapshot.action(list["items"][0]["action"].as_u64().unwrap()),
            Some(&"select-profile")
        );
        let commands = &json["children"][1]["commands"];
        assert!(commands[0]["action"].is_null());
        assert_eq!(
            snapshot.action(commands[1]["action"].as_u64().unwrap()),
            Some(&"open-help")
        );
        assert_eq!(snapshot.action(2), None);
    }
}
