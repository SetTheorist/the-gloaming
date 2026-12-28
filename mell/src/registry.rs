use std::collections::{BTreeMap,HashMap};
use std::marker::PhantomData;

use crate::rng::Rng;
use crate::util;

////////////////////////////////////////
pub trait Id: Copy+Eq+std::fmt::Debug {
  const SORT: &'static str;   // "terrain", "flag", ...: for messages
  fn from_index(i:usize) -> Self;
  fn index(self) -> usize;
}
macro_rules! ids { ($($name:ident($int:ty) $sort:literal;)*) => {$(
  #[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd,Debug,Default)]#[repr(transparent)]pub struct $name(pub $int);
  impl std::fmt::Display for $name{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self:?}")}}
  impl Id for $name {
    const SORT: &'static str = $sort;
    fn from_index(i:usize) -> Self { $name(<$int>::try_from(i).unwrap_or_else(|_|panic!("registry: too many {}s", $sort))) }
    fn index(self) -> usize { self.0 as usize }
  }
)*}; }

ids! {
  // definitions - index into a table of the registry - fixed after load
  TerrainId(u16) "terrain";         // t_granite, ...
  FixtureId(u16) "fixture";         // fx_altar, ...
  PrefabId(u16) "prefab";           // pf_shrine, ...

  // bare-word names - index into closed list - fixed after load
  FlagId(u16) "flag";               // locked, room, corridor, doorway, shaft, ...
  FieldId(u16) "field";             // elevation, moisture, off_path, ...
  MaskId(u16) "mask";               // shrine, enclosure_interior, main_path, ...
  KindId(u16) "kind";               // structure and zone kinds: room, keep, pocket, log, region, ...
  MarkerKind(u16) "marker kind";    // stairs_up, monster, gate, waypoint, ...
  ZoneName(u16) "zone";             // halls, market, ...
  BoardKey(u16) "board key";        // room_count, main_path_len, ...
  Tag(u32) "tag";                   // interned free text: "vault", "leader", ...

  // index into the lists of a Map, in order of making
  StructId(u32) "structure";
  ZoneId(u32) "zone";
  MarkerId(u32) "marker";
}
impl FlagId { pub const LOCKED: FlagId = FlagId(0); }   // "f_locked": entry 0 of Registry::flags

// A slot (`L` is `TerrainId` or `FixtureId`)
#[derive(Clone,Copy,Eq,PartialEq,Hash,Ord,PartialOrd)]
pub struct SlotId<L>(pub u16, pub PhantomData<L>);
pub type TerrainSlot = SlotId<TerrainId>;   // base, wall, floor
pub type FixtureSlot = SlotId<FixtureId>;   // door, stairs_up, stairs_down
impl<L> std::fmt::Debug for SlotId<L>{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
  write!(f,"SlotId<{}>({})",std::any::type_name::<L>().rsplit("::").next().unwrap_or(""),self.0)
}}
impl<L> std::fmt::Display for SlotId<L>{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self:?}")}}
macro_rules! slot_ids { ($($layer:ty, $sort:literal;)*) => {$(
  impl Id for SlotId<$layer> {
    const SORT: &'static str = $sort;
    fn from_index(i:usize) -> Self { SlotId(u16::try_from(i).unwrap_or_else(|_|panic!("registry: too many {}s", $sort)), PhantomData) }
    fn index(self) -> usize { self.0 as usize }
  }
)*}; }
slot_ids! { TerrainId, "terrain slot"; FixtureId, "fixture slot"; }
impl TerrainSlot { pub const BASE: TerrainSlot = SlotId(0, PhantomData); }   // "base": entry 0 of Registry::terrain_slots; default cell for new map

