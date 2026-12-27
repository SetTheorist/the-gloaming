
////////////////////////////////////////////////////////////////////////////////

// The SplitMix64 output function (Stafford's "Mix13"): a bijection on `u64` that spreads every input bit over every output bit.
pub const fn mix64(mut z: u64) -> u64 {
  z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
  z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
  z ^ (z >> 31)
}

// The SplitMix64 increment (the golden ratio times 2^64, made odd).
pub const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

// One step of SplitMix64: advances `state` and returns the next output.
pub const fn splitmix64(state: &mut u64) -> u64 {
  *state = state.wrapping_add(GOLDEN_GAMMA);
  mix64(*state)
}
////////////////////////////////////////////////////////////////////////////////

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Key(u64);
impl Key {
  // The root of every key tree
  pub const ROOT: Key = Key(0);
  pub const fn from_raw(raw: u64) -> Self { Key(raw) }
  pub const fn raw(self) -> u64 { self.0 }
  // The key one label below
  pub fn child(self, part: impl Part) -> Key { Key(mix64(self.0 ^ mix64(part.part_hash()))) }
  // A fresh generator for this stream
  pub fn rng(self) -> Rng { Rng::new(self) }

  // hash
  fn fnv1a(tag:u8, bytes:&[u8]) -> u64 {
    const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
    let mut h = FNV_OFFSET;
    for &b in std::iter::once(&tag).chain(bytes) {
      h ^= b as u64;
      h = h.wrapping_mul(FNV_PRIME);
    }
    h
  }
}
pub trait Part { fn part_hash(&self) -> u64; }
impl<T:Part+?Sized> Part for &T { fn part_hash(&self) -> u64 { (**self).part_hash() } }
impl Part for String { fn part_hash(&self) -> u64 { self.as_str().part_hash() } }
impl Part for str { fn part_hash(&self) -> u64 { Key::fnv1a(b's', self.as_bytes()) } }
// Integers of every width hash alike: tag `b'n'`, then the value as 16 little-endian bytes of an `i128`
macro_rules! int_part { ($($t:ty)*) => {$( impl Part for $t { fn part_hash(&self) -> u64 { Key::fnv1a(b'n', &(*self as i128).to_le_bytes()) } })*}; }
int_part!(i8 i16 i32 i64 u8 u16 u32 u64);

////////////////////////////////////////////////////////////////////////////////

// based on Xoshiro256++
#[derive(Clone,PartialEq,Eq,Hash)]
pub struct Rng { s: [u64; 4] }

impl std::fmt::Debug for Rng {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let [a, b, c, d] = self.s;
    write!(f, "Rng({a:016x}:{b:016x}:{c:016x}:{d:016x})")
  }
}

impl Rng {
  pub fn new(key:Key) -> Self {
    let mut x = key.raw();
    Rng { s:[ splitmix64(&mut x), splitmix64(&mut x), splitmix64(&mut x), splitmix64(&mut x) ] }
  }
  // can't have all-zeros
  pub fn from_state(s: [u64; 4]) -> Option<Self> { (s!=[0;4]).then_some(Rng{s}) }
  pub fn state(&self) -> [u64; 4] { self.s }
}


// most basic generation
impl Rng {
  pub fn next_u32(&mut self) -> u32 { (self.next_u64() >> 32) as u32 }
  pub fn next_u64(&mut self) -> u64 {
    let s = &mut self.s;
    let result = s[0].wrapping_add(s[3]).rotate_left(23).wrapping_add(s[0]);
    let t = s[1] << 17;
    s[2] ^= s[0]; s[3] ^= s[1];
    s[1] ^= s[2]; s[0] ^= s[3];
    s[2] ^= t;
    s[3] = s[3].rotate_left(45);
    result
  }

