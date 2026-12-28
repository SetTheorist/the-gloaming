
use crate::rng::Rng;

// Classic 2D gradient noise with a seeded permutation table.
#[derive(Clone, Debug)]
pub struct Noise { perm: [u8; 512], }

const GRAD: [(f64, f64); 8] = [
  (1.0, 0.0),
  (-1.0, 0.0),
  (0.0, 1.0),
  (0.0, -1.0),
  (std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2),
  (-std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2),
  (std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2),
  (-std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2),
];

#[inline]
fn fade(t: f64) -> f64 {
  t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

impl Noise {
  pub fn new(rng:&mut Rng) -> Self {
    let mut p: Vec<u8> = (0..=255).collect();
    rng.shuffle(&mut p);
    let mut perm = [0u8; 512];
    for i in 0..512 { perm[i] = p[i & 255]; }
    Noise { perm }
  }

  fn grad(&self, xi: i64, yi: i64, dx: f64, dy: f64) -> f64 {
    let h = self.perm[(self.perm[(xi & 255) as usize] as usize + (yi & 255) as usize) & 511] & 7;
    let (gx, gy) = GRAD[h as usize];
    gx * dx + gy * dy
  }

  // Noise in roughly [-1, 1].
  pub fn get(&self, x: f64, y: f64) -> f64 {
    let (x0, y0) = (x.floor(), y.floor());
    let (dx, dy) = (x - x0, y - y0);
    let (xi, yi) = (x0 as i64, y0 as i64);
    let (u, v) = (fade(dx), fade(dy));
    let a = self.grad(xi, yi, dx, dy);
    let b = self.grad(xi + 1, yi, dx - 1.0, dy);
    let c = self.grad(xi, yi + 1, dx, dy - 1.0);
    let d = self.grad(xi + 1, yi + 1, dx - 1.0, dy - 1.0);
    let top = a + u * (b - a);
    let bottom = c + u * (d - c);
    (top + v * (bottom - top)) * std::f64::consts::SQRT_2
  }

  // Fractal sum of `octaves` layers, mapped to [0, 1].
  // `ridged` folds each layer (`1 - |n|`) for mountain-ridge / river-channel patterns.
  pub fn fbm(&self, x: f64, y: f64, octaves: u32, lacunarity: f64, gain: f64, ridged: bool) -> f64 {
    let (mut sum, mut amp, mut freq, mut norm) = (0.0, 1.0, 1.0, 0.0);
    for o in 0..octaves.max(1) {
      // Offset each octave so layers do not line up at the origin.
      let off = o as f64 * 17.31;
      let n = self.get(x * freq + off, y * freq - off);
      sum += amp * if ridged { 1.0 - n.abs() * 2.0 } else { n };
      norm += amp;
      amp *= gain;
      freq *= lacunarity;
    }
    (sum / norm * 0.5 + 0.5).clamp(0.0, 1.0)
  }
}

