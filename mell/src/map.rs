use std::collections::HashMap;
use std::collections::{BTreeMap};

use crate::bitgrid::BitGrid;
use crate::point::P;
use crate::rect::R;
use crate::rng::Rng;

use crate::registry::*;

////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
pub struct StructureEdit<'w> {
    structures: &'w mut Vec<Structure>, // the whole list: a link is written at both ends
    id: StructId,
    size:P, // the map's size, to test a door's cell
}

impl StructureEdit<'_> {
  pub fn id(&self) -> StructId { self.id }
  pub fn get(&self) -> &Structure { &self.structures[self.id.0 as usize] } // as it stands, with the edits so far
  fn get_mut(&mut self) -> &mut Structure { &mut self.structures[self.id.0 as usize] }

  pub fn set_kind(&mut self, k: KindId) { self.get_mut().kind = k; } // `retype(kind:)`
  pub fn add_tag(&mut self, t: Tag) -> bool { // false if it had the tag
    let s = self.get_mut();
    if s.tags.contains(&t) { return false }
    s.tags.push(t);
    true
  }
  pub fn add_door(&mut self, d: Door) -> bool { // false if off the map, or a door is at that cell
    let p = d.pos;
    if p.x<0||p.y<0||p.x>=self.size.x||p.y>=self.size.y { return false }
    let s = self.get_mut();
    if s.doors.iter().any(|x|x.pos==p) { return false }
    s.doors.push(d);
    true
  }
  pub fn link(&mut self, other: StructId) -> bool { // both ends; false if itself, or linked already
    if other == self.id || self.get().links.contains(&other) { return false }
    let id = self.id;
    self.structures[other.0 as usize].links.push(id);
    self.get_mut().links.push(other);
    true
  }
  pub fn set_parent(&mut self, p: Option<StructId>) -> bool { // false if itself or one of its descendants
    let mut up = p;
    while let Some(u) = up {
      if u == self.id { return false }
      up = self.structures[u.0 as usize].parent;
    }
    self.get_mut().parent = p;
    true
  }
  pub fn set_prop(&mut self, key: Tag, v: PropValue) -> Option<PropValue> { // the old value, if any
    self.get_mut().props.insert(key, v)
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Debug)]
pub struct Zone {
  pub name:       ZoneName,
  pub bbox:       R,
  pub pts:        BitGrid,
  pub neighbors:  Vec<ZoneId>,
}

#[derive(Clone,Debug)]
pub struct Structure {
  pub kind:   KindId, // room, corridor, keep, tower, pool, chamber, pocket
  pub tags:   Vec<Tag>,
  pub rect:   R,
  pub cells:  BitGrid,
  pub doors:  Vec<Door>,
  pub links:  Vec<StructId>, // the structures next to it
  pub parent: Option<StructId>, // a room in a building in a castle
  pub props:  Props,
}

#[derive(Clone,Copy,Debug)]
pub struct Door { pub pos:P, pub dir:P } // dir points out of structure

#[derive(Clone,Debug)]
pub struct Marker {
  pub kind:   MarkerKind,
  pub pos:    P,
  pub tags:   Vec<Tag>,  // "leader", the gate's side
  pub props:  Props, // table, group, cost
  pub within: Option<StructId>, // the structure it stands in
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Debug)]
pub struct Map {
  pub size:P,
  terrain: Vec<TerrainId>, // cells; dense, row-major
  fixture: Vec<Option<FixtureId>>, // cells; dense, row-major
  // one per flag
  flags: Vec<BitGrid>, // [FlagId]; LOCKED is FlagId(0)
  // one per field, made (zeroed) on first write
  fields: Vec<Option<Box<[f32]>>>, // [FieldId]
  // saved by name
  masks: Vec<Option<BitGrid>>, // [MaskId]

  // listed in order of construction
  zones: Vec<Zone>, // [MaskId]
  structures: Vec<Structure>, // [MaskId]
  markers: Vec<Marker>, // [MaskId]

  // numbers the steps leave
  board: BTreeMap<BoardKey, f32>,
}
impl Map {
  // A new map: every cell the terrain of the slot `base`, and one empty grid for each flag.
  pub fn new(size:P, reg:&Registry) -> Self {
    let n = size.x as usize * size.y as usize;
    Map {
      size:size,
      terrain: vec![reg.base_terrain();n],
      fixture: vec![None;n],
      flags: vec![BitGrid::new(size); reg.flags.len()],
      fields: vec![],
      masks: vec![],
      zones: vec![],
      structures: vec![],
      markers: vec![],
      board: BTreeMap::default(),
    }
  }
  #[inline]
  fn idx(&self, p:P) -> usize {
    (p.y as usize * self.size.x as usize) + p.x as usize
  }
}

