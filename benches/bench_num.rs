#![allow(unused)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]

#[path = "../src/fixed/mod.rs"]
mod fixed;

use crate::fixed::num;
use std::hint::black_box;
use std::time::Instant;

const OPS: usize = 1000; // operations per sample
const SAMPLES: usize = 500;
const WARMUP: usize = 50;
const TYPES: [&str; 5] = ["Num", "i64", "i32", "f64", "f32"];
// ranges
const ANY:(f64,f64) = (-1000.0,1000.0);
const POS:(f64,f64) = (1.0,100.0);
const UNIT:(f64,f64) = (-0.999,0.999);
const SMALL:(f64,f64) = (-3.0,3.0);

trait Operand: Copy { const COLUMN: usize; fn of(x: f64) -> Self; }
macro_rules! operand {
  ($($T:ty, $column:expr, $of:expr;)*) => {$(
    impl Operand for $T {
      const COLUMN: usize = $column;
      fn of(x: f64) -> Self { $of(x) }
    }
  )*};
}
operand! {
  num, 0, num::from_f64;
  i64, 1, |x| x as i64;
  i32, 2, |x| x as i32;
  f64, 3, |x| x;
  f32, 4, |x| x as f32;
}

// Pseudo-random pairs `(a, b)` in the given ranges; the same values for every type.
fn inputs<T: Operand>(a: (f64, f64), b: (f64, f64)) -> Vec<(T, T)> {
  let mut state = 0x2545_F491_4F6C_DD1D_u64;
  let mut uniform = |(low, high): (f64, f64)| {
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    low + (high - low) * (state >> 11) as f64 / (1u64 << 53) as f64
  };
  (0..OPS).map(|_| (T::of(uniform(a)), T::of(uniform(b)))).collect()
}

#[derive(Clone, Copy)]
struct Stats {
  mean: f64,
  median: f64,
  stddev: f64,
  min: f64,
  max: f64,
}

// Times `f` over the inputs.
fn time<X, R>(inputs: &[X], f: impl Fn(&X) -> R) -> Stats {
  let sample = || {
    let start = Instant::now();
    for x in inputs {
      black_box(f(x));
    }
    start.elapsed().as_nanos() as f64 / inputs.len() as f64
  };
  for _ in 0..WARMUP {
    sample();
  }
  let mut samples: Vec<f64> = (0..SAMPLES).map(|_| sample()).collect();
  samples.sort_by(f64::total_cmp);
  let mean = samples.iter().sum::<f64>() / SAMPLES as f64;
  let variance = samples.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / (SAMPLES - 1) as f64;
  Stats {
    mean,
    median: (samples[(SAMPLES - 1) / 2] + samples[SAMPLES / 2]) / 2.0,
    stddev: variance.sqrt(),
    min: samples[0],
    max: samples[SAMPLES - 1],
  }
}

// Times `f(a, b)` for `a` and `b` in the given ranges.
fn measure<T: Operand, R>(a: (f64, f64), b: (f64, f64), f: impl Fn(T, T) -> R) -> Stats {
  time(&inputs(a, b), |&(a, b)| f(a, b))
}

struct Row {
  name: &'static str,
  cells: [Option<Stats>; 5],
}

impl Row {
  fn in_num_column(mut self) -> Row {
    self.cells.sort_by_key(|cell| cell.is_none());
    self
  }
}

// `row!(name, range of a, range of b; [types] |a, b| expression; ...)`: times the expression for each of the listed types.
macro_rules! row {
  ($name:literal, $ra:expr, $rb:expr; $([$($T:ty),*] |$a:ident, $b:ident| $e:expr);+) => {{
    let mut cells = [None; 5];
    $($( cells[<$T as Operand>::COLUMN] = Some(measure($ra, $rb, |$a: $T, $b: $T| $e));)*)+
    Row { name: $name, cells }
  }};
}

fn parse_row() -> Row {
  fn parse<T: Operand + ToString + std::str::FromStr>() -> Option<Stats> {
    let strings: Vec<String> = inputs::<T>(ANY, ANY).iter().map(|(a, _)| a.to_string()).collect();
    Some(time(&strings, |s| s.parse::<T>().ok()))
  }
  Row { name: "parse", cells: [parse::<num>(), parse::<i64>(), parse::<i32>(), parse::<f64>(), parse::<f32>()] }
}