////////////////////////////////////////
// Names in order added, what each stands for, and index.
//   reg.fixtures.id("fx_door")     the id of a name, otherwise panics with the nearest name
//   reg.fixtures.find("fx_door")   the same, returns Option
//   reg.fixtures.name(id)          the name for id
//   reg.fixtures[id]               the definition
// A table of bare words holds no definitions: `Table<FlagId>`.
#[derive(Clone)]
pub struct Table<I,T=()> { names: Vec<Box<str>>, items: Vec<T>, index: HashMap<Box<str>,I> }
impl<I:Id,T:std::fmt::Debug> std::fmt::Debug for Table<I,T>{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
  write!(f,"Table{{")?;
  for (i,s) in self.names.iter().enumerate(){
    if std::mem::size_of::<T>()==0 {write!(f,"{}:{},",i,s)?;} else {write!(f,"{}:{}={:?},",i,s,self.items[i])?;}
  }
  write!(f,"}}")
}}
impl<I:Id,T:std::fmt::Debug> std::fmt::Display for Table<I,T>{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self:?}")}}
impl<I:Id,T> Default for Table<I,T> { fn default() -> Self { Table { names:Vec::new(), items:Vec::new(), index:HashMap::new() } } }
impl<I:Id,T> Table<I,T> {
  pub fn new() -> Self { Self::default() }
  pub fn len(&self) -> usize { self.names.len() }
  pub fn is_empty(&self) -> bool { self.names.is_empty() }

  // Loading
  pub fn add(&mut self, name:&str, item:T) -> I {
    assert!(!name.is_empty(), "registry: a {} with no name", I::SORT);
    assert!(!self.index.contains_key(name), "registry: {} `{}` is defined twice", I::SORT, name);
    let id = I::from_index(self.names.len());
    self.names.push(name.into());
    self.items.push(item);
    self.index.insert(name.into(), id);
    id
  }

  // Using
  pub fn find(&self, name:&str) -> Option<I> { self.index.get(name).copied() }
  pub fn id(&self, name:&str) -> I {
    self.find(name).unwrap_or_else(||match self.nearest(name) {
      Some(n) => panic!("no {} `{}`; the nearest is `{}`", I::SORT, name, n),
      None => panic!("no {} `{}`", I::SORT, name),
    })
  }
  pub fn nearest(&self, name:&str) -> Option<&str> { self.names.iter().min_by_key(|n|util::edit_distance(name,n)).map(|n|&**n) }
  pub fn name(&self, id:I) -> &str { &self.names[id.index()] }
  pub fn get(&self, id:I) -> Option<&T> { self.items.get(id.index()) }
  pub fn ids(&self) -> impl Iterator<Item=I>+use<I,T> { (0..self.names.len()).map(I::from_index) }
  pub fn iter(&self) -> impl Iterator<Item=(I,&T)> { self.items.iter().enumerate().map(|(i,x)|(I::from_index(i),x)) }
}
impl<I:Id,T:Default> Table<I,T> {
  // Loading: the id of a bare word, add if new.
  pub fn intern(&mut self, name:&str) -> I {
    match self.find(name) { Some(id) => id, None => self.add(name, T::default()) }
  }
}
impl<I:Id,T> std::ops::Index<I> for Table<I,T> { type Output=T; fn index(&self, id:I) -> &T { &self.items[id.index()] } }
impl<I:Id,T> std::ops::IndexMut<I> for Table<I,T> { fn index_mut(&mut self, id:I) -> &mut T { &mut self.items[id.index()] } }

////////////////////////////////////////
#[derive(Clone,Default)]
pub struct IdSet { words: Box<[u64]> }
impl std::fmt::Debug for IdSet{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self}")}}
impl std::fmt::Display for IdSet{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
  write!(f,"IdSet{{")?; for i in (0..(self.words.len()*64)){if self.has(i as u16){write!(f,"{},",i)?;}} write!(f,"}}")
}}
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