  // bounded generation - Lemire's method
  // returns unbiased result in 0..n
  pub fn below_u32(&mut self, n: u32) -> u32 {
    if n==0 {return 0;} //assert!(n > 0, "below_u32(0)");
    let mut m = self.next_u32() as u64 * n as u64;
    if (m as u32) < n {
      let threshold = n.wrapping_neg() % n; // 2^32 mod n
      while (m as u32) < threshold {
        m = self.next_u32() as u64 * n as u64;
      }
    }
    (m >> 32) as u32
  }
  // returns unbiased result in 0..n
  pub fn below_u64(&mut self, n: u64) -> u64 {
    if n==0 {return 0; } //assert!(n > 0, "below_u64(0)");
    let mut m = self.next_u64() as u128 * n as u128;
    if (m as u64) < n {
      let threshold = n.wrapping_neg() % n; // 2^64 mod n
      while (m as u64) < threshold {
        m = self.next_u64() as u128 * n as u128;
      }
    }
    (m >> 64) as u64
  }
  // Uniform in `lo..=hi`: `lo + below_u32(hi - lo + 1)`, or one `next_u32` for the whole range of `i32`.
  pub fn range_i32(&mut self, lo: i32, hi: i32) -> i32 {
    if hi<lo {return lo;} //assert!(lo <= hi, "range_i32({lo}, {hi})");
    let span = hi.wrapping_sub(lo) as u32; // hi - lo, which fits in u32
    let offset = if span == u32::MAX { self.next_u32() } else { self.below_u32(span + 1) };
    lo.wrapping_add(offset as i32)
  }
  // Uniform in `lo..=hi`: `lo + below_u64(hi - lo + 1)`, or one `next_u64` for the whole range of `i64`.
  pub fn range_i64(&mut self, lo: i64, hi: i64) -> i64 {
    if hi<lo {return lo;} //assert!(lo <= hi, "range_i64({lo}, {hi})");
    let span = hi.wrapping_sub(lo) as u64;
    let offset = if span == u64::MAX { self.next_u64() } else { self.below_u64(span + 1) };
    lo.wrapping_add(offset as i64)
  }
}

// chances
impl Rng {
  // coin-flip
  pub fn coin(&mut self) -> bool { self.below_u32(2)<1 }
  // num/den chance
  pub fn chance(&mut self, num:u32, den:u32) -> bool { self.below_u32(den)<num }
  // probability p%
  pub fn percent(&mut self, p:u32) -> bool { self.below_u32(100)<p }
}

// fixed-point
const SCALE: i64 = 6_000_000;
impl Rng {
  // uniform in [0,1)
  //pub fn uniform(&mut self) -> fix { fix::from_raw(self.uniform_raw()) }
  pub fn uniform_raw(&mut self) -> i64 { self.below_u32(SCALE as u32) as i64 }
  //uniform in [lo,hi)
  //pub fn range(&mut self, lo:fix, hi:fix) -> fix { fix::from_raw(self.range_raw(lo.raw(), hi.raw())) }
  pub fn range_raw(&mut self, lo:i64, hi:i64) -> i64 { lo.wrapping_add(self.below_u64(hi.wrapping_sub(lo) as u64) as i64) }
  // probability p
  //pub fn prob(&mut self, p:fix) -> bool { self.uniform()<p }
  pub fn prob_raw(&mut self, p:i64) -> bool { self.uniform_raw()<p }
}

////////////////////////////////////////////////////////////////////////////////

#[inline]
fn to_u32(x:usize) -> u32 { x.min(u32::MAX as usize) as u32 }

impl Rng {
  // TODO: choose(k of n unordered)

