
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
    Ok(Terminal)
  }
}
impl Drop for Terminal {
  fn drop(&mut self) {
    let _ = execute!(io::stdout(), cursor::Show, terminal::LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
  }
}


pub fn main() -> io::Result<()> {
  let _terminal = Terminal::enter()?;
  let mut out = io::stdout();
  let clock = Instant::now();

  loop {
    let t = clock.elapsed().as_secs_f32();
    let width = terminal::size().ok().map(|(w, _)| w as usize).filter(|&w| w > 0).unwrap_or(usize::MAX);
    out.write_all(format!("width:{}", width).as_bytes());
    out.flush()?;

    //let mut screen = app.screen(app.motion, t);
    //screen.iter_mut().for_each(|row| row.truncate(width));
    //out.write_all(ansi(&screen, shown.as_deref(), true).as_bytes())?;
    //out.flush()?;
    //shown = Some(screen);

    // While anything moves, wake up every frame; otherwise wait for a key.
    //if app.motion != Motion::Off && !event::poll(FRAME)? {
    //  continue;
    //}
    if !event::poll(FRAME)? { continue; }
    let key = match event::read()? {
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
        //shown = None;
        continue;
      }
      _ => continue,
    };
    if key=='q' { return Ok(()); }
    //if !app.key(key) { return Ok(()); }
    //app.turn(clock.elapsed().as_secs_f32());
  }
}
