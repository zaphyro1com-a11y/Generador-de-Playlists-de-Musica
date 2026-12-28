# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 4 --- Perfiles, similitud y clasificación

1. Implementar `src/matching/reference_profile.rs`:
   - Construir `ReferenceProfile` a partir de las canciones de referencia seleccionadas, validando que tengan `AudioFeatures` suficientes.
2. Implementar `src/matching/threshold.rs`:
   - Normalización de características escalares con escalas centralizadas y distancia coseno para `chroma`.
   - Distancia ponderada normalizada `D(A, B)` renormalizando pesos cuando existan características ausentes (`None`) y exigiendo `min_valid_features`.
   - Conversión a similitud porcentual `S(A, B) = 100 * exp(-k * D(A, B))`.
   - Mapeo de `SimilarityLevel` (1..4) a umbrales de distancia máxima monotónicos.
3. Implementar `src/matching/classifier.rs`:
   - Asignación exclusiva (cada canción no-referencia a lo sumo en 1 playlist).
   - Referencia incluida al principio de su playlist.
   - Desempate determinista (por menor distancia, mayor similitud y menor `PlaylistId`).
   - Reclasificación pura en memoria para reintentos sin re-decodificar audio.
4. Crear pruebas en `tests/similarity_tests.rs` y `tests/classifier_tests.rs`.
5. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
6. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