// reading
impl Map {
  pub fn terrain(&self, p:P) -> TerrainId {
    self.terrain[self.idx(p)]
  }
  pub fn fixture(&self, p:P) -> Option<FixtureId> {
    self.fixture[self.idx(p)]
  }
  pub fn flag(&self, f:FlagId) -> &BitGrid {
    &self.flags[f.0 as usize]
  }
  pub fn terrain_trait_cells(&self, t:TerrainTrait, reg:&Registry) -> BitGrid{ // `passable`, `wall`
    let with = reg.terrains_with(t);
    BitGrid::from_fn_idx(self.size, |i|{with.has(self.terrain[i].0)})
  }
  pub fn fixture_trait_cells(&self, t:FixtureTrait, reg:&Registry) -> BitGrid { // `fixture(door)`
    let with = reg.fixtures_with(t);
    BitGrid::from_fn_idx(self.size, |i|{self.fixture[i].is_some_and(|f|with.has(f.0))})
  }
  pub fn field(&self, f:FieldId) -> Option<&[f32]> {
    self.fields.get(f.0 as usize).and_then(|x|x.as_deref())
  }
  pub fn structures_of(&self, k:KindId) -> impl Iterator<Item = (StructId, &Structure)> {
    self.structures.iter().enumerate().filter_map(move|(i,x)|(x.kind==k).then_some((StructId(i as u32),x)))
  }
  pub fn markers_of(&self, k:MarkerKind) -> impl Iterator<Item = &Marker> {
    self.markers.iter().filter(move|x|(x.kind==k))
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Copy,Default,Debug)]
pub struct Refused { pub off_map: u32, pub outside: u32, pub locked: u32 }
impl Refused {
  pub fn count(&mut self, w:Write) {
    match w {
      Write::OffMap => { self.off_map+=1; }
      Write::Outside => { self.outside+=1; }
      Write::Locked => { self.locked+=1; }
      _ => {}
    }
  }
}

#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Write {
  Done,
  OffMap,       // not a cell of the map
  Outside,      // not in the area, or not in `only:`
  Locked,       // locked, and the step has no `force:`
}
impl Write { pub fn done(self) -> bool {self==Write::Done} }
  