////////////////////////////////////////////////////////////////////////////////
// A trait is a yes-or-no property of a terrain or a fixture.
pub trait TraitList: Copy+Eq+std::fmt::Debug+'static {
  const COUNT: usize;
  const ALL: &'static [Self];
  const KIND: &'static str;                // "terrain", "fixture": for a message
  fn name(self) -> &'static str;           // "blocks_move", as content writes it
  fn from_name(s:&str) -> Option<Self>;    // for the loader
  fn bit(self) -> u32;                     // 1 << its place in the enum
}
macro_rules! traits { ($name:ident $kind:literal { $($var:ident => $s:literal,)* }) => {
  #[repr(u8)]
  #[derive(Clone,Copy,PartialEq,Eq,Hash,Debug)]
  pub enum $name { $($var,)* }
  impl TraitList for $name {
    const COUNT: usize = Self::ALL.len();
    const ALL: &'static [Self] = &[$($name::$var,)*];
    const KIND: &'static str = $kind;
    fn name(self) -> &'static str { match self { $($name::$var => $s,)* } }
    fn from_name(s:&str) -> Option<Self> { match s { $($s => Some($name::$var),)* _ => None } }
    fn bit(self) -> u32 { 1 << self as u32 }
  }
}; }
traits! { TerrainTrait "terrain" {
  Artificial => "artificial", Deep => "deep", Diggable => "diggable", Floor => "floor", Hazard => "hazard",
  LightSource => "light_source", Liquid => "liquid", Natural => "natural", Opaque => "opaque",
  Passable => "passable", Permanent => "permanent", Solid => "solid", Vegetation => "vegetation",
  Wall => "wall",
}}
traits! { FixtureTrait "fixture" {
  BlocksMove => "blocks_move", Door => "door", Furniture => "furniture", Holy => "holy",
  LightSource => "light_source", Locked => "locked", Opaque => "opaque", Secret => "secret",
  Stairs => "stairs", Vegetation => "vegetation",
}}

// The terrain or fixture traits: closed bitset
#[derive(Clone,Copy,PartialEq,Eq)]
pub struct TraitSet<T>(u32, PhantomData<T>);
impl<T> Default for TraitSet<T> { fn default() -> Self { TraitSet(0, PhantomData) } }
impl<T:TraitList> std::fmt::Debug for TraitSet<T>{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self}")}}
impl<T:TraitList> std::fmt::Display for TraitSet<T>{
  fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result {
    write!(f, "TraitSet{{")?; for t in self.iter() { write!(f,"{}|",t.name())?; } write!(f, "}}")
  }
}
impl<T:TraitList> TraitSet<T> {
  pub const EMPTY: Self = TraitSet(0, PhantomData);
  pub fn of(traits: &[T]) -> Self { TraitSet(traits.iter().fold(0, |x,t|x|t.bit()), PhantomData) }
  pub fn has(self, t: T) -> bool { self.0 & t.bit() != 0 }
  pub fn with(self, t: T) -> Self { TraitSet(self.0 | t.bit(), PhantomData) }
  pub fn has_all(self, other: Self) -> bool { (self.0&other.0)==other.0 }
  pub fn has_any(self, other: Self) -> bool { (self.0&other.0)!=0 }
  pub fn iter(self) -> impl Iterator<Item = T> { T::ALL.iter().copied().filter(move|&t|self.has(t)) }   // in the order of the enum
}

////////////////////////////////////////////////////////////////////////////////
// Three things for a layer (`L` is the layer: `TerrainId` or `FixtureId`).
//   Tile<L>   what content writes where a verb paints. It may name a slot of its layer. Only steps and legends hold one.
//   Paint<L>  what is painted: ids and weights, no slot. A slot is bound to one, and the writer takes one.
//   Binds<L>  the Paint of each slot of the layer. A Palette is the Binds of terrain and of fixtures side by side.
// A slot is followed when a binding is made, never when a cell is painted.
// So a Paint needs no palette to be used, bindings cannot be cyclic, and a cell draws at most once from rng.
// The layer is in the type: a Tile<TerrainId> cannot hold a fixture, a fixture slot, or a list with either in it.

