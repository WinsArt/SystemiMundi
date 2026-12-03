//! Deterministic random numbers.
//!
//! [`Mulberry32`] is a bit-exact port of the generator used in the JavaScript prototype
//! (`reference/engine.js`). It only uses 32-bit integer arithmetic, so it produces identical
//! sequences on every platform, including WebAssembly.
//!
//! New modules should not seed generators by hand. They get an independent stream from
//! [`stream_seed`], derived from the scenario seed and a label. Adding or removing a module
//! therefore never changes the random numbers another module sees.

/// Mulberry32 generator (public domain algorithm by Tommy Ettinger).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mulberry32 {
    state: u32,
}

impl Mulberry32 {
    pub fn new(seed: u32) -> Self {
        Mulberry32 { state: seed }
    }

    /// Seeds like the prototype does with `seed >>> 0` (JavaScript `ToUint32`).
    ///
    /// Matches JavaScript for every integer seed below 2^53, i.e. every seed the prototype
    /// can represent exactly.
    pub fn from_js_seed(seed: u64) -> Self {
        Mulberry32::new(seed as u32)
    }

    pub fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x6D2B_79F5);
        let a = self.state;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        // JavaScript: t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t   ('+' binds before '^')
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        t ^ (t >> 14)
    }

    /// Uniform number in [0, 1), exactly as the prototype computes it.
    pub fn next_f64(&mut self) -> f64 {
        f64::from(self.next_u32()) / 4_294_967_296.0
    }
}

/// Derives an independent 32-bit seed from the scenario seed and a stream label,
/// e.g. `stream_seed(seed, "population/migration")`.
///
/// The algorithm (FNV-1a over the label, mixed with the seed by SplitMix64) is part of the
/// reproducibility contract: changing it changes every result. Do not modify it.
pub fn stream_seed(master_seed: u64, label: &str) -> u32 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in label.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut z = (master_seed ^ hash).wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    (z >> 32) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_differ_by_label_and_seed() {
        assert_ne!(stream_seed(1, "a"), stream_seed(1, "b"));
        assert_ne!(stream_seed(1, "a"), stream_seed(2, "a"));
        assert_eq!(stream_seed(1, "a"), stream_seed(1, "a"));
    }

    #[test]
    fn stream_seed_is_frozen() {
        // Guards the reproducibility contract: these values must never change.
        let frozen = [stream_seed(1, "water"), stream_seed(42, "population/births")];
        assert_eq!(frozen, [1_046_346_082, 2_403_900_009]);
    }
}
