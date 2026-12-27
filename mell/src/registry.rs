
use std::collections::{BTreeMap,HashMap};


////////////////////////////////////////
// indexes into registry - fixed after load
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct FixtureId(pub u16);  // fx_altar, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct TerrainId(pub u16);  // t_granite, ...

#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct StructId(pub u32); // index into Map::structures, in order of making
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct ZoneId(pub u32);
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct MarkerId(pub u32);

// bare-word names - index into closed list - fixed after load
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct BoardKey(pub u16);   // room_count, main_path_len, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct FieldId(pub u16);    // elevation, moisture, off_path, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct FlagId(pub u16);     // locked, room, corridor, doorway, shaft, ...
impl FlagId { pub const LOCKED:usize = 0; }
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct KindId(pub u16);     // structure and zone kinds: room, keep, pocket, log, region, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct MarkerKind(pub u16); // stairs_up, monster, gate, waypoint, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct MaskId(pub u16);     // shrine, enclosure_interior, main_path, ...
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct ZoneName(pub u16);   // halls, market, ...

#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct Tag(pub u32);   // interned free text: "vault", "leader", ...

////////////////////////////////////////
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

////////////////////////////////////////
pub type Props = BTreeMap<Tag, PropValue>;

#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PropValue { Num(f32), Text(Tag), Bool(bool) }

////////////////////////////////////////
#[derive(Clone,Debug,Default)]
pub struct NameList { names: Vec<Box<str>>, index: HashMap<Box<str>, u32> }
impl NameList {
  pub fn new() -> Self { Self::default() }
  pub fn get(&self, idx:u32) -> Option<&str> { self.names.get(idx as usize).map(|v|&**v) }
  pub fn find(&self, s:&str) -> Option<u32> { self.index.get(s).copied() }
  pub fn len(&self) -> usize { self.names.len() }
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
  pub fn over(base: &PaletteDef, n_slots: usize) -> Palette {
    let mut pal = Palette { binds: vec![None; n_slots] };
    pal.lay(base);
    pal
  }
  pub fn lay(&mut self, p: &PaletteDef) {              // a generator's `palette` field
    for (s,t) in p.binds.iter() {
      self.binds[s.0 as usize] = Some(t.clone());
    }
    assert!(!self.has_circle(), "palette {:?}: slots bound in a circle", p.name);
  }
  pub fn rebind(&mut self, s: SlotId, t: Tile) {       // `rebind`, in a copy for the block (L6.3)
    self.binds[s.0 as usize] = Some(t);
    assert!(!self.circle_from(s.0 as usize, &mut vec![0u8; self.binds.len()]), "rebind of {:?}: slots bound in a circle", s);
  }
  pub fn resolve(&self, t: &Tile, rng: &mut crate::rng::Rng) -> Painted {
    let mut t = t;
    for _ in 0..Palette::MAX_DEPTH {
      t = match t {
        Tile::Terrain(id) => return Painted::Terrain(*id),
        Tile::Fixture(id) => return Painted::Fixture(*id),
        Tile::Slot(s) => self.binds[s.0 as usize].as_ref().unwrap_or_else(||panic!("resolve: {:?} is not bound", s)),
        Tile::Weighted(xs) => &rng.weighted_pick(xs, |x|x.0).expect("resolve: weighted list with no weight").1,
      };
    }
    panic!("resolve: slots bound in a circle");
  }

