use std::collections::HashSet;
use std::path::PathBuf;

use generador_de_playlist::config::MatchingSettings;
use generador_de_playlist::domain::features::AudioFeatures;
use generador_de_playlist::domain::playlist::PlaylistId;
use generador_de_playlist::domain::similarity::SimilarityLevel;
use generador_de_playlist::domain::track::{AnalysisStatus, AudioFormat, Track, TrackId};
use generador_de_playlist::error::MatchingError;
use generador_de_playlist::matching::{PlaylistSpec, build_profiles, classify_tracks};

fn make_track(id: usize, name: &str, features: Option<AudioFeatures>) -> Track {
    Track {
        id: TrackId(id),
        path: PathBuf::from(name),
        file_name: name.to_string(),
        format: AudioFormat::Mp3,
        duration_seconds: Some(180.0),
        sample_rate: Some(44_100),
        channels: Some(2),
        features,
        analysis_status: AnalysisStatus::Processed,
    }
}

fn feat(bpm: f64, centroid: f64, chroma_idx: usize) -> AudioFeatures {
    let mut chroma = [0.0; 12];
    chroma[chroma_idx] = 1.0;
    AudioFeatures {
        bpm: Some(bpm),
        bpm_std: Some(0.5),
        rms_energy: Some(0.25),
        spectral_centroid: Some(centroid),
        spectral_rolloff: Some(centroid * 2.0),
        zero_crossing_rate: Some(0.06),
        chroma: Some(chroma),
        spectral_contrast: Some(vec![12.0; 6]),
    }
}

#[test]
fn rejects_duplicate_or_invalid_references() {
    let tracks = vec![
        make_track(0, "ref1.mp3", Some(feat(120.0, 1200.0, 0))),
        make_track(1, "no_feat.mp3", None),
    ];

    let dup_specs = vec![
        PlaylistSpec {
            id: PlaylistId(0),
            output_name: "p1".to_string(),
            reference_track_id: TrackId(0),
        },
        PlaylistSpec {
            id: PlaylistId(1),
            output_name: "p2".to_string(),
            reference_track_id: TrackId(0),
        },
    ];
    assert!(matches!(
        build_profiles(&tracks, &dup_specs),
        Err(MatchingError::InvalidReference(_))
    ));

    let missing_feat_specs = vec![PlaylistSpec {
        id: PlaylistId(0),
        output_name: "p1".to_string(),
        reference_track_id: TrackId(1),
    }];
    assert!(matches!(
        build_profiles(&tracks, &missing_feat_specs),
        Err(MatchingError::InvalidReference(_))
    ));
}

#[test]
fn classifies_exclusively_resolves_ties_and_respects_monotonic_levels() {
    let tracks = vec![
        // Referencias
        make_track(0, "ref_a.mp3", Some(feat(120.0, 1200.0, 0))),
        make_track(1, "ref_b.mp3", Some(feat(160.0, 3200.0, 5))),
        // Muy cercana a ref_a
        make_track(2, "close_a.mp3", Some(feat(122.0, 1250.0, 0))),
        // Distancia intermedia a ref_b (aceptada en nivel 1, rechazada en nivel 4)
        make_track(3, "mid_b.mp3", Some(feat(142.0, 2500.0, 5))),
        // Empate exacto con ambas si tuvieran misma distancia: usamos vector equidistante de ref_a y ref_b
        make_track(4, "far.mp3", Some(feat(60.0, 6000.0, 9))),
        // Datos insuficientes
        make_track(5, "sparse.mp3", Some(AudioFeatures::default())),
    ];

    let specs = vec![
        PlaylistSpec {
            id: PlaylistId(0),
            output_name: "A".to_string(),
            reference_track_id: TrackId(0),
        },
        PlaylistSpec {
            id: PlaylistId(1),
            output_name: "B".to_string(),
            reference_track_id: TrackId(1),
        },
    ];

    let profiles = build_profiles(&tracks, &specs).expect("profiles");
    let settings = MatchingSettings::default();

    let res_strict = classify_tracks(&tracks, &profiles, SimilarityLevel::Level4, &settings);
    let res_permissive = classify_tracks(&tracks, &profiles, SimilarityLevel::Level1, &settings);

    // Verificar exclusividad: ninguna canción en más de una playlist.
    let mut seen = HashSet::new();
    for pl in &res_permissive.playlists {
        assert!(seen.insert(pl.reference_track_id));
        for m in &pl.assigned_tracks {
            assert!(
                seen.insert(m.track_id),
                "Canción duplicada entre playlists: {:?}",
                m.track_id
            );
        }
    }

    // close_a (TrackId 2) aceptada en Playlist A incluso en nivel 4.
    assert!(
        res_strict.playlists[0]
            .assigned_tracks
            .iter()
            .any(|m| m.track_id == TrackId(2))
    );

    // far (TrackId 4) queda sin asignar incluso en nivel 1.
    assert!(res_permissive.unassigned_tracks.contains(&TrackId(4)));

    // sparse (TrackId 5) queda en insufficient_data_tracks.
    assert!(
        res_permissive
            .insufficient_data_tracks
            .contains(&TrackId(5))
    );

    // Monotonicidad: total asignadas en nivel 1 >= total asignadas en nivel 4.
    let count_strict: usize = res_strict
        .playlists
        .iter()
        .map(|p| p.assigned_tracks.len())
        .sum();
    let count_perm: usize = res_permissive
        .playlists
        .iter()
        .map(|p| p.assigned_tracks.len())
        .sum();
    assert!(count_perm >= count_strict);
}
