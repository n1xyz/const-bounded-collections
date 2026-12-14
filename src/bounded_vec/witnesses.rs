//! Zero-sized proofs that select the API for a pair of length bounds.
//!
//! Prefer the vector aliases when specifying a collection type. The two ends
//! of a range are independent, so adding an upper limit does not change how
//! the first element is accessed.

use super::Witness;
use core::marker::PhantomData;

/// The vector may be empty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct AllowsEmpty;

/// The vector always contains at least `L > 0` elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct AtLeast<const L: usize>;

/// Growth past `U` returns an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Limited<const U: usize>;

/// Growth follows the underlying vector's capacity and panic behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Full;

/// A resizable vector with independent lower and upper bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Range<Lower, Upper>(PhantomData<(Lower, Upper)>);

/// A positive minimum and a checked maximum.
pub type NonEmpty<const L: usize, const U: usize> = Range<AtLeast<L>, Limited<U>>;

/// A zero minimum and a checked maximum.
pub type Empty<const U: usize> = Range<AllowsEmpty, Limited<U>>;

/// A fixed length. This witness never opts into resizing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct Fixed<const N: usize>(());

/// Fixed small capacity vector. Cannot be resized.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Ord, PartialOrd)]
pub struct FixedSmall<const C: u8>(());

impl<const L: usize, const U: usize> Witness<L, U> for NonEmpty<L, U> {
    const PROOF: Self = {
        assert!(L > 0, "use EmptyBoundedVec for a zero lower bound");
        assert!(L <= U, "lower bound exceeds upper bound");
        Range(PhantomData)
    };
}

impl<const U: usize> Witness<0, U> for Empty<U> {
    const PROOF: Self = Range(PhantomData);
}

impl<const L: usize> Witness<L, { usize::MAX }> for Range<AtLeast<L>, Full> {
    const PROOF: Self = {
        assert!(L > 0, "use EmptyVec for a zero lower bound");
        Range(PhantomData)
    };
}

impl Witness<0, { usize::MAX }> for Range<AllowsEmpty, Full> {
    const PROOF: Self = Range(PhantomData);
}

impl<const N: usize> Witness<N, N> for Fixed<N> {
    const PROOF: Self = Self(());
}

/// Proves `0 < L <= U`. Invalid bounds fail at compile time.
pub const fn non_empty<const L: usize, const U: usize>() -> NonEmpty<L, U> {
    NonEmpty::<L, U>::PROOF
}

/// Proves that a vector with upper bound `U` may be empty.
pub const fn empty<const U: usize>() -> Empty<U> {
    Empty::<U>::PROOF
}
