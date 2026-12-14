use super::*;
use core::num::NonZeroUsize;

// Only used when a length proof or a checked range guarantees success.
pub(super) fn guaranteed<T>(value: Option<T>) -> T {
    match value {
        Some(value) => value,
        None => unreachable!("verified length invariant"),
    }
}

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A> {
    /// Whether there are no elements.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Borrows the first element, if present.
    pub fn first(&self) -> Option<&T> {
        self.inner.first()
    }

    /// Mutably borrows the first element, if present.
    pub fn first_mut(&mut self) -> Option<&mut T> {
        self.inner.first_mut()
    }

    /// Borrows the last element, if present.
    pub fn last(&self) -> Option<&T> {
        self.inner.last()
    }

    /// Mutably borrows the last element, if present.
    pub fn last_mut(&mut self) -> Option<&mut T> {
        self.inner.last_mut()
    }

    /// Splits off a reference to the first element, or returns `None` if empty.
    pub fn split_first(&self) -> Option<(&T, &[T])> {
        self.inner.split_first()
    }

    /// Mutably borrows the first element and the rest, if present.
    pub fn split_first_mut(&mut self) -> Option<(&mut T, &mut [T])> {
        self.inner.split_first_mut()
    }

    /// Splits off a reference to the last element, or returns `None` if empty.
    pub fn split_last(&self) -> Option<(&T, &[T])> {
        self.inner.split_last()
    }

    /// Mutably borrows the last element and the rest, if present.
    pub fn split_last_mut(&mut self) -> Option<(&mut T, &mut [T])> {
        self.inner.split_last_mut()
    }

    /// Borrows a minimum element, if present.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn min_element(&self) -> Option<&T>
    where
        T: Ord,
    {
        self.iter().min()
    }

    /// Borrows a maximum element, if present.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn max_element(&self) -> Option<&T>
    where
        T: Ord,
    {
        self.iter().max()
    }

    /// Reduces the elements from left to right, or returns `None` if empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from `f`. The vector is consumed.
    pub fn reduce(self, f: impl FnMut(T, T) -> T) -> Option<T> {
        self.into_iter().reduce(f)
    }
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Returns the length with its nonzero guarantee.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::NonEmptyVec;
    /// let v: NonEmptyVec<u8> = [1].into();
    /// v.is_empty();
    /// ```
    pub fn non_zero_len(&self) -> NonZeroUsize {
        guaranteed(NonZeroUsize::new(self.len()))
    }

    /// Borrows the first element.
    pub fn first(&self) -> &T {
        guaranteed(self.inner.first())
    }

    /// Mutably borrows the first element.
    pub fn first_mut(&mut self) -> &mut T {
        guaranteed(self.inner.first_mut())
    }

    /// Borrows the last element.
    pub fn last(&self) -> &T {
        guaranteed(self.inner.last())
    }

    /// Mutably borrows the last element.
    pub fn last_mut(&mut self) -> &mut T {
        guaranteed(self.inner.last_mut())
    }

    /// Borrows the first element and the remaining slice.
    pub fn split_first(&self) -> (&T, &[T]) {
        guaranteed(self.inner.split_first())
    }

    /// Mutably borrows the first element and the remaining slice.
    pub fn split_first_mut(&mut self) -> (&mut T, &mut [T]) {
        guaranteed(self.inner.split_first_mut())
    }

    /// Borrows the last element and the preceding slice.
    pub fn split_last(&self) -> (&T, &[T]) {
        guaranteed(self.inner.split_last())
    }

    /// Mutably borrows the last element and the preceding slice.
    pub fn split_last_mut(&mut self) -> (&mut T, &mut [T]) {
        guaranteed(self.inner.split_last_mut())
    }

    /// Borrows a minimum element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn min_element(&self) -> &T
    where
        T: Ord,
    {
        guaranteed(self.iter().min())
    }

    /// Borrows a maximum element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison panics without changing the vector.
    pub fn max_element(&self) -> &T
    where
        T: Ord,
    {
        guaranteed(self.iter().max())
    }

    /// Reduces the elements from left to right.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates a panic from `f`. The vector is consumed.
    pub fn reduce(self, f: impl FnMut(T, T) -> T) -> T {
        guaranteed(self.into_iter().reduce(f))
    }
}

impl<T, const N: usize, A: Allocator> FixedVec<T, N, A> {
    /// Borrows the fixed-length contents as an array.
    pub fn as_array(&self) -> &[T; N] {
        guaranteed(self.as_slice().as_array())
    }

    /// Mutably borrows the fixed-length contents as an array.
    pub fn as_mut_array(&mut self) -> &mut [T; N] {
        guaranteed(self.as_mut_slice().as_mut_array())
    }

    /// Moves the elements into an array and releases the allocation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** The allocator's destructor may panic when the input is consumed.
    pub fn into_array(self) -> [T; N] {
        guaranteed(self.inner.try_into().ok())
    }
}
