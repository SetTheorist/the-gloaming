#![allow(dead_code)]
#![allow(unused)]
#![feature(int_roundings)]

pub mod bitgrid;
pub mod point;
pub mod rect;
pub mod rng;

////////////////////////////////////////////////////////////////////////////////

#[repr(u8)]
#[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
pub enum Trait {
  Artificial, BlocksMove, Deep, Diggable, Door, Floor, Furniture, Hazard, Holy, LightSource,
  Liquid, Locked, Natural, Opaque, Passable, Permanent, Secret, Solid, Stairs, Vegetation,
  Wall,
}
impl Trait {
  pub const COUNT: usize = 21;
  pub const ALL: [Trait; Trait::COUNT] = [
    Trait::Artificial, Trait::BlocksMove, Trait::Deep, Trait::Diggable, Trait::Door,
    Trait::Floor, Trait::Furniture, Trait::Hazard, Trait::Holy, Trait::LightSource,
    Trait::Liquid, Trait::Locked, Trait::Natural, Trait::Opaque, Trait::Passable,
    Trait::Permanent, Trait::Secret, Trait::Solid, Trait::Stairs, Trait::Vegetation,
    Trait::Wall,
  ];
  pub const NAMES: [&'static str; Trait::COUNT] = [
    "artificial", "blocks_move", "deep", "diggable", "door",
    "floor", "furniture", "hazard", "holy", "light_source",
    "liquid", "locked", "natural", "opaque", "passable",
    "permanent", "secret", "solid", "stairs", "vegetation",
    "wall",
  ];
  pub fn name(self) -> &'static str { Trait::NAMES[self as u8 as usize] }
  pub fn from_name(s: &str) -> Option<Trait> { Trait::NAMES.iter().position(|&x|x==s).map(|i|Trait::ALL[i as usize]) }
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct TraitSet(u32);
impl TraitSet {
  pub const EMPTY: TraitSet = TraitSet(0);
  pub fn of(traits: &[Trait]) -> TraitSet { let mut x=0; for &t in traits.iter() {x|=(1<<t as u32);} TraitSet(x) }
  pub const fn has(self, t: Trait) -> bool { self.0 & (1 << t as u32) != 0 }
  pub const fn with(self, t: Trait) -> TraitSet { TraitSet(self.0 | (1 << t as u32)) }
  pub const fn has_all(self, other: TraitSet) -> bool { (self.0&other.0)==other.0 }
  pub const fn has_any(self, other: TraitSet) -> bool { (self.0&other.0)!=0 }
  pub fn iter(self) -> impl Iterator<Item = Trait> { (0..Trait::COUNT).filter(move|&x|self.0&(1<<x as u32)!=0).map(|x|Trait::ALL[x as usize]) }
}

////////////////////////////////////////////////////////////////////////////////

use std::collections::HashMap;

#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct SlotId(u16); // wall, floor, stairs_up; a `tile` parameter is one too
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct PaletteId(u16);
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct PrefabId(u16);

#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub enum DefRef { Terrain(TerrainId), Fixture(FixtureId), Palette(PaletteId), Prefab(PrefabId) }

#[derive(Clone,Debug,Default)]
pub struct IdSet { words: Box<[u64]> }
impl IdSet {
  pub fn new(n:u16) -> Self {
    let words = vec![0;(n as usize).div_ceil(64)].into_boxed_slice();
    IdSet { words }
  }
  pub fn has(&self, i:u16) -> bool {
    (self.words[i as usize/64] & (1<<(i%64)))!=0
  }
  pub fn clear(&mut self) {
    self.words.fill(0);
  }
  pub fn set(&mut self, i:u16, f:bool) {
    if f {
      self.words[i as usize/64] |= 1<<(i%64);
    } else {
      self.words[i as usize/64] &= !(1<<(i%64));
    }
  }
}

#[derive(Clone,Debug,Default)]
pub struct NameList { names: Vec<Box<str>>, index: HashMap<Box<str>, u32> }
impl NameList {
  pub fn new() -> Self { Self::default() }
  pub fn get(&self, idx:u32) -> Option<&str> { self.names.get(idx as usize).map(|v|&**v) }
  pub fn add_str(&mut self, s:&str) -> u32 {
    if let Some(&idx) = self.index.get(s) {
      idx
    } else {
      let idx = self.names.len() as u32;
      self.names.push(s.into());
      self.index.insert(s.into(), idx);
      idx
    }
  }
}

#[derive(Clone,Debug,Default)]
pub struct Names {
  pub slots:        NameList,   // SlotId
  pub flags:        NameList,   // FlagId; `locked` is entry 0
  pub fields:       NameList,
  pub masks:        NameList,
  pub kinds:        NameList,
  pub marker_kinds: NameList,
  pub zones:        NameList,
  pub board_keys:   NameList,
  pub tags:         NameList,   // every tag and every text of a `props` in the pack
}

#[derive(Clone,Copy,Eq,PartialEq,Debug)]
pub struct Glyph { pub ch: char, pub color: [u8; 3] }   // for previews only (L4.1)

#[derive(Clone,Debug)]
pub struct TerrainDef {
  pub name:   Box<str>,     // "t_granite"
  pub glyph:  Glyph,
  pub traits: TraitSet,
  pub props:  Props,        // material, hardness: kept for the game, not read here
}

#[derive(Clone,Debug)]
pub struct FixtureDef {
  pub name:   Box<str>,     // "fx_door_secret"
  pub glyph:  Glyph,
  pub traits: TraitSet,
  pub props:  Props,
}

#[derive(Clone,Debug)]
pub struct PrefabDef {
  pub name:   Box<str>,
  pub doc:    Option<Box<str>>,
  pub w: u16,
  pub h: u16,
  pub cells:  Box<[u8]>,             // row-major; 0 is a space, else 1 + index into `legend`
  pub legend: Vec<LegendCell>,
  pub structure: (KindId, Vec<Tag>), // (kind: prefab) when not given
  pub lock:   bool,
  pub turn:   bool,
  pub mirror: bool,
  pub weight: u32,
  pub depth:  Option<(i32, i32)>,    // least and greatest; None is any
  pub tags:   Vec<Tag>,
  pub rewrite: Vec<Rewrite>,
}
#[derive(Clone,Debug)]
pub struct LegendCell {
  pub ch:        char,               // kept for messages and for `rewrite`
  pub terrain:   Option<Tile>,       // slots stay slots until the copy is stamped
  pub fixture:   Option<Tile>,
  pub marker:    Option<(MarkerKind, Vec<Tag>)>,
  pub connector: bool,
}
#[derive(Clone,Debug)]
pub enum Rewrite {                     // L12.2; each names legend entries by index
  Exactly { from: u8, n: u32, to: u8, rest: u8 },
  Shuffle(Box<[u8]>),
  Swap    { from: u8, to: Box<[(u32, u8)]> },
}

#[derive(Debug)]
pub struct StructureEdit<'w> {
    structures: &'w mut Vec<Structure>,   // the whole list: a link is written at both ends
    id: StructId,
    size:P,// the map's size, to test a door's cell
}

