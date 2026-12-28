//! Cálculo de estadísticas por playlist (conteo, duración, BPM y similitud).

use std::collections::HashSet;

use crate::domain::playlist::{Playlist, PlaylistStats};
use crate::domain::track::{Track, TrackId};

/// Calcula las estadísticas completas de `playlist` a partir de `tracks`.
///
/// - `track_count` incluye la canción de referencia y las canciones aceptadas.
/// - `total_duration_seconds` suma las duraciones disponibles; `missing_duration_count`
///   indica cuántas canciones carecen de duración fiable para no presentar una suma incompleta como exacta.
/// - `average_bpm` y `bpm_std_dev` (desviación estándar poblacional) se calculan solo sobre BPM válidos.
/// - `average_similarity` promedia las similitudes excluyendo la canción de referencia.
pub fn compute_statistics(playlist: &Playlist, tracks: &[Track]) -> PlaylistStats {
    let mut ordered_ids: Vec<TrackId> = Vec::with_capacity(1 + playlist.assigned_tracks.len());
    let mut seen: HashSet<TrackId> = HashSet::new();

    if seen.insert(playlist.reference_track_id) {
        ordered_ids.push(playlist.reference_track_id);
    }
    for m in &playlist.assigned_tracks {
        if m.accepted && seen.insert(m.track_id) {
            ordered_ids.push(m.track_id);
        }
    }

    let mut total_duration = 0.0f64;
    let mut has_any_duration = false;
    let mut missing_duration_count = 0usize;
    let mut bpms: Vec<f64> = Vec::new();

    for id in &ordered_ids {
        if let Some(track) = tracks.iter().find(|t| t.id == *id) {
            match track.duration_seconds {
                Some(d) if d.is_finite() && d >= 0.0 => {
                    total_duration += d;
                    has_any_duration = true;
                }
                _ => {
                    missing_duration_count += 1;
                }
            }

            if let Some(bpm) = track.features.as_ref().and_then(|f| f.bpm)
                && bpm.is_finite()
                && bpm > 0.0
            {
                bpms.push(bpm);
            }
        }
    }

    let bpm_contributing_tracks = bpms.len();
    let (average_bpm, bpm_std_dev) = if bpms.is_empty() {
        (None, None)
    } else {
        let mean = bpms.iter().sum::<f64>() / bpms.len() as f64;
        let variance = bpms.iter().map(|b| (b - mean).powi(2)).sum::<f64>() / bpms.len() as f64;
        (Some(mean), Some(variance.sqrt()))
    };

    // Similitud promedio excluyendo la referencia para no inflar el resultado.
    let sims: Vec<f64> = playlist
        .assigned_tracks
        .iter()
        .filter(|m| m.accepted && m.track_id != playlist.reference_track_id)
        .map(|m| m.similarity_percent)
        .filter(|s| s.is_finite())
        .collect();

    let similarity_contributing_tracks = sims.len();
    let average_similarity = if sims.is_empty() {
        None
    } else {
        Some(sims.iter().sum::<f64>() / sims.len() as f64)
    };

    PlaylistStats {
        track_count: ordered_ids.len(),
        total_duration_seconds: if has_any_duration {
            Some(total_duration)
        } else {
            None
        },
        missing_duration_count,
        average_bpm,
        bpm_contributing_tracks,
        bpm_std_dev,
        average_similarity,
        similarity_contributing_tracks,
    }
}

/// Rellena el campo `stats` de todas las playlists generadas.
pub fn populate_all_statistics(playlists: &mut [Playlist], tracks: &[Track]) {
    for playlist in playlists {
        playlist.stats = compute_statistics(playlist, tracks);
    }
}
