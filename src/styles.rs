use ratatui::style::{Color, Modifier, Style};

pub const BACKGROUND: Color = Color::Rgb(30, 30, 46);
pub const SECONDARY: Color = Color::Rgb(203, 166, 247);
pub const PRIMARY: Color = Color::Rgb(137, 180, 250);
pub const SUBTEXT: Color = Color::Rgb(166, 173, 200);
pub const SURFACE: Color = Color::Rgb(49, 50, 68);
pub const TEXT: Color = Color::Rgb(205, 214, 244);

pub fn border_style() -> Style {
    Style::default().fg(SECONDARY)
}

pub fn title_style() -> Style {
    Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD)
}

pub fn input_style() -> Style {
    Style::default().fg(TEXT).add_modifier(Modifier::BOLD)
}

pub fn input_placeholder_style() -> Style {
    Style::default().fg(SUBTEXT).add_modifier(Modifier::DIM)
}

pub fn cursor_style() -> Style {
    Style::default()
        .fg(PRIMARY)
        .add_modifier(Modifier::SLOW_BLINK)
}

pub fn name_style() -> Style {
    Style::default().fg(TEXT)
}

pub fn selected_name_style() -> Style {
    Style::default().fg(PRIMARY).add_modifier(Modifier::BOLD)
}

pub fn desc_style() -> Style {
    Style::default().fg(SUBTEXT).add_modifier(Modifier::BOLD)
}

pub fn selected_desc_style() -> Style {
    Style::default().fg(SECONDARY)
}

pub fn status_style() -> Style {
    Style::default().fg(SUBTEXT)
}