impl StructureEdit<'_> {
/*
  pub fn id(&self) -> StructId;
  pub fn get(&self) -> &Structure;                         // as it stands, with the edits so far

  pub fn set_kind(&mut self, k: KindId);                   // `retype(kind:)`
  pub fn add_tag(&mut self, t: Tag) -> bool;               // false if it had the tag
  pub fn add_door(&mut self, d: Door) -> bool;             // false if off the map, or a door is at that cell
  pub fn link(&mut self, other: StructId) -> bool;         // both ends; false if itself, or linked already
  pub fn set_parent(&mut self, p: Option<StructId>) -> bool;  // false if itself or one of its descendants
  pub fn set_prop(&mut self, key: Tag, v: PropValue) -> Option<PropValue>;  // the old value, if any
  pub fn link(&mut self, other: StructId) -> bool {
      if other == self.id || self.structures[self.id.index()].links.contains(&other) { return false }
      self.structures[self.id.index()].links.push(other);
      self.structures[other.index()].links.push(self.id);
      true
  }
  */
}

////////////////////////////////////////////////////////////////////////////////

#[derive(Clone,Debug)]
pub enum Tile {
  Fixture(FixtureId),
  Slot(SlotId),
  Terrain(TerrainId),
  Weighted(Box<[(u32, Tile)]>),      // [(3, t_rubble), (1, floor)], drawn for each cell
}

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum Layer { Terrain, Fixture }

