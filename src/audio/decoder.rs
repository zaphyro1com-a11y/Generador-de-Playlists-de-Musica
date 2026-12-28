//! Integración con Symphonia para decodificar MP3, FLAC, WAV, OGG y M4A/AAC por bloques.

use std::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use symphonia::core::audio::{AudioBufferRef, SampleBuffer};
use symphonia::core::codecs::{CODEC_TYPE_NULL, Decoder, DecoderOptions};
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;
use symphonia::core::units::Time;

use crate::error::AudioError;

/// Metadatos técnicos extraídos del contenedor/códec (sin usar etiquetas ID3/Vorbis).
#[derive(Debug, Clone, PartialEq)]
pub struct AudioMetadata {
    pub sample_rate: u32,
    pub channels: Option<u16>,
    pub duration_seconds: Option<f64>,
    pub total_frames: Option<u64>,
}

/// Decodificador progresivo de un archivo de audio mediante Symphonia.
pub struct AudioStreamDecoder {
    path: PathBuf,
    format: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    track_id: u32,
    metadata: AudioMetadata,
    sample_buf: Option<SampleBuffer<f32>>,
    decoded_any_frame: bool,
}

impl AudioStreamDecoder {
    /// Abre un archivo de audio en modo solo lectura y prepara el demultiplexor y códec.
    pub fn open(path: &Path) -> Result<Self, AudioError> {
        let file = File::open(path).map_err(|source| AudioError::OpenFailed {
            path: path.to_path_buf(),
            source,
        })?;

        let mss = MediaSourceStream::new(Box::new(file), Default::default());

        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(&ext.to_ascii_lowercase());
        }

        let probed = symphonia::default::get_probe()
            .format(
                &hint,
                mss,
                &FormatOptions::default(),
                &MetadataOptions::default(),
            )
            .map_err(|_| AudioError::UnsupportedFormat(path.to_path_buf()))?;

        let format = probed.format;

        let track = format
            .default_track()
            .or_else(|| {
                format
                    .tracks()
                    .iter()
                    .find(|t| t.codec_params.codec != CODEC_TYPE_NULL)
            })
            .ok_or_else(|| AudioError::UnsupportedFormat(path.to_path_buf()))?;

        let track_id = track.id;
        let codec_params = &track.codec_params;

        let sample_rate = codec_params
            .sample_rate
            .ok_or_else(|| AudioError::DecodeFailed {
                path: path.to_path_buf(),
                message: "Frecuencia de muestreo desconocida".to_string(),
            })?;

        let channels = codec_params
            .channels
            .map(|c| c.count() as u16)
            .filter(|&c| c > 0);

        let total_frames = codec_params.n_frames;
        let duration_seconds = total_frames.map(|frames| frames as f64 / f64::from(sample_rate));

        let decoder = symphonia::default::get_codecs()
            .make(codec_params, &DecoderOptions::default())
            .map_err(|err| AudioError::DecodeFailed {
                path: path.to_path_buf(),
                message: format!("No se pudo inicializar el códec: {err}"),
            })?;