#[derive(Clone,Debug)]
pub enum Tile<L> {
  Id(L),
  Slot(SlotId<L>),
  Weighted(Box<[(u32, Tile<L>)]>),   // [(3, t_rubble), (1, floor)], drawn for each cell
}
pub type TerrainTile = Tile<TerrainId>;
pub type FixtureTile = Tile<FixtureId>;
// An id or a slot of a layer is a tile of that layer, and of no other: `t_floor.into()`, `floor.into()`.
macro_rules! tile_from { ($($layer:ty;)*) => {$(
  impl From<$layer> for Tile<$layer> { fn from(x:$layer) -> Self { Tile::Id(x) } }
  impl From<SlotId<$layer>> for Tile<$layer> { fn from(s:SlotId<$layer>) -> Self { Tile::Slot(s) } }
)*}; }
tile_from! { TerrainId; FixtureId; }
impl<L:Id> Tile<L> {
  pub fn weighted<T:Into<Tile<L>>>(xs:impl IntoIterator<Item=(u32,T)>) -> Tile<L> { Tile::Weighted(xs.into_iter().map(|(w,t)|(w,t.into())).collect()) }
}

// Ids of one layer with weights, in the order named.
// Every weight is above 0, and the weights are in lowest terms.
// Empty is a slot that nothing is bound to.
#[derive(Clone,Eq,PartialEq)]
pub struct Paint<L>(Box<[(u32,L)]>);
impl<L> Default for Paint<L> { fn default() -> Self { Paint(Box::new([])) } }
impl<L:std::fmt::Debug> std::fmt::Debug for Paint<L>{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{
  write!(f,"Paint[")?; for (w,x) in self.0.iter(){write!(f,"{}*{:?},",w,x)?;} write!(f,"]")
}}
impl<L:Id> From<L> for Paint<L> { fn from(x:L) -> Self { Paint(Box::new([(1,x)])) } }
impl<L:Id> Paint<L> {
  pub fn is_empty(&self) -> bool { self.0.is_empty() }
  pub fn entries(&self) -> &[(u32,L)] { &self.0 }
  // The one thing it paints, if it is one. Painting with it then draws nothing.
  pub fn single(&self) -> Option<L> { if let [(_,x)] = &*self.0 { Some(*x) } else { None } }
  // What to write in one cell. One draw where there is a choice, and none otherwise.
  pub fn pick(&self, rng:&mut Rng) -> L {
    match &*self.0 {
      [] => panic!("paint: nothing to paint with"),
      [(_,x)] => *x,
      xs => rng.weighted_pick(xs, |x|x.0).expect("paint: a weight above 0").1,
    }
  }
  fn total(&self) -> u128 { self.0.iter().map(|x|x.0 as u128).sum() }
}

// What the slots of one layer are bound to.
#[derive(Clone,Debug)]
pub struct Binds<L> { binds: Vec<Paint<L>> }   // by SlotId<L>
impl<L> Default for Binds<L> { fn default() -> Self { Binds { binds:Vec::new() } } }
impl<L:Id> Binds<L> {
  pub fn new() -> Self { Self::default() }

  // What a slot stands for, if it is bound. `binds[slot]` is the same and panics if it is not.
  pub fn get(&self, s:SlotId<L>) -> Option<&Paint<L>> { self.binds.get(s.0 as usize).filter(|p|!p.is_empty()) }

