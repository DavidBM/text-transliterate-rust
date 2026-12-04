//! The conversion engine: table lookups, output sinks, and the public types.
//!
//! # How a conversion runs
//!
//! Text is converted from left to right. At each position the engine takes
//! the first of these that applies:
//!
//! 1. A custom rule, the longest one that matches ([`matching_rule`]).
//! 2. A sequence rule of the locale, which replaces several characters at
//!    once, such as German `a` + U+0308 → `ae` ([`RuleTable::sequence`]). A
//!    profile that follows a [`Standard`] in code reads its letters here:
//!    Greek by ELOT 743 and Ukrainian by the standard of 2010.
//! 3. A character that is spelled by its neighbours, read in code (the
//!    `reading` module): Japanese `き` + `ょ` → `kyo`. A rule of the locale
//!    for the character comes first.
//! 4. An ASCII character, which is copied unchanged.
//! 5. The locale's rule for the character, or else the shared glibc rule,
//!    when its replacement is ASCII.
//! 6. The replacement from the script tables.
//! 7. A glibc rule whose replacement is not ASCII, when every character of
//!    that replacement converts by steps 5 and 6
//!    ([`Transliterator::append_replacement`]).
//! 8. Otherwise the character is unmapped: it becomes `?`, is dropped, or
//!    ends a strict conversion with an error.
//!
//! [`Transliterator::append`] is that loop. Steps 5 and 6 are
//! [`Transliterator::folded_scalar`].
//!
//! Two kinds of replacement are then fitted to their neighbours (the
//! `context` module): a capital letter that becomes several letters takes
//! the case of the letters around it, and a fraction gets a space in front
//! of it after a digit.
//!
//! # The tables
//!
//! `tools/generate.py` writes all of them.
//!
//! - `glibc::BASE` holds the rules that every locale shares. They cover the
//!   characters of the glibc `C` locale, spelled as AnyAscii spells them
//!   wherever the two differ, with a few listed exceptions.
//!   `glibc::profile` resolves a locale name to a table of the rules that
//!   glibc gives that locale alone. Both are [`RuleTable`]s.
//! - The script tables hold one ASCII approximation per character, taken
//!   from AnyAscii. They exist in two layouts. A build that selects some
//!   scripts gets one [`RuleTable`] per script (`scripts`). A build with
//!   every script gets a single table that also includes the ASCII rules of
//!   `glibc::BASE`, so one lookup answers steps 4 and 5 (the `packed`
//!   module).
//!
//! # No panics
//!
//! Nothing here indexes, slices, unwraps, or does unchecked arithmetic.
//! Every lookup returns an `Option`, and a miss reads as an unmapped
//! character. That holds for corrupt tables too, which is why some functions
//! handle cases the generated data never produces.

use crate::error::{CustomRuleError, TransliterationError, UnmappedCharacter};
use alloc::borrow::Cow;
use alloc::string::String;
use context::{Around, Kind, Shape};
use core::{convert::Infallible, fmt, str};
use reading::Reading;

pub use icao::{Alternative, Icao9303, Practice, Strictness};
pub use name::NameTransliterator;

#[path = "context.rs"]
mod context;
#[rustfmt::skip]
#[path = "generated_glibc.rs"]
mod glibc;
#[cfg(feature = "script-greek")]
#[path = "greek.rs"]
mod greek;
#[path = "icao.rs"]
mod icao;
#[path = "name.rs"]
mod name;
#[cfg(feature = "all-scripts")]
#[path = "packed.rs"]
mod packed;
#[path = "reading.rs"]
mod reading;
#[cfg(feature = "uk")]
#[path = "ukrainian.rs"]
mod ukrainian;
// A build with every script uses the packed table instead. Its tests keep
// these tables to check the packed table against.
#[cfg(all(feature = "script-data", any(test, not(feature = "all-scripts"))))]
#[rustfmt::skip]
#[path = "generated_scripts.rs"]
mod scripts;

/// A set of transliteration rules in the generator's binary format.
///
/// `records` holds the rules for single characters as little-endian `u32`
/// values, in two parts:
///
/// ```text
/// 256 slots   one per character from `direct` on, found by position:
///             from U+0080 in most tables, from U+0400 in a Cyrillic one
/// then rows   (character, replacement) pairs, sorted by character
/// ```
///
/// A replacement is packed as `offset << 8 | length`, a range of bytes in
/// `output`. An empty slot is `0xFFFF_FFFF`, which lies outside any `output`.
/// A replacement can be empty, which deletes the character, and it can be
/// non-ASCII, which makes it a candidate (see the module documentation).
#[derive(Clone, Copy, Debug)]
struct RuleTable {
    /// The single-character rules, laid out as described above.
    records: &'static [u8],
    /// The first of the 256 characters whose rules are found by position.
    direct: u32,
    /// Every replacement of `records`, concatenated.
    output: &'static str,
    /// Rules that replace more than one character, sorted by their first
    /// character and then longest first.
    sequences: &'static [(&'static str, &'static str)],
    /// The ASCII characters that start a rule in `sequences`, such as `a`
    /// for `a` + U+0308.
    ascii_starts: &'static [u8],
    /// Bit set of UTF-8 lead bytes that any rule or sequence in this table
    /// starts with.
    #[cfg_attr(not(feature = "all-scripts"), allow(dead_code))]
    lead_bytes: [u64; 4],
    /// For each lead byte from 0xC0 on, at `lead & 63`, the second bytes
    /// that follow it at the start of a rule or a sequence: bit
    /// `second & 63`. That names a character of two bytes exactly, and a
    /// block of 64 characters of three bytes.
    #[cfg_attr(not(feature = "all-scripts"), allow(dead_code))]
    second_bytes: &'static [u64; 64],
    /// The standard that the profile follows in code, if any.
    standard: Standard,
}

/// A national standard that a profile follows in code. Its rules look at
/// neighbouring letters, which a table cannot hold. The table of such a
/// profile has no rules, and names the standard.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code)] // A build without the language never names its standard.
enum Standard {
    /// The rules are all in the table.
    None,
    /// ELOT 743 for Greek (the `greek` module).
    Elot743,
    /// The Ukrainian standard of 2010 (the `ukrainian` module).
    Ukrainian2010,
    /// Armenian as Armenians write it: `ye` and `vo` at the start of a word
    /// (the `armenian` module of `reading`).
    Armenian,
    /// The Bulgarian Transliteration Act of 2009 (the `bulgarian` module of
    /// `reading`). Its letters are rules of the table.
    Bulgarian,
    /// Cantonese as Hong Kong spells names: a Han character is read in
    /// Cantonese, and is unmapped if it has no Cantonese reading (the
    /// `cantonese` module of `reading`).
    Cantonese,
    /// Korean: a Han character is read in Korean, and is unmapped if it has
    /// no Korean reading (the `hanja` module of `reading`).
    Korean,
    /// Marathi, in the scripts of India (the `indic` module of `reading`).
    Marathi,
    /// Sanskrit, in the scripts of India (the `indic` module of `reading`).
    Sanskrit,
    /// Persian: the Arabic script as Persian reads it (the `arabic` module
    /// of `reading`).
    Persian,
    /// Japanese: a kanji is unmapped, because no rule can tell which of its
    /// readings a word uses (the `reading` module).
    Japanese,
}

