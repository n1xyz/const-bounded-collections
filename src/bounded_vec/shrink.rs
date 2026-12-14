use super::*;
use core::ops::RangeBounds;

impl<T, const U: usize, Upper, A: Allocator> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>, A> {
    /// Removes the last element, returning `None` if empty.
    pub fn pop(&mut self) -> Option<T> {
        self.inner.pop()
    }

    /// Removes an element and shifts the following elements left.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()`.
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> T {
        self.inner.remove(index)
    }

    /// Removes an element by replacing it with the last element.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()`.
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> T {
        self.inner.swap_remove(index)
    }

    /// Keeps at most the first `len` elements.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic after shortening the vector.
    pub fn truncate(&mut self, len: usize) {
        self.inner.truncate(len);
    }

    /// Drops all items without releasing the allocation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor may panic after the vector is cleared.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::BoundedVec;
    /// let mut data: BoundedVec<u8, 1, 2> = [1].into();
    /// data.clear();
    /// ```
    pub fn clear(&mut self) {
        self.inner.clear();
    }

    /// Keeps the elements for which `keep` returns true, in order.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** If the predicate or a destructor panics, some
    /// elements may already have been removed.
    pub fn retain(&mut self, keep: impl FnMut(&T) -> bool) {
        self.inner.retain(keep);
    }
}

