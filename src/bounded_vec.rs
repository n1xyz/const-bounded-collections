use alloc::alloc::{Allocator, Global};
use alloc::vec::Vec;
use core::borrow::{Borrow, BorrowMut};
use core::cmp::Ordering;
use core::fmt;
use core::hash::{Hash, Hasher};
use core::ops::{Index, IndexMut};
use core::slice::{Iter, IterMut, SliceIndex};
use thiserror::Error;

mod access;
#[cfg(any(feature = "serde", feature = "borsh", feature = "arbitrary"))]
mod features;
mod growth;
mod shrink;
mod transform;
pub mod witnesses;

pub use growth::{InsertError, PushError};
use proof::Witness;
use witnesses::{AllowsEmpty, AtLeast, Full, Limited, Range};

/// A vector whose length stays in the inclusive range `L..=U`.
///
/// The default witness requires `L > 0`. Use [`EmptyBoundedVec`] for a zero minimum,
/// [`NonEmptyVec`] or [`EmptyVec`] for full-range growth and [`FixedVec`] to
/// disable resizing. Mutable access to the contents is restricted to slices.
///
/// ```compile_fail
/// use const_bounded_collections::BoundedVec;
/// let mut v: BoundedVec<u8, 1, 4> = [7].into();
/// let raw: &mut Vec<u8> = v.as_mut();
/// raw.clear();
/// ```
///
/// # Type Parameters
///
/// * `W` - proof of valid bounds that selects the available methods
/// * `A` - allocator of the underlying vector, defaulting to [`Global`]
///
/// # Panics
///
/// **Panic-unsafe.** Cloning propagates panics from element or allocator clones and capacity
/// overflow. The original vector retains its length and order.
#[derive(Clone)]
pub struct BoundedVec<
    T,
    const L: usize,
    const U: usize,
    W = witnesses::NonEmpty<L, U>,
    A: Allocator = Global,
> {
    inner: Vec<T, A>,
    witness: W,
}

// Deriving these traits would require the allocator itself to implement them.
impl<T: fmt::Debug, const L: usize, const U: usize, W: fmt::Debug, A: Allocator> fmt::Debug
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic from a formatter can leave partial output.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundedVec")
            .field("inner", &self.inner)
            .field("witness", &self.witness)
            .finish()
    }
}

impl<T: PartialEq, const L: usize, const U: usize, W, A: Allocator> PartialEq
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates element comparison panics without changing either vector.
    fn eq(&self, other: &Self) -> bool {
        self.inner == other.inner
    }
}

impl<T: Eq, const L: usize, const U: usize, W, A: Allocator> Eq for BoundedVec<T, L, U, W, A> {}

impl<T: PartialOrd, const L: usize, const U: usize, W, A: Allocator> PartialOrd
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates element comparison panics without changing either vector.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.inner.partial_cmp(&other.inner)
    }
}

impl<T: Ord, const L: usize, const U: usize, W, A: Allocator> Ord for BoundedVec<T, L, U, W, A> {
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates element comparison panics without changing either vector.
    fn cmp(&self, other: &Self) -> Ordering {
        self.inner.cmp(&other.inner)
    }
}

impl<T: Hash, const L: usize, const U: usize, W, A: Allocator> Hash for BoundedVec<T, L, U, W, A> {
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic while hashing an element may leave the hasher partially updated.
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Borrow<[T]> requires the same hash as the borrowed slice.
        self.as_slice().hash(state);
    }
}

/// A length outside the declared range, or an unrepresentable length.
#[derive(Error, PartialEq, Eq, Debug, Clone)]
pub enum BoundedVecOutOfBounds {
    /// The requested length exceeds the range of `usize`.
    #[error("length overflow")]
    LengthOverflow,
    /// The length is below the minimum.
    #[error("Lower bound violation: got {got} (expected >= {lower_bound})")]
    LowerBoundError {
        /// L (lower bound)
        lower_bound: usize,
        /// Actual or requested length.
        got: usize,
    },
    /// The length exceeds the maximum.
    #[error("Upper bound violation: got {got} (expected <= {upper_bound})")]
    UpperBoundError {
        /// U (upper bound)
        upper_bound: usize,
        /// Actual or requested length.
        got: usize,
    },
}

/// The trait lives in a private module so only this crate can supply proofs.
/// Constructors, conversions and decoders all use the same set of valid types.
mod proof {
    pub trait Witness<const L: usize, const U: usize>: Copy + core::fmt::Debug + 'static {
        const PROOF: Self;
    }
}

// Preserve the upper-bound policy when changing only the lower bound.
type PossiblyEmpty<T, const U: usize, Upper, A> = BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A>;
type AtLeastOne<T, const U: usize, Upper, A> = BoundedVec<T, 1, U, Range<AtLeast<1>, Upper>, A>;