fn main() {
  let rows = [
    row!("(loop)", ANY, ANY; [num, i64, i32, f64, f32] |a, _b| a),
    row!("add", ANY, ANY; [num, i64, i32, f64, f32] |a, b| a + b),
    row!("sub", ANY, ANY; [num, i64, i32, f64, f32] |a, b| a - b),
    row!("mul", ANY, ANY; [num, i64, i32, f64, f32] |a, b| a * b),
    row!("div", ANY, POS; [num, i64, i32, f64, f32] |a, b| a / b),
    row!("rem (mod)", ANY, POS; [num, i64, i32, f64, f32] |a, b| a % b),
    row!("div_euclid", ANY, POS; [num, i64, i32, f64, f32] |a, b| a.div_euclid(b)),
    row!("rem_euclid", ANY, POS; [num, i64, i32, f64, f32] |a, b| a.rem_euclid(b)),
    row!("recip", ANY, POS; [num, f64, f32] |_a, b| b.recip()),
    row!("abs", ANY, ANY; [num, i64, i32, f64, f32] |a, _b| a.abs()),
    row!("signum", ANY, ANY; [num, i64, i32, f64, f32] |a, _b| a.signum()),
    row!("copysign", ANY, ANY; [num, f64, f32] |a, b| a.copysign(b)),
    row!("min", ANY, ANY; [num, i64, i32, f64, f32] |a, b| a.min(b)),
    row!("max", ANY, ANY; [num, i64, i32, f64, f32] |a, b| a.max(b)),
    row!("clamp", ANY, POS; [num, i64, i32, f64, f32] |a, b| a.clamp(-b, b)),
    row!("fdim", ANY, ANY; [num] |a, b| a.fdim(b);
      [i64, i32] |a, b| (a - b).max(0); [f64, f32] |a, b| (a - b).max(0.0)),
    row!("round", ANY, ANY; [num, f64, f32] |a, _b| a.round()),
    row!("trunc", ANY, ANY; [num, f64, f32] |a, _b| a.trunc()),
    row!("floor", ANY, ANY; [num, f64, f32] |a, _b| a.floor()),
    row!("ceil", ANY, ANY; [num, f64, f32] |a, _b| a.ceil()),
    row!("frac", ANY, ANY; [num] |a, _b| a.frac(); [f64, f32] |a, _b| a.fract()),
    row!("ldexp", ANY, ANY; [num] |a, _b| a.ldexp(-3);
      [i64, i32] |a, _b| a >> 3; [f64, f32] |a, _b| a * 0.125),
    row!("hypot", ANY, ANY; [num, f64, f32] |a, b| a.hypot(b)),
    row!("sqrt", (0.0, 1000.0), ANY; [num, f64, f32] |a, _b| a.sqrt(); [i64, i32] |a, _b| a.isqrt()),
    row!("cbrt", ANY, ANY; [num, f64, f32] |a, _b| a.cbrt()),
    row!("powi(2)", (-100.0, 100.0), ANY; [num, f64, f32] |a, _b| a.powi(2); [i64, i32] |a, _b| a.pow(2)),
    row!("powi(3)", (-100.0, 100.0), ANY; [num, f64, f32] |a, _b| a.powi(3); [i64, i32] |a, _b| a.pow(3)),
    row!("powf", POS, SMALL; [num, f64, f32] |a, b| a.powf(b)),
    row!("exp", (-10.0, 10.0), ANY; [num, f64, f32] |a, _b| a.exp()),
    row!("ln", (0.001, 1000.0), ANY; [num, f64, f32] |a, _b| a.ln()),
    row!("tanh", SMALL, ANY; [num, f64, f32] |a, _b| a.tanh()),
    row!("atanh", UNIT, ANY; [num, f64, f32] |a, _b| a.atanh()),
    row!("erf", SMALL, ANY; [num] |a, _b| a.erf()),
    row!("erfc", SMALL, ANY; [num] |a, _b| a.erfc()),
    row!("inverf", UNIT, ANY; [num] |a, _b| a.inverf()),
    row!("from_i32", ANY, ANY; [i32] |a, _b| num::from_i32(a)).in_num_column(),
    row!("to_i32", ANY, ANY; [num] |a, _b| a.to_i32()),
    row!("from_f64", ANY, ANY; [f64] |a, _b| num::from_f64(a)).in_num_column(),
    row!("to_f64", ANY, ANY; [num] |a, _b| a.to_f64()),
    row!("add i32", ANY, ANY; [num] |a, _b| a + 3),
    row!("mul i32", ANY, ANY; [num] |a, _b| a * 3),
    row!("mul f64", ANY, ANY; [num] |a, _b| a * 0.3),
    row!("to_string", ANY, ANY; [num, i64, i32, f64, f32] |a, _b| a.to_string()),
    parse_row(),
  ];

  println!("num: nanoseconds per operation ({SAMPLES} samples of {OPS} operations)\n");
  println!("{:<12}{:>9}{:>9}{:>9}{:>9}{:>9}{:>9}", "", "mean", "median", "stddev", "min", "max", "Mops");
  for row in &rows {
    let s = row.cells[0].expect("every row has a num cell");
    let mops = 1000.0 / s.mean;
    println!("{:<12}{:>9.2}{:>9.2}{:>9.2}{:>9.2}{:>9.2}{mops:>9.1}", row.name, s.mean, s.median, s.stddev, s.min, s.max);
  }

  println!("\nComparison: mean / median nanoseconds per operation\n");
  println!("{:<12}{}", "", TYPES.map(|t| format!("{t:>17}")).concat());
  for row in &rows {
    let cell = |s: &Option<Stats>| match s {
      Some(s) => format!("{:>9.2} /{:>6.2}", s.mean, s.median),
      None => format!("{:>17}", "-"),
    };
    println!("{:<12}{}", row.name, row.cells.each_ref().map(cell).concat());
  }
}

