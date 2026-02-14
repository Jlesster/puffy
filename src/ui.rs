use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::Style,
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, Paragraph},
};

use crate::app::App;
use crate::styles::*;

pub fn render_ui(f: &mut Frame, app: &mut App) {
    let size = f.area();

    let popup_width = size.width.min(80);
    let popup_height = size.height.min(30);
    let popup_area = centered_rect(popup_width, popup_height, size);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(1),
        ])
        .split(popup_area);

    app.visible_count = chunks[1].height.saturating_sub(2) as usize;

    render_search_box(f, app, chunks[0]);
    render_results(f, app, chunks[1]);
    render_status(f, app, chunks[2]);
}

fn render_search_box(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let input_text = if app.input_query.is_empty() {
        Span::styled("Type to search...", input_placeholder_style())
    } else {
        Span::styled(&app.input_query, input_style())
    };

    let paragraph = Paragraph::new(Line::from(vec![
        Span::raw(" "),
        input_text,
        Span::styled(" █", cursor_style()),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style())
            .title(" Search ")
            .title_style(title_style()),
    );

    f.render_widget(paragraph, area);
}

fn render_results(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let visible_apps = app.get_visible_apps();
    let items: Vec<ListItem> = visible_apps
        .iter()
        .enumerate()
        .map(|(idx, entry)| {
            let is_selected = idx + app.scroll_offset == app.selected_index;

            let name_style = if is_selected {
                selected_name_style()
            } else {
                name_style()
            };

            let desc_style = if is_selected {
                selected_desc_style()
            } else {
                desc_style()
            };

            let icon = if is_selected { "▶" } else { " " };

            let line = Line::from(vec![
                Span::raw(" "),
                Span::raw(icon),
                Span::raw(" "),
                Span::styled(&entry.name, name_style),
                Span::raw("  "),
                Span::styled(&entry.description, desc_style),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style())
            .title(format!(
                " Results ({}/{}) ",
                app.filtered_apps.len(),
                app.all_apps.len()
            ))
            .title_style(title_style()),
    );
    f.render_widget(list, area);
}

fn render_status(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let help_text = if app.filtered_apps.is_empty() {
        "No Matches found"
    } else {
        "↑↓: Navigate | Enter: Launch | Esc: Exit"
    };

    let status = Paragraph::new(help_text)
        .style(status_style())
        .alignment(Alignment::Center);

    f.render_widget(status, area);
}

fn centered_rect(width: u16, height: u16, r: ratatui::layout::Rect) -> ratatui::layout::Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length((r.height.saturating_sub(height)) / 2),
            Constraint::Length(height),
            Constraint::Min(0),
        ])
        .split(r);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length((r.width.saturating_sub(width)) / 2),
            Constraint::Length(width),
            Constraint::Min(0),
        ])
        .split(popup_layout[1])[1]
}