  // Turns a tile as written into what it paints, under these bindings.
  // Called once for a step's argument or a legend's cell, not for each cell.
  // A slot gives its binding as it stands now. A weighted list is flattened: a member that is
  // itself a choice shares out the member's weight, so [(3, t_rubble), (1, floor)] with `floor`
  // bound to [(1, a), (1, b)] is [(6, t_rubble), (1, a), (1, b)].
  pub fn paint(&self, t:&Tile<L>) -> Paint<L> {
    match t {
      Tile::Id(id) => Paint::from(*id),
      Tile::Slot(s) => self[*s].clone(),
      Tile::Weighted(xs) => {
        let parts:Vec<(u128,Paint<L>)> = xs.iter().filter(|x|x.0>0).map(|(w,t)|(*w as u128, self.paint(t))).collect();
        assert!(!parts.is_empty(), "paint: a weighted list with no weight");
        let common = parts.iter().fold(1, |l,(_,p)|l/util::gcd(l,p.total())*p.total());   // lcm of the totals
        let mut out:Vec<(u128,L)> = Vec::new();
        for (w,p) in parts.iter() {
          let share = w * (common/p.total());
          for &(v,x) in p.0.iter() {
            let n = share * v as u128;
            match out.iter_mut().find(|e|e.1==x) { Some(e) => { e.0 += n; } None => { out.push((n,x)); } }
          }
        }
        let g = out.iter().fold(0, |g,e|util::gcd(g,e.0));
        Paint(out.into_iter().map(|(n,x)|(u32::try_from(n/g).expect("paint: weights too large"), x)).collect())
      }
    }
  }

  // Binds one slot: one argument of `rebind`, the value of a `terrain` or a `fixture` parameter at a call.
  // A slot the tile names is read as it stands now, the slot itself included,
  // so `rebind(floor: [(3, floor), (1, t_rubble)])` is the old floor with rubble in it.
  pub fn bind(&mut self, s:SlotId<L>, t:&Tile<L>) {
    let p = self.paint(t);
    self.set(s, p);
  }
  // Lays written bindings over these: the slots of this layer in a generator's `palette` field, or in a `rebind` of several slots.
  // Every tile is read under the bindings as they were before any of them was bound,
  // so the order they are written in does not matter.
  pub fn lay(&mut self, binds:&[(SlotId<L>,Tile<L>)]) {
    let paints:Vec<Paint<L>> = binds.iter().map(|(_,t)|self.paint(t)).collect();
    for ((s,_),p) in binds.iter().zip(paints) { self.set(*s, p); }
  }
  fn set(&mut self, s:SlotId<L>, p:Paint<L>) {
    if self.binds.len() <= s.0 as usize { self.binds.resize(s.0 as usize+1, Paint::default()); }
    self.binds[s.0 as usize] = p;
  }
}
impl<L:Id> std::ops::Index<SlotId<L>> for Binds<L> {
  type Output = Paint<L>;
  fn index(&self, s:SlotId<L>) -> &Paint<L> { self.get(s).unwrap_or_else(||panic!("palette: {} slot {} is not bound", L::SORT, s.0)) }
}

// The palette in force. It is the step's, in `Scope`: the registry holds only `pal_base`.
// A block that rebinds works on a clone, and drops it when the block ends.
#[derive(Clone,Debug,Default)]
pub struct Palette {
  pub terrain: Binds<TerrainId>,
  pub fixture: Binds<FixtureId>,
}
// A palette as content writes it: a generator's `palette` field, or one `rebind`.
// The loader puts each line in the list for its slot's kind.
#[derive(Clone,Debug,Default)]
pub struct PaletteDef {
  pub terrain: Vec<(TerrainSlot,TerrainTile)>,
  pub fixture: Vec<(FixtureSlot,FixtureTile)>,
}
impl Palette {
  pub fn new() -> Palette { Palette::default() }
  pub fn lay(&mut self, def:&PaletteDef) {
    self.terrain.lay(&def.terrain);
    self.fixture.lay(&def.fixture);
  }
}

////////////////////////////////////////
#[derive(Clone,Debug)]
pub struct LegendCell {
  pub ch:        char,                  // kept for messages and for `rewrite`
  pub terrain:   Option<TerrainTile>,   // slots stay slots until the copy is stamped
  pub fixture:   Option<FixtureTile>,
  pub marker:    Option<(MarkerKind, Vec<Tag>)>,
  pub connector: bool,
}
#[derive(Clone,Debug)]
pub enum Rewrite {                     // each names legend entries by index
  Exactly { from: u8, n: u32, to: u8, rest: u8 },
  Shuffle(Box<[u8]>),
  Swap    { from: u8, to: Box<[(u32, u8)]> },
}

