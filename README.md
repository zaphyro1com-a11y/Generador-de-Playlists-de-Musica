# Generador Inteligente de Playlists Musicales

Aplicación de terminal (TUI) escrita en Rust que analiza el contenido de audio de una carpeta musical mediante DSP y genera playlists `.m3u8` por similitud acústica sin depender de metadatos embebidos ni modificar los archivos originales.

## Requisitos e instalación

- Rust (edición 2024, `rustc >= 1.85` recomendado).

```bash
cargo build --release
```

## Uso

Ejecutar la aplicación interactiva:

```bash
cargo run --release
```

Opcionalmente, cargar una configuración TOML personalizada:

```bash
./target/release/generador_de_playlist --config ruta/a/config.toml
```

Mostrar ayuda o versión:

```bash
./target/release/generador_de_playlist --help
./target/release/generador_de_playlist --version
```

### Flujo interactivo en la TUI

1. **Directorio musical**: se escanea únicamente el primer nivel (no recorre subcarpetas).
2. **Directorio de salida**: carpeta donde se escribirán los archivos `.m3u8`.
3. **Configuración**: cantidad de playlists (`1 <= N <= canciones válidas`) y nivel de similitud (`1` = más permisivo, `4` = más estricto).
4. **Referencias**: búsqueda por nombre de archivo con confirmación explícita (sin duplicar referencias).
5. **Análisis paralelo**: progreso en tiempo real con `rayon`, lectura acotada por segmentos con `symphonia` y análisis espectral con `rustfft`.
6. **Resultados y guardado**:
   - `↑` / `↓`: seleccionar playlist.
   - `Space` / `a`: aceptar o rechazar la playlist seleccionada.
   - `Tab`: alternar entre detalle de playlist y canciones excluidas/errores.
   - `r`: reducir el nivel de similitud y reclasificar en memoria sin volver a decodificar audio.
   - `s`: guardar únicamente las playlists aceptadas en formato `.m3u8` UTF-8.

## Formatos soportados

- MP3
- FLAC
- WAV
- OGG (Vorbis)
- M4A (AAC)

## Limitaciones conocidas

- **Rutas en `.m3u8`**: por especificación del proyecto, las playlists escriben únicamente el nombre del archivo (`archivo.mp3`). Si el directorio de salida es distinto al directorio musical, algunos reproductores pueden requerir que el `.m3u8` resida junto a los archivos de audio.
- **Estimación de BPM**: puede marcarse como ausente (`None`) en música ambiental, sin pulsos claros o con cambios de tempo.
- **Similitud DSP**: los porcentajes y niveles 1–4 reflejan distancia matemática entre vectores acústicos normalizados, no una probabilidad estadística ni similitud perceptual humana garantizada.
