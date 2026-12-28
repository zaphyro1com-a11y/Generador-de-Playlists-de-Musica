# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 1 --- Exploración de archivos

1. Implementar `src/scanner/directory_scanner.rs` y exportar su API desde `src/scanner/mod.rs`:
   - Validar que el directorio de entrada exista y sea un directorio legible.
   - Leer únicamente entradas de primer nivel (`std::fs::read_dir`) ignorando subdirectorios.
   - Filtrar extensiones admitidas (`mp3`, `flac`, `wav`, `ogg`, `m4a`) sin distinguir mayúsculas/minúsculas.
   - Ordenar determinísticamente por nombre de archivo y asignar `TrackId` estables.
   - Implementar búsqueda de referencias por nombre (coincidencia exacta, coincidencias parciales/aproximadas y manejo de ambigüedades).
2. Añadir pruebas unitarias y de integración en `tests/scanner_tests.rs` usando `tempfile`.
3. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
4. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
