#![allow(dead_code)]
#![allow(unused)]

pub mod bitgrid;
pub mod game;
pub mod geom;
pub mod map;
pub mod monster;
pub mod player;
pub mod rng;

use crate::geom::*;
use crate::map::*;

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

fn ansi_out(buff: &mut String, ch:char, (r,g,b):(u8,u8,u8), (br,bg,bb):(u8,u8,u8), p:Pt) {
  use std::fmt::Write;
  // pos
  let _ = write!(buff, "\x1b[{};{}H", p.y + 1, p.x + 1);
  // color
  let _ = write!(buff, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg};{bb}m");
  buff.push_str("\x1b[24;59m");
  // glyph
  buff.push(ch);
}
fn display(map:&Map) -> String {
  let mut buff = String::default();
  for y in 0..map.h {
    for x in 0..map.w {
      let c = *map.get(Pt::new(x,y));
      let ch = c.glyph;
      let rgb = (255,255,255);
      let sc = c.player_scent;
      let s = (sc*255.0).round().clamp(0.0,255.0) as u8;
      let brgb = if sc>0.0 {(s,s,64)} else {(0,0,0)};
      let ch = if ch!=' ' {ch} else {
        let mut ch = '.';
        let mut ss = sc;
        if x>0 { let s= map.get(Pt::new(x-1,y)).player_scent; if s>ss {ss=s;ch='←';} }
        if x<map.w-1 { let s= map.get(Pt::new(x+1,y)).player_scent; if s>ss {ss=s;ch='→';} }
        if y>0 { let s= map.get(Pt::new(x,y-1)).player_scent; if s>ss {ss=s;ch='↑';} }
        if y<map.h-1 { let s= map.get(Pt::new(x,y+1)).player_scent; if s>ss {ss=s;ch='↓';} }
        ch
      };
      ansi_out(&mut buff, ch, rgb, brgb, Pt::new(x,y));
    }
  }
  buff
}

fn update(map:&mut Map) {
  map.update_scent();
}


pub fn main() -> io::Result<()> {
  //let args: Vec<String> = std::env::args().skip(1).collect();
  println!("Supported: {:?}", terminal::supports_keyboard_enhancement()?);

  {
    let _terminal = Terminal::enter()?;
    let mut out = io::stdout();
    let clock = Instant::now();

    let mut frames = 0;
    let mut last_pressed = ' ';
    let mut last_event: Option<Event> = None;

    let mut map = Map::new(40,20);
    let mut pp = Pt::new(10,10);

    map.get_mut(Pt::new(5,5)).carries_scent = false;
    map.get_mut(Pt::new(5,15)).carries_scent = false;
    map.get_mut(Pt::new(15,5)).carries_scent = false;
    map.get_mut(Pt::new(15,15)).carries_scent = false;
    for x in 4..16 {
      map.get_mut(Pt::new(x,6)).glyph = '#';
      map.get_mut(Pt::new(x,6)).passable = false;
    }

    loop {
      frames += 1;
      let t = clock.elapsed().as_secs_f32();
      let width = terminal::size().ok().map(|(w, _)| w as usize).filter(|&w| w > 0).unwrap_or(usize::MAX);
      if !event::poll(FRAME)? { continue; }
      let ev = event::read()?;
      last_event = Some(ev.clone());
      let key = match ev {
        Event::Key(k) if k.kind != KeyEventKind::Release => match k.code {
          KeyCode::Char(c) => c.to_ascii_lowercase(),
          KeyCode::Up => 'w', KeyCode::Down => 's', KeyCode::Left => 'a', KeyCode::Right => 'd',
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

      map.get_mut(pp).glyph = ' ';
      map.get_mut(pp).player = false;
      if key=='w' { pp = pp + Pt::new(0,-1); }
      if key=='a' { pp = pp + Pt::new(-1,0); }
      if key=='s' { pp = pp + Pt::new(0,1); }
      if key=='d' { pp = pp + Pt::new(1,0); }
      map.get_mut(pp).glyph = '@';
      map.get_mut(pp).player = true;
      map.get_mut(pp).player_scent = 1.0;

      update(&mut map);
      let buff = display(&map);
      let _ = out.write_all(buff.as_bytes());
      let _ = out.flush();

      if key=='q' { break; }
    }
  }

  let mut b = crate::bitgrid::BitGrid::new(10,10);
  println!("{:?}", b);
  b.set(Pt::new(3,3),true);
  b.set(Pt::new(5,5),true);
  b.set(Pt::new(7,2),true);
  println!("{:?}", b);
  b.invert();
  println!("{:?}", b);
  b.fill();
  println!("{:?}", b);

  Ok(())
}