#[derive(Clone,Debug)]
pub struct PaletteDef {
  pub name:  Box<str>,               // "pal_base"; a generator's own palette has none
  pub binds: Vec<(SlotId, Tile)>,
}

// The palette in force. It is the step's, in `Scope`, and not the registry's.
#[derive(Clone,Debug,Default)]
pub struct Palette { binds: Vec<Option<Tile>> }   // by SlotId

#[derive(Clone,Copy,Eq,PartialEq,Debug,Hash)]
pub enum Painted { Terrain(TerrainId), Fixture(FixtureId) }

impl Palette {
  pub fn new() -> Palette { Palette { binds:Vec::default() } }
  pub fn over(base: &PaletteDef, n_slots: usize) -> Palette { todo!() }
  pub fn lay(&mut self, p: &PaletteDef) { todo!() }              // a generator's `palette` field
  pub fn rebind(&mut self, s: SlotId, t: Tile) { todo!() }       // `rebind`, in a copy for the block (L6.3)
  pub fn resolve(&self, t: &Tile, rng: &mut crate::rng::Rng) -> Painted { todo!() }
}


#[derive(Clone,Debug)]
pub struct Registry {
  // Definitions, each list in the order of loading. The id is the index.
  terrains: Vec<TerrainDef>,         // by TerrainId
  fixtures: Vec<FixtureDef>,         // by FixtureId; index 0 is a dummy that no id names
  palettes: Vec<PaletteDef>,
  prefabs:  Vec<PrefabDef>,
  base_palette: PaletteId,           // pal_base, which lies under every generator (L4.2)
  // From an entry's id as text to its index. For lookup only, never walked.
  by_name: HashMap<Box<str>, DefRef>,
  // The closed lists of bare words (L4.3), and the interned tags.
  names: Names,
  // Derived when loading ends.
  terrains_with:  [IdSet; Trait::COUNT],   // one bit a terrain
  fixtures_with:  [IdSet; Trait::COUNT],   // one bit a fixture
  prefabs_tagged: BTreeMap<Tag, Vec<PrefabId>>,
}

impl Registry {
  ////////////////////////////////////////
  // Loading the registry
  pub fn new() -> Self {
    Registry {
      terrains: Vec::default(),
      fixtures: Vec::default(),
      palettes: Vec::default(),
      prefabs:  Vec::default(),
      base_palette: PaletteId(0),
      by_name: HashMap::default(),
      names: Names::default(),
      terrains_with: [
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(),
      ],
      fixtures_with: [
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(), IdSet::default(),
        IdSet::default(),
      ],
      prefabs_tagged: BTreeMap::default(),
    }
  }
  pub fn loading_done(&mut self) {
    let n = self.terrains.len();
    for t in 0..Trait::COUNT {
      self.terrains_with[t] = IdSet::new(n as u16);
      for i in 0..n {
        if self.terrains[i].traits.has(Trait::ALL[t]) {
          self.terrains_with[t].set(i as u16, true);
        }
      }
    }
    let n = self.fixtures.len();
    for t in 0..Trait::COUNT {
      self.fixtures_with[t] = IdSet::new(n as u16);
      for i in 0..n {
        if self.fixtures[i].traits.has(Trait::ALL[t]) {
          self.fixtures_with[t].set(i as u16, true);
        }
      }
    }
    //prefabs_tagged: BTreeMap<Tag, Vec<PrefabId>>,
  }

  ////////////////////////////////////////
  // Using the registry
  pub fn terrain(&self, id: TerrainId) -> &TerrainDef { &self.terrains[id.0 as usize] }
  pub fn fixture(&self, id: FixtureId) -> &FixtureDef { &self.fixtures[id.0 as usize] }
  pub fn palette(&self, id: PaletteId) -> &PaletteDef { &self.palettes[id.0 as usize] }
  pub fn prefab(&self, id: PrefabId) -> &PrefabDef { &self.prefabs[id.0 as usize] }
  pub fn base_palette(&self) -> &PaletteDef { &self.palette(self.base_palette) }

