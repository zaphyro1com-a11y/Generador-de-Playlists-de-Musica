//! Análisis espectral y temporal por ventanas usando RustFFT y ventana Hann.

use std::f32::consts::PI;
use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

use crate::analysis::aggregation::SegmentFeatures;
use crate::analysis::bpm::estimate_bpm;
use crate::analysis::chroma::compute_chroma;

/// Umbral mínimo de RMS por debajo del cual un segmento se considera silencio.
const SILENCE_RMS_THRESHOLD: f64 = 1e-5;
/// Proporción de energía espectral acumulada para el cálculo de Spectral Rolloff (85%).
const ROLLOFF_ENERGY_RATIO: f64 = 0.85;
/// Cuantil para picos y valles en Spectral Contrast (20%).
const CONTRAST_ALPHA: f64 = 0.20;

/// Analizador reutilizable para extraer características de segmentos mono `f32`.
///
/// Reutiliza el plan FFT de `rustfft`, la ventana Hann y los buffers complejos
/// para evitar asignaciones repetidas.
pub struct SegmentAnalyzer {
    sample_rate: u32,
    fft_size: usize,
    hop_size: usize,
    hann_window: Vec<f32>,
    fft: Arc<dyn Fft<f32>>,
    fft_buffer: Vec<Complex<f32>>,
    fft_scratch: Vec<Complex<f32>>,
    magnitudes: Vec<f64>,
}

impl SegmentAnalyzer {
    /// Crea un analizador para una frecuencia de muestreo y tamaño FFT dados.
    ///
    /// # Panics
    /// Si `fft_size == 0` o `hop_size == 0`.
    pub fn new(sample_rate: u32, fft_size: usize, hop_size: usize) -> Self {
        assert!(fft_size > 0, "fft_size debe ser > 0");
        assert!(hop_size > 0, "hop_size debe ser > 0");

        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);
        let scratch_len = fft.get_inplace_scratch_len();

        let hann_window = build_hann_window(fft_size);
        let half_bins = fft_size / 2 + 1;

        Self {
            sample_rate,
            fft_size,
            hop_size,
            hann_window,
            fft,
            fft_buffer: vec![Complex::new(0.0, 0.0); fft_size],
            fft_scratch: vec![Complex::new(0.0, 0.0); scratch_len],
            magnitudes: vec![0.0; half_bins],
        }
    }

    /// Extrae características de un segmento de muestras mono `f32`.
    pub fn analyze_segment(&mut self, samples: &[f32]) -> SegmentFeatures {
        if samples.is_empty() {
            return SegmentFeatures::default();
        }

        let rms = compute_rms(samples);
        if rms < SILENCE_RMS_THRESHOLD {
            // Silencio: no inventar características espectrales, chroma ni BPM.
            return SegmentFeatures {
                rms_energy: Some(rms),
                ..SegmentFeatures::default()
            };
        }

        let zcr = compute_zcr(samples);
        let bpm = estimate_bpm(samples, self.sample_rate);

        // Si el segmento es más corto que fft_size, rellenamos con ceros una ventana única.
        let mut centroids = Vec::new();
        let mut rolloffs = Vec::new();
        let mut chroma_accum = [0.0f64; 12];
        let mut chroma_frames = 0usize;
        let mut contrast_accum = vec![0.0f64; 6];
        let mut contrast_frames = 0usize;

        let frame_starts: Vec<usize> = if samples.len() < self.fft_size {
            vec![0]
        } else {
            (0..=samples.len() - self.fft_size)
                .step_by(self.hop_size)
                .collect()
        };

        for start in frame_starts {
            self.compute_frame_spectrum(&samples[start..samples.len().min(start + self.fft_size)]);

            let total_mag: f64 = self.magnitudes.iter().skip(1).sum();
            if total_mag <= 1e-9 {
                continue;
            }

            if let Some(c) =
                compute_spectral_centroid(&self.magnitudes, self.sample_rate, self.fft_size)
            {
                centroids.push(c);
            }
            if let Some(r) =
                compute_spectral_rolloff(&self.magnitudes, self.sample_rate, self.fft_size)
            {
                rolloffs.push(r);
            }
            if let Some(ch) = compute_chroma(&self.magnitudes, self.sample_rate, self.fft_size) {
                for (acc, v) in chroma_accum.iter_mut().zip(ch.iter()) {
                    *acc += *v;
                }
                chroma_frames += 1;
            }
            if let Some(sc) =
                compute_spectral_contrast(&self.magnitudes, self.sample_rate, self.fft_size)
            {
                for (acc, v) in contrast_accum.iter_mut().zip(sc.iter()) {
                    *acc += *v;
                }
                contrast_frames += 1;
            }
        }

        let spectral_centroid = mean_opt(&centroids);
        let spectral_rolloff = mean_opt(&rolloffs);

        let chroma = if chroma_frames > 0 {
            let norm: f64 = chroma_accum.iter().map(|v| v * v).sum::<f64>().sqrt();
            if norm > 1e-9 {
                let mut out = [0.0f64; 12];
                for (o, a) in out.iter_mut().zip(chroma_accum.iter()) {
                    *o = *a / norm;
                }
                Some(out)
            } else {
                None
            }
        } else {
            None
        };

        let spectral_contrast = if contrast_frames > 0 {
            Some(
                contrast_accum
                    .into_iter()
                    .map(|v| v / contrast_frames as f64)
                    .collect(),
            )
        } else {
            None
        };

        SegmentFeatures {
            bpm,
            rms_energy: Some(rms),
            spectral_centroid,
            spectral_rolloff,
            zero_crossing_rate: Some(zcr),
            chroma,
            spectral_contrast,
        }
    }

    fn compute_frame_spectrum(&mut self, frame: &[f32]) {
        for (i, slot) in self.fft_buffer.iter_mut().enumerate() {
            let sample = frame.get(i).copied().unwrap_or(0.0);
            slot.re = sample * self.hann_window[i];
            slot.im = 0.0;
        }

        self.fft
            .process_with_scratch(&mut self.fft_buffer, &mut self.fft_scratch);

        for (bin, c) in self
            .magnitudes
            .iter_mut()
            .zip(self.fft_buffer.iter().take(self.fft_size / 2 + 1))
        {
            *bin = f64::from(c.norm());
        }
    }
}

