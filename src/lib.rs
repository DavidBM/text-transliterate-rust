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
//! | Convert the name of a person: letters only, with capitals, in every spelling in use | [`NameTransliterator`] |
//! | Write a name as the machine-readable zone of a passport has it | [`Icao9303`] |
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
//! // Greek follows ELOT 743, the standard of Greek passports. Every
//! // profile reads Greek this way, so the locale is not needed for it.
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
//! - **The neutral profile** spells a character as
//!   [AnyAscii](https://github.com/anyascii/anyascii) 0.3.3 does, unless
//!   that is wrong for every language that writes the character. Every
//!   difference is listed with its reason in
//!   `tests/data/anyascii-differences.tsv`, and a test compares the list
//!   with the `any_ascii` crate. The differences are of three kinds:
//!   currency signs, arrows, and negated signs, which keep the spelling of
//!   GNU libc (`¥` is `JPY`, `→` is `->`, `≠` is `!=`); the syllables of
//!   Hangul, which are spelled as they sound; and single characters of the
//!   scripts in the next section.
//! - **A locale** writes what a reader of the language expects. The rules
//!   come from the country's own standard where there is one, and
//!   otherwise from the locale files of GNU libc 2.43, such as German `ä`
//!   to `ae`. The README names the source for each locale.
//!
//! # Scripts that are read in context
//!
//! In many scripts a character is spelled by what stands beside it. The
//! crate reads these together, in every profile:
//!
//! ```
//! use text_transliterate::transliterate;
//!
//! # #[cfg(feature = "all-scripts")] {
//! // Japanese kana: a small kana changes the syllable before it, a
//! // doubling mark doubles the consonant after it, and a voicing mark
//! // belongs to the kana before it.
//! assert_eq!(transliterate("きょうこ"), "kyouko");
//! assert_eq!(transliterate("がっこう"), "gakkou");
//! assert_eq!(transliterate("ｼﾞｮﾝ・ｽﾐｽ"), "jon sumisu");
//! // The long vowel mark repeats the vowel before it.
//! assert_eq!(transliterate("ユーコ"), "yuuko");
//! // Korean: a syllable is spelled as it sounds, also in decomposed text,
//! // and a word with the sound changes between its syllables.
//! assert_eq!(transliterate("박"), "Bak");
//! assert_eq!(transliterate("종로구, 독립문"), "Jongnogu, Dongnimmun");
//! // Greek: the pairs of letters that ELOT 743 reads together.
//! assert_eq!(transliterate("Γεωργίου Σταύρος"), "Georgiou Stavros");
//! // Arabic: alif is a long vowel, and a doubling mark doubles its letter.
//! assert_eq!(transliterate("مُحَمَّد"), "muhammad");
//! // Hebrew: a letter is read with its points.
//! assert_eq!(transliterate("שָׁלוֹם"), "shalom");
//! // The scripts of India: a consonant carries a vowel that is not written.
//! assert_eq!(transliterate("विजय शर्मा"), "vijay sharma");
//! // Thai: a syllable is read as a whole.
//! assert_eq!(transliterate("สมชาย"), "somchai");
//! // Armenian: `ու` is one vowel.
//! assert_eq!(transliterate("Արտուր"), "Artur");
//! # }
//! ```
//!
//! A locale changes the reading where its language differs:
//!
//! ```
//! use text_transliterate::Transliterator;
//!
//! # #[cfg(feature = "all-locales")] {
//! // Korean reads a Han character in Korean, and Hong Kong in Cantonese.
//! assert_eq!(Transliterator::new("ko")?.transliterate("金敏俊"), "Gimminjun");
//! assert_eq!(Transliterator::new("zh-HK")?.transliterate("陳大文"), "ChanTaiMan");
//! // No rule can read a Japanese name in kanji, so a kanji is unmapped.
//! assert!(Transliterator::new("ja")?.try_transliterate("山田").is_err());
//! // Persian reads the Arabic script in its own way.
//! assert_eq!(Transliterator::new("fa")?.transliterate("رضا"), "rza");
//! // Bulgarian, Macedonian, Russian, Georgian, and Armenian are spelled
//! // as their speakers spell them.
//! assert_eq!(Transliterator::new("bg")?.transliterate("Христо"), "Hristo");
//! assert_eq!(Transliterator::new("mk")?.transliterate("Ѓорѓи"), "Gjorgji");
//! assert_eq!(Transliterator::new("ru")?.transliterate("Наталья"), "Natalya");
//! assert_eq!(Transliterator::new("ka")?.transliterate("წერეთელი"), "tsereteli");
//! assert_eq!(Transliterator::new("hy")?.transliterate("Երևան"), "Yerevan");
//! # }
//! # Ok::<(), text_transliterate::TransliterationError>(())
//! ```
//!
//! Writing leaves things out that no rule can put back. Arabic and Hebrew
//! are written without their short vowels, so `محمد` is `mhmd` here, and
//! `Mohamed` from [`NameTransliterator`], which knows the common names. A
//! script that marks no syllables or words is read by rules that are right
//! most of the time. The README says how often, measured on real names.
//!
//! Korean is read as words, with the sound changes between the syllables
//! of a word: `종로` is `Jongno`. The name of a person has none, by the
//! same standard. Convert a name with [`NameTransliterator`].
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
//! # Names of people
//!
//! [`NameTransliterator`] converts a family name or the given names of a
//! person. The result has letters only, with a capital where a reader
//! expects one, and a family name gets the reading it has as a name. For
//! matching, it returns every spelling in use:
//!
//! ```
//! use text_transliterate::NameTransliterator;
//!
//! # #[cfg(all(feature = "all-locales", feature = "all-scripts"))] {
//! let names = NameTransliterator::default();
//! assert_eq!(names.family("さとう")?, "Satou");
//! assert_eq!(names.family_variants("さとう")?, ["Satou", "Sato", "Satoh"]);
//! assert_eq!(names.family_variants("김")?, ["Gim", "Kim"]);
//! assert_eq!(names.given("민준")?, "Minjun");
//! // A common Arabic or Hebrew name, which is written without its vowels.
//! assert_eq!(names.given("محمد")?, "Mohamed");
//! assert_eq!(names.given("عبد الله")?, "Abdullah");
//! assert_eq!(names.given("יוסף")?, "Yosef");
//!
//! let chinese = NameTransliterator::new("zh-CN")?;
//! assert_eq!(chinese.family("曾")?, "Zeng");
//! assert_eq!(chinese.given("曾")?, "Ceng");
//!
//! let taiwanese = NameTransliterator::new("zh-TW")?;
//! assert_eq!(taiwanese.family_variants("張")?, ["Chang", "Zhang"]);
//!
//! let russian = NameTransliterator::new("ru")?;
//! assert_eq!(russian.given_variants("Юлия")?, ["Yuliya", "Iuliia"]);
//! # }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Names in a machine-readable zone
//!
//! [`Icao9303`] is a separate converter for one job: to write a name as
//! ICAO Doc 9303 puts it in the machine-readable zone (MRZ) of a passport
//! or an identity card. The output has only `A` to `Z`, with `<` between
//! the parts of a name and `<<` between the family name and the given
//! names.
//!
//! ```
//! use text_transliterate::icao9303::{Alternative, Icao9303, Practice, Strictness};
//!
//! let mrz = Icao9303::default();
//! assert_eq!(mrz.name("Eriksson", "Anna Maria")?, "ERIKSSON<<ANNA<MARIA");
//! assert_eq!(mrz.name("D’Artagnan", "Marie-Élise")?, "DARTAGNAN<<MARIE<ELISE");
//!
//! // The standard has spellings of their own for Belarusian, Bulgarian,
//! // Macedonian, Serbian, and Ukrainian.
//! let ukrainian = Icao9303::new("uk")?;
//! assert_eq!(ukrainian.name("Яременко", "Юлія")?, "YAREMENKO<<YULIIA");
//!
//! // `Ä`, `Å`, `Ñ`, `Ö`, and `Ü` have more than one spelling. Choose one,
//! // or get every spelling that a document can hold.
//! let escaped = mrz.with_alternative(Alternative::Escaped);
//! assert_eq!(escaped.name("CAÑON", "Térèsa")?, "CANXXON<<TERESA");
//! assert_eq!(
//!     mrz.name_variants("Cañon", "Zoë")?,
//!     ["CANON<<ZOE", "CANXXON<<ZOE"]
//! );
//!
//! // A letter that the tables of the standard do not have is an error.
//! // A lenient converter writes this crate's ordinary spelling for it.
//! assert!(mrz.name("Nguyễn", "Văn An").is_err());
//! let lenient = mrz.with_strictness(Strictness::Lenient);
//! assert_eq!(lenient.name("Nguyễn", "Văn An")?, "NGUYEN<<VAN<AN");
//!
//! // The tables are recommendations. Bulgaria writes names by its own rule.
//! let bulgarian = Icao9303::new("bg")?;
//! assert_eq!(bulgarian.identifier("Димитър")?, "DIMITIER");
//! let bulgarian = bulgarian.with_practice(Practice::National);
//! assert_eq!(bulgarian.identifier("Димитър")?, "DIMITAR");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! It is made for comparing a name that a person typed, or that a register
//! holds, with the name read from an MRZ. Know its limits:
//!
//! - It gives the spelling of the MRZ, not the Latin name printed on the
//!   document.
//! - It follows the tables of the eighth edition of the standard, of 2021.
//!   A State can write a name otherwise, and
//!   [`Icao9303::with_practice`] selects the State's rule where this crate
//!   has one. A document issued before a rule existed does not follow it.
//! - It does not cut or pad a name to the length of an MRZ line, and it
//!   does not have the Arabic table of the standard.
//! - A character that the two tables do not have is an error, unless you
//!   ask for a lenient conversion with [`Icao9303::with_strictness`].
//!   Nothing becomes `?`, and no letter is dropped in silence.
//!
//! The tables of the standard have gaps and misprints. [`Icao9303`] lists
//! each one and what this crate writes for it.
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
//! 3. The reading of a script whose characters are spelled by their
//!    neighbours, such as Japanese `きょ` → `kyo`. It can take several
//!    characters at once. A rule that the locale has for the character
//!    comes first.
//! 4. ASCII is copied unchanged.
//! 5. The locale's rule for the character, or else the rule that all
//!    locales share.
//! 6. The table for the character's script, such as Cyrillic, Greek, Han,
//!    or emoji.
//! 7. Otherwise the character is unmapped.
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
//! Transliteration is an approximation:
//!
//! - It does not know the language of the text. Without a locale, `東京`
//!   becomes `DongJing`, the Mandarin reading, in Japanese text too.
//! - It does not know words. Where a reading depends on the word, as for
//!   a Japanese kanji or an Arabic name without vowel marks, a rule gives
//!   the most likely letters or none.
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
//! The default build includes everything: `all-locales` and `all-scripts`.
//! To make the binary smaller, turn the defaults off and name what you
//! need:
//!
//! ```toml
//! [dependencies]
//! text-transliterate = { version = "8", default-features = false, features = ["de", "ru"] }
//! ```
//!
//! | Feature | Adds |
//! | --- | --- |
//! | a language code, such as `de`, `ru`, or `ja` | that language's own rules, and the tables of the scripts it is written in |
//! | `all-locales` | the rules of every locale that has its own. `all-glibc` is its name from before version 7, and still works |
//! | `script-latin`, `script-cyrillic`, `script-greek`, `script-arabic`, `script-hebrew`, `script-han`, `script-kana`, `script-hangul`, `script-indic`, `script-southeast-asian`, `script-ethiopic`, `script-armenian`, `script-georgian`, `script-symbols`, `script-other` | the table of one script |
//! | `all-scripts` | every script table, and a faster loop for the neutral profile |
//!
//! [`Icao9303`] does not depend on a feature: its two tables are in every
//! build.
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
//! allocate, so it can write into a fixed buffer. Neither does
//! [`Icao9303::write_name`].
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
    transliterate, try_transliterate, Content, CustomTransliterator, Icao9303, NameTransliterator,
    Transliterator, Unmapped,
};
pub use error::{CustomRuleError, Icao9303Error, TransliterationError, UnmappedCharacter};