  pub fn terrain_has(&self, id: TerrainId, tr: Trait) -> bool {self.terrains[id.0 as usize].traits.has(tr)}
  pub fn fixture_has(&self, id: FixtureId, tr: Trait) -> bool {self.fixtures[id.0 as usize].traits.has(tr)}
  pub fn terrains_with(&self, tr: Trait) -> &IdSet {&self.terrains_with[tr as u8 as usize]}
  pub fn fixtures_with(&self, tr: Trait) -> &IdSet {&self.fixtures_with[tr as u8 as usize]}

  pub fn prefabs_tagged(&self, tag: Tag) -> &[PrefabId] {&self.prefabs_tagged.get(&tag).unwrap()}

  pub fn lookup(&self, name: &str) -> Option<DefRef> {self.by_name.get(name).copied()} // for the tools and the game's request
  pub fn names(&self) -> &Names {&self.names} // an id back to its word, for messages
}

////////////////////////////////////////////////////////////////////////////////

// indexes into registry - fixed after load
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct FixtureId(u16);  // fx_altar, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct TerrainId(u16);  // t_granite, ...

#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct StructId(u32); // index into Map::structures, in order of making
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct ZoneId(u32);
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct MarkerId(u32);

// bare-word names - index into closed list - fixed after load
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct BoardKey(u16);   // room_count, main_path_len, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct FieldId(u16);    // elevation, moisture, off_path, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct FlagId(u16);     // locked, room, corridor, doorway, shaft, ...
impl FlagId { const LOCKED:usize = 0; }
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct KindId(u16);     // structure and zone kinds: room, keep, pocket, log, region, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct MarkerKind(u16); // stairs_up, monster, gate, waypoint, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct MaskId(u16);     // shrine, enclosure_interior, main_path, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct ZoneName(u16);   // halls, market, ...

#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct Tag(u32);   // interned free text: "vault", "leader", ...

////////////////////////////////////////////////////////////////////////////////
use std::collections::{BTreeMap};
use crate::bitgrid::BitGrid;
use crate::point::P;
use crate::rect::R;