  pub fn index(&mut self, len:usize) -> usize {
    self.below_u32(to_u32(len)) as usize
  }
  // one element of xs chosen uniformly
  pub fn pick<'a,T>(&mut self, xs:&'a[T]) -> Option<&'a T> {
    if xs.is_empty() { None } else { Some(&xs[self.index(xs.len())]) }
  }
  pub fn shuffle<T>(&mut self, xs:&mut[T]) {
    self.partial_shuffle(xs, xs.len())
  }
  // shuffle xs[0..k]
  pub fn partial_shuffle<T>(&mut self, xs:&mut[T], k:usize) {
    let n = to_u32(xs.len());
    let steps = to_u32(k.min(xs.len())).min(n.saturating_sub(1));
    for i in 0..steps {
      let j = i + self.below_u32(n-i);
      xs.swap(i as usize, j as usize);
    }
  }
  // k distinct values from 0..n in random order
  pub fn sample_indices(&mut self, n:u32, k:u32) -> Vec<u32> {
    let mut xs: Vec<u32> = (0..n).collect();
    self.partial_shuffle(&mut xs, k as usize);
    xs.truncate(k as usize);
    xs
  }
  // An index chosen with probability `weights[i] / total`.
  // A zero weight is never chosen.
  pub fn weighted_index(&mut self, weights: &[u32]) -> Option<usize> {
    self.weighted_by(weights.iter().copied())
  }
  // An element chosen with probability proportional to `weight(element)`
  pub fn weighted_pick<'a, T>(&mut self, xs: &'a [T], weight: impl Fn(&T) -> u32) -> Option<&'a T> {
    self.weighted_by(xs.iter().map(&weight)).map(|i| &xs[i])
  }
  fn weighted_by(&mut self, weights: impl Iterator<Item = u32>+Clone) -> Option<usize> {
    let total: u64 = weights.clone().map(u64::from).sum();
    if total == 0 { return None; }
    let mut r = self.below_u64(total);
    for (i, w) in weights.enumerate() {
      if r < w as u64 { return Some(i); }
      r -= w as u64;
    }
    unreachable!("r < total")
  }
}

////////////////////////////////////////////////////////////////////////////////

const NORMAL_MAX_RAW: i64 = TAIL[255] as i64;
// `n / d` rounded to the nearest integer, ties away from zero, for an even `d > 0`.
fn round_div(n: i128, d: i128) -> i128 {
  // Integer division truncates toward zero, so adding half of `d` away from zero rounds.
  (n + if n < 0 { -d / 2 } else { d / 2 }) / d
}

// Approximate standard normal from 64 random bits, in raw units (mean 0,standard deviation `SCALE`])
// Bit 63 is the sign.
// The next 8 bits pick one of 256 equally likely segments of the half-normal distribution, and the 32 bits after them a place within it.
// The last segment is split in 256 again by the 8 bits that follow, and the last of those gives [`NORMAL_MAX_RAW`].
// So with the sign bit fixed, the value is monotonic in the other 63 bits.
pub const fn normal_raw_from_bits(bits: u64) -> i64 {
  let negative = bits >> 63 == 1;
  let mut u = bits << 1;
  let mut table = &BODY;
  let mut i = (u >> 56) as usize;
  if i == 255 {
    table = &TAIL;
    u <<= 8;
    i = (u >> 56) as usize;
  }
  let z = if i == 255 {
    TAIL[255] as i64
  } else {
    let f = (u >> 24) & 0xFFFF_FFFF;
    let width = (table[i + 1] - table[i]) as u64; // below 2^21, so the product fits
    table[i] as i64 + ((width * f) >> 32) as i64
  };
  if negative { -z } else { z }
}

// The level at which the mean of [`Rng::angband_m`] reaches its `max`.
const M_LEVELS: u32 = 128;

