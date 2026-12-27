#![allow(dead_code)]
#![allow(unused)]
#![feature(int_roundings)]

pub mod bitgrid;
pub mod map;
pub mod point;
pub mod rect;
pub mod registry;
pub mod rng;


////////////////////////////////////////////////////////////////////////////////
use crate::registry::*;

pub fn make_registry() -> Registry {
  let mut reg = Registry::new();

  let t_floor = reg.add_terrain(TerrainDef {name:"t_floor".into(), glyph:Glyph{ch:'.',color:[0x00,0x00,0x00]},
    traits:TraitSet::of(&[Trait::Floor,Trait::Passable]), props:Props::default()});
  let t_wall = reg.add_terrain(TerrainDef {name:"t_wall".into(), glyph:Glyph{ch:'#',color:[0xff,0xff,0xff]},
    traits:TraitSet::of(&[Trait::Opaque,Trait::Solid,Trait::Wall]), props:Props::default()});
  let fx_door = reg.add_fixture(FixtureDef {name:"fx_door".into(), glyph:Glyph{ch:'+',color:[0xc0,0x80,0x40]},
    traits:TraitSet::of(&[Trait::Artificial,Trait::Door,Trait::Opaque,Trait::Passable]), props:Props::default()});

  // bare words: `locked` is flag 0 already; `prefab` is the kind of a prefab that names none
  let (f_room, f_corridor, f_doorway) = (reg.flag("room"), reg.flag("corridor"), reg.flag("doorway"));
  let (k_prefab, k_room, k_corridor) = (reg.kind("prefab"), reg.kind("room"), reg.kind("corridor"));

  // pal_base: the slots every generator can paint with
  let (s_floor, s_wall, s_door) = (reg.slot("floor"), reg.slot("wall"), reg.slot("door"));
  reg.add_palette(PaletteDef {name:Registry::BASE_PALETTE.into(), binds:vec![
    (s_floor, Tile::Terrain(t_floor)), (s_wall, Tile::Terrain(t_wall)), (s_door, Tile::Fixture(fx_door)),
  ]});

  reg.loading_done();
  reg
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

  let reg = make_registry();
  println!("{:?}", reg);
}
