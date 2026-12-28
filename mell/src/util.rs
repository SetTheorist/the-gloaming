
use std::collections::{HashSet};

////////////////////////////////////////////////////////////////////////////////

pub fn gcd(mut a:u128, mut b:u128) -> u128 { while b != 0 { (a,b) = (b,a%b); } a }

pub fn edit_distance(a:&str, b:&str) -> usize {
  let b:Vec<char> = b.chars().collect();
  let mut row:Vec<usize> = (0..=b.len()).collect();
  for (i,ca) in a.chars().enumerate() {
    let mut diag = row[0];
    row[0] = i+1;
    for (j,&cb) in b.iter().enumerate() {
      let up = row[j+1];
      row[j+1] = (diag + (ca!=cb) as usize).min(row[j]+1).min(up+1);
      diag = up;
    }
  }
  row[b.len()]
}

////////////////////////////////////////////////////////////////////////////////

// Kruskal's minimum spanning forest. `edges` are `(weight, a, b)`.
// Returns indices into `edges` of the chosen edges. Ties are broken by edge order.
pub fn kruskal(n:usize, edges:&[(f64,usize,usize)]) -> Vec<usize> {
  let mut order: Vec<usize> = (0..edges.len()).collect();
  order.sort_by(|&i, &j| edges[i].0.total_cmp(&edges[j].0).then(i.cmp(&j)));
  let mut uf = UnionFind::new(n);
  order.into_iter().filter(|&i| uf.union(edges[i].1, edges[i].2)).collect()
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Debug)]
pub struct UnionFind {
  parent: Vec<usize>,
  rank: Vec<u8>,
}

impl UnionFind {
  pub fn new(n: usize) -> Self {
    UnionFind { parent: (0..n).collect(), rank: vec![0; n] }
  }

  pub fn components(&mut self) -> Vec<usize> {
    self.parent.iter().copied().enumerate().filter_map(|(i,x)|(i==x).then_some(x)).collect()
  }

  pub fn find(&mut self, mut x: usize) -> usize {
    while self.parent[x] != x {
      self.parent[x] = self.parent[self.parent[x]];
      x = self.parent[x];
    }
    x
  }

  /// Returns true if `a` and `b` were in different sets.
  pub fn union(&mut self, a: usize, b: usize) -> bool {
    let (ra, rb) = (self.find(a), self.find(b));
    if ra == rb {
      return false;
    }
    match self.rank[ra].cmp(&self.rank[rb]) {
      std::cmp::Ordering::Less => self.parent[ra] = rb,
      std::cmp::Ordering::Greater => self.parent[rb] = ra,
      std::cmp::Ordering::Equal => {
        self.parent[rb] = ra;
        self.rank[ra] += 1;
      }
    }
    true
  }
}

////////////////////////////////////////////////////////////////////////////////

// Result of a multi-source breadth-first search.
#[derive(Clone, Debug)]
pub struct Bfs {
  // Steps from the nearest source, or UNREACHED
  pub dist: Grid<u32>,
  // Flat index of the predecessor cell, or UNREACHED for sources/unreached.
  parent: Grid<u32>,
}

impl Bfs {
  pub const UNREACHED: u32 = u32::MAX;

  pub fn dist_at(&self, p:P) -> Option<u32> {
    self.dist.get(p).copied().filter(|d|*d!=Bfs::UNREACHED)
  }
  // Path from the nearest source to target, inclusive of both ends.
  pub fn path_to(&self, target:P) -> Option<Vec<P>> {
    self.dist_at(target)?;
    let mut path = vec![target];
    let mut cur = target;
    loop {
      let par = self.parent[cur];
      if par == Bfs::UNREACHED { break; }
      cur = self.parent.pos_of(par as usize);
      path.push(cur);
    }
    path.reverse();
    Some(path)
  }

  // Breadth-first search from sources through cells set in walkable.
  // Sources are always reached even if not walkable themselves.
  pub fn from_bitgrid(walkable:&BitGrid, sources:&[P], diag:bool) -> Bfs {
    let (w, h) = (walkable.size.x, walkable.size.y);
    let mut dist = Grid::new(w, h, Bfs::UNREACHED);
    let mut parent = Grid::new(w, h, Bfs::UNREACHED);
    let mut queue = std::collections::VecDeque::new();
    for &s in sources {
      if dist.in_bounds(s) && dist[s] == Bfs::UNREACHED {
        dist[s] = 0;
        queue.push_back(s);
      }
    }
    let dirs: &[P] = if diag {&P::D8} else {&P::D4};
    while let Some(p) = queue.pop_front() {
      let z = dist[p];
      let pi = dist.idx(p).unwrap() as u32;
      for &d in dirs {
        let q = p + d;
        if walkable.get(q) && dist[q]==Bfs::UNREACHED {
          dist[q] = z + 1;
          parent[q] = pi;
          queue.push_back(q);
        }
      }
    }
    Bfs { dist, parent }
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Debug)]
pub struct Dijkstra {
  pub dist: Grid<f64>,
  parent: Grid<u32>,
}

