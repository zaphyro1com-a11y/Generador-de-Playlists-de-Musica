# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 2 --- Decodificación de audio

1. Implementar `src/audio/decoder.rs` usando `symphonia`:
   - Abrir archivos en modo solo lectura (`std::fs::File`), detectar contenedor y códec con `symphonia::default::get_probe()`.
   - Seleccionar la pista de audio por defecto y extraer `sample_rate`, `channels` y `duration_seconds` cuando esté disponible.
   - Decodificar paquetes PCM a `f32` mono (mezclando canales) por bloques sin cargar canciones largas completas en memoria.
   - Manejar errores de archivos corruptos o formatos no soportados devolviendo `AudioError` controlado.
2. Implementar lectura por segmentos / avance secuencial seguro en `src/audio/segmenter.rs` (evaluando si el contenedor soporta `seek` o si requiere descarte secuencial de paquetes).
3. Crear pruebas en `tests/decoder_tests.rs` cubriendo los cinco formatos requeridos (MP3, FLAC, WAV, OGG, M4A/AAC) y archivos corruptos/vacíos.
4. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
5. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
