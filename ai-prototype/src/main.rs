#![allow(dead_code)]
#![allow(unused)]

pub mod game;
pub mod map;
pub mod monster;
pub mod player;
pub mod rng;

////////////////////////////////////////////////////////////////////////////////

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use std::io::{self, Write as _};
use std::time::{Duration, Instant};

// Time between frames while anything moves.
const FRAME: Duration = Duration::from_millis(50);

// Puts the terminal back however we leave.
struct Terminal;
impl Terminal {
  fn enter() -> io::Result<Terminal> {
    terminal::enable_raw_mode()?;
    execute!(io::stdout(), terminal::EnterAlternateScreen, cursor::Hide)?;
    execute!(io::stdout(), event::PushKeyboardEnhancementFlags(event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES))?;
    Ok(Terminal)
  }
}
impl Drop for Terminal {
  fn drop(&mut self) {
    let _ = execute!(io::stdout(), event::PopKeyboardEnhancementFlags);
    let _ = execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
  }
}



pub fn main() -> io::Result<()> {
  //let args: Vec<String> = std::env::args().skip(1).collect();
  println!("Supported: {:?}", terminal::supports_keyboard_enhancement()?);

  let _terminal = Terminal::enter()?;
  let mut out = io::stdout();
  let clock = Instant::now();

  let mut frames = 0;
  let mut last_pressed = ' ';
  let mut last_event: Option<Event> = None;

  loop {
    frames += 1;
    let t = clock.elapsed().as_secs_f32();
    let width = terminal::size().ok().map(|(w, _)| w as usize).filter(|&w| w > 0).unwrap_or(usize::MAX);
    if !event::poll(FRAME)? { continue; }
    let ev = event::read()?;
    last_event = Some(ev.clone());
    let key = match ev {
      Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => 'q',
        KeyCode::Char(c) => c.to_ascii_lowercase(),
        KeyCode::Up => 'w',
        KeyCode::Down => 's',
        KeyCode::Left => 'a',
        KeyCode::Right => 'd',
        KeyCode::Esc => 'q',
        _ => continue,
      },
      Event::Resize(..) => {
        execute!(out, terminal::Clear(terminal::ClearType::All))?;
        continue;
      }
      _ => continue,
    };
    last_pressed = key;
    if key=='q' { return Ok(()); }
  }
}