/// Returns record `index` of a table packed as `N`-byte records, or `None`
/// when the table is too short.
fn record<const N: usize>(table: &[u8], index: usize) -> Option<&[u8; N]> {
    table.get(index.checked_mul(N)?..)?.first_chunk()
}

impl RuleTable {
    /// Finds the replacement for one character.
    ///
    /// Returns `None` when the table has no rule for it. `Some("")` is a rule
    /// that deletes the character.
    fn scalar(&self, scalar: char) -> Option<&'static str> {
        const LATIN_COUNT: usize = 256;
        const LATIN_BYTES: usize = LATIN_COUNT * 4;
        let key = u32::from(scalar);
        let (latin, mut records) = self.records.split_at_checked(LATIN_BYTES)?;
        let slot = key.checked_sub(self.direct).map(|slot| slot as usize);
        if let Some(slot) = slot.filter(|slot| *slot < LATIN_COUNT) {
            return self.replacement(u32::from_le_bytes(*record(latin, slot)?));
        }

        // Binary search over eight-byte rows: a character, then its
        // replacement. Each step drops the probed row, so the search always
        // ends.
        loop {
            let middle = (records.len() / 2) & !7;
            let (lower, rest) = records.split_at_checked(middle)?;
            let (row, upper) = rest.split_first_chunk::<8>()?;
            let row = u64::from_le_bytes(*row);
            let (point, packed) = (row as u32, (row >> 32) as u32);
            if point == key {
                return self.replacement(packed);
            }
            records = if point < key { upper } else { lower };
        }
    }

    /// Unpacks `offset << 8 | length` into the text it names in `output`.
    fn replacement(&self, packed: u32) -> Option<&'static str> {
        let start = (packed >> 8) as usize;
        let length = (packed & 0xff) as usize;
        self.output.get(start..)?.get(..length)
    }

    /// Whether a rule or a sequence of this table can start with the
    /// character whose UTF-8 form starts with `lead` and `second`. It is
    /// exact for a character of two bytes. For a longer one it can be true
    /// with no rule, never false with one.
    #[cfg_attr(not(feature = "all-scripts"), allow(dead_code))]
    fn starts_rule(&self, lead: u8, second: u8) -> bool {
        lead >= 0xc0
            && self
                .second_bytes
                .get(usize::from(lead & 63))
                .is_some_and(|seconds| seconds.wrapping_shr(u32::from(second & 63)) & 1 != 0)
    }

    /// Finds the first sequence rule that `text` starts with. Returns its
    /// replacement and the text after the match.
    ///
    /// `first` is the first character of `text`. Rules that share a first
    /// character are sorted longest first, so the longest match wins: with
    /// Sicilian rules, `ḍḍ` matches before the single-character rule for
    /// `ḍ` is tried.
    fn sequence<'text>(&self, first: char, text: &'text str) -> Option<(&'static str, &'text str)> {
        // Text outside the first and last rule's lead byte cannot match,
        // sparing the binary search for scripts the table does not cover.
        let lead = *text.as_bytes().first()?;
        let (first_rule, _) = self.sequences.first()?;
        let (last_rule, _) = self.sequences.last()?;
        if lead < *first_rule.as_bytes().first()? || *last_rule.as_bytes().first()? < lead {
            return None;
        }
        let mut encoded = [0u8; 4];
        let prefix = first.encode_utf8(&mut encoded).as_bytes();
        // UTF-8 byte order matches scalar code-point order, and no character's
        // UTF-8 encoding is a prefix of another's, so comparing bytes avoids
        // decoding each candidate rule.
        let offset = self
            .sequences
            .partition_point(|(input, _)| input.as_bytes() < prefix);
        self.sequences
            .get(offset..)?
            .iter()
            .take_while(|(input, _)| input.as_bytes().starts_with(prefix))
            .find_map(|&(input, replacement)| Some((replacement, text.strip_prefix(input)?)))
    }
}

/// Looks up the script table's replacement for one character, in a build
/// that selects some scripts.
///
/// `scripts::RANGES` maps spans of characters to the table of their script.
/// A span whose script feature is off has no table, and the character then
/// has no replacement.
#[cfg(all(feature = "script-data", any(test, not(feature = "all-scripts"))))]
fn compact_supplemental(scalar: char) -> Option<&'static str> {
    let scalar_value = u32::from(scalar);
    let position = scripts::RANGES.partition_point(|&(first, _, _)| first <= scalar_value);
    let &(_, end, table) = scripts::RANGES.get(position.checked_sub(1)?)?;
    if scalar_value <= end {
        scripts::TABLES.get(table)?.as_ref()?.scalar(scalar)
    } else {
        None
    }
}

// `supplemental` is the script tables' replacement for a character, without
// any glibc rule. `neutral_scalar` is the neutral profile's ASCII replacement:
// the shared glibc rule when it is ASCII, or else the script tables'. Each has
// one definition per table layout.

#[cfg(feature = "all-scripts")]
use packed::{neutral_scalar, supplemental};

#[cfg(all(feature = "script-data", not(feature = "all-scripts")))]
fn supplemental(scalar: char) -> Option<&'static str> {
    compact_supplemental(scalar)
}

/// A build without script tables has no replacement to offer.
#[cfg(not(feature = "script-data"))]
fn supplemental(_: char) -> Option<&'static str> {
    None
}

#[cfg(not(feature = "all-scripts"))]
fn neutral_scalar(scalar: char) -> Option<&'static str> {
    glibc::BASE
        .scalar(scalar)
        .filter(|value| value.is_ascii())
        .or_else(|| supplemental(scalar))
}

/// Where converted text goes. The error type states how a conversion can
/// stop early.
///
/// | Sink | Writes to | Stops when |
/// | --- | --- | --- |
/// | `String` | itself | never, so its error is [`Infallible`] |
/// | [`Strict`] | a `String` | a character has no mapping |
/// | [`Formatted`] | a caller's [`fmt::Write`] | the caller's sink refuses a write |
///
/// The engine is generic over the sink. A `String` conversion therefore has
/// no error path at all, and the compiler checks that none is left unhandled.
trait Sink {
    /// The reason a conversion into this sink can stop.
    type Error;

