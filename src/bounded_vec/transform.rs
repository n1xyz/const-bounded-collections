use super::*;
use core::convert::Infallible;

impl<T, const L: usize, const U: usize, W, A: Allocator> BoundedVec<T, L, U, W, A> {
    /// Changes to wider positive bounds without reallocating. Narrower bounds
    /// or a zero minimum fail at compile time.
    ///
    /// ```compile_fail
    /// use const_bounded_collections::BoundedVec;
    /// let v: BoundedVec<u8, 1, 4> = [1].into();
    /// let _: BoundedVec<u8, 2, 4> = v.widen();
    /// ```
    pub fn widen<const MIN: usize, const MAX: usize>(self) -> NonEmptyBoundedVec<T, MIN, MAX, A> {
        const {
            assert!(
                MIN <= L && U <= MAX,
                "target does not cover the source bounds"
            );
        }
        BoundedVec {
            inner: self.inner,
            witness: witnesses::non_empty(),
        }
    }

    /// Checks the current length against narrower positive bounds, reusing the allocation.
    /// Use `widen` to relax a bound.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping the vector on rejection can propagate a destructor panic.
    pub fn try_narrow<const MIN: usize, const MAX: usize>(
        self,
    ) -> Result<NonEmptyBoundedVec<T, MIN, MAX, A>, BoundedVecOutOfBounds> {
        const {
            assert!(
                L <= MIN && MAX <= U,
                "target is not within the source bounds"
            );
        }
        self.inner.try_into()
    }

    /// Keeps the allocation and disables resizing if there are exactly `N` items.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping the vector on rejection can propagate a destructor panic.
    pub fn try_fixed<const N: usize>(self) -> Result<FixedVec<T, N, A>, BoundedVecOutOfBounds> {
        self.inner.try_into()
    }
}

impl<T, const L: usize, const U: usize, Lower, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Upper>, A>
where
    Range<AllowsEmpty, Upper>: Witness<0, U>,
{
    /// Relaxes the minimum to zero, keeping the allocation and growth policy.
    pub fn into_empty_allowed(self) -> PossiblyEmpty<T, U, Upper, A> {
        BoundedVec {
            inner: self.inner,
            witness: Range::PROOF,
        }
    }

    /// Keeps matching elements in order, reusing the original allocation.
    /// The result may be empty, even when the input was nonempty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates predicate and destructor panics. The input is consumed.
    pub fn filtered(self, keep: impl FnMut(&T) -> bool) -> PossiblyEmpty<T, U, Upper, A> {
        let mut result = self.into_empty_allowed();
        result.retain(keep);
        result
    }

    /// Maps elements and omits `None` results. The output may be empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates panics from the callback, allocator clone or capacity overflow.
    /// The input is consumed.
    pub fn filter_mapped<N>(self, f: impl FnMut(T) -> Option<N>) -> PossiblyEmpty<N, U, Upper, A>
    where
        A: Clone,
    {
        let mut inner = Vec::new_in(self.allocator().clone());
        inner.extend(self.into_iter().filter_map(f));
        BoundedVec {
            inner,
            witness: Range::PROOF,
        }
    }
}

impl<T, const U: usize, Upper, A: Allocator> PossiblyEmpty<T, U, Upper, A>
where
    Range<AtLeast<1>, Upper>: Witness<1, U>,
{
    /// Checks for at least one element, preserving the upper bound and allocation.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping the allocator on rejection can propagate a destructor panic.
    pub fn try_non_empty(self) -> Result<AtLeastOne<T, U, Upper, A>, BoundedVecOutOfBounds> {
        self.inner.try_into()
    }
}

