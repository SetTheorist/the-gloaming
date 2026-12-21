use num::Num;
use std::hint::black_box;
use std::time::Instant;

const OPS: usize = 1000; // operations per sample
const SAMPLES: usize = 500;
const WARMUP: usize = 50;

const TYPES: [&str; 5] = ["Num", "i64", "i32", "f64", "f32"];

fn main() {
}
