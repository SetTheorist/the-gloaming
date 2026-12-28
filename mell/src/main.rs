#![allow(dead_code)]
#![allow(unused)]
#![allow(non_camel_case_types)]
#![allow(nonstandard_style)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(int_roundings)]

pub mod bitgrid;
pub mod fixed;
pub mod grid;
pub mod map;
pub mod noise;
pub mod ops;
pub mod point;
pub mod rect;
pub mod registry;
pub mod rng;
pub mod shapes;
pub mod util;


fn ansi_out(buff: &mut String, ch:char, (r,g,b):(u8,u8,u8), (br,bg,bb):(u8,u8,u8)) {
  use std::fmt::Write;
  let _ = write!(buff, "\x1b[38;2;{r};{g};{b};48;2;{br};{bg};{bb}m");
  buff.push(ch);
}

////////////////////////////////////////////////////////////////////////////////
use crate::registry::*;
use crate::map::*;
use crate::bitgrid::BitGrid;
use crate::point::P;
use crate::rect::R;
use crate::rng::{Key, Rng};

fn make_registry() -> Registry {
  let mut reg = Registry::new();

  let t_void  = reg.add_terrain("t_void",  ' ', 0x0f0f0f, &[]);
  let t_floor = reg.add_terrain("t_floor", '.', 0x2f2f2f, &[TerrainTrait::Floor,TerrainTrait::Passable]);
  let t_wall  = reg.add_terrain("t_wall",  '#', 0xcfcfcf, &[TerrainTrait::Opaque,TerrainTrait::Solid,TerrainTrait::Wall]);

  let fx_door = reg.add_fixture("fx_door", '+', 0xc08040, &[FixtureTrait::Door,FixtureTrait::Opaque]);

  // bare words: `f_locked` is flag 0 already; `prefab` is the kind of prefab that names none
  for f in ["f_room", "f_corridor", "f_doorway"] { reg.flags.intern(f); }
  for k in ["prefab", "room", "corridor"] { reg.kinds.intern(k); }
  for f in ["fld_r", "fld_g", "fld_b"] { reg.fields.intern(f); }

  // pal_base: the slots every generator can paint with. `base` is the default for a new map
  reg.bind_base_terrain("base", t_void);
  reg.bind_base_terrain("floor", t_floor);
  reg.bind_base_terrain("wall", t_wall);
  reg.bind_base_fixture("door", fx_door);

  reg.loading_done();
  reg
}

fn add_room(w:&mut MapWriter, rng:&mut Rng, floor:&Paint<TerrainId>, f_room:FlagId, r:R) {
  let bg = BitGrid::new_rect(w.map().size, r);
  w.fill_terrain_with(&bg, floor, rng);
  w.set_flags(&bg, f_room, true);
}

fn make_map(reg:&Registry) -> Map {
  let size:P = (119,45).into();
  let mut map = Map::new(size, reg);

  // flags
  let f_room = reg.flags.id("f_room");
  // fixtures
  let fx_door = reg.fixtures.id("fx_door");
  // terrain slots
  let (wall, floor) = (reg.terrain_slots.id("wall"), reg.terrain_slots.id("floor"));
  // fixture slots
  let door = reg.fixture_slots.id("door");
  // fields
  let fld_r = reg.fields.id("fld_r");
  let fld_g = reg.fields.id("fld_g");
  let fld_b = reg.fields.id("fld_b");

  // The palette in force: pal_base, with no generator's palette laid over it.
  // `pal.terrain[slot]` and `pal.fixture[slot]` are what a slot paints. A block that rebinds does so in a clone.
  let pal = reg.base_palette().clone();
  let seed = 13_u64;
  let key = Key::ROOT.child(seed).child("make_map");
  let mut rng = key.rng();

  ////////////////////

  {
    // bounded writer, not forced
    let bounds = BitGrid::new_rect(size, R::new((0,5).into(), size));
    let mut w = MapWriter::new(&mut map, &bounds, false);
    w.set_flag((19,19).into(), FlagId::LOCKED, true);

    let all_bounds = BitGrid::new_full(size); // the whole map is in bounds
    w.fill_terrain_with(&all_bounds, &pal.terrain[wall], &mut rng);
    add_room(&mut w, &mut rng, &pal.terrain[floor], f_room, R::new((3,3).into(), (16,16).into()));
    w.paint_fixture((16,10).into(), &pal.fixture[door], &mut rng);   // through a slot
    w.set_fixture((9,16).into(), Some(fx_door));                     // or by id

    // scatter: a weighted tile, turned into a paint by the palette, drawn once for each cell
    let rubble = pal.terrain.paint(&Tile::weighted([(2,floor), (1,wall)]));
    let patch = BitGrid::new_rect(size, R::new((22,7).into(), (36,16).into()));
    w.fill_terrain_with(&patch, &rubble, &mut rng);
  }
  {
    // randomly bounded writer, not forced
    let mut rng = key.child("rando").rng();
    let bounds = BitGrid::new_random(size, 0.10, &mut rng);
    let mut w = MapWriter::new(&mut map, &bounds, false);
    w.fill_terrain_with(&bounds, &pal.terrain[wall], &mut rng);
  }
  {
    use crate::noise;
    let all_bounds = BitGrid::new_full(size); // the whole map is in bounds
    let mut w = MapWriter::new(&mut map, &all_bounds, false);
    let key = key.child("noise");
    {
      let mut rng_r = key.child("r").rng();
      let noise_r = noise::Noise::new(&mut rng_r);
      let mut fw = w.field_mut(fld_r);
      fw.set_each(|p,_v|{noise_r.get(p.x as f64/07.1415, p.y as f64/07.1415) as f32});
      fw.normalize_01();
    }
    {
      let mut rng_g = key.child("g").rng();
      let noise_g = noise::Noise::new(&mut rng_g);
      let mut fw = w.field_mut(fld_g);
      fw.set_each(|p,_v|{noise_g.get(p.x as f64/11.1415, p.y as f64/11.1415) as f32});
      fw.normalize_01();
    }
    {
      let mut rng_b = key.child("b").rng();
      let noise_b = noise::Noise::new(&mut rng_b);
      let mut fw = w.field_mut(fld_b);
      fw.set_each(|p,_v|{noise_b.get(p.x as f64/17.1415, p.y as f64/17.1415) as f32});
      fw.normalize_01();
    }
  }
  {
    use crate::ops;
    let mut rng = key.child("ops").rng();
    let bounds = BitGrid::new_rect(size, R::new((30,0).into(), size));
    let blob = ops::blob((80,30).into(), 100, &bounds, 0.90.into(), &mut rng);

    let all_bounds = BitGrid::new_full(size); // the whole map is in bounds
    let mut w = MapWriter::new(&mut map, &all_bounds, false);
    for p in blob { w.paint_terrain(p, &pal.terrain[floor], &mut rng); }
  }

  map
}

