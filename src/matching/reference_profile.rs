//! Construcción de perfiles de referencia por playlist.

use std::collections::HashSet;

use crate::domain::features::AudioFeatures;
use crate::domain::playlist::PlaylistId;
use crate::domain::track::{AnalysisStatus, Track, TrackId};
use crate::error::MatchingError;

/// Especificación inicial de una playlist solicitada por el usuario.
#[derive(Debug, Clone)]
pub struct PlaylistSpec {
    pub id: PlaylistId,
    pub output_name: String,
    pub reference_track_id: TrackId,
}

/// Perfil de características de la canción de referencia de una playlist.
#[derive(Debug, Clone)]
pub struct ReferenceProfile {
    pub playlist_id: PlaylistId,
    pub output_name: String,
    pub reference_track_id: TrackId,
    pub features: AudioFeatures,
}

/// Construye un `ReferenceProfile` único para cada playlist solicitada.
///
/// Valida que:
/// - Exista al menos una playlist.
/// - No se repita la misma canción como referencia en varias playlists.
/// - Cada referencia exista, haya sido procesada y cuente con características válidas.
pub fn build_profiles(
    tracks: &[Track],
    specs: &[PlaylistSpec],
) -> Result<Vec<ReferenceProfile>, MatchingError> {
    if specs.is_empty() {
        return Err(MatchingError::InvalidPlaylistCount(
            "Debe existir al menos una playlist".to_string(),
        ));
    }

    let mut seen_refs = HashSet::new();
    let mut profiles = Vec::with_capacity(specs.len());

    for spec in specs {
        if !seen_refs.insert(spec.reference_track_id) {
            return Err(MatchingError::InvalidReference(format!(
                "La canción {:?} está repetida como referencia",
                spec.reference_track_id
            )));
        }

        let track = tracks
            .iter()
            .find(|t| t.id == spec.reference_track_id)
            .ok_or_else(|| {
                MatchingError::InvalidReference(format!(
                    "No se encontró la referencia {:?}",
                    spec.reference_track_id
                ))
            })?;

        if track.analysis_status != AnalysisStatus::Processed {
            return Err(MatchingError::InvalidReference(track.file_name.clone()));
        }

        let features = track
            .features
            .clone()
            .ok_or_else(|| MatchingError::InvalidReference(track.file_name.clone()))?;

        profiles.push(ReferenceProfile {
            playlist_id: spec.id,
            output_name: spec.output_name.clone(),
            reference_track_id: spec.reference_track_id,
            features,
        });
    }

    Ok(profiles)
}
