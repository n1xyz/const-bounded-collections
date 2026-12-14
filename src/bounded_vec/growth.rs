use super::*;

/// The vector was full. The rejected item is returned to the caller.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("the vector is full")]
pub struct PushError<T>(pub T);

/// A failed insertion returns the item without modifying the vector.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InsertError<T> {
    /// The insertion index exceeded the current length.
    #[error("insertion index exceeds the length")]
    InvalidIndex(T),
    /// No room remains within the upper bound.
    #[error("the vector is full")]
    Full(T),
}

impl<T, const L: usize, const U: usize, Lower, A: Allocator>
    BoundedVec<T, L, U, Range<Lower, Limited<U>>, A>
{
    /// Whether the length has reached the logical upper bound.
    pub fn is_full(&self) -> bool {
        self.len() == U
    }

    /// How many more elements the bounds allow, regardless of allocation.
    pub fn remaining_capacity(&self) -> usize {
        U - self.len()
    }

    fn check_growth(&self, count: usize) -> Result<(), BoundedVecOutOfBounds> {
        let len = self
            .len()
            .checked_add(count)
            .ok_or(BoundedVecOutOfBounds::LengthOverflow)?;
        check_len::<L, U>(len)
    }

    /// Appends an item or returns it in [`PushError`] if full.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if the allocation would exceed `isize::MAX` bytes.
    pub fn push(&mut self, item: T) -> Result<(), PushError<T>> {
        if self.is_full() {
            return Err(PushError(item));
        }
        self.inner.push(item);
        Ok(())
    }

    /// Inserts at `index`. An invalid index or full vector returns the item.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if the allocation would exceed `isize::MAX` bytes.
    pub fn insert(&mut self, index: usize, item: T) -> Result<(), InsertError<T>> {
        if index > self.len() {
            return Err(InsertError::InvalidIndex(item));
        }
        if self.is_full() {
            return Err(InsertError::Full(item));
        }
        self.inner.insert(index, item);
        Ok(())
    }

    /// Appends items up to the first excess item. On a bounds error the original
    /// contents are restored, though the allocation may have grown. The input
    /// iterator is consumed and its size hint is never trusted.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** A panic from the iterator, a destructor or a capacity
    /// overflow can leave a prefix appended. The length stays within bounds.
    pub fn extend(
        &mut self,
        items: impl IntoIterator<Item = T>,
    ) -> Result<(), BoundedVecOutOfBounds> {
        let original = self.len();
        for item in items {
            if let Err(error) = self.check_growth(1) {
                self.inner.truncate(original);
                return Err(error);
            }
            self.inner.push(item);
        }
        Ok(())
    }

    /// Moves all items from `other`. On a bounds error neither vector changes.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before moving items if the allocation would exceed `isize::MAX` bytes.
    pub fn append(&mut self, other: &mut Vec<T, A>) -> Result<(), BoundedVecOutOfBounds> {
        self.check_growth(other.len())?;
        self.inner.append(other);
        Ok(())
    }

    /// Clones the slice onto the end. A bounds error occurs before cloning.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow can panic. If `T::clone` panics,
    /// some clones may already have been appended, within the upper bound.
    pub fn extend_from_slice(&mut self, items: &[T]) -> Result<(), BoundedVecOutOfBounds>
    where
        T: Clone,
    {
        self.check_growth(items.len())?;
        self.inner.extend_from_slice(items);
        Ok(())
    }
}

impl<T, const L: usize, Lower, A: Allocator>
    BoundedVec<T, L, { usize::MAX }, Range<Lower, Full>, A>
{
    /// Appends an item with standard [`Vec::push`] behavior.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion on length or allocation capacity overflow.
    #[track_caller]
    pub fn push(&mut self, item: T) {
        self.inner.push(item);
    }

    /// Inserts an item with standard [`Vec::insert`] behavior.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before insertion if `index > self.len()` or capacity overflows.
    #[track_caller]
    pub fn insert(&mut self, index: usize, item: T) {
        self.inner.insert(index, item);
    }

    /// Moves all items from `other` and leaves it empty.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Panics before moving items on length or allocation capacity overflow.
    #[track_caller]
    pub fn append(&mut self, other: &mut Vec<T, A>) {
        self.inner.append(other);
    }

    /// Appends a clone of each item.
    ///
    /// # Panics
    ///
    /// **Panic-unsafe.** Capacity overflow can panic. If `T::clone` panics,
    /// a prefix of the slice may already have been appended.
    #[track_caller]
    pub fn extend_from_slice(&mut self, items: &[T])
    where
        T: Clone,
    {
        self.inner.extend_from_slice(items);
    }
}

/// Only full-range vectors implement infallible iterator extension.
impl<T, const L: usize, Lower, A: Allocator> Extend<T>
    for BoundedVec<T, L, { usize::MAX }, Range<Lower, Full>, A>
{
    /// # Panics
    ///
    /// **Panic-unsafe.** On capacity overflow or an iterator panic, items
    /// already appended can remain in the vector.
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        self.inner.extend(items);
    }
}
