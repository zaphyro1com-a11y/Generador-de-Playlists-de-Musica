# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 3 --- Segmentación y extracción DSP

1. Implementar `src/analysis/spectral.rs` usando `rustfft`:
   - Ventana Hann precalculada y reutilización de planes FFT (`FftPlanner`).
   - Cálculo de RMS Energy, Zero Crossing Rate (ZCR), Spectral Centroid, Spectral Rolloff y Spectral Contrast por bandas.
2. Implementar `src/analysis/chroma.rs`:
   - Proyección espectral a 12 clases de altura (C..B) con frecuencia de referencia documentada (A4 = 440 Hz) y normalización L2/L1.
3. Implementar `src/analysis/bpm.rs`:
   - Envolvente de energía / detección de transitorios y autocorrelación con corrección básica de medio/doble tiempo y marcado como `None` si la estimación no es fiable.
4. Implementar `src/analysis/aggregation.rs` y `src/audio/feature_extractor.rs`:
   - Agregar características entre segmentos (mediana/media y dispersión de BPM) devolviendo `AudioFeatures` con `None` para silencios o métricas inválidas.
5. Crear pruebas numéricas y de referencia en `tests/feature_tests.rs` usando `approx`.
6. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
7. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
