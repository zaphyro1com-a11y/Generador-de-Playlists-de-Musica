//! Captura de eventos de teclado con Crossterm.

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// Eventos de entrada normalizados para la máquina de estados de la aplicación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppInput {
    Char(char),
    Backspace,
    Enter,
    Esc,
    Up,
    Down,
    Left,
    Right,
    Tab,
    CtrlC,
    None,
}

/// Lee el siguiente evento de teclado dentro del intervalo `timeout`.
pub fn poll_input(timeout: Duration) -> io::Result<AppInput> {
    if !event::poll(timeout)? {
        return Ok(AppInput::None);
    }

    if let Event::Key(KeyEvent {
        code,
        modifiers,
        kind: KeyEventKind::Press,
        ..
    }) = event::read()?
    {
        if modifiers.contains(KeyModifiers::CONTROL) && matches!(code, KeyCode::Char('c' | 'C')) {
            return Ok(AppInput::CtrlC);
        }

        return Ok(match code {
            KeyCode::Char(c) => AppInput::Char(c),
            KeyCode::Backspace => AppInput::Backspace,
            KeyCode::Enter => AppInput::Enter,
            KeyCode::Esc => AppInput::Esc,
            KeyCode::Up => AppInput::Up,
            KeyCode::Down => AppInput::Down,
            KeyCode::Left => AppInput::Left,
            KeyCode::Right => AppInput::Right,
            KeyCode::Tab => AppInput::Tab,
            _ => AppInput::None,
        });
    }

    Ok(AppInput::None)
}
