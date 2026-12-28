//! Módulo de decodificación de audio y lectura por segmentos con Symphonia.

pub mod decoder;
pub mod segmenter;

pub use decoder::{AudioMetadata, AudioStreamDecoder};
pub use segmenter::{SegmentRange, SegmentedAudio, for_each_segment, plan_segments};
