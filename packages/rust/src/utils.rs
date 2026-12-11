//! Private helpers shared by every noise algorithm. `mod utils;` has no `pub`,
//! so nothing here can leak out of the crate: the items are `pub(crate)`.

mod constants;
mod interpolation;
mod permutation;
mod seeded_random;

pub(crate) use constants::UNIT;
pub(crate) use interpolation::{fade, lerp};
pub(crate) use permutation::{Permutation, build_permutation, lattice_cell};
pub(crate) use seeded_random::{Xorshift32, fnv1a32};
