//! Estructuras de configuración persistente y parámetros calibrables.

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::ConfigError;

/// Configuración global de la aplicación.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
#[derive(Default)]
pub struct AppSettings {
    pub analysis: AnalysisSettings,
    pub matching: MatchingSettings,
}

impl AppSettings {
    /// Carga la configuración desde un archivo TOML y valida sus parámetros.
    pub fn from_toml_file(path: &Path) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path).map_err(|source| ConfigError::ReadFailed {
            path: path.to_path_buf(),
            source,
        })?;
        let settings: Self = toml::from_str(&content)?;
        settings.validate()?;
        Ok(settings)
    }

    /// Valida invariantes básicos de la configuración.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.analysis.segment_count == 0 {
            return Err(ConfigError::InvalidValue(
                "segment_count debe ser mayor que 0".to_string(),
            ));
        }
        if self.analysis.segment_duration_secs <= 0.0 {
            return Err(ConfigError::InvalidValue(
                "segment_duration_secs debe ser mayor que 0".to_string(),
            ));
        }
        if self.analysis.fft_size == 0 || !self.analysis.fft_size.is_power_of_two() {
            return Err(ConfigError::InvalidValue(
                "fft_size debe ser una potencia de dos mayor que 0".to_string(),
            ));
        }
        if self.matching.similarity_decay_k <= 0.0 {
            return Err(ConfigError::InvalidValue(
                "similarity_decay_k debe ser mayor que 0".to_string(),
            ));
        }
        // Verificar monotonicidad de umbrales: nivel 1 (más permisivo) >= nivel 2 >= nivel 3 >= nivel 4 (más estricto)
        let t = &self.matching.level_max_distances;
        if !(t[0] >= t[1] && t[1] >= t[2] && t[2] >= t[3] && t[3] > 0.0) {
            return Err(ConfigError::InvalidValue(
                "Los umbrales de distancia para niveles 1..4 deben ser positivos y decrecientes"
                    .to_string(),
            ));
        }
        Ok(())
    }
}

/// Parámetros de segmentación y extracción DSP.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AnalysisSettings {
    /// Número objetivo de segmentos distribuidos por canción.
    pub segment_count: usize,
    /// Duración objetivo de cada segmento en segundos.
    pub segment_duration_secs: f64,
    /// Tamaño de ventana FFT (potencia de dos).
    pub fft_size: usize,
    /// Salto entre ventanas FFT en muestras.
    pub hop_size: usize,
    /// Límite opcional de hilos paralelos para Rayon (None = automático).
    pub max_parallel_jobs: Option<usize>,
}

impl Default for AnalysisSettings {
    fn default() -> Self {
        Self {
            segment_count: 5,
            segment_duration_secs: 20.0,
            fft_size: 2048,
            hop_size: 1024,
            max_parallel_jobs: None,
        }
    }
}

/// Pesos, escalas de normalización y umbrales para la clasificación.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MatchingSettings {
    /// Factor `k` en S(A,B) = 100 * exp(-k * D(A,B)).
    pub similarity_decay_k: f64,
    /// Cantidad mínima de características válidas requeridas para comparar.
    pub min_valid_features: usize,
    /// Distancia máxima permitida para niveles [1, 2, 3, 4].
    pub level_max_distances: [f64; 4],
    /// Pesos por característica.
    pub weights: FeatureWeights,
    /// Escalas de normalización R_i por característica.
    pub scales: FeatureScales,
}

impl Default for MatchingSettings {
    fn default() -> Self {
        Self {
            similarity_decay_k: 1.5,
            min_valid_features: 3,
            level_max_distances: [1.20, 0.90, 0.65, 0.45],
            weights: FeatureWeights::default(),
            scales: FeatureScales::default(),
        }
    }
}

/// Escalas de normalización centralizadas (R_i) para cada característica.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FeatureScales {
    pub bpm: f64,
    pub rms_energy: f64,
    pub spectral_centroid: f64,
    pub spectral_rolloff: f64,
    pub zero_crossing_rate: f64,
    pub spectral_contrast: f64,
}

impl Default for FeatureScales {
    fn default() -> Self {
        Self {
            bpm: 40.0,
            rms_energy: 0.25,
            spectral_centroid: 2000.0,
            spectral_rolloff: 4000.0,
            zero_crossing_rate: 0.15,
            spectral_contrast: 15.0,
        }
    }
}

/// Pesos centralizados para el cálculo de distancia ponderada.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FeatureWeights {
    pub bpm: f64,
    pub rms_energy: f64,
    pub spectral_centroid: f64,
    pub spectral_rolloff: f64,
    pub zero_crossing_rate: f64,
    pub chroma: f64,
    pub spectral_contrast: f64,
}

impl Default for FeatureWeights {
    fn default() -> Self {
        Self {
            bpm: 1.5,
            rms_energy: 1.0,
            spectral_centroid: 1.2,
            spectral_rolloff: 1.0,
            zero_crossing_rate: 0.8,
            chroma: 1.4,
            spectral_contrast: 1.1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn default_settings_are_valid() {
        let settings = AppSettings::default();
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn invalid_fft_size_is_rejected() {
        let mut settings = AppSettings::default();
        settings.analysis.fft_size = 1500;
        assert!(settings.validate().is_err());
    }

    #[test]
    fn non_monotonic_thresholds_are_rejected() {
        let mut settings = AppSettings::default();
        settings.matching.level_max_distances = [0.5, 0.8, 0.4, 0.2];
        assert!(settings.validate().is_err());
    }

    #[test]
    fn loads_partial_toml_with_defaults() {
        let mut file = NamedTempFile::new().expect("temp file");
        writeln!(file, "[analysis]\nsegment_count = 3\n").expect("write toml");

        let settings = AppSettings::from_toml_file(file.path()).expect("load toml");
        assert_eq!(settings.analysis.segment_count, 3);
        assert_eq!(settings.analysis.fft_size, 2048);
    }
}