////////////////////////////////////////
#[derive(Clone,Copy,Eq,PartialEq)]
pub struct Glyph { pub ch: char, pub color:(u8,u8,u8) } // for previews only
impl std::fmt::Debug for Glyph{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self}")}}
impl std::fmt::Display for Glyph{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"Glyph{{'{}':{:02x}.{:02x}.{:02x}}}",self.ch,self.color.0,self.color.1,self.color.2)}}
impl Glyph {
  pub const fn new(ch:char, rgb:u32) -> Glyph { Glyph { ch, color:((rgb>>16) as u8, (rgb>>8) as u8, rgb as u8) } }   // ('#', 0x969696)
}

#[derive(Clone)]
pub struct TerrainDef {
  pub glyph:  Glyph,
  pub traits: TraitSet<TerrainTrait>,
  pub props:  Props, // material, hardness: kept for the game, not read here
}
impl std::fmt::Debug for TerrainDef{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self}")}}
impl std::fmt::Display for TerrainDef{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"TerrainDef{{{},{},{:?}}}",self.glyph,self.traits,self.props)}}

#[derive(Clone)]
pub struct FixtureDef {
  pub glyph:  Glyph,
  pub traits: TraitSet<FixtureTrait>,
  pub props:  Props,
}
impl std::fmt::Debug for FixtureDef{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"{self}")}}
impl std::fmt::Display for FixtureDef{fn fmt(&self,f:&mut std::fmt::Formatter)->std::fmt::Result{write!(f,"FixtureDef{{{},{},{:?}}}",self.glyph,self.traits,self.props)}}

#[derive(Clone,Debug)]
pub struct PrefabDef {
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
  // Definitions, each table in the order of loading. The id is the index.
  pub terrains: Table<TerrainId,TerrainDef>,
  pub fixtures: Table<FixtureId,FixtureDef>,
  pub prefabs:  Table<PrefabId,PrefabDef>,
  // The closed lists of bare words, and the interned tags.
  pub terrain_slots: Table<TerrainSlot>, // `base` is entry 0
  pub fixture_slots: Table<FixtureSlot>,
  pub flags:        Table<FlagId>,       // `f_locked` is entry 0
  pub fields:       Table<FieldId>,
  pub masks:        Table<MaskId>,
  pub kinds:        Table<KindId>,
  pub marker_kinds: Table<MarkerKind>,
  pub zones:        Table<ZoneName>,
  pub board_keys:   Table<BoardKey>,
  pub tags:         Table<Tag>,          // every tag and every text of a `props` in the pack
  // pal_base, which lies under every generator
  base: Palette,
  ////////////////////
  // Derived when loading ends:
  terrains_with:  [IdSet; TerrainTrait::COUNT], // one bit per terrain
  fixtures_with:  [IdSet; FixtureTrait::COUNT], // one bit per fixture
  prefabs_tagged: BTreeMap<Tag, Vec<PrefabId>>,
}

impl Registry {
  ////////////////////////////////////////
  // Loading the registry. Bare words are added through their table: `reg.flags.intern("f_room")`.
  pub fn new() -> Self {
    let mut reg = Registry {
      terrains: Table::new(), fixtures: Table::new(), prefabs: Table::new(),
      terrain_slots: Table::new(), fixture_slots: Table::new(),
      flags: Table::new(), fields: Table::new(), masks: Table::new(), kinds: Table::new(),
      marker_kinds: Table::new(), zones: Table::new(), board_keys: Table::new(), tags: Table::new(),
      base: Palette::new(),
      terrains_with: std::array::from_fn(|_|IdSet::default()),
      fixtures_with: std::array::from_fn(|_|IdSet::default()),
      prefabs_tagged: BTreeMap::default(),
    };
    assert!(reg.terrain_slots.intern(Registry::BASE_SLOT) == TerrainSlot::BASE);
    assert!(reg.flags.intern(Registry::LOCKED_FLAG) == FlagId::LOCKED);
    reg
  }
  pub const BASE_SLOT: &'static str = "base";
  pub const LOCKED_FLAG: &'static str = "f_locked";

