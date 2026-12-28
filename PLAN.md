# PLAN.md --- Generador inteligente de playlists musicales en Rust

## 1. Objetivo del proyecto

Desarrollar una aplicación de terminal interactiva (TUI), escrita
exclusivamente en Rust, que:

1.  Explore **únicamente los archivos del directorio musical indicado**,
    sin recorrer subdirectorios.
2.  Reconozca archivos MP3, FLAC, WAV, OGG y M4A.
3.  Analice el contenido de audio por segmentos y extraiga
    características musicales sin depender de etiquetas o metadatos
    embebidos.
4.  Permita crear una cantidad determinada de playlists, cada una con
    una canción de referencia que debe existir en el directorio musical.
5.  Compare las canciones con los perfiles de referencia y las asigne
    solamente cuando superen el umbral de similitud elegido.
6.  Genere un archivo `.m3u8` por playlist, sin mover, renombrar ni
    modificar los archivos originales.
7.  Muestre estadísticas de cada playlist y permita al usuario aceptar o
    rechazar los resultados antes de guardarlos.

El producto inicial será de complejidad intermedia: arquitectura
modular, TUI, análisis DSP, clasificación configurable, estadísticas,
validaciones y pruebas. No se pretende implementar inicialmente
reconocimiento semántico mediante redes neuronales ni un modelo de IA
entrenado.

------------------------------------------------------------------------

## 2. Decisiones funcionales confirmadas

  -----------------------------------------------------------------------
  Tema                                Decisión
  ----------------------------------- -----------------------------------
  Lenguaje                            Rust exclusivamente

  Interfaz                            TUI

  Formatos                            MP3, FLAC, WAV, OGG y M4A

  Metadatos embebidos                 No se utilizan como base de la
                                      similitud

  Características                     Extraídas del contenido de audio

  Directorio de entrada               Solo archivos del primer nivel; no
                                      subcarpetas

  Directorio de salida                Elegido por el usuario

  Número de playlists                 Debe ser mayor que cero y no
                                      superar el número de canciones
                                      válidas encontradas

  Referencias                         Una canción obligatoria por
                                      playlist

  Búsqueda de referencias             Por nombre de archivo, con
                                      coincidencias y confirmación del
                                      usuario

  Niveles de similitud                Escala de 1 a 4

  Nivel 1                             Más permisivo

  Nivel 4                             Más estricto

  Asignación                          Una canción se asigna como máximo a
                                      una playlist

  Canciones poco similares            Se dejan sin asignar

  Distribución equilibrada            No es un objetivo; prima la
                                      similitud

  Reintento                           Permitir bajar el nivel y repetir
                                      la clasificación con
                                      características ya calculadas

  Referencias                         Se incluyen al inicio de su
                                      playlist y no se vuelven a procesar

  Salida                              Un `.m3u8` por playlist

  Rutas M3U8                          Nombre de archivo, sin ruta
                                      absoluta

  Archivos originales                 Nunca se modifican

  Confirmación                        Mostrar resultados y preguntar si
                                      se desea guardar cada playlist
  -----------------------------------------------------------------------

### Regla de cantidad de playlists

El número solicitado debe cumplir:

`1 <= cantidad_playlists <= cantidad_canciones_validas`

Las canciones válidas son archivos reconocidos y que el programa puede
decodificar y analizar. Si un archivo tiene una extensión admitida pero
está corrupto o no puede decodificarse, debe informarse y excluirse de
la cantidad disponible.

### Regla de referencias

Cada playlist debe tener una referencia válida. El usuario introduce el
nombre del archivo o una parte de este. El sistema:

1.  Busca coincidencias entre los nombres de archivo del directorio
    principal.
2.  Si encuentra una coincidencia exacta, muestra el nombre completo y
    solicita confirmación.
3.  Si encuentra varias coincidencias aproximadas, presenta una lista
    seleccionable.
4.  Permite cancelar la selección y regresar a la búsqueda.
5.  No permite continuar hasta que todas las playlists tengan una
    referencia válida.
6.  Impide usar accidentalmente la misma canción como referencia de
    varias playlists; si se desea permitir referencias repetidas en el
    futuro, deberá ser una decisión explícita.

La referencia se analiza una sola vez. Su vector de características se
utiliza para crear el perfil de su playlist y la canción se inserta como
primer elemento de esa playlist.

------------------------------------------------------------------------

## 3. Tecnologías obligatorias

Las siguientes bibliotecas son parte central de la arquitectura. Los
agentes no deben sustituirlas por otras sin documentar una limitación
técnica concreta y solicitar aprobación.

### 3.1 Symphonia --- decodificación de audio

**Responsabilidad obligatoria:** leer y decodificar los archivos de
audio compatibles.

Uso previsto:

-   Detectar el formato real del archivo y seleccionar el demultiplexor
    y códec apropiados.
-   Decodificar audio en bloques o paquetes, sin cargar la canción
    completa en memoria.
-   Obtener muestras PCM para el análisis DSP.
-   Recuperar frecuencia de muestreo, cantidad de canales y duración
    cuando la información esté disponible.
-   Gestionar errores de archivos corruptos, formatos no compatibles y
    flujos truncados.