    fn write_str(&mut self, text: &str) -> Result<(), Self::Error>;
    fn write_char(&mut self, character: char) -> Result<(), Self::Error>;

    /// Called for a character without a mapping, before its fallback is
    /// written. Returning an error stops the conversion.
    fn unmapped(&mut self, _: UnmappedCharacter) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl Sink for String {
    type Error = Infallible;

    fn write_str(&mut self, text: &str) -> Result<(), Infallible> {
        self.push_str(text);
        Ok(())
    }

    fn write_char(&mut self, character: char) -> Result<(), Infallible> {
        self.push(character);
        Ok(())
    }
}

/// A `String` that stops at the first unmapped character.
struct Strict<'a>(&'a mut String);

impl Sink for Strict<'_> {
    type Error = UnmappedCharacter;

    fn write_str(&mut self, text: &str) -> Result<(), UnmappedCharacter> {
        self.0.push_str(text);
        Ok(())
    }

    fn write_char(&mut self, character: char) -> Result<(), UnmappedCharacter> {
        self.0.push(character);
        Ok(())
    }

    fn unmapped(&mut self, unmapped: UnmappedCharacter) -> Result<(), UnmappedCharacter> {
        Err(unmapped)
    }
}

/// A caller's [`fmt::Write`] sink, which can refuse any write.
struct Formatted<'a, W: ?Sized>(&'a mut W);

impl<W: fmt::Write + ?Sized> Sink for Formatted<'_, W> {
    type Error = fmt::Error;

    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.write_str(text)
    }

    fn write_char(&mut self, character: char) -> fmt::Result {
        self.0.write_char(character)
    }
}

/// What to write for a character that has no mapping to ASCII.
///
/// Set it with [`Transliterator::with_unmapped`]. Either way the output is
/// ASCII. To find out that a character was unmapped, use
/// [`Transliterator::try_transliterate`] instead.
///
/// # Examples
///
/// ```
/// use text_transliterate::{Transliterator, Unmapped};
///
/// // U+10FFFF is a noncharacter, so no table maps it.
/// let input = "a\u{10FFFF}b";
/// let replace = Transliterator::default();
/// let drop = replace.with_unmapped(Unmapped::Drop);
///
/// assert_eq!(replace.transliterate(input), "a?b");
/// assert_eq!(drop.transliterate(input), "ab");
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Unmapped {
    /// Write one `?` for each unmapped character. This is the default.
    #[default]
    Replace,
    /// Write nothing for an unmapped character.
    Drop,
}

/// What the text is, for the scripts that read the name of a person in
/// another way than they read other words.
///
/// Set it with [`Transliterator::with_content`]. Text does not say which of
/// its words are names, so the caller says it: a form has a field for the
/// name and a field for the address, and each goes to its own converter.
///
/// Only Korean depends on it today. Its standard writes the sound changes
/// between the syllables of a word, and writes none inside a name:
///
/// | | [`Content::Text`] | [`Content::Names`] |
/// | --- | --- | --- |
/// | `종로구`, a district | `Jongnogu` | `Jongrogu` |
/// | `박민수`, a person | `Bangminsu` | `Bakminsu` |
///
/// Every other script is spelled the same with both. A new kind of content
/// can be added in a minor release, so a `match` on this type needs a
/// wildcard arm.
///
/// [`Content::Names`] changes how the text is read and nothing else: digits
/// and punctuation stay, and capitals are those of the text. For a record
/// of a person, [`NameTransliterator`] goes further: letters only, the
/// capitals of a name, and every spelling in use.
///
/// # Examples
///
/// ```
/// use text_transliterate::{Content, Transliterator};
///
/// # #[cfg(feature = "script-hangul")] {
/// let text = Transliterator::default();
/// let names = text.with_content(Content::Names);
///
/// assert_eq!(text.transliterate("독립문"), "Dongnimmun");
/// assert_eq!(names.transliterate("박민수 (1984)"), "Bakminsu (1984)");
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Content {
    /// Ordinary text: sentences, addresses, the names of places and of
    /// companies. This is the default.
    #[default]
    Text,
    /// The names of people.
    Names,
}

/// Converts `text` to ASCII with the neutral profile.
///
/// The neutral profile uses the rules that every locale shares, so `ä`
/// becomes `a` and `ß` becomes `ss`. A character with no mapping becomes
/// `?`. Use [`Transliterator`] to pick a locale, to change what happens to
/// unmapped characters, or to write into a buffer you already have.
///
/// Text that is already ASCII is returned as [`Cow::Borrowed`], without
/// copying or allocating.
///
/// # Examples
///
/// ```
/// use std::borrow::Cow;
/// use text_transliterate::transliterate;
///
/// assert_eq!(transliterate("Straße in Zürich"), "Strasse in Zurich");
/// assert_eq!(transliterate("Æsop’s fables … © 2024"), "Aesop's fables ... (C) 2024");
/// assert!(matches!(transliterate("plain"), Cow::Borrowed("plain")));
/// ```
///
/// Other scripts use the script tables, which the default build includes:
///
/// ```
/// use text_transliterate::transliterate;
///
/// # #[cfg(feature = "all-scripts")] {
/// assert_eq!(transliterate("Привет, 你好"), "Privet, NiHao");
/// assert_eq!(transliterate("Ελληνικά"), "Ellinika");
/// assert_eq!(transliterate("🚀"), ":rocket:");
/// # }
/// ```
pub fn transliterate(text: &str) -> Cow<'_, str> {
    Transliterator::default().transliterate(text)
}

/// Converts `text` to ASCII with the neutral profile, and fails on a
/// character that has no mapping.
///
/// Use this when a `?` in the output would be a silent loss of data. A
/// character that a rule deliberately deletes, such as a combining accent,
/// is mapped and does not cause an error.
///
/// # Errors
///
/// Returns the first unmapped character and its byte offset in `text`.
///
/// # Examples
///
/// ```
/// use text_transliterate::try_transliterate;
///
/// assert_eq!(try_transliterate("Dvořák")?, "Dvorak");
///
/// let error = try_transliterate("Dvořák\u{10FFFF}").unwrap_err();
/// assert_eq!(error.character, '\u{10FFFF}');
/// assert_eq!(error.byte_offset, "Dvořák".len());
/// # Ok::<(), text_transliterate::UnmappedCharacter>(())
/// ```
pub fn try_transliterate(text: &str) -> Result<Cow<'_, str>, UnmappedCharacter> {
    Transliterator::default().try_transliterate(text)
}

