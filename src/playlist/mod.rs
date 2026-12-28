//! Módulo de estadísticas de playlist y generación de archivos M3U8.

pub mod m3u8_writer;
pub mod statistics;

pub use m3u8_writer::{build_m3u8_content, resolve_output_path, write_m3u8};
pub use statistics::{compute_statistics, populate_all_statistics};
