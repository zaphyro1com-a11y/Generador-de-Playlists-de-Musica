//! Punto de entrada de la aplicación GeneradorDePlaylist.

use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;

use generador_de_playlist::app::App;
use generador_de_playlist::config::AppSettings;

/// Argumentos de línea de comandos opcionales.
#[derive(Debug, Parser)]
#[command(
    name = "generador_de_playlist",
    version,
    about = "Generador inteligente de playlists musicales mediante análisis DSP y TUI"
)]
struct Cli {
    /// Ruta opcional a un archivo de configuración TOML.
    #[arg(short, long, value_name = "ARCHIVO")]
    config: Option<PathBuf>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let settings = match cli.config {
        Some(path) => AppSettings::from_toml_file(&path)
            .with_context(|| format!("Error al cargar configuración desde {}", path.display()))?,
        None => {
            let defaults = AppSettings::default();
            defaults
                .validate()
                .context("Error en configuración por defecto")?;
            defaults
        }
    };

    let mut app = App::new(settings);
    app.run().context("Error durante la ejecución de la TUI")?;
    Ok(())
}
