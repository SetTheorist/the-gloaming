
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use std::io::{self, Write as _};
use std::time::{Duration, Instant};

use crate::App;
use crate::tincture::*;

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

fn ansi_out(buff: &mut String, g: &Glyph, x:i32, y:i32) {
  use std::fmt::Write;
  // pos
  let _ = write!(buff, "\x1b[{};{}H", y + 1, x + 1);
  // color
  let ((r, gr, b), (br, bg, bb)) = (g.fg.to_rgb8(), Rgb::BLACK.to_rgb8());
  let _ = write!(buff, "\x1b[38;2;{r};{gr};{b};48;2;{br};{bg};{bb}m");
  buff.push_str("\x1b[24;59m");
  // glyph
  buff.push(g.ch);
}

fn output(app:&mut App, width:usize) -> String {
  let mut buff = String::default();
  for y in 0..app.h {
    for x in 0..app.w.min(width) {
      if app.dirty[y*app.w + x] {
        ansi_out(&mut buff, &app.screen[y*app.w+x], x as i32, y as i32);
        app.dirty[y*app.w + x] = false;
      }
    }
  }
  buff
}


pub fn main(mut app:App) -> io::Result<()> {
  //let args: Vec<String> = std::env::args().skip(1).collect();
  println!("Supported: {:?}", terminal::supports_keyboard_enhancement()?);

  let _terminal = Terminal::enter()?;
  let mut out = io::stdout();
  let clock = Instant::now();

  let blue = Rgb::contrast_guard(Rgb::BLUE, Rgb::BLACK, 0.3);
  let red = Rgb::contrast_guard(Rgb::RED, Rgb::BLACK, 0.3);
  let green = Rgb::contrast_guard(Rgb::GREEN, Rgb::BLACK, 0.3);

  let mut frames = 0;
  let mut last_pressed = ' ';
  let mut last_event: Option<Event> = None;

  loop {
    frames += 1;
    let t = clock.elapsed().as_secs_f32();
    let width = terminal::size().ok().map(|(w, _)| w as usize).filter(|&w| w > 0).unwrap_or(usize::MAX);
    app.put_str(1,app.h as i32 -1,&format!("width:{} [{}]          ", width, last_pressed), blue);
    app.put_str(1,1,&format!("elapsed:{:.02}s  (fps={:.01})          ", t, frames as f32/t), Rgb::WHITE);
    app.put_str(1,2,&format!("event:{:?}                    ", last_event), red);
    let buff = output(&mut app, width);
    let _ = out.write_all(buff.as_bytes());
    let _ = out.flush()?;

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
        app.dirty.fill(true);
        continue;
      }
      _ => continue,
    };
    last_pressed = key;
    if key=='q' { return Ok(()); }
    //if !app.key(key) { return Ok(()); }
    //app.turn(clock.elapsed().as_secs_f32());
  }
}
