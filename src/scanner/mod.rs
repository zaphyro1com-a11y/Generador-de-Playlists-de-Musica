//! Módulo de exploración de directorios y búsqueda de referencias.

pub mod directory_scanner;

pub use directory_scanner::{ReferenceSearchResult, ScanResult, scan_directory, search_reference};
