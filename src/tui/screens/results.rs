//! Pantallas de resultados, estadísticas, confirmación de sobrescritura y resumen final.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};

use crate::domain::playlist::ConfirmationState;
use crate::domain::track::AnalysisStatus;
use crate::tui::state::{ResultsFocus, TuiState};

pub fn render_results(frame: &mut Frame, area: Rect, state: &TuiState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    let header = Paragraph::new(format!(
        "Nivel actual: {}  |  Playlists: {}  |  Sin asignar: {}  |  Datos insuficientes: {}",
        state.similarity_level as u8,
        state.playlists.len(),
        state.unassigned_tracks.len(),
        state.insufficient_data_tracks.len()
    ))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Resultados de clasificación"),
    );
    frame.render_widget(header, chunks[0]);

    let body_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
        .split(chunks[1]);

    // Panel izquierdo: lista de playlists con estado de confirmación y estadísticas resumidas.
    let pl_items: Vec<ListItem> = state
        .playlists
        .iter()
        .enumerate()
        .map(|(idx, pl)| {
            let mark = match pl.confirmation {
                ConfirmationState::Accepted => "[✓]",
                ConfirmationState::Rejected => "[✗]",
                ConfirmationState::Pending => "[?]",
            };
            let style = if idx == state.selected_playlist_idx {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(format!(
                "{mark} {} ({} canciones)",
                pl.output_name, pl.stats.track_count
            ))
            .style(style)
        })
        .collect();

    let pl_list = List::new(pl_items).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Playlists (Space: Aceptar/Rechazar)"),
    );
    frame.render_widget(pl_list, body_chunks[0]);

    // Panel derecho: estadísticas y canciones de la playlist seleccionada, o lista de excluidas.
    match state.results_focus {
        ResultsFocus::Playlists => render_playlist_detail(frame, body_chunks[1], state),
        ResultsFocus::Unassigned => render_unassigned_detail(frame, body_chunks[1], state),
    }

    let footer = Paragraph::new(
        "↑/↓: Playlist | Space: Aceptar/Rechazar | Tab: Ver excluidas | r: Bajar nivel | s: Guardar aceptadas | q: Salir",
    )
    .alignment(Alignment::Center)
    .style(Style::default().fg(Color::Yellow))
    .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}

fn render_playlist_detail(frame: &mut Frame, area: Rect, state: &TuiState) {
    let Some(pl) = state.playlists.get(state.selected_playlist_idx) else {
        return;
    };

    let ref_name = state
        .tracks
        .iter()
        .find(|t| t.id == pl.reference_track_id)
        .map(|t| t.file_name.as_str())
        .unwrap_or("?");

    let dur_str = match (
        pl.stats.total_duration_seconds,
        pl.stats.missing_duration_count,
    ) {
        (Some(d), 0) => format_duration(d),
        (Some(d), m) => format!("{} (faltan {m} sin duración)", format_duration(d)),
        (None, m) => format!("Desconocida ({m} sin duración)"),
    };

    let bpm_str = match (pl.stats.average_bpm, pl.stats.bpm_std_dev) {
        (Some(avg), Some(std)) => format!(
            "{avg:.1} BPM (σ={std:.1}, n={})",
            pl.stats.bpm_contributing_tracks
        ),
        _ => "No disponible".to_string(),
    };

    let sim_str = match pl.stats.average_similarity {
        Some(avg) => format!(
            "{avg:.1}% (n={}, sin contar ref.)",
            pl.stats.similarity_contributing_tracks
        ),
        None => "Solo contiene la referencia".to_string(),
    };

    let mut lines = vec![
        Line::from(format!("Duración total: {dur_str}")),
        Line::from(format!("BPM promedio: {bpm_str}")),
        Line::from(format!("Similitud promedio: {sim_str}")),
        Line::from(""),
        Line::from(format!("[REF] {ref_name} (100.0%)")),
    ];

    if pl.assigned_tracks.is_empty() {
        lines.push(Line::from(
            "(No se asignaron otras canciones bajo este umbral)",
        ));
    } else {
        for m in &pl.assigned_tracks {
            let name = state
                .tracks
                .iter()
                .find(|t| t.id == m.track_id)
                .map(|t| t.file_name.as_str())
                .unwrap_or("?");
            lines.push(Line::from(format!(
                "  {name} — {:.1}%",
                m.similarity_percent
            )));
        }
    }

    let detail = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!("Detalle: {}", pl.output_name)),
    );
    frame.render_widget(detail, area);
}

fn render_unassigned_detail(frame: &mut Frame, area: Rect, state: &TuiState) {
    let mut lines = Vec::new();
    lines.push(Line::from(format!(
        "Sin asignar por umbral ({}):",
        state.unassigned_tracks.len()
    )));
    for id in &state.unassigned_tracks {
        if let Some(t) = state.tracks.iter().find(|t| t.id == *id) {
            lines.push(Line::from(format!("  • {}", t.file_name)));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(format!(
        "Datos insuficientes ({}):",
        state.insufficient_data_tracks.len()
    )));
    for id in &state.insufficient_data_tracks {
        if let Some(t) = state.tracks.iter().find(|t| t.id == *id) {
            lines.push(Line::from(format!("  • {}", t.file_name)));
        }
    }

    let failed: Vec<_> = state
        .tracks
        .iter()
        .filter(|t| matches!(t.analysis_status, AnalysisStatus::Error(_)))
        .collect();
    if !failed.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(format!(
            "Errores de decodificación ({}):",
            failed.len()
        )));
        for t in failed {
            if let AnalysisStatus::Error(err) = &t.analysis_status {
                lines.push(Line::from(format!("  • {}: {err}", t.file_name)));
            }
        }
    }

    let detail = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Canciones excluidas y errores (Tab para volver)"),
    );
    frame.render_widget(detail, area);
}

pub fn render_overwrite_confirm(frame: &mut Frame, area: Rect, state: &TuiState) {
    let name = state
        .pending_overwrite_idx
        .and_then(|i| state.playlists.get(i))
        .map(|p| p.output_name.as_str())
        .unwrap_or("?");

    let body = Paragraph::new(vec![
        Line::from(format!("El archivo para la playlist '{name}' ya existe.")),
        Line::from(""),
        Line::from("¿Deseas sobrescribirlo?"),
        Line::from("  s / Enter: Sí, sobrescribir"),
        Line::from("  n / Esc: No, omitir esta playlist"),
    ])
    .wrap(Wrap { trim: true })
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title("Confirmar sobrescritura"),
    );
    frame.render_widget(body, area);
}

pub fn render_final_summary(frame: &mut Frame, area: Rect, state: &TuiState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(3)])
        .split(area);

    let mut lines = vec![Line::from(format!(
        "Playlists guardadas: {}",
        state.saved_files.len()
    ))];
    for p in &state.saved_files {
        lines.push(Line::from(format!("  ✓ {}", p.display())));
    }

    if !state.write_errors.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from("Errores / omitidas:"));
        for e in &state.write_errors {
            lines.push(Line::from(format!("  ✗ {e}")));
        }
    }

    lines.push(Line::from(""));
    lines.push(Line::from(
        "Los archivos originales de audio no fueron modificados.",
    ));

    let body = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Resumen final"),
    );
    frame.render_widget(body, chunks[0]);

    let footer = Paragraph::new("Enter / q / Esc: Salir")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[1]);
}

fn format_duration(seconds: f64) -> String {
    let total = seconds.round() as u64;
    let mins = total / 60;
    let secs = total % 60;
    format!("{mins:02}:{secs:02}")
}
