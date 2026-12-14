use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn empty_and_nonempty_accessors_have_distinct_returns() {
    let mut optional = EmptyBoundedVec::<u8, 2>::default();
    assert_eq!(optional.first_mut(), None);
    assert_eq!(optional.split_last_mut(), None);
    optional.push(1).unwrap();
    *optional.first_mut().unwrap() += 1;
    assert_eq!(optional.last(), Some(&2));

    let mut required: AtLeastVec<u8, 2> = [1, 2].into();
    assert_eq!(required.non_zero_len().get(), 2);
    *required.first_mut() += 1;
    let (last, rest) = required.split_last_mut();
    *last += rest[0];
    assert_eq!(required.as_slice(), &[2, 4]);
}

#[test]
fn bounded_growth_checks_the_logical_limit() {
    let mut data = EmptyBoundedVec::<u8, 2>::from_vec(Vec::with_capacity(16)).unwrap();
    assert_eq!(data.insert(1, 3), Err(InsertError::InvalidIndex(3)));
    data.push(2).unwrap();
    assert_eq!(data.remaining_capacity(), 1);
    data.insert(0, 1).unwrap();
    assert!(data.is_full());
    assert_eq!(data.push(3), Err(PushError(3)));
    assert_eq!(data.insert(1, 4), Err(InsertError::Full(4)));
    assert_eq!(data.as_slice(), &[1, 2]);
}

#[test]
fn bounded_bulk_growth_rejects_partial_changes() {
    let mut data: BoundedVec<u8, 1, 5> = [1].into();
    let mut source = vec![2, 3, 4, 5, 6];
    assert!(data.append(&mut source).is_err());
    assert_eq!(source, [2, 3, 4, 5, 6]);
    assert!(data.extend_from_slice(&source).is_err());
    assert!(data.extend((2..=6).filter(|_| true)).is_err());
    assert_eq!(data.as_slice(), &[1]);
    data.extend([2]).unwrap();
    data.extend_from_slice(&[3]).unwrap();
    let mut tail = vec![4, 5];
    data.append(&mut tail).unwrap();
    assert!(tail.is_empty());
    assert_eq!(data.as_slice(), &[1, 2, 3, 4, 5]);
}

#[test]
fn full_range_growth_and_unrestricted_shrinking() {
    let mut data = EmptyVec::new();
    data.push(1);
    data.insert(0, 0);
    data.extend([2, 3]);
    data.extend_from_slice(&[4]);
    data.append(&mut vec![5]);
    data.retain(|x| *x != 1);
    assert_eq!(data.remove(0), 0);
    assert_eq!(data.swap_remove(0), 2);
    assert_eq!(data.pop(), Some(4));
    data.truncate(1);
    assert_eq!(data.drain(..).collect::<Vec<_>>(), [5]);
    assert_eq!(data.pop(), None);
    data.push(6);
    data.clear();
    assert!(data.is_empty());
}

#[test]
fn shrinking_respects_the_minimum_length() {
    let mut data: BoundedVec<u8, 2, 6> = [1, 2].into();
    assert!(data.pop().is_err());
    assert!(data.remove(0).is_err());
    assert!(data.swap_remove(1).is_err());
    assert!(data.truncate(1).is_err());
    assert!(data.retain(|x| *x == 2).is_err());
    assert!(data.try_drain(0..1).is_err());
    assert_eq!(data.as_slice(), &[1, 2]);
    data.extend([3, 4, 5, 6]).unwrap();
    assert_eq!(data.removable_len(), 4);
    assert_eq!(data.try_drain(0..2).unwrap().as_slice(), &[1, 2]);
    data.retain(|x| *x != 4).unwrap();
    data.truncate_to_min();
    assert!(data.is_at_lower_bound());
    assert_eq!(data.as_slice(), &[3, 5]);
}

#[test]
fn iterator_panic_can_keep_a_prefix_within_bounds() {
    let mut data: BoundedVec<u8, 1, 3> = [1].into();
    let iter = [2, 3].into_iter().inspect(|x| assert_ne!(*x, 3));
    assert!(catch_unwind(AssertUnwindSafe(|| data.extend(iter))).is_err());
    assert_eq!(data.as_slice(), &[1, 2]);
}

#[test]
fn panicking_predicate_leaves_nonempty_vector_intact() {
    let mut data: AtLeastVec<u8, 2> = [1, 2].into();
    data.push(3);
    let result = catch_unwind(AssertUnwindSafe(|| {
        data.retain(|x| {
            assert_ne!(*x, 3);
            false
        })
    }));
    assert!(result.is_err());
    assert_eq!(data.as_slice(), &[1, 2, 3]);
}

