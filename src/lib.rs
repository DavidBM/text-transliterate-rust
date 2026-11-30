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
//! assert_eq!(danish.transliterate("Smørrebrød på Ærø"), "Smoerrebroed paa Aeroe");
//! # }
//!
//! # #[cfg(feature = "el")] {
//! // Greek follows ELOT 743, the standard of Greek passports.
//! let greek = Transliterator::new("el_GR")?;
//! assert_eq!(greek.transliterate("Ευάγγελος Μπάμπης"), "Evangelos Bampis");
//! # }
//!
//! # #[cfg(feature = "uk")] {
//! // Ukrainian follows the Ukrainian standard of 2010.
//! let ukrainian = Transliterator::new("uk_UA")?;
//! assert_eq!(ukrainian.transliterate("Юрій Гаєвич"), "Yurii Haievych");
//! # }
//! # Ok::<(), text_transliterate::TransliterationError>(())
//! ```
//!
//! See [`Transliterator::new`] for the names it accepts.
//!
//! # Where the spellings come from
//!
//! - **The neutral profile** spells every character as
//!   [AnyAscii](https://github.com/anyascii/anyascii) 0.3.3 does. There are
//!   39 exceptions, which keep the spelling of GNU libc: currency signs
//!   (`¥` is `JPY`), arrows (`→` is `->`), and negated signs (`≠` is
//!   `!=`). A test compares every character with the `any_ascii` crate,
//!   and `tests/data/anyascii-differences.tsv` lists the exceptions.
//! - **A locale** adds the rules that the locale files of GNU libc 2.43
//!   give to that locale alone, such as German `ä` to `ae`. Where those
//!   rules are wrong for the language, the crate departs from them. The
//!   README lists the cases: Hungarian `ő` to `o"`, for one.
//! - **The Greek locales** follow ELOT 743, which GNU libc does not have.
//!   It reads some pairs of letters together: `ου` is `ou`, `μπ` is `b` at
//!   the start of a word, and `αυ` is `av` or `af`.
//! - **The Ukrainian locales** follow the Ukrainian standard of 2010:
//!   `є ї й ю я` are `ye yi y yu ya` at the start of a word and
//!   `ie i i iu ia` elsewhere.
//!
//! Two kinds of replacement are fitted to their neighbours, in every
//! profile:
//!
//! ```
//! use text_transliterate::transliterate;
//!
//! # #[cfg(feature = "all-scripts")] {
//! // A capital that becomes several letters takes the case of the word.
//! assert_eq!(transliterate("Жуков, ЖУКОВ"), "Zhukov, ZHUKOV");
//! assert_eq!(transliterate("Æsir, ÆSIR"), "Aesir, AESIR");
//! // A fraction gets a space after a digit, so `12½` does not read `121/2`.
//! assert_eq!(transliterate("12½ and ½"), "12 1/2 and 1/2");
//! # }
//! ```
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
//! 5. The table for the character's script, such as Cyrillic, Greek, Han,
//!    kana, Hangul, Arabic, or emoji.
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
//! - It does not know the language of the text. `東京` becomes `DongJing`,
//!   the Mandarin reading, in Japanese text too.
//! - It loses information. `Müller` and `Muller` give the same neutral
//!   output, so the result cannot be turned back.
//! - It is ASCII, not an identifier. `½` becomes `1/2` and `🚀` becomes
//!   `:rocket:`, so a slug or file name needs its own clean-up afterwards.
//!
//! It suits search keys, sorting, slugs, and systems that accept only ASCII.
//!
//! # Stability
//!
//! The output is part of the API. A release that changes the output for
//! any input that converted before is a major release, and `CHANGELOG.md`
//! lists every such change. The output does not depend on the Rust version
//! or on the host. Cargo features decide which characters a build maps, and
//! never how one is spelled.
//!
//! # Cargo features
//!
//! The default build includes everything: `all-glibc` and `all-scripts`.
//! To make the binary smaller, turn the defaults off and name what you
//! need:
//!
//! ```toml
//! [dependencies]
//! text-transliterate = { version = "6", default-features = false, features = ["de", "ru"] }
//! ```
//!
//! | Feature | Adds |
//! | --- | --- |
//! | a language code, such as `de`, `ru`, or `ja` | that language's own rules, and the tables of the scripts it is written in |
//! | `all-glibc` | the rules of every locale that has its own |
//! | `script-latin`, `script-cyrillic`, `script-greek`, `script-arabic`, `script-hebrew`, `script-han`, `script-kana`, `script-hangul`, `script-indic`, `script-southeast-asian`, `script-ethiopic`, `script-armenian`, `script-georgian`, `script-symbols`, `script-other` | the table of one script |
//! | `all-scripts` | every script table, and a faster loop for the neutral profile |
//!
//! With no features at all, the rules that all locales share are still
//! there, which is enough for Latin text. A locale whose rules were left
//! out is reported by name
//! ([`TransliterationError::LocaleFeatureDisabled`]), and a character whose
//! script table was left out is unmapped.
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
//! The crate contains no `unsafe` code, and the compiler forbids any.

#![no_std]
#![forbid(unsafe_code)]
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