        Ok(Self {
            path: path.to_path_buf(),
            format,
            decoder,
            track_id,
            metadata: AudioMetadata {
                sample_rate,
                channels,
                duration_seconds,
                total_frames,
            },
            sample_buf: None,
            decoded_any_frame: false,
        })
    }

    /// Devuelve los metadatos técnicos de la pista.
    pub fn metadata(&self) -> &AudioMetadata {
        &self.metadata
    }

    /// Intenta saltar a una posición temporal en muestras.
    ///
    /// Devuelve `Ok(Some(sample_pos))` si el salto tuvo éxito, o `Ok(None)` si el contenedor
    /// no soporta saltos fiables y se debe continuar leyendo secuencialmente.
    pub fn try_seek_to_sample(&mut self, target_sample: u64) -> Result<Option<u64>, AudioError> {
        let secs_total = target_sample as f64 / f64::from(self.metadata.sample_rate);
        let seconds = secs_total.trunc() as u64;
        let frac = secs_total.fract();
        let time = Time::new(seconds, frac);

        match self.format.seek(
            SeekMode::Coarse,
            SeekTo::Time {
                time,
                track_id: Some(self.track_id),
            },
        ) {
            Ok(seeked_to) => {
                self.decoder.reset();
                // Convertimos el timestamp real al que saltó el demultiplexor.
                let actual_sample = if let Some(tb) = self
                    .format
                    .tracks()
                    .iter()
                    .find(|t| t.id == self.track_id)
                    .and_then(|t| t.codec_params.time_base)
                {
                    let t = tb.calc_time(seeked_to.actual_ts);
                    ((t.seconds as f64 + t.frac) * f64::from(self.metadata.sample_rate)).round()
                        as u64
                } else {
                    target_sample
                };
                Ok(Some(actual_sample))
            }
            Err(SymphoniaError::SeekError(_)) => Ok(None),
            Err(SymphoniaError::Unsupported(_)) => Ok(None),
            Err(err) => Err(AudioError::DecodeFailed {
                path: self.path.clone(),
                message: format!("Error al posicionar flujo: {err}"),
            }),
        }
    }

    /// Decodifica el siguiente bloque de muestras mono `f32` en `out_mono`.
    ///
    /// Devuelve `Ok(false)` cuando se alcanza el fin del flujo (EOF).
    pub fn next_mono_block(&mut self, out_mono: &mut Vec<f32>) -> Result<bool, AudioError> {
        out_mono.clear();

        loop {
            let packet = match self.format.next_packet() {
                Ok(packet) => packet,
                Err(SymphoniaError::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => {
                    return Ok(false);
                }
                Err(SymphoniaError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(err) => {
                    return Err(AudioError::DecodeFailed {
                        path: self.path.clone(),
                        message: format!("Error leyendo paquete: {err}"),
                    });
                }
            };

            if packet.track_id() != self.track_id {
                continue;
            }

            match self.decoder.decode(&packet) {
                Ok(decoded) => {
                    self.decoded_any_frame = true;
                    if self.metadata.channels.is_none() {
                        let ch = decoded.spec().channels.count() as u16;
                        if ch > 0 {
                            self.metadata.channels = Some(ch);
                        }
                    }
                    append_mono_f32(decoded, &mut self.sample_buf, out_mono);
                    if !out_mono.is_empty() {
                        return Ok(true);
                    }
                }
                Err(SymphoniaError::DecodeError(msg)) => {
                    // Si aún no se ha decodificado nada válido, tratamos el archivo como corrupto.
                    if !self.decoded_any_frame {
                        return Err(AudioError::DecodeFailed {
                            path: self.path.clone(),
                            message: format!("Paquete de audio corrupto: {msg}"),
                        });
                    }
                    // Si ya hubo audio válido, intentamos continuar con el siguiente paquete.
                    continue;
                }
                Err(SymphoniaError::IoError(err)) if err.kind() == ErrorKind::UnexpectedEof => {
                    return Ok(false);
                }
                Err(SymphoniaError::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(err) => {
                    return Err(AudioError::DecodeFailed {
                        path: self.path.clone(),
                        message: format!("Error decodificando paquete: {err}"),
                    });
                }
            }
        }
    }
}

/// Convierte un `AudioBufferRef` a muestras mono `f32` reutilizando `sample_buf`.
fn append_mono_f32(
    decoded: AudioBufferRef<'_>,
    sample_buf: &mut Option<SampleBuffer<f32>>,
    out_mono: &mut Vec<f32>,
) {
    let frames = decoded.frames();
    if frames == 0 {
        return;
    }

    let spec = *decoded.spec();
    let channels = spec.channels.count().max(1);
    let required_samples = frames * channels;

    let needs_new_buf = match sample_buf {
        Some(buf) => buf.capacity() < required_samples,
        None => true,
    };

    if needs_new_buf {
        *sample_buf = Some(SampleBuffer::<f32>::new(frames as u64, spec));
    }

    if let Some(buf) = sample_buf {
        buf.copy_interleaved_ref(decoded);
        let interleaved = buf.samples();

        if channels == 1 {
            out_mono.extend_from_slice(interleaved);
        } else {
            out_mono.reserve(frames);
            let inv_ch = 1.0 / (channels as f32);
            for frame in interleaved.chunks_exact(channels) {
                let sum: f32 = frame.iter().copied().sum();
                out_mono.push(sum * inv_ch);
            }
        }
    }
}
