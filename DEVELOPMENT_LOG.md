# DEVELOPMENT_LOG.md --- Registro de desarrollo

## Fase 0 --- Preparación del proyecto

### Lo implementado
- Inicialización del proyecto Cargo (`Cargo.toml`, edición 2024) con todas las dependencias obligatorias y auxiliares aprobadas.
- Configuración de `symphonia` con las features `mp3`, `flac`, `wav`, `ogg`, `vorbis`, `isomp4` y `aac` para cubrir los cinco formatos requeridos (MP3, FLAC, WAV, OGG, M4A).
- Estructura modular base: `domain`, `config`, `error`, `scanner`, `audio`, `analysis`, `matching`, `playlist`, `tui` y `app`.
- Tipos de error tipados en `src/error.rs`.
- Configuración validable y serializable en `src/config/settings.rs` con pruebas unitarias.
- Entidades base del dominio en `src/domain/` (`Track`, `AudioFormat`, `AudioFeatures`, `Playlist`, `SimilarityLevel`, `TrackMatch`).
- Pantalla TUI mínima en `src/tui/` con `ratatui` y `crossterm`, incluyendo restauración de terminal en salida normal y ante pánico.

### Decisiones técnicas
- Las características ausentes en `AudioFeatures` se modelan con `Option<T>` para no confundir ausencia de datos con `0.0`.
- `AppSettings::validate()` exige desde el inicio que `fft_size` sea potencia de dos y que los umbrales de distancia para los niveles 1..4 sean positivos y monotónicamente decrecientes.
- Se habilitó `clap` en `main.rs` para `--help`, `--version` y `--config <ARCHIVO>`.

## Fase 1 --- Exploración de archivos

### Lo implementado
- `src/scanner/directory_scanner.rs` y `src/scanner/mod.rs`:
  - `scan_directory(dir: &Path) -> Result<ScanResult, ScannerError>`: valida existencia/legibilidad, lee únicamente entradas directas de primer nivel, ignora subdirectorios y extensiones no admitidas, deduplica rutas mediante `canonicalize` + `HashSet`, ordena determinísticamente por `file_name` (minúsculas con desempate exacto) y asigna `TrackId` estables.
  - `search_reference(tracks, query, excluded_ids) -> ReferenceSearchResult`: distingue coincidencia exacta (`Exact`), coincidencias parciales o múltiples (`Multiple`, evitando autoselección silenciosa) y ausencia (`None`), excluyendo referencias ya elegidas.
- `tests/scanner_tests.rs`: pruebas de integración para validación de rutas, exclusión de subdirectorios, filtrado insensible a mayúsculas, nombres Unicode/espacios y búsqueda de referencias.

### Decisiones técnicas
- Incluso cuando una búsqueda parcial produce un único resultado, `search_reference` devuelve `ReferenceSearchResult::Multiple` para garantizar confirmación explícita del usuario y reservar `Exact` únicamente a coincidencias exactas de nombre completo.

## Fase 2 --- Decodificación de audio

### Lo implementado
- `src/audio/decoder.rs`: `AudioStreamDecoder` sobre `symphonia`, con soporte para MP3, FLAC, WAV, OGG/Vorbis y M4A/AAC, conversión a muestras mono `f32` reutilizando `SampleBuffer<f32>`, posicionamiento mediante `try_seek_to_sample` y manejo controlado de errores de apertura, formato y paquetes corruptos.
- `src/audio/segmenter.rs`: `plan_segments` (distribución adaptativa para canciones largas, cortas y duración desconocida) y `for_each_segment` (lectura de un segmento a la vez con respaldo secuencial cuando el contenedor no soporta saltos).
- `tests/decoder_tests.rs`: pruebas reales de decodificación para los 5 formatos (generados con `ffmpeg` desde WAV sintético), manejo de archivos vacíos/corruptos/inexistentes y segmentación acotada.

### Problemas resueltos
- **M4A/AAC sin `channels` al hacer probe:** En contenedores ISOMP4/AAC, `codec_params.channels` puede ser `None` antes de decodificar el primer paquete. Se modeló `AudioMetadata::channels` como `Option<u16>` y se rellena dinámicamente al decodificar el primer frame válido.

## Fase 3 --- Segmentación y extracción DSP

### Lo implementado
- `src/analysis/spectral.rs`: `SegmentAnalyzer` con plan FFT reutilizable (`rustfft`), ventana Hann precalculada, RMS, ZCR, Spectral Centroid (Hz), Spectral Rolloff (Hz al 85% de energía) y Spectral Contrast (6 bandas octavadas en dB). Los segmentos silenciosos (`RMS < 1e-5`) dejan las métricas espectrales y BPM como `None`.
- `src/analysis/chroma.rs`: `compute_chroma` proyectando bins en `[65 Hz, 2100 Hz]` sobre 12 clases de altura (referencia A4 = 440 Hz) con ponderación gaussiana y normalización L2.
- `src/analysis/bpm.rs`: `estimate_bpm` mediante envolvente de energía (~20 ms ventana, ~10 ms salto), detección de transitorios, autocorrelación normalizada y desambiguación de medio/doble tiempo.
- `src/analysis/aggregation.rs`: `aggregate_segments` usando mediana entre segmentos y desviación estándar poblacional para `bpm_std`.
- `src/audio/feature_extractor.rs`: `extract_track_features` integrando lectura por segmentos y análisis DSP.
- `tests/feature_tests.rs`: pruebas de tono puro 440 Hz, silencio, tren de pulsos a 120 BPM, determinismo y canciones muy cortas.

