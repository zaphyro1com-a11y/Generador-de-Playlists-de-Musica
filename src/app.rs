//! Coordinador principal de la aplicación y máquina de estados TUI.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use crate::audio::{AnalysisProgress, analyze_tracks_parallel};
use crate::config::AppSettings;
use crate::domain::playlist::{ConfirmationState, PlaylistId};
use crate::domain::similarity::SimilarityLevel;
use crate::domain::track::{AnalysisStatus, Track, TrackId};
use crate::error::{AppError, PlaylistError};
use crate::matching::{PlaylistSpec, ReferenceProfile, build_profiles, classify_tracks};
use crate::playlist::{populate_all_statistics, write_m3u8};
use crate::scanner::{ReferenceSearchResult, scan_directory, search_reference};
use crate::tui::events::{AppInput, poll_input};
use crate::tui::state::{RefSearchPhase, ResultsFocus, Screen, TuiState};
use crate::tui::terminal::{AppTerminal, init_terminal, restore_terminal};
use crate::tui::ui::render_app;

struct AnalysisHandles {
    progress_rx: Receiver<AnalysisProgress>,
    done_rx: Receiver<Vec<Track>>,
}

/// Estado raíz de la aplicación.
pub struct App {
    pub settings: AppSettings,
    pub state: TuiState,
    pub should_quit: bool,
    profiles: Vec<ReferenceProfile>,
    analysis_handles: Option<AnalysisHandles>,
}

impl App {
    /// Crea una nueva instancia de la aplicación con la configuración validada.
    pub fn new(settings: AppSettings) -> Self {
        Self {
            settings,
            state: TuiState::default(),
            should_quit: false,
            profiles: Vec::new(),
            analysis_handles: None,
        }
    }

    /// Ejecuta el bucle principal de la TUI asegurando la restauración de la terminal.
    pub fn run(&mut self) -> Result<(), AppError> {
        let mut terminal = init_terminal()?;

        let loop_result = self.event_loop(&mut terminal);
        let restore_result = restore_terminal(&mut terminal);

        loop_result?;
        restore_result?;
        Ok(())
    }

    fn event_loop(&mut self, terminal: &mut AppTerminal) -> Result<(), AppError> {
        while !self.should_quit {
            terminal.draw(|frame| render_app(frame, &self.state))?;

            if self.state.screen == Screen::Analyzing {
                self.poll_background_analysis();
            }

            let input = poll_input(Duration::from_millis(50))?;
            if input == AppInput::CtrlC {
                self.should_quit = true;
                continue;
            }
            if input != AppInput::None {
                self.handle_input(input);
            }
        }
        Ok(())
    }

    fn handle_input(&mut self, input: AppInput) {
        self.state.clear_messages();

        match self.state.screen {
            Screen::Welcome => self.handle_welcome(input),
            Screen::MusicDirInput => self.handle_music_dir(input),
            Screen::ScanSummary => self.handle_scan_summary(input),
            Screen::OutputDirInput => self.handle_output_dir(input),
            Screen::PlaylistConfig => self.handle_playlist_config(input),
            Screen::ReferenceSelection => self.handle_reference_selection(input),
            Screen::Analyzing => {}
            Screen::Results => self.handle_results(input),
            Screen::OverwriteConfirm => self.handle_overwrite_confirm(input),
            Screen::FinalSummary => {
                if matches!(
                    input,
                    AppInput::Enter | AppInput::Esc | AppInput::Char('q' | 'Q')
                ) {
                    self.should_quit = true;
                }
            }
        }
    }

    fn handle_welcome(&mut self, input: AppInput) {
        match input {
            AppInput::Enter => self.state.screen = Screen::MusicDirInput,
            AppInput::Esc | AppInput::Char('q' | 'Q') => self.should_quit = true,
            _ => {}
        }
    }