Habilitar en `Cargo.toml` las características necesarias para los
formatos seleccionados. Verificar explícitamente el soporte de M4A/AAC
en la versión elegida de Symphonia.

**Restricción:** Symphonia se utiliza para decodificar, no para decidir
la similitud musical.

### 3.2 RustFFT --- análisis espectral

**Responsabilidad obligatoria:** realizar las transformadas rápidas de
Fourier necesarias para extraer características frecuenciales.

Uso previsto:

-   FFT sobre ventanas de audio.
-   Cálculo de magnitudes del espectro.
-   Apoyo para centroide espectral, rolloff, contraste espectral y
    características relacionadas.
-   Reutilización de planes FFT cuando corresponda, evitando
    construirlos repetidamente.

Aplicar una función de ventana adecuada, como Hann, antes de la FFT para
reducir discontinuidades en los bordes de cada segmento.

**Restricción:** RustFFT no calcula por sí solo BPM, tonalidad ni
conceptos musicales de alto nivel. Es una herramienta matemática que los
algoritmos DSP del proyecto utilizarán.

### 3.3 Ratatui --- interfaz TUI

**Responsabilidad obligatoria:** construir toda la interfaz visual de
terminal.

Vistas previstas:

-   Pantalla inicial y explicación del programa.
-   Selección de directorios.
-   Resumen de archivos encontrados.
-   Configuración del número de playlists y nivel de similitud.
-   Búsqueda y confirmación de referencias.
-   Progreso del análisis.
-   Resultados de clasificación.
-   Estadísticas por playlist.
-   Confirmación de guardado y resumen final.

Usar componentes visuales como tablas, listas seleccionables, bloques,
barras de progreso y mensajes de estado.

### 3.4 Crossterm --- interacción con la terminal

**Responsabilidad obligatoria:** gestionar el backend de terminal y la
entrada del usuario.

Uso previsto:

-   Eventos de teclado.
-   Navegación por menús y listas.
-   Control del modo raw.
-   Alternancia al modo de pantalla alternativa cuando sea necesario.
-   Restauración correcta de la terminal al salir, incluso si ocurre un
    error.

Ratatui se encargará del renderizado y Crossterm de los eventos y
operaciones de terminal. Mantener separada la lógica de interacción de
la lógica de negocio.

### 3.5 Rayon --- paralelismo

**Responsabilidad obligatoria:** paralelizar el análisis de canciones
independientes cuando sea seguro y beneficioso.

Uso previsto:

-   Distribuir el análisis de archivos entre los hilos disponibles.
-   Procesar archivos distintos en paralelo.
-   Reunir los resultados en una colección compartida de resultados, sin
    permitir escrituras concurrentes inseguras.
-   Mantener progreso y errores de forma segura.

**Restricciones:**

-   No crear un hilo por canción sin límite.
-   No decodificar simultáneamente un número ilimitado de archivos.
-   Evitar contención sobre estructuras compartidas.
-   Mantener resultados deterministas: el orden final de canciones no
    debe depender del orden en que terminen los hilos.
-   Cada tarea debe procesar su archivo de manera independiente y
    devolver un resultado.

### 3.6 Bibliotecas auxiliares recomendadas

  -----------------------------------------------------------------------
  Biblioteca                          Uso
  ----------------------------------- -----------------------------------
  `serde`                             Serialización de estructuras de
                                      configuración y resultados

  `toml`                              Configuración persistente opcional

  `thiserror`                         Tipos de error propios de cada
                                      módulo

  `anyhow`                            Contexto de errores en la capa de
                                      aplicación

  `clap`                              Argumentos CLI opcionales, por
                                      ejemplo mostrar ayuda o versión

  `tempfile`                          Pruebas de archivos y directorios
                                      temporales

  `approx`                            Comparaciones numéricas en pruebas
                                      DSP
  -----------------------------------------------------------------------

La exploración del directorio puede realizarse inicialmente con
`std::fs::read_dir`, ya que no se necesitan subdirectorios. No añadir
dependencias que no aporten una función concreta.

------------------------------------------------------------------------

## 4. Arquitectura general

Separar el proyecto por responsabilidades. La interfaz no debe contener
algoritmos DSP ni lógica de escritura de playlists.

``` text
src/
├── main.rs
├── app.rs
├── config/
│   ├── mod.rs
│   └── settings.rs
├── domain/
│   ├── mod.rs
│   ├── track.rs
│   ├── features.rs
│   ├── playlist.rs
│   └── similarity.rs
├── scanner/
│   ├── mod.rs
│   └── directory_scanner.rs
├── audio/
│   ├── mod.rs
│   ├── decoder.rs
│   ├── segmenter.rs
│   └── feature_extractor.rs
├── analysis/
│   ├── mod.rs
│   ├── bpm.rs
│   ├── spectral.rs
│   ├── chroma.rs
│   └── aggregation.rs
├── matching/
│   ├── mod.rs
│   ├── reference_profile.rs
│   ├── threshold.rs
│   └── classifier.rs
├── playlist/
│   ├── mod.rs
│   ├── m3u8_writer.rs
│   └── statistics.rs
├── tui/
│   ├── mod.rs
│   ├── events.rs
│   ├── state.rs
│   ├── ui.rs
│   └── screens/
│       ├── setup.rs
│       ├── references.rs
│       ├── progress.rs
│       └── results.rs
└── error.rs

tests/
├── scanner_tests.rs
├── decoder_tests.rs
├── feature_tests.rs
├── similarity_tests.rs
├── classifier_tests.rs
└── m3u8_tests.rs
```

