//! Estado de la interfaz TUI y flujo de pantallas.

use std::path::PathBuf;

use crate::audio::AnalysisProgress;
use crate::domain::playlist::Playlist;
use crate::domain::similarity::SimilarityLevel;
use crate::domain::track::{Track, TrackId};

/// Pantallas del flujo completo de la aplicación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Welcome,
    MusicDirInput,
    ScanSummary,
    OutputDirInput,
    PlaylistConfig,
    ReferenceSelection,
    Analyzing,
    Results,
    OverwriteConfirm,
    FinalSummary,
}

/// Subestado de búsqueda y confirmación de una referencia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefSearchPhase {
    TypingQuery,
    ConfirmExact(TrackId),
    ChooseMultiple {
        candidates: Vec<TrackId>,
        selected: usize,
    },
}

/// Vista activa en la pantalla de resultados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultsFocus {
    Playlists,
    Unassigned,
}

/// Estado completo de la TUI.
#[derive(Debug, Clone)]
pub struct TuiState {
    pub screen: Screen,
    pub status_error: Option<String>,
    pub status_info: Option<String>,

    // Directorios y escaneo
    pub music_dir_input: String,
    pub music_dir: Option<PathBuf>,
    pub output_dir_input: String,
    pub output_dir: Option<PathBuf>,
    pub tracks: Vec<Track>,
    pub ignored_entries: usize,

    // Configuración de playlists y nivel
    pub playlist_count: usize,
    pub similarity_level: SimilarityLevel,

    // Selección de referencias
    pub current_ref_index: usize,
    pub selected_references: Vec<TrackId>,
    pub ref_query: String,
    pub ref_phase: RefSearchPhase,

    // Progreso de análisis
    pub analysis_progress: Option<AnalysisProgress>,

    // Resultados y guardado
    pub playlists: Vec<Playlist>,
    pub unassigned_tracks: Vec<TrackId>,
    pub insufficient_data_tracks: Vec<TrackId>,
    pub selected_playlist_idx: usize,
    pub results_focus: ResultsFocus,
    pub saved_files: Vec<PathBuf>,
    pub pending_overwrite_idx: Option<usize>,
    pub write_errors: Vec<String>,
}

impl Default for TuiState {
    fn default() -> Self {
        let cwd = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| ".".to_string());

        Self {
            screen: Screen::Welcome,
            status_error: None,
            status_info: None,
            music_dir_input: cwd.clone(),
            music_dir: None,
            output_dir_input: cwd,
            output_dir: None,
            tracks: Vec::new(),
            ignored_entries: 0,
            playlist_count: 1,
            similarity_level: SimilarityLevel::Level2,
            current_ref_index: 0,
            selected_references: Vec::new(),
            ref_query: String::new(),
            ref_phase: RefSearchPhase::TypingQuery,
            analysis_progress: None,
            playlists: Vec::new(),
            unassigned_tracks: Vec::new(),
            insufficient_data_tracks: Vec::new(),
            selected_playlist_idx: 0,
            results_focus: ResultsFocus::Playlists,
            saved_files: Vec::new(),
            pending_overwrite_idx: None,
            write_errors: Vec::new(),
        }
    }
}

impl TuiState {
    /// Limpia mensajes transitorios de estado/error.
    pub fn clear_messages(&mut self) {
        self.status_error = None;
        self.status_info = None;
    }

    /// Devuelve el nivel inmediatamente más permisivo, si existe.
    pub fn lower_similarity_level(level: SimilarityLevel) -> Option<SimilarityLevel> {
        match level {
            SimilarityLevel::Level4 => Some(SimilarityLevel::Level3),
            SimilarityLevel::Level3 => Some(SimilarityLevel::Level2),
            SimilarityLevel::Level2 => Some(SimilarityLevel::Level1),
            SimilarityLevel::Level1 => None,
        }
    }

    /// Devuelve el nivel inmediatamente más estricto, si existe.
    pub fn higher_similarity_level(level: SimilarityLevel) -> Option<SimilarityLevel> {
        match level {
            SimilarityLevel::Level1 => Some(SimilarityLevel::Level2),
            SimilarityLevel::Level2 => Some(SimilarityLevel::Level3),
            SimilarityLevel::Level3 => Some(SimilarityLevel::Level4),
            SimilarityLevel::Level4 => None,
        }
    }
}
