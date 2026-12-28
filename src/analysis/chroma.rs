//! Extracción de vector Chroma de 12 clases de altura musical (C..B).
//!
//! Frecuencia de referencia: A4 = 440.0 Hz (nota MIDI 69).
//! Rango analizado: 65.0 Hz (aprox. C2) a 2100.0 Hz (aprox. C7), cubriendo
//! fundamentales y armónicos primarios con normalización L2.

/// Frecuencia de referencia A4 en Hz.
const A4_HZ: f64 = 440.0;
const MIN_CHROMA_HZ: f64 = 65.0;
const MAX_CHROMA_HZ: f64 = 2100.0;

/// Calcula el vector Chroma (12 dimensiones) normalizado L2 a partir de magnitudes FFT.
///
/// Devuelve `None` si no hay energía suficiente en el rango tonal.
pub fn compute_chroma(magnitudes: &[f64], sample_rate: u32, fft_size: usize) -> Option<[f64; 12]> {
    if magnitudes.is_empty() || sample_rate == 0 || fft_size == 0 {
        return None;
    }

    let bin_hz = f64::from(sample_rate) / fft_size as f64;
    let mut chroma = [0.0f64; 12];

    for (k, &mag) in magnitudes.iter().enumerate().skip(1) {
        let freq = k as f64 * bin_hz;
        if !(MIN_CHROMA_HZ..=MAX_CHROMA_HZ).contains(&freq) || mag <= 0.0 {
            continue;
        }

        let midi = 69.0 + 12.0 * (freq / A4_HZ).log2();
        let nearest_midi = midi.round();
        let dist_semitones = (midi - nearest_midi).abs();

        // Ponderación gaussiana suave centrada en el semitono exacto.
        let weight = (-0.5 * (dist_semitones / 0.25).powi(2)).exp();
        let pitch_class = (nearest_midi as i32).rem_euclid(12) as usize;

        chroma[pitch_class] += mag * mag * weight;
    }

    let norm: f64 = chroma.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm <= 1e-12 {
        return None;
    }

    for val in &mut chroma {
        *val /= norm;
    }

    Some(chroma)
}
