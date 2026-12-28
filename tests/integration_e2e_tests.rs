use std::collections::HashSet;
use std::f32::consts::PI;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use tempfile::TempDir;

use generador_de_playlist::audio::analyze_tracks_parallel;
use generador_de_playlist::config::AppSettings;
use generador_de_playlist::domain::playlist::PlaylistId;
use generador_de_playlist::domain::similarity::SimilarityLevel;
use generador_de_playlist::domain::track::AnalysisStatus;
use generador_de_playlist::error::PlaylistError;
use generador_de_playlist::matching::{PlaylistSpec, build_profiles, classify_tracks};
use generador_de_playlist::playlist::{populate_all_statistics, write_m3u8};
use generador_de_playlist::scanner::{ReferenceSearchResult, scan_directory, search_reference};

fn write_pulse_wav(path: &Path, freq_hz: f32, bpm: f64, duration_secs: f64) {
    let sample_rate = 22_050u32;
    let num_samples = (f64::from(sample_rate) * duration_secs).round() as usize;
    let data_bytes = (num_samples * 2) as u32;
    let riff_size = 36 + data_bytes;

    let mut file = File::create(path).expect("create wav");
    file.write_all(b"RIFF").unwrap();
    file.write_all(&riff_size.to_le_bytes()).unwrap();
    file.write_all(b"WAVE").unwrap();
    file.write_all(b"fmt ").unwrap();
    file.write_all(&16u32.to_le_bytes()).unwrap();
    file.write_all(&1u16.to_le_bytes()).unwrap();
    file.write_all(&1u16.to_le_bytes()).unwrap();
    file.write_all(&sample_rate.to_le_bytes()).unwrap();
    file.write_all(&(sample_rate * 2).to_le_bytes()).unwrap();
    file.write_all(&2u16.to_le_bytes()).unwrap();
    file.write_all(&16u16.to_le_bytes()).unwrap();
    file.write_all(b"data").unwrap();
    file.write_all(&data_bytes.to_le_bytes()).unwrap();

    let beat_samples = ((60.0 / bpm) * f64::from(sample_rate)).round() as usize;
    let pulse_len = (sample_rate / 25) as usize;

    for i in 0..num_samples {
        let pos_in_beat = i % beat_samples.max(1);
        let env = if pos_in_beat < pulse_len {
            1.0 - (pos_in_beat as f32 / pulse_len as f32)
        } else {
            0.15
        };
        let s = 0.6 * env * (2.0 * PI * freq_hz * i as f32 / sample_rate as f32).sin();
        let pcm = (s * f32::from(i16::MAX)).round() as i16;
        file.write_all(&pcm.to_le_bytes()).unwrap();
    }
}

fn transcode(src_wav: &Path, dst: &Path, args: &[&str]) {
    let status = Command::new("ffmpeg")
        .arg("-y")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(src_wav)
        .args(args)
        .arg(dst)
        .status()
        .expect("ffmpeg must be installed");
    assert!(status.success(), "ffmpeg failed for {}", dst.display());
}

