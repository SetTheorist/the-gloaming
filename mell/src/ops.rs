
use crate::bitgrid::BitGrid;
use crate::point::P;
use crate::rect::R;
use crate::rng::Rng;
use crate::fixed::fix;

pub fn blob(seed:P, size:usize, allowed:&BitGrid, rough:fix, rng:&mut Rng) -> Vec<P> {
  let mut out = Vec::default();
  let mut seen = BitGrid::new(allowed.size);
  let mut frontier = vec![seed];
  seen.set(seed, true);
  while out.len()<size && !frontier.is_empty() {
    let i =
      if rng.prob(rough) {
        rng.index(frontier.len())
      } else {
        (0..frontier.len()).min_by_key(|&i|frontier[i].dist2(seed)).unwrap()
      };
    let p = frontier.swap_remove(i);
    out.push(p);
    for d in P::D4 {
      let q = p+d;
      if allowed.get(q) && !seen.get(q) {
        seen.set(q,true);
        frontier.push(q);
      }
    }
  }
  out
}

//fill()
//random_fill()
//border()
//polygon()
//rect()
//disc()
//ellipse()
//cellular_automata
//maze
//smooth
//roughen
//expand
//shrink





