//! Módulo de perfiles de referencia, distancia normalizada, umbrales y clasificación.

pub mod classifier;
pub mod reference_profile;
pub mod threshold;

pub use classifier::{ClassificationResult, classify_tracks};
pub use reference_profile::{PlaylistSpec, ReferenceProfile, build_profiles};
pub use threshold::{
    ComparisonOutcome, compare_features, distance_to_similarity, max_distance_for_level,
};
