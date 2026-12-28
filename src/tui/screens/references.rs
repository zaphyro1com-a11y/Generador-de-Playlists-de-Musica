//! Pantalla de búsqueda, selección y confirmación de canciones de referencia.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};

use crate::tui::state::{RefSearchPhase, TuiState};

pub fn render_references(frame: &mut Frame, area: Rect, state: &TuiState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(area);

    let header = Paragraph::new(format!(
        "Referencia {} de {} — Escribe nombre o fragmento: {}_",
        state.current_ref_index + 1,
        state.playlist_count,
        state.ref_query
    ))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Búsqueda de canción de referencia"),
    );
    frame.render_widget(header, chunks[0]);

    match &state.ref_phase {
        RefSearchPhase::TypingQuery => {
            let mut lines = vec![
                Line::from("Introduce el nombre del archivo (o parte de él) y pulsa Enter."),
                Line::from(
                    "Las canciones ya elegidas como referencia se excluyen automáticamente.",
                ),
                Line::from(""),
            ];
            if !state.selected_references.is_empty() {
                lines.push(Line::from("Referencias confirmadas hasta ahora:"));
                for (i, id) in state.selected_references.iter().enumerate() {
                    if let Some(t) = state.tracks.iter().find(|t| t.id == *id) {
                        lines.push(Line::from(format!("  Playlist {}: {}", i + 1, t.file_name)));
                    }
                }
            }
            let body = Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .block(Block::default().borders(Borders::ALL).title("Estado"));
            frame.render_widget(body, chunks[1]);
        }
        RefSearchPhase::ConfirmExact(id) => {
            let name = state
                .tracks
                .iter()
                .find(|t| t.id == *id)
                .map(|t| t.file_name.as_str())
                .unwrap_or("?");
            let body = Paragraph::new(vec![
                Line::from("Coincidencia exacta encontrada:"),
                Line::from(""),
                Line::from(format!("  -> {name}")),
                Line::from(""),
                Line::from("Pulsa Enter para confirmar esta canción o Esc para buscar otra."),
            ])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Confirmar referencia exacta"),
            );
            frame.render_widget(body, chunks[1]);
        }
        RefSearchPhase::ChooseMultiple {
            candidates,
            selected,
        } => {
            let items: Vec<ListItem> = candidates
                .iter()
                .enumerate()
                .map(|(idx, id)| {
                    let name = state
                        .tracks
                        .iter()
                        .find(|t| t.id == *id)
                        .map(|t| t.file_name.as_str())
                        .unwrap_or("?");
                    let style = if idx == *selected {
                        Style::default()
                            .fg(Color::Black)
                            .bg(Color::Cyan)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    };
                    ListItem::new(format!(" {name}")).style(style)
                })
                .collect();

            let list = List::new(items).block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Coincidencias aproximadas (↑/↓ y Enter para confirmar)"),
            );
            frame.render_widget(list, chunks[1]);
        }
    }

    let footer_text = match state.ref_phase {
        RefSearchPhase::TypingQuery => "Enter: Buscar  |  Esc: Volver atrás",
        RefSearchPhase::ConfirmExact(_) => "Enter: Confirmar  |  Esc: Cancelar selección",
        RefSearchPhase::ChooseMultiple { .. } => {
            "↑/↓: Elegir  |  Enter: Confirmar  |  Esc: Cancelar selección"
        }
    };
    let footer = Paragraph::new(footer_text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}
