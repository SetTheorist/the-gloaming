
// recursive shadow-casting field-of-view

use crate::fixed::num;


const OCTANTS: [[i32; 4]; 8] = [
  [ 1,  0,  0,  1], [ 0,  1,  1,  0], [ 0, -1,  1,  0], [-1,  0,  0,  1],
  [-1,  0,  0, -1], [ 0, -1, -1,  0], [ 0,  1, -1,  0], [ 1,  0,  0, -1],
];

// Returns a `w * h` mask of the cells visible from `(ox, oy)` within `radius`.
// Opaque cells that are hit are included.
pub fn fov(w: i32, h: i32, ox: i32, oy: i32, radius: num, opaque: &dyn Fn(i32, i32) -> bool) -> Vec<bool> {
  let mut mask = vec![false; (w * h) as usize];
  if ox < 0 || oy < 0 || ox >= w || oy >= h { return mask; }
  mask[(oy * w + ox) as usize] = true;
  let mut cast = Cast::new(w, h, ox, oy, radius, opaque, &mut mask);
  for oct in &OCTANTS { cast.scan(1, (1, 1), (0, 1), oct); }
  mask
}

struct Cast<'a> {
  w: i32,
  h: i32,
  ox: i32,
  oy: i32,
  reach: i32,
  r2: num,
  opaque: &'a dyn Fn(i32, i32) -> bool,
  mask: &'a mut Vec<bool>,
}

impl<'a> Cast<'a> {
  fn new(w: i32, h: i32, ox: i32, oy: i32, radius: num, opaque: &'a dyn Fn(i32, i32) -> bool, mask: &'a mut Vec<bool>) -> Self {
    // rows past the map's extent are entirely out of bounds, so the reach can stop there
    let reach = radius.ceil().to_i32().min(w.max(h));
    let r = radius + num::ONE / 2;
    Cast { w, h, ox, oy, reach, r2: r * r, opaque, mask }
  }

  // Scans rows `row..=reach` of one octant between the `start` and `end` slopes.
  // Slopes are exact fractions `(num, den)` with `den > 0`.
  fn scan(&mut self, row: i32, mut start: (i32, i32), end: (i32, i32), m: &[i32; 4]) {
    if start.0 * end.1 < end.0 * start.1 { return; }
    let mut next_start = start;
    for j in row..=self.reach {
      let dy = -j;
      let mut blocked = false;
      for dx in -j..=0 {
        // slopes through the cell's corners: (dx - 0.5) / (dy + 0.5) and (dx + 0.5) / (dy - 0.5)
        let l_slope = (1 - 2 * dx, 2 * j - 1);
        let r_slope = (-1 - 2 * dx, 2 * j + 1);
        if start.0 * r_slope.1 < r_slope.0 * start.1 { continue; }
        if end.0 * l_slope.1 > l_slope.0 * end.1 { break; }

        let x = self.ox + dx * m[0] + dy * m[1];
        let y = self.oy + dx * m[2] + dy * m[3];
        let inside = 0 <= x && x < self.w && 0 <= y && y < self.h;
        if inside && self.r2 >= dx * dx + dy * dy {
          self.mask[(y * self.w + x) as usize] = true;
        }
        let wall = !inside || (self.opaque)(x, y);
        if blocked {
          if wall {
            next_start = r_slope;
          } else {
            blocked = false;
            start = next_start;
          }
        } else if wall && j < self.reach {
          blocked = true;
          self.scan(j + 1, start, l_slope, m);
          next_start = r_slope;
        }
      }
      if blocked { break; }
    }
  }

