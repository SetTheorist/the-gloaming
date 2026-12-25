#![allow(unused)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]

pub mod ai;
pub mod dice;
pub mod fixed;
pub mod fov;
pub mod game;
pub mod geom;
pub mod id;
pub mod main_gui;
pub mod main_terminal;
pub mod map;
pub mod num;
pub mod rng;
pub mod tincture;
pub mod ui;

pub use crate::num::*;
use crate::fov::*;
use crate::tincture::*;

/*
let mut sm = SlotMap::new();
let foo = sm.insert("foo");  // Key generated on insert.
let bar = sm.insert("bar");
assert_eq!(sm[foo], "foo");
assert_eq!(sm[bar], "bar");

sm.remove(bar);
let reuse = sm.insert("reuse");  // Space from bar reused.
assert_eq!(sm.contains_key(bar), false);  // After deletion a key stays invalid.

let mut sec = SecondaryMap::new();
sec.insert(foo, "noun");  // We provide the key for secondary maps.
sec.insert(reuse, "verb");

for (key, val) in sm { println!("{} is a {}", val, sec[key]); }
*/

/*
new_key_type! { struct PlayerKey; }
let sm: SlotMap<PlayerKey, Player> = SlotMap::with_key();
*/


pub struct App {
  w: usize,
  h: usize,
  dirty: Vec<bool>,
  screen: Vec<Glyph>,
}
impl App {
  fn new(w:usize, h:usize) -> App {
    let dirty = vec![true;w*h];
    let screen = vec![Glyph{ch:' ',fg:Rgb::WHITE};w*h];
    App { w, h, dirty, screen, }
  }
  fn put_str(&mut self, x:i32, y:i32, s:&str, fg:Rgb) {
    if y<0 || y>=self.h as i32 {return;}
    for (i,ch) in s.chars().enumerate() {
      let xi = x + i as i32;
      if xi<0 || xi>=self.w as i32 {continue;}
      let n = y*(self.w as i32) + x + (i as i32);
      self.dirty[n as usize] = true;
      self.screen[n as usize] = Glyph{ch,fg};
    }
  }
  fn put_char(&mut self, x:i32, y:i32, ch:char, fg:Rgb) {
    if y<0 || y>=self.h as i32 {return;}
    if x<0 || x>=self.w as i32 {return;}
    let n = y*(self.w as i32) + x;
    self.dirty[n as usize] = true;
    self.screen[n as usize] = Glyph{ch,fg};
  }
  fn init(&mut self) {
    let blue = Rgb::contrast_guard(Rgb::BLUE, Rgb::BLACK, 0.3);
    let red = Rgb::contrast_guard(Rgb::RED, Rgb::BLACK, 0.3);
    let green = Rgb::contrast_guard(Rgb::GREEN, Rgb::BLACK, 0.3);

    for y in 0..self.h { self.put_str(self.w as i32-10, y as i32, &format!("{:3}", y), green); }
    for x in (0..self.w).step_by(100) { self.put_str(x as i32, 28, &format!("{:01}", (x/100)%10), Rgb::new(1.0,1.0,0.3)); }
    for x in (0..self.w).step_by(10) { self.put_str(x as i32, 29, &format!("{:01}", (x/10)%10), Rgb::new(1.0,1.0,0.4)); }
    for x in 0..self.w { self.put_str(x as i32, 30, &format!("{:01}", x%10), Rgb::new(1.0,1.0,0.5)); }
    for (i,s) in [
      "Wall | `#` | `░ ▒ ▓ █`",
      "Door, closed / open | `+` / `-` |",
      "Stairs up / down | `<` / `>` | `⩗ ⩘`",
      "Altar | `_` | `⚎`",
      "Grave | `+` | `± † ♰ ♱`",
      "Herbs | `\"` | `∶ ∴ ∵ ∷`",
      "Trap | `^` | `🝔`",
      "Tree | `T` |",
      "Statue | `&` |",
      "Pool | `0` | `⊡ ⊝`",
      "Water | `=` | `≈ ≃`",
      "Magma | `=` | `≈ ≃ ≂`",
      "Forest (overland) | `&` |",
      "Hills (overland) | `~` |",
      "Mountains (overland) | `^` |",
      "⌷ ⎕ ⌸ ⌹ ⌺ ⌻ ⌼ ⍁ ⍂ ⍃ ⍄`)",
      //"Girdle | `[` | `⟦`",
      //"Gauntlets | `[` | `⟬`",
      //"Bracers | `[` | `⦅`",
      //"Helmet | `[` | `⦗`",
      "Necklace | `'` | `☊ ☋`",
      "Ring | `=` | `᳃`",
      //"Melee weapon | `\\` |",
      //"Missile | `/` |",
      //"Missile weapon, ammunition | `:` |",
      "Potion | `!` | Alchemical symbols such as `🜘 🜞 🜫 🝅 🝋`",
      //"Scroll | `~` | `∞`",
      //"Book | `\"` | `¤ ⌑`",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
      "########################################",
      "########################################",
      "########################################",
      "########################################",
      "########################################",
      "########################################",
      "########################################",
    ].into_iter().enumerate() {
      let v = [
          Painter::Pure,
          Painter::Grad,
          Painter::Seq,
          Painter::Bands,
          Painter::Pick,
          Painter::Border(fix::from(1.0)),
          Painter::Border(fix::from(2.5)),
        ][i%7].color([
          &vec![Rgb::new(0.5,1.0,1.0),Rgb::new(1.0,0.5,1.0),Rgb::new(1.0,1.0,0.5),Rgb::new(0.75,0.75,0.75)],
          &vec![Rgb::new(0.5,1.0,1.0),Rgb::new(1.0,0.5,1.0),Rgb::new(1.0,1.0,0.5),Rgb::new(1.0,1.0,0.5),Rgb::new(1.0,0.5,1.0),Rgb::new(0.5,1.0,1.0)],
        ][(i/7)%2], &s);
      for (j,vg) in v.into_iter().enumerate() {
        self.put_char((3+j)as i32,(5+i)as i32,vg.ch,vg.fg);
      }
      //self.put_str(3,5+i as i32,s,Rgb::new(0.5,1.0,1.0));
    }

    let platinum =  Rgb::from_hex("#D9D9D9").unwrap();
    let gold =      Rgb::from_hex("#FFD700").unwrap();
    let electrum =  Rgb::from_hex("#E7C697").unwrap();
    let silver =    Rgb::from_hex("#C0C0C0").unwrap();
    let copper =    Rgb::from_hex("#B87333").unwrap();
    self.put_str(130,1," 3",platinum);
    self.put_str(132,1,"21",gold);
    self.put_str(134,1,"39",electrum);
    self.put_str(136,1," 4",silver);
    self.put_str(138,1,"99",copper);

    self.put_str(130,2," 3",Rgb::WHITE); self.put_str(132,2,"p",platinum);
    self.put_str(133,2,"21",Rgb::WHITE); self.put_str(135,2,"g",gold);
    self.put_str(136,2,"39",Rgb::WHITE); self.put_str(138,2,"e",electrum);
    self.put_str(139,2," 4",Rgb::WHITE); self.put_str(141,2,"s",silver);
    self.put_str(142,2,"99",Rgb::WHITE); self.put_str(144,2,"c",copper);

    self.put_str(130,3,"3p",platinum);  self.put_str(132,3,"/",Rgb::WHITE);
    self.put_str(133,3,"21g",gold);     self.put_str(136,3,"/",Rgb::WHITE);
    self.put_str(137,3,"39e",electrum); self.put_str(140,3,"/",Rgb::WHITE);
    self.put_str(141,3,"4s",silver);    self.put_str(143,3,"/",Rgb::WHITE);
    self.put_str(144,3,"199c",copper);

    self.put_str(130,4,"3",platinum);  self.put_str(131,4,"/",Rgb::WHITE);
    self.put_str(132,4,"21",gold);     self.put_str(134,4,"/",Rgb::WHITE);
    self.put_str(135,4,"39",electrum); self.put_str(137,4,"/",Rgb::WHITE);
    self.put_str(138,4,"4",silver);    self.put_str(139,4,"/",Rgb::WHITE);
    self.put_str(140,4,"199",copper);

    self.put_str(130,5," 3",platinum); self.put_str(132,5,"p",platinum);
    self.put_str(133,5,"21",gold); self.put_str(135,5,"g",gold);
    self.put_str(136,5,"39",electrum); self.put_str(138,5,"e",electrum);
    self.put_str(139,5," 4",silver); self.put_str(141,5,"s",silver);
    self.put_str(142,5,"99",copper); self.put_str(144,5,"c",copper);
  }
}

