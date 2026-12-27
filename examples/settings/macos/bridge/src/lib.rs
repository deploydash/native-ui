use std::sync::{Arc, Mutex};

use native_ui::{Event, SecretText};
use native_ui_macos::Snapshot;
use native_ui_settings_example::{Action, Settings};

uniffi::setup_scaffolding!();

#[derive(uniffi::Object)]
pub struct SettingsSnapshot(Snapshot<Action>);

#[uniffi::export]
impl SettingsSnapshot {
    pub fn bytes(&self) -> Vec<u8> {
        self.0.json().to_vec()
    }
}

#[derive(uniffi::Object)]
pub struct ReadingSession(Mutex<Settings>);

#[uniffi::export]
impl ReadingSession {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self(Mutex::new(Settings::default())))
    }

    pub fn snapshot(&self) -> Option<Arc<SettingsSnapshot>> {
        let view = self.0.lock().ok()?.view();
        let snapshot = Snapshot::new(view).ok()?;
        Some(Arc::new(SettingsSnapshot(snapshot)))
    }

    pub fn activate(&self, snapshot: Arc<SettingsSnapshot>, token: u64) -> bool {
        self.update(&snapshot, token, Event::Action)
    }

    pub fn edit(&self, snapshot: Arc<SettingsSnapshot>, token: u64, value: String) -> bool {
        self.update(&snapshot, token, |action| Event::TextChanged {
            action,
            value,
        })
    }

    pub fn edit_number(&self, snapshot: Arc<SettingsSnapshot>, token: u64, value: i32) -> bool {
        self.update(&snapshot, token, |action| Event::NumberChanged {
            action,
            value,
        })
    }

    pub fn edit_secret(&self, snapshot: Arc<SettingsSnapshot>, token: u64, value: String) -> bool {
        let value = SecretText::new(value);
        self.update(&snapshot, token, |action| Event::SecretChanged {
            action,
            value,
        })
    }
}

impl ReadingSession {
    fn update(
        &self,
        snapshot: &SettingsSnapshot,
        token: u64,
        event: impl FnOnce(Action) -> Event<Action>,
    ) -> bool {
        let Some(&action) = snapshot.0.action(token) else {
            return false;
        };
        self.0
            .lock()
            .is_ok_and(|mut settings| settings.apply(event(action)))
    }
}
