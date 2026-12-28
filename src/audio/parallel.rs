//! Procesamiento paralelo acotado de canciones mediante Rayon.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Sender;

use rayon::ThreadPoolBuilder;
use rayon::prelude::*;

use crate::audio::decoder::AudioMetadata;
use crate::audio::feature_extractor::extract_track_features;
use crate::config::AnalysisSettings;
use crate::domain::features::AudioFeatures;
use crate::domain::track::{AnalysisStatus, Track, TrackId};

/// Evento de progreso enviado hacia la interfaz TUI durante el análisis.
#[derive(Debug, Clone)]
pub struct AnalysisProgress {
    pub completed: usize,
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub last_file: String,
}

/// Resultado individual de analizar una pista, indexado por `TrackId` estable.
#[derive(Debug, Clone)]
struct TrackAnalysisOutput {
    id: TrackId,
    result: Result<(AudioMetadata, AudioFeatures), String>,
}

/// Analiza de forma secuencial las pistas pendientes indicadas en `tracks` (útil para referencias o pruebas).
pub fn analyze_tracks_sequential(
    tracks: &mut [Track],
    settings: &AnalysisSettings,
    progress_tx: Option<&Sender<AnalysisProgress>>,
) {
    let pending_indices: Vec<usize> = tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| t.analysis_status == AnalysisStatus::Pending)
        .map(|(i, _)| i)
        .collect();

    let total = pending_indices.len();
    let mut succeeded = 0usize;
    let mut failed = 0usize;

    for (done_idx, track_idx) in pending_indices.into_iter().enumerate() {
        let path = tracks[track_idx].path.clone();
        let file_name = tracks[track_idx].file_name.clone();
        let res = extract_track_features(&path, settings).map_err(|e| e.to_string());

        match &res {
            Ok(_) => succeeded += 1,
            Err(_) => failed += 1,
        }

        apply_output(&mut tracks[track_idx], res);

        if let Some(tx) = progress_tx {
            let _ = tx.send(AnalysisProgress {
                completed: done_idx + 1,
                total,
                succeeded,
                failed,
                last_file: file_name,
            });
        }
    }
}

/// Analiza en paralelo con Rayon todas las pistas en estado `Pending`.
///
/// - Cada tarea crea su propio decodificador y analizador sin compartir estado mutable.
/// - Si `settings.max_parallel_jobs` está definido, limita el tamaño del pool de hilos.
/// - Los errores individuales marcan la pista como `AnalysisStatus::Error` sin detener el lote.
/// - Los resultados se reordenan por `TrackId` para garantizar determinismo.
pub fn analyze_tracks_parallel(
    tracks: &mut [Track],
    settings: &AnalysisSettings,
    progress_tx: Option<&Sender<AnalysisProgress>>,
) {
    let pending_jobs: Vec<(TrackId, std::path::PathBuf, String)> = tracks
        .iter()
        .filter(|t| t.analysis_status == AnalysisStatus::Pending)
        .map(|t| (t.id, t.path.clone(), t.file_name.clone()))
        .collect();

    if pending_jobs.is_empty() {
        return;
    }

    let total = pending_jobs.len();
    let completed = AtomicUsize::new(0);
    let succeeded = AtomicUsize::new(0);
    let failed = AtomicUsize::new(0);

    let run_pool = || -> Vec<TrackAnalysisOutput> {
        let mut outputs: Vec<TrackAnalysisOutput> = pending_jobs
            .par_iter()
            .map_with(progress_tx.cloned(), |tx_opt, (id, path, file_name)| {
                let res = extract_track_features(path, settings).map_err(|e| e.to_string());

                if res.is_ok() {
                    succeeded.fetch_add(1, Ordering::Relaxed);
                } else {
                    failed.fetch_add(1, Ordering::Relaxed);
                }
                let done = completed.fetch_add(1, Ordering::Relaxed) + 1;

                if let Some(tx) = tx_opt {
                    let _ = tx.send(AnalysisProgress {
                        completed: done,
                        total,
                        succeeded: succeeded.load(Ordering::Relaxed),
                        failed: failed.load(Ordering::Relaxed),
                        last_file: file_name.clone(),
                    });
                }

                TrackAnalysisOutput {
                    id: *id,
                    result: res,
                }
            })
            .collect();

        // Orden determinista por TrackId estable, independiente del orden de finalización.
        outputs.sort_by_key(|o| o.id);
        outputs
    };

    let outputs = match settings.max_parallel_jobs {
        Some(n) if n > 0 => match ThreadPoolBuilder::new().num_threads(n).build() {
            Ok(pool) => pool.install(run_pool),
            Err(_) => run_pool(),
        },
        _ => run_pool(),
    };

    for output in outputs {
        if let Some(track) = tracks.iter_mut().find(|t| t.id == output.id) {
            apply_output(track, output.result);
        }
    }
}

fn apply_output(track: &mut Track, res: Result<(AudioMetadata, AudioFeatures), String>) {
    match res {
        Ok((meta, features)) => {
            track.duration_seconds = meta.duration_seconds;
            track.sample_rate = Some(meta.sample_rate);
            track.channels = meta.channels;
            track.features = Some(features);
            track.analysis_status = AnalysisStatus::Processed;
        }
        Err(msg) => {
            track.features = None;
            track.analysis_status = AnalysisStatus::Error(msg);
        }
    }
}
