use std::{
    io,
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{Message, Panel};

pub const FRAME: Duration = Duration::from_nanos(1_000_000_000 / 12);

pub fn read_until(deadline: Option<Instant>) -> io::Result<Option<Message>> {
    if let Some(deadline) = deadline
        && !event::poll(deadline.saturating_duration_since(Instant::now()))?
    {
        return Ok(None);
    }
    if let Event::Key(key) = event::read()? {
        return Ok(message(key));
    }
    // A resize also returns here, triggering a redraw with the new bounds.
    Ok(None)
}

fn message(key: KeyEvent) -> Option<Message> {
    use KeyCode::*;
    use Message::*;
    if key.kind == KeyEventKind::Release {
        return None;
    }
    Some(match key.code {
        Up | Char('k') => Previous,
        Down | Char('j') => Next,
        Left => Focus(Panel::Destinations),
        Right => Focus(Panel::Scenes),
        Char('+') | Char('=') => Louder,
        Char('-') => Quieter,
        Char('m') if key.kind != KeyEventKind::Repeat => Audio,
        _ if key.kind == KeyEventKind::Repeat => return None,
        Tab | BackTab => Switch,
        Enter => Select,
        Esc => Back,
        Char('f') => Play,
        Char(' ') => Message::Pause,
        Char('h') => Header,
        Char('r') => Random,
        Char('w') => Wander,
        Char('s') => Save,
        Char('v') => Favorites,
        Char('d') => Daily,
        Char('e') => Weather,
        Char('l') => Lighting,
        Char('a') => Season,
        Char('t') => Theme,
        Char('[') => Faster,
        Char(']') => Slower,
        Char(',') => Message::Menu,
        Char('?') => Help,
        Char('q') => Quit,
        Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => Quit,
        _ => return None,
    })
}
