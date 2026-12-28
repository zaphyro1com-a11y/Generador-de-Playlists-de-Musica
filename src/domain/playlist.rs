//! Entidades lógicas de playlist y su estado de confirmación.

use super::similarity::{SimilarityLevel, TrackMatch};
use super::track::TrackId;

/// Identificador interno de playlist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaylistId(pub usize);

/// Estado de confirmación por parte del usuario antes de escribir a disco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfirmationState {
    Pending,
    Accepted,
    Rejected,
}

/// Estadísticas calculadas de una playlist generada.
#[derive(Debug, Clone, Default)]
pub struct PlaylistStats {
    pub track_count: usize,
    pub total_duration_seconds: Option<f64>,
    pub missing_duration_count: usize,
    pub average_bpm: Option<f64>,
    pub bpm_contributing_tracks: usize,
    pub bpm_std_dev: Option<f64>,
    pub average_similarity: Option<f64>,
    pub similarity_contributing_tracks: usize,
}

/// Playlist lógica asociada a una canción de referencia.
#[derive(Debug, Clone)]
pub struct Playlist {
    pub id: PlaylistId,
    pub output_name: String,
    pub reference_track_id: TrackId,
    pub similarity_level: SimilarityLevel,
    pub assigned_tracks: Vec<TrackMatch>,
    pub stats: PlaylistStats,
    pub confirmation: ConfirmationState,
}