#[derive(Debug)]
pub struct FieldWriter<'w> { data:&'w mut [f32], bounds:&'w BitGrid, w:u16 }
impl FieldWriter<'_> {
  // reading:
  // anywhere
  pub fn get(&self, p:P) -> f32 {self.data[p.y as usize*self.w as usize + p.x as usize]}
  pub fn values(&self) -> &[f32] { self.data }
  pub fn bounds(&self) -> &BitGrid { self.bounds }
  pub fn range(&self) -> Option<(f32,f32)> {
    let mut minv = f32::INFINITY;
    let mut maxv = -f32::INFINITY;
    let mut flag = false;
    for p in self.bounds.iter_true() {
      let v = self.get(p);
      minv = minv.min(v);
      maxv = maxv.max(v);
      flag = true;
    }
    flag.then_some((minv,maxv))
  }

  // writing:
  // false outside the bounds
  pub fn set(&mut self, p:P, v:f32) -> bool {
    if self.bounds.get(p) {
      self.data[p.y as usize*self.w as usize + p.x as usize] = v;
      true
    } else {
      false
    }
  }
  pub fn fill(&mut self, cells:&BitGrid, v:f32) -> u32 {
    cells.iter_true().filter(|&p|self.set(p,v)).count() as u32
  }
  pub fn set_each(&mut self, mut f:impl FnMut(P,f32)->f32) -> u32 {
    self.bounds.iter_true().inspect(|&p|{let v = self.get(p); self.set(p,f(p,v));}).count() as u32
  }
  // copy from grid of map size, but respecting bounds
  pub fn store(&mut self, from:&[f32]) -> u32 {
    let mut n = 0;
    for p in self.bounds.iter_true() {
      let i = p.y as usize*self.w as usize + p.x as usize;
      self.data[i] = from[i];
      n += 1;
    }
    n
  }
  pub fn normalize_01(&mut self) -> u32 {
    if let Some((minv,maxv)) = self.range() {
      let d = maxv-minv;
      if d > 0.0 { self.set_each(|_,v|(v-minv)/d) } else { self.set_each(|_,_|0.5) }
    } else {
      self.set_each(|_,_|0.5)
    }
  }
  pub fn normalize_m1p1(&mut self) -> u32 {
    if let Some((minv,maxv)) = self.range() {
      let d = (maxv-minv)*0.5;
      if d > 0.0 { self.set_each(|_,v|(v-minv)/d - 1.0) } else { self.set_each(|_,_|0.0) }
    } else {
      self.set_each(|_,_|0.0)
    }
  }
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
pub struct MapWriter<'a> {
  map:     &'a mut Map,
  bounds:  &'a BitGrid,  // the area and `only:`, worked out once when the step starts
  force:   bool,         // `force:`, the step's own or that of a `group` round it
  written: BitGrid,      // cells whose terrain or fixture this run of the verb set
  refused: Refused,      // counts, for the trace
}
impl<'a> MapWriter<'a> {
  pub fn new(map:&'a mut Map, bounds:&'a BitGrid, force:bool) -> Self {
    let written = BitGrid::new(map.size);
    MapWriter { map, bounds, force, written, refused:Refused::default() }
  }
}
impl MapWriter<'_> {
  // Asking first. For a verb that must fit a thing whole before it writes any of it.
  pub fn can_write(&self, p: P) -> Write {
    if p.x<0||p.y<0||p.x>=self.map.size.x||p.y>=self.map.size.y {
      Write::OffMap
    } else if !self.bounds.get(p) {
      Write::Outside
    } else if !self.force && self.map.flags[FlagId::LOCKED.index()].get(p) {
      Write::Locked
    } else {
      Write::Done
    }
  }
  pub fn can_write_all(&self, cells: &BitGrid) -> bool {
    cells.iter_true().all(|p|self.can_write(p)==Write::Done)
  }
  // bounds, less locked cells unless `force:`
  pub fn writable(&self) -> BitGrid {
    let mut b = self.bounds.clone();
    if !self.force { b.and_not_with(&self.map.flags[FlagId::LOCKED.index()]); }
    b
  }

  pub fn set_terrain(&mut self, p:P, t: TerrainId) -> Write {
    let cw = self.can_write(p);
    if cw.done() {
      let idx = self.map.idx(p);
      self.map.terrain[idx] = t;
      self.written.set(p, true);
    } else {
      self.refused.count(cw);
    }
    cw
  }
  pub fn set_fixture(&mut self, p:P, f: Option<FixtureId>) -> Write {
    let cw = self.can_write(p);
    match cw {
      Write::OffMap => { self.refused.off_map+=1; }
      Write::Outside => { self.refused.outside+=1; }
      Write::Locked => { self.refused.locked+=1; }
      Write::Done => {
        let idx = self.map.idx(p);
        self.map.fixture[idx] = f;
        self.written.set(p, true);
      }
    }
    cw
  }
  // Returns how many were set
  pub fn fill_terrain(&mut self, cells: &BitGrid, t: TerrainId) -> u32 {
    let mut n = 0;
    for p in cells.iter_true() {
      if self.set_terrain(p,t)==Write::Done { n += 1; }
    }
    n
  }
  // Returns how many were set
  pub fn fill_fixture(&mut self, cells: &BitGrid, f: Option<FixtureId>) -> u32 {
    let mut n = 0;
    for p in cells.iter_true() {
      if self.set_fixture(p,f)==Write::Done { n += 1; }
    }
    n
  }

  // Painting.  A Paint is a slot's binding, `pal.terrain[slot]`, or a tile turned into one, `pal.terrain.paint(&tile)`.
  pub fn paint_terrain(&mut self, p:P, paint:&Paint<TerrainId>, rng:&mut Rng) -> Write { // one draw if the paint is a choice
    self.set_terrain(p, paint.pick(rng))
  }
  pub fn paint_fixture(&mut self, p:P, paint:&Paint<FixtureId>, rng:&mut Rng) -> Write {
    self.set_fixture(p, Some(paint.pick(rng)))
  }
  // Makes no rng if paint is a single thing, otherwise an rng choice is drawn for each cell of `cells`, by row and then by column, whether or not the cell can be written.
  // Returns how many were set.
  pub fn fill_terrain_with(&mut self, cells:&BitGrid, paint:&Paint<TerrainId>, rng:&mut Rng) -> u32 {
    match paint.single() {
      Some(t) => self.fill_terrain(cells, t),
      None => cells.iter_true().filter(|&p|self.paint_terrain(p, paint, rng).done()).count() as u32,
    }
  }
  // Makes no rng if paint is a single thing, otherwise an rng choice is drawn for each cell of `cells`, by row and then by column, whether or not the cell can be written.
  // Returns how many were set.
  pub fn fill_fixture_with(&mut self, cells:&BitGrid, paint:&Paint<FixtureId>, rng:&mut Rng) -> u32 {
    match paint.single() {
      Some(f) => self.fill_fixture(cells, Some(f)),
      None => cells.iter_true().filter(|&p|self.paint_fixture(p, paint, rng).done()).count() as u32,
    }
  }

  // Flags. Held to the bounds, ignores locks
  pub fn set_flag(&mut self, p:P, f: FlagId, on: bool) -> Write {
    let cw = self.can_write(p);
    let cw = if cw==Write::Locked {Write::Done} else {cw};
    match cw {
      Write::OffMap => { self.refused.off_map+=1; }
      Write::Outside => { self.refused.outside+=1; }
      Write::Locked => unreachable!(),
      Write::Done => { self.map.flags[f.0 as usize].set(p,on); }
    }
    cw
  }
  pub fn set_flags(&mut self, cells: &BitGrid, f: FlagId, on: bool) -> u32 {
    let mut cells = cells.clone();
    cells.and_with(self.bounds);
    if on {
      self.map.flags[f.0 as usize].or_with(&cells);
      cells.iter_true().count() as u32
    } else {
      self.map.flags[f.0 as usize].and_not_with(&cells);
      cells.iter_true().count() as u32
    }
  }

  // a prefab locking itself
  pub fn lock(&mut self, cells: &BitGrid) -> u32 {
    let mut cells = cells.clone();
    cells.and_with(self.bounds);
    self.map.flags[FlagId::LOCKED.index()].or_with(&cells);
    cells.iter_true().count() as u32
  }

  // Fields. Constrained to bounds. Creates the field, zeroed, if new
  pub fn field_mut(&mut self, f: FieldId) -> FieldWriter<'_> {
    self.map.fields.resize(self.map.fields.len().max(f.0 as usize+1), None);
    if self.map.fields[f.0 as usize].is_none() {
      self.map.fields[f.0 as usize] = Some(vec![0.0; (self.map.size.x as usize)*(self.map.size.y as usize)].into());
    }
    FieldWriter { data:self.map.fields[f.0 as usize].as_mut().unwrap(), bounds:&self.bounds, w:self.map.size.x as u16 }
  }

  // Cells clipped to the bounds, *rect set to bounding box
  // Returns false if nothing is left
  fn clip(&self, cells: &mut BitGrid, rect: &mut R) -> bool {
    let before = cells.clone();
    cells.and_with(self.bounds);
    let mut it = cells.iter_true();
    let Some(first) = it.next() else { return false };
    if *cells != before {
      let (mut bl, mut tr) = (first, first);
      for p in it { bl = bl.pmin(p); tr = tr.pmax(p); }
      *rect = R{bl,tr};
    }
    true
  }
  pub fn add_structure(&mut self, mut s: Structure) -> Option<StructId> {   // None if nothing is left of it
    if !self.clip(&mut s.cells, &mut s.rect) { return None }
    self.map.structures.push(s);
    Some(StructId(self.map.structures.len() as u32 - 1))
  }
  pub fn add_zone(&mut self, mut z: Zone) -> Option<ZoneId> {
    if !self.clip(&mut z.pts, &mut z.bbox) { return None }
    self.map.zones.push(z);
    Some(ZoneId(self.map.zones.len() as u32 - 1))
  }
  pub fn add_marker(&mut self, m: Marker) -> Option<MarkerId> {     // None if its cell is out of bounds
    if !self.bounds.get(m.pos) { return None }
    self.map.markers.push(m);
    Some(MarkerId(self.map.markers.len() as u32 - 1))
  }
  pub fn structure_mut(&mut self, id: StructId) -> StructureEdit<'_> {  // doors, links, tags, props, parent
    assert!((id.0 as usize) < self.map.structures.len(), "structure_mut: no structure {:?}", id);
    StructureEdit { structures:&mut self.map.structures, id, size:self.map.size }
  }

  pub fn save_mask(&mut self, m: MaskId, cells: &BitGrid) { // `interior:`, `main_path`
    self.map.masks.resize(self.map.masks.len().max(m.0 as usize+1), None);
    self.map.masks[m.0 as usize] = Some(cells.clone());
  }
  pub fn set_board(&mut self, k: BoardKey, v: f32) {
    self.map.board.insert(k, v);
  }

  // Reading.
  pub fn map(&self) -> &Map { self.map } // anywhere, has this step's writes
  pub fn written(&self) -> &BitGrid { &self.written }
}

////////////////////////////////////////////////////////////////////////////////

