//! Fast, local transliteration from Unicode to ASCII with embedded locale rules.
//!
//! Use [transliterate()] for a synchronous conversion with the neutral locale.
//!
//! The default build includes all locale and supplementary script data.
//! Select a smaller build with Cargo features such as `de` or
//! `script-cyrillic`. Use [Transliterator] to reuse a locale, write to a sink,
//! or apply custom rules. Use [try_transliterate()] to reject unmapped input.
//! This crate uses `core` and `alloc` and has no runtime dependencies.
//!
//! Conversion does not panic for any text, locale name, or custom rule. The
//! exceptions lie outside the crate: a failed allocation in the functions
//! that return or grow a `String`, and a panic in the caller's own sink.

#![no_std]
#![forbid(unsafe_code)]
// These lints reject the constructs that could panic: indexing, slicing,
// unwrapping, panicking macros, and unchecked arithmetic. `proofs/no-panic`
// checks the compiled code as well.
#![cfg_attr(
    not(test),
    forbid(
        clippy::arithmetic_side_effects,
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::string_slice,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        clippy::unwrap_used,
    )
)]

extern crate alloc;

mod transliterate;

pub use transliterate::{
    transliterate, try_transliterate, CustomRuleError, CustomTransliterator, TextTransliterate,
    TransliterationError, Transliterator, Unmapped, UnmappedCharacter,
};