    fn handle_music_dir(&mut self, input: AppInput) {
        match input {
            AppInput::Esc => self.state.screen = Screen::Welcome,
            AppInput::Backspace => {
                self.state.music_dir_input.pop();
            }
            AppInput::Char(c) => {
                self.state.music_dir_input.push(c);
            }
            AppInput::Enter => {
                let path = PathBuf::from(self.state.music_dir_input.trim());
                match scan_directory(&path) {
                    Ok(res) if res.tracks.is_empty() => {
                        self.state.status_error = Some(
                            "No se encontraron archivos MP3, FLAC, WAV, OGG o M4A en el primer nivel."
                                .to_string(),
                        );
                    }
                    Ok(res) => {
                        self.state.music_dir = Some(res.directory.clone());
                        if self.state.output_dir_input.trim().is_empty() {
                            self.state.output_dir_input = res.directory.display().to_string();
                        }
                        self.state.tracks = res.tracks;
                        self.state.ignored_entries = res.ignored_entries;
                        self.state.playlist_count = 1;
                        self.state.selected_references.clear();
                        self.state.current_ref_index = 0;
                        self.state.screen = Screen::ScanSummary;
                    }
                    Err(e) => {
                        self.state.status_error = Some(e.to_string());
                    }
                }
            }
            _ => {}
        }
    }

    fn handle_scan_summary(&mut self, input: AppInput) {
        match input {
            AppInput::Esc => self.state.screen = Screen::MusicDirInput,
            AppInput::Enter => {
                if let Some(m) = &self.state.music_dir {
                    self.state.output_dir_input = m.display().to_string();
                }
                self.state.screen = Screen::OutputDirInput;
            }
            _ => {}
        }
    }

    fn handle_output_dir(&mut self, input: AppInput) {
        match input {
            AppInput::Esc => self.state.screen = Screen::ScanSummary,
            AppInput::Backspace => {
                self.state.output_dir_input.pop();
            }
            AppInput::Char(c) => {
                self.state.output_dir_input.push(c);
            }
            AppInput::Enter => {
                let raw = self.state.output_dir_input.trim();
                if raw.is_empty() {
                    self.state.status_error =
                        Some("El directorio de salida no puede estar vacío.".to_string());
                    return;
                }
                let path = PathBuf::from(raw);
                if path.exists() && !path.is_dir() {
                    self.state.status_error =
                        Some("La ruta de salida existe pero no es un directorio.".to_string());
                    return;
                }
                self.state.output_dir = Some(path);
                self.state.screen = Screen::PlaylistConfig;
            }
            _ => {}
        }
    }

    fn handle_playlist_config(&mut self, input: AppInput) {
        let max_playlists = self.state.tracks.len().max(1);
        match input {
            AppInput::Esc => self.state.screen = Screen::OutputDirInput,
            AppInput::Up => {
                if self.state.playlist_count < max_playlists {
                    self.state.playlist_count += 1;
                }
            }
            AppInput::Down => {
                if self.state.playlist_count > 1 {
                    self.state.playlist_count -= 1;
                }
            }
            AppInput::Left => {
                if let Some(lower) = TuiState::lower_similarity_level(self.state.similarity_level) {
                    self.state.similarity_level = lower;
                }
            }
            AppInput::Right => {
                if let Some(higher) = TuiState::higher_similarity_level(self.state.similarity_level)
                {
                    self.state.similarity_level = higher;
                }
            }
            AppInput::Char('1') => self.state.similarity_level = SimilarityLevel::Level1,
            AppInput::Char('2') => self.state.similarity_level = SimilarityLevel::Level2,
            AppInput::Char('3') => self.state.similarity_level = SimilarityLevel::Level3,
            AppInput::Char('4') => self.state.similarity_level = SimilarityLevel::Level4,
            AppInput::Enter => {
                self.state.selected_references.clear();
                self.state.current_ref_index = 0;
                self.state.ref_query.clear();
                self.state.ref_phase = RefSearchPhase::TypingQuery;
                self.state.screen = Screen::ReferenceSelection;
            }
            _ => {}
        }
    }