fn mapstring(reg:&Registry, map:&Map) -> String {
  use std::fmt::Write;
  let mut buff = String::default();
  let fr = map.field(reg.fields.id("fld_r")).unwrap();
  let fg = map.field(reg.fields.id("fld_g")).unwrap();
  let fb = map.field(reg.fields.id("fld_b")).unwrap();
  let w = map.size.x;
  for y in 0..map.size.y {
    for x in 0..map.size.x {
      let g = match map.fixture(P{x,y}) {
        Some(f) => reg.fixtures[f].glyph,
        None => reg.terrains[map.terrain(P{x,y})].glyph,
      };
      let br = (fr[w as usize*y as usize+x as usize].clamp(0.0,1.0).powi(4)*255.0*0.7).floor() as u8;
      let bg = (fg[w as usize*y as usize+x as usize].clamp(0.0,1.0).powi(4)*255.0*0.7).floor() as u8;
      let bb = (fb[w as usize*y as usize+x as usize].clamp(0.0,1.0).powi(4)*255.0*0.7).floor() as u8;
      ansi_out(&mut buff, g.ch, g.color, (br,bg,bb));
    }
    write!(buff,"\x1b[0m\n");
  }
  buff
}


////////////////////////////////////////////////////////////////////////////////
fn main() {
  let reg = make_registry();
  println!("{:?}", reg);
  let map = make_map(&reg);
  //println!("{:?}", map);

  use std::io::Write;
  let mut out = std::io::stdout();
  let s = mapstring(&reg, &map);
  let _ = out.write_all(s.as_bytes());
  let _ = out.flush();

  {
    use crate::shapes;
    println!("{:?}", shapes::LineIter::new((1,1).into(), (3,5).into()).collect::<Vec<_>>());
    println!("{:?}", shapes::LineIter::new((1,1).into(), (3,-5).into()).collect::<Vec<_>>());
    println!("{:?}", shapes::LineIter::new((1,1).into(), (-3,5).into()).collect::<Vec<_>>());
    println!("{:?}", shapes::LineIter::new((1,1).into(), (-3,-5).into()).collect::<Vec<_>>());
    println!("{:?}", shapes::LineIter::new((1,1).into(), (1,5).into()).collect::<Vec<_>>());
    println!("{:?}", shapes::LineIter::new((1,1).into(), (3,1).into()).collect::<Vec<_>>());
    println!();
    println!("{:?}", shapes::line((1,1).into(), (3,5).into()));
    println!("{:?}", shapes::line4((1,1).into(), (3,5).into(), false));
    println!("{:?}", shapes::line4((1,1).into(), (3,5).into(), true));
    println!();
    println!("{:?}", shapes::Stamp::square(3));
    println!("{:?}", shapes::Stamp::disc(2));
    println!("{:?}", shapes::Stamp::ellipse((0,0).into(), 3,1));
  }

}

