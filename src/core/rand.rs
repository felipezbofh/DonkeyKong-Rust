use std::time::{SystemTime, UNIX_EPOCH};

pub const XORWOW_STATE_SIZE: usize = 6;
pub type XorwowState = [u32; XORWOW_STATE_SIZE];

pub const DEFAULT_SEED: XorwowState = [
    123456789, 975312468, 815652528, 175906542, 0, 0,
];

/// Marsaglia's xorwow PRNG matching the C++ `rnd::xorwow` engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Xorwow {
    state: XorwowState,
}

impl Default for Xorwow {
    fn default() -> Self {
        Self { state: DEFAULT_SEED }
    }
}

impl Xorwow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_system_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        let mut x = nanos ^ 0x243f_6a88_85a3_08d3;
        let mut next_u32 = || {
            x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            ((z ^ (z >> 31)) >> 32) as u32
        };
        let seeds = [
            next_u32(),
            next_u32(),
            next_u32(),
            next_u32(),
            next_u32(),
            0,
        ];
        let mut rng = Self::default();
        rng.seed_state(seeds);
        rng
    }

    pub fn from_seed(seed: u32) -> Self {
        let mut rng = Self::default();
        rng.seed(seed);
        rng
    }

    pub fn from_state(seeds: XorwowState) -> Self {
        let mut rng = Self::default();
        rng.seed_state(seeds);
        rng
    }

    pub fn seed_default(&mut self) {
        self.state = DEFAULT_SEED;
    }

    pub fn seed(&mut self, seed: u32) {
        self.state = DEFAULT_SEED;
        self.state[XORWOW_STATE_SIZE - 2] = seed;
    }

    pub fn seed_state(&mut self, seeds: XorwowState) {
        for i in 0..XORWOW_STATE_SIZE {
            self.state[i] = if seeds[i] != 0 {
                seeds[i]
            } else {
                DEFAULT_SEED[i]
            };
        }
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut t = self.state[4];
        let s = self.state[0];
        self.state[4] = self.state[3];
        self.state[3] = self.state[2];
        self.state[2] = self.state[1];
        self.state[1] = s;
        t ^= t >> 2;
        t ^= t << 1;
        t ^= s ^ (s << 4);
        self.state[0] = t;
        self.state[5] = self.state[5].wrapping_add(362437);
        t.wrapping_add(self.state[5])
    }

    pub fn discard(&mut self, z: u64) {
        for _ in 0..z {
            self.next_u32();
        }
    }

    pub fn get_state(&self) -> &XorwowState {
        &self.state
    }

    pub fn set_state(&mut self, state: XorwowState) {
        self.state = state;
    }

    /// Returns a random signed integer uniformly distributed on the closed interval `[lo, hi]`.
    pub fn uniform_i32(&mut self, lo: i32, hi: i32) -> i32 {
        assert!(lo <= hi);
        let span = (hi as i64 - lo as i64) as u64 + 1;
        let offset = self.uniform_below_u64(span);
        (lo as i64 + offset as i64) as i32
    }

    /// Returns a random unsigned integer uniformly distributed on the closed interval `[lo, hi]`.
    pub fn uniform_u32(&mut self, lo: u32, hi: u32) -> u32 {
        assert!(lo <= hi);
        let span = (hi as u64 - lo as u64) + 1;
        lo + self.uniform_below_u64(span) as u32
    }

    /// Returns a random `usize` uniformly distributed on the closed interval `[lo, hi]`.
    pub fn uniform_usize(&mut self, lo: usize, hi: usize) -> usize {
        assert!(lo <= hi);
        let span = (hi - lo) as u64 + 1;
        lo + self.uniform_below_u64(span) as usize
    }

    /// Returns a random `f64` uniformly distributed on `[lo, hi)`.
    pub fn uniform_f64(&mut self, lo: f64, hi: f64) -> f64 {
        assert!(lo < hi);
        let hi_bits = (self.next_u32() as u64) << 21;
        let lo_bits = (self.next_u32() >> 11) as u64;
        let unit = ((hi_bits | lo_bits) as f64) / ((1u64 << 53) as f64);
        lo + unit * (hi - lo)
    }

    fn uniform_below_u64(&mut self, span: u64) -> u64 {
        if span <= 1 {
            return 0;
        }
        if span <= u32::MAX as u64 + 1 {
            let range = span;
            if range == (1u64 << 32) {
                return self.next_u32() as u64;
            }
            let r32 = range as u32;
            let limit = u32::MAX - (u32::MAX % r32);
            loop {
                let v = self.next_u32();
                if v < limit {
                    return (v % r32) as u64;
                }
            }
        } else {
            let limit = u64::MAX - (u64::MAX % span);
            loop {
                let v = ((self.next_u32() as u64) << 32) | (self.next_u32() as u64);
                if v < limit {
                    return v % span;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xorwow_ranges_and_determinism() {
        let mut a = Xorwow::from_seed(42);
        let mut b = Xorwow::from_seed(42);
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
            let v = a.uniform_i32(-5, 5);
            assert!((-5..=5).contains(&v));
            let u = b.uniform_u32(1, 3);
            assert!((1..=3).contains(&u));
        }
    }
}