Los agentes pueden ajustar nombres o dividir archivos si lo justifican,
pero deben conservar las fronteras de responsabilidad.

### 4.1 Responsabilidades por capa

-   `domain`: estructuras de datos y reglas fundamentales, sin depender
    de la TUI.
-   `scanner`: descubrimiento y validación inicial de archivos.
-   `audio`: decodificación y procesamiento por segmentos.
-   `analysis`: algoritmos que calculan características.
-   `matching`: perfiles, umbrales, distancia y asignación.
-   `playlist`: estadísticas y escritura M3U8.
-   `tui`: presentación y captura de acciones del usuario.
-   `app`: coordina el flujo de trabajo.
-   `config`: valores configurables y opciones del programa.
-   `error`: errores tipados y propagación consistente.

------------------------------------------------------------------------

## 5. Modelo de datos

Diseñar estructuras independientes de la interfaz y de la implementación
concreta de los algoritmos.

### 5.1 Track

Representa un archivo musical encontrado.

Campos conceptuales:

-   `id`: identificador interno estable durante la ejecución.
-   `path`: ruta completa del archivo.
-   `file_name`: nombre del archivo, conservando su extensión.
-   `format`: formato detectado.
-   `duration_seconds`: duración, si se puede determinar.
-   `sample_rate`: frecuencia de muestreo.
-   `channels`: número de canales.
-   `features`: características agregadas calculadas.
-   `analysis_status`: pendiente, procesado o error.

No depender de título, artista, álbum o género embebidos.

### 5.2 AudioFeatures

Representa las características musicales extraídas.

Características iniciales:

-   BPM estimado.
-   RMS Energy.
-   Spectral Centroid.
-   Spectral Rolloff.
-   Zero Crossing Rate.
-   Chroma (12 dimensiones).
-   Spectral Contrast.

Las características que no puedan calcularse de forma fiable deben
representarse como ausentes, no como cero. Cero es un valor numérico
real y no debe confundirse con dato desconocido.

Cada característica debe documentar:

-   Unidad.
-   Rango esperado.
-   Método de cálculo.
-   Política ante valores inválidos.
-   Método de normalización.

### 5.3 Playlist

Representa una playlist lógica:

-   Identificador.
-   Nombre de salida.
-   Canción de referencia.
-   Perfil de referencia.
-   Nivel de similitud seleccionado.
-   Umbral efectivo.
-   Canciones asignadas.
-   Estadísticas calculadas.
-   Estado de confirmación del usuario.

### 5.4 TrackMatch

Resultado de comparar una canción con una referencia:

-   ID de canción.
-   ID de playlist de referencia.
-   Distancia normalizada.
-   Similitud expresada en porcentaje.
-   Resultado: aceptada o rechazada.
-   Motivo de rechazo, si se puede identificar.

------------------------------------------------------------------------

## 6. Exploración del directorio

Implementar un escáner que:

1.  Valide que el directorio exista y sea legible.
2.  Lea solamente sus entradas directas.
3.  Ignore directorios y subdirectorios.
4.  Filtre extensiones admitidas, sin depender de mayúsculas o
    minúsculas.
5.  Ordene los archivos de manera determinista.
6.  Evite procesar dos veces la misma ruta.
7.  Presente al usuario el total encontrado.
8.  Distinga archivos con extensión admitida de archivos que
    posteriormente no puedan decodificarse.

No modificar, mover ni renombrar archivos.

La búsqueda de referencias debe realizarse sobre los nombres de archivo,
no sobre metadatos internos.

### Búsqueda de referencia

Implementar una búsqueda por nombre que pueda:

-   Reconocer coincidencia exacta.
-   Reconocer coincidencias parciales o aproximadas.
-   Mostrar el nombre completo y la extensión.
-   Mostrar varias opciones cuando haya ambigüedad.
-   Permitir confirmar, elegir otra opción o regresar.

No seleccionar silenciosamente una coincidencia aproximada.

------------------------------------------------------------------------

## 7. Análisis de audio por segmentos

### 7.1 Estrategia

No cargar una canción completa en memoria. Symphonia debe decodificarla
progresivamente y el analizador debe trabajar con ventanas de muestras.

Para cada canción:

1.  Leer los parámetros de audio.
2.  Determinar su duración cuando sea posible.
3.  Seleccionar posiciones distribuidas a lo largo de la canción.
4.  Decodificar los bloques necesarios para analizar esas posiciones.
5.  Calcular características por segmento.
6.  Agregar los resultados en un vector representativo de la canción.
7.  Liberar los buffers temporales.