/// A reusable converter: the rules of one locale and a policy for unmapped
/// characters.
///
/// [`Transliterator::default`] is the neutral profile, the one that
/// [`transliterate`] uses. [`Transliterator::new`] selects a locale, which
/// can spell some characters differently:
///
/// ```
/// use text_transliterate::Transliterator;
///
/// let neutral = Transliterator::default();
/// assert_eq!(neutral.transliterate("Grüße aus Köln"), "Grusse aus Koln");
///
/// # #[cfg(feature = "de")] {
/// let german = Transliterator::new("de-DE")?;
/// assert_eq!(german.transliterate("Grüße aus Köln"), "Gruesse aus Koeln");
/// # }
/// # Ok::<(), text_transliterate::TransliterationError>(())
/// ```
///
/// The value is two words, `Copy`, and holds no heap data. Creating one
/// resolves the locale name, so keep it and reuse it across calls. It is
/// `Send` and `Sync`, and its methods take `&self`.
///
/// # Output
///
/// Every method produces ASCII. They differ in where the output goes:
///
/// | Method | Output |
/// | --- | --- |
/// | [`transliterate`](Self::transliterate) | a `Cow<str>`, borrowed when the input is ASCII |
/// | [`try_transliterate`](Self::try_transliterate) | the same, or an error for an unmapped character |
/// | [`transliterate_into`](Self::transliterate_into) | appended to a `String` you own |
/// | [`write_transliteration`](Self::write_transliteration) | written to any [`core::fmt::Write`] |
#[derive(Clone, Copy, Debug, Default)]
pub struct Transliterator {
    /// The locale's rules that differ from the shared ones. `None` is the
    /// neutral profile.
    profile: Option<&'static RuleTable>,
    unmapped: Unmapped,
    /// Whether the text is the name of a person: [`Content::Names`].
    /// [`NameTransliterator`] and [`Icao9303`] set it too. Korean is then
    /// read a syllable at a time, as its standard says for names (the
    /// `hangul` module).
    names: bool,
}

impl Transliterator {
    /// This converter for the names of people.
    const fn for_names(self) -> Self {
        Self {
            names: true,
            ..self
        }
    }

    /// Creates a converter with the rules of `locale`.
    ///
    /// The name can be a glibc locale name (`de_DE`, `sr_RS@latin`), the
    /// same with hyphens (`de-DE`), or a bare language code (`de`). Letter
    /// case is ignored, and so is an encoding suffix such as `.UTF-8`,
    /// because Rust strings are always UTF-8. `C`, `POSIX`, and `und` name
    /// the neutral profile.
    ///
    /// A known locale without rules of its own, such as `fr_FR`, gives the
    /// neutral profile. Script subtags such as `zh-Hans` are not recognized.
    ///
    /// A locale writes what a reader of its language expects. These follow
    /// a standard or a practice of their country:
    ///
    /// | Locale | Follows |
    /// | --- | --- |
    /// | `el` | ELOT 743, the standard of Greek passports |
    /// | `uk` | the Ukrainian standard of 2010 |
    /// | `bg` | the Bulgarian Transliteration Act of 2009 |
    /// | `mk` | the Macedonian orthography of 2017, as in passports |
    /// | `mn` | the Mongolian standard MNS 5217:2012 |
    /// | `ru` | the neutral spelling without an apostrophe for `ь` and `ъ` |
    /// | `ka`, `hy` | the national system of Georgia and BGN/PCGN for Armenian, without their apostrophes; Armenian `ye` and `vo` at the start of a word |
    /// | `fa` | the Arabic script as Persian reads it |
    /// | `ko` | Han characters in their Korean reading |
    /// | `zh-HK`, `yue` | Han characters in Cantonese, as Hong Kong spells names |
    /// | `ja` | kanji are unmapped, because no rule can tell their reading |
    /// | `mr`, `sa` | the scripts of India as Marathi and Sanskrit read them |
    ///
    /// The other rules of a locale are those of GNU libc 2.43, apart from
    /// the cases that the README lists.
    ///
    /// # Errors
    ///
    /// - [`TransliterationError::UnknownLocale`] when the name is not a
    ///   locale this crate knows.
    /// - [`TransliterationError::LocaleFeatureDisabled`] when the locale has
    ///   its own rules and the build omits the Cargo feature that holds
    ///   them.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::{TransliterationError, Transliterator};
    ///
    /// # #[cfg(feature = "de")] {
    /// for name in ["de", "de-DE", "de_AT.UTF-8", "DE-ch"] {
    ///     let german = Transliterator::new(name)?;
    ///     assert_eq!(german.transliterate("Ärger"), "Aerger");
    /// }
    /// # }
    ///
    /// # #[cfg(feature = "uk")] {
    /// // Ukrainian has a rule for the pair `зг`.
    /// let ukrainian = Transliterator::new("uk_UA")?;
    /// assert_eq!(ukrainian.transliterate("зг з г"), "zgh z h");
    /// # }
    ///
    /// assert_eq!(
    ///     Transliterator::new("zh-Hans").unwrap_err(),
    ///     TransliterationError::UnknownLocale
    /// );
    /// # Ok::<(), TransliterationError>(())
    /// ```
    pub fn new(locale: &str) -> Result<Self, TransliterationError> {
        let mut buffer = [0; 64];
        let name =
            normalized_locale(locale, &mut buffer).ok_or(TransliterationError::UnknownLocale)?;
        Ok(Self {
            profile: glibc::profile(name)?,
            unmapped: Unmapped::Replace,
            names: false,
        })
    }

    /// Sets what to write for a character that has no mapping.
    ///
    /// The default is [`Unmapped::Replace`], which writes `?`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::{Transliterator, Unmapped};
    ///
    /// let dropping = Transliterator::default().with_unmapped(Unmapped::Drop);
    /// assert_eq!(dropping.transliterate("a\u{10FFFF}b"), "ab");
    /// ```
    #[must_use]
    pub const fn with_unmapped(mut self, unmapped: Unmapped) -> Self {
        self.unmapped = unmapped;
        self
    }

    /// Says what the text is: ordinary text, or the names of people.
    ///
    /// The default is [`Content::Text`]. With [`Content::Names`], a Korean
    /// name is read a syllable at a time, as the Revised Romanization says
    /// for the name of a person. [`Content`] has the details.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::{Content, Transliterator};
    ///
    /// # #[cfg(feature = "script-hangul")] {
    /// let names = Transliterator::default().with_content(Content::Names);
    /// assert_eq!(names.transliterate("한복남"), "Hanboknam");
    /// assert_eq!(Transliterator::default().transliterate("한복남"), "Hanbongnam");
    /// # }
    /// ```
    #[must_use]
    pub const fn with_content(mut self, content: Content) -> Self {
        self.names = matches!(content, Content::Names);
        self
    }

