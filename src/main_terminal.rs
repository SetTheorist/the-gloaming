
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::{cursor, execute, terminal};
use std::io::{self, Write as _};
use std::time::{Duration, Instant};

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
  let ((r, gr, b), (br, bg, bb)) = (g.fg.to_rgb8(), g.bg.to_rgb8());
  let _ = write!(buff, "\x1b[38;2;{r};{gr};{b};48;2;{br};{bg};{bb}m");
  buff.push_str("\x1b[24;59m");
  // glyph
  buff.push(g.ch);
}

const X:usize = 160;
const Y:usize = 55;

fn put_str(x:i32, y:i32, s:&str, fg:Rgb, bg:Rgb, dirty:&mut[bool], screen:&mut[Glyph]) {
  if y<0 || y>=Y as i32 {return;}
  for (i,ch) in s.chars().enumerate() {
    let xi = x + i as i32;
    if xi<0 || xi>=X as i32 {continue;}
    let n = y*(X as i32) + x + (i as i32);
    dirty[n as usize] = true;
    screen[n as usize] = Glyph{ch,fg,bg};
  }
}

fn put_char(x:i32, y:i32, ch:char, fg:Rgb, bg:Rgb, dirty:&mut[bool], screen:&mut[Glyph]) {
  if y<0 || y>=Y as i32 {return;}
  if x<0 || x>=X as i32 {return;}
  let n = y*(X as i32) + x;
  dirty[n as usize] = true;
  screen[n as usize] = Glyph{ch,fg,bg};
}

fn output(dirty:&mut[bool], screen:&mut[Glyph], width:usize) -> String {
  let mut buff = String::default();
  for y in 0..Y {
    for x in 0..X.min(width) {
      if dirty[y*X + x] {
        ansi_out(&mut buff, &screen[y*X+x], x as i32, y as i32);
        dirty[y*X + x] = false;
      }
    }
  }
  buff
}


pub fn main() -> io::Result<()> {
  println!("Supported: {:?}", terminal::supports_keyboard_enhancement()?);

  let _terminal = Terminal::enter()?;
  let mut out = io::stdout();
  let clock = Instant::now();

  let mut dirty = vec![true;X*Y];
  let mut screen = vec![Glyph{ch:' ',fg:Rgb::WHITE,bg:Rgb::BLACK};X*Y];
  let mut frames = 0;
  let mut last_pressed = ' ';
  let mut last_event : Option<Event> = None;

  let blue = Rgb::contrast_guard(Rgb::BLUE, Rgb::BLACK, 0.3);
  let red = Rgb::contrast_guard(Rgb::RED, Rgb::BLACK, 0.3);
  let green = Rgb::contrast_guard(Rgb::GREEN, Rgb::BLACK, 0.3);

  for y in 0..Y { put_str(X as i32-10, y as i32, &format!("{:3}", y), green, Rgb::BLACK,&mut dirty,&mut screen); }
  for x in (0..X).step_by(100) { put_str(x as i32, 28, &format!("{:01}", (x/100)%10), Rgb::new(1.0,1.0,0.3), Rgb::BLACK,&mut dirty,&mut screen); }
  for x in (0..X).step_by(10) { put_str(x as i32, 29, &format!("{:01}", (x/10)%10), Rgb::new(1.0,1.0,0.4), Rgb::BLACK,&mut dirty,&mut screen); }
  for x in 0..X { put_str(x as i32, 30, &format!("{:01}", x%10), Rgb::new(1.0,1.0,0.5), Rgb::BLACK,&mut dirty,&mut screen); }

  for (i,s) in [
    "| Wall | `#` | `░ ▒ ▓ █` |",
    "| Door, closed / open | `+` / `-` | |",
    "| Stairs up / down | `<` / `>` | `⩗ ⩘` |",
    "| Altar | `_` | `⚎` |",
    "| Grave | `+` | `± † ♰ ♱` |",
    "| Herbs | `\"` | `∶ ∴ ∵ ∷` |",
    "| Trap | `^` | `🝔` |",
    "| Tree | `T` | |",
    "| Statue | `&` | |",
    "| Pool | `0` | `⊡ ⊝` |",
    "| Water | `=` | `≈ ≃` |",
    "| Magma | `=` | `≈ ≃ ≂` |",
    "| Forest (overland) | `&` | |",
    "| Hills (overland) | `~` | |",
    "| Mountains (overland) | `^` | |",
    "(`⌷ ⎕ ⌸ ⌹ ⌺ ⌻ ⌼ ⍁ ⍂ ⍃ ⍄`)",
    "| Girdle | `[` | `⟦` |",
    "| Gauntlets | `[` | `⟬` |",
    "| Bracers | `[` | `⦅` |",
    "| Helmet | `[` | `⦗` |",
    "| Necklace | `'` | `☊ ☋` |",
    "| Ring | `=` | `᳃` |",
    "| Melee weapon | `\\` | |",
    "| Missile | `/` | |",
    "| Missile weapon, ammunition | `:` | |",
    "| Potion | `!` | Alchemical symbols such as `🜘 🜞 🜫 🝅 🝋` |",
    "| Scroll | `~` | `∞` |",
    "| Book | `\"` | `¤ ⌑` |",
  ].into_iter().enumerate() {
    put_str(3,5+i as i32,s,Rgb::new(0.5,1.0,1.0),Rgb::BLACK,&mut dirty, &mut screen);
  }

  loop {
    frames += 1;
    let t = clock.elapsed().as_secs_f32();
    let width = terminal::size().ok().map(|(w, _)| w as usize).filter(|&w| w > 0).unwrap_or(usize::MAX);

    put_str(1,Y as i32 -1,&format!("width:{} [{}]          ", width, last_pressed),blue,Rgb::BLACK,&mut dirty,&mut screen);
    put_str(1,1,&format!("elapsed:{:.02}s  (fps={:.01})          ", t, frames as f32/t),Rgb::WHITE,Rgb::BLACK,&mut dirty,&mut screen);
    put_str(1,2,&format!("event:{:?}                    ", last_event),red,Rgb::BLACK,&mut dirty,&mut screen);
    let buff = output(&mut dirty, &mut screen, width);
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
        dirty.fill(true);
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