### Problemas resueltos
- **Falsos positivos de BPM en tonos continuos:** Un tono senoidal puro generaba pequeñas oscilaciones periódicas en ventanas RMS de 20 ms que normalizaban por encima del umbral de autocorrelación. Se añadió verificación de variación relativa de transitorios (`onset_rms / mean_energy >= 0.02`) para devolver `None` cuando no existen pulsos rítmicos reales.

## Fase 4 --- Perfiles, similitud y clasificación

### Lo implementado
- `src/config/settings.rs`: se añadió `FeatureScales` junto a `FeatureWeights` y `level_max_distances` para centralizar pesos, escalas y umbrales.
- `src/matching/reference_profile.rs`: `build_profiles` validando referencias únicas, existentes y procesadas.
- `src/matching/threshold.rs`: `compare_features` con distancia normalizada ponderada, distancia coseno para Chroma (12D), renormalización de pesos ante `None`, mínimo de características válidas (`InsufficientData`) y conversión a porcentaje `100 * exp(-k * D)`.
- `src/matching/classifier.rs`: `classify_tracks` puro en memoria, con asignación exclusiva (máx. 1 playlist por canción), desempate determinista por menor `PlaylistId` y ordenación determinista de resultados.
- `tests/similarity_tests.rs` y `tests/classifier_tests.rs`: pruebas de distancia, renormalización, monotonicidad de niveles 1–4, exclusividad y referencias duplicadas/inválidas.

## Fase 5 --- Paralelismo y control de memoria

### Lo implementado
- `src/audio/parallel.rs`: `analyze_tracks_parallel` con `rayon` (y `analyze_tracks_sequential` para comparación y subconjuntos), usando `ThreadPoolBuilder` cuando `max_parallel_jobs` está definido, `par_iter().map_with(progress_tx.cloned(), ...)` para reportar `AnalysisProgress` sin contención, aislamiento de errores individuales (`AnalysisStatus::Error`) y reordenamiento determinista por `TrackId`.
- `tests/parallel_tests.rs`: verificación de equivalencia entre ejecución secuencial y paralela, recepción de eventos de progreso y aislamiento de archivos corruptos.

## Fase 6 --- Estadísticas y M3U8

### Lo implementado
- `src/playlist/statistics.rs`: `compute_statistics` y `populate_all_statistics` calculando `track_count` (incluyendo referencia), duración total y `missing_duration_count`, BPM medio, desviación estándar poblacional $\sigma_{BPM}$ y similitud promedio excluyendo la referencia.
- `src/playlist/m3u8_writer.rs`: `write_m3u8`, `build_m3u8_content` y `resolve_output_path` generando `#EXTM3U` en UTF-8 con referencia como primera entrada, solo nombres de archivo, deduplicación por `TrackId`, exclusión de rechazadas y protección contra sobrescritura silenciosa (`PlaylistError::FileAlreadyExists`).
- `tests/m3u8_tests.rs`: pruebas de cálculo estadístico, formato M3U8, Unicode, protección contra sobrescritura e integridad de archivos originales.

## Fase 7 --- Integración TUI

### Lo implementado
- `src/tui/events.rs`: `poll_input` y `AppInput` para desacoplar Crossterm de la máquina de estados.
- `src/tui/state.rs`: `TuiState`, `Screen` (10 pantallas del flujo completo), `RefSearchPhase` y `ResultsFocus`.
- `src/tui/screens/{setup,references,progress,results}.rs` y `src/tui/ui.rs`: vistas Ratatui para bienvenida, entrada de directorios (con advertencia sobre rutas relativas en M3U8), resumen de escaneo, configuración de playlists y nivel 1–4, búsqueda/confirmación de referencias, barra de progreso en vivo (`Gauge`), resultados con estadísticas, vista de excluidas/errores, confirmación de sobrescritura y resumen final.
- `src/app.rs`: flujo completo con análisis en hilo secundario (`std::thread::spawn` + `mpsc`), navegación hacia atrás (`Esc`), aceptación/rechazo individual, reintento con nivel inferior en memoria (`r`) y guardado selectivo.

## Fase 8 --- Pruebas integrales y estabilización

### Lo implementado
- `tests/integration_e2e_tests.rs`: pruebas integrales de extremo a extremo cubriendo los 5 formatos (MP3, FLAC, WAV, OGG, M4A), nombres Unicode y con espacios, subdirectorios ignorados, archivos corruptos aislados, reclasificación en memoria (Nivel 4 -> Nivel 1), estadísticas, escritura `.m3u8`, directorio vacío, playlist solo con referencia, error de escritura e integridad intacta de archivos originales.
- `README.md`: guía de compilación, uso, atajos de la TUI, formatos soportados y limitaciones conocidas.

### Validación final
- `cargo fmt --check`: sin diferencias.
- `cargo clippy --offline --all-targets`: 0 advertencias.
- `cargo test --offline`: 25 pruebas aprobadas, 0 fallidas.
- `cargo build --release --offline`: compilado correctamente.