/// A possibly empty vector with a checked upper bound.
pub type EmptyBoundedVec<T, const U: usize, A = Global> =
    BoundedVec<T, 0, U, witnesses::Empty<U>, A>;

/// A nonempty vector with checked lower and upper bounds.
pub type NonEmptyBoundedVec<T, const L: usize, const U: usize, A = Global> =
    BoundedVec<T, L, U, witnesses::NonEmpty<L, U>, A>;

/// A possibly empty vector with standard `Vec` growth.
pub type EmptyVec<T, A = Global> = BoundedVec<T, 0, { usize::MAX }, Range<AllowsEmpty, Full>, A>;

/// A vector with a positive minimum length and standard `Vec` growth.
pub type AtLeastVec<T, const L: usize, A = Global> =
    BoundedVec<T, L, { usize::MAX }, Range<AtLeast<L>, Full>, A>;

/// A nonempty vector with standard `Vec` growth.
pub type NonEmptyVec<T, A = Global> = AtLeastVec<T, 1, A>;

/// A vector of exactly `N` elements, including the case `N == 0`.
///
/// ```compile_fail
/// use const_bounded_collections::FixedVec;
/// let mut pair: FixedVec<u8, 2> = [1, 2].into();
/// pair.push(3);
/// ```
pub type FixedVec<T, const N: usize, A = Global> = BoundedVec<T, N, N, witnesses::Fixed<N>, A>;

fn check_len<const L: usize, const U: usize>(got: usize) -> Result<(), BoundedVecOutOfBounds> {
    if got < L {
        Err(BoundedVecOutOfBounds::LowerBoundError {
            lower_bound: L,
            got,
        })
    } else if got > U {
        Err(BoundedVecOutOfBounds::UpperBoundError {
            upper_bound: U,
            got,
        })
    } else {
        Ok(())
    }
}

impl<T, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Wraps a vector without reallocating. Invalid type bounds fail at compile time.
    ///
    /// # Errors
    ///
    /// Returns the violated bound if the length falls outside `L..=U`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** On rejection the input is dropped, which can propagate a destructor panic.
    ///
    /// ```
    /// use const_bounded_collections::{BoundedVec, EmptyBoundedVec};
    /// assert!(BoundedVec::<u8, 2, 8>::from_vec(vec![1, 2]).is_ok());
    /// assert!(EmptyBoundedVec::<u8, 8>::from_vec(vec![]).is_ok());
    /// ```
    pub fn from_vec(items: Vec<T, A>) -> Result<Self, BoundedVecOutOfBounds> {
        check_len::<L, U>(items.len())?;
        Ok(Self {
            inner: items,
            witness: W::PROOF,
        })
    }
}

impl<T, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator> TryFrom<Vec<T, A>>
    for BoundedVec<T, L, U, W, A>
{
    type Error = BoundedVecOutOfBounds;

    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic when a rejected vector is dropped.
    fn try_from(value: Vec<T, A>) -> Result<Self, Self::Error> {
        Self::from_vec(value)
    }
}

impl<T, const L: usize, const U: usize, W: Witness<L, U>, A: Allocator + Default> From<[T; L]>
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from the allocator's default constructor.
    fn from(arr: [T; L]) -> Self {
        let mut inner = Vec::with_capacity_in(L, A::default());
        inner.extend(arr);
        Self {
            inner,
            witness: W::PROOF,
        }
    }
}

