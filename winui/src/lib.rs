//! Render a Rust view tree as native WinUI 3 controls through Windows Reactor.

mod accessibility;
mod components;
mod renderer;

pub use accessibility::AccessibilityPreferences;
pub use components::*;
pub use native_ui::Event;
pub use renderer::{CopyMenu, Renderer};

use native_ui::CopyValue;
use windows::ApplicationModel::DataTransfer::{Clipboard, DataPackage};
use windows::core::HSTRING;
use windows_reactor::{Key, Menu, MenuItem};

/// Build a native context menu that copies values to the Windows clipboard.
pub fn clipboard_menu(values: &[CopyValue]) -> Menu {
    let items: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(index, value)| MenuItem::item(index.to_string(), format!("Copy {}", value.name)))
        .collect();
    let values = values.to_vec();
    Menu::new(items, move |key: Key| {
        if let Some(value) = key
            .as_str()
            .and_then(|index| index.parse::<usize>().ok())
            .and_then(|index| values.get(index))
        {
            let _ = copy_text(&value.value);
        }
    })
}

pub fn copy_text(text: &str) -> windows::core::Result<()> {
    let package = DataPackage::new()?;
    package.SetText(&HSTRING::from(text))?;
    Clipboard::SetContent(&package)?;
    Clipboard::Flush()
}