  pub fn add_terrain(&mut self, name:&str, ch:char, rgb:u32, traits:&[TerrainTrait]) -> TerrainId {
    self.terrains.add(name, TerrainDef { glyph:Glyph::new(ch,rgb), traits:TraitSet::of(traits), props:Props::default() })
  }
  pub fn add_fixture(&mut self, name:&str, ch:char, rgb:u32, traits:&[FixtureTrait]) -> FixtureId {
    self.fixtures.add(name, FixtureDef { glyph:Glyph::new(ch,rgb), traits:TraitSet::of(traits), props:Props::default() })
  }
  // One line of `pal_base`: the slot is added to the table of its kind if it is new.
  // A slot the tile names must be bound already.
  pub fn bind_base_terrain(&mut self, slot:&str, t:impl Into<TerrainTile>) -> TerrainSlot {
    assert!(self.fixture_slots.find(slot).is_none(), "registry: `{}` is a fixture slot, and cannot be bound to terrain", slot);
    let s = self.terrain_slots.intern(slot);
    self.base.terrain.bind(s, &t.into());
    s
  }
  pub fn bind_base_fixture(&mut self, slot:&str, t:impl Into<FixtureTile>) -> FixtureSlot {
    assert!(self.terrain_slots.find(slot).is_none(), "registry: `{}` is a terrain slot, and cannot be bound to a fixture", slot);
    let s = self.fixture_slots.intern(slot);
    self.base.fixture.bind(s, &t.into());
    s
  }

  pub fn loading_done(&mut self) {
    assert!(self.base.terrain.get(TerrainSlot::BASE).and_then(|p|p.single()).is_some(),
      "registry: pal_base must bind `{}` to one terrain", Registry::BASE_SLOT);
    for (i,&tr) in TerrainTrait::ALL.iter().enumerate() {
      self.terrains_with[i] = IdSet::new(self.terrains.len() as u16);
      for (id,def) in self.terrains.iter() {
        if def.traits.has(tr) { self.terrains_with[i].set(id.0, true); }
      }
    }
    for (i,&tr) in FixtureTrait::ALL.iter().enumerate() {
      self.fixtures_with[i] = IdSet::new(self.fixtures.len() as u16);
      for (id,def) in self.fixtures.iter() {
        if def.traits.has(tr) { self.fixtures_with[i].set(id.0, true); }
      }
    }
    self.prefabs_tagged.clear();
    for (id,p) in self.prefabs.iter() {
      for &tag in p.tags.iter() {
        let v = self.prefabs_tagged.entry(tag).or_default();
        if !v.contains(&id) { v.push(id); }
      }
    }
  }

  ////////////////////////////////////////
  // Using the registry. Names and definitions are read from the tables: `reg.terrains[id]`.
  pub fn base_palette(&self) -> &Palette { &self.base }   // clone it to start the palette of a build
  pub fn base_terrain(&self) -> TerrainId {               // what a new map is made of
    self.base.terrain[TerrainSlot::BASE].single().unwrap_or_else(||panic!("registry: `{}` is not one terrain", Registry::BASE_SLOT))
  }

  pub fn terrain_has(&self, id: TerrainId, tr: TerrainTrait) -> bool {self.terrains[id].traits.has(tr)}
  pub fn fixture_has(&self, id: FixtureId, tr: FixtureTrait) -> bool {self.fixtures[id].traits.has(tr)}
  pub fn terrains_with(&self, tr: TerrainTrait) -> &IdSet {&self.terrains_with[tr as u8 as usize]}
  pub fn fixtures_with(&self, tr: FixtureTrait) -> &IdSet {&self.fixtures_with[tr as u8 as usize]}

  pub fn prefabs_tagged(&self, tag: Tag) -> &[PrefabId] {self.prefabs_tagged.get(&tag).map_or(&[], |v|&v[..])}
}

////////////////////////////////////////////////////////////////////////////////