impl<T, const U: usize, Upper, A: Allocator + Default> Default
    for BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from the allocator's default constructor.
    fn default() -> Self {
        Self::new_in(A::default())
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Creates an empty vector without allocating.
    pub fn new_in(allocator: A) -> Self {
        Self {
            inner: Vec::new_in(allocator),
            witness: Range::PROOF,
        }
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Creates an empty vector with the global allocator.
    pub fn new() -> Self {
        Self::new_in(Global)
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Returns the current length. Only possibly empty vectors expose `is_empty`.
    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Allocated element capacity, which can exceed the logical upper bound.
    pub fn capacity(&self) -> usize {
        self.inner.capacity()
    }

    /// Returns the allocator of the underlying vector.
    pub fn allocator(&self) -> &A {
        self.inner.allocator()
    }

    /// Returns a mutable slice for operations such as sorting, swapping and reversing.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.inner.as_mut_slice()
    }

    /// Removes the length constraints without reallocating.
    pub fn into_vec(self) -> Vec<T, A> {
        self.inner
    }

    /// Returns a reference to underlying `Vec`
    ///
    /// # Example
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// use std::convert::TryInto;
    ///
    /// let data: BoundedVec<_, 2, 8> = vec![1u8, 2].try_into().unwrap();
    /// assert_eq!(data.as_vec(), &vec![1u8,2]);
    /// ```
    pub fn as_vec(&self) -> &Vec<T, A> {
        &self.inner
    }

    /// Returns an underlying `Vec`
    ///
    /// # Example
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// use std::convert::TryInto;
    ///
    /// let data: BoundedVec<_, 2, 8> = vec![1u8, 2].try_into().unwrap();
    /// assert_eq!(data.to_vec(), vec![1u8,2]);
    /// ```
    pub fn to_vec(self) -> Vec<T, A> {
        self.into_vec()
    }

    /// Extracts a slice containing the entire vector.
    ///
    /// # Example
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// use std::convert::TryInto;
    ///
    /// let data: BoundedVec<_, 2, 8> = vec![1u8, 2].try_into().unwrap();
    /// assert_eq!(data.as_slice(), &[1u8,2]);
    /// ```
    pub fn as_slice(&self) -> &[T] {
        self.inner.as_slice()
    }

    /// Returns a reference for an element at index or `None` if out of bounds
    ///
    /// # Example
    ///
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// let data: BoundedVec<u8, 2, 8> = [1u8,2].into();
    /// let elem = *data.get(1).unwrap();
    /// assert_eq!(elem, 2);
    /// ```
    pub fn get(&self, index: usize) -> Option<&T> {
        self.inner.get(index)
    }

    /// Returns a mutable reference for an element at index or `None` if out of bounds
    ///
    /// # Example
    ///
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// let mut data: BoundedVec<u8, 2, 8> = [1u8,2].into();
    /// let elem = *data.get_mut(1).unwrap();
    /// assert_eq!(elem, 2);
    /// ```
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.inner.get_mut(index)
    }

    /// Returns an iterator
    pub fn iter(&self) -> Iter<'_, T> {
        self.inner.iter()
    }

    /// Returns an iterator that allows to modify each value
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        self.inner.iter_mut()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> From<BoundedVec<T, L, U, W, A>>
    for Vec<T, A>
{
    fn from(v: BoundedVec<T, L, U, W, A>) -> Self {
        v.inner
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> IntoIterator
    for BoundedVec<T, L, U, W, A>
{
    type Item = T;
    type IntoIter = <Vec<T, A> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

impl<'a, T, const L: usize, const U: usize, W, A: Allocator> IntoIterator
    for &'a BoundedVec<T, L, U, W, A>
{
    type Item = &'a T;
    type IntoIter = core::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

impl<'a, T, const L: usize, const U: usize, W, A: Allocator> IntoIterator
    for &'a mut BoundedVec<T, L, U, W, A>
{
    type Item = &'a mut T;
    type IntoIter = core::slice::IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter_mut()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> AsRef<Vec<T, A>>
    for BoundedVec<T, L, U, W, A>
{
    fn as_ref(&self) -> &Vec<T, A> {
        &self.inner
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> AsRef<[T]> for BoundedVec<T, L, U, W, A> {
    fn as_ref(&self) -> &[T] {
        self.inner.as_ref()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> AsMut<[T]> for BoundedVec<T, L, U, W, A> {
    fn as_mut(&mut self) -> &mut [T] {
        self.inner.as_mut()
    }
}

/// Converts an optional bounded vector into a vector with the same allocator type.
pub trait OptBoundedVecToVec<T, A: Allocator = Global> {
    /// Convert an optional bounded vector to a `Vec`, using an empty vector for `None`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** For `None`, propagates a panic from the allocator's default constructor.
    fn to_vec(self) -> Vec<T, A>;
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator + Default> OptBoundedVecToVec<T, A>
    for Option<BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>>
{
    fn to_vec(self) -> Vec<T, A> {
        self.map_or_else(|| Vec::new_in(A::default()), BoundedVec::to_vec)
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> Borrow<[T]> for BoundedVec<T, L, U, W, A> {
    fn borrow(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T, const L: usize, const U: usize, W, A: Allocator> BorrowMut<[T]>
    for BoundedVec<T, L, U, W, A>
{
    fn borrow_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

/// # Panics
///
/// **Panic-unsafe.** Indexing panics for an invalid index or slice range. Use [`BoundedVec::get`]
/// to check an index without panicking.
impl<T, const L: usize, const U: usize, W, A: Allocator, I: SliceIndex<[T]>> Index<I>
    for BoundedVec<T, L, U, W, A>
{
    type Output = I::Output;

    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on an invalid index or range.
    #[track_caller]
    fn index(&self, index: I) -> &Self::Output {
        &self.inner[index]
    }
}

/// # Panics
///
/// **Panic-unsafe.** Mutable indexing panics for an invalid index or slice range before mutation.
impl<T, const L: usize, const U: usize, W, A: Allocator, I: SliceIndex<[T]>> IndexMut<I>
    for BoundedVec<T, L, U, W, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on an invalid index or range before mutation.
    #[track_caller]
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut self.inner[index]
    }
}