impl<T, const L: usize, const U: usize, Upper, A: Allocator>
    BoundedVec<T, L, U, Range<AtLeast<L>, Upper>, A>
{
    /// Returns `None` for empty input and validates both bounds otherwise.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Dropping a rejected input can propagate a destructor panic.
    pub fn opt_empty_vec(v: Vec<T, A>) -> Result<Option<Self>, BoundedVecOutOfBounds>
    where
        Range<AtLeast<L>, Upper>: Witness<L, U>,
    {
        if v.is_empty() {
            Ok(None)
        } else {
            Self::from_vec(v).map(Some)
        }
    }

    /// Removes adjacent duplicates. At least one element survives.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Propagates comparison or destructor panics. The input is consumed.
    pub fn deduplicated(mut self) -> AtLeastOne<T, U, Upper, A>
    where
        T: PartialEq,
        Range<AtLeast<1>, Upper>: Witness<1, U>,
    {
        self.inner.dedup();
        BoundedVec {
            inner: self.inner,
            witness: Range::PROOF,
        }
    }
}

impl<T, const L: usize, const U: usize, W: Copy, A: Allocator + Clone> BoundedVec<T, L, U, W, A> {
    // Only one-to-one adapters over the original vector may supply items here.
    // Build a plain Vec first so no incomplete bounded vector exists on error.
    fn collect_mapped<N, E>(
        witness: W,
        allocator: A,
        items: impl ExactSizeIterator<Item = Result<N, E>>,
    ) -> Result<BoundedVec<N, L, U, W, A>, E> {
        let mut inner = Vec::with_capacity_in(items.len(), allocator);
        for item in items {
            inner.push(item?);
        }
        Ok(BoundedVec { inner, witness })
    }

    /// Maps each element, preserving the length bounds and cloning the allocator.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on capacity overflow or if the allocator clone or callback panics.
    /// The input is consumed.
    ///
    /// ```
    /// use const_bounded_collections::BoundedVec;
    /// let data: BoundedVec<u8, 2, 8> = [1, 2].into();
    /// assert_eq!(data.mapped(|x| x * 2), [2, 4].into());
    /// ```
    pub fn mapped<F, N>(self, mut map_fn: F) -> BoundedVec<N, L, U, W, A>
    where
        F: FnMut(T) -> N,
    {
        let Ok(out) = self.try_mapped(|item| Ok::<_, Infallible>(map_fn(item)));
        out
    }

    /// Maps references without consuming the original vector.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on capacity overflow or if the allocator clone or callback panics.
    /// The input length and order are unchanged.
    pub fn mapped_ref<F, N>(&self, mut map_fn: F) -> BoundedVec<N, L, U, W, A>
    where
        F: FnMut(&T) -> N,
    {
        let Ok(out) = self.try_mapped_ref(|item| Ok::<_, Infallible>(map_fn(item)));
        out
    }

    /// Maps elements until the first error, consuming the input.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on capacity overflow or if the allocator clone, callback or a
    /// destructor panics. The input is consumed.
    pub fn try_mapped<F, N, E>(self, map_fn: F) -> Result<BoundedVec<N, L, U, W, A>, E>
    where
        F: FnMut(T) -> Result<N, E>,
    {
        Self::collect_mapped(
            self.witness,
            self.allocator().clone(),
            self.into_iter().map(map_fn),
        )
    }

    /// Maps references until the first error without consuming the input.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on capacity overflow or if the allocator clone, callback or a
    /// destructor panics. The input length and order are unchanged.
    pub fn try_mapped_ref<F, N, E>(&self, map_fn: F) -> Result<BoundedVec<N, L, U, W, A>, E>
    where
        F: FnMut(&T) -> Result<N, E>,
    {
        Self::collect_mapped(
            self.witness,
            self.allocator().clone(),
            self.iter().map(map_fn),
        )
    }

    /// Pairs elements with their zero-based indices.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics on capacity overflow or if cloning the allocator panics.
    /// The input is consumed.
    pub fn enumerated(self) -> BoundedVec<(usize, T), L, U, W, A> {
        let Ok(out) = Self::collect_mapped(
            self.witness,
            self.allocator().clone(),
            self.into_iter().enumerate().map(Ok::<_, Infallible>),
        );
        out
    }
}
