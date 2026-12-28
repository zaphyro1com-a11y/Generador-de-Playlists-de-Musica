use std::f32::consts::PI;
use std::fs::File;
use std::io::Write;
use std::path::Path;

use approx::assert_relative_eq;
use tempfile::TempDir;

use generador_de_playlist::analysis::{SegmentAnalyzer, estimate_bpm};
use generador_de_playlist::audio::extract_track_features;
use generador_de_playlist::config::AnalysisSettings;

fn write_wav_samples(path: &Path, sample_rate: u32, samples: &[f32]) {
    let data_bytes = (samples.len() * 2) as u32;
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

    for &s in samples {
        let pcm = (s.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        file.write_all(&pcm.to_le_bytes()).unwrap();
    }
}

#[test]
fn sine_440hz_produces_expected_centroid_rms_chroma_and_no_bpm() {
    let sample_rate = 44_100u32;
    let len = sample_rate as usize * 3;
    let amplitude = 0.5f32;
    let samples: Vec<f32> = (0..len)
        .map(|i| amplitude * (2.0 * PI * 440.0 * i as f32 / sample_rate as f32).sin())
        .collect();

    let mut analyzer = SegmentAnalyzer::new(sample_rate, 2048, 1024);
    let seg = analyzer.analyze_segment(&samples);

    let rms = seg.rms_energy.expect("rms");
    assert_relative_eq!(rms, f64::from(amplitude) / 2.0_f64.sqrt(), epsilon = 0.01);

    let centroid = seg.spectral_centroid.expect("centroid");
    assert!(
        (centroid - 440.0).abs() < 30.0,
        "centroid esperado cerca de 440 Hz, obtenido {centroid}"
    );

    let chroma = seg.chroma.expect("chroma");
    let norm: f64 = chroma.iter().map(|v| v * v).sum::<f64>().sqrt();
    assert_relative_eq!(norm, 1.0, epsilon = 1e-6);

    // A4 = índice 9 (C=0, C#=1, ..., A=9).
    let max_pitch_class = chroma
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map(|(idx, _)| idx)
        .unwrap();
    assert_eq!(max_pitch_class, 9);

    // Una onda senoidal continua no tiene pulsos rítmicos -> BPM debe ser None.
    assert!(seg.bpm.is_none());
}

#[test]
fn silence_marks_spectral_and_bpm_features_as_none() {
    let silence = vec![0.0f32; 44_100 * 3];
    let mut analyzer = SegmentAnalyzer::new(44_100, 2048, 1024);
    let seg = analyzer.analyze_segment(&silence);

    assert!(seg.bpm.is_none());
    assert!(seg.spectral_centroid.is_none());
    assert!(seg.spectral_rolloff.is_none());
    assert!(seg.chroma.is_none());
    assert!(seg.spectral_contrast.is_none());
}

#[test]
fn rhythmic_pulse_train_estimates_120_bpm() {
    let sample_rate = 22_050u32;
    let duration_secs = 8usize;
    let mut samples = vec![0.0f32; sample_rate as usize * duration_secs];

    // Pulsos cada 0.5 s => 120 BPM.
    let beat_interval = (sample_rate / 2) as usize;
    let pulse_len = (sample_rate / 40) as usize; // 25 ms de tono corto por pulso
    for beat_start in (0..samples.len()).step_by(beat_interval) {
        for j in 0..pulse_len {
            if beat_start + j < samples.len() {
                let env = 1.0 - (j as f32 / pulse_len as f32);
                samples[beat_start + j] =
                    0.8 * env * (2.0 * PI * 220.0 * j as f32 / sample_rate as f32).sin();
            }
        }
    }

    let bpm = estimate_bpm(&samples, sample_rate).expect("bpm detected");
    assert!(
        (bpm - 120.0).abs() <= 3.0,
        "BPM esperado ~120, obtenido {bpm}"
    );
}

#[test]
fn extract_track_features_is_deterministic_and_handles_very_short_tracks() {
    let tmp = TempDir::new().expect("temp dir");
    let wav_path = tmp.path().join("short_tone.wav");

    // 500 muestras (< fft_size 2048) a 22050 Hz.
    let samples: Vec<f32> = (0..500)
        .map(|i| 0.4 * (2.0 * PI * 880.0 * i as f32 / 22_050.0).sin())
        .collect();
    write_wav_samples(&wav_path, 22_050, &samples);

    let settings = AnalysisSettings::default();
    let (meta1, feat1) = extract_track_features(&wav_path, &settings).expect("run 1");
    let (_meta2, feat2) = extract_track_features(&wav_path, &settings).expect("run 2");

    assert_eq!(meta1.sample_rate, 22_050);
    assert_relative_eq!(
        feat1.rms_energy.unwrap(),
        feat2.rms_energy.unwrap(),
        epsilon = 1e-6
    );
    assert_relative_eq!(
        feat1.spectral_centroid.unwrap(),
        feat2.spectral_centroid.unwrap(),
        epsilon = 1e-6
    );
}
