use approx::assert_relative_eq;

use generador_de_playlist::config::MatchingSettings;
use generador_de_playlist::domain::features::AudioFeatures;
use generador_de_playlist::domain::similarity::SimilarityLevel;
use generador_de_playlist::matching::{
    ComparisonOutcome, compare_features, max_distance_for_level,
};

fn sample_features(bpm: f64, centroid: f64, chroma_idx: usize) -> AudioFeatures {
    let mut chroma = [0.0; 12];
    chroma[chroma_idx] = 1.0;
    AudioFeatures {
        bpm: Some(bpm),
        bpm_std: Some(1.0),
        rms_energy: Some(0.2),
        spectral_centroid: Some(centroid),
        spectral_rolloff: Some(centroid * 2.0),
        zero_crossing_rate: Some(0.05),
        chroma: Some(chroma),
        spectral_contrast: Some(vec![15.0; 6]),
    }
}

#[test]
fn identical_vectors_have_zero_distance_and_100_similarity() {
    let settings = MatchingSettings::default();
    let a = sample_features(120.0, 1500.0, 0);

    match compare_features(&a, &a, &settings) {
        ComparisonOutcome::Valid {
            normalized_distance,
            similarity_percent,
            valid_features_used,
        } => {
            assert_relative_eq!(normalized_distance, 0.0, epsilon = 1e-12);
            assert_relative_eq!(similarity_percent, 100.0, epsilon = 1e-12);
            assert_eq!(valid_features_used, 7);
        }
        ComparisonOutcome::InsufficientData => panic!("Se esperaba comparación válida"),
    }
}

#[test]
fn missing_features_are_excluded_and_insufficient_data_is_detected() {
    let settings = MatchingSettings {
        min_valid_features: 3,
        ..MatchingSettings::default()
    };

    let a = sample_features(120.0, 1500.0, 0);
    let mut b = sample_features(120.0, 1500.0, 0);
    b.bpm = None;
    b.spectral_rolloff = None;

    // Quedan 5 características válidas -> sigue siendo válida y con distancia 0.
    match compare_features(&a, &b, &settings) {
        ComparisonOutcome::Valid {
            normalized_distance,
            valid_features_used,
            ..
        } => {
            assert_relative_eq!(normalized_distance, 0.0, epsilon = 1e-12);
            assert_eq!(valid_features_used, 5);
        }
        ComparisonOutcome::InsufficientData => panic!("Debía ser válida con 5 características"),
    }

    // Dejar solo 2 características válidas (< min_valid_features = 3).
    let sparse = AudioFeatures {
        bpm: Some(120.0),
        rms_energy: Some(0.2),
        ..AudioFeatures::default()
    };
    assert_eq!(
        compare_features(&a, &sparse, &settings),
        ComparisonOutcome::InsufficientData
    );
}

#[test]
fn levels_have_strict_monotonic_thresholds() {
    let settings = MatchingSettings::default();
    let d1 = max_distance_for_level(SimilarityLevel::Level1, &settings);
    let d2 = max_distance_for_level(SimilarityLevel::Level2, &settings);
    let d3 = max_distance_for_level(SimilarityLevel::Level3, &settings);
    let d4 = max_distance_for_level(SimilarityLevel::Level4, &settings);

    assert!(d1 >= d2 && d2 >= d3 && d3 >= d4 && d4 > 0.0);
}
