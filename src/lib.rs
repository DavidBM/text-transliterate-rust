//! Unicode to ASCII transliteration with locale rules, in safe Rust.
//!
//! This crate turns text such as `Grüße`, `Привет`, or `你好` into ASCII. A
//! conversion is one synchronous call. The tables are compiled into the
//! crate, so a build gives the same output on every platform, and it needs
//! no system library, locale file, or other dependency at run time.
//!
//! # Quick start
//!
//! ```
//! use text_transliterate::transliterate;
//!
//! assert_eq!(transliterate("Straße in Zürich"), "Strasse in Zurich");
//! # #[cfg(feature = "all-scripts")]
//! assert_eq!(transliterate("Привет, 你好"), "Privet, NiHao");
//! ```
//!
//! [`transliterate`] returns a [`Cow<str>`](alloc::borrow::Cow). Text that is
//! already ASCII comes back borrowed, with no allocation.
//!
//! # Which function to use
//!
//! | To | Use |
//! | --- | --- |
//! | Convert with the neutral rules | [`transliterate`] |
//! | Use a locale's spellings, such as `ü` → `ue` | [`Transliterator::new`] |
//! | Fail on a character that has no mapping | [`try_transliterate`], [`Transliterator::try_transliterate`] |
//! | Append to a `String` you already have | [`Transliterator::transliterate_into`] |
//! | Write to any [`core::fmt::Write`] without allocating | [`Transliterator::write_transliteration`] |
//! | Replace some text your own way | [`Transliterator::with_rules`] |
//!
//! # Locales
//!
//! The neutral profile removes accents and expands ligatures: `ä` becomes
//! `a`, and `ß` becomes `ss`. Some languages spell these differently, and a
//! locale selects their rules:
//!
//! ```
//! use text_transliterate::Transliterator;
//!
//! # #[cfg(feature = "de")] {
//! let german = Transliterator::new("de-DE")?;
//! assert_eq!(german.transliterate("Grüße aus Köln"), "Gruesse aus Koeln");
//! // A decomposed umlaut, `a` followed by U+0308, gives the same result.
//! assert_eq!(german.transliterate("Ma\u{308}dchen"), "Maedchen");
//! # }
//!
//! # #[cfg(feature = "da")] {
//! let danish = Transliterator::new("da_DK")?;
//! assert_eq!(danish.transliterate("Smørrebrød på Ærø"), "Smoerrebroed paa AEroe");
//! # }
//! # Ok::<(), text_transliterate::TransliterationError>(())
//! ```
//!
//! The rules come from the locale files of GNU libc 2.43. See
//! [`Transliterator::new`] for the names it accepts.
//!
//! # How a character is converted
//!
//! Text is converted from left to right. At each position the first of
//! these that applies is used:
//!
//! 1. One of your own rules, if you set any with
//!    [`Transliterator::with_rules`]. The longest match wins.
//! 2. A rule of the locale that replaces several characters at once, such
//!    as Ukrainian `зг` → `zgh`.
//! 3. ASCII is copied unchanged.
//! 4. The locale's rule for the character, or else the rule that all
//!    locales share.
//! 5. The table for the character's script. These come from
//!    [AnyAscii](https://github.com/anyascii/anyascii) and cover what glibc
//!    leaves out, such as Cyrillic, Greek, Han, kana, Hangul, Arabic, and
//!    emoji.
//! 6. Otherwise the character is unmapped.
//!
//! # Unmapped characters
//!
//! A character with no mapping becomes `?`, so the output is always ASCII.
//! There are two other choices:
//!
//! ```
//! use text_transliterate::{try_transliterate, Transliterator, Unmapped};
//!
//! // U+10FFFF is a noncharacter, so no table maps it.
//! let input = "a\u{10FFFF}b";
//! assert_eq!(text_transliterate::transliterate(input), "a?b");
//!
//! // Leave it out.
//! let dropping = Transliterator::default().with_unmapped(Unmapped::Drop);
//! assert_eq!(dropping.transliterate(input), "ab");
//!
//! // Or stop and report it.
//! let error = try_transliterate(input).unwrap_err();
//! assert_eq!((error.character, error.byte_offset), ('\u{10FFFF}', 1));
//! ```
//!
//! # What to expect from the output
//!
//! Transliteration is an approximation, made one character at a time:
//!
//! - It does not look at context. `東京` becomes `DongJing`, the Mandarin
//!   reading, in Japanese text too.
//! - It loses information. `Müller` and `Muller` give the same neutral
//!   output, so the result cannot be turned back.
//! - It is ASCII, not an identifier. `½` becomes ` 1/2 ` and `🚀` becomes
//!   `:rocket:`, so a slug or file name needs its own clean-up afterwards.
//!
//! It suits search keys, sorting, slugs, and systems that accept only ASCII.
//!
//! # Cargo features
//!
//! The default build includes everything: `all-glibc` and `all-scripts`.
//! To make the binary smaller, turn the defaults off and name what you
//! need:
//!
//! ```toml
//! [dependencies]
//! text-transliterate = { version = "5", default-features = false, features = ["de", "ru"] }
//! ```
//!
//! | Feature | Adds |
//! | --- | --- |
//! | a language code, such as `de`, `ru`, or `ja` | that language's own rules, and the tables of the scripts it is written in |
//! | `all-glibc` | the rules of every locale that has its own |
//! | `script-latin`, `script-cyrillic`, `script-greek`, `script-arabic`, `script-hebrew`, `script-han`, `script-kana`, `script-hangul`, `script-indic`, `script-southeast-asian`, `script-ethiopic`, `script-armenian`, `script-georgian`, `script-symbols`, `script-other` | the table of one script |
//! | `all-scripts` | every script table, and a faster loop for the neutral profile |
//! | `unsafe-speed` | faster `String` output through `unsafe` code; off by default |
//!
//! With no features at all, the rules that all locales share are still
//! there, which is enough for Latin text. A locale whose rules were left
//! out is reported by name
//! ([`TransliterationError::LocaleFeatureDisabled`]), and a character whose
//! script table was left out is unmapped.
//!
//! ## Speed mode
//!
//! The crate contains no `unsafe` code unless you turn on `unsafe-speed`:
//!
//! ```toml
//! [dependencies]
//! text-transliterate = { version = "5", features = ["unsafe-speed"] }
//! ```
//!
//! The feature changes no output. It makes [`transliterate`],
//! [`try_transliterate`], and [`Transliterator::transliterate_into`] write
//! straight into the spare capacity of the output `String`, where the safe
//! build fills a small array, checks that it is UTF-8, and copies it over.
//! The README lists the measured gain for each sample. It applies to the
//! neutral profile in builds with `all-scripts`, which the default features
//! include, and other conversions run the safe code.
//!
//! All of the `unsafe` code is in one file, `src/unchecked.rs`, which
//! states why each block is sound. That argument does not depend on the
//! generated tables or on any code outside the file. CI runs the tests
//! under [Miri](https://github.com/rust-lang/miri) with the feature on.
//!
//! Cargo features are shared across a build. If any crate in your
//! dependency tree turns `unsafe-speed` on, every user of this crate in
//! that build gets it.
//!
//! # `no_std`
//!
//! The crate is `no_std` and needs `alloc` for the functions that return or
//! grow a `String`. [`Transliterator::write_transliteration`] does not
//! allocate, so it can write into a fixed buffer.
//!
//! # Panics and safety
//!
//! No function in this crate panics, whatever the text, locale name, or
//! custom rules. Two failures remain, and both lie outside it: an
//! allocation can fail in the functions that return or grow a `String`, and
//! your own [`core::fmt::Write`] sink can panic.
//!
//! CI enforces this twice. Clippy rejects indexing, slicing, unwrapping,
//! panicking macros, and unchecked arithmetic in the source. The
//! `proofs/no-panic` crate then checks the compiled code, with a build that
//! links only when the optimizer finds no reachable panic.
//!
//! The default build forbids `unsafe` code. Only the
//! [`unsafe-speed`](#speed-mode) feature adds any.

#![no_std]
// `unsafe` is forbidden unless the `unsafe-speed` feature asks for it. With
// the feature, it is still denied everywhere but in `src/unchecked.rs`, and
// every block there has to state why it is sound.
#![cfg_attr(not(feature = "unsafe-speed"), forbid(unsafe_code))]
#![cfg_attr(feature = "unsafe-speed", deny(unsafe_code))]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block
)]
#![warn(missing_docs)]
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

mod engine;
mod error;

pub use engine::{
    transliterate, try_transliterate, CustomTransliterator, Transliterator, Unmapped,
};
pub use error::{CustomRuleError, TransliterationError, UnmappedCharacter};
