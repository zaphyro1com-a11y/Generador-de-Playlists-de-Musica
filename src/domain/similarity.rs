//! Tipos para niveles de similitud y resultado de emparejamiento.

use super::playlist::PlaylistId;
use super::track::TrackId;

/// Escala ordenada de similitud (1 = más permisivo, 4 = más estricto).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SimilarityLevel {
    Level1 = 1,
    Level2 = 2,
    Level3 = 3,
    Level4 = 4,
}

impl SimilarityLevel {
    /// Índice base cero para consultar arreglos de umbrales `[Level1, Level2, Level3, Level4]`.
    pub const fn as_index(self) -> usize {
        (self as usize) - 1
    }
}

/// Motivo por el cual una comparación no resultó en asignación.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RejectionReason {
    InsufficientData,
    BelowThreshold,
}

/// Resultado de comparar una canción contra el perfil de una playlist.
#[derive(Debug, Clone)]
pub struct TrackMatch {
    pub track_id: TrackId,
    pub playlist_id: PlaylistId,
    pub normalized_distance: f64,
    pub similarity_percent: f64,
    pub accepted: bool,
    pub rejection_reason: Option<RejectionReason>,
}
