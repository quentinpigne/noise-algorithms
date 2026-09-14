//! Numeric constants shared by the noise algorithms.
//!
//! Mirrors `packages/typescript/src/utils/constants.ts` and the `_UNIT` of the
//! Python Perlin modules. See the root `CLAUDE.md` for the cross-language
//! invariant these values are part of.

/// 1/√2 — a diagonal gradient component, keeping 2D and 3D gradient vectors
/// unit-length.
///
/// # Why a literal rather than `1.0 / 2f64.sqrt()`
///
/// `f64::sqrt` is not callable in a `const` context, so the expression the
/// TypeScript and Python packages use cannot be written as a `const` here. A
/// plain function would work — LLVM folds the `sqrt` away in release builds —
/// but then the gradient tables could not be `const` either, since a function
/// cannot be called while initialising one.
///
/// So the value is spelled out, and [`tests::unit_is_exactly_the_computed_value`]
/// asserts it is bit-identical to the computed expression. The guarantee is
/// enforced by the test suite rather than by the language.
///
/// # Why not `std::f64::consts::FRAC_1_SQRT_2`
///
/// It is a different f64 — one ULP above this one. Substituting it changes the
/// noise field on roughly a third of sample points, which silently breaks the
/// cross-language invariant. [`tests::unit_differs_from_the_std_constant`]
/// pins that down.
pub(crate) const UNIT: f64 = 0.7071067811865475;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_is_exactly_the_computed_value() {
        // The literal above is only legitimate as long as this holds: it must be
        // the very same f64 that `1.0 / sqrt(2)` produces, as evaluated by the
        // TypeScript and Python packages.
        assert_eq!(UNIT.to_bits(), (1.0 / 2f64.sqrt()).to_bits());
    }

    #[test]
    fn unit_differs_from_the_std_constant() {
        // Guards against a future "simplification" to the std constant. The two
        // differ by exactly one ULP, which is enough to break conformance.
        assert_ne!(UNIT.to_bits(), std::f64::consts::FRAC_1_SQRT_2.to_bits());
        assert_eq!(
            std::f64::consts::FRAC_1_SQRT_2.to_bits() - UNIT.to_bits(),
            1
        );
    }

    #[test]
    fn sqrt_2_matches_the_std_constant() {
        // The counterpart used for octave normalisation is, unlike UNIT, exactly
        // the std constant — so `SQRT_2` may be used directly there. Asserted so
        // the asymmetry is a documented fact rather than a lucky assumption.
        assert_eq!(2f64.sqrt().to_bits(), std::f64::consts::SQRT_2.to_bits());
    }
}