Como configuración inicial de desarrollo, utilizar cinco segmentos de
veinte segundos, distribuidos entre el inicio, zonas intermedias y
final, evitando los extremos cuando sea necesario. Esta configuración
debe ser ajustable y validarse con archivos reales.

Para canciones demasiado cortas, adaptar el número y longitud de
segmentos. No duplicar artificialmente segmentos para aparentar que hay
más muestras.

### 7.2 Precaución sobre lectura por segmentos

Algunos formatos requieren avanzar por el flujo para llegar a posiciones
posteriores. No asumir que todos los contenedores permiten saltos
exactos y eficientes.

El agente responsable de Symphonia debe evaluar la búsqueda temporal y
el comportamiento de cada formato. Si un salto no es fiable, decodificar
secuencialmente y descartar las muestras que no pertenezcan a los
segmentos elegidos. Mantener acotada la memoria, aunque el tiempo de
lectura sea mayor.

### 7.3 Características a extraer

**BPM**

Implementar un estimador de tempo basado en envolvente de energía,
detección de transitorios y autocorrelación u otro método DSP
documentado. Corregir posibles ambigüedades de medio tiempo/doble tiempo
cuando sea posible. Marcar como ausente si la estimación no es fiable.

**RMS Energy**

Calcular la energía RMS por ventanas y agregarla por segmento. Usar una
definición consistente y documentar si las muestras se normalizan antes
del cálculo.

**Spectral Centroid**

Calcular el centroide del espectro de magnitud. Es una aproximación del
brillo espectral.

**Spectral Rolloff**

Calcular la frecuencia por debajo de la cual se concentra una proporción
documentada de la energía espectral.

**Zero Crossing Rate**

Calcular la tasa de cruces por cero en ventanas de audio.

**Chroma**

Obtener una representación de energía asociada a las doce clases de
altura musical. Documentar la frecuencia de referencia, el tratamiento
de armónicos y la normalización.

**Spectral Contrast**

Calcular diferencias entre regiones de picos y valles del espectro,
usando bandas definidas y consistentes.

### 7.4 Agregación entre segmentos

No comparar segmentos de una canción directamente con segmentos
arbitrarios de otra. Crear un vector resumen por canción:

-   Media o mediana de cada característica.
-   Dispersión de características cuando aporte información.
-   Valores ausentes explícitos.
-   BPM representativo y, opcionalmente, variabilidad del BPM.

La mediana puede ser más robusta frente a intros, silencios y cambios
puntuales. Documentar la decisión para cada característica.

------------------------------------------------------------------------

## 8. Perfil de referencia y umbrales

Cada playlist tiene una canción de referencia obligatoria. Su vector de
características constituye el centro inicial de comparación de esa
playlist.

No es necesario comparar todas las canciones entre sí. El proceso
principal compara cada canción con cada perfil de referencia.

### 8.1 Distancia normalizada y ponderada

Implementar una distancia ponderada sobre características normalizadas.
Una fórmula inicial posible:

\[ D(A,B)=`\sqrt{\sum_{i=1}^{n}w_i
\left(\frac{A_i-B_i}{R_i}\right)^2}`{=tex} \]

Donde:

-   `A` y `B` son los vectores de características.
-   `w_i` es el peso de la característica.
-   `R_i` es una escala de normalización válida para esa característica.
-   `D` es la distancia resultante.

Los pesos deben estar centralizados en configuración y documentados. No
asignar pesos arbitrarios dispersos por el código.

Para Chroma, utilizar una distancia apropiada para vectores
normalizados, por ejemplo similitud coseno o una distancia circular si
se representa tonalidad. No tratar las doce dimensiones como una
característica escalar.

Los valores ausentes deben excluirse de la comparación y los pesos
restantes deben renormalizarse. Definir una cantidad mínima de
características válidas para aceptar una comparación. Si no se alcanza,
el resultado debe ser "insuficientes datos", no una similitud inventada.

### 8.2 Conversión a porcentaje

Se puede convertir la distancia a una puntuación legible:

\[ S(A,B)=100`\cdot `{=tex}e\^{-kD(A,B)} \]

`k` controla la velocidad de disminución de la puntuación. Debe
calibrarse y documentarse con pruebas; no presentar el resultado como
probabilidad estadística.

El porcentaje representa similitud entre vectores de características
calculadas, no una probabilidad de que dos canciones sean percibidas
como iguales por una persona.

### 8.3 Niveles 1--4

Definir una escala ordenada:

  Nivel   Comportamiento
  ------- ---------------------------------------
  1       Más permisivo; acepta mayor distancia
  2       Permisivo-intermedio
  3       Estricto
  4       Más estricto; acepta menor distancia

El nivel se convierte en un umbral de aceptación. El umbral debe ser
centralizado y configurable, con valores iniciales validados mediante
pruebas y ejemplos de audio. No inventar que un nivel equivale a un
porcentaje universal: la escala depende de las características, su
normalización y el algoritmo.

La interfaz debe explicar que aumentar el nivel reduce la cantidad
probable de canciones aceptadas.

### 8.4 Asignación exclusiva

Para cada canción que no sea una referencia:

1.  Compararla con todos los perfiles de playlist.
2.  Descartar comparaciones con datos insuficientes.
3.  Descartar playlists cuyo umbral no se supere.
4.  Si ninguna playlist acepta la canción, dejarla sin asignar.
5.  Si varias la aceptan, asignarla a la playlist con mayor similitud.
6.  Resolver empates con una regla determinista documentada.

Una canción no puede aparecer en dos playlists generadas.

Las referencias se agregan al principio de su propia playlist y no pasan
por la clasificación general.

------------------------------------------------------------------------

## 9. Reintentos y confirmación de resultados

Una vez realizada la clasificación:

1.  Mostrar las canciones asignadas a cada playlist.
2.  Mostrar la puntuación de similitud de cada canción.
3.  Mostrar las canciones que quedaron fuera.
4.  Mostrar estadísticas preliminares.
5.  Preguntar al usuario si desea guardar los resultados.

Si el usuario no está satisfecho:

-   Ofrecer reducir el nivel de similitud.
-   Volver a clasificar utilizando los vectores de características que
    ya están en memoria.
-   No volver a decodificar ni analizar los archivos si los datos siguen
    disponibles.
-   Mostrar nuevamente los resultados y pedir confirmación.

El usuario debe poder aceptar o rechazar cada playlist individualmente.
Si rechaza una playlist, no escribir su archivo M3U8. Las playlists
aceptadas pueden guardarse sin obligar a guardar las rechazadas.

Si una playlist queda vacía o solo contiene la referencia, mostrarlo
claramente. No crear canciones artificiales ni asignar canciones que no
superen el umbral.

------------------------------------------------------------------------

## 10. Estadísticas de cada playlist

Calcular y mostrar, como mínimo:

### Cantidad de canciones

Número de canciones asignadas, incluyendo la referencia.

### Duración total

Suma de las duraciones disponibles. Si hay canciones sin duración
fiable, indicarlo y no presentar una suma incompleta como total exacto.

### BPM promedio

Promedio aritmético de los BPM válidos. Mostrar cuántas canciones
contribuyeron al cálculo.

### Desviación estándar de BPM

Usar desviación estándar poblacional para describir la variabilidad de
BPM dentro de la playlist:

\[ `\sigma`{=tex}\_{BPM}=
`\sqrt{\frac{1}{N}\sum_{i=1}^{N}(BPM_i-\overline{BPM})^2}`{=tex} \]

Si se utiliza una muestra en vez de la población, documentarlo. Para
describir todas las canciones de la playlist generada, la desviación
poblacional es la opción recomendada.

### Similitud promedio

Promediar las puntuaciones de similitud de las canciones asignadas
respecto a la referencia de esa playlist. Excluir la referencia del
promedio o mostrarla por separado con 100% de similitud consigo misma,
para no inflar artificialmente el resultado.

Mostrar también el número de canciones que contribuyeron al promedio.

No calcular estadísticas sobre valores ausentes como si fueran cero.

------------------------------------------------------------------------

## 11. Generación de archivos M3U8

Implementar un escritor dedicado, independiente del clasificador y de la
TUI.

Requisitos:

-   Un archivo `.m3u8` por playlist aceptada.
-   Codificación UTF-8.
-   Encabezado `#EXTM3U`.
-   Una entrada por canción.
-   Referencia como primera canción.
-   No repetir una canción dentro de la misma playlist.
-   No incluir canciones rechazadas.
-   No modificar archivos de audio.
-   No sobrescribir silenciosamente un archivo existente.
-   Informar errores de escritura y permitir elegir otro nombre o
    ubicación.

### Rutas

La decisión solicitada es escribir solamente el nombre del archivo, sin
ruta absoluta. Ejemplo:

``` m3u
#EXTM3U
#EXTINF:245,Nombre de canción
Nombre de canción.mp3
```

**Limitación importante:** en M3U8 estándar, una ruta relativa se
interpreta respecto a la ubicación del archivo `.m3u8`, no respecto al
directorio musical seleccionado por la aplicación. Si el directorio de
salida es distinto del directorio musical, escribir solamente el nombre
del archivo puede no permitir que algunos reproductores encuentren la
canción.

La implementación debe respetar inicialmente la decisión de escribir
solo el nombre y mostrar una advertencia clara sobre esta limitación. No
cambiar silenciosamente a rutas absolutas. Una futura mejora podría
ofrecer rutas relativas calculadas desde el directorio de salida hasta
el directorio musical.

------------------------------------------------------------------------

## 12. Flujo completo de la aplicación

``` text
INICIO
  |
  v
Mostrar pantalla inicial
  |
  v
Solicitar directorio musical
  |
  v
Escanear solo el primer nivel
  |
  v
Validar cantidad de canciones
  |
  v
Solicitar directorio de salida
  |
  v
Solicitar cantidad de playlists
  |
  v
Validar cantidad <= canciones válidas encontradas
  |
  v
Solicitar una referencia por playlist
  |
  v
Buscar, seleccionar y confirmar cada referencia
  |
  v
Analizar referencias
  |
  v
Crear perfiles de referencia
  |
  v
Analizar el resto de las canciones por segmentos
  |
  v
Extraer y agregar características
  |
  v
Solicitar nivel de similitud (1–4)
  |
  v
Clasificar canciones contra todos los perfiles
  |
  v
Mostrar canciones, similitudes y estadísticas
  |
  v
¿Usuario acepta guardar?
  |                    |
  | Sí                 | No
  v                    v
Confirmar playlists    ¿Reducir nivel y reintentar?
  |                    |
  v                    +---- Sí: reclasificar vectores
Escribir M3U8          |
  |                    +---- No: cancelar o regresar
  v
Mostrar resumen final
  |
  v
FIN
```