  // Scans rows `depth..=reach` of one quadrant between the `start` and `end` slopes.
  // Slopes are exact fractions `(num, den)` of col/depth with `den > 0`.
  fn scan_symmetric(&mut self, depth: i32, mut start: (i32, i32), end: (i32, i32), m: &[i32; 4]) {
    for depth in depth..=self.reach {
      // round(depth * start) with ties up, round(depth * end) with ties down
      let min_col = (2 * depth * start.0 + start.1).div_euclid(2 * start.1);
      let max_col = -(end.1 - 2 * depth * end.0).div_euclid(2 * end.1);
      let mut prev: Option<bool> = None; // was the previous cell in this row a wall?
      for col in min_col..=max_col {
        let x = self.ox + col * m[0] + depth * m[1];
        let y = self.oy + col * m[2] + depth * m[3];
        let inside = 0 <= x && x < self.w && 0 <= y && y < self.h;
        let wall = !inside || (self.opaque)(x, y);
        // floors are lit only if their centre is inside the sector; walls if any part is
        let centred = col * start.1 >= depth * start.0 && col * end.1 <= depth * end.0;
        if inside && (wall || centred) && self.r2 >= col * col + depth * depth {
          self.mask[(y * self.w + x) as usize] = true;
        }
        // slope through the left corner of this cell's inscribed diamond
        let edge = (2 * col - 1, 2 * depth);
        match prev {
          Some(true) if !wall => start = edge,
          Some(false) if wall && depth < self.reach => self.scan_symmetric(depth + 1, start, edge, m),
          _ => {}
        }
        prev = Some(wall);
      }
      if prev != Some(false) { return; }
    }
  }
}

const QUADRANTS: [[i32; 4]; 4] = [
  [ 1,  0,  0, -1], [ 1,  0,  0,  1], [ 0,  1,  1,  0], [ 0, -1,  1,  0],
];

// Symmetric shadow-casting: like `fov`, but for any two non-opaque cells, a is
// visible from b exactly when b is visible from a (the line between their
// centres is unobstructed). Opaque cells are lit if any part of them is seen.
pub fn fov_symmetric(w: i32, h: i32, ox: i32, oy: i32, radius: num, opaque: &dyn Fn(i32, i32) -> bool) -> Vec<bool> {
  let mut mask = vec![false; (w * h) as usize];
  if ox < 0 || oy < 0 || ox >= w || oy >= h { return mask; }
  mask[(oy * w + ox) as usize] = true;
  let mut cast = Cast::new(w, h, ox, oy, radius, opaque, &mut mask);
  for quad in &QUADRANTS { cast.scan_symmetric(1, (-1, 1), (1, 1), quad); }
  mask
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn symmetric_fov_is_symmetric() {
    let (w, h) = (24, 18);
    let mut seed: u32 = 12345;
    let mut rand = || { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); seed >> 16 };
    for radius in [num::from(3), num::from(7.5), num::from(40), num::MAX] {
      for _ in 0..20 {
        let walls: Vec<bool> = (0..w * h).map(|_| rand() % 4 == 0).collect();
        let opaque = |x: i32, y: i32| walls[(y * w + x) as usize];
        let masks: Vec<Vec<bool>> = (0..w * h).map(|i| fov_symmetric(w, h, i % w, i / w, radius, &opaque)).collect();
        for a in 0..(w * h) as usize {
          for b in 0..(w * h) as usize {
            if !walls[a] && !walls[b] {
              assert_eq!(masks[a][b], masks[b][a], "cells {a} and {b}, radius {radius}");
            }
          }
        }
      }
    }
  }

  #[test]
  fn symmetric_fov_open_room_and_wall() {
    // empty map: everything within the radius is lit
    let mask = fov_symmetric(9, 9, 4, 4, num::from(20), &|_, _| false);
    assert!(mask.iter().all(|&v| v));
    // a full-height wall column hides everything behind it, but is lit itself
    let mask = fov_symmetric(9, 9, 1, 4, num::from(20), &|x, _| x == 4);
    for y in 0..9 {
      for x in 0..9 {
        assert_eq!(mask[(y * 9 + x) as usize], x <= 4, "cell {x},{y}");
      }
    }
  }
}