#[test]
fn end_to_end_mixed_formats_unicode_reclassify_and_integrity() {
    let music_dir = TempDir::new().unwrap();
    let out_dir = TempDir::new().unwrap();
    let staging = TempDir::new().unwrap();

    // Subcarpeta que debe ignorarse.
    let sub = music_dir.path().join("Subcarpeta Ignorada");
    fs::create_dir(&sub).unwrap();
    write_pulse_wav(&sub.join("oculta.wav"), 440.0, 120.0, 3.0);

    // 5 formatos con nombres Unicode y espacios + 1 archivo corrupto.
    let wav_a = staging.path().join("a.wav");
    let wav_b = staging.path().join("b.wav");
    write_pulse_wav(&wav_a, 440.0, 120.0, 4.0);
    write_pulse_wav(&wav_b, 1760.0, 160.0, 4.0);

    let f_ref = music_dir.path().join("01 Referencia A (Ñandú).wav");
    fs::copy(&wav_a, &f_ref).unwrap();
    transcode(&wav_a, &music_dir.path().join("02 Similar A.mp3"), &[]);
    transcode(&wav_a, &music_dir.path().join("03 Similar A.flac"), &[]);
    transcode(&wav_b, &music_dir.path().join("04 Distinta B.ogg"), &[]);
    transcode(
        &wav_b,
        &music_dir.path().join("05 Distinta B.m4a"),
        &["-c:a", "aac"],
    );
    fs::write(music_dir.path().join("06 Corrupta.mp3"), b"CORRUPT_AUDIO").unwrap();

    // Guardar hashes/bytes originales para comprobar integridad final.
    let original_snapshot: Vec<(std::path::PathBuf, Vec<u8>)> = fs::read_dir(music_dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .map(|p| {
            let bytes = fs::read(&p).unwrap();
            (p, bytes)
        })
        .collect();

    // 1. Escaneo de primer nivel.
    let scan = scan_directory(music_dir.path()).expect("scan ok");
    assert_eq!(scan.tracks.len(), 6);
    assert_eq!(scan.ignored_entries, 1); // Subcarpeta Ignorada

    // 2. Búsqueda de referencias.
    let excluded = HashSet::new();
    let ref_a_id = match search_reference(&scan.tracks, "01 Referencia A (Ñandú).wav", &excluded)
    {
        ReferenceSearchResult::Exact(id) => id,
        other => panic!("Esperaba Exact para ref A, obtuve {other:?}"),
    };

    // 3. Análisis paralelo.
    let mut tracks = scan.tracks;
    let settings = AppSettings::default();
    let t0 = Instant::now();
    analyze_tracks_parallel(&mut tracks, &settings.analysis, None);
    let elapsed = t0.elapsed();
    assert!(elapsed.as_secs_f64() < 30.0);

    // La corrupta debe fallar de forma aislada; las 5 válidas deben procesarse.
    let processed_count = tracks
        .iter()
        .filter(|t| t.analysis_status == AnalysisStatus::Processed)
        .count();
    assert_eq!(processed_count, 5);

    // 4. Perfiles y clasificación (Nivel 4 -> reintento en memoria a Nivel 1).
    let specs = vec![PlaylistSpec {
        id: PlaylistId(0),
        output_name: "Playlist_A".to_string(),
        reference_track_id: ref_a_id,
    }];
    let profiles = build_profiles(&tracks, &specs).expect("profiles ok");

    let mut res_l4 = classify_tracks(
        &tracks,
        &profiles,
        SimilarityLevel::Level4,
        &settings.matching,
    );
    populate_all_statistics(&mut res_l4.playlists, &tracks);

    let mut res_l1 = classify_tracks(
        &tracks,
        &profiles,
        SimilarityLevel::Level1,
        &settings.matching,
    );
    populate_all_statistics(&mut res_l1.playlists, &tracks);

    assert!(res_l1.playlists[0].stats.track_count >= res_l4.playlists[0].stats.track_count);
    assert!(res_l1.playlists[0].stats.track_count >= 2);

    // 5. Escritura M3U8 y verificación de integridad de originales.
    let m3u8_path = write_m3u8(out_dir.path(), &res_l1.playlists[0], &tracks, false).unwrap();
    let m3u8_content = fs::read_to_string(&m3u8_path).unwrap();
    assert!(m3u8_content.starts_with("#EXTM3U\n"));
    assert!(m3u8_content.contains("01 Referencia A (Ñandú).wav"));
    assert!(!m3u8_content.contains("06 Corrupta.mp3"));

    for (path, orig_bytes) in original_snapshot {
        assert_eq!(
            fs::read(&path).unwrap(),
            orig_bytes,
            "Archivo original modificado: {}",
            path.display()
        );
    }
}

#[test]
fn edge_cases_empty_dir_empty_playlist_and_write_error() {
    let empty_dir = TempDir::new().unwrap();
    let scan = scan_directory(empty_dir.path()).unwrap();
    assert!(scan.tracks.is_empty());

    // Error de escritura cuando la ruta de salida apunta a un archivo existente en lugar de directorio.
    let tmp = TempDir::new().unwrap();
    let file_as_dir = tmp.path().join("no_es_directorio");
    fs::write(&file_as_dir, b"x").unwrap();

    let wav_path = tmp.path().join("solo.wav");
    write_pulse_wav(&wav_path, 440.0, 120.0, 2.0);
    let mut tracks = scan_directory(tmp.path()).unwrap().tracks;
    let settings = AppSettings::default();
    analyze_tracks_parallel(&mut tracks, &settings.analysis, None);

    let specs = vec![PlaylistSpec {
        id: PlaylistId(0),
        output_name: "Sola".to_string(),
        reference_track_id: tracks[0].id,
    }];
    let profiles = build_profiles(&tracks, &specs).unwrap();
    let mut res = classify_tracks(
        &tracks,
        &profiles,
        SimilarityLevel::Level4,
        &settings.matching,
    );
    populate_all_statistics(&mut res.playlists, &tracks);

    // Playlist solo contiene la referencia (track_count == 1, average_similarity == None).
    assert_eq!(res.playlists[0].stats.track_count, 1);
    assert!(res.playlists[0].stats.average_similarity.is_none());

    assert!(matches!(
        write_m3u8(&file_as_dir, &res.playlists[0], &tracks, false),
        Err(PlaylistError::WriteFailed { .. })
    ));
}
