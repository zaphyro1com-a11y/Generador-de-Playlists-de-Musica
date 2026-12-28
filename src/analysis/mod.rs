//! Módulo de análisis DSP y extracción de características musicales con RustFFT.

pub mod aggregation;
pub mod bpm;
pub mod chroma;
pub mod spectral;

pub use aggregation::{SegmentFeatures, aggregate_segments};
pub use bpm::estimate_bpm;
pub use chroma::compute_chroma;
pub use spectral::SegmentAnalyzer;
