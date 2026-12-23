//! Le générateur sfc32 de `mkrng` : 128 bits d'état, 12 tirages de chauffe.

use super::fmix::fmix32;
use super::seed::Seed;

const TWO_32: f64 = 4_294_967_296.0;

/// Un flux de nombres de 0 (inclus) à 1 (exclu), identique à `mkrng(seed)` du JavaScript.
#[derive(Clone, Debug)]
pub struct Rng {
    a: u32,
    b: u32,
    c: u32,
    d: u32,
}

impl Rng {
    /// Le flux de cette graine.
    #[must_use]
    pub fn new(seed: Seed) -> Self {
        let (lo, hi) = seed.words();
        let mut rng = Self {
            a: fmix32(lo ^ 0x9e37_79b9),
            b: fmix32(hi ^ 0x85eb_ca6b),
            c: fmix32(lo.wrapping_add(hi) ^ 0xc2b2_ae35),
            d: 1,
        };
        for _ in 0..12 {
            rng.next_u32();
        }
        rng
    }

    /// Le mot suivant, sur 32 bits.
    pub fn next_u32(&mut self) -> u32 {
        let t = self.a.wrapping_add(self.b).wrapping_add(self.d);
        self.d = self.d.wrapping_add(1);
        self.a = self.b ^ (self.b >> 9);
        self.b = self.c.wrapping_add(self.c << 3);
        self.c = self.c.rotate_left(21).wrapping_add(t);
        t
    }

    /// Le nombre suivant, de 0 (inclus) à 1 (exclu) : `rng()` du JavaScript.
    pub fn next_f64(&mut self) -> f64 {
        f64::from(self.next_u32()) / TWO_32
    }
}

#[cfg(test)]
mod tests {
    use super::{Rng, Seed};

    fn seed(value: u64) -> Seed {
        Seed::new(value).unwrap_or_else(|| unreachable!())
    }

    #[test]
    fn same_seed_same_stream() {
        let (mut a, mut b) = (Rng::new(seed(118_743)), Rng::new(seed(118_743)));
        for _ in 0..100 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn matches_javascript() {
        // mkrng(118743) puis trois tirages, et mkrng(2^53 - 1) puis un tirage, calculés avec src/utils/prng.js.
        let mut rng = Rng::new(seed(118_743));
        assert_eq!(rng.next_f64(), 0.349_050_191_696_733_24);
        assert_eq!(rng.next_f64(), 0.845_810_662_023_723_1);
        assert_eq!(rng.next_f64(), 0.330_633_794_888_854);
        assert_eq!(
            Rng::new(seed(super::super::SEED_MAX)).next_f64(),
            0.535_700_544_016_435_7
        );
    }

    #[test]
    fn values_stay_in_unit_interval() {
        let mut rng = Rng::new(seed(7));
        for _ in 0..1000 {
            let x = rng.next_f64();
            assert!((0.0..1.0).contains(&x));
        }
    }
}
