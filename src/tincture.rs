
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

pub trait Painter {
  fn color_at(&self, idx:usize, width:usize) -> Rgb;
  fn color(&self, s:&str) -> Vec<Glyph>;
}