pub type Props = BTreeMap<Tag, PropValue>;

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PropValue { Num(f32), Text(Tag), Bool(bool) }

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
  pub props:  Props, // table, group, cost (L11.8)
  pub within: Option<StructId>, // the structure it stands in
}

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
  pub fn new(size:P) -> Self {
    let n = size.x as usize * size.y as usize;
    Map {
      size:size,
      terrain: vec![TerrainId::default();n],
      fixture: vec![None;n],
      flags: vec![],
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
  pub fn flag(&self, f:FlagId) -> &BitGrid { // borrows
    &self.flags[f.0 as usize]
  }
  pub fn terrain_trait_cells(&self, t:Trait, reg:&Registry) -> BitGrid{ // `passable`, `wall`
    let with = reg.terrains_with(t);
    BitGrid::from_fn_idx(self.size, |i|{with.has(self.terrain[i].0)})
  }
  pub fn fixture_trait_cells(&self, t:Trait, reg:&Registry) -> BitGrid { // `fixture(door)`
    let with = reg.fixtures_with(t);
    BitGrid::from_fn_idx(self.size, |i|{self.fixture[i].is_some_and(|f|with.has(f.0))})
  }
  pub fn field(&self, f:FieldId) -> Option<&[f32]> { // borrows
    self.fields[f.0 as usize].as_deref()
  }
  pub fn structures_of(&self, k:KindId) -> impl Iterator<Item = (StructId, &Structure)> { // borrows
    self.structures.iter().enumerate().filter_map(move|(i,x)|(x.kind==k).then_some((StructId(i as u32),x)))
  }
  pub fn markers_of(&self, k:MarkerKind) -> impl Iterator<Item = &Marker> { // borrows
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
  pub fn normalize(&mut self) -> u32 {
    if let Some((minv,maxv)) = self.range() {
      let d = maxv-minv;
      self.set_each(|_,v|(v-minv)/d)
    } else {
      self.set_each(|_,_|0.5)
    }
  }
}

#[derive(Debug)]
pub struct MapWriter<'a> {
  map:     &'a mut Map,
  bounds:  &'a BitGrid,  // the area and `only:`, worked out once when the step starts
  force:   bool,         // `force:`, the step's own or that of a `group` round it
  written: BitGrid,      // cells whose terrain or fixture this run of the verb set
  refused: Refused,      // counts, for the trace
}
impl MapWriter<'_> {
  // Asking first. For a verb that must fit a thing whole before it writes any of it.
  pub fn can_write(&self, p: P) -> Write {
    if p.x<0||p.y<0||p.x>=self.map.size.x||p.y>=self.map.size.y {
      Write::OffMap
    } else if !self.bounds.get(p) {
      Write::Outside
    } else if !self.force && self.map.flags[FlagId::LOCKED].get(p) {
      Write::Locked
    } else {
      Write::Done
    }
  }
  pub fn can_write_all(&self, cells: &BitGrid) -> bool {
    cells.iter_true().all(|p|self.can_write(p)==Write::Done)
  }
  pub fn writable(&self) -> BitGrid { // bounds, less the locked cells unless `force:`
    let mut b = self.bounds.clone();
    if !self.force { b.and_not_with(&self.map.flags[FlagId::LOCKED]); }
    b
  }

  // Terrain and fixtures. These are "the cells the step wrote"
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
  pub fn set_fixture(&mut self, p:P, f: Option<FixtureId>) -> Write { // None clears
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
  pub fn fill_terrain(&mut self, cells: &BitGrid, t: TerrainId) -> u32 { // how many were set
    let mut n = 0;
    for p in cells.iter_true() {
      if self.set_terrain(p,t)==Write::Done { n += 1; }
    }
    n
  }
  pub fn fill_fixture(&mut self, cells: &BitGrid, f: Option<FixtureId>) -> u32 {
    let mut n = 0;
    for p in cells.iter_true() {
      if self.set_fixture(p,f)==Write::Done { n += 1; }
    }
    n
  }

  // Flags. Held to the bounds, not to the locks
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
      cells.iter_false().count() as u32
    }
  }
  // a prefab locking itself
  pub fn lock(&mut self, cells: &BitGrid) -> u32 {
    self.map.flags[FlagId::LOCKED].or_with(cells); // TODO: restrict to bounds?
    cells.iter_true().count() as u32
  }

  // Fields. Held to the bounds.
  pub fn field_mut(&mut self, f: FieldId) -> FieldWriter<'_> { // makes the field, zeroed, if new
    self.map.fields.resize(self.map.fields.len().max(f.0 as usize), None);
    if self.map.fields[f.0 as usize].is_none() {
      self.map.fields[f.0 as usize] = Some(vec![0.0; (self.map.size.x as usize)*(self.map.size.y as usize)].into());
    }
    FieldWriter { data:self.map.fields[f.0 as usize].as_mut().unwrap(), bounds:&self.bounds, w:self.map.size.x as u16 }
  }

  // Things. Their cells are clipped to the bounds.
  pub fn add_structure(&mut self, s: Structure) -> Option<StructId>{todo!()}   // None if nothing is left of it
  pub fn add_zone(&mut self, z: Zone) -> Option<ZoneId>{todo!()}
  pub fn add_marker(&mut self, m: Marker) -> Option<MarkerId>{todo!()}     // None if its cell is out of bounds
  pub fn structure_mut(&mut self, id: StructId) -> StructureEdit<'_>{todo!()}  // doors, links, tags, props, parent

  pub fn save_mask(&mut self, m: MaskId, cells: &BitGrid) { // `interior:`, `main_path`
    self.map.masks.resize(self.map.masks.len().max(m.0 as usize), None);
    self.map.masks[m.0 as usize] = Some(cells.clone());
  }
  pub fn set_board(&mut self, k: BoardKey, v: f32) {
    self.map.board.insert(k, v);
  }

  // Reading.
  pub fn map(&self) -> &Map { self.map }  // anywhere, and with this step's writes in it
  pub fn written(&self) -> &BitGrid { &self.written }
}

////////////////////////////////////////////////////////////////////////////////
fn main() {
  use crate::point::*;
  use crate::rect::*;
  let a=P::new(2,3);
  let b=P::from((-3,17));
  println!("{}*2+{}={}",a,b,a*2+b);
  let r = R::new(a,b);
  println!("{}+{}={}  [{}]",r,a,r+a, r.size());
  let r = R::new((1,1).into(), (3,4).into());
  let b = r.boundary_iter();
  println!("{} {:?} : {:?}", r, b, b.collect::<Vec<_>>());
  let b = r.iter();
  println!("{} {:?} : {:?}", r, b, b.collect::<Vec<_>>());
}
