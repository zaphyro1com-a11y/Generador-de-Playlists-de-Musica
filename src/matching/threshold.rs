//! Distancia normalizada ponderada, similitud porcentual y umbrales por nivel (1–4).

use crate::config::MatchingSettings;
use crate::domain::features::AudioFeatures;
use crate::domain::similarity::SimilarityLevel;

/// Resultado de comparar dos vectores `AudioFeatures`.
#[derive(Debug, Clone, PartialEq)]
pub enum ComparisonOutcome {
    Valid {
        normalized_distance: f64,
        similarity_percent: f64,
        valid_features_used: usize,
    },
    InsufficientData,
}

/// Devuelve la distancia máxima aceptada para un `SimilarityLevel`.
///
/// Nivel 1 es el más permisivo (mayor distancia) y Nivel 4 el más estricto (menor distancia).
pub fn max_distance_for_level(level: SimilarityLevel, settings: &MatchingSettings) -> f64 {
    settings.level_max_distances[level.as_index()]
}

/// Convierte una distancia normalizada `D >= 0` a similitud porcentual `S = 100 * exp(-k * D)`.
pub fn distance_to_similarity(distance: f64, decay_k: f64) -> f64 {
    (100.0 * (-decay_k * distance.max(0.0)).exp()).clamp(0.0, 100.0)
}

/// Calcula la distancia normalizada ponderada entre dos vectores `AudioFeatures`.
///
/// - Excluye características ausentes (`None`) en cualquiera de los dos vectores.
/// - Renormaliza los pesos sobre las características presentes.
/// - Exige al menos `settings.min_valid_features` características válidas.
/// - Trata `chroma` (12D) mediante distancia coseno, no como escalar.
pub fn compare_features(
    a: &AudioFeatures,
    b: &AudioFeatures,
    settings: &MatchingSettings,
) -> ComparisonOutcome {
    let w = &settings.weights;
    let s = &settings.scales;

    let mut weighted_sq_sum = 0.0;
    let mut weight_sum = 0.0;
    let mut valid_count = 0usize;

    let mut add_scalar = |va: Option<f64>, vb: Option<f64>, weight: f64, scale: f64| {
        if let (Some(x), Some(y)) = (va, vb)
            && weight > 0.0
            && scale > 0.0
            && x.is_finite()
            && y.is_finite()
        {
            let d = (x - y) / scale;
            weighted_sq_sum += weight * d * d;
            weight_sum += weight;
            valid_count += 1;
        }
    };

    add_scalar(a.bpm, b.bpm, w.bpm, s.bpm);
    add_scalar(a.rms_energy, b.rms_energy, w.rms_energy, s.rms_energy);
    add_scalar(
        a.spectral_centroid,
        b.spectral_centroid,
        w.spectral_centroid,
        s.spectral_centroid,
    );
    add_scalar(
        a.spectral_rolloff,
        b.spectral_rolloff,
        w.spectral_rolloff,
        s.spectral_rolloff,
    );
    add_scalar(
        a.zero_crossing_rate,
        b.zero_crossing_rate,
        w.zero_crossing_rate,
        s.zero_crossing_rate,
    );

    if let (Some(ca), Some(cb)) = (a.chroma.as_ref(), b.chroma.as_ref())
        && w.chroma > 0.0
        && let Some(d_chroma) = chroma_cosine_distance(ca, cb)
    {
        weighted_sq_sum += w.chroma * d_chroma * d_chroma;
        weight_sum += w.chroma;
        valid_count += 1;
    }

    if let (Some(sa), Some(sb)) = (a.spectral_contrast.as_ref(), b.spectral_contrast.as_ref())
        && w.spectral_contrast > 0.0
        && s.spectral_contrast > 0.0
        && !sa.is_empty()
        && sa.len() == sb.len()
    {
        let rms_diff = (sa
            .iter()
            .zip(sb.iter())
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            / sa.len() as f64)
            .sqrt();
        let d = rms_diff / s.spectral_contrast;
        weighted_sq_sum += w.spectral_contrast * d * d;
        weight_sum += w.spectral_contrast;
        valid_count += 1;
    }

    if valid_count < settings.min_valid_features || weight_sum <= 1e-12 {
        return ComparisonOutcome::InsufficientData;
    }

    let normalized_distance = (weighted_sq_sum / weight_sum).sqrt();
    let similarity_percent =
        distance_to_similarity(normalized_distance, settings.similarity_decay_k);

    ComparisonOutcome::Valid {
        normalized_distance,
        similarity_percent,
        valid_features_used: valid_count,
    }
}

/// Distancia coseno en `[0.0, 1.0]` para vectores Chroma de 12 dimensiones.
fn chroma_cosine_distance(a: &[f64; 12], b: &[f64; 12]) -> Option<f64> {
    let norm_a: f64 = a.iter().map(|v| v * v).sum::<f64>().sqrt();
    let norm_b: f64 = b.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm_a <= 1e-12 || norm_b <= 1e-12 {
        return None;
    }
    let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let cos_sim = (dot / (norm_a * norm_b)).clamp(-1.0, 1.0);
    Some((1.0 - cos_sim).clamp(0.0, 1.0))
}
