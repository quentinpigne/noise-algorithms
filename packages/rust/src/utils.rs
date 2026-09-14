// TEMPORARY: nothing in the crate calls these yet, so the plain `lib` target
// (where #[cfg(test)] has removed the callers) trips dead_code, and CI runs
// clippy with -D warnings. Remove once perlin_noise/ consumes them.
// Not #[expect]: the lint does not fire in the `lib test` target, so the
// expectation would go unfulfilled there and fail the build instead.
#[allow(dead_code)]
mod constants;
#[allow(dead_code)]
mod interpolation;
#[allow(dead_code)]
mod permutation;
#[allow(dead_code)]
mod seeded_random;