  const MAX_DEPTH: usize = 64;
  fn has_circle(&self) -> bool {
    let mut state = vec![0u8; self.binds.len()];
    (0..self.binds.len()).any(|i|self.circle_from(i, &mut state))
  }
  // state: 0 new, 1 on the path, 2 done
  fn circle_from(&self, i: usize, state: &mut [u8]) -> bool {
    match state[i] {
      1 => return true,
      2 => return false,
      _ => {}
    }
    state[i] = 1;
    let found = self.binds[i].as_ref().is_some_and(|t|self.circle_in(t, state));
    state[i] = 2;
    found
  }
  fn circle_in(&self, t: &Tile, state: &mut [u8]) -> bool {
    match t {
      Tile::Terrain(_) | Tile::Fixture(_) => false,
      Tile::Slot(s) => self.circle_from(s.0 as usize, state),
      Tile::Weighted(xs) => xs.iter().any(|(_,x)|self.circle_in(x, state)),
    }
  }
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


////////////////////////////////////////
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct SlotId(u16); // wall, floor, stairs_up; a `tile` parameter is one too
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct PaletteId(u16);
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct PrefabId(u16);

#[derive(Clone,Copy,Eq,PartialEq,Hash,Debug)]
pub enum DefRef { Terrain(TerrainId), Fixture(FixtureId), Palette(PaletteId), Prefab(PrefabId) }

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
    let mut names = Names::default();
    names.flags.add_str("locked");   // FlagId::LOCKED
    Registry {
      terrains: Vec::default(),
      fixtures: vec![FixtureDef {name:"".into(), glyph:Glyph{ch:' ',color:[0,0,0]}, traits:TraitSet::EMPTY, props:Props::default()}],
      palettes: Vec::default(),
      prefabs:  Vec::default(),
      base_palette: PaletteId(0),
      by_name: HashMap::default(),
      names,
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
  fn add_name(&mut self, name:&str, r:DefRef) {
    assert!(!name.is_empty(), "registry: an entry with no name");
    let old = self.by_name.insert(name.into(), r);
    assert!(old.is_none(), "registry: {:?} is defined twice", name);
  }
  pub fn add_terrain(&mut self, t:TerrainDef) -> TerrainId {
    let id = TerrainId(self.terrains.len() as u16);
    self.add_name(&t.name, DefRef::Terrain(id));
    self.terrains.push(t);
    id
  }
  pub fn add_fixture(&mut self, f:FixtureDef) -> FixtureId {   // never FixtureId(0), the dummy
    let id = FixtureId(self.fixtures.len() as u16);
    self.add_name(&f.name, DefRef::Fixture(id));
    self.fixtures.push(f);
    id
  }
  pub fn add_palette(&mut self, p:PaletteDef) -> PaletteId {   // "pal_base" becomes the base palette
    let id = PaletteId(self.palettes.len() as u16);
    self.add_name(&p.name, DefRef::Palette(id));
    if &*p.name == Registry::BASE_PALETTE { self.base_palette = id; }
    self.palettes.push(p);
    id
  }
  pub fn add_prefab(&mut self, p:PrefabDef) -> PrefabId {
    let id = PrefabId(self.prefabs.len() as u16);
    self.add_name(&p.name, DefRef::Prefab(id));
    self.prefabs.push(p);
    id
  }
  // The bare words and the tags: each gives the id of the word, adding it if it is new.
  pub fn slot(&mut self, s:&str) -> SlotId { SlotId(self.names.slots.add_str(s) as u16) }
  pub fn flag(&mut self, s:&str) -> FlagId { FlagId(self.names.flags.add_str(s) as u16) }
  pub fn field(&mut self, s:&str) -> FieldId { FieldId(self.names.fields.add_str(s) as u16) }
  pub fn mask(&mut self, s:&str) -> MaskId { MaskId(self.names.masks.add_str(s) as u16) }
  pub fn kind(&mut self, s:&str) -> KindId { KindId(self.names.kinds.add_str(s) as u16) }
  pub fn marker_kind(&mut self, s:&str) -> MarkerKind { MarkerKind(self.names.marker_kinds.add_str(s) as u16) }
  pub fn zone(&mut self, s:&str) -> ZoneName { ZoneName(self.names.zones.add_str(s) as u16) }
  pub fn board_key(&mut self, s:&str) -> BoardKey { BoardKey(self.names.board_keys.add_str(s) as u16) }
  pub fn tag(&mut self, s:&str) -> Tag { Tag(self.names.tags.add_str(s)) }

  pub const BASE_PALETTE: &'static str = "pal_base";
  pub fn loading_done(&mut self) {
    assert!(matches!(self.lookup(Registry::BASE_PALETTE), Some(DefRef::Palette(id)) if id==self.base_palette), "registry: no {}", Registry::BASE_PALETTE);
    let _ = Palette::over(self.base_palette(), self.n_slots());   // panics on a circle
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
    self.prefabs_tagged.clear();
    for (i,p) in self.prefabs.iter().enumerate() {
      for &tag in p.tags.iter() {
        let v = self.prefabs_tagged.entry(tag).or_default();
        if !v.contains(&PrefabId(i as u16)) { v.push(PrefabId(i as u16)); }
      }
    }
  }

  ////////////////////////////////////////
  // Using the registry
  pub fn terrain(&self, id: TerrainId) -> &TerrainDef { &self.terrains[id.0 as usize] }
  pub fn fixture(&self, id: FixtureId) -> &FixtureDef { &self.fixtures[id.0 as usize] }
  pub fn palette(&self, id: PaletteId) -> &PaletteDef { &self.palettes[id.0 as usize] }
  pub fn prefab(&self, id: PrefabId) -> &PrefabDef { &self.prefabs[id.0 as usize] }
  pub fn base_palette(&self) -> &PaletteDef { &self.palette(self.base_palette) }
  pub fn n_slots(&self) -> usize { self.names.slots.len() }
  pub fn n_flags(&self) -> usize { self.names.flags.len() }

  pub fn terrain_has(&self, id: TerrainId, tr: Trait) -> bool {self.terrains[id.0 as usize].traits.has(tr)}
  pub fn fixture_has(&self, id: FixtureId, tr: Trait) -> bool {self.fixtures[id.0 as usize].traits.has(tr)}
  pub fn terrains_with(&self, tr: Trait) -> &IdSet {&self.terrains_with[tr as u8 as usize]}
  pub fn fixtures_with(&self, tr: Trait) -> &IdSet {&self.fixtures_with[tr as u8 as usize]}

  pub fn prefabs_tagged(&self, tag: Tag) -> &[PrefabId] {self.prefabs_tagged.get(&tag).map_or(&[], |v|&v[..])}

  pub fn lookup(&self, name: &str) -> Option<DefRef> {self.by_name.get(name).copied()} // for the tools and the game's request
  pub fn names(&self) -> &Names {&self.names} // an id back to its word, for messages
}

////////////////////////////////////////////////////////////////////////////////
