//! Renderizado principal de la interfaz TUI despachando según `Screen`.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::tui::screens::{progress, references, results, setup};
use crate::tui::state::{Screen, TuiState};

/// Dibuja la pantalla activa y la barra de mensajes/errores.
pub fn render_app(frame: &mut Frame, state: &TuiState) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(12), Constraint::Length(3)])
        .split(frame.area());

    let main_area = outer[0];
    let msg_area = outer[1];

    match state.screen {
        Screen::Welcome => setup::render_welcome(frame, main_area),
        Screen::MusicDirInput => setup::render_dir_input(
            frame,
            main_area,
            "Directorio musical (solo primer nivel)",
            &state.music_dir_input,
            "Introduce la ruta de la carpeta con tus archivos MP3, FLAC, WAV, OGG o M4A.",
        ),
        Screen::ScanSummary => setup::render_scan_summary(frame, main_area, state),
        Screen::OutputDirInput => {
            let mut hint = String::from(
                "Introduce la carpeta donde se guardarán los archivos .m3u8 generados.",
            );
            if state
                .music_dir
                .as_ref()
                .is_some_and(|m| m.to_string_lossy() != state.output_dir_input.trim())
            {
                hint.push_str("\n\nADVERTENCIA: El directorio de salida difiere del directorio musical. Las rutas en .m3u8 se escriben solo con el nombre de archivo.");
            }
            setup::render_dir_input(
                frame,
                main_area,
                "Directorio de salida (.m3u8)",
                &state.output_dir_input,
                &hint,
            );
        }
        Screen::PlaylistConfig => setup::render_playlist_config(frame, main_area, state),
        Screen::ReferenceSelection => references::render_references(frame, main_area, state),
        Screen::Analyzing => progress::render_progress(frame, main_area, state),
        Screen::Results => results::render_results(frame, main_area, state),
        Screen::OverwriteConfirm => results::render_overwrite_confirm(frame, main_area, state),
        Screen::FinalSummary => results::render_final_summary(frame, main_area, state),
    }

    let (msg_text, msg_color) = if let Some(err) = &state.status_error {
        (format!("ERROR: {err}"), Color::Red)
    } else if let Some(info) = &state.status_info {
        (info.clone(), Color::Green)
    } else {
        ("Listo".to_string(), Color::Gray)
    };

    let status = Paragraph::new(msg_text)
        .style(Style::default().fg(msg_color))
        .block(Block::default().borders(Borders::ALL).title("Estado"));
    frame.render_widget(status, msg_area);
}
