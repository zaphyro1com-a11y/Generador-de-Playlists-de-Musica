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
