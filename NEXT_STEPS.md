# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 5 --- Paralelismo y control de memoria

1. Implementar procesamiento paralelo en `src/audio/parallel.rs` (y exportar desde `src/audio/mod.rs`) usando `rayon`:
   - Procesar canciones independientes en paralelo sin compartir decodificadores ni buffers mutables entre tareas.
   - Soportar límite opcional de hilos mediante `rayon::ThreadPoolBuilder` según `AnalysisSettings::max_parallel_jobs`.
   - Devolver resultados por `TrackId` y reordenar determinísticamente para que el orden final no dependa del orden de finalización de los hilos.
   - Aislar errores individuales (`AnalysisStatus::Error(msg)`) sin interrumpir el lote completo.
   - Comunicar progreso en tiempo real a la TUI mediante `std::sync::mpsc::Sender<AnalysisProgress>` y contadores atómicos.
2. Añadir pruebas comparando ejecución secuencial vs. paralela en `tests/parallel_tests.rs`.
3. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
4. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
