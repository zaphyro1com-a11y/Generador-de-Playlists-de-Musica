//! Pantalla de progreso del análisis DSP paralelo.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, Gauge, Paragraph};

use crate::tui::state::TuiState;

pub fn render_progress(frame: &mut Frame, area: Rect, state: &TuiState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(3),
        ])
        .split(area);

    let (ratio, label, detail_lines) = match &state.analysis_progress {
        Some(p) if p.total > 0 => {
            let r = (p.completed as f64 / p.total as f64).clamp(0.0, 1.0);
            let lbl = format!("{}/{} ({:.0}%)", p.completed, p.total, r * 100.0);
            let lines = vec![
                Line::from(format!("Procesadas con éxito: {}", p.succeeded)),
                Line::from(format!("Con error de decodificación: {}", p.failed)),
                Line::from(format!("Último archivo: {}", p.last_file)),
            ];
            (r, lbl, lines)
        }
        _ => (
            0.0,
            "Iniciando análisis...".to_string(),
            vec![Line::from(
                "Preparando decodificadores y analizadores DSP...",
            )],
        ),
    };

    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Progreso del análisis de audio"),
        )
        .gauge_style(Style::default().fg(Color::Cyan))
        .ratio(ratio)
        .label(label);
    frame.render_widget(gauge, chunks[0]);

    let info = Paragraph::new(detail_lines)
        .block(Block::default().borders(Borders::ALL).title("Detalles"));
    frame.render_widget(info, chunks[1]);

    let footer =
        Paragraph::new("Analizando segmentos en paralelo con Rayon... (Ctrl+C para abortar)")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}
