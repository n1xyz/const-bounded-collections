[![Coverage Status](https://coveralls.io/repos/github/ergoplatform/bounded-vec/badge.svg?branch=develop)](https://coveralls.io/github/ergoplatform/bounded-vec?branch=develop)
[![Latest Version](https://img.shields.io/crates/v/bounded-vec.svg)](https://crates.io/crates/bounded-vec) [![Documentation](https://docs.rs/bounded-vec/badge.svg)](https://docs.rs/crate/bounded-vec)

## const-bounded-collections

`BoundedVec` wraps a Rust `Vec` with inclusive length bounds. The crate requires
Rust 1.100 or newer and supports `#![no_std]` with `alloc`.

| Type | Length | Adding elements | Removing elements |
| --- | --- | --- | --- |
| `EmptyBoundedVec<T, U>` | `0..=U` | Returns `Result` | Like `Vec` |
| `BoundedVec<T, L, U>` | `L..=U`, positive `L` | Returns `Result` | Checks `L` |
| `EmptyVec<T>` | `0..=usize::MAX` | Like `Vec` | Like `Vec` |
| `NonEmptyVec<T>` | `1..=usize::MAX` | Like `Vec` | Keeps at least one |
| `AtLeastVec<T, L>` | `L..=usize::MAX`, positive `L` | Like `Vec` | Checks `L` |
| `FixedVec<T, N>` | Exactly `N` | Unavailable | Unavailable |

An explicit upper bound is always checked, even when `U` is `usize::MAX`.
Use the full-range aliases for standard `Vec` growth, which panics on
capacity overflow. Serialization features do not change these policies.

## Choosing a minimum length

Nonempty vectors return references directly from `first` and `last`.
Possibly empty vectors return `Option` and also provide `is_empty` and `clear`.
All vectors offer `as_mut_slice()` for operations such as sorting, reversing
and swapping elements without changing the length.

```rust
use const_bounded_collections::{BoundedVec, EmptyBoundedVec, PushError};

let mut items: BoundedVec<u8, 2, 3> = [1, 2].into();
items.push(3).unwrap();
assert_eq!(items.push(4), Err(PushError(4)));
assert_eq!(*items.first(), 1);

// Keep the original minimum. Rejection leaves the contents untouched.
assert!(items.try_drain(..).is_err());
assert_eq!(items.as_slice(), &[1, 2, 3]);

// Give up the minimum. Both results can now be empty.
let (rest, taken): (EmptyBoundedVec<_, 3>, _) = items.drain(..);
assert_eq!(rest.first(), None);
assert_eq!(taken.as_slice(), &[1, 2, 3]);
```

For nonempty input, `drain` consumes the vector and returns `(remaining, removed)`.
Both outputs retain the original upper bound. For possibly empty input,
`drain` borrows the vector and returns the standard `Vec` drain iterator.

## Panic safety

The API docs mark operations that can unwind as **Panic-unsafe** under
**Panics**. A bounds error leaves the original contents intact. A panic can
leave partial changes, such as items already appended by a panicking iterator.
The length stays within the declared bounds in either case. All methods are
safe Rust.

## Allocators

Bounded vectors use `Global` by default. To use a different allocator, pass a
`Vec<T, A>` to `from_vec` or `try_into`. The conversion keeps the original allocation.

```rust
use const_bounded_collections::NonEmptyBoundedVec;
use std::alloc::System;

let mut items = Vec::new_in(System);
items.extend([1u8, 2]);
let data: NonEmptyBoundedVec<u8, 2, 4, System> = items.try_into().unwrap();
let doubled: Vec<u8, System> = data.mapped(|x| x * 2).to_vec();
assert_eq!(doubled, [2, 4]);
```

Mapping, enumeration and nonempty draining require a cloneable allocator.
The standard borrowing `drain` iterator requires `Global` on Rust 1.100.
Serde and Borsh can serialize vectors with any allocator. Deserialization
and proptest generation use `Global`. Borsh rejects lengths above `u32::MAX`
and zero-sized element types.

## Crate features
- no `default = []` features
- optional(non-default) [serde](https://serde.rs/) feature that adds serialization to `BoundedVec`.
- optional(non-default) `schemars` feature that adds JSON schema support via [schemars](https://graham.cool/schemars) (requires `serde`).
- optional(non-default) `arbitrary` feature that adds `proptest::Arbitrary` implementation to `BoundedVec`.
- optional(non-default) `borsh` feature that adds `borsh` binary encoding, decoding and schema


## Changelog
See [CHANGELOG.md](CHANGELOG.md).

## Contributing
See [Contributing](CONTRIBUTING.md) guide.
