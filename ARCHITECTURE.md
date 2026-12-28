# ARCHITECTURE.md --- Arquitectura del Generador Inteligente de Playlists

## 1. Visión general

Aplicación de terminal (TUI) escrita exclusivamente en Rust que analiza archivos de audio del primer nivel de un directorio mediante DSP y genera playlists `.m3u8` sin modificar los archivos originales.

## 2. Capas y responsabilidades

- **`src/domain/`**: Entidades y reglas puras del dominio (`Track`, `TrackId`, `AudioFormat`, `AnalysisStatus`, `AudioFeatures`, `Playlist`, `PlaylistId`, `PlaylistStats`, `ConfirmationState`, `SimilarityLevel`, `TrackMatch`, `RejectionReason`). Sin dependencias de TUI ni de I/O.
- **`src/config/`**: Parámetros configurables (`AppSettings`, `AnalysisSettings`, `MatchingSettings`, `FeatureWeights`), carga desde TOML y validación de invariantes (tamaño FFT potencia de dos, monotonicidad de umbrales 1..4).
- **`src/error.rs`**: Jerarquía de errores tipados (`AppError`, `ConfigError`, `ScannerError`, `AudioError`, `MatchingError`, `PlaylistError`) mediante `thiserror`.
- **`src/scanner/`**: Exploración no recursiva de directorios (`scan_directory` sobre `std::fs::read_dir` de primer nivel), filtrado insensible a mayúsculas de extensiones (`mp3`, `flac`, `wav`, `ogg`, `m4a`), deduplicación por ruta, ordenación determinista y búsqueda de canciones de referencia (`search_reference` con `ReferenceSearchResult::Exact`, `Multiple` y `None`).
- **`src/audio/`**: Decodificación progresiva por bloques y segmentos con `symphonia` (`AudioStreamDecoder` para MP3, FLAC, WAV, OGG/Vorbis, M4A/AAC; `plan_segments` y `for_each_segment` con *seek* y respaldo secuencial acotado en memoria) y análisis paralelo acotado con `rayon` (`analyze_tracks_parallel`, `analyze_tracks_sequential`, `AnalysisProgress`).
- **`src/analysis/`**: Extracción DSP por segmentos con `rustfft` (`SegmentAnalyzer` reutilizable con ventana Hann para RMS, ZCR, centroide, rolloff al 85%, contraste espectral en 6 bandas), `compute_chroma` (12 clases de altura con referencia A4 = 440 Hz, normalización L2), `estimate_bpm` (envolvente de flujo de energía + autocorrelación normalizada) y `aggregate_segments` (mediana robusta entre segmentos y desviación estándar poblacional de BPM).
- **`src/audio/feature_extractor.rs`**: Orquesta `for_each_segment` + `SegmentAnalyzer` + `aggregate_segments` mediante `extract_track_features` manteniendo la memoria acotada a un segmento.
- **`src/matching/`**: Construcción de perfiles únicos de referencia (`build_profiles`), distancia normalizada ponderada (`compare_features` con exclusión de `None`, renormalización de pesos y distancia coseno para Chroma 12D), similitud porcentual (`S = 100 * exp(-k * D)`), umbrales monotónicos 1–4 (`max_distance_for_level`) y clasificación exclusiva determinista en memoria (`classify_tracks`).
- **`src/playlist/`**: Estadísticas por playlist (`compute_statistics`, `populate_all_statistics` con conteo, duración total y faltantes, BPM medio, desviación estándar poblacional $\sigma_{BPM}$ y similitud promedio excluyendo la referencia) y escritura `.m3u8` UTF-8 (`write_m3u8`, solo nombres de archivo, referencia primera, sin duplicados ni sobrescritura silenciosa).
- **`src/tui/`**: Interfaz completa en `ratatui` y `crossterm` (`terminal.rs` con restauración ante pánico/salida, `events.rs` con `AppInput`, `state.rs` con `Screen`/`TuiState`, `screens/{setup,references,progress,results}.rs` y `ui.rs`).
- **`src/app.rs`**: Máquina de estados que coordina el flujo completo, lanza el análisis paralelo en hilo secundario sin bloquear la TUI, permite reclasificación en memoria y gestiona confirmación/sobrescritura de `.m3u8`.

## 3. Dependencias obligatorias

- `symphonia` (`mp3`, `flac`, `wav`, `ogg`, `vorbis`, `isomp4`, `aac`)
- `rustfft`
- `rayon`
- `ratatui`
- `crossterm`
- Auxiliares: `serde`, `toml`, `thiserror`, `anyhow`, `clap`; pruebas: `tempfile`, `approx`.