impl Rng {
  // An approximate standard normal value: mean 0, standard deviation 1, and never beyond +/-NORMAL_MAX_RAW/SCALE.
  //pub fn normal(&mut self) -> fix {
  //  fix::from_raw(normal_raw_from_bits(self.next_u64()))
  //}
  // An approximate standard normal value in raw units: mean 0, standard deviation SCALE, and never beyond +/-NORMAL_MAX_RAW.
  pub fn normal_raw(&mut self) -> i64 {
    normal_raw_from_bits(self.next_u64())
  }
  // An approximate normal with mean m, standard deviation sd
  //pub fn normal_ms(&mut self, m:fix, sd:fix) -> fix {
  //  self.normal()*sd + m
  //}
  // Angband's M<max>:
  // integer in 0..=max roughly normal
  // with mean of max*level/128 and stddev max/4
  //pub fn angband_m(&mut self, max:u32, level:u32) -> i32 {
  //  let m = fix::from(max as i32)*level.min(M_LEVELS) as i32/M_LEVELS as i32;
  //  let sd = fix::from(max as i32)/4;
  //  self.normal_ms(m,sd).round().clamp(fix::ZERO,fix::from(max as i32)).to_i32()
  //}
}

////////////////////////////////////////////////////////////////////////////////
// The tables below are made by `tools/normal_table.py --rust`. `quantile(p)` is the z with
// P(Z <= z) = p for a standard normal Z.

