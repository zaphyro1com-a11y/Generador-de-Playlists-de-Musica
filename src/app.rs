//! Coordinador principal de la aplicación.

use std::time::Duration;

use crate::config::AppSettings;
use crate::error::AppError;
use crate::tui::events::{UserAction, poll_action};
use crate::tui::terminal::{init_terminal, restore_terminal};
use crate::tui::ui::render_welcome;

/// Estado raíz de la aplicación.
pub struct App {
    pub settings: AppSettings,
    pub should_quit: bool,
}

impl App {
    /// Crea una nueva instancia de la aplicación con la configuración validada.
    pub fn new(settings: AppSettings) -> Self {
        Self {
            settings,
            should_quit: false,
        }
    }

    /// Ejecuta el bucle principal de la TUI asegurando la restauración de la terminal.
    pub fn run(&mut self) -> Result<(), AppError> {
        let mut terminal = init_terminal()?;

        let loop_result = self.event_loop(&mut terminal);
        let restore_result = restore_terminal(&mut terminal);

        loop_result?;
        restore_result?;
        Ok(())
    }

    fn event_loop(
        &mut self,
        terminal: &mut crate::tui::terminal::AppTerminal,
    ) -> Result<(), AppError> {
        while !self.should_quit {
            terminal.draw(render_welcome)?;

            if poll_action(Duration::from_millis(100))? == UserAction::Quit {
                self.should_quit = true;
            }
        }
        Ok(())
    }
}