------------------------------------------------------------------------

## 13. Plan de ejecución por fases

Las fases deben completarse en orden. Cada fase debe dejar el proyecto
compilable y con pruebas relevantes.

### Fase 0 --- Preparación del proyecto

**Objetivo:** establecer la base técnica.

Tareas:

-   Crear proyecto Cargo.
-   Configurar módulos y estructura inicial.
-   Añadir las dependencias obligatorias.
-   Configurar características de Symphonia para formatos requeridos.
-   Crear tipos iniciales de error.
-   Definir formato de configuración.
-   Establecer `cargo fmt`, `cargo clippy` y `cargo test` como
    controles.

Criterios de aceptación:

-   El proyecto compila.
-   Las dependencias principales están declaradas.
-   La estructura de módulos está creada.
-   Existe una pantalla TUI mínima.

### Fase 1 --- Exploración de archivos

**Objetivo:** encontrar archivos musicales válidos en el directorio
indicado.

Tareas:

-   Validar directorio.
-   Enumerar únicamente entradas directas.
-   Filtrar extensiones.
-   Normalizar comparación de extensiones a minúsculas.
-   Ordenar resultados.
-   Implementar búsqueda por nombre de archivo.
-   Implementar confirmación y selección de coincidencias.

Criterios de aceptación:

-   No se recorren subdirectorios.
-   Los formatos admitidos se reconocen por extensión.
-   Los archivos no compatibles se ignoran.
-   Las referencias ambiguas requieren selección explícita.
-   La lista de resultados es determinista.

### Fase 2 --- Decodificación de audio

**Objetivo:** integrar Symphonia.

Tareas:

-   Abrir archivos.
-   Detectar contenedor y códec.
-   Decodificar bloques PCM.
-   Obtener frecuencia de muestreo y canales.
-   Manejar formatos y errores.
-   Comprobar archivos de los cinco formatos requeridos.
-   Diseñar lectura secuencial y acceso a segmentos.

Criterios de aceptación:

-   Se decodifican archivos de prueba MP3, FLAC, WAV, OGG y M4A/AAC.
-   Los archivos corruptos generan errores controlados.
-   No se carga el audio completo de canciones largas en memoria.
-   La terminal se mantiene operativa durante el análisis.

### Fase 3 --- Segmentación y extracción DSP

**Objetivo:** calcular características musicales.

Tareas:

-   Implementar selección de segmentos distribuidos.
-   Implementar ventanas de análisis.
-   Integrar RustFFT.
-   Calcular RMS, centroide, rolloff, ZCR, chroma y contraste espectral.
-   Implementar estimación BPM.
-   Agregar valores de los segmentos.
-   Definir tratamiento de características ausentes.
-   Añadir pruebas numéricas y archivos de audio de referencia.

Criterios de aceptación:

-   El mismo archivo produce resultados consistentes dentro de
    tolerancias definidas.
-   Canciones cortas se procesan sin errores.
-   Silencios y segmentos inválidos no producen valores engañosos.
-   Las características y unidades están documentadas.
-   El uso de memoria permanece acotado por buffers y resultados, no por
    la duración completa del audio.

### Fase 4 --- Perfiles, similitud y clasificación

**Objetivo:** implementar el núcleo de agrupación.

Tareas:

-   Crear perfil por referencia.
-   Definir normalización de características.
-   Definir pesos.
-   Implementar distancia ponderada.
-   Implementar similitud porcentual.
-   Implementar umbrales 1--4.
-   Implementar asignación exclusiva.
-   Excluir canciones por debajo del umbral.
-   Resolver empates de forma determinista.

Criterios de aceptación:

-   Cada playlist tiene un único perfil de referencia.
-   Las referencias se incluyen al principio de su playlist.
-   Ninguna canción se asigna a dos playlists.
-   Las canciones no aceptadas quedan fuera.
-   Los niveles tienen exigencia monotónica: nivel 4 nunca debe aceptar
    una distancia que el nivel 1 rechaza, manteniendo iguales los demás
    parámetros.

### Fase 5 --- Paralelismo y control de memoria

**Objetivo:** acelerar el análisis con Rayon sin perder estabilidad.

Tareas:

-   Paralelizar tareas independientes por archivo.
-   Limitar el número de trabajos simultáneos si las pruebas lo
    requieren.
-   Evitar compartir decodificadores o buffers mutables entre tareas.
-   Ordenar resultados por un identificador estable.
-   Diseñar comunicación de progreso con la TUI.
-   Medir uso de CPU y memoria.

Criterios de aceptación:

-   Los resultados son equivalentes a la ejecución secuencial dentro de
    tolerancias.