    /// Adds your own rules, which take precedence over the bundled ones.
    ///
    /// Each rule is an `(input, replacement)` pair. At every position of the
    /// text, the rules are tried before anything else:
    ///
    /// - The rule with the longest matching input wins. Between rules with
    ///   the same input, the first one wins.
    /// - The replacement is written as it is and is not converted again.
    /// - An empty replacement deletes the match.
    /// - Rules match ASCII input too, so they can respell plain text.
    ///
    /// The rules are borrowed, not copied, so the returned converter cannot
    /// outlive them.
    ///
    /// # Errors
    ///
    /// Returns the position of the first rule whose input is empty or whose
    /// replacement is not ASCII.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Transliterator;
    ///
    /// let rules = [("ACME™", "Acme"), ("™", ""), ("ä", "ae")];
    /// let custom = Transliterator::default().with_rules(&rules)?;
    ///
    /// // `ACME™` is longer than `™`, so it wins where both match.
    /// assert_eq!(custom.transliterate("ACME™ in Växjö™"), "Acme in Vaexjo");
    /// # Ok::<(), text_transliterate::CustomRuleError>(())
    /// ```
    pub fn with_rules<'rules>(
        self,
        rules: &'rules [(&'rules str, &'rules str)],
    ) -> Result<CustomTransliterator<'rules>, CustomRuleError> {
        for (index, (input, output)) in rules.iter().enumerate() {
            if input.is_empty() {
                return Err(CustomRuleError::EmptyInput(index));
            }
            if !output.is_ascii() {
                return Err(CustomRuleError::NonAsciiOutput(index));
            }
        }
        Ok(CustomTransliterator { base: self, rules })
    }

    /// Converts `text` to ASCII.
    ///
    /// Text that is already ASCII is returned as [`Cow::Borrowed`], without
    /// copying or allocating. Anything else is returned as a new `String`.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::borrow::Cow;
    /// use text_transliterate::Transliterator;
    ///
    /// let neutral = Transliterator::default();
    /// assert_eq!(neutral.transliterate("Crème brûlée"), "Creme brulee");
    /// assert!(matches!(neutral.transliterate("ASCII"), Cow::Borrowed(_)));
    /// ```
    pub fn transliterate<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.convert(text, &[])
    }

    /// Converts `text` to ASCII, and fails on a character that has no
    /// mapping.
    ///
    /// The check ignores [`with_unmapped`](Self::with_unmapped): an unmapped
    /// character is an error whether the policy would replace or drop it.
    ///
    /// # Errors
    ///
    /// Returns the first unmapped character and its byte offset in `text`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Transliterator;
    ///
    /// let neutral = Transliterator::default();
    /// assert_eq!(neutral.try_transliterate("naïve")?, "naive");
    ///
    /// let error = neutral.try_transliterate("ok \u{10FFFF}").unwrap_err();
    /// assert_eq!((error.character, error.byte_offset), ('\u{10FFFF}', 3));
    /// # Ok::<(), text_transliterate::UnmappedCharacter>(())
    /// ```
    pub fn try_transliterate<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, UnmappedCharacter> {
        self.convert_strict(text, &[])
    }

    /// Converts `text` and appends the result to `output`.
    ///
    /// This reuses the capacity of `output`, so a loop that clears and
    /// refills one buffer allocates only while the buffer grows.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Transliterator;
    ///
    /// let neutral = Transliterator::default();
    /// let mut line = String::new();
    /// for name in ["Zoë", "Søren", "José"] {
    ///     line.clear();
    ///     line.push_str("name=");
    ///     neutral.transliterate_into(name, &mut line);
    ///     assert!(line.is_ascii());
    /// }
    /// assert_eq!(line, "name=Jose");
    /// ```
    pub fn transliterate_into(&self, text: &str, output: &mut String) {
        if text.is_ascii() {
            output.push_str(text);
        } else {
            output.reserve(text.len());
            self.append_to_string(text, output, &[]);
        }
    }

    /// Converts `text` and writes the result to `output`.
    ///
    /// The sink can be anything that implements [`core::fmt::Write`]: a
    /// `String`, a `fmt::Formatter`, or a fixed-size buffer on a target
    /// without a heap. The conversion itself does not allocate.
    ///
    /// # Errors
    ///
    /// Returns the sink's error as soon as it refuses a write. Output that
    /// the sink accepted before that stays written.
    ///
    /// # Examples
    ///
    /// Implementing `Display` without an intermediate `String`:
    ///
    /// ```
    /// use std::fmt;
    /// use text_transliterate::Transliterator;
    ///
    /// struct Ascii<'a>(&'a str);
    ///
    /// impl fmt::Display for Ascii<'_> {
    ///     fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    ///         Transliterator::default().write_transliteration(self.0, formatter)
    ///     }
    /// }
    ///
    /// assert_eq!(format!("<{}>", Ascii("Zürich")), "<Zurich>");
    /// ```
    pub fn write_transliteration(
        &self,
        text: &str,
        output: &mut (impl fmt::Write + ?Sized),
    ) -> fmt::Result {
        self.write_with_rules(text, output, &[])
    }

    /// Implements `transliterate` for this type and [`CustomTransliterator`].
    fn convert<'a>(&self, text: &'a str, rules: &[(&str, &str)]) -> Cow<'a, str> {
        // A custom rule can match ASCII, so only rule-free input is borrowed.
        if rules.is_empty() && text.is_ascii() {
            return Cow::Borrowed(text);
        }
        let mut output = self.output_for(text);
        self.append_to_string(text, &mut output, rules);
        Cow::Owned(output)
    }

    /// Implements `try_transliterate` for both converter types.
    fn convert_strict<'a>(
        &self,
        text: &'a str,
        rules: &[(&str, &str)],
    ) -> Result<Cow<'a, str>, UnmappedCharacter> {
        if rules.is_empty() && text.is_ascii() {
            return Ok(Cow::Borrowed(text));
        }
        let mut output = self.output_for(text);
        self.append(text, &mut Strict(&mut output), rules)?;
        Ok(Cow::Owned(output))
    }

    /// Implements `write_transliteration` for both converter types.
    fn write_with_rules(
        &self,
        text: &str,
        output: &mut (impl fmt::Write + ?Sized),
        rules: &[(&str, &str)],
    ) -> fmt::Result {
        if rules.is_empty() && text.is_ascii() {
            return output.write_str(text);
        }
        self.append(text, &mut Formatted(output), rules)
    }

    /// Allocates the output for a conversion of `text`.
    ///
    /// Output is usually no longer than its input: a two-byte `é` becomes a
    /// one-byte `e`. A short text can still grow, as `ß` → `ss` does, so it
    /// gets a small allowance that avoids a second allocation.
    fn output_for(&self, text: &str) -> String {
        let padding = if cfg!(feature = "all-scripts") && self.profile.is_none() && text.len() < 128
        {
            16
        } else {
            0
        };
        String::with_capacity(text.len().saturating_add(padding))
    }

    /// Runs [`append`](Self::append) into a `String`, which cannot fail.
    fn append_to_string(&self, text: &str, output: &mut String, rules: &[(&str, &str)]) {
        match self.append(text, output, rules) {
            Ok(()) => {}
            // `Infallible` has no values, so this arm needs no code.
            Err(never) => match never {},
        }
    }

    /// Converts `text` into `output`. Every public method ends up here.
    ///
    /// A build with every script hands a text without custom rules to a
    /// faster loop, one for the neutral profile and one for a locale. Both
    /// give the same output as the general one.
    fn append<S: Sink>(
        &self,
        text: &str,
        output: &mut S,
        rules: &[(&str, &str)],
    ) -> Result<(), S::Error> {
        #[cfg(feature = "all-scripts")]
        if rules.is_empty() {
            return match self.profile {
                None => self.append_neutral(text, output),
                Some(profile) => self.append_locale(profile, text, output),
            };
        }
        self.append_general(text, output, rules)
    }

    /// The loop that handles every locale and custom rule. It follows the
    /// steps in the module documentation.
    fn append_general<S: Sink>(
        &self,
        mut text: &str,
        output: &mut S,
        rules: &[(&str, &str)],
    ) -> Result<(), S::Error> {
        let input = text;
        let standard = self.standard();
        // Without custom rules, no pass has to think about them.
        let starts = (!rules.is_empty()).then(|| RuleStarts::new(rules));
        // Every pass either returns or continues with a shorter `text`.
        loop {
            let Some(lead) = text.as_bytes().first() else {
                return Ok(());
            };
            if starts.as_ref().is_some_and(|starts| starts.contains(*lead)) {
                if let Some((replacement, rest)) = matching_rule(rules, text) {
                    output.write_str(replacement)?;
                    text = rest;
                    continue;
                }
            }
            // An apostrophe inside a Ukrainian word is not written.
            #[cfg(feature = "uk")]
            if standard == Standard::Ukrainian2010 && *lead == b'\'' {
                if let Some(rest) = ukrainian::apostrophe(context::before(input, text), text) {
                    text = rest;
                    continue;
                }
            }
            if lead.is_ascii() {
                let (plain, rest) = self.plain_ascii(text, starts.as_ref());
                if !plain.is_empty() {
                    output.write_str(plain)?;
                    text = rest;
                    continue;
                }
            }
            let mut scalars = text.chars();
            let Some(first) = scalars.next() else {
                return Ok(());
            };
            #[cfg(any(feature = "el", feature = "uk"))]
            {
                let coded = match standard {
                    #[cfg(feature = "el")]
                    Standard::Elot743 => greek::convert(context::before(input, text), text),
                    #[cfg(feature = "uk")]
                    Standard::Ukrainian2010 => {
                        ukrainian::convert(context::before(input, text), text)
                    }
                    // No standard, or one whose language is not built in.
                    _ => None,
                };
                if let Some((latin, rest)) = coded {
                    context::write(latin.text, latin.shape, output)?;
                    text = rest;
                    continue;
                }
            }
            let sequence = self.profile.and_then(|table| table.sequence(first, text));
            if let Some((replacement, rest)) = sequence {
                let shape = self.sequence_shape(first, replacement, input, text, rest);
                if self.append_replacement(replacement, shape, output)? {
                    text = rest;
                    continue;
                }
            }
            if reading::reads(standard, first) {
                let answer = self.read(first, context::before(input, text), text);
                match &answer {
                    Reading::Spelled(spelled) => {
                        let letters = spelled.spelling.letters();
                        context::write(letters.as_str(), spelled.shape, output)?;
                        text = spelled.rest;
                        continue;
                    }
                    Reading::Unmapped => {
                        output.unmapped(UnmappedCharacter {
                            character: first,
                            byte_offset: input.len().saturating_sub(text.len()),
                        })?;
                        self.write_unmapped(output)?;
                        text = scalars.as_str();
                        continue;
                    }
                    Reading::Table => {}
                }
            }
            if first.is_ascii() {
                output.write_char(first)?;
            } else {
                match self.folded_scalar(first) {
                    // The few replacements that depend on their neighbours.
                    Some(value) if context::may_depend(value) => {
                        self.append_shaped(first, value, input, scalars.as_str(), output)?;
                    }
                    Some(value) => output.write_str(value)?,
                    None => {
                        if !self.append_candidate(first, output)? {
                            output.unmapped(UnmappedCharacter {
                                character: first,
                                byte_offset: input.len().saturating_sub(text.len()),
                            })?;
                            self.write_unmapped(output)?;
                        }
                    }
                }
            }
            text = scalars.as_str();
        }
    }

    /// The standard that the profile follows in code.
    fn standard(&self) -> Standard {
        self.profile.map_or(Standard::None, |table| table.standard)
    }

    /// Reads `first`, the character at the start of `text`, with the module
    /// of its script (the `reading` module). `before` is the input up to
    /// `text`.
    ///
    /// A rule that the locale has for the character comes first, and then
    /// the tables decide.
    fn read<'text>(&self, first: char, before: &str, text: &'text str) -> Reading<'text> {
        if self
            .profile
            .is_some_and(|table| table.scalar(first).is_some())
        {
            return Reading::Table;
        }
        reading::read(self.standard(), self.names, before, text)
    }

    /// Splits `text` after its leading ASCII that no rule can change. That
    /// part is copied to the output as it is. The caller has already found
    /// that no custom rule matches at the start of `text`.
    ///
    /// The run ends before a character that could start a custom rule. Its
    /// last character also stays behind when a sequence rule of the locale
    /// could start on it. With German rules, `"Ma\u{308}dchen"` splits into
    /// `"M"` and `"a\u{308}dchen"`, because `a` + U+0308 is a rule. With the
    /// neutral profile it splits into `"Ma"` and `"\u{308}dchen"`.
    fn plain_ascii<'text>(
        &self,
        text: &'text str,
        starts: Option<&RuleStarts>,
    ) -> (&'text str, &'text str) {
        let bytes = text.as_bytes();
        let ascii = ascii_run_len(bytes);
        let run = match starts {
            None => ascii,
            Some(starts) => {
                // The first character starts no match, and it need not be
                // ASCII.
                let later = bytes.get(1..ascii).unwrap_or_default();
                let clear = later.iter().take_while(|byte| !starts.contains(**byte));
                ascii.min(clear.count().saturating_add(1))
            }
        };
        // Every sequence rule that starts with ASCII continues with a
        // non-ASCII character, so only a run that stops at one can end in
        // the start of a sequence.
        let last = run.checked_sub(1).and_then(|last| bytes.get(last));
        let starts_sequence = bytes.get(run).is_some_and(|next| !next.is_ascii())
            && last.is_some_and(|byte| {
                self.profile
                    .is_some_and(|table| table.ascii_starts.contains(byte))
            });
        text.split_at_checked(run.saturating_sub(usize::from(starts_sequence)))
            .unwrap_or(("", text))
    }

    /// Writes a replacement that may depend on the neighbours of `scalar`,
    /// in the shape that fits them. `input` is the whole text and `after` is
    /// what follows the character.
    #[inline(never)]
    fn append_shaped<S: Sink>(
        &self,
        scalar: char,
        value: &str,
        input: &str,
        after: &str,
        output: &mut S,
    ) -> Result<(), S::Error> {
        let rest = after.len().saturating_add(scalar.len_utf8());
        let around = Around {
            before: input
                .get(..input.len().saturating_sub(rest))
                .unwrap_or_default(),
            after,
        };
        context::write(value, self.shape(scalar, value, around), output)
    }

    /// Chooses the shape for the replacement of a sequence rule. `text`
    /// starts with the sequence and `rest` follows it.
    ///
    /// A letter with combining marks is still one letter, so its replacement
    /// is fitted to the neighbours like any other: German `A` + U+0308 is
    /// `Ae` or `AE`. A rule for several letters, such as Ukrainian `ЗГ`,
    /// states its own case.
    fn sequence_shape(
        &self,
        first: char,
        replacement: &str,
        input: &str,
        text: &str,
        rest: &str,
    ) -> Shape {
        if !context::may_depend(replacement) {
            return Shape::Plain;
        }
        let matched = text.len().saturating_sub(rest.len());
        let marks = text.get(first.len_utf8()..matched).unwrap_or_default();
        if !marks.chars().all(context::is_mark) {
            return Shape::Plain;
        }
        let around = Around {
            before: context::before(input, text),
            after: rest,
        };
        self.shape(first, replacement, around)
    }

    /// Chooses how the `replacement` of `source` is written between its
    /// neighbours. Most replacements do not depend on them and are `Plain`.
    fn shape(&self, source: char, replacement: &str, around: Around<'_>) -> Shape {
        match context::kind(source, replacement) {
            None => Shape::Plain,
            Some(Kind::Cased) => around.case(),
            Some(Kind::Fraction) => {
                // `12½` is `12 1/2`. Without the space it would read as
                // `121/2`. The digit can be one that is itself converted,
                // such as a full-width `２`.
                let after_digit = match around.before.chars().next_back() {
                    Some(previous) if previous.is_ascii() => previous.is_ascii_digit(),
                    Some(previous) => self
                        .folded_scalar(previous)
                        .and_then(|folded| folded.as_bytes().last())
                        .is_some_and(u8::is_ascii_digit),
                    None => false,
                };
                if after_digit {
                    Shape::Spaced
                } else {
                    Shape::Plain
                }
            }
        }
    }

    /// Finds the ASCII replacement of one character: the locale's rule, or
    /// else the shared glibc rule, or else the script tables' replacement.
    ///
    /// A glibc rule with a non-ASCII replacement does not count here. That
    /// is a candidate, which [`append_candidate`](Self::append_candidate)
    /// handles.
    fn folded_scalar(&self, scalar: char) -> Option<&'static str> {
        match self.profile.and_then(|table| table.scalar(scalar)) {
            Some(local) if local.is_ascii() => Some(local),
            // The locale's rule hides the shared one, even though it is a
            // candidate, so only the script tables are left to try.
            Some(_) => supplemental(scalar),
            None => neutral_scalar(scalar),
        }
    }

    /// Tries the glibc rule for `scalar` as a candidate: a replacement that
    /// is not ASCII itself. Returns `false` when there is no such rule or it
    /// cannot be converted.
    ///
    /// Few characters get this far, because the script tables cover most of
    /// what glibc maps to non-ASCII text.
    #[cold]
    fn append_candidate<S: Sink>(&self, scalar: char, output: &mut S) -> Result<bool, S::Error> {
        let candidate = self
            .profile
            .and_then(|table| table.scalar(scalar))
            .or_else(|| glibc::BASE.scalar(scalar));
        match candidate {
            Some(candidate) => self.append_replacement(candidate, Shape::Plain, output),
            None => Ok(false),
        }
    }

    /// Writes the fallback for an unmapped character.
    fn write_unmapped<S: Sink>(&self, output: &mut S) -> Result<(), S::Error> {
        match self.unmapped {
            Unmapped::Replace => output.write_char('?'),
            Unmapped::Drop => Ok(()),
        }
    }

    /// Writes a rule's replacement, converting any non-ASCII characters in
    /// it. Returns `false`, and writes nothing, when one of them has no
    /// ASCII replacement.
    ///
    /// The replacement is all or nothing. It is checked in full before the
    /// first write, because a sink cannot take output back.
    fn append_replacement<S: Sink>(
        &self,
        replacement: &str,
        shape: Shape,
        output: &mut S,
    ) -> Result<bool, S::Error> {
        if replacement.is_ascii() {
            context::write(replacement, shape, output)?;
            return Ok(true);
        }
        if replacement
            .chars()
            .any(|scalar| !scalar.is_ascii() && self.folded_scalar(scalar).is_none())
        {
            return Ok(false);
        }
        for scalar in replacement.chars() {
            if scalar.is_ascii() {
                output.write_char(scalar)?;
            } else if let Some(folded) = self.folded_scalar(scalar) {
                output.write_str(folded)?;
            }
        }
        Ok(true)
    }
}