impl Dijkstra {
  // Path from the nearest source to `target`, inclusive of both ends.
  pub fn path_to(&self, target:P) -> Option<Vec<P>> {
    if !self.dist.get(target)?.is_finite() { return None; }
    let mut path = vec![target];
    let mut cur = target;
    while self.parent[cur] != u32::MAX {
      cur = self.parent.pos_of(self.parent[cur] as usize);
      path.push(cur);
    }
    path.reverse();
    Some(path)
  }

  // Weighted shortest paths (Dijkstra) from `sources`. `cost[p]` is the cost of
  // entering `p`; non-finite or negative costs block the cell. Returns the summed
  // cost per cell (`f64::INFINITY` if unreachable) and a path extractor.
  pub fn build(cost:&Grid<f64>, sources:&[P], diag:bool) -> Dijkstra {
    use std::cmp::Ordering;
    use std::collections::BinaryHeap;
    #[derive(PartialEq)]
    struct Item(f64, u32);
    impl Eq for Item {}
    impl Ord for Item {
      fn cmp(&self, o:&Self) -> Ordering {
        o.0.total_cmp(&self.0).then(o.1.cmp(&self.1))
      }
    }
    impl PartialOrd for Item {
      fn partial_cmp(&self, o:&Self) -> Option<Ordering> {
        Some(self.cmp(o))
      }
    }
    let (w, h) = (cost.width(), cost.height());
    let mut dist = Grid::new(w, h, f64::INFINITY);
    let mut parent = Grid::new(w, h, u32::MAX);
    let mut heap = BinaryHeap::new();
    for &s in sources {
      if dist.in_bounds(s) {
        dist[s] = 0.0;
        heap.push(Item(0.0, dist.idx(s).unwrap() as u32));
      }
    }
    let dirs: &[P] = if diag {&P::D8} else {&P::D4};
    while let Some(Item(z, i)) = heap.pop() {
      let p = dist.pos_of(i as usize);
      if z > dist[p] { continue; }
      for &d in dirs {
        let q = p + d;
        let Some(&c) = cost.get(q) else { continue };
        if !c.is_finite() || c < 0.0 { continue; }
        let nd = z + c;
        if nd < dist[q] {
          dist[q] = nd;
          parent[q] = i;
          heap.push(Item(nd, dist.idx(q).unwrap() as u32));
        }
      }
    }
    Dijkstra { dist, parent }
  }
}

////////////////////////////////////////////////////////////////////////////////

use crate::bitgrid::BitGrid;
use crate::grid::Grid;
use crate::point::P;

// Connected components of a mask.
#[derive(Clone, Debug)]
pub struct Components {
  // 0 = not in any component, otherwise component index + 1.
  pub labels: Grid<u32>,
  // Cells of each component, in discovery order.
  // Components are ordered by the row-major position of their first cell, which makes the result deterministic.
  pub comps: Vec<Vec<P>>,
}

impl Components {
  //
  pub fn from_bitgrid(bg:&BitGrid, diag:bool) -> Self {
    let dirs: &[P] = if diag {&P::D8} else {&P::D4};
    let mut labels = Grid::new(bg.size.x, bg.size.y, 0u32);
    let mut comps = Vec::new();
    let mut queue = std::collections::VecDeque::new();
    for start in bg.iter_true() {
      if labels[start] != 0 { continue; }
      let label = comps.len() as u32 + 1;
      let mut cells = vec![start];
      labels[start] = label;
      queue.push_back(start);
      while let Some(p) = queue.pop_front() {
        for &d in dirs {
          let q = p + d;
          if bg.get(q) && labels[q] == 0 {
            labels[q] = label;
            cells.push(q);
            queue.push_back(q);
          }
        }
      }
      comps.push(cells);
    }
    Components { labels, comps }
  }

  // Index of the largest component (ties: lowest index).
  pub fn largest(&self) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, c) in self.comps.iter().enumerate() {
      if best.is_none_or(|b|c.len()>self.comps[b].len()) {
        best = Some(i);
      }
    }
    best
  }
  // Component containing `p`, if any.
  pub fn containing(&self, p:P) -> Option<usize> {
    match self.labels.get(p) {
      Some(&l) if l > 0 => Some(l as usize - 1),
      _ => None,
    }
  }
  pub fn mask_of(&self, i: usize) -> BitGrid {
    let mut m = BitGrid::new(P{x:self.labels.width() as i16,y:self.labels.height() as i16});
    for &p in &self.comps[i] {
      m.set(p, true);
    }
    m
  }
}

