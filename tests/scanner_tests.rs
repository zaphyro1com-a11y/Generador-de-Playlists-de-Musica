use std::collections::HashSet;
use std::fs::{self, File};
use tempfile::TempDir;

use generador_de_playlist::domain::track::{AudioFormat, TrackId};
use generador_de_playlist::error::ScannerError;
use generador_de_playlist::scanner::{ReferenceSearchResult, scan_directory, search_reference};

#[test]
fn rejects_nonexistent_and_file_paths() {
    let tmp = TempDir::new().expect("temp dir");
    let missing = tmp.path().join("no_existe");
    assert!(matches!(
        scan_directory(&missing),
        Err(ScannerError::InvalidDirectory(_))
    ));

    let file_path = tmp.path().join("archivo.mp3");
    File::create(&file_path).expect("create file");
    assert!(matches!(
        scan_directory(&file_path),
        Err(ScannerError::InvalidDirectory(_))
    ));
}

#[test]
fn scans_only_top_level_and_filters_extensions_case_insensitively() {
    let tmp = TempDir::new().expect("temp dir");

    // Archivos válidos en primer nivel con mayúsculas/minúsculas mixtas y Unicode.
    File::create(tmp.path().join("zeta.mp3")).expect("mp3");
    File::create(tmp.path().join("Alfa Canción.FLAC")).expect("flac");
    File::create(tmp.path().join("beta.Wav")).expect("wav");
    File::create(tmp.path().join("gamma.ogg")).expect("ogg");
    File::create(tmp.path().join("delta.M4A")).expect("m4a");

    // Archivos no compatibles en primer nivel.
    File::create(tmp.path().join("notas.txt")).expect("txt");
    File::create(tmp.path().join("sin_extension")).expect("no ext");

    // Subdirectorio con archivos de audio que NO deben recorrerse.
    let sub = tmp.path().join("subcarpeta");
    fs::create_dir(&sub).expect("create subdir");
    File::create(sub.join("oculta.mp3")).expect("nested mp3");

    let result = scan_directory(tmp.path()).expect("scan ok");

    assert_eq!(result.tracks.len(), 5);
    assert_eq!(result.ignored_entries, 3); // notas.txt, sin_extension, subcarpeta

    let names: Vec<&str> = result.tracks.iter().map(|t| t.file_name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "Alfa Canción.FLAC",
            "beta.Wav",
            "delta.M4A",
            "gamma.ogg",
            "zeta.mp3",
        ]
    );

    let formats: Vec<AudioFormat> = result.tracks.iter().map(|t| t.format).collect();
    assert_eq!(
        formats,
        vec![
            AudioFormat::Flac,
            AudioFormat::Wav,
            AudioFormat::M4a,
            AudioFormat::Ogg,
            AudioFormat::Mp3,
        ]
    );

    let ids: Vec<TrackId> = result.tracks.iter().map(|t| t.id).collect();
    assert_eq!(
        ids,
        vec![TrackId(0), TrackId(1), TrackId(2), TrackId(3), TrackId(4)]
    );
}

#[test]
fn reference_search_handles_exact_partial_empty_and_excluded() {
    let tmp = TempDir::new().expect("temp dir");
    File::create(tmp.path().join("Rock Track 01.mp3")).expect("f1");
    File::create(tmp.path().join("Rock Track 02.flac")).expect("f2");
    File::create(tmp.path().join("Jazz Ambient.wav")).expect("f3");

    let scan = scan_directory(tmp.path()).expect("scan");
    let tracks = &scan.tracks;
    let empty_excluded = HashSet::new();

    // Coincidencia exacta (insensible a mayúsculas).
    assert_eq!(
        search_reference(tracks, "jazz ambient.wav", &empty_excluded),
        ReferenceSearchResult::Exact(TrackId(0))
    );

    // Coincidencia parcial única: debe requerir confirmación explícita (Multiple), no Exact.
    assert_eq!(
        search_reference(tracks, "Jazz", &empty_excluded),
        ReferenceSearchResult::Multiple(vec![TrackId(0)])
    );

    // Múltiples coincidencias parciales.
    assert_eq!(
        search_reference(tracks, "rock", &empty_excluded),
        ReferenceSearchResult::Multiple(vec![TrackId(1), TrackId(2)])
    );

    // Búsqueda vacía o sin resultados.
    assert_eq!(
        search_reference(tracks, "   ", &empty_excluded),
        ReferenceSearchResult::None
    );
    assert_eq!(
        search_reference(tracks, "inexistente", &empty_excluded),
        ReferenceSearchResult::None
    );

    // Exclusión de referencias ya seleccionadas.
    let mut excluded = HashSet::new();
    excluded.insert(TrackId(1));
    assert_eq!(
        search_reference(tracks, "rock", &excluded),
        ReferenceSearchResult::Multiple(vec![TrackId(2)])
    );
    assert_eq!(
        search_reference(tracks, "Rock Track 01.mp3", &excluded),
        ReferenceSearchResult::None
    );
}