pub fn main() -> std::io::Result<()> {
  flexi_logger::Logger::try_with_env().unwrap().start().unwrap();

  let x = int(17);
  println!("{x}  {x:#}");

  let x = fix::from(17)/600;
  println!("{x}  {x:#}");

  const X:usize = 51;
  let mut opaque = [false; 31*X];
  for i in 0..150 {
    opaque[(i*17+i*i*43)%(31*X)] = true;
  }

  let visible = fov(X as i32, 31, X as i32/2, 15, fix::from(20), &|x,y|{opaque[((X as i32)*y+x) as usize]});
  let sym_visible = fov_symmetric(X as i32, 31, X as i32/2, 15, fix::from(20), &|x,y|{opaque[((X as i32)*y+x) as usize]});
  for y in (0..31).rev() {
    for x in 0..X {
      if x==X/2 && y==15 {
        print!("{}", '@');
      } else {
        let i = (y*X + x) as usize;
        print!("{}",
          match (opaque[i],visible[i],sym_visible[i]) {
          (true ,true ,true ) => '#',
          (true ,false,true ) => '+',
          (false,true ,true ) => '.',
          (false,false,true ) => '_',
          (true ,true ,false) => '=',
          (true ,false,false) => '*',
          (false,true ,false) => ',',
          (false,false,false) => ' ',
          }
        );
      }
    }
    println!();
  }
  let mut app = App::new(160,55);
  app.init();
  main_terminal::main(app);
  //main_gui::main();

  let mut rng = crate::rng::Rng::new(crate::rng::Key::from_raw(13));
  let mut v = (0..100).map(|_|rng.normal()).collect::<Vec<_>>(); v.sort();
  println!("{}  {:?}", v.iter().sum::<fix>()/fix::from(v.len() as i32), v);
  let mut v = (0..100).map(|_|rng.normal_ms(fix::from(1),fix::from(2))).collect::<Vec<_>>(); v.sort();
  println!("{}  {:?}", v.iter().sum::<fix>()/fix::from(v.len() as i32), v);

  let mx = 100;//8;//100;
  println!("  0: {:?}", (0..40).map(|_|rng.angband_m(mx,0)).collect::<Vec<_>>());
  println!(" 10: {:?}", (0..40).map(|_|rng.angband_m(mx,5)).collect::<Vec<_>>());
  println!(" 50: {:?}", (0..40).map(|_|rng.angband_m(mx,50)).collect::<Vec<_>>());
  println!("100: {:?}", (0..40).map(|_|rng.angband_m(mx,100)).collect::<Vec<_>>());

  let d = "1+2x6+x6-1".parse::<crate::dice::Dice>().unwrap();
  println!("{}: {:?}", d, (0..40).map(|_|rng.roll(&d)).collect::<Vec<_>>());

  {
    use crate::geom::*;
    println!("{:?}", LineIter::new(Pti::from((1,1)),Pti::from((3,7))).collect::<Vec<_>>());
  }
  for d in [40,50,60,80,100,120,150,160,180,200,210,240,250,300].into_iter() {
    println!("{}  {}  {}", d, fix::ONE/d, (fix::ONE/d)*d);
  }
  Ok(())
}

