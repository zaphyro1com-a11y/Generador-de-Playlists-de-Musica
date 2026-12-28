# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 8 --- Pruebas integrales y estabilización

1. Crear pruebas de integración de extremo a extremo en `tests/integration_e2e_tests.rs` cubriendo:
   - Carpeta mixta con los 5 formatos (MP3, FLAC, WAV, OGG, M4A), nombres Unicode y espacios, más un archivo corrupto y subdirectorios ignorados.
   - Flujo completo: escaneo -> análisis paralelo -> perfiles -> clasificación nivel 4 -> reducción a nivel 1 y reclasificación en memoria -> estadísticas -> escritura M3U8 -> verificación de archivos originales intactos.
   - Casos límite: directorio vacío, playlists sin canciones adicionales, errores de escritura / archivo existente.
2. Medir rendimiento básico (tiempo de análisis en modo release) y documentar resultados y hardware en `DEVELOPMENT_LOG.md`.
3. Redactar `README.md` con guía de instalación, uso, formatos soportados y limitaciones conocidas.
4. Ejecutar `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` y `cargo build --release`.
5. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md` marcando el proyecto al 100%.