#[test]
fn full_range_insert_panics_before_mutating_on_invalid_index() {
    let mut data: NonEmptyVec<u8> = [1].into();
    assert!(catch_unwind(AssertUnwindSafe(|| data.insert(2, 9))).is_err());
    assert_eq!(data.as_slice(), &[1]);
}

#[test]
fn full_range_overflow_panics_but_a_declared_limit_returns_an_error() {
    let mut full = EmptyVec::from_vec(vec![(); usize::MAX]).unwrap();
    assert!(catch_unwind(AssertUnwindSafe(|| full.push(()))).is_err());
    assert_eq!(full.len(), usize::MAX);
    let mut bounded = EmptyBoundedVec::<(), { usize::MAX }>::from_vec(full.into_vec()).unwrap();
    assert_eq!(bounded.push(()), Err(PushError(())));
}

#[test]
fn extrema_and_reduction_respect_empty_guarantees() {
    let empty = EmptyVec::<i32>::new();
    assert_eq!(empty.min_element(), None);
    assert_eq!(empty.max_element(), None);
    assert_eq!(empty.reduce(i32::max), None);
    let nonempty: NonEmptyVec<i32> = vec![2, 1, 3].try_into().unwrap();
    assert_eq!(nonempty.min_element(), &1);
    assert_eq!(nonempty.max_element(), &3);
    assert_eq!(nonempty.reduce(i32::max), 3);
}

#[test]
fn consuming_drain_preserves_bounds_allocator_and_order() {
    for start in 0..=4 {
        for end in start..=4 {
            let data: NonEmptyBoundedVec<u8, 4, 5, System> = [0, 1, 2, 3].into();
            let (mut rest, removed): (EmptyBoundedVec<u8, 5, System>, _) = data.drain(start..end);
            let mut expected = vec![0, 1, 2, 3];
            let taken: Vec<_> = expected.drain(start..end).collect();
            assert_eq!(rest.as_slice(), expected);
            assert_eq!(removed.as_slice(), taken);
            rest.push(4).unwrap();
        }
    }

    let data: NonEmptyVec<u8> = [7].into();
    let (rest, mut taken): (EmptyVec<_>, EmptyVec<_>) = data.drain(..);
    assert!(rest.is_empty());
    taken.push(8);
    assert_eq!(taken.as_slice(), &[7, 8]);
}

#[test]
fn in_place_drain_checks_before_mutation() {
    let mut data: BoundedVec<u8, 2, 5> = vec![1, 2, 3, 4].try_into().unwrap();
    assert!(data.try_drain(..).is_err());
    assert!(catch_unwind(AssertUnwindSafe(|| data.try_drain(1..=usize::MAX))).is_err());
    assert_eq!(data.as_slice(), &[1, 2, 3, 4]);
    let removed: EmptyBoundedVec<u8, 5> = data.try_drain(1..=2).unwrap();
    assert_eq!(removed.as_slice(), &[2, 3]);
    core::mem::forget(data.try_drain(0..0).unwrap());
    assert_eq!(data.as_slice(), &[1, 4]);
}

#[test]
fn mapping_preserves_the_witness_and_filtering_weakens_only_the_minimum() {
    let empty: EmptyBoundedVec<u8, 3> = EmptyBoundedVec::new();
    let mapped: EmptyBoundedVec<_, 3> = empty.mapped(u16::from);
    assert!(mapped.try_non_empty().is_err());

    let data: AtLeastVec<u8, 3> = [2, 2, 4].into();
    let unique: NonEmptyVec<_> = data.deduplicated();
    assert_eq!(unique.as_slice(), &[2, 4]);
    let mut result: EmptyVec<_> = unique.filter_mapped(|x| x.checked_sub(5));
    result.push(3);
    let nonempty: NonEmptyVec<_> = result.try_non_empty().unwrap();
    assert_eq!(nonempty.first(), &3);
    assert!(nonempty.filtered(|_| false).is_empty());
}

#[test]
fn changing_bounds_reuses_storage() {
    let data: BoundedVec<u8, 2, 3> = [1, 2].into();
    let ptr = data.as_slice().as_ptr();
    let wider: BoundedVec<u8, 1, 6> = data.widen();
    assert!(wider.clone().try_narrow::<3, 4>().is_err());
    let mut pair: FixedVec<u8, 2> = wider.try_narrow::<2, 3>().unwrap().try_fixed().unwrap();
    assert_eq!(pair.as_array().as_ptr(), ptr);
    pair.as_mut_array().reverse();
    let mapped: FixedVec<u16, 2> = pair.mapped(u16::from);
    assert_eq!(mapped.into_array(), [2, 1]);

    let zero: FixedVec<u8, 0> = [].into();
    assert_eq!(zero.into_array(), [0u8; 0]);
}
