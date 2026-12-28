//! Clasificador exclusivo y determinista sobre vectores de características en memoria.

use std::collections::HashSet;

use crate::config::MatchingSettings;
use crate::domain::playlist::{ConfirmationState, Playlist, PlaylistStats};
use crate::domain::similarity::{RejectionReason, SimilarityLevel, TrackMatch};
use crate::domain::track::{AnalysisStatus, Track, TrackId};
use crate::matching::reference_profile::ReferenceProfile;
use crate::matching::threshold::{ComparisonOutcome, compare_features, max_distance_for_level};

/// Resultado completo de una ejecución de clasificación.
#[derive(Debug, Clone)]
pub struct ClassificationResult {
    pub level: SimilarityLevel,
    pub playlists: Vec<Playlist>,
    pub unassigned_tracks: Vec<TrackId>,
    pub insufficient_data_tracks: Vec<TrackId>,
}

/// Clasifica todas las canciones válidas (excluyendo las referencias) contra los perfiles.
///
/// - Opera exclusivamente sobre los `AudioFeatures` ya calculados en memoria.
/// - Cada canción se asigna como máximo a una playlist (la de menor distancia normalizada).
/// - Empates se resuelven determinísticamente por menor `PlaylistId`.
/// - Canciones por debajo del umbral o con datos insuficientes quedan sin asignar.
pub fn classify_tracks(
    tracks: &[Track],
    profiles: &[ReferenceProfile],
    level: SimilarityLevel,
    settings: &MatchingSettings,
) -> ClassificationResult {
    let max_dist = max_distance_for_level(level, settings);
    let reference_ids: HashSet<TrackId> = profiles.iter().map(|p| p.reference_track_id).collect();

    let mut playlists: Vec<Playlist> = profiles
        .iter()
        .map(|p| Playlist {
            id: p.playlist_id,
            output_name: p.output_name.clone(),
            reference_track_id: p.reference_track_id,
            similarity_level: level,
            assigned_tracks: Vec::new(),
            stats: PlaylistStats::default(),
            confirmation: ConfirmationState::Pending,
        })
        .collect();

    let mut unassigned_tracks = Vec::new();
    let mut insufficient_data_tracks = Vec::new();

    for track in tracks {
        if reference_ids.contains(&track.id) {
            continue;
        }
        if track.analysis_status != AnalysisStatus::Processed {
            continue;
        }

        let Some(features) = track.features.as_ref() else {
            insufficient_data_tracks.push(track.id);
            continue;
        };

        let mut best_match: Option<(usize, TrackMatch)> = None;
        let mut had_any_valid_comparison = false;

        for (p_idx, profile) in profiles.iter().enumerate() {
            match compare_features(features, &profile.features, settings) {
                ComparisonOutcome::InsufficientData => continue,
                ComparisonOutcome::Valid {
                    normalized_distance,
                    similarity_percent,
                    ..
                } => {
                    had_any_valid_comparison = true;
                    if normalized_distance > max_dist {
                        continue;
                    }

                    let candidate = TrackMatch {
                        track_id: track.id,
                        playlist_id: profile.playlist_id,
                        normalized_distance,
                        similarity_percent,
                        accepted: true,
                        rejection_reason: None,
                    };

                    let is_better = match &best_match {
                        None => true,
                        Some((_, current)) => {
                            normalized_distance < current.normalized_distance
                                || ((normalized_distance - current.normalized_distance).abs()
                                    <= 1e-12
                                    && profile.playlist_id < current.playlist_id)
                        }
                    };

                    if is_better {
                        best_match = Some((p_idx, candidate));
                    }
                }
            }
        }

        if let Some((p_idx, track_match)) = best_match {
            playlists[p_idx].assigned_tracks.push(track_match);
        } else if !had_any_valid_comparison {
            insufficient_data_tracks.push(track.id);
        } else {
            unassigned_tracks.push(track.id);
        }
    }

    // Orden determinista dentro de cada playlist: mayor similitud primero, desempate por TrackId.
    for playlist in &mut playlists {
        playlist.assigned_tracks.sort_by(|a, b| {
            b.similarity_percent
                .total_cmp(&a.similarity_percent)
                .then_with(|| a.track_id.cmp(&b.track_id))
        });
    }

    let _ = RejectionReason::BelowThreshold;

    ClassificationResult {
        level,
        playlists,
        unassigned_tracks,
        insufficient_data_tracks,
    }
}