/// Counts the leading ASCII bytes of `bytes`, scanning eight bytes at a time.
fn ascii_run_len(bytes: &[u8]) -> usize {
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    let mut len: usize = 0;
    let mut rest = bytes;
    while let Some((chunk, tail)) = rest.split_first_chunk::<8>() {
        let high = u64::from_le_bytes(*chunk) & HIGH_BITS;
        if high != 0 {
            return len.saturating_add((high.trailing_zeros() / 8) as usize);
        }
        len = len.saturating_add(8);
        rest = tail;
    }
    for byte in rest {
        if !byte.is_ascii() {
            break;
        }
        len = len.saturating_add(1);
    }
    len
}

/// Rewrites a locale name into the form that `glibc::profile` matches:
/// lowercase, `_` between the parts, and no encoding.
///
/// `de-DE.UTF-8` becomes `de_de`, and `sr_RS.UTF-8@latin` becomes
/// `sr_rs@latin`. The encoding runs from a `.` to the next `@` or the end.
///
/// Returns `None` for a name with any other character, with a second `.`
/// inside its encoding, or with more than 64 bytes to keep.
fn normalized_locale<'buffer>(locale: &str, buffer: &'buffer mut [u8; 64]) -> Option<&'buffer str> {
    let mut length = 0;
    let mut in_encoding = false;
    for byte in locale.bytes() {
        match byte {
            b'.' if !in_encoding => {
                in_encoding = true;
                continue;
            }
            b'@' => in_encoding = false,
            b'_' | b'-' | b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' => {}
            _ => return None,
        }
        if !in_encoding {
            *buffer.get_mut(length)? = if byte == b'-' {
                b'_'
            } else {
                byte.to_ascii_lowercase()
            };
            length = length.saturating_add(1);
        }
    }
    str::from_utf8(buffer.get(..length)?).ok()
}