// `round(SCALE * quantile(1/2 + i/512))`: the half-normal quantiles at `i/256`.
#[rustfmt::skip]
const BODY: [u32; 256] = [
  0, 29375, 58750, 88127, 117506, 146887, 176273, 205662,
  235057, 264457, 293863, 323276, 352698, 382127, 411566, 441015,
  470474, 499945, 529428, 558924, 588433, 617956, 647495, 677049,
  706619, 736207, 765813, 795437, 825080, 854744, 884429, 914135,
  943864, 973616, 1003392, 1033193, 1063019, 1092871, 1122751, 1152658,
  1182595, 1212560, 1242556, 1272583, 1302642, 1332733, 1362858, 1393018,
  1423213, 1453444, 1483711, 1514017, 1544361, 1574745, 1605169, 1635635,
  1666143, 1696694, 1727289, 1757929, 1788614, 1819347, 1850128, 1880957,
  1911836, 1942766, 1973747, 2004782, 2035870, 2067012, 2098211, 2129466,
  2160779, 2192152, 2223584, 2255077, 2286633, 2318252, 2349935, 2381684,
  2413500, 2445384, 2477338, 2509361, 2541457, 2573625, 2605867, 2638185,
  2670579, 2703052, 2735603, 2768236, 2800951, 2833749, 2866632, 2899601,
  2932658, 2965805, 2999042, 3032372, 3065795, 3099314, 3132929, 3166644,
  3200458, 3234375, 3268395, 3302521, 3336754, 3371095, 3405548, 3440113,
  3474793, 3509589, 3544504, 3579539, 3614697, 3649979, 3685388, 3720925,
  3756594, 3792396, 3828333, 3864409, 3900624, 3936983, 3973486, 4010137,
  4046939, 4083893, 4121002, 4158271, 4195700, 4233293, 4271053, 4308983,
  4347086, 4385365, 4423824, 4462465, 4501292, 4540309, 4579518, 4618924,
  4658531, 4698341, 4738359, 4778589, 4819035, 4859702, 4900592, 4941712,
  4983065, 5024656, 5066490, 5108572, 5150907, 5193499, 5236355, 5279480,
  5322879, 5366559, 5410525, 5454783, 5499340, 5544202, 5589377, 5634871,
  5680691, 5726844, 5773339, 5820183, 5867385, 5914953, 5962895, 6011222,
  6059941, 6109063, 6158598, 6208557, 6258950, 6309788, 6361083, 6412847,
  6465093, 6517834, 6571084, 6624856, 6679166, 6734028, 6789459, 6845476,
  6902096, 6959338, 7017220, 7075762, 7134986, 7194914, 7255567, 7316972,
  7379153, 7442136, 7505950, 7570625, 7636192, 7702683, 7770134, 7838582,
  7908065, 7978626, 8050307, 8123156, 8197223, 8272560, 8349225, 8427277,
  8506783, 8587811, 8670435, 8754738, 8840805, 8928731, 9018618, 9110575,
  9204723, 9301194, 9400132, 9501693, 9606052, 9713401, 9823952, 9937943,
  10055638, 10177335, 10303369, 10434120, 10570022, 10711575, 10859353, 11014029,
  11176391, 11347375, 11528105, 11719942, 11924567, 12144082, 12381167, 12639325,
  12923248, 13239451, 13597361, 14011398, 14505354, 15123013, 15960405, 17313809,
];
// `round(SCALE * quantile(1 - (256 - j)/131072))`: the last segment of `BODY`, split again.
#[rustfmt::skip]
const TAIL: [u32; 256] = [
  17313809, 17321200, 17328617, 17336060, 17343530, 17351027, 17358551, 17366103,
  17373682, 17381289, 17388924, 17396587, 17404279, 17412000, 17419749, 17427528,
  17435336, 17443174, 17451041, 17458939, 17466867, 17474826, 17482815, 17490836,
  17498888, 17506972, 17515087, 17523235, 17531415, 17539628, 17547874, 17556153,
  17564466, 17572813, 17581193, 17589609, 17598058, 17606543, 17615064, 17623620,
  17632212, 17640840, 17649505, 17658207, 17666946, 17675723, 17684538, 17693391,
  17702283, 17711214, 17720184, 17729194, 17738245, 17747335, 17756467, 17765640,
  17774855, 17784112, 17793411, 17802754, 17812139, 17821569, 17831042, 17840561,
  17850124, 17859733, 17869389, 17879090, 17888839, 17898635, 17908479, 17918371,
  17928312, 17938303, 17948344, 17958435, 17968578, 17978772, 17989018, 17999317,
  18009669, 18020075, 18030536, 18041051, 18051623, 18062250, 18072935, 18083677,
  18094478, 18105337, 18116256, 18127236, 18138276, 18149379, 18160544, 18171772,
  18183064, 18194420, 18205843, 18217331, 18228887, 18240511, 18252204, 18263967,
  18275800, 18287704, 18299681, 18311732, 18323857, 18336057, 18348333, 18360687,
  18373119, 18385630, 18398222, 18410895, 18423651, 18436491, 18449416, 18462427,
  18475525, 18488712, 18501989, 18515358, 18528818, 18542373, 18556023, 18569770,
  18583614, 18597559, 18611605, 18625753, 18640006, 18654365, 18668831, 18683407,
  18698094, 18712893, 18727808, 18742839, 18757989, 18773259, 18788651, 18804169,
  18819813, 18835586, 18851491, 18867529, 18883703, 18900015, 18916469, 18933065,
  18949808, 18966700, 18983744, 19000942, 19018297, 19035813, 19053493, 19071340,
  19089358, 19107549, 19125917, 19144467, 19163201, 19182124, 19201240, 19220552,
  19240066, 19259786, 19279715, 19299860, 19320225, 19340815, 19361635, 19382691,
  19403988, 19425533, 19447331, 19469388, 19491712, 19514310, 19537187, 19560352,
  19583813, 19607576, 19631651, 19656047, 19680772, 19705835, 19731248, 19757019,
  19783160, 19809682, 19836597, 19863917, 19891655, 19919825, 19948441, 19977518,
  20007072, 20037119, 20067678, 20098766, 20130403, 20162610, 20195409, 20228823,
  20262875, 20297594, 20333005, 20369140, 20406028, 20443705, 20482205, 20521567,
  20561833, 20603047, 20645257, 20688513, 20732873, 20778395, 20825146, 20873197,
  20922625, 20973514, 21025959, 21080061, 21135934, 21193701, 21253503, 21315494,
  21379846, 21446757, 21516446, 21589164, 21665199, 21744880, 21828592, 21916781,
  22009976, 22108803, 22214019, 22326544, 22447515, 22578362, 22720917, 22877579,
  23051584, 23247442, 23471718, 23734518, 24052636, 24457239, 25017416, 25949514,
];

