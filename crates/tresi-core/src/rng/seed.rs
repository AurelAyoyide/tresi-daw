//! Les graines : des entiers de 0 à 2^53 − 1 (les entiers sûrs du JavaScript), et leur dérivation par un sel.

use super::fmix::fmix32;

/// La plus grande graine : 2^53 − 1 (`Number.MAX_SAFE_INTEGER`).
pub const SEED_MAX: u64 = (1 << 53) - 1;

/// Une graine valide, de 0 à [`SEED_MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seed(u64);

impl Seed {
    /// La graine `value`, ou `None` si elle dépasse [`SEED_MAX`].
    #[must_use]
    pub const fn new(value: u64) -> Option<Self> {
        if value <= SEED_MAX { Some(Self(value)) } else { None }
    }

    /// La valeur entière de la graine.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Les mots de 32 bits bas et haut (`seedWords` du JavaScript, pour une graine déjà valide).
    #[must_use]
    pub(crate) const fn words(self) -> (u32, u32) {
        (self.0 as u32, (self.0 >> 32) as u32)
    }
}

/// Dérive une graine de 53 bits d'une graine et d'un sel, sans perdre les bits hauts (`mixSeed`).
#[must_use]
pub const fn mix_seed(seed: Seed, salt: u32) -> Seed {
    let (lo, hi) = seed.words();
    let s = fmix32(salt ^ 0x632b_e5ab);
    let a = fmix32(lo ^ fmix32(hi ^ s));
    let b = fmix32(hi ^ fmix32(a ^ s ^ 0x9e37_79b9));
    Seed((((b & 0x1f_ffff) as u64) << 32) | a as u64)
}

#[cfg(test)]
mod tests {
    use super::{SEED_MAX, Seed, mix_seed};

    #[test]
    fn bounds() {
        assert!(Seed::new(0).is_some());
        assert!(Seed::new(SEED_MAX).is_some());
        assert!(Seed::new(SEED_MAX + 1).is_none());
    }

    #[test]
    fn words_split_the_seed() {
        let seed = Seed::new(0x1_2345_6789).unwrap_or_else(|| unreachable!());
        assert_eq!(seed.words(), (0x2345_6789, 1));
    }

    #[test]
    fn matches_javascript() {
        // mixSeed(118743, 0x51) et mixSeed(2^53 - 1, 0x4b54 ^ 0x3300), calculés avec src/utils/prng.js.
        let seed = |v| Seed::new(v).unwrap_or_else(|| unreachable!());
        assert_eq!(mix_seed(seed(118_743), 0x51).get(), 2_287_552_294_780_938);
        assert_eq!(mix_seed(seed(SEED_MAX), 0x4b54 ^ 0x3300).get(), 7_894_477_986_235_633);
    }

    #[test]
    fn mixed_seed_stays_in_range() {
        for value in [0, 1, 42, u64::from(u32::MAX), SEED_MAX] {
            let seed = Seed::new(value).unwrap_or_else(|| unreachable!());
            for salt in [0, 0x51, 0x4b54 ^ 0x3300, u32::MAX] {
                assert!(mix_seed(seed, salt).get() <= SEED_MAX);
            }
        }
    }
}
