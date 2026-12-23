#![allow(unused)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]

pub mod fixed;
pub mod fov;
pub mod geom;
pub mod int;
pub mod main_gui;
pub mod main_terminal;
pub mod map;
pub mod tincture;
pub mod ui;

pub use crate::int::*;
use crate::fixed::*;
use crate::fov::*;

pub fn main() -> std::io::Result<()> {
  flexi_logger::Logger::try_with_env().unwrap().start().unwrap();

  let x = nint(17);
  println!("{x}  {x:#}");

  let x = num::from(17)/600;
  println!("{x}  {x:#}");

  const X:usize = 51;
  let mut opaque = [false; 31*X];
  for i in 0..150 {
    opaque[(i*17+i*i*43)%(31*X)] = true;
  }

  let visible = fov(X as i32, 31, X as i32/2, 15, num::from(20), &|x,y|{opaque[((X as i32)*y+x) as usize]});
  let sym_visible = fov_symmetric(X as i32, 31, X as i32/2, 15, num::from(20), &|x,y|{opaque[((X as i32)*y+x) as usize]});
  for y in (0..31).rev() {
    for x in 0..X {
      if x==X/2 && y==15 {
        print!("{}", '@');
      } else {
        let i = (y*X + x) as usize;
        print!("{}",
          match (opaque[i],visible[i],sym_visible[i]) {
          (true ,true ,true ) => '#',
          (true ,false,true ) => '+',
          (false,true ,true ) => '.',
          (false,false,true ) => '_',
          (true ,true ,false) => '=',
          (true ,false,false) => '*',
          (false,true ,false) => ',',
          (false,false,false) => ' ',
          }
        );
      }
    }
    println!();
  }
  main_terminal::main();
  main_gui::main();
  Ok(())
}