/// A [`Transliterator`] with your own rules in front of the bundled ones.
///
/// Created by [`Transliterator::with_rules`], which describes how rules
/// match. The rules are borrowed for `'rules`.
///
/// Because a rule can match ASCII text, [`transliterate`](Self::transliterate)
/// always returns an owned `String`. To append to a `String` you already
/// have, pass it to [`write_transliteration`](Self::write_transliteration).
///
/// # Examples
///
/// ```
/// use text_transliterate::Transliterator;
///
/// let rules = [("&", "and"), ("№", "No."), ("C++", "cpp")];
/// let custom = Transliterator::default().with_rules(&rules)?;
///
/// assert_eq!(custom.transliterate("C++ & C№ 5"), "cpp and CNo. 5");
/// // Everything else still goes through the bundled rules.
/// assert_eq!(custom.transliterate("Café & Bar"), "Cafe and Bar");
/// # Ok::<(), text_transliterate::CustomRuleError>(())
/// ```
#[derive(Clone, Copy, Debug)]
pub struct CustomTransliterator<'rules> {
    base: Transliterator,
    rules: &'rules [(&'rules str, &'rules str)],
}

impl CustomTransliterator<'_> {
    /// Converts `text` to ASCII with the custom rules, then the locale's.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Transliterator;
    ///
    /// let rules = [("ö", "oe")];
    /// let custom = Transliterator::default().with_rules(&rules)?;
    /// assert_eq!(custom.transliterate("Björk Guðmundsdóttir"), "Bjoerk Gudmundsdottir");
    /// # Ok::<(), text_transliterate::CustomRuleError>(())
    /// ```
    pub fn transliterate<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.base.convert(text, self.rules)
    }

    /// Converts `text` to ASCII, and fails on a character that neither a
    /// custom rule nor a bundled rule maps.
    ///
    /// # Errors
    ///
    /// Returns the first unmapped character and its byte offset in `text`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Transliterator;
    ///
    /// let rules = [("\u{10FFFF}", "[end]")];
    /// let custom = Transliterator::default().with_rules(&rules)?;
    ///
    /// // The rule gives U+10FFFF a mapping, so it is no longer an error.
    /// assert_eq!(custom.try_transliterate("a\u{10FFFF}").unwrap(), "a[end]");
    /// assert!(custom.try_transliterate("a\u{10FFFE}").is_err());
    /// # Ok::<(), text_transliterate::CustomRuleError>(())
    /// ```
    pub fn try_transliterate<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, UnmappedCharacter> {
        self.base.convert_strict(text, self.rules)
    }

    /// Converts `text` and writes the result to `output`, which can be any
    /// [`core::fmt::Write`], a `String` included.
    ///
    /// # Errors
    ///
    /// Returns the sink's error as soon as it refuses a write. Output that
    /// the sink accepted before that stays written.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Transliterator;
    ///
    /// let rules = [("€", "EUR ")];
    /// let custom = Transliterator::default().with_rules(&rules)?;
    ///
    /// let mut output = String::from("Total: ");
    /// custom.write_transliteration("€12", &mut output).unwrap();
    /// assert_eq!(output, "Total: EUR 12");
    /// # Ok::<(), text_transliterate::CustomRuleError>(())
    /// ```
    pub fn write_transliteration(
        &self,
        text: &str,
        output: &mut (impl fmt::Write + ?Sized),
    ) -> fmt::Result {
        self.base.write_with_rules(text, output, self.rules)
    }
}

