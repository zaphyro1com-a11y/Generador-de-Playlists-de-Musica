//! Captura de eventos de teclado con Crossterm.

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

/// Acciones de alto nivel emitidas por la capa de eventos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserAction {
    Quit,
    None,
}

/// Lee el siguiente evento dentro del intervalo indicado.
pub fn poll_action(timeout: Duration) -> io::Result<UserAction> {
    if !event::poll(timeout)? {
        return Ok(UserAction::None);
    }

    if let Event::Key(KeyEvent {
        code,
        kind: KeyEventKind::Press,
        ..
    }) = event::read()?
    {
        return match code {
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => Ok(UserAction::Quit),
            _ => Ok(UserAction::None),
        };
    }

    Ok(UserAction::None)
}
