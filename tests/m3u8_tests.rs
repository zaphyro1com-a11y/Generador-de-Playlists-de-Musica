use std::fs;
use std::path::PathBuf;

use approx::assert_relative_eq;
use tempfile::TempDir;

use generador_de_playlist::domain::features::AudioFeatures;
use generador_de_playlist::domain::playlist::{
    ConfirmationState, Playlist, PlaylistId, PlaylistStats,
};
use generador_de_playlist::domain::similarity::{RejectionReason, SimilarityLevel, TrackMatch};
use generador_de_playlist::domain::track::{AnalysisStatus, AudioFormat, Track, TrackId};
use generador_de_playlist::error::PlaylistError;
use generador_de_playlist::playlist::{compute_statistics, write_m3u8};

fn make_track(
    id: usize,
    dir: &std::path::Path,
    name: &str,
    duration: Option<f64>,
    bpm: Option<f64>,
) -> Track {
    let path = dir.join(name);
    fs::write(&path, b"AUDIO_DATA_ORIGINAL").expect("write dummy audio");
    Track {
        id: TrackId(id),
        path,
        file_name: name.to_string(),
        format: AudioFormat::Mp3,
        duration_seconds: duration,
        sample_rate: Some(44_100),
        channels: Some(2),
        features: Some(AudioFeatures {
            bpm,
            ..AudioFeatures::default()
        }),
        analysis_status: AnalysisStatus::Processed,
    }
}

#[test]
fn statistics_compute_population_std_dev_missing_durations_and_exclude_ref_similarity() {
    let tmp = TempDir::new().unwrap();
    let tracks = vec![
        make_track(0, tmp.path(), "00_Ref.mp3", Some(200.0), Some(100.0)),
        make_track(1, tmp.path(), "01_Match.mp3", Some(150.0), Some(120.0)),
        make_track(2, tmp.path(), "02_NoDurNoBpm.mp3", None, None),
    ];

    let playlist = Playlist {
        id: PlaylistId(0),
        output_name: "MiMix".to_string(),
        reference_track_id: TrackId(0),
        similarity_level: SimilarityLevel::Level2,
        assigned_tracks: vec![
            TrackMatch {
                track_id: TrackId(1),
                playlist_id: PlaylistId(0),
                normalized_distance: 0.2,
                similarity_percent: 80.0,
                accepted: true,
                rejection_reason: None,
            },
            TrackMatch {
                track_id: TrackId(2),
                playlist_id: PlaylistId(0),
                normalized_distance: 0.4,
                similarity_percent: 60.0,
                accepted: true,
                rejection_reason: None,
            },
        ],
        stats: PlaylistStats::default(),
        confirmation: ConfirmationState::Accepted,
    };

    let stats = compute_statistics(&playlist, &tracks);
    assert_eq!(stats.track_count, 3);
    assert_relative_eq!(stats.total_duration_seconds.unwrap(), 350.0, epsilon = 1e-9);
    assert_eq!(stats.missing_duration_count, 1);

    // BPMs válidos: 100.0 y 120.0 -> media = 110.0, sigma_pob = 10.0.
    assert_eq!(stats.bpm_contributing_tracks, 2);
    assert_relative_eq!(stats.average_bpm.unwrap(), 110.0, epsilon = 1e-9);
    assert_relative_eq!(stats.bpm_std_dev.unwrap(), 10.0, epsilon = 1e-9);

    // Similitud promedio excluye la referencia: (80 + 60) / 2 = 70.0.
    assert_eq!(stats.similarity_contributing_tracks, 2);
    assert_relative_eq!(stats.average_similarity.unwrap(), 70.0, epsilon = 1e-9);
}

#[test]
fn writes_valid_utf8_m3u8_without_duplicates_or_silent_overwrite() {
    let music_dir = TempDir::new().unwrap();
    let out_dir = TempDir::new().unwrap();

    let tracks = vec![
        make_track(
            0,
            music_dir.path(),
            "Referencia Ñandú.mp3",
            Some(245.4),
            Some(120.0),
        ),
        make_track(
            1,
            music_dir.path(),
            "Canción Aceptada.flac",
            Some(180.0),
            Some(122.0),
        ),
        make_track(2, music_dir.path(), "Rechazada.wav", Some(90.0), Some(80.0)),
    ];

    let playlist = Playlist {
        id: PlaylistId(0),
        output_name: "Playlist_Única".to_string(),
        reference_track_id: TrackId(0),
        similarity_level: SimilarityLevel::Level2,
        assigned_tracks: vec![
            // Duplicado accidental de la referencia y canción aceptada + canción rechazada.
            TrackMatch {
                track_id: TrackId(0),
                playlist_id: PlaylistId(0),
                normalized_distance: 0.0,
                similarity_percent: 100.0,
                accepted: true,
                rejection_reason: None,
            },
            TrackMatch {
                track_id: TrackId(1),
                playlist_id: PlaylistId(0),
                normalized_distance: 0.2,
                similarity_percent: 85.0,
                accepted: true,
                rejection_reason: None,
            },
            TrackMatch {
                track_id: TrackId(2),
                playlist_id: PlaylistId(0),
                normalized_distance: 1.5,
                similarity_percent: 10.0,
                accepted: false,
                rejection_reason: Some(RejectionReason::BelowThreshold),
            },
        ],
        stats: PlaylistStats::default(),
        confirmation: ConfirmationState::Accepted,
    };

    let written_path: PathBuf =
        write_m3u8(out_dir.path(), &playlist, &tracks, false).expect("write ok");
    assert_eq!(written_path, out_dir.path().join("Playlist_Única.m3u8"));

    let content = fs::read_to_string(&written_path).expect("read utf8");
    let expected = "#EXTM3U\n#EXTINF:245,Referencia Ñandú\nReferencia Ñandú.mp3\n#EXTINF:180,Canción Aceptada\nCanción Aceptada.flac\n";
    assert_eq!(content, expected);

    // No debe sobrescribir silenciosamente si overwrite = false.
    assert!(matches!(
        write_m3u8(out_dir.path(), &playlist, &tracks, false),
        Err(PlaylistError::FileAlreadyExists(_))
    ));

    // Con overwrite = true sí permite sobrescribir.
    assert!(write_m3u8(out_dir.path(), &playlist, &tracks, true).is_ok());

    // Verificar que los archivos originales de audio no fueron alterados.
    for track in &tracks {
        assert_eq!(
            fs::read(&track.path).unwrap(),
            b"AUDIO_DATA_ORIGINAL",
            "El archivo original {} fue modificado",
            track.file_name
        );
    }
}
