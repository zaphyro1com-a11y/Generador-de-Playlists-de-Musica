# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 6 --- Estadísticas y M3U8

1. Implementar `src/playlist/statistics.rs`:
   - Cantidad total de canciones (incluyendo la referencia).
   - Duración total cuando todas las pistas tienen duración fiable, registrando `missing_duration_count` si falta alguna.
   - BPM promedio aritmético y desviación estándar poblacional ($\sigma_{BPM}$) sobre BPM válidos, indicando cuántas canciones contribuyeron.
   - Similitud promedio excluyendo la canción de referencia, indicando cuántas canciones contribuyeron.
2. Implementar `src/playlist/m3u8_writer.rs`:
   - Escritura UTF-8 con encabezado `#EXTM3U` y `#EXTINF:<duración>,<nombre>`.
   - Referencia siempre como primera entrada, sin duplicados ni canciones rechazadas.
   - Escribir únicamente nombres de archivo (sin ruta absoluta).
   - Protección contra sobrescritura silenciosa (`PlaylistError::FileAlreadyExists`) salvo autorización explícita.
3. Crear pruebas en `tests/m3u8_tests.rs` verificando estadísticas, formato UTF-8, no duplicados, no sobrescritura e integridad de archivos originales.
4. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
5. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
