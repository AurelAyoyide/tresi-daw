//! La fonction de mélange de murmur3 (`fmix32`), une bijection sur 32 bits.

/// `fmix32` de murmur3, comme `fmix32` dans `src/utils/prng.js`.
#[must_use]
pub(crate) const fn fmix32(mut h: u32) -> u32 {
    h = (h ^ (h >> 16)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

#[cfg(test)]
mod tests {
    use super::fmix32;

    #[test]
    fn zero_stays_zero() {
        assert_eq!(fmix32(0), 0);
    }

    #[test]
    fn known_values() {
        // Valeurs calculées avec le JavaScript : fmix32(1), fmix32(0x632be5ab), fmix32(0xffffffff).
        assert_eq!(fmix32(1), 0x514e_28b7);
        assert_eq!(fmix32(0xffff_ffff), 0x81f1_6f39);
    }
}
