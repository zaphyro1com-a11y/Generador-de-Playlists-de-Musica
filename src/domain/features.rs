//! Vector de características musicales extraídas del contenido de audio.

/// Características musicales agregadas para una canción.
///
/// Toda característica que no pueda calcularse de forma fiable se representa
/// como `None`, nunca como `0.0`.
#[derive(Debug, Clone, Default)]
pub struct AudioFeatures {
    /// Tempo estimado en pulsaciones por minuto (BPM). Rango típico: 40.0..=240.0.
    pub bpm: Option<f64>,
    /// Variabilidad del BPM entre segmentos (BPM).
    pub bpm_std: Option<f64>,
    /// Energía cuadrática media (RMS) en escala lineal normalizada [0.0, 1.0].
    pub rms_energy: Option<f64>,
    /// Centroide espectral en Hz.
    pub spectral_centroid: Option<f64>,
    /// Rolloff espectral en Hz (frecuencia bajo la cual se concentra el porcentaje configurado de energía).
    pub spectral_rolloff: Option<f64>,
    /// Tasa de cruces por cero (Zero Crossing Rate) en [0.0, 1.0].
    pub zero_crossing_rate: Option<f64>,
    /// Vector Chroma normalizado de 12 clases de altura (C..B).
    pub chroma: Option<[f64; 12]>,
    /// Contraste espectral por bandas en dB.
    pub spectral_contrast: Option<Vec<f64>>,
}
