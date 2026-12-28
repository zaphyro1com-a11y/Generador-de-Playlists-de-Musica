//! Pantallas iniciales: bienvenida, selección de directorios, resumen y configuración.

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};

use crate::domain::similarity::SimilarityLevel;
use crate::domain::track::AudioFormat;
use crate::tui::state::TuiState;

pub fn render_welcome(frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(3)])
        .split(area);

    let lines = vec![
        Line::from(Span::styled(
            "Generador Inteligente de Playlists Musicales",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from("• Explora únicamente el primer nivel del directorio musical indicado."),
        Line::from("• Formatos admitidos: MP3, FLAC, WAV, OGG y M4A."),
        Line::from(
            "• Extrae características musicales DSP (BPM, RMS, espectro, chroma) sin depender de metadatos.",
        ),
        Line::from("• Nunca modifica, mueve ni renombra los archivos de audio originales."),
        Line::from("• Genera archivos .m3u8 UTF-8 tras mostrar estadísticas y pedir confirmación."),
    ];

    let body = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::ALL).title("Bienvenida"));
    frame.render_widget(body, chunks[0]);

    let footer = Paragraph::new("Enter: Comenzar  |  q / Esc: Salir")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[1]);
}

pub fn render_dir_input(frame: &mut Frame, area: Rect, title: &str, input: &str, hint: &str) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(4),
            Constraint::Length(3),
        ])
        .split(area);

    let input_widget = Paragraph::new(format!("{input}_"))
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(input_widget, chunks[0]);

    let info = Paragraph::new(hint)
        .wrap(Wrap { trim: true })
        .block(Block::default().borders(Borders::ALL).title("Indicaciones"));
    frame.render_widget(info, chunks[1]);

    let footer = Paragraph::new("Enter: Confirmar ruta  |  Esc: Volver")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[2]);
}

pub fn render_scan_summary(frame: &mut Frame, area: Rect, state: &TuiState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(8), Constraint::Length(3)])
        .split(area);

    let mp3 = count_fmt(state, AudioFormat::Mp3);
    let flac = count_fmt(state, AudioFormat::Flac);
    let wav = count_fmt(state, AudioFormat::Wav);
    let ogg = count_fmt(state, AudioFormat::Ogg);
    let m4a = count_fmt(state, AudioFormat::M4a);

    let dir_str = state
        .music_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default();

    let lines = vec![
        Line::from(format!("Directorio musical: {dir_str}")),
        Line::from(format!(
            "Canciones compatibles encontradas (primer nivel): {}",
            state.tracks.len()
        )),
        Line::from(format!(
            "Entradas ignoradas (subcarpetas / otros formatos): {}",
            state.ignored_entries
        )),
        Line::from(""),
        Line::from(format!(
            "Desglose: MP3={mp3}  FLAC={flac}  WAV={wav}  OGG={ogg}  M4A={m4a}"
        )),
    ];

    let body = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Resumen de exploración"),
    );
    frame.render_widget(body, chunks[0]);

    let footer = Paragraph::new("Enter: Continuar  |  Esc: Cambiar directorio")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[1]);
}

pub fn render_playlist_config(frame: &mut Frame, area: Rect, state: &TuiState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(3)])
        .split(area);

    let level_num = state.similarity_level as u8;
    let level_desc = match state.similarity_level {
        SimilarityLevel::Level1 => "Nivel 1 (Más permisivo; acepta mayor distancia)",
        SimilarityLevel::Level2 => "Nivel 2 (Permisivo-intermedio)",
        SimilarityLevel::Level3 => "Nivel 3 (Estricto)",
        SimilarityLevel::Level4 => "Nivel 4 (Más estricto; acepta menor distancia)",
    };

    let lines = vec![
        Line::from(format!(
            "Cantidad de playlists (1..={}): {}",
            state.tracks.len().max(1),
            state.playlist_count
        )),
        Line::from("  (Usa ↑ / ↓ para ajustar la cantidad de playlists)"),
        Line::from(""),
        Line::from(format!(
            "Nivel de similitud [1-4]: {level_num} — {level_desc}"
        )),
        Line::from("  (Usa ← / → o teclas 1-4 para cambiar el nivel)"),
        Line::from(""),
        Line::from(Span::styled(
            "Nota: Aumentar el nivel reduce la cantidad probable de canciones aceptadas.",
            Style::default().fg(Color::Gray),
        )),
    ];

    let body = Paragraph::new(lines).wrap(Wrap { trim: true }).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Configuración de playlists y similitud"),
    );
    frame.render_widget(body, chunks[0]);

    let footer = Paragraph::new("Enter: Seleccionar referencias  |  Esc: Volver")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, chunks[1]);
}

fn count_fmt(state: &TuiState, fmt: AudioFormat) -> usize {
    state.tracks.iter().filter(|t| t.format == fmt).count()
}
