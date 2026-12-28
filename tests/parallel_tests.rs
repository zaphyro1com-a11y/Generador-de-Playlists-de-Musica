use std::f32::consts::PI;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::sync::mpsc;

use approx::assert_relative_eq;
use tempfile::TempDir;

use generador_de_playlist::audio::{analyze_tracks_parallel, analyze_tracks_sequential};
use generador_de_playlist::config::AnalysisSettings;
use generador_de_playlist::domain::track::AnalysisStatus;
use generador_de_playlist::scanner::scan_directory;

fn write_sine_wav(path: &Path, freq_hz: f32, duration_secs: f64) {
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

    for i in 0..num_samples {
        let s = 0.5 * (2.0 * PI * freq_hz * i as f32 / sample_rate as f32).sin();
        let pcm = (s * f32::from(i16::MAX)).round() as i16;
        file.write_all(&pcm.to_le_bytes()).unwrap();
    }
}

#[test]
fn parallel_analysis_matches_sequential_and_isolates_corrupt_files() {
    let tmp = TempDir::new().expect("temp dir");
    write_sine_wav(&tmp.path().join("01_220hz.wav"), 220.0, 2.0);
    write_sine_wav(&tmp.path().join("02_440hz.wav"), 440.0, 2.0);
    fs::write(tmp.path().join("03_corrupt.wav"), b"NOT_A_WAV").unwrap();
    write_sine_wav(&tmp.path().join("04_880hz.wav"), 880.0, 2.0);

    let mut seq_tracks = scan_directory(tmp.path()).expect("scan").tracks;
    let mut par_tracks = seq_tracks.clone();

    let settings = AnalysisSettings {
        max_parallel_jobs: Some(2),
        ..AnalysisSettings::default()
    };

    analyze_tracks_sequential(&mut seq_tracks, &settings, None);

    let (tx, rx) = mpsc::channel();
    analyze_tracks_parallel(&mut par_tracks, &settings, Some(&tx));
    drop(tx);

    let progress_events: Vec<_> = rx.iter().collect();
    assert_eq!(progress_events.len(), 4);
    assert_eq!(progress_events.iter().map(|e| e.completed).max(), Some(4));

    for (s, p) in seq_tracks.iter().zip(par_tracks.iter()) {
        assert_eq!(s.id, p.id);
        match (&s.analysis_status, &p.analysis_status) {
            (AnalysisStatus::Processed, AnalysisStatus::Processed) => {
                let sf = s.features.as_ref().unwrap();
                let pf = p.features.as_ref().unwrap();
                assert_relative_eq!(
                    sf.rms_energy.unwrap(),
                    pf.rms_energy.unwrap(),
                    epsilon = 1e-9
                );
                assert_relative_eq!(
                    sf.spectral_centroid.unwrap(),
                    pf.spectral_centroid.unwrap(),
                    epsilon = 1e-9
                );
            }
            (AnalysisStatus::Error(_), AnalysisStatus::Error(_)) => {}
            _ => panic!("Estado divergente para {:?}", s.file_name),
        }
    }

    assert!(matches!(
        par_tracks[2].analysis_status,
        AnalysisStatus::Error(_)
    ));
}