    fn handle_reference_selection(&mut self, input: AppInput) {
        match self.state.ref_phase.clone() {
            RefSearchPhase::TypingQuery => match input {
                AppInput::Esc => {
                    if let Some(prev) = self.state.selected_references.pop() {
                        let _ = prev;
                        self.state.current_ref_index =
                            self.state.current_ref_index.saturating_sub(1);
                        self.state.ref_query.clear();
                    } else {
                        self.state.screen = Screen::PlaylistConfig;
                    }
                }
                AppInput::Backspace => {
                    self.state.ref_query.pop();
                }
                AppInput::Char(c) => {
                    self.state.ref_query.push(c);
                }
                AppInput::Enter => {
                    let excluded: HashSet<TrackId> =
                        self.state.selected_references.iter().copied().collect();
                    match search_reference(&self.state.tracks, &self.state.ref_query, &excluded) {
                        ReferenceSearchResult::Exact(id) => {
                            self.state.ref_phase = RefSearchPhase::ConfirmExact(id);
                        }
                        ReferenceSearchResult::Multiple(candidates) => {
                            self.state.ref_phase = RefSearchPhase::ChooseMultiple {
                                candidates,
                                selected: 0,
                            };
                        }
                        ReferenceSearchResult::None => {
                            self.state.status_error = Some(
                                "No se encontraron coincidencias disponibles con ese nombre."
                                    .to_string(),
                            );
                        }
                    }
                }
                _ => {}
            },
            RefSearchPhase::ConfirmExact(id) => match input {
                AppInput::Esc => {
                    self.state.ref_phase = RefSearchPhase::TypingQuery;
                }
                AppInput::Enter => {
                    self.confirm_reference(id);
                }
                _ => {}
            },
            RefSearchPhase::ChooseMultiple {
                candidates,
                mut selected,
            } => match input {
                AppInput::Esc => {
                    self.state.ref_phase = RefSearchPhase::TypingQuery;
                }
                AppInput::Up => {
                    selected = selected.saturating_sub(1);
                    self.state.ref_phase = RefSearchPhase::ChooseMultiple {
                        candidates,
                        selected,
                    };
                }
                AppInput::Down => {
                    if selected + 1 < candidates.len() {
                        selected += 1;
                    }
                    self.state.ref_phase = RefSearchPhase::ChooseMultiple {
                        candidates,
                        selected,
                    };
                }
                AppInput::Enter => {
                    if let Some(&id) = candidates.get(selected) {
                        self.confirm_reference(id);
                    }
                }
                _ => {}
            },
        }
    }

    fn confirm_reference(&mut self, id: TrackId) {
        self.state.selected_references.push(id);
        self.state.ref_query.clear();
        self.state.ref_phase = RefSearchPhase::TypingQuery;

        if self.state.selected_references.len() >= self.state.playlist_count {
            self.start_background_analysis();
        } else {
            self.state.current_ref_index += 1;
        }
    }

