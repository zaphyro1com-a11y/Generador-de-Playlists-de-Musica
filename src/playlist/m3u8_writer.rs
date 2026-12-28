//! Escritor de archivos `.m3u8` en UTF-8 sin modificar los archivos de audio originales.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::domain::playlist::Playlist;
use crate::domain::track::{Track, TrackId};
use crate::error::PlaylistError;

/// Calcula la ruta final `.m3u8` dentro de `output_dir`, sanitizando separadores de ruta.
pub fn resolve_output_path(output_dir: &Path, output_name: &str) -> PathBuf {
    let trimmed = output_name.trim();
    let sanitized: String = trimmed
        .chars()
        .map(|c| if c == '/' || c == '\\' { '_' } else { c })
        .collect();

    let base = if sanitized.is_empty() {
        "playlist".to_string()
    } else {
        sanitized
    };

    let file_name = if base.to_ascii_lowercase().ends_with(".m3u8") {
        base
    } else {
        format!("{base}.m3u8")
    };

    output_dir.join(file_name)
}

/// Genera el contenido UTF-8 en formato `#EXTM3U` usando únicamente nombres de archivo.
///
/// - Incluye la canción de referencia como primer elemento.
/// - Evita entradas duplicadas y excluye canciones rechazadas (`!accepted`).
pub fn build_m3u8_content(playlist: &Playlist, tracks: &[Track]) -> String {
    let mut out = String::from("#EXTM3U\n");
    let mut seen: HashSet<TrackId> = HashSet::new();

    let mut append_track = |track_id: TrackId| {
        if !seen.insert(track_id) {
            return;
        }
        let Some(track) = tracks.iter().find(|t| t.id == track_id) else {
            return;
        };

        let duration_int = track
            .duration_seconds
            .filter(|d| d.is_finite() && *d >= 0.0)
            .map(|d| d.round() as i64)
            .unwrap_or(-1);

        let display_name = Path::new(&track.file_name)
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(&track.file_name);

        out.push_str(&format!("#EXTINF:{duration_int},{display_name}\n"));
        out.push_str(&track.file_name);
        out.push('\n');
    };

    // 1. Referencia siempre como primera entrada.
    append_track(playlist.reference_track_id);

    // 2. Canciones asignadas aceptadas.
    for m in &playlist.assigned_tracks {
        if m.accepted {
            append_track(m.track_id);
        }
    }

    out
}

/// Escribe la playlist en un archivo `.m3u8` UTF-8 dentro de `output_dir`.
///
/// No sobrescribe archivos existentes a menos que `overwrite` sea `true`.
pub fn write_m3u8(
    output_dir: &Path,
    playlist: &Playlist,
    tracks: &[Track],
    overwrite: bool,
) -> Result<PathBuf, PlaylistError> {
    let target_path = resolve_output_path(output_dir, &playlist.output_name);

    if target_path.exists() && !overwrite {
        return Err(PlaylistError::FileAlreadyExists(target_path));
    }

    if !output_dir.exists() {
        fs::create_dir_all(output_dir).map_err(|source| PlaylistError::WriteFailed {
            path: target_path.clone(),
            source,
        })?;
    }

    let content = build_m3u8_content(playlist, tracks);

    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .create_new(!overwrite)
        .open(&target_path)
        .map_err(|source| PlaylistError::WriteFailed {
            path: target_path.clone(),
            source,
        })?;

    file.write_all(content.as_bytes())
        .map_err(|source| PlaylistError::WriteFailed {
            path: target_path.clone(),
            source,
        })?;

    Ok(target_path)
}
