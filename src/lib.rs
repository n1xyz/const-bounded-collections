//! Vectors with inclusive length bounds, backed by `alloc::vec::Vec`.
//!
//! | Type | Length | Growth | Removal |
//! | --- | --- | --- | --- |
//! | [`EmptyBoundedVec`] | `0..=U` | Checked | Unrestricted |
//! | [`BoundedVec`] | `L..=U` with `L > 0` | Checked | Checked |
//! | [`EmptyVec`] | `0..=usize::MAX` | Standard | Unrestricted |
//! | [`NonEmptyVec`] | `1..=usize::MAX` | Standard | Checked |
//! | [`AtLeastVec`] | `L..=usize::MAX` with `L > 0` | Standard | Checked |
//! | [`FixedVec`] | Exactly `N` | Unavailable | Unavailable |
//!
//! Checked operations return a `Result` for length violations. An explicit
//! upper bound stays checked even if it equals `usize::MAX`. Standard growth
//! follows `Vec` and panics on capacity overflow. These policies are independent
//! of serialization features.
//!
//! # Panic safety
//!
//! **Panic-unsafe** marks calls that can unwind. Each **Panics** section
//! describes the trigger and whether partial changes can remain. Length bounds
//! hold across unwinding, even when an operation cannot roll back its work.
//! This is separate from Rust memory safety. The crate forbids unsafe code.
//!
//! ```
//! use const_bounded_collections::{BoundedVec, EmptyBoundedVec, PushError};
//! let mut data: BoundedVec<u8, 2, 3> = [1, 2].into();
//! data.push(3).unwrap();
//! assert_eq!(data.push(4), Err(PushError(4)));
//! assert!(data.try_drain(..).is_err());
//! let (rest, taken): (EmptyBoundedVec<_, 3>, _) = data.drain(..);
//! assert!(rest.is_empty());
//! assert_eq!(taken.as_slice(), &[1, 2, 3]);
//! ```

#![no_std]
// Coding conventions
#![forbid(unsafe_code)]
#![deny(non_upper_case_globals)]
#![deny(non_camel_case_types)]
#![deny(non_snake_case)]
#![deny(unused_mut)]
#![deny(dead_code)]
#![deny(unused_imports)]
#![deny(missing_docs)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::missing_panics_doc)]

extern crate alloc;

mod bounded_vec;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

pub use crate::bounded_vec::*;