-   No hay carreras de datos.
-   No hay crecimiento ilimitado de memoria.
-   Los errores individuales no interrumpen todo el lote.

### Fase 6 --- Estadísticas y M3U8

**Objetivo:** producir archivos reproducibles y estadísticas correctas.

Tareas:

-   Calcular cantidad de canciones.
-   Calcular duración total.
-   Calcular BPM promedio.
-   Calcular desviación estándar poblacional de BPM.
-   Calcular similitud promedio excluyendo la referencia.
-   Implementar escritor M3U8 UTF-8.
-   Escribir solo nombres de archivo.
-   Proteger contra sobrescrituras.
-   Manejar errores de escritura.

Criterios de aceptación:

-   Los archivos contienen encabezado válido.
-   La referencia aparece primero.
-   No hay entradas duplicadas.
-   No aparecen canciones rechazadas.
-   Las estadísticas coinciden con cálculos independientes de prueba.
-   No se modifica ningún archivo original.

### Fase 7 --- Integración TUI

**Objetivo:** integrar el flujo completo con Ratatui y Crossterm.

Tareas:

-   Crear pantallas y navegación.
-   Integrar selección de carpetas.
-   Integrar configuración de playlists.
-   Integrar búsqueda de referencias.
-   Mostrar progreso.
-   Mostrar resultados y estadísticas.
-   Implementar aceptación/rechazo por playlist.
-   Implementar reintentos con nivel inferior.
-   Restaurar terminal correctamente al salir.

Criterios de aceptación:

-   El flujo completo se puede ejecutar sin editar archivos de
    configuración manualmente.
-   Los errores se muestran de forma comprensible.
-   El usuario puede regresar a pasos anteriores cuando corresponda.
-   La terminal se restaura incluso ante errores o cancelación.

### Fase 8 --- Pruebas integrales y estabilización

**Objetivo:** validar el programa de extremo a extremo.

Tareas:

-   Crear conjunto de audio de prueba con distintos formatos.
-   Probar nombres Unicode y rutas con espacios.
-   Probar directorios vacíos.
-   Probar referencias inexistentes y ambiguas.
-   Probar canciones corruptas y demasiado cortas.
-   Probar playlists sin canciones aceptadas.
-   Probar reducción de nivel y reclasificación.
-   Probar salida existente y permisos insuficientes.
-   Medir rendimiento y memoria.
-   Documentar instalación y uso.

Criterios de aceptación:

-   `cargo fmt --check` pasa.
-   `cargo clippy` no presenta advertencias relevantes sin justificar.
-   `cargo test` pasa.
-   El flujo integral genera playlists válidas.
-   Los archivos de origen permanecen intactos.
-   El manual explica limitaciones y formatos soportados.

------------------------------------------------------------------------

## 14. Estrategia de pruebas

### Pruebas unitarias

-   Filtro de extensiones.
-   Búsqueda de nombres.
-   Cálculo de duración.
-   Segmentación de canciones.
-   Ventanas FFT.
-   Cálculo de cada característica.
-   Normalización.
-   Distancia y similitud.
-   Umbrales 1--4.
-   Asignación exclusiva.
-   Estadísticas.
-   Serialización M3U8.

### Pruebas de integración

-   Decodificación de un archivo de cada formato.
-   Análisis de una carpeta mixta.
-   Selección de varias referencias.
-   Clasificación de un conjunto de canciones.
-   Reintento con un nivel más permisivo.
-   Escritura de varias playlists.
-   Verificación de que el directorio original no cambia.

### Pruebas de rendimiento

Medir al menos:

-   Tiempo de análisis por minuto de audio.
-   Memoria máxima durante el análisis.
-   Escalabilidad con Rayon.
-   Diferencia entre ejecución secuencial y paralela.

No fijar objetivos de rendimiento arbitrarios antes de medir en el
hardware de referencia. Registrar el hardware y las condiciones de las
pruebas.

------------------------------------------------------------------------

## 15. Contratos entre agentes de IA

Si el desarrollo se distribuye entre varios agentes, asignar
responsabilidades y contratos claros.

### Agente 1 --- Arquitectura e integración

Responsabilidades:

-   Mantener la estructura del proyecto.
-   Definir interfaces entre módulos.
-   Revisar dependencias.
-   Integrar entregas.
-   Mantener compilación y pruebas globales.

No debe reimplementar por su cuenta algoritmos que pertenecen a otro
agente.

### Agente 2 --- Audio y decodificación

Responsabilidades:

-   Integrar Symphonia.
-   Decodificar formatos requeridos.
-   Implementar lectura por segmentos.
-   Gestionar buffers y errores de audio.

Entregable: API de decodificación estable que entregue muestras PCM por
bloques.

### Agente 3 --- DSP y características

Responsabilidades:

-   Integrar RustFFT.
-   Implementar características espectrales.
-   Implementar BPM, RMS y chroma.
-   Agregar resultados por canción.
-   Documentar unidades y normalización.

Entregable: función que reciba audio segmentado y devuelva
`AudioFeatures`.

### Agente 4 --- Similitud y clasificación

Responsabilidades:

-   Implementar perfiles de referencia.
-   Implementar normalización y distancia.
-   Implementar niveles 1--4.
-   Clasificar sin duplicar canciones.
-   Permitir reclasificación sin análisis de audio.

Entregable: clasificador independiente de la TUI.

### Agente 5 --- TUI y experiencia de usuario

Responsabilidades:

-   Implementar Ratatui y Crossterm.
-   Crear pantallas y navegación.
-   Mostrar progreso y resultados.
-   Recoger confirmaciones y reintentos.

Entregable: interfaz que consuma las APIs de aplicación, sin implementar
lógica DSP.

### Agente 6 --- Salida y pruebas

Responsabilidades:

-   Implementar estadísticas.
-   Implementar escritor M3U8.
-   Crear pruebas de integración.
-   Verificar que los originales no se modifiquen.

Entregable: archivos M3U8 correctos y pruebas reproducibles.

### Reglas de colaboración

-   Antes de modificar una interfaz compartida, coordinar el cambio con
    el agente de arquitectura.
-   No crear tipos duplicados para representar la misma entidad.
-   No añadir dependencias sin justificar su necesidad.
-   Cada agente debe entregar código compilable y pruebas de su módulo.
-   No declarar una fase terminada si sus criterios de aceptación no se
    cumplen.
-   Mantener decisiones técnicas documentadas en este archivo o en
    documentos vinculados.
-   El agente de integración debe resolver conflictos y validar el
    proyecto completo.

------------------------------------------------------------------------

## 16. Riesgos técnicos y decisiones que requieren validación

1.  **BPM:** su estimación puede fallar con música ambiental, ritmos
    irregulares, intros o cambios de tempo.
2.  **M4A:** confirmar que el códec AAC requerido está habilitado en
    Symphonia.
3.  **Segmentos:** ciertos formatos pueden requerir decodificación
    secuencial para llegar a posiciones posteriores.
4.  **Características ausentes:** no todas las canciones producen
    estimaciones válidas de todas las características.
5.  **Similitud:** la semejanza de características DSP no equivale
    necesariamente a semejanza perceptual humana.
6.  **Pesos:** deben calibrarse con pruebas auditivas y conjuntos de
    canciones variados.
7.  **Umbrales:** los niveles 1--4 son niveles relativos del algoritmo,
    no valores universales.
8.  **Rutas M3U8:** escribir solo el nombre del archivo puede no
    funcionar cuando la playlist se guarda en un directorio distinto al
    musical.
9.  **Rayon:** el paralelismo puede aumentar el consumo de memoria;
    limitar tareas simultáneas si es necesario.
10. **Archivos corruptos:** deben registrarse y excluirse sin detener
    todo el análisis.

------------------------------------------------------------------------

## 17. Definición de terminado (Definition of Done)

El proyecto se considera terminado cuando:

-   [ ] Compila como aplicación Rust.
-   [ ] Utiliza Symphonia para decodificar los cinco formatos acordados.
-   [ ] Utiliza RustFFT para el análisis espectral.
-   [ ] Utiliza Ratatui para toda la interfaz TUI.
-   [ ] Utiliza Crossterm para eventos y operaciones de terminal.
-   [ ] Utiliza Rayon para paralelizar el análisis de canciones.
-   [ ] Explora únicamente el primer nivel del directorio musical.
-   [ ] Exige una referencia válida por playlist.
-   [ ] Analiza las canciones por segmentos.
-   [ ] Construye un perfil por referencia.
-   [ ] Aplica niveles de similitud del 1 al 4.
-   [ ] Asigna cada canción como máximo a una playlist.
-   [ ] Excluye canciones que no superan el umbral.
-   [ ] Permite reclasificar sin volver a decodificar el audio.
-   [ ] Muestra resultados y solicita confirmación antes de guardar.
-   [ ] Genera un `.m3u8` por playlist aceptada.
-   [ ] Incluye las referencias al inicio.
-   [ ] Presenta las estadísticas solicitadas.
-   [ ] No modifica archivos originales.
-   [ ] Incluye pruebas y documentación de instalación y uso.

------------------------------------------------------------------------

## 18. Instrucción inicial para el agente coordinador

Antes de escribir la implementación completa:

1.  Lee este `PLAN.md` íntegramente.
2.  Resume la arquitectura y las decisiones obligatorias.
3.  Revisa las versiones actuales y características de las dependencias
    Rust propuestas.
4.  Identifica incompatibilidades de formatos, códecs o APIs antes de
    programar.
5.  Propón las interfaces públicas de los módulos y los tipos
    compartidos.
6.  Divide el trabajo en tareas pequeñas, verificables y ordenadas.
7.  No implementes simultáneamente módulos con contratos aún no
    definidos.
8.  Comienza por la Fase 0 y avanza solo después de cumplir sus
    criterios de aceptación.
9.  No cambies requisitos funcionales sin solicitar aprobación.
10. Mantén este documento actualizado si una decisión técnica aprobada
    cambia.

**Prioridad general:** corrección de la clasificación, uso acotado de
memoria, integridad de los archivos originales y resultados
reproducibles antes que optimizaciones prematuras.
