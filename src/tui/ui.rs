//! Renderizado de la interfaz TUI mínima para la Fase 0.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

/// Dibuja la pantalla inicial mínima de verificación de la Fase 0.
pub fn render_welcome(frame: &mut Frame) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(frame.area());

    let title = Paragraph::new(Line::from(vec![Span::styled(
        "Generador Inteligente de Playlists Musicales",
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )]))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL).title("Fase 0"));
    frame.render_widget(title, chunks[0]);

    let body_text = vec![
        Line::from("Base técnica inicializada correctamente."),
        Line::from(""),
        Line::from(
            "Módulos configurados: domain, config, scanner, audio, analysis, matching, playlist, tui.",
        ),
        Line::from("Tecnologías activas: Symphonia, RustFFT, Rayon, Ratatui, Crossterm."),
        Line::from(""),
        Line::from(
            "Este programa analizará archivos MP3, FLAC, WAV, OGG y M4A sin modificar los originales.",
        ),
    ];
    let body = Paragraph::new(body_text)
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::ALL).title("Estado"));
    frame.render_widget(body, chunks[1]);

    let footer = Paragraph::new("Pulsa 'q' o 'Esc' para salir")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}
