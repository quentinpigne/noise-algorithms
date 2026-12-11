//! Interpolation helpers shared by every noise algorithm.
//!
//! Both mirror `packages/typescript/src/utils/interpolation.ts` and the Python
//! equivalents operation for operation — see the root `CLAUDE.md`.

/// Perlin's smoothing function `6t^5 - 15t^4 + 10t^3` (quintic smootherstep).
///
/// Eases the interpolation weight so the field has continuous first and second
/// derivatives at the cell boundaries, removing the visible grid artefacts a
/// linear weight would leave.
///
/// The nesting is load-bearing: expanding it into powers is algebraically
/// equivalent but drifts by up to 17 ULP, which breaks the cross-language
/// invariant. Don't rewrite it.
pub(crate) fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Linear interpolation from `a` to `b` by the weight `t`.
///
/// `t` is expected in `[0, 1]`, where `0` yields `a` and `1` yields `b`; values
/// outside that range extrapolate rather than clamp.
pub(crate) fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + t * (b - a)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Reference values produced by the TypeScript implementation
    // (packages/typescript/src/utils/interpolation.ts). Every one of them is
    // exact in f64, hence assert_eq! rather than an epsilon comparison.

    #[test]
    fn fade_is_the_identity_at_the_endpoints() {
        assert_eq!(fade(0.0), 0.0);
        assert_eq!(fade(1.0), 1.0);
    }

    #[test]
    fn fade_is_symmetric_around_one_half() {
        assert_eq!(fade(0.5), 0.5);
        assert_eq!(fade(0.25), 0.103515625);
        assert_eq!(fade(0.75), 0.896484375);
        // The quintic is symmetric: fade(t) + fade(1 - t) == 1.
        assert_eq!(fade(0.25) + fade(0.75), 1.0);
    }

    #[test]
    fn fade_preserves_the_typescript_order_of_operations() {
        // Unlike the values above, these two do not land on a round binary
        // fraction, so they are sensitive to how the polynomial is evaluated.
        // Expanding it into powers (6.0 * t.powi(5) - 15.0 * t.powi(4) + ...)
        // drifts by 1 ULP at 0.1 and 17 ULP at 0.9 — algebraically equal, but a
        // silent break of the cross-language invariant. These two catch it.
        // (Re-associating the existing nesting is safe: the repo form is
        // already Horner, and f64 addition is commutative.)
        assert_eq!(fade(0.1), 0.008560000000000003);
        assert_eq!(fade(0.9), 0.9914399999999998);
    }

    #[test]
    fn lerp_returns_the_bounds_at_the_endpoints() {
        assert_eq!(lerp(2.0, 3.0, 0.0), 2.0);
        assert_eq!(lerp(2.0, 3.0, 1.0), 3.0);
    }

    #[test]
    fn lerp_interpolates_between_the_bounds() {
        assert_eq!(lerp(-1.0, 1.0, 0.25), -0.5);
        assert_eq!(lerp(-1.0, 1.0, 0.5), 0.0);
    }
}