/// The first bytes of the inputs of a set of custom rules, as a bit set.
///
/// A rule can only match where the text has one of these bytes. Everywhere
/// else the engine skips the search through the rules, and it can copy runs
/// of ASCII as it does without rules.
struct RuleStarts([u64; 4]);

impl RuleStarts {
    fn new(rules: &[(&str, &str)]) -> Self {
        let mut bits = [0u64; 4];
        for (input, _) in rules {
            if let Some(byte) = input.as_bytes().first() {
                if let Some(word) = bits.get_mut(usize::from(byte >> 6)) {
                    *word |= 1u64.wrapping_shl(u32::from(byte & 63));
                }
            }
        }
        Self(bits)
    }

    fn contains(&self, byte: u8) -> bool {
        self.0
            .get(usize::from(byte >> 6))
            .is_some_and(|word| word.wrapping_shr(u32::from(byte & 63)) & 1 != 0)
    }
}

/// Finds the longest custom rule that `text` starts with. Returns its
/// replacement and the text after the match, which is always shorter than
/// `text` because no rule has an empty input.
///
/// With the rules `[("a", "1"), ("ab", "2"), ("ab", "3")]`, the text `"abc"`
/// gives `("2", "c")`: `ab` is longer than `a`, and the first `ab` wins.
fn matching_rule<'rules, 'text>(
    rules: &'rules [(&'rules str, &'rules str)],
    text: &'text str,
) -> Option<(&'rules str, &'text str)> {
    let mut matched = None;
    let mut longest = 0;
    for &(input, output) in rules {
        if input.len() > longest {
            if let Some(rest) = text.strip_prefix(input) {
                matched = Some((output, rest));
                longest = input.len();
            }
        }
    }
    matched
}
