//! Pure HID/BLE report parsers, one module per protocol family.
//!
//! # Parser convention
//!
//! Every protocol module exposes `pub fn parse(report: &[u8]) -> Option<Reading>` and obeys:
//!
//! 1. Pure: no I/O, no clock, no globals, no logging. Same bytes in, same result out.
//! 2. Never panics on any input. Unknown, short, or out-of-range data returns `None`.
//! 3. No `unsafe` (crate is `#![forbid(unsafe_code)]`).
//! 4. Byte order and offsets cite the source (spec section or the Battery Hub test file it came from) in a comment.
//! 5. Unit tests use real captured bytes (Battery Hub `test/*.test.js` fixtures where they
//!    exist), including at least one short/truncated report.
//! 6. One cargo-fuzz target per parser.
//! 7. I/O (open, write allow-listed query, read with timeout) lives in a separate wrapper,
//!    never inside `parse`.
//!
//! Rule 2 is enforced by lint: indexing, `unwrap`, `expect`, `panic!` and unchecked
//! arithmetic are denied outside tests. Use `get()`, slice patterns and `checked_*`/`wrapping_*`.
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::arithmetic_side_effects
    )
)]

pub mod gatt_battery;
