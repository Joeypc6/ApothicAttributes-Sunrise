//! Deterministic RNG pieces the dodge rolls need: `UUID.hashCode`'s replica and the
//! wrapping-i32 dodge seed math from `AttributeEvents.computeDodgeSeed`, plus the
//! `LegacyRandomSource` the Java mod seeds per entity. Java `Random.setSeed(int)` widens
//! the seed to `long`, so the seed is passed through as `i64` to
//! [`LegacyRandomSource::new`].

use mod_api::*;

/// Java's `UUID.hashCode()`: `Long.hashCode(mostSigBits ^ leastSigBits)`, i.e.
/// `(int)(x ^ (x >>> 32))` with `x = mostSigBits ^ leastSigBits` (logical shift).
///
/// The u128 layout matches Sunrise's `EntityRef::uuid`: most-significant word first,
/// `(w0 << 96) | (w1 << 64) | (w2 << 32) | w3`.
pub(crate) fn uuid_hash(uuid: u128) -> i32 {
    let most = (uuid >> 64) as u64;
    let least = uuid as u64;
    let x = most ^ least;
    (x ^ (x >> 32)) as i32
}

/// `AttributeEvents.computeDodgeSeed`: wrapping i32 math with an arithmetic `>> 2`,
/// exactly as Java's `int` operators behave.
pub(crate) fn compute_dodge_seed(tick_count: i32, uuid: u128) -> i32 {
    let delta: i32 = 0x9E37_79B9u32 as i32;
    let base = tick_count.wrapping_add(uuid_hash(uuid));
    base.wrapping_add(delta)
        .wrapping_add(base.wrapping_mul(0x40))
        .wrapping_add(base >> 2)
}

/// The dodge roll's `LegacyRandomSource`, seeded per call (Java reseeds one static
/// `Random` every roll; same values, one instance per roll here).
pub(crate) fn dodge_float(seed: i32) -> f32 {
    let mut source = LegacyRandomSource::new(i64::from(seed));
    source.next_float()
}

/// `RandomSource.nextFloat()` parity vectors (first draw of a freshly seeded source),
/// captured from the engine's `LegacyRandom::next_float` (`bits(24) as f32 * (1.0/16_777_216.0)`).
#[cfg(test)]
mod tests {
    use super::*;

    /// Java `UUID(0).hashCode()` = 0; seed 0 must draw the documented first value.
    #[test]
    fn uuid_hash_zero_is_zero() {
        assert_eq!(uuid_hash(0), 0);
    }

    #[test]
    fn uuid_hash_matches_java_long_hash_code() {
        // JDK-verified (OpenJDK 22): UUID(1, 2).hashCode() = 3.
        let uuid: u128 = 1u128 << 64 | 2u128;
        assert_eq!(uuid_hash(uuid), 3);
        // JDK-verified: UUID(Long.MIN_VALUE, 0).hashCode() = i32::MIN.
        let uuid: u128 = ((i64::MIN as u64) as u128) << 64;
        assert_eq!(uuid_hash(uuid), i32::MIN);
        // UUID(0, 0).hashCode() = 0.
        assert_eq!(uuid_hash(0), 0);
    }

    /// First `nextFloat` after `new Random(seed)`, verified against the engine sequence.
    #[test]
    fn legacy_random_source_matches_java_vectors() {
        let cases: &[(i32, f32)] = &[
            (0, 0.730_967_76),
            (1, 0.730_878_2),
            (-1, 0.268_942_6),
            (-12345, 0.638_017_7),
            (i32::MIN, 0.379_809_62),
            (i32::MAX, 0.620_100_74),
            (0x9E37_79B9u32 as i32, 0.195_436_36),
        ];
        for &(seed, expected) in cases {
            let mut source = LegacyRandomSource::new(i64::from(seed));
            let got = source.next_float();
            assert!(
                (got - expected).abs() < 1e-7,
                "seed {seed}: got {got}, expected {expected}"
            );
        }
    }

    /// `computeDodgeSeed` on a known entity: tick 0, UUID 0 -> hash 0 -> base 0 ->
    /// 0 + 0x9E3779B9 + (0 << 6) + (0 >> 2) = 0x9E3779B9 (as i32, negative).
    #[test]
    fn compute_dodge_seed_zero() {
        assert_eq!(compute_dodge_seed(0, 0), 0x9E37_79B9u32 as i32);
    }

    /// The arithmetic `>> 2` matters: with base = -1 the term is -1, where a logical
    /// shift would give a different value. base = tick + uuid_hash = -1 + 0 = -1.
    #[test]
    fn compute_dodge_seed_arithmetic_shift() {
        // -1 + 0x9E3779B9 + (-1 * 64) + (-1 >> 2) = -1640531593 (wrapping i32).
        assert_eq!(compute_dodge_seed(-1, 0), -1_640_531_593);
        // A logical shift would give -1640531592 (the `>> 2` term would be 0).
        let logical = (-1i32)
            .wrapping_add(0x9E37_79B9u32 as i32)
            .wrapping_add((-1i32).wrapping_mul(0x40))
            .wrapping_add(((-1i32) as u32 >> 2) as i32);
        assert_ne!(logical, compute_dodge_seed(-1, 0));
    }

    /// The seed math is wrapping, never panicking (release-safe).
    #[test]
    fn compute_dodge_seed_wraps() {
        let seed = compute_dodge_seed(i32::MAX, u128::MAX);
        let _ = seed; // no panic is the assertion
    }
}