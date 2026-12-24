
use crate::num::*;

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Glyph {
  pub ch: char,
  pub fg: Rgb,
}


#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Rgb {
  pub r:f32,
  pub g:f32,
  pub b:f32,
}

impl Rgb {
  pub const BLACK: Rgb = Rgb::new(0.0,0.0,0.0);
  pub const RED:   Rgb = Rgb::new(1.0,0.0,0.0);
  pub const GREEN: Rgb = Rgb::new(0.0,1.0,0.0);
  pub const BLUE:  Rgb = Rgb::new(0.0,0.0,1.0);
  pub const WHITE: Rgb = Rgb::new(1.0,1.0,1.0);

  #[inline]
  pub const fn new(r: f32, g: f32, b: f32) -> Rgb {
    Rgb { r, g, b }
  }
  #[inline]
  pub const fn rgb8(r: u8, g: u8, b: u8) -> Rgb {
    Rgb::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
  }
  #[inline]
  pub fn to_rgb8(self) -> (u8, u8, u8) {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    (q(self.r), q(self.g), q(self.b))
  }
  // "#xxyyzz" hex digits
  pub fn from_hex(s:&str) -> Option<Rgb> {
    if s.chars().next().unwrap()!='#' {
      None
    } else {
      u32::from_str_radix(&s[1..], 16).map(|x|{
        let r = ((x>>16)&0xFF) as f32/255.0;
        let g = ((x>> 8)&0xFF) as f32/255.0;
        let b = ((x    )&0xFF) as f32/255.0;
        Rgb{r,g,b}
      }).ok()
    }
  }
  #[inline]
  pub fn scale(self, k: f32) -> Rgb {
    Rgb::new(self.r * k, self.g * k, self.b * k)
  }
  // Per-channel multiply
  #[inline]
  pub fn mul(self, o: Rgb) -> Rgb {
    Rgb::new(self.r * o.r, self.g * o.g, self.b * o.b)
  }
  #[inline]
  pub fn add(self, o: Rgb) -> Rgb {
    Rgb::new(self.r + o.r, self.g + o.g, self.b + o.b)
  }
  #[inline]
  pub fn lerp(self, o: Rgb, t: f32) -> Rgb {
    Rgb::new(self.r+(o.r-self.r)*t, self.g+(o.g-self.g)*t, self.b+(o.b-self.b)*t)
  }
  #[inline]
  pub fn max_channel(self) -> f32 {
    self.r.max(self.g).max(self.b)
  }
  #[inline]
  pub fn luma(self) -> f32 {
    0.2126 * self.r + 0.7152 * self.g + 0.0722 * self.b
  }
  // `s` = 1 keeps the colour, `s` = 0 gives its grey.
  #[inline]
  pub fn desaturate(self, s: f32) -> Rgb {
    let y = self.luma();
    Rgb::new(y, y, y).lerp(self, s)
  }

  // gives new fg with ensured contrast
  pub fn contrast_guard(fg:Rgb, bg:Rgb, min_contrast:f32) -> Rgb {
    let (lfg,lbg) = (fg.luma(), bg.luma());
    if (lfg-lbg).abs() >= min_contrast { return fg; }
    let mut target = if lbg<0.5 {Rgb::WHITE} else {Rgb::BLACK};
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..12 {
      let mid = (lo + hi)/2.0;
      if (fg.lerp(target,mid).luma()-lbg).abs() >= min_contrast {
        hi = mid;
      } else {
        lo = mid;
      }
    }
    fg.lerp(target, hi)
  }

  #[inline]
  pub fn smoothstep(x:f32, lo:f32, hi:f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
  }
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Default)]
pub enum Painter {
  #[default]
  Pure,
  Bands, Grad, Seq, Border(fix), Pick,
}

impl Painter {
  #[inline]
  fn hash(x:usize) -> usize {
    let mut x = x as u32;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85ebca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2ae35);
    x ^= x >> 16;
    x as usize
  }
  pub fn color(&self, colors:&[Rgb], s:&str) -> Vec<Glyph> {
    let w = s.chars().count();
    s.chars().enumerate().map(|(i,ch)|Glyph{ch,fg:self.color_at(colors,i,w)}).collect()
  }
  fn color_at(&self, colors:&[Rgb], idx:usize, width:usize) -> Rgb {
    match self {
      Painter::Pure => {
        colors[0]
      }
      Painter::Bands => {
        let nc = colors.len();
        colors[(idx*nc/width.max(1)).min(nc-1)]
      }
      Painter::Grad => {
        let nc = colors.len();
        let u = idx as f32/(width as f32-1.0).max(1.0) * (nc-1) as f32;
        let k = if nc>1 {(u as usize).min(nc-2)} else {0};
        colors[k].lerp(colors[(k+1).min(nc-1)], u-(k as f32))
      }
      Painter::Seq => {
        let nc = colors.len();
        colors[idx%nc]
      }
      Painter::Border(bw) => {
        let nc = colors.len();
        if (fix::from(idx.min(width-idx-1) as i32)<*bw) {colors[1]} else {colors[0]}
      }
      Painter::Pick => {
        let nc = colors.len();
        colors[Painter::hash(idx^Painter::hash(width))%nc]
      }
    }
  }
}

/*
PALETTE = {
    "black": "#000000", "dark": "#4a4a52", "grey": "#8c8c94", "silver": "#c4c4cc", "white": "#ffffff",
    "crimson": "#a83228", "red": "#e0453a", "rust": "#c0621e", "orange": "#f08a2c",
    "brown": "#a8733c", "gold": "#f2c84b", "yellow": "#f5ee6e",
    "moss": "#2f8f3f", "green": "#5cc45c", "navy": "#2f4fb0", "blue": "#4f7fe8",
    "teal": "#3fb8a8", "cyan": "#6fd8ee", "violet": "#a070f0", "pink": "#f080c0",
    "infra": "#ff6030", "esp": "#50e6d7", "mystic": "#c882ff", "veil": "#e1ebff",
}

LETTERS = {
    "k": "black", "K": "dark",
    "w": "grey", "W": "white",
    "r": "crimson", "R": "red",
    "o": "rust", "O": "orange",
    "y": "brown", "Y": "gold",
    "g": "moss", "G": "green",
    "b": "navy", "B": "blue",
    "c": "teal", "C": "cyan",
    "m": "violet", "M": "pink",
}

STYLES = {
    # message
    "good": "green", "bad": "red", "warn": "gold", "note": "grey",
    "danger": "white/red bold",
    # numbers
    "dmg": "red bold", "heal": "green bold",
    # elements
    "fire": "seq(R-O-Y-O, speed=2)",
    "cold": "grad(W-C) glint",
    "shock": "speckle(B-C-W, rate=2)",
    "acid": "grad(green, yellow)",
    "poison": "green breathe(amp=0.3, period=2)",
    # items
    "blessed": "cyan", "cursed": "red dim", "magic": "mystic",
    "artifact": "grad(Y-W-Y, speed=4) bold",
    # the rest
    "chaos": "speckle(m-M-R-c, rate=2)",
    "rainbow": "grad(R-O-Y-G-C-B-m)",
    "key": "gold bold",
    # 13.6.10: added in data, with no code
    "dragonfire": "grad(W-Y-R, speed=6) bold",
    "ember": "r-r-R-Y-W",
    "horned": "border(w-Y)",
    "boss": "gold bold breathe(amp=0.2, period=4)",
}
*/

