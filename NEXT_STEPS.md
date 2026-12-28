# NEXT_STEPS.md --- Próximos pasos

## Siguiente fase: Fase 7 --- Integración TUI

1. Diseñar e implementar `src/tui/state.rs` con las pantallas del flujo completo de `PLAN.md` (Sección 12):
   - Bienvenida / explicación del programa.
   - Selección de directorio musical y escaneo de primer nivel (resumen de archivos encontrados).
   - Selección de directorio de salida (con advertencia sobre rutas relativas en M3U8 si difiere del directorio musical).
   - Configuración de cantidad de playlists (`1 <= N <= canciones válidas`) y nivel de similitud (1–4, explicando que mayor nivel reduce canciones aceptadas).
   - Búsqueda, selección y confirmación de una referencia única por playlist (con manejo de coincidencias exactas, múltiples/parciales y cancelación).
   - Progreso en tiempo real del análisis paralelo en hilo secundario (manteniendo la TUI responsiva).
   - Resultados por playlist, canciones sin asignar y estadísticas completas.
   - Confirmación individual (aceptar/rechazar cada playlist), reintento con nivel inferior en memoria sin re-decodificar audio, manejo de archivo existente (sobrescribir / renombrar) y resumen final.
2. Implementar las vistas en `src/tui/screens/` (`setup.rs`, `references.rs`, `progress.rs`, `results.rs`), eventos en `src/tui/events.rs`, renderizado en `src/tui/ui.rs` y máquina de estados en `src/app.rs`.
3. Ejecutar `cargo check`, `cargo test`, `cargo clippy` y `cargo fmt --check`.
4. Actualizar `ARCHITECTURE.md`, `DEVELOPMENT_LOG.md`, `PROGRESS.md` y `NEXT_STEPS.md`.
