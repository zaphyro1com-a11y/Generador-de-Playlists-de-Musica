//! Escáner no recursivo de archivos musicales y búsqueda de canciones de referencia.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::domain::track::{AnalysisStatus, AudioFormat, Track, TrackId};
use crate::error::ScannerError;

/// Resultado del escaneo de primer nivel de un directorio musical.
#[derive(Debug, Clone)]
pub struct ScanResult {
    pub directory: PathBuf,
    pub tracks: Vec<Track>,
    pub ignored_entries: usize,
}

/// Resultado de buscar una canción de referencia por nombre de archivo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReferenceSearchResult {
    /// Coincidencia exacta única (el usuario igualmente debe confirmarla).
    Exact(TrackId),
    /// Una o más coincidencias parciales/aproximadas que requieren selección explícita.
    Multiple(Vec<TrackId>),
    /// No se encontraron coincidencias.
    None,
}

/// Escanea únicamente las entradas directas (primer nivel) de `dir`.
///
/// - Valida que `dir` exista y sea un directorio legible.
/// - Ignora subdirectorios y archivos con extensiones no admitidas.
/// - Evita duplicados por ruta.
/// - Ordena determinísticamente por nombre de archivo y asigna `TrackId` estables.
pub fn scan_directory(dir: &Path) -> Result<ScanResult, ScannerError> {
    if !dir.exists() || !dir.is_dir() {
        return Err(ScannerError::InvalidDirectory(dir.to_path_buf()));
    }

    let entries = fs::read_dir(dir).map_err(|source| ScannerError::ReadDirFailed {
        path: dir.to_path_buf(),
        source,
    })?;

    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    let mut discovered: Vec<(String, PathBuf, AudioFormat)> = Vec::new();
    let mut ignored_entries = 0usize;

    for entry_res in entries {
        let entry = entry_res.map_err(|source| ScannerError::ReadDirFailed {
            path: dir.to_path_buf(),
            source,
        })?;
        let path = entry.path();

        // Ignorar estrictamente directorios/subdirectorios y entradas no archivo.
        let file_type = entry
            .file_type()
            .map_err(|source| ScannerError::ReadDirFailed {
                path: dir.to_path_buf(),
                source,
            })?;
        if file_type.is_dir() || !path.is_file() {
            ignored_entries += 1;
            continue;
        }

        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            ignored_entries += 1;
            continue;
        };

        let Some(format) = AudioFormat::from_extension(ext) else {
            ignored_entries += 1;
            continue;
        };

        let canonical_or_raw = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !seen_paths.insert(canonical_or_raw) {
            continue;
        }

        let Some(file_name) = path
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned)
        else {
            ignored_entries += 1;
            continue;
        };

        discovered.push((file_name, path, format));
    }

    // Orden determinista: primero por nombre en minúsculas y desempate por nombre exacto.
    discovered.sort_by(|a, b| {
        a.0.to_lowercase()
            .cmp(&b.0.to_lowercase())
            .then_with(|| a.0.cmp(&b.0))
            .then_with(|| a.1.cmp(&b.1))
    });

    let tracks = discovered
        .into_iter()
        .enumerate()
        .map(|(idx, (file_name, path, format))| Track {
            id: TrackId(idx),
            path,
            file_name,
            format,
            duration_seconds: None,
            sample_rate: None,
            channels: None,
            features: None,
            analysis_status: AnalysisStatus::Pending,
        })
        .collect();

    Ok(ScanResult {
        directory: dir.to_path_buf(),
        tracks,
        ignored_entries,
    })
}

/// Busca una canción de referencia por nombre de archivo (o fragmento).
///
/// Las canciones cuyos `TrackId` estén en `excluded_ids` se omiten para evitar
/// reutilizar la misma referencia en múltiples playlists.
pub fn search_reference(
    tracks: &[Track],
    query: &str,
    excluded_ids: &HashSet<TrackId>,
) -> ReferenceSearchResult {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return ReferenceSearchResult::None;
    }

    let query_lower = trimmed.to_lowercase();

    // 1. Coincidencia exacta (insensible a mayúsculas) por nombre de archivo completo.
    let exact_matches: Vec<TrackId> = tracks
        .iter()
        .filter(|t| !excluded_ids.contains(&t.id))
        .filter(|t| t.file_name.to_lowercase() == query_lower)
        .map(|t| t.id)
        .collect();

    if exact_matches.len() == 1 {
        return ReferenceSearchResult::Exact(exact_matches[0]);
    }
    if exact_matches.len() > 1 {
        return ReferenceSearchResult::Multiple(exact_matches);
    }

    // 2. Coincidencias parciales/aproximadas: nunca se autoseleccionan en silencio.
    let partial_matches: Vec<TrackId> = tracks
        .iter()
        .filter(|t| !excluded_ids.contains(&t.id))
        .filter(|t| t.file_name.to_lowercase().contains(&query_lower))
        .map(|t| t.id)
        .collect();

    if partial_matches.is_empty() {
        ReferenceSearchResult::None
    } else {
        ReferenceSearchResult::Multiple(partial_matches)
    }
}
