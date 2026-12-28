use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

use generador_de_playlist::audio::{AudioStreamDecoder, for_each_segment, plan_segments};
use generador_de_playlist::config::AnalysisSettings;
use generador_de_playlist::error::AudioError;

/// Genera un archivo WAV PCM de 16 bits mono con una onda senoidal de 440 Hz.
fn write_sine_wav(path: &Path, sample_rate: u32, duration_secs: f64) {
    let num_samples = (f64::from(sample_rate) * duration_secs).round() as usize;
    let data_bytes = (num_samples * 2) as u32;
    let riff_size = 36 + data_bytes;

    let mut file = File::create(path).expect("create wav");
    file.write_all(b"RIFF").unwrap();
    file.write_all(&riff_size.to_le_bytes()).unwrap();
    file.write_all(b"WAVE").unwrap();
    file.write_all(b"fmt ").unwrap();
    file.write_all(&16u32.to_le_bytes()).unwrap(); // PCM chunk size
    file.write_all(&1u16.to_le_bytes()).unwrap(); // PCM format
    file.write_all(&1u16.to_le_bytes()).unwrap(); // 1 channel
    file.write_all(&sample_rate.to_le_bytes()).unwrap();
    file.write_all(&(sample_rate * 2).to_le_bytes()).unwrap(); // byte rate
    file.write_all(&2u16.to_le_bytes()).unwrap(); // block align
    file.write_all(&16u16.to_le_bytes()).unwrap(); // bits per sample
    file.write_all(b"data").unwrap();
    file.write_all(&data_bytes.to_le_bytes()).unwrap();

    for i in 0..num_samples {
        let t = i as f64 / f64::from(sample_rate);
        let sample = (2.0 * std::f64::consts::PI * 440.0 * t).sin() * 0.5;
        let pcm = (sample * f64::from(i16::MAX)).round() as i16;
        file.write_all(&pcm.to_le_bytes()).unwrap();
    }
}

fn transcode_with_ffmpeg(src_wav: &Path, dst: &Path, extra_args: &[&str]) -> PathBuf {
    let status = Command::new("ffmpeg")
        .arg("-y")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(src_wav)
        .args(extra_args)
        .arg(dst)
        .status()
        .expect("ffmpeg must be available for decoder format tests");
    assert!(
        status.success(),
        "ffmpeg failed converting to {}",
        dst.display()
    );
    dst.to_path_buf()
}

#[test]
fn decodes_all_five_required_formats() {
    let tmp = TempDir::new().expect("temp dir");
    let wav_path = tmp.path().join("tone.wav");
    write_sine_wav(&wav_path, 44_100, 2.0);

    let mp3_path = transcode_with_ffmpeg(&wav_path, &tmp.path().join("tone.mp3"), &[]);
    let flac_path = transcode_with_ffmpeg(&wav_path, &tmp.path().join("tone.flac"), &[]);
    let ogg_path = transcode_with_ffmpeg(&wav_path, &tmp.path().join("tone.ogg"), &[]);
    let m4a_path = transcode_with_ffmpeg(&wav_path, &tmp.path().join("tone.m4a"), &["-c:a", "aac"]);

    for path in [&wav_path, &mp3_path, &flac_path, &ogg_path, &m4a_path] {
        let mut decoder = AudioStreamDecoder::open(path)
            .unwrap_or_else(|e| panic!("No se pudo abrir {}: {e}", path.display()));
        let meta = decoder.metadata().clone();
        assert_eq!(
            meta.sample_rate,
            44_100,
            "sample_rate en {}",
            path.display()
        );

        let mut block = Vec::new();
        let mut total_samples = 0usize;
        while decoder
            .next_mono_block(&mut block)
            .unwrap_or_else(|e| panic!("Error decodificando {}: {e}", path.display()))
        {
            total_samples += block.len();
        }
        assert_eq!(
            decoder.metadata().channels,
            Some(1),
            "channels en {}",
            path.display()
        );
        assert!(
            total_samples > 44_100,
            "Se esperaban > 1s de muestras en {}, se obtuvieron {total_samples}",
            path.display()
        );
    }
}

#[test]
fn corrupt_and_empty_files_return_controlled_errors() {
    let tmp = TempDir::new().expect("temp dir");

    let empty_mp3 = tmp.path().join("empty.mp3");
    File::create(&empty_mp3).unwrap();
    assert!(matches!(
        AudioStreamDecoder::open(&empty_mp3),
        Err(AudioError::UnsupportedFormat(_))
    ));

    let garbage_flac = tmp.path().join("corrupt.flac");
    fs::write(&garbage_flac, b"NOT_A_FLAC_FILE_1234567890").unwrap();
    assert!(AudioStreamDecoder::open(&garbage_flac).is_err());

    let missing = tmp.path().join("missing.wav");
    assert!(matches!(
        AudioStreamDecoder::open(&missing),
        Err(AudioError::OpenFailed { .. })
    ));
}

#[test]
fn segmenter_reads_bounded_segments_and_adapts_to_short_tracks() {
    let tmp = TempDir::new().expect("temp dir");

    // Canción de 12 s: solicitamos 3 segmentos de 2 s cada uno.
    let long_wav = tmp.path().join("long.wav");
    write_sine_wav(&long_wav, 22_050, 12.0);

    let settings = AnalysisSettings {
        segment_count: 3,
        segment_duration_secs: 2.0,
        ..AnalysisSettings::default()
    };

    let mut seg_lengths = Vec::new();
    let meta = for_each_segment(&long_wav, &settings, |_idx, samples, sr| {
        assert_eq!(sr, 22_050);
        seg_lengths.push(samples.len());
        Ok(())
    })
    .expect("for_each_segment long");

    assert_eq!(meta.sample_rate, 22_050);
    assert_eq!(seg_lengths.len(), 3);
    for len in &seg_lengths {
        assert_eq!(*len, 44_100); // 2 s * 22_050 Hz
    }

    // Canción corta de 1 s: no debe duplicar segmentos.
    let short_wav = tmp.path().join("short.wav");
    write_sine_wav(&short_wav, 22_050, 1.0);

    let mut short_lengths = Vec::new();
    for_each_segment(&short_wav, &settings, |_idx, samples, _sr| {
        short_lengths.push(samples.len());
        Ok(())
    })
    .expect("for_each_segment short");

    assert_eq!(short_lengths.len(), 1);
    assert_eq!(short_lengths[0], 22_050);

    // Planificación pura con duración desconocida produce 1 segmento acotado.
    let unknown_plan = plan_segments(None, 44_100, 5, 20.0);
    assert_eq!(unknown_plan.len(), 1);
    assert_eq!(unknown_plan[0].start_sample, 0);
}
