use super::*;

#[cfg(feature = "borsh")]
#[test]
fn borsh_checks_empty_and_full_range_lengths() {
    use borsh::from_slice;

    type Small = EmptyBoundedVec<u8, 2>;
    assert!(from_slice::<Small>(&[0]).unwrap().is_empty());
    assert_eq!(from_slice::<Small>(&[2, 4, 5]).unwrap().as_slice(), &[4, 5]);
    assert!(from_slice::<Small>(&[3, 4, 5, 6]).is_err());
    assert!(from_slice::<Small>(&[2, 4]).is_err());
    assert!(from_slice::<NonEmptyVec<u8>>(&[0; 4]).is_err());
    let data = from_slice::<NonEmptyVec<u8>>(&[1, 0, 0, 0, 7]).unwrap();
    assert_eq!(borsh::to_vec(&data).unwrap(), [1, 0, 0, 0, 7]);
}

#[cfg(feature = "borsh")]
#[test]
fn borsh_checks_the_length_returned_by_the_element_decoder() {
    use borsh::io::{Read, Result};

    enum Item {
        First,
        Second,
    }

    impl borsh::BorshDeserialize for Item {
        fn deserialize_reader<R: Read>(_: &mut R) -> Result<Self> {
            Ok(Self::First)
        }

        fn vec_from_reader<R: Read>(_: u32, _: &mut R) -> Result<Option<Vec<Self>>> {
            Ok(Some(vec![Self::Second]))
        }
    }

    // The decoder returned one item for a two-item prefix, even within valid bounds.
    assert!(borsh::from_slice::<BoundedVec<Item, 1, 3>>(&[2]).is_err());
    assert!(borsh::from_slice::<BoundedVec<Item, 2, 3>>(&[2]).is_err());
}

#[cfg(feature = "borsh")]
#[test]
fn borsh_rejects_zero_sized_items() {
    let data: BoundedVec<(), 1, 2> = [()].into();
    assert!(borsh::to_vec(&data).is_err());
    assert!(borsh::from_slice::<BoundedVec<(), 1, 2>>(&[1]).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn serde_respects_full_range_and_fixed_lengths() {
    use serde_json::from_str;

    assert!(from_str::<EmptyVec<u8>>("[]").unwrap().is_empty());
    assert!(from_str::<NonEmptyVec<u8>>("[]").is_err());
    assert_eq!(*from_str::<NonEmptyVec<u8>>("[3]").unwrap().first(), 3);
    type Pair = FixedVec<u8, 2>;
    assert_eq!(from_str::<Pair>("[1,2]").unwrap().as_slice(), &[1, 2]);
    assert!(from_str::<Pair>("[1]").is_err());
    assert!(from_str::<Pair>("[1,2,3]").is_err());
}

#[cfg(feature = "arbitrary")]
#[test]
fn arbitrary_supports_the_full_upper_bound() {
    use proptest::prelude::*;
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;

    let mut runner = TestRunner::deterministic();
    let sample = any::<NonEmptyVec<u8>>()
        .new_tree(&mut runner)
        .unwrap()
        .current();
    assert!(!sample.as_slice().is_empty());
}
