use std::sync::LazyLock;

use native_ui::{Palette, Rgb, Theme};
use windows_reactor::*;

const CHEVRON_SIZE: f64 = 44.0;
pub const ROW_MIN_HEIGHT: f64 = 74.0;

pub fn row_padding(compact: bool) -> Thickness {
    Thickness::xy(if compact { 8.0 } else { 12.0 }, 11.0)
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Appearance {
    pub scheme: ColorScheme,
    pub high_contrast: bool,
    pub large_text: bool,
    pub compact: bool,
}

pub static APPEARANCE: LazyLock<Context<Appearance>> =
    LazyLock::new(|| Context::new(Appearance::default()));

pub fn with_appearance(appearance: Appearance, view: View) -> View {
    provide(&APPEARANCE, appearance, view)
}

static THEME: LazyLock<Context<Theme>> = LazyLock::new(|| Context::new(Theme::SYSTEM));

/// Apply a caller's theme to the shared primitives below this view.
pub fn with_theme(theme: Theme, view: View) -> View {
    provide(&THEME, theme, view)
}

fn palette<C: Component>(context: &mut ViewContext<C>, appearance: Appearance) -> Palette {
    context.use_context(&THEME).palette(
        appearance.scheme == ColorScheme::Dark,
        appearance.high_contrast,
    )
}

fn brush(color: Rgb) -> Brush {
    Color::rgb(color.red, color.green, color.blue).into()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Accent,
    Green,
    Amber,
    Red,
    Slate,
}

impl From<native_ui::Tone> for Tone {
    fn from(tone: native_ui::Tone) -> Self {
        match tone {
            native_ui::Tone::Accent => Self::Accent,
            native_ui::Tone::Positive => Self::Green,
            native_ui::Tone::Warning => Self::Amber,
            native_ui::Tone::Negative => Self::Red,
            native_ui::Tone::Neutral => Self::Slate,
        }
    }
}

impl Tone {
    fn role(self) -> native_ui::Tone {
        match self {
            Self::Accent => native_ui::Tone::Accent,
            Self::Green => native_ui::Tone::Positive,
            Self::Amber => native_ui::Tone::Warning,
            Self::Red => native_ui::Tone::Negative,
            Self::Slate => native_ui::Tone::Neutral,
        }
    }

    pub fn wash(self, alpha: u8) -> Color {
        let (red, green, blue) = match self {
            Self::Accent => (17, 129, 103),
            Self::Green => (26, 123, 87),
            Self::Amber => (195, 109, 13),
            Self::Red => (190, 53, 65),
            Self::Slate => (90, 111, 130),
        };
        Color::argb(alpha, red, green, blue)
    }

    fn pill_colors(self, scheme: ColorScheme) -> (u32, u32, u32) {
        match (self, scheme) {
            (Self::Green, ColorScheme::Light) => (0x13472B, 0xD7F1DF, 0x48845F),
            (Self::Green, ColorScheme::Dark) => (0xB7F4C9, 0x1B4B32, 0x70C68C),
            (Self::Accent, ColorScheme::Light) => (0x103E36, 0xD8F0E9, 0x428470),
            (Self::Accent, ColorScheme::Dark) => (0xA5EFE0, 0x174C41, 0x67BDAB),
            (Self::Amber, ColorScheme::Light) => (0x5C3404, 0xFFEBC2, 0xA76514),
            (Self::Amber, ColorScheme::Dark) => (0xFFE2A0, 0x583B13, 0xD89D4E),
            (Self::Red, ColorScheme::Light) => (0x751F2D, 0xFAE1E5, 0xB65362),
            (Self::Red, ColorScheme::Dark) => (0xFFD3D9, 0x652F3A, 0xEB8594),
            (Self::Slate, ColorScheme::Light) => (0x293C4B, 0xE6EDF2, 0x667D8E),
            (Self::Slate, ColorScheme::Dark) => (0xE2ECF3, 0x39444D, 0x90A8B9),
        }
    }
}

pub fn row_icon(symbol: Symbol, tone: Tone) -> View {
    View::component::<RowIcon>((symbol, tone))
}

struct RowIcon;

impl Component for RowIcon {
    type Input = (Symbol, Tone);
    type Message = ();

    fn create(_: &Self::Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, &(symbol, tone): &Self::Input, context: &mut ViewContext<Self>) -> View {
        let appearance = context.use_context(&APPEARANCE);
        let colors = palette(context, appearance).pill(tone.role());
        let background: Brush = if appearance.high_contrast {
            ThemeBrush::SolidBackground.into()
        } else if let Some(colors) = colors {
            brush(colors.background)
        } else {
            tone.wash(18).into()
        };
        Border::new()
            .width(36.0)
            .height(36.0)
            .corner_radius(8.0)
            .background(background)
            .vertical_alignment(VerticalAlignment::Center)
            .content(
                SymbolIcon::new()
                    .symbol(symbol)
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .vertical_alignment(VerticalAlignment::Center),
            )
            .into()
    }
}

pub(crate) struct Card;

impl Component for Card {
    type Input = (View, bool);
    type Message = ();

    fn create(_: &Self::Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, (content, narrow): &Self::Input, context: &mut ViewContext<Self>) -> View {
        let appearance = context.use_context(&APPEARANCE);
        let border = palette(context, appearance)
            .card_border
            .map_or_else(|| ThemeBrush::CardStroke.into(), brush);
        let card = Border::new()
            .content(content.clone())
            .background(ThemeBrush::CardBackground)
            .border_brush(border)
            .border_thickness(Thickness::uniform(1.0))
            .corner_radius(12.0)
            .padding(Thickness::xy(18.0, 14.0));
        if *narrow {
            card.into()
        } else {
            card.horizontal_alignment(HorizontalAlignment::Left)
                .min_width(360.0)
                .max_width(480.0)
                .into()
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct StatusPill {
    label: String,
    tone: Tone,
    checkmark: bool,
    selectable: bool,
    automation_id: Option<String>,
}

impl StatusPill {
    pub fn new(label: impl AsRef<str>, tone: Tone) -> Self {
        Self {
            label: label.as_ref().into(),
            tone,
            checkmark: false,
            selectable: true,
            automation_id: None,
        }
    }

    pub fn checkmark(mut self, visible: bool) -> Self {
        self.checkmark = visible;
        self
    }

    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    pub fn automation_id(mut self, id: impl Into<String>) -> Self {
        self.automation_id = Some(id.into());
        self
    }
}

impl From<StatusPill> for View {
    fn from(pill: StatusPill) -> Self {
        View::component::<PillView>(pill)
    }
}

struct PillView;

impl Component for PillView {
    type Input = StatusPill;
    type Message = ();

    fn create(_: &Self::Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, pill: &StatusPill, context: &mut ViewContext<Self>) -> View {
        let appearance = context.use_context(&APPEARANCE);
        let (foreground, fill, stroke): (Brush, Brush, Brush) = if appearance.high_contrast {
            (
                ThemeBrush::PrimaryText.into(),
                ThemeBrush::SolidBackground.into(),
                ThemeBrush::PrimaryText.into(),
            )
        } else if let Some(colors) = palette(context, appearance).pill(pill.tone.role()) {
            (
                brush(colors.foreground),
                brush(colors.background),
                brush(colors.border),
            )
        } else {
            let (foreground, fill, stroke) = pill.tone.pill_colors(appearance.scheme);
            let default_brush =
                |rgb: u32| Color::rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8).into();
            (
                default_brush(foreground),
                default_brush(fill),
                default_brush(stroke),
            )
        };
        let label = TextBlock::new()
            .text(&pill.label)
            .foreground(foreground)
            .font_family("Segoe UI Variable Text")
            .font_size(13.0)
            .font_weight(FontWeight::SEMI_BOLD)
            .text_wrapping(TextWrapping::Wrap)
            .vertical_alignment(VerticalAlignment::Center)
            .is_text_selection_enabled(pill.selectable);
        let label = if let Some(id) = &pill.automation_id {
            label.automation_id(id)
        } else {
            label
        };
        let content: View = if pill.checkmark {
            Grid::new()
                .columns([GridLength::Auto, GridLength::STAR])
                .column_spacing(5.0)
                .children((
                    FontIcon::new()
                        .glyph("\u{e73e}")
                        .font_size(12.0)
                        .foreground(foreground)
                        .vertical_alignment(VerticalAlignment::Center),
                    label.grid_column(1),
                ))
                .into()
        } else {
            label.into()
        };
        Border::new()
            .horizontal_alignment(HorizontalAlignment::Left)
            .vertical_alignment(VerticalAlignment::Center)
            .min_height(28.0)
            .padding(Thickness::xy(10.0, 4.0))
            .corner_radius(14.0)
            .background(fill)
            .border_brush(stroke)
            .border_thickness(Thickness::uniform(1.0))
            .content(content)
            .into()
    }
}

pub fn row_chevron() -> View {
    View::component::<RowChevron>(())
}

#[derive(Default)]
struct RowChevron {
    hovered: bool,
}

impl Component for RowChevron {
    type Input = ();
    type Message = bool;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self::default()
    }

    fn update(&mut self, hovered: bool, _: &ComponentContext<Self>) {
        self.hovered = hovered;
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        let appearance = context.use_context(&APPEARANCE);
        let frame = Border::new()
            .width(CHEVRON_SIZE)
            .height(CHEVRON_SIZE)
            .corner_radius(7.0)
            .border_thickness(Thickness::uniform(1.0))
            .background(Color::argb(0, 0, 0, 0))
            .on_pointer_entered(context.callback(|_: PointerEventInfo| true))
            .on_pointer_exited(context.callback(|_: PointerEventInfo| false))
            .content(
                FontIcon::new()
                    .glyph("\u{e76c}")
                    .font_size(18.0)
                    .horizontal_alignment(HorizontalAlignment::Center)
                    .vertical_alignment(VerticalAlignment::Center)
                    .foreground(ThemeBrush::PrimaryText),
            );
        if self.hovered {
            let outline: Brush = match (appearance.high_contrast, appearance.scheme) {
                (true, _) => ThemeBrush::PrimaryText.into(),
                (false, ColorScheme::Light) => Color::rgb(104, 115, 109).into(),
                (false, ColorScheme::Dark) => Color::rgb(151, 169, 160).into(),
            };
            frame
                .background(ThemeBrush::CardBackground)
                .border_brush(outline)
                .into()
        } else {
            frame.into()
        }
    }
}

pub fn row_title(title: &str) -> TextBlock {
    TextBlock::new()
        .text(title)
        .font_family("Segoe UI Variable Text")
        .font_size(17.0)
        .font_weight(FontWeight::SEMI_BOLD)
        .text_wrapping(TextWrapping::Wrap)
}

pub fn row_detail(detail: &str) -> TextBlock {
    TextBlock::new()
        .text(detail)
        .font_size(13.0)
        .text_wrapping(TextWrapping::Wrap)
}

pub fn row_text(
    title: &str,
    detail: &str,
    selectable: bool,
    title_id: Option<&str>,
    text_menu: Option<&Menu>,
) -> StackPanel {
    // Selectable text can open its own context menu before the row sees the request.
    let attach_menu = |text: TextBlock| match text_menu {
        Some(menu) => text.menu(menu.clone()),
        None => text.into(),
    };
    let has_title = !title.is_empty();
    let title = row_title(title).is_text_selection_enabled(selectable);
    let title = if let Some(id) = title_id {
        title.automation_id(id)
    } else {
        title
    };
    let mut lines = Vec::with_capacity(2);
    if has_title {
        lines.push(attach_menu(title));
    }
    if !detail.is_empty() {
        lines.push(attach_menu(
            row_detail(detail).is_text_selection_enabled(selectable),
        ));
    }
    StackPanel::new().spacing(4.0).children(lines)
}

#[derive(Clone, PartialEq)]
struct RowAction {
    label: String,
    click: Callback<()>,
}

#[derive(Clone, PartialEq)]
pub struct DetailRow {
    title: String,
    detail: String,
    icon: Option<(Symbol, Tone)>,
    status: Option<StatusPill>,
    action: Option<RowAction>,
    menu: Option<Menu>,
    automation_id: Option<String>,
    accessible_name: Option<String>,
    element_ref: Option<ElementRef<Button>>,
    selectable: bool,
}

impl DetailRow {
    pub fn new(title: impl AsRef<str>, detail: impl AsRef<str>) -> Self {
        Self {
            title: title.as_ref().into(),
            detail: detail.as_ref().into(),
            icon: None,
            status: None,
            action: None,
            menu: None,
            automation_id: None,
            accessible_name: None,
            element_ref: None,
            selectable: false,
        }
    }

    pub fn icon(mut self, symbol: Symbol, tone: Tone) -> Self {
        self.icon = Some((symbol, tone));
        self
    }

    pub fn status(mut self, pill: StatusPill) -> Self {
        self.status = Some(pill);
        self
    }

    pub fn action(mut self, label: impl Into<String>, click: Callback<()>) -> Self {
        self.action = Some(RowAction {
            label: label.into(),
            click,
        });
        self
    }

    pub fn menu(mut self, menu: Menu) -> Self {
        self.menu = Some(menu);
        self
    }

    pub fn automation_id(mut self, id: impl Into<String>) -> Self {
        self.automation_id = Some(id.into());
        self
    }

    pub fn accessible_name(mut self, name: impl Into<String>) -> Self {
        self.accessible_name = Some(name.into());
        self
    }

    pub fn element_ref(mut self, reference: &ElementRef<Button>) -> Self {
        self.element_ref = Some(reference.clone());
        self
    }

    pub fn selectable(mut self) -> Self {
        self.selectable = true;
        self
    }

    pub fn view(self) -> View {
        if let Some(id) = self.automation_id.clone() {
            component::<DetailRowView>(id, self).into()
        } else {
            View::component::<DetailRowView>(self)
        }
    }
}

struct DetailRowView;

impl Component for DetailRowView {
    type Input = DetailRow;
    type Message = ();

    fn create(_: &Self::Input, _: &ComponentContext<Self>) -> Self {
        Self
    }

    fn view(&self, row: &DetailRow, context: &mut ViewContext<Self>) -> View {
        let appearance = context.use_context(&APPEARANCE);
        let selectable = row.action.is_none() && row.selectable;
        let mut columns = Vec::new();
        let mut children = Vec::new();
        if let Some((symbol, tone)) = row.icon {
            columns.push(GridLength::Auto);
            children.push(Border::new().content(row_icon(symbol, tone)).into());
        }
        let title_id = if row.action.is_none() {
            row.automation_id.as_deref()
        } else {
            None
        };
        let text_menu = if selectable { row.menu.as_ref() } else { None };
        let mut summary =
            vec![row_text(&row.title, &row.detail, selectable, title_id, text_menu).into()];
        let mut pill = row.status.clone().map(|mut pill| {
            pill.selectable = selectable;
            View::from(pill)
        });
        if appearance.compact {
            summary.extend(pill.take());
        }
        children.push(
            StackPanel::new()
                .spacing(5.0)
                .grid_column(columns.len() as i32)
                .vertical_alignment(VerticalAlignment::Center)
                .children(summary)
                .into(),
        );
        columns.push(GridLength::STAR);
        if let Some(pill) = pill {
            children.push(
                Border::new()
                    .grid_column(columns.len() as i32)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(pill)
                    .into(),
            );
            columns.push(GridLength::Auto);
        }
        if row.action.is_some() {
            children.push(
                Border::new()
                    .grid_column(columns.len() as i32)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(row_chevron())
                    .into(),
            );
            columns.push(GridLength::Auto);
        }
        let content = Grid::new()
            .columns(columns)
            .column_spacing(if appearance.compact { 9.0 } else { 14.0 })
            .children(children);
        let padding = row_padding(appearance.compact);
        let row_view = if let Some(action) = &row.action {
            let name = row.accessible_name.as_deref().unwrap_or(&action.label);
            let status = row.status.as_ref().map(|pill| pill.label.as_str());
            let description = [Some(row.title.as_str()), Some(row.detail.as_str()), status]
                .into_iter()
                .flatten()
                .filter(|part| !part.is_empty() && !name.contains(part))
                .collect::<Vec<_>>()
                .join(". ");
            let mut button = Button::new()
                .style(ButtonStyle::Subtle)
                .min_width(0.0)
                .min_height(ROW_MIN_HEIGHT)
                .horizontal_alignment(HorizontalAlignment::Stretch)
                .horizontal_content_alignment(HorizontalAlignment::Stretch)
                .padding(padding)
                .automation_name(name)
                .automation_help_text(description)
                .on_click(action.click.clone())
                .content(content);
            if let Some(id) = &row.automation_id {
                button = button.automation_id(id);
            }
            if let Some(reference) = &row.element_ref {
                button = button.element_ref(reference);
            }
            button.tooltip(&action.label)
        } else {
            content.into()
        };
        // Attaching a menu to the parent keeps the whole native button available for navigation.
        if let Some(menu) = &row.menu {
            Border::new().content(row_view).menu(menu.clone())
        } else {
            row_view
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(rgb: u32) -> f64 {
        let linear = |shift| {
            let value = f64::from((rgb >> shift) as u8) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let a = luminance(a);
        let b = luminance(b);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn status_pills_keep_text_and_edges_readable_in_both_themes() {
        for (scheme, surface) in [
            (ColorScheme::Light, 0xF3F4F2),
            (ColorScheme::Dark, 0x2E2F2D),
        ] {
            for tone in [
                Tone::Green,
                Tone::Accent,
                Tone::Amber,
                Tone::Red,
                Tone::Slate,
            ] {
                let (text, fill, edge) = tone.pill_colors(scheme);
                assert!(contrast(text, fill) >= 7.0);
                assert!(contrast(edge, surface) >= 3.0);
            }
        }
    }
}