pub mod icao9303 {
    //! Names as ICAO Doc 9303 writes them in the machine-readable zone of a
    //! passport or an identity card.
    //!
    //! [`Icao9303`] is the converter, and its documentation has the rules.
    //! The three enums are its settings:
    //!
    //! | Setting | Decides |
    //! | --- | --- |
    //! | [`Alternative`] | which spelling to write for `Ä`, `Å`, `Ñ`, `Ö`, and `Ü`, which the standard gives more than one |
    //! | [`Practice`] | the tables as the standard prints them, or the rule of the issuing State where it differs |
    //! | [`Strictness`] | whether a letter that the tables do not have is an error or is converted |
    //!
    //! ```
    //! use text_transliterate::icao9303::{Icao9303, Practice, Strictness};
    //!
    //! let mrz = Icao9303::new("bg")?
    //!     .with_practice(Practice::National)
    //!     .with_strictness(Strictness::Lenient);
    //! assert_eq!(mrz.name("Димитров", "Димитър")?, "DIMITROV<<DIMITAR");
    //! # Ok::<(), Box<dyn std::error::Error>>(())
    //! ```
    //!
    //! [`Icao9303`] and [`Icao9303Error`] are also at the root of the crate.

    pub use crate::engine::{Alternative, Icao9303, Practice, Strictness};
    pub use crate::error::Icao9303Error;
}
