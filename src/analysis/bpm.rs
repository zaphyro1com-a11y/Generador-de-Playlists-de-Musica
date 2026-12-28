//! Estimación de tempo (BPM) mediante envolvente de energía y autocorrelación.

/// Rango válido de BPM para la búsqueda.
const MIN_BPM: f64 = 45.0;
const MAX_BPM: f64 = 220.0;
/// Umbral mínimo de autocorrelación normalizada para considerar la estimación fiable.
const MIN_CONFIDENCE: f64 = 0.12;

/// Estima el tempo en BPM de un segmento mono `f32`.
///
/// Utiliza la envolvente de flujo de energía (rectificación de media onda) y
/// autocorrelación normalizada, con desambiguación básica de medio/doble tiempo.
/// Devuelve `None` si el segmento es demasiado corto o no presenta periodicidad rítmica fiable.
pub fn estimate_bpm(samples: &[f32], sample_rate: u32) -> Option<f64> {
    if sample_rate == 0 || samples.len() < sample_rate as usize * 2 {
        return None;
    }

    // Ventana ~20 ms, salto ~10 ms (~100 Hz de tasa de envolvente).
    let hop = ((f64::from(sample_rate) * 0.010).round() as usize).max(1);
    let win = (hop * 2).max(2);
    if samples.len() < win * 4 {
        return None;
    }

    let env_rate = f64::from(sample_rate) / hop as f64;

    // 1. Envolvente de energía RMS por bloques cortos.
    let mut energies = Vec::with_capacity(samples.len() / hop);
    for start in (0..=samples.len() - win).step_by(hop) {
        let sum_sq: f64 = samples[start..start + win]
            .iter()
            .map(|&s| f64::from(s) * f64::from(s))
            .sum();
        energies.push((sum_sq / win as f64).sqrt());
    }

    if energies.len() < 16 {
        return None;
    }

    let mean_energy: f64 = energies.iter().sum::<f64>() / energies.len() as f64;
    if mean_energy <= 1e-6 {
        return None;
    }

    // 2. Función de detección de transitorios (diferencia positiva de energía).
    let mut onset = Vec::with_capacity(energies.len() - 1);
    for w in energies.windows(2) {
        onset.push((w[1] - w[0]).max(0.0));
    }

    let onset_rms = (onset.iter().map(|v| v * v).sum::<f64>() / onset.len() as f64).sqrt();
    // Si no hay variación rítmica real respecto a la energía media (p.ej. tono continuo), no estimar BPM.
    if onset_rms / mean_energy < 0.02 {
        return None;
    }

    let mean: f64 = onset.iter().sum::<f64>() / onset.len() as f64;
    for v in &mut onset {
        *v -= mean;
    }

    let zero_lag: f64 = onset.iter().map(|v| v * v).sum();
    if zero_lag <= 1e-12 {
        return None;
    }

    // 3. Autocorrelación en el rango [MIN_BPM, MAX_BPM].
    let min_lag = ((60.0 * env_rate) / MAX_BPM).floor() as usize;
    let max_lag = ((60.0 * env_rate) / MIN_BPM).ceil() as usize;
    let max_lag = max_lag.min(onset.len() / 2);

    if min_lag >= max_lag || min_lag == 0 {
        return None;
    }

    let mut acf = vec![0.0f64; max_lag + 1];
    let mut best_lag = min_lag;
    let mut best_val = f64::NEG_INFINITY;

    for (lag, slot) in acf.iter_mut().enumerate().take(max_lag + 1).skip(min_lag) {
        let mut sum = 0.0;
        for i in 0..(onset.len() - lag) {
            sum += onset[i] * onset[i + lag];
        }
        let norm_val = sum / zero_lag;
        *slot = norm_val;
        if norm_val > best_val {
            best_val = norm_val;
            best_lag = lag;
        }
    }

    if best_val < MIN_CONFIDENCE {
        return None;
    }

    // 4. Desambiguación básica de medio/doble tiempo hacia el rango musical habitual [75, 165] BPM.
    let raw_bpm = 60.0 * env_rate / best_lag as f64;
    let mut chosen_bpm = raw_bpm;

    if raw_bpm < 75.0 {
        let half_lag = best_lag / 2;
        if half_lag >= min_lag && acf[half_lag] >= best_val * 0.85 {
            chosen_bpm = 60.0 * env_rate / half_lag as f64;
        }
    } else if raw_bpm > 165.0 {
        let double_lag = best_lag * 2;
        if double_lag <= max_lag && acf[double_lag] >= best_val * 0.85 {
            chosen_bpm = 60.0 * env_rate / double_lag as f64;
        }
    }

    Some(chosen_bpm)
}