    fn start_background_analysis(&mut self) {
        let needs_analysis = self
            .state
            .tracks
            .iter()
            .any(|t| t.analysis_status == AnalysisStatus::Pending);

        if !needs_analysis {
            self.finish_analysis_and_classify();
            return;
        }

        let (progress_tx, progress_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let mut tracks = self.state.tracks.clone();
        let settings = self.settings.analysis.clone();

        thread::spawn(move || {
            analyze_tracks_parallel(&mut tracks, &settings, Some(&progress_tx));
            let _ = done_tx.send(tracks);
        });

        self.state.analysis_progress = None;
        self.analysis_handles = Some(AnalysisHandles {
            progress_rx,
            done_rx,
        });
        self.state.screen = Screen::Analyzing;
    }

    fn poll_background_analysis(&mut self) {
        let Some(handles) = &self.analysis_handles else {
            return;
        };

        while let Ok(progress) = handles.progress_rx.try_recv() {
            self.state.analysis_progress = Some(progress);
        }

        if let Ok(updated_tracks) = handles.done_rx.try_recv() {
            self.state.tracks = updated_tracks;
            self.analysis_handles = None;
            self.finish_analysis_and_classify();
        }
    }

    fn finish_analysis_and_classify(&mut self) {
        let specs: Vec<PlaylistSpec> = self
            .state
            .selected_references
            .iter()
            .enumerate()
            .map(|(i, &ref_id)| PlaylistSpec {
                id: PlaylistId(i),
                output_name: format!("playlist_{}", i + 1),
                reference_track_id: ref_id,
            })
            .collect();

        match build_profiles(&self.state.tracks, &specs) {
            Ok(profiles) => {
                self.profiles = profiles;
                self.run_classification();
                self.state.screen = Screen::Results;
            }
            Err(err) => {
                self.state.status_error = Some(format!(
                    "Referencia inválida tras análisis ({err}). Elige otra referencia."
                ));
                self.state.selected_references.clear();
                self.state.current_ref_index = 0;
                self.state.ref_phase = RefSearchPhase::TypingQuery;
                self.state.screen = Screen::ReferenceSelection;
            }
        }
    }

    fn run_classification(&mut self) {
        let mut res = classify_tracks(
            &self.state.tracks,
            &self.profiles,
            self.state.similarity_level,
            &self.settings.matching,
        );
        populate_all_statistics(&mut res.playlists, &self.state.tracks);

        self.state.playlists = res.playlists;
        self.state.unassigned_tracks = res.unassigned_tracks;
        self.state.insufficient_data_tracks = res.insufficient_data_tracks;
        self.state.selected_playlist_idx = 0;
        self.state.results_focus = ResultsFocus::Playlists;
    }

    fn handle_results(&mut self, input: AppInput) {
        match input {
            AppInput::Up => {
                if self.state.selected_playlist_idx > 0 {
                    self.state.selected_playlist_idx -= 1;
                }
            }
            AppInput::Down => {
                if self.state.selected_playlist_idx + 1 < self.state.playlists.len() {
                    self.state.selected_playlist_idx += 1;
                }
            }
            AppInput::Tab => {
                self.state.results_focus = match self.state.results_focus {
                    ResultsFocus::Playlists => ResultsFocus::Unassigned,
                    ResultsFocus::Unassigned => ResultsFocus::Playlists,
                };
            }
            AppInput::Char(' ' | 'a' | 'A') => {
                if let Some(pl) = self
                    .state
                    .playlists
                    .get_mut(self.state.selected_playlist_idx)
                {
                    pl.confirmation = match pl.confirmation {
                        ConfirmationState::Accepted => ConfirmationState::Rejected,
                        ConfirmationState::Rejected | ConfirmationState::Pending => {
                            ConfirmationState::Accepted
                        }
                    };
                }
            }
            AppInput::Char('r' | 'R') => {
                if let Some(lower) = TuiState::lower_similarity_level(self.state.similarity_level) {
                    self.state.similarity_level = lower;
                    self.run_classification();
                    self.state.status_info = Some(format!(
                        "Reclasificado en memoria con nivel {} (sin volver a decodificar audio).",
                        lower as u8
                    ));
                } else {
                    self.state.status_error =
                        Some("Ya estás en el nivel más permisivo (Nivel 1).".to_string());
                }
            }
            AppInput::Char('s' | 'S') => {
                self.save_accepted_playlists(0, false);
            }
            AppInput::Char('q' | 'Q') | AppInput::Esc => {
                self.should_quit = true;
            }
            _ => {}
        }
    }

    fn handle_overwrite_confirm(&mut self, input: AppInput) {
        let Some(idx) = self.state.pending_overwrite_idx else {
            self.state.screen = Screen::Results;
            return;
        };

        match input {
            AppInput::Char('s' | 'S') | AppInput::Enter => {
                self.state.pending_overwrite_idx = None;
                self.save_accepted_playlists(idx, true);
            }
            AppInput::Char('n' | 'N') | AppInput::Esc => {
                self.state.pending_overwrite_idx = None;
                if let Some(pl) = self.state.playlists.get(idx) {
                    self.state.write_errors.push(format!(
                        "{}: omitida por el usuario (archivo existente)",
                        pl.output_name
                    ));
                }
                self.save_accepted_playlists(idx + 1, false);
            }
            _ => {}
        }
    }

    fn save_accepted_playlists(&mut self, start_idx: usize, overwrite_current: bool) {
        let Some(out_dir) = self.state.output_dir.clone() else {
            self.state.status_error = Some("Directorio de salida no configurado.".to_string());
            return;
        };

        let any_accepted = self
            .state
            .playlists
            .iter()
            .any(|p| p.confirmation == ConfirmationState::Accepted);

        if !any_accepted {
            self.state.status_error = Some(
                "No hay playlists aceptadas. Pulsa Space sobre una playlist para aceptarla."
                    .to_string(),
            );
            return;
        }

        if start_idx == 0 {
            self.state.saved_files.clear();
            self.state.write_errors.clear();
        }

        for idx in start_idx..self.state.playlists.len() {
            let pl = &self.state.playlists[idx];
            if pl.confirmation != ConfirmationState::Accepted {
                continue;
            }

            let allow_overwrite = overwrite_current && idx == start_idx;
            match write_m3u8(&out_dir, pl, &self.state.tracks, allow_overwrite) {
                Ok(path) => self.state.saved_files.push(path),
                Err(PlaylistError::FileAlreadyExists(_)) => {
                    self.state.pending_overwrite_idx = Some(idx);
                    self.state.screen = Screen::OverwriteConfirm;
                    return;
                }
                Err(e) => {
                    self.state
                        .write_errors
                        .push(format!("{}: {e}", pl.output_name));
                }
            }
        }

        self.state.screen = Screen::FinalSummary;
    }
}
