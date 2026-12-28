//! Módulo de decodificación de audio y lectura por segmentos con Symphonia.

pub mod decoder;
pub mod feature_extractor;
pub mod parallel;
pub mod segmenter;

pub use decoder::{AudioMetadata, AudioStreamDecoder};
pub use feature_extractor::extract_track_features;
pub use parallel::{AnalysisProgress, analyze_tracks_parallel, analyze_tracks_sequential};
pub use segmenter::{SegmentRange, SegmentedAudio, for_each_segment, plan_segments};