/// Construye una ventana de Hann simétrica de longitud `size`.
pub fn build_hann_window(size: usize) -> Vec<f32> {
    if size <= 1 {
        return vec![1.0; size];
    }
    let denom = (size - 1) as f32;
    (0..size)
        .map(|n| 0.5 * (1.0 - (2.0 * PI * n as f32 / denom).cos()))
        .collect()
}

/// Energía cuadrática media (RMS) en escala lineal [0.0, 1.0].
pub fn compute_rms(samples: &[f32]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples.iter().map(|&s| f64::from(s) * f64::from(s)).sum();
    (sum_sq / samples.len() as f64).sqrt()
}

/// Tasa de cruces por cero (Zero Crossing Rate) en [0.0, 1.0].
pub fn compute_zcr(samples: &[f32]) -> f64 {
    if samples.len() < 2 {
        return 0.0;
    }
    let crossings = samples
        .windows(2)
        .filter(|w| (w[0] >= 0.0 && w[1] < 0.0) || (w[0] < 0.0 && w[1] >= 0.0))
        .count();
    crossings as f64 / (samples.len() - 1) as f64
}

fn compute_spectral_centroid(magnitudes: &[f64], sample_rate: u32, fft_size: usize) -> Option<f64> {
    let bin_hz = f64::from(sample_rate) / fft_size as f64;
    let mut weighted_sum = 0.0;
    let mut mag_sum = 0.0;

    for (k, &mag) in magnitudes.iter().enumerate().skip(1) {
        weighted_sum += (k as f64 * bin_hz) * mag;
        mag_sum += mag;
    }

    if mag_sum <= 1e-9 {
        None
    } else {
        Some(weighted_sum / mag_sum)
    }
}

fn compute_spectral_rolloff(magnitudes: &[f64], sample_rate: u32, fft_size: usize) -> Option<f64> {
    let total_energy: f64 = magnitudes.iter().skip(1).map(|&m| m * m).sum();
    if total_energy <= 1e-12 {
        return None;
    }

    let threshold = total_energy * ROLLOFF_ENERGY_RATIO;
    let bin_hz = f64::from(sample_rate) / fft_size as f64;
    let mut cumulative = 0.0;

    for (k, &mag) in magnitudes.iter().enumerate().skip(1) {
        cumulative += mag * mag;
        if cumulative >= threshold {
            return Some(k as f64 * bin_hz);
        }
    }

    Some((magnitudes.len().saturating_sub(1)) as f64 * bin_hz)
}

fn compute_spectral_contrast(
    magnitudes: &[f64],
    sample_rate: u32,
    fft_size: usize,
) -> Option<Vec<f64>> {
    // 6 bandas octavadas desde 0 Hz hasta Nyquist.
    let nyquist = f64::from(sample_rate) * 0.5;
    let edges = [
        0.0,
        200.0_f64.min(nyquist),
        400.0_f64.min(nyquist),
        800.0_f64.min(nyquist),
        1600.0_f64.min(nyquist),
        3200.0_f64.min(nyquist),
        nyquist,
    ];
    let bin_hz = f64::from(sample_rate) / fft_size as f64;
    let mut bands = Vec::with_capacity(6);

    for win in edges.windows(2) {
        let low_bin = ((win[0] / bin_hz).floor() as usize).max(1);
        let high_bin = ((win[1] / bin_hz).ceil() as usize).min(magnitudes.len());
        if high_bin <= low_bin {
            bands.push(0.0);
            continue;
        }

        let mut band_mags: Vec<f64> = magnitudes[low_bin..high_bin].to_vec();
        band_mags.sort_by(|a, b| a.total_cmp(b));

        let k_count = ((band_mags.len() as f64) * CONTRAST_ALPHA).ceil() as usize;
        let k_count = k_count.max(1).min(band_mags.len());

        let valley_mean: f64 = band_mags[..k_count].iter().sum::<f64>() / k_count as f64;
        let peak_mean: f64 =
            band_mags[band_mags.len() - k_count..].iter().sum::<f64>() / k_count as f64;

        let contrast_db = 20.0 * ((peak_mean + 1e-9) / (valley_mean + 1e-9)).log10();
        bands.push(contrast_db.clamp(0.0, 60.0));
    }

    Some(bands)
}

fn mean_opt(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}
