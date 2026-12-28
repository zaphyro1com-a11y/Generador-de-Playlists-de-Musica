//! Gestión segura del ciclo de vida de la terminal (raw mode y pantalla alternativa).

use std::io::{self, Stdout};

use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

pub type AppTerminal = Terminal<CrosstermBackend<Stdout>>;

/// Inicializa la terminal en modo raw y pantalla alternativa, instalando un hook de pánico.
pub fn init_terminal() -> io::Result<AppTerminal> {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let _ = restore_terminal_state();
        original_hook(panic_info);
    }));

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    Terminal::new(backend)
}

/// Restaura la terminal a su estado normal.
pub fn restore_terminal(terminal: &mut AppTerminal) -> io::Result<()> {
    restore_terminal_state()?;
    terminal.show_cursor()
}

fn restore_terminal_state() -> io::Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)
}
