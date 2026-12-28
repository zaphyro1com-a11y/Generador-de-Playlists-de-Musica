//! Agregación de características entre los segmentos de una canción.

use crate::domain::features::AudioFeatures;

/// Características calculadas para un único segmento temporal.
#[derive(Debug, Clone, Default)]
pub struct SegmentFeatures {
    pub bpm: Option<f64>,
    pub rms_energy: Option<f64>,
    pub spectral_centroid: Option<f64>,
    pub spectral_rolloff: Option<f64>,
    pub zero_crossing_rate: Option<f64>,
    pub chroma: Option<[f64; 12]>,
    pub spectral_contrast: Option<Vec<f64>>,
}

/// Agrega los vectores de cada segmento en un `AudioFeatures` representativo.
///
/// Se utiliza la **mediana** para características escalares y espectrales por su
/// robustez frente a intros, silencios o cambios puntuales. Las características
/// sin datos válidos en ningún segmento se mantienen como `None`.
pub fn aggregate_segments(segments: &[SegmentFeatures]) -> AudioFeatures {
    let bpms: Vec<f64> = segments.iter().filter_map(|s| s.bpm).collect();
    let bpm = median(&bpms);
    let bpm_std = population_std_dev(&bpms);

    let rms_vals: Vec<f64> = segments.iter().filter_map(|s| s.rms_energy).collect();
    let centroid_vals: Vec<f64> = segments
        .iter()
        .filter_map(|s| s.spectral_centroid)
        .collect();
    let rolloff_vals: Vec<f64> = segments.iter().filter_map(|s| s.spectral_rolloff).collect();
    let zcr_vals: Vec<f64> = segments
        .iter()
        .filter_map(|s| s.zero_crossing_rate)
        .collect();

    let chroma = aggregate_chroma(segments);
    let spectral_contrast = aggregate_contrast(segments);

    AudioFeatures {
        bpm,
        bpm_std,
        rms_energy: median(&rms_vals),
        spectral_centroid: median(&centroid_vals),
        spectral_rolloff: median(&rolloff_vals),
        zero_crossing_rate: median(&zcr_vals),
        chroma,
        spectral_contrast,
    }
}

fn aggregate_chroma(segments: &[SegmentFeatures]) -> Option<[f64; 12]> {
    let valid: Vec<&[f64; 12]> = segments.iter().filter_map(|s| s.chroma.as_ref()).collect();
    if valid.is_empty() {
        return None;
    }

    let mut out = [0.0f64; 12];
    for (dim, slot) in out.iter_mut().enumerate() {
        let vals: Vec<f64> = valid.iter().map(|c| c[dim]).collect();
        *slot = median(&vals).unwrap_or(0.0);
    }

    let norm: f64 = out.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm <= 1e-12 {
        return None;
    }
    for v in &mut out {
        *v /= norm;
    }
    Some(out)
}

fn aggregate_contrast(segments: &[SegmentFeatures]) -> Option<Vec<f64>> {
    let valid: Vec<&Vec<f64>> = segments
        .iter()
        .filter_map(|s| s.spectral_contrast.as_ref())
        .collect();
    if valid.is_empty() {
        return None;
    }

    let bands = valid[0].len();
    if bands == 0 || valid.iter().any(|v| v.len() != bands) {
        return None;
    }

    let mut out = Vec::with_capacity(bands);
    for b in 0..bands {
        let vals: Vec<f64> = valid.iter().map(|v| v[b]).collect();
        out.push(median(&vals).unwrap_or(0.0));
    }
    Some(out)
}

/// Mediana de una lista de valores finitos.
pub fn median(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_by(|a, b| a.total_cmp(b));
    let mid = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        Some((sorted[mid - 1] + sorted[mid]) * 0.5)
    } else {
        Some(sorted[mid])
    }
}

fn population_std_dev(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
    Some(var.sqrt())
}