impl<T, const U: usize, Upper> BoundedVec<T, 0, U, Range<AllowsEmpty, Upper>> {
    /// Removes a range using [`Vec::drain`]. Available with [`Global`] on stable Rust.
    ///
    /// Forgetting the iterator can remove elements outside the range. For this
    /// reason a nonempty vector uses a consuming `drain` or an eager `try_drain`.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Invalid ranges panic before removal. Dropping the iterator can
    /// propagate a destructor panic after partial removal.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::NonEmptyVec;
    /// let v: NonEmptyVec<u8> = [1].into();
    /// let _ = v.drain(..);
    /// let _ = v.first(); // the original guarantee was consumed
    /// ```
    #[track_caller]
    pub fn drain(&mut self, range: impl RangeBounds<usize>) -> alloc::vec::Drain<'_, T> {
        self.inner.drain(range)
    }
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Number of items that can be removed without violating the minimum.
    pub fn removable_len(&self) -> usize {
        self.len() - L
    }

    /// Whether removing one more element would violate the minimum length.
    pub fn is_at_lower_bound(&self) -> bool {
        self.len() == L
    }

    /// Removes the last element, or returns a lower-bound error without mutation.
    pub fn pop(&mut self) -> Result<T, BoundedVecOutOfBounds> {
        check_len::<L, U>(self.len() - 1)?;
        Ok(access::guaranteed(self.inner.pop()))
    }

    /// Removes the indexed item in order, unless doing so would violate the minimum.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()`, even at the minimum.
    #[track_caller]
    pub fn remove(&mut self, index: usize) -> Result<T, BoundedVecOutOfBounds> {
        self.check_removal(index)?;
        Ok(self.inner.remove(index))
    }

    /// Replaces the indexed item with the last, unless already at the minimum.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before mutation if `index >= self.len()`, even at the minimum.
    #[track_caller]
    pub fn swap_remove(&mut self, index: usize) -> Result<T, BoundedVecOutOfBounds> {
        self.check_removal(index)?;
        Ok(self.inner.swap_remove(index))
    }

    #[track_caller]
    fn check_removal(&self, index: usize) -> Result<(), BoundedVecOutOfBounds> {
        assert!(index < self.len(), "removal index out of bounds");
        check_len::<L, U>(self.len() - 1)
    }

    /// Keeps at most the first `len` items. Rejects `len < L` without mutation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor can panic after the vector has been
    /// shortened. At least `L` items remain.
    pub fn truncate(&mut self, len: usize) -> Result<(), BoundedVecOutOfBounds> {
        check_len::<L, U>(len.min(self.len()))?;
        self.inner.truncate(len);
        Ok(())
    }

    /// Keeps exactly the first `L` items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A destructor can panic after the length has changed to `L`.
    pub fn truncate_to_min(&mut self) {
        self.inner.truncate(L);
    }

    /// Evaluates `keep` once per item. If too few items would remain, returns
    /// a lower-bound error without removing or reordering any items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A predicate, allocator clone or capacity panic happens before mutation.
    /// A destructor can panic after the retained items have been moved into
    /// place. The length remains within bounds.
    pub fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) -> Result<(), BoundedVecOutOfBounds>
    where
        A: Clone,
    {
        // Record decisions before modifying the vector. Move survivors into a
        // stable prefix before dropping anything, including on unwind.
        let mut decisions = Vec::with_capacity_in(self.len(), self.allocator().clone());
        let mut kept = 0;
        for item in &self.inner {
            let retain = keep(item);
            kept += usize::from(retain);
            decisions.push(retain);
        }
        check_len::<L, U>(kept)?;
        let mut next = 0;
        for (index, retain) in decisions.into_iter().enumerate() {
            if retain {
                self.inner.swap(index, next);
                next += 1;
            }
        }
        self.inner.truncate(kept);
        Ok(())
    }
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator + Clone>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Consumes the vector and returns `(remaining, removed)`. Either part
    /// can be empty. Both keep the upper bound and growth policy.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics for a reversed or out-of-bounds range, or if cloning the allocator
    /// panics. The input is consumed.
    ///
    /// ```
    /// use const_bounded_collections::{BoundedVec, EmptyBoundedVec};
    /// let v: BoundedVec<u8, 2, 4> = [1, 2].into();
    /// let (rest, removed): (EmptyBoundedVec<_, 4>, EmptyBoundedVec<_, 4>) = v.drain(..);
    /// assert!(rest.is_empty());
    /// assert_eq!(removed.as_slice(), &[1, 2]);
    /// ```
    #[must_use = "drain consumes the vector and returns (remaining, removed)"]
    #[track_caller]
    pub fn drain(
        self,
        range: impl RangeBounds<usize>,
    ) -> (PossiblyEmpty<T, U, Upper, A>, PossiblyEmpty<T, U, Upper, A>) {
        let mut rest = self.into_empty_allowed();
        let range = checked_range(range, rest.len());
        let removed = rest.extract(range);
        (rest, removed)
    }

    /// Removes a range in place only if at least `L` elements would remain.
    /// Returns the removed items in a possibly empty vector with the same
    /// growth policy. A lower-bound error leaves the original intact.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A reversed or out-of-bounds range, or a panic from cloning the
    /// allocator, occurs before mutation.
    #[track_caller]
    pub fn try_drain(
        &mut self,
        range: impl RangeBounds<usize>,
    ) -> Result<PossiblyEmpty<T, U, Upper, A>, BoundedVecOutOfBounds> {
        let range = checked_range(range, self.len());
        check_len::<L, U>(self.len() - range.len())?;
        Ok(self.extract(range))
    }
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator + Clone>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    // Allocate before reordering, then move only the checked suffix. No
    // iterator or user code can observe a length below the required minimum.
    fn extract(&mut self, range: core::ops::Range<usize>) -> PossiblyEmpty<T, U, Upper, A> {
        let count = range.len();
        let inner = if count == self.len() {
            let empty = Vec::new_in(self.allocator().clone());
            core::mem::replace(&mut self.inner, empty)
        } else if range.end == self.len() || count == 0 {
            self.inner.split_off(self.len() - count)
        } else {
            let mut removed = Vec::with_capacity_in(count, self.allocator().clone());
            self.inner[range.start..].rotate_left(count);
            for _ in 0..count {
                removed.push(access::guaranteed(self.inner.pop()));
            }
            removed.reverse();
            removed
        };
        BoundedVec {
            inner,
            witness: Range::PROOF,
        }
    }
}

#[track_caller]
fn checked_range(range: impl RangeBounds<usize>, len: usize) -> core::ops::Range<usize> {
    use core::ops::Bound::{Excluded, Included, Unbounded};
    let start = match range.start_bound() {
        Unbounded => 0,
        Included(&n) => n,
        Excluded(&n) => n
            .checked_add(1)
            .unwrap_or_else(|| panic!("range start overflow")),
    };
    let end = match range.end_bound() {
        Unbounded => len,
        Excluded(&n) => n,
        Included(&n) => n
            .checked_add(1)
            .unwrap_or_else(|| panic!("range end overflow")),
    };
    assert!(
        start <= end && end <= len,
        "invalid drain range {start}..{end} for length {len}"
    );
    start..end
}
