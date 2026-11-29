//! Numbers with uncertainty: first-order propagation with full correlation tracking.
//!
//! This crate is at its start. `PLAN.md` in the repository lists the rows that build it.
//! It is `no_std` without the default feature `std`, and it allocates nothing in that mode
//! once row UNC-5 is done.
#![cfg_attr(not(feature = "std"), no_std)]

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(!super::VERSION.is_empty());
    }
}
