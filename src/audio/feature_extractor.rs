//! Orquestación de decodificación segmentada y extracción de características DSP.

use std::path::Path;

use crate::analysis::{SegmentAnalyzer, SegmentFeatures, aggregate_segments};
use crate::audio::decoder::AudioMetadata;
use crate::audio::segmenter::for_each_segment;
use crate::config::AnalysisSettings;
use crate::domain::features::AudioFeatures;
use crate::error::AudioError;

/// Decodifica una canción por segmentos (manteniendo la memoria acotada) y extrae
/// sus características musicales agregadas.
pub fn extract_track_features(
    path: &Path,
    settings: &AnalysisSettings,
) -> Result<(AudioMetadata, AudioFeatures), AudioError> {
    let mut analyzer: Option<SegmentAnalyzer> = None;
    let mut segment_features: Vec<SegmentFeatures> = Vec::new();

    let metadata = for_each_segment(path, settings, |_idx, samples, sample_rate| {
        let active_analyzer = analyzer.get_or_insert_with(|| {
            SegmentAnalyzer::new(sample_rate, settings.fft_size, settings.hop_size)
        });
        segment_features.push(active_analyzer.analyze_segment(samples));
        Ok(())
    })?;

    let features = aggregate_segments(&segment_features);
    Ok((metadata, features))
}
