//! Planificación y lectura acotada en memoria de segmentos distribuidos.

use std::path::Path;

use crate::audio::decoder::{AudioMetadata, AudioStreamDecoder};
use crate::config::AnalysisSettings;
use crate::error::AudioError;

/// Rango temporal de un segmento expresado en muestras mono.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentRange {
    pub start_sample: u64,
    pub len_samples: usize,
}

/// Resultado de leer los metadatos y segmentos de una canción.
#[derive(Debug, Clone)]
pub struct SegmentedAudio {
    pub metadata: AudioMetadata,
    pub segments: Vec<Vec<f32>>,
}

/// Calcula los rangos de segmentos distribuidos a lo largo de la canción.
///
/// - En canciones largas, evita los extremos (5% inicial/final, hasta 10 s) y distribuye
///   `segment_count` segmentos de `segment_duration_secs` sin solapamientos.
/// - En canciones cortas, reduce la cantidad o duración de segmentos sin duplicarlos artificialmente.
/// - Si no se conoce la duración total, planifica un segmento inicial acotado desde el inicio.
pub fn plan_segments(
    total_frames: Option<u64>,
    sample_rate: u32,
    segment_count: usize,
    segment_duration_secs: f64,
) -> Vec<SegmentRange> {
    if sample_rate == 0 || segment_count == 0 || segment_duration_secs <= 0.0 {
        return Vec::new();
    }

    let target_len = (segment_duration_secs * f64::from(sample_rate)).round() as usize;
    if target_len == 0 {
        return Vec::new();
    }

    let Some(total) = total_frames else {
        // Duración desconocida: leemos un único segmento acotado desde el inicio.
        return vec![SegmentRange {
            start_sample: 0,
            len_samples: target_len,
        }];
    };

    if total == 0 {
        return Vec::new();
    }

    // Canción más corta o similar a un único segmento: leer completa en 1 segmento.
    if total <= (target_len as u64).saturating_add(target_len as u64 / 5) {
        return vec![SegmentRange {
            start_sample: 0,
            len_samples: total as usize,
        }];
    }

    // Calcular cuántos segmentos caben sin solaparse.
    let max_fit = (total as usize / target_len).max(1);
    let effective_count = segment_count.min(max_fit);

    if effective_count == 1 {
        let start = (total - target_len as u64) / 2;
        return vec![SegmentRange {
            start_sample: start,
            len_samples: target_len,
        }];
    }

    // Evitar extremos (5% o máx 10 s) si queda espacio suficiente para todos los segmentos.
    let max_margin = u64::from(sample_rate) * 10;
    let margin = ((total as f64 * 0.05) as u64).min(max_margin);
    let usable_span = total.saturating_sub(margin * 2);
    let required_span = (effective_count * target_len) as u64;

    let (span_start, span_len) = if usable_span >= required_span {
        (margin, usable_span)
    } else {
        (0, total)
    };

    let available_gap = span_len.saturating_sub(required_span);
    let step_gap = available_gap / (effective_count as u64 - 1).max(1);

    let mut ranges = Vec::with_capacity(effective_count);
    for i in 0..effective_count {
        let start = span_start + (i as u64) * (target_len as u64 + step_gap);
        if start < total {
            let len = target_len.min((total - start) as usize);
            if len > 0 {
                ranges.push(SegmentRange {
                    start_sample: start,
                    len_samples: len,
                });
            }
        }
    }

    ranges
}

/// Decodifica los segmentos planificados de `path` de uno en uno, invocando `on_segment`
/// para mantener la memoria acotada al tamaño de un único segmento.
pub fn for_each_segment<F>(
    path: &Path,
    settings: &AnalysisSettings,
    mut on_segment: F,
) -> Result<AudioMetadata, AudioError>
where
    F: FnMut(usize, &[f32], u32) -> Result<(), AudioError>,
{
    let mut decoder = AudioStreamDecoder::open(path)?;
    let metadata = decoder.metadata().clone();

    let ranges = plan_segments(
        metadata.total_frames,
        metadata.sample_rate,
        settings.segment_count,
        settings.segment_duration_secs,
    );

    if ranges.is_empty() {
        return Ok(metadata);
    }

    let mut current_pos: u64 = 0;
    let mut block_buf: Vec<f32> = Vec::with_capacity(4096);
    let mut seg_buf: Vec<f32> = Vec::new();

    for (seg_idx, range) in ranges.iter().enumerate() {
        let seg_end = range.start_sample + range.len_samples as u64;

        // Si el segmento está más adelante, intentar salto; si falla o no es fiable, avanzar secuencialmente.
        if range.start_sample > current_pos {
            let distance = range.start_sample - current_pos;
            // Solo intentamos seek si vale la pena (p.ej. > 1 segundo de salto).
            if distance > u64::from(metadata.sample_rate)
                && let Some(seeked_sample) = decoder.try_seek_to_sample(range.start_sample)?
            {
                current_pos = seeked_sample;
            }
        }

        seg_buf.clear();
        if seg_buf.capacity() < range.len_samples {
            seg_buf.reserve(range.len_samples - seg_buf.capacity());
        }

        while current_pos < seg_end {
            if !decoder.next_mono_block(&mut block_buf)? {
                break;
            }

            let block_len = block_buf.len() as u64;
            let block_start = current_pos;
            let block_end = block_start + block_len;
            current_pos = block_end;

            if block_end <= range.start_sample {
                continue;
            }

            let take_start = range.start_sample.saturating_sub(block_start) as usize;
            let take_end = (seg_end.min(block_end) - block_start) as usize;

            if take_start < take_end && take_end <= block_buf.len() {
                seg_buf.extend_from_slice(&block_buf[take_start..take_end]);
            }
        }

        if !seg_buf.is_empty() {
            on_segment(seg_idx, &seg_buf, metadata.sample_rate)?;
        }
    }

    Ok(metadata)
}
