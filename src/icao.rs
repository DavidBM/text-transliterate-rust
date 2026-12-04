//! Names as ICAO Doc 9303 writes them in the machine-readable zone.
//!
//! The source is ICAO Doc 9303, *Machine Readable Travel Documents*,
//! Part 3, eighth edition (2021) with its amendments of 2022 and 2024:
//! section 4.6 for the way a name is laid out, and section 6 for the
//! letters, table A for Latin and table B for Cyrillic. Table C, for
//! Arabic, is not implemented.
//!
//! # How a name is read
//!
//! [`Pieces`] reads one identifier from left to right and yields what to
//! write for each character:
//!
//! 1. A space, a dash, or a comma ends a name component. One filler `<`
//!    is written before the next component, however many of them stand
//!    together, and none at either end ([`sign`]).
//! 2. An apostrophe or other punctuation is left out ([`sign`]). It does
//!    not end a component.
//! 3. A letter is brought to its capital ([`capital`]), and joined with a
//!    combining mark that follows it ([`compose`]), so that small letters
//!    and decomposed letters read as the rows of the tables do.
//! 4. `A` to `Z` are written as they are. The five Latin letters with more
//!    than one spelling are a [`Choice`]. Every other letter has the
//!    spelling of its row in [`LATIN`] or [`CYRILLIC`], or that of its
//!    language in [`exception`]. Two rules look at the place of a letter
//!    in its component: the Ukrainian spellings of [`first_character`] are
//!    for its first letter, and Bulgaria's `ия` is `IA` at its end.
//! 5. Anything else stops the conversion with an error, when the converter
//!    is [`Strictness::Strict`]. When it is [`Strictness::Lenient`], a run
//!    of letters that the tables do not have is handed to the
//!    [`Transliterator`] of the locale, and its letters are written in
//!    capitals ([`Piece::Converted`]). What is not a letter is left out. A
//!    letter that the converter has no spelling for is still an error
//!    ([`spelled`]), so that no letter is lost without a trace.
//!
//! [`NamePieces`] puts `<<` between the primary and the secondary
//! identifier.
//!
//! # Where the tables and this module differ
//!
//! The eighth edition prints table B with some rows at the wrong code
//! point and without others. The sixth edition (2006, Part 1, Volume 1,
//! Appendix 9 to Section IV) lists the same rows by sequence number, in the
//! order of the alphabets, and the seventh (2015) is the first with code
//! points. Read together they show what each row was written for. Every
//! departure is listed here, in the documentation of [`Icao9303`], and in
//! `tests/data/icao-9303.tsv`, which holds what the standard prints next
//! to what this module writes.
//!
//! The rules of the States were read in their legal texts: Ukraine,
//! Bulgaria, Belarus, Russia, North Macedonia, and Serbia have one that
//! says how a passport spells a name, and Kazakhstan does not. Where a
//! State's rule differs from what the table prints, the table is followed,
//! and [`Practice::National`] writes the State's rule: for Bulgaria
//! ([`bulgarian`]), for Serbian `Г`, and for Ukrainian `зг`. The departures
//! below are only where the table has no row, or has one at a code point
//! that the earlier editions show to be wrong.
//!
//! | Letter | The standard prints | This module writes | Why |
//! | --- | --- | --- | --- |
//! | `Ѓ` U+0403 | no row | `G`, Macedonian `GJ` | The rule is printed at U+0492, `Ғ`, a letter Macedonian does not have. In the sixth edition it is row 38, in front of `Ђ`, where `Ѓ` stands in the Macedonian alphabet, and the seventh prints it without a code point. The Macedonian orthography of 2017, section 353, writes `Ѓ` as `Gj` in passports. |
//! | `Ћ` U+040B | no row | `C` | The rule is printed at U+04BA. In the sixth edition it is row 45, between `Њ` and `Џ`, where `Ћ` stands in the Serbian alphabet. The Serbian Latin letter is `Ć`, which table A writes `C`. |
//! | `Ђ` U+0402 | `D`, with the glyph of `Ћ` | `D` | The code point is right and the glyph is not: the row stands where `Ђ` does in the sixth edition. |
//! | `Г` U+0413 | `H` for Belarusian, Serbian, and Ukrainian | as printed | Every edition names Serbian. Serbia has no table of its own: its Law on Travel Documents, article 26, has the name entered in Serbian Latin script, where `г` is `g`, and the MRZ follows table A from there. Nothing Serbian writes `H`. [`Practice::National`] writes `G`. |
//! | `Ь` U+042C | no row | nothing, Bulgarian `Y` | The State's own rule. Ukraine does not write it (resolution 55 of 2010, note 2). Russia's table has no row for it either (order 02 of 2025 of the Ministry of Foreign Affairs, annex to Appendix 3). Bulgaria writes `Y` (Annex 1 to the Regulation on the issuing of Bulgarian identity documents, decree 13 of 2010). |
//! | `Һ` U+04BA | `C` | an error | The row is the one of `Ћ`, and `C` does not read `Һ`, a letter for the sound of `h`. Kazakhstan, which uses the letter, publishes no table: its rules say only that a passport is also filled in in English (order 532 of 2023 of the Minister of Internal Affairs, point 10). A later release can map a letter that had no mapping, and cannot change a spelling without being a major one, so the letter is left unmapped. A lenient converter writes `H`. |
//! | `Ғ` U+0492 | `G`, Macedonian `GJ` | as printed | The row is the one of `Ѓ`, but `G` reads `Ғ` as well, so nothing is gained by leaving it out. |
//! | `Ё` U+0401 | `IO` for Belarusian | as printed | Belarus has two ways. When the applicant names no spelling, the name is written from Belarusian by the recommendations of ICAO, with `Г` as `H` (resolution 251 of 2024 of the Ministry of Internal Affairs, point 9.3), which is this table. The applicant can ask for the instruction of 2008 instead (resolution 288), which writes `Г` `G`, `Й` `J`, `Ў` `W`, and `Е Ё Ю Я` by their place in the word. That instruction is not implemented. |
//! | `зг` | `ZH`, row by row | as printed | Ukraine writes `ZGH` (resolution 55 of 2010, note 1), which keeps the pair apart from `ж`. The Ukrainian exceptions of the table are the rows of that resolution, without this note. [`Practice::National`] writes `ZGH`. |
//! | `Ș` U+0218, `Ț` U+021A | no row | `S`, `T` | They are the Romanian letters of the rows U+015E and U+0162, which older character sets encoded with a cedilla. |
//!
//! # No panics
//!
//! As in the engine, nothing here indexes, slices, unwraps, or does
//! unchecked arithmetic. `proofs/no-panic` links [`Icao9303::new`] and
//! [`Icao9303::write_name`], which read a name with the same [`Pieces`]
//! that every other method uses.

use super::{context, glibc, normalized_locale, Sink, Transliterator, Unmapped};
use crate::error::{Icao9303Error, TransliterationError, UnmappedCharacter};
use alloc::{string::String, vec, vec::Vec};
use core::{convert::Infallible, fmt};

/// The filler character between two components of an identifier.
const FILLER: &str = "<";

/// What stands between the primary and the secondary identifier.
const IDENTIFIER_BREAK: &str = "<<";

/// The letters that are written as they are.
const LETTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The largest capacity that a `String` can be asked for. A larger request
/// panics, where a failed allocation aborts.
const MAX_CAPACITY: usize = isize::MAX.unsigned_abs();

/// The languages that table B has exceptions for.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Language {
    /// Any other language: the table without exceptions.
    #[default]
    Other,
    Belarusian,
    Bulgarian,
    Macedonian,
    Serbian,
    Ukrainian,
}

/// Which spelling to write for the five Latin letters that table A gives
/// more than one for.
///
/// Set it with [`Icao9303::with_alternative`]. The standard leaves the
/// choice to the issuing State, letter by letter. The three values here
/// each apply one way of choosing to all five letters, and
/// [`Icao9303::name_variants`] returns every combination.
///
/// | Letter | [`First`](Self::First) | [`Plain`](Self::Plain) | [`Escaped`](Self::Escaped) |
/// | --- | --- | --- | --- |
/// | `Ä` | `AE` | `A` | `AE` |
/// | `Å` | `AA` | `A` | `AA` |
/// | `Ñ` | `N` | `N` | `NXX` |
/// | `Ö` | `OE` | `O` | `OE` |
/// | `Ü` | `UE` | `U` | `UXX` |
///
/// # Examples
///
/// ```
/// use text_transliterate::icao9303::{Alternative, Icao9303};
///
/// let name = "Müller Peña";
/// let first = Icao9303::default();
/// let plain = first.with_alternative(Alternative::Plain);
/// let escaped = first.with_alternative(Alternative::Escaped);
///
/// assert_eq!(first.identifier(name)?, "MUELLER<PENA");
/// assert_eq!(plain.identifier(name)?, "MULLER<PENA");
/// assert_eq!(escaped.identifier(name)?, "MUXXLLER<PENXXA");
/// # Ok::<(), text_transliterate::UnmappedCharacter>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Alternative {
    /// The spelling that the table lists first: `AE`, `AA`, `N`, `OE`,
    /// `UE`.
    #[default]
    First,
    /// The letter without its mark: `A`, `A`, `N`, `O`, `U`.
    Plain,
    /// The spelling that no other letter has, so that the name can be read
    /// back: `NXX` and `UXX`. `Ä`, `Å`, and `Ö` have no such spelling and
    /// are written `AE`, `AA`, and `OE`.
    Escaped,
}

/// What to do with a character that the tables of the standard do not have.
///
/// Set it with [`Icao9303::with_strictness`].
///
/// Tables A and B hold the letters of the European languages that are
/// written in Latin and Cyrillic. Vietnamese `ễ`, Azerbaijani `ə`, Kazakh
/// `ұ`, and every letter of Greek, Arabic, or Chinese are not among them,
/// and the standard does not say how to write them.
///
/// | In the name | [`Strict`](Self::Strict) | [`Lenient`](Self::Lenient) |
/// | --- | --- | --- |
/// | A letter of table A or B | its spelling | its spelling |
/// | Any other letter, such as `ễ`, `ұ`, `Δ`, or the Roman numeral `Ⅲ` | an error | the spelling that [`Transliterator`] gives it in the locale of the converter, in capitals |
/// | A letter that this build has no spelling for | an error | an error |
/// | A digit, a symbol, an emoji | an error | nothing |
/// | `<` | an error | a separator, as in an MRZ |
///
/// Strict is the default. Use it to learn that a name holds something the
/// standard does not cover. Use lenient to get a name that an MRZ could
/// hold from whatever was typed.
///
/// What a lenient converter writes for a letter outside the tables is this
/// crate's ordinary spelling, not a rule of the standard, and a document
/// can spell the letter otherwise.
///
/// # When a lenient conversion fails
///
/// A lenient converter never drops a letter in silence. It returns an
/// error that names the letter in two cases:
///
/// - **The crate has no spelling for the letter.** Some thousands of rare
///   ideographs and letters of historic scripts have none. A build
///   without the Cargo feature of a script has none for that script.
/// - **The build lacks the rules of the converter's locale.**
///   [`Icao9303::new`] accepts `el` in a build without the `el` feature,
///   because the tables of the standard need no feature. Such a converter
///   does not spell Greek by other rules than those of its locale, since a
///   Cargo feature must never change a spelling. Every letter outside the
///   tables is an error for it.
///
/// # Equal letters in two forms
///
/// A letter of the tables reads the same composed and as a letter with a
/// combining mark. A letter outside them is spelled by its form: `ǚ` is
/// `U`, and `u` with the two marks that it is made of is `UE`, the row of
/// `ü`, with the second mark left out.
///
/// # Examples
///
/// ```
/// use text_transliterate::icao9303::{Icao9303, Strictness};
///
/// let strict = Icao9303::default();
/// let lenient = strict.with_strictness(Strictness::Lenient);
///
/// // Every letter is in table A, so the two agree.
/// assert_eq!(strict.name("Dvořák", "Antonín")?, "DVORAK<<ANTONIN");
/// assert_eq!(lenient.name("Dvořák", "Antonín")?, "DVORAK<<ANTONIN");
///
/// // Vietnamese `ễ` and `ă` are not in the table.
/// assert!(strict.name("Nguyễn", "Văn An").is_err());
/// assert_eq!(lenient.name("Nguyễn", "Văn An")?, "NGUYEN<<VAN<AN");
///
/// // A digit is not a letter. Lenient leaves it out.
/// assert!(strict.identifier("Anna 2").is_err());
/// assert_eq!(lenient.identifier("Anna 2")?, "ANNA");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Strictness {
    /// A character that the tables do not have is an error.
    #[default]
    Strict,
    /// A letter that the tables do not have gets the spelling of
    /// [`Transliterator`], and anything that is not a letter is left out.
    /// Only a letter without a spelling is an error.
    Lenient,
}

/// Whose spelling to write where the rule of an issuing State differs from
/// the tables of the standard.
///
/// Set it with [`Icao9303::with_practice`].
///
/// The tables of Doc 9303 are recommendations, and a State can write the
/// names in its documents by a rule of its own. Where this crate has such
/// a rule from the State's own legal text, [`National`](Self::National)
/// writes it. For every other language the two values give the same
/// output.
///
/// | Language | [`Standard`](Self::Standard) | [`National`](Self::National) | The State's rule |
/// | --- | --- | --- | --- |
/// | Bulgarian (`bg`) | `Й` `I`, `Х` `KH`, `Ъ` `IE`, `Ю` `IU`, `Я` `IA` | `Й` `Y`, `Х` `H`, `Ъ` `A`, `Ю` `YU`, `Я` `YA`, and `ия` at the end of a name `IA` | Annex 1 to the Regulation on the issuing of Bulgarian identity documents (decree 13 of 2010) |
/// | Serbian (`sr`) | `Г` `H`, as every edition of the standard prints | `Г` `G` | The Law on Travel Documents, article 26: a name is entered in Serbian Latin script, where `г` is `g` |
/// | Ukrainian (`uk`) | `зг` `ZH`, letter by letter | `зг` `ZGH` | Resolution 55 of 2010 of the Cabinet of Ministers, note 1 |
///
/// A document can still differ. Bulgaria, for one, lets a citizen keep
/// another spelling on request, and a document issued before a rule
/// existed does not follow it.
///
/// The output of `National` is as stable as every other output of this
/// crate. A rule for one more State changes it for that State's language,
/// so it comes with a major release.
///
/// # Examples
///
/// ```
/// use text_transliterate::icao9303::{Icao9303, Practice};
///
/// let table = Icao9303::new("bg")?;
/// let bulgarian = table.with_practice(Practice::National);
///
/// assert_eq!(table.name("Димитров", "Димитър")?, "DIMITROV<<DIMITIER");
/// assert_eq!(bulgarian.name("Димитров", "Димитър")?, "DIMITROV<<DIMITAR");
/// assert_eq!(bulgarian.name("Христова", "Мария Юлиянова")?, "HRISTOVA<<MARIA<YULIYANOVA");
///
/// let serbian = Icao9303::new("sr")?;
/// assert_eq!(serbian.identifier("Гордана")?, "HORDANA");
/// assert_eq!(serbian.with_practice(Practice::National).identifier("Гордана")?, "GORDANA");
///
/// let ukrainian = Icao9303::new("uk")?;
/// assert_eq!(ukrainian.identifier("Згурський")?, "ZHURSKYI");
/// assert_eq!(ukrainian.with_practice(Practice::National).identifier("Згурський")?, "ZGHURSKYI");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum Practice {
    /// The tables of Doc 9303, with the exceptions that they print for a
    /// language.
    #[default]
    Standard,
    /// The rule of the State whose language the converter has, where this
    /// crate knows one that differs from the tables.
    National,
}

/// The spellings of a letter that table A gives more than one for.
#[derive(Debug)]
struct Choice {
    first: &'static str,
    plain: &'static str,
    escaped: &'static str,
    /// Every spelling, in the order of the table.
    all: &'static [&'static str],
}

/// Returns the spellings of `letter`, a capital, when table A gives it more
/// than one.
fn alternatives(letter: char) -> Option<&'static Choice> {
    const A_DIAERESIS: Choice = Choice {
        first: "AE",
        plain: "A",
        escaped: "AE",
        all: &["AE", "A"],
    };
    const A_RING: Choice = Choice {
        first: "AA",
        plain: "A",
        escaped: "AA",
        all: &["AA", "A"],
    };
    const N_TILDE: Choice = Choice {
        first: "N",
        plain: "N",
        escaped: "NXX",
        all: &["N", "NXX"],
    };
    const O_DIAERESIS: Choice = Choice {
        first: "OE",
        plain: "O",
        escaped: "OE",
        all: &["OE", "O"],
    };
    const U_DIAERESIS: Choice = Choice {
        first: "UE",
        plain: "U",
        escaped: "UXX",
        all: &["UE", "UXX", "U"],
    };
    Some(match letter {
        'Ä' => &A_DIAERESIS,
        'Å' => &A_RING,
        'Ñ' => &N_TILDE,
        'Ö' => &O_DIAERESIS,
        'Ü' => &U_DIAERESIS,
        _ => return None,
    })
}

/// Table A, the Latin letters, sorted by code point as the standard prints
/// it. Each row holds a capital and its spelling, which for the five
/// letters of [`alternatives`] is the first one.
///
/// U+0131 is the dotless `ı`, a small letter that the table lists itself.
const LATIN: &[(char, &str)] = &[
    ('\u{C0}', "A"),    // À
    ('\u{C1}', "A"),    // Á
    ('\u{C2}', "A"),    // Â
    ('\u{C3}', "A"),    // Ã
    ('\u{C4}', "AE"),   // Ä
    ('\u{C5}', "AA"),   // Å
    ('\u{C6}', "AE"),   // Æ
    ('\u{C7}', "C"),    // Ç
    ('\u{C8}', "E"),    // È
    ('\u{C9}', "E"),    // É
    ('\u{CA}', "E"),    // Ê
    ('\u{CB}', "E"),    // Ë
    ('\u{CC}', "I"),    // Ì
    ('\u{CD}', "I"),    // Í
    ('\u{CE}', "I"),    // Î
    ('\u{CF}', "I"),    // Ï
    ('\u{D0}', "D"),    // Ð
    ('\u{D1}', "N"),    // Ñ
    ('\u{D2}', "O"),    // Ò
    ('\u{D3}', "O"),    // Ó
    ('\u{D4}', "O"),    // Ô
    ('\u{D5}', "O"),    // Õ
    ('\u{D6}', "OE"),   // Ö
    ('\u{D8}', "OE"),   // Ø
    ('\u{D9}', "U"),    // Ù
    ('\u{DA}', "U"),    // Ú
    ('\u{DB}', "U"),    // Û
    ('\u{DC}', "UE"),   // Ü
    ('\u{DD}', "Y"),    // Ý
    ('\u{DE}', "TH"),   // Þ
    ('\u{100}', "A"),   // Ā
    ('\u{102}', "A"),   // Ă
    ('\u{104}', "A"),   // Ą
    ('\u{106}', "C"),   // Ć
    ('\u{108}', "C"),   // Ĉ
    ('\u{10A}', "C"),   // Ċ
    ('\u{10C}', "C"),   // Č
    ('\u{10E}', "D"),   // Ď
    ('\u{110}', "D"),   // Đ
    ('\u{112}', "E"),   // Ē
    ('\u{114}', "E"),   // Ĕ
    ('\u{116}', "E"),   // Ė
    ('\u{118}', "E"),   // Ę
    ('\u{11A}', "E"),   // Ě
    ('\u{11C}', "G"),   // Ĝ
    ('\u{11E}', "G"),   // Ğ
    ('\u{120}', "G"),   // Ġ
    ('\u{122}', "G"),   // Ģ
    ('\u{124}', "H"),   // Ĥ
    ('\u{126}', "H"),   // Ħ
    ('\u{128}', "I"),   // Ĩ
    ('\u{12A}', "I"),   // Ī
    ('\u{12C}', "I"),   // Ĭ
    ('\u{12E}', "I"),   // Į
    ('\u{130}', "I"),   // İ
    ('\u{131}', "I"),   // ı
    ('\u{132}', "IJ"),  // Ĳ
    ('\u{134}', "J"),   // Ĵ
    ('\u{136}', "K"),   // Ķ
    ('\u{139}', "L"),   // Ĺ
    ('\u{13B}', "L"),   // Ļ
    ('\u{13D}', "L"),   // Ľ
    ('\u{13F}', "L"),   // Ŀ
    ('\u{141}', "L"),   // Ł
    ('\u{143}', "N"),   // Ń
    ('\u{145}', "N"),   // Ņ
    ('\u{147}', "N"),   // Ň
    ('\u{14A}', "N"),   // Ŋ
    ('\u{14C}', "O"),   // Ō
    ('\u{14E}', "O"),   // Ŏ
    ('\u{150}', "O"),   // Ő
    ('\u{152}', "OE"),  // Œ
    ('\u{154}', "R"),   // Ŕ
    ('\u{156}', "R"),   // Ŗ
    ('\u{158}', "R"),   // Ř
    ('\u{15A}', "S"),   // Ś
    ('\u{15C}', "S"),   // Ŝ
    ('\u{15E}', "S"),   // Ş
    ('\u{160}', "S"),   // Š
    ('\u{162}', "T"),   // Ţ
    ('\u{164}', "T"),   // Ť
    ('\u{166}', "T"),   // Ŧ
    ('\u{168}', "U"),   // Ũ
    ('\u{16A}', "U"),   // Ū
    ('\u{16C}', "U"),   // Ŭ
    ('\u{16E}', "U"),   // Ů
    ('\u{170}', "U"),   // Ű
    ('\u{172}', "U"),   // Ų
    ('\u{174}', "W"),   // Ŵ
    ('\u{176}', "Y"),   // Ŷ
    ('\u{178}', "Y"),   // Ÿ
    ('\u{179}', "Z"),   // Ź
    ('\u{17B}', "Z"),   // Ż
    ('\u{17D}', "Z"),   // Ž
    ('\u{218}', "S"),   // Ș; not in the table, see the module documentation
    ('\u{21A}', "T"),   // Ț; not in the table, see the module documentation
    ('\u{1E9E}', "SS"), // ẞ
];

/// Table B, the Cyrillic letters, sorted by code point as the standard
/// prints it, without the exceptions of a language ([`exception`] and
/// [`first_character`]). Each row holds a capital and its spelling. An
/// empty spelling is a letter that is not written.
///
/// The rows marked "no row" are not in the standard. U+04BA, `Һ`, is in
/// the standard and not here: it is printed with `C`, the spelling of `Ћ`.
/// The module documentation gives the reason for each.
const CYRILLIC: &[(char, &str)] = &[
    ('\u{401}', "E"),    // Ё
    ('\u{402}', "D"),    // Ђ, printed with the glyph of Ћ
    ('\u{403}', "G"),    // Ѓ, no row: the rule printed at U+0492
    ('\u{404}', "IE"),   // Є
    ('\u{405}', "DZ"),   // Ѕ
    ('\u{406}', "I"),    // І
    ('\u{407}', "I"),    // Ї
    ('\u{408}', "J"),    // Ј
    ('\u{409}', "LJ"),   // Љ
    ('\u{40A}', "NJ"),   // Њ
    ('\u{40B}', "C"),    // Ћ, no row: the rule printed at U+04BA
    ('\u{40C}', "K"),    // Ќ
    ('\u{40E}', "U"),    // Ў
    ('\u{40F}', "DZ"),   // Џ
    ('\u{410}', "A"),    // А
    ('\u{411}', "B"),    // Б
    ('\u{412}', "V"),    // В
    ('\u{413}', "G"),    // Г
    ('\u{414}', "D"),    // Д
    ('\u{415}', "E"),    // Е
    ('\u{416}', "ZH"),   // Ж
    ('\u{417}', "Z"),    // З
    ('\u{418}', "I"),    // И
    ('\u{419}', "I"),    // Й
    ('\u{41A}', "K"),    // К
    ('\u{41B}', "L"),    // Л
    ('\u{41C}', "M"),    // М
    ('\u{41D}', "N"),    // Н
    ('\u{41E}', "O"),    // О
    ('\u{41F}', "P"),    // П
    ('\u{420}', "R"),    // Р
    ('\u{421}', "S"),    // С
    ('\u{422}', "T"),    // Т
    ('\u{423}', "U"),    // У
    ('\u{424}', "F"),    // Ф
    ('\u{425}', "KH"),   // Х
    ('\u{426}', "TS"),   // Ц
    ('\u{427}', "CH"),   // Ч
    ('\u{428}', "SH"),   // Ш
    ('\u{429}', "SHCH"), // Щ
    ('\u{42A}', "IE"),   // Ъ
    ('\u{42B}', "Y"),    // Ы
    ('\u{42C}', ""),     // Ь, no row: not written
    ('\u{42D}', "E"),    // Э
    ('\u{42E}', "IU"),   // Ю
    ('\u{42F}', "IA"),   // Я
    ('\u{46A}', "U"),    // Ѫ
    ('\u{474}', "Y"),    // Ѵ
    ('\u{490}', "G"),    // Ґ
    ('\u{492}', "G"),    // Ғ
];

/// Returns the spelling that `language` has for `letter`, a capital, where
/// it differs from the row of [`CYRILLIC`].
fn exception(language: Language, letter: char) -> Option<&'static str> {
    use Language::{Belarusian, Bulgarian, Macedonian, Serbian, Ukrainian};
    Some(match (letter, language) {
        ('Ё', Belarusian) => "IO",
        // The rule of `Ѓ`, which the standard prints at `Ғ`.
        ('Ѓ' | 'Ғ', Macedonian) => "GJ",
        ('Ќ', Macedonian) => "KJ",
        ('Џ', Macedonian) => "DJ",
        // As printed. Serbian `г` is `g`, which `Practice::National` writes.
        ('Г', Belarusian | Serbian | Ukrainian) => "H",
        ('Ж', Serbian) => "Z",
        ('И', Ukrainian) => "Y",
        ('Х', Macedonian | Serbian) => "H",
        ('Ц', Macedonian | Serbian) => "C",
        ('Ч', Serbian) => "C",
        ('Ш', Serbian) => "S",
        ('Щ', Bulgarian) => "SHT",
        // No row. Bulgaria's regulation on identity documents writes `Y`.
        ('Ь', Bulgarian) => "Y",
        _ => return None,
    })
}

/// Returns the spelling that Bulgaria's own rule has for `letter`, a
/// capital, where it differs from the standard's spelling for Bulgarian.
///
/// The source is Annex 1 to the Regulation on the issuing of Bulgarian
/// identity documents (decree 13 of the Council of Ministers of 2010, State
/// Gazette 12 of 2010). Its other letters have the spelling of table B.
/// Its one note is the rule of [`Pieces::bulgarian_ending`].
fn bulgarian(letter: char) -> Option<&'static str> {
    Some(match letter {
        'Й' => "Y",
        'Х' => "H",
        'Ъ' => "A",
        'Ю' => "YU",
        'Я' => "YA",
        _ => return None,
    })
}

/// Returns the spelling of a Ukrainian `letter`, a capital, that is the
/// first character of a word. Elsewhere the letter has the spelling of its
/// row.
fn first_character(letter: char) -> Option<&'static str> {
    Some(match letter {
        'Є' => "YE",
        'Ї' => "YI",
        'Й' => "Y",
        'Ю' => "YU",
        'Я' => "YA",
        _ => return None,
    })
}

/// Returns the spelling of `letter` in a table of `(capital, spelling)`
/// rows that is sorted by capital.
fn row(table: &[(char, &'static str)], letter: char) -> Option<&'static str> {
    let index = table.binary_search_by_key(&letter, |&(capital, _)| capital);
    table.get(index.ok()?).map(|&(_, spelling)| spelling)
}

/// The position of `А`, U+0410, in [`CYRILLIC`]. The 32 rows from there to
/// `Я` stand together.
const FIRST_BASIC: usize = 14;

/// Returns the spelling of `letter` in [`CYRILLIC`]. `А` to `Я` are read by
/// their position, without a search.
fn cyrillic(letter: char) -> Option<&'static str> {
    let basic = u32::from(letter)
        .checked_sub(0x410)
        .filter(|offset| *offset < 0x20)
        .and_then(|offset| usize::try_from(offset).ok())
        .and_then(|offset| offset.checked_add(FIRST_BASIC));
    match basic {
        Some(index) => CYRILLIC.get(index).map(|&(_, spelling)| spelling),
        None => row(CYRILLIC, letter),
    }
}

/// Returns the capital of a small letter of the two tables, and any other
/// character as it is.
///
/// The standard lists capitals, and a name is written the same in either
/// case. The pairs are spelled out here, not taken from the standard
/// library, so that the output does not change with the Rust version.
fn capital(scalar: char) -> char {
    let point = u32::from(scalar);
    let folded = match point {
        // `a` to `z`, `à` to `þ` without the division sign, `а` to `я`.
        0x61..=0x7A | 0xE0..=0xF6 | 0xF8..=0xFE | 0x430..=0x44F => point.checked_sub(0x20),
        // `ß` and `ÿ`, whose capitals lie in other blocks.
        0xDF => Some(0x1E9E),
        0xFF => Some(0x178),
        // `ѐ` to `џ`.
        0x450..=0x45F => point.checked_sub(0x50),
        // Pairs with the capital on the even code point. U+0130 and U+0131,
        // the two forms of `i` in Turkish, are rows of their own.
        0x100..=0x12F
        | 0x132..=0x137
        | 0x14A..=0x177
        | 0x218..=0x21B
        | 0x46A..=0x46B
        | 0x474..=0x475
        | 0x490..=0x493 => Some(point & !1),
        // Pairs with the capital on the odd code point.
        0x139..=0x148 | 0x179..=0x17E => point.checked_sub(1).map(|even| even | 1),
        _ => None,
    };
    folded.and_then(char::from_u32).unwrap_or(scalar)
}

/// Returns the letter of the tables that `letter`, a capital, and the
/// combining `mark` after it are the decomposed form of.
///
/// These are the canonical decompositions of Unicode for every row that has
/// one, so `u` + U+0308 is read as `ü`.
fn compose(letter: char, mark: char) -> Option<char> {
    // The marks of the rows below are all between U+0300 and U+0328.
    if !matches!(mark, '\u{300}'..='\u{328}') {
        return None;
    }
    Some(match (letter, mark) {
        ('A', '\u{300}') => '\u{C0}',        // À
        ('E', '\u{300}') => '\u{C8}',        // È
        ('I', '\u{300}') => '\u{CC}',        // Ì
        ('O', '\u{300}') => '\u{D2}',        // Ò
        ('U', '\u{300}') => '\u{D9}',        // Ù
        ('A', '\u{301}') => '\u{C1}',        // Á
        ('C', '\u{301}') => '\u{106}',       // Ć
        ('E', '\u{301}') => '\u{C9}',        // É
        ('I', '\u{301}') => '\u{CD}',        // Í
        ('L', '\u{301}') => '\u{139}',       // Ĺ
        ('N', '\u{301}') => '\u{143}',       // Ń
        ('O', '\u{301}') => '\u{D3}',        // Ó
        ('R', '\u{301}') => '\u{154}',       // Ŕ
        ('S', '\u{301}') => '\u{15A}',       // Ś
        ('U', '\u{301}') => '\u{DA}',        // Ú
        ('Y', '\u{301}') => '\u{DD}',        // Ý
        ('Z', '\u{301}') => '\u{179}',       // Ź
        ('\u{413}', '\u{301}') => '\u{403}', // Ѓ
        ('\u{41A}', '\u{301}') => '\u{40C}', // Ќ
        ('A', '\u{302}') => '\u{C2}',        // Â
        ('C', '\u{302}') => '\u{108}',       // Ĉ
        ('E', '\u{302}') => '\u{CA}',        // Ê
        ('G', '\u{302}') => '\u{11C}',       // Ĝ
        ('H', '\u{302}') => '\u{124}',       // Ĥ
        ('I', '\u{302}') => '\u{CE}',        // Î
        ('J', '\u{302}') => '\u{134}',       // Ĵ
        ('O', '\u{302}') => '\u{D4}',        // Ô
        ('S', '\u{302}') => '\u{15C}',       // Ŝ
        ('U', '\u{302}') => '\u{DB}',        // Û
        ('W', '\u{302}') => '\u{174}',       // Ŵ
        ('Y', '\u{302}') => '\u{176}',       // Ŷ
        ('A', '\u{303}') => '\u{C3}',        // Ã
        ('I', '\u{303}') => '\u{128}',       // Ĩ
        ('N', '\u{303}') => '\u{D1}',        // Ñ
        ('O', '\u{303}') => '\u{D5}',        // Õ
        ('U', '\u{303}') => '\u{168}',       // Ũ
        ('A', '\u{304}') => '\u{100}',       // Ā
        ('E', '\u{304}') => '\u{112}',       // Ē
        ('I', '\u{304}') => '\u{12A}',       // Ī
        ('O', '\u{304}') => '\u{14C}',       // Ō
        ('U', '\u{304}') => '\u{16A}',       // Ū
        ('A', '\u{306}') => '\u{102}',       // Ă
        ('E', '\u{306}') => '\u{114}',       // Ĕ
        ('G', '\u{306}') => '\u{11E}',       // Ğ
        ('I', '\u{306}') => '\u{12C}',       // Ĭ
        ('O', '\u{306}') => '\u{14E}',       // Ŏ
        ('U', '\u{306}') => '\u{16C}',       // Ŭ
        ('\u{418}', '\u{306}') => '\u{419}', // Й
        ('\u{423}', '\u{306}') => '\u{40E}', // Ў
        ('C', '\u{307}') => '\u{10A}',       // Ċ
        ('E', '\u{307}') => '\u{116}',       // Ė
        ('G', '\u{307}') => '\u{120}',       // Ġ
        ('I', '\u{307}') => '\u{130}',       // İ
        ('Z', '\u{307}') => '\u{17B}',       // Ż
        ('A', '\u{308}') => '\u{C4}',        // Ä
        ('E', '\u{308}') => '\u{CB}',        // Ë
        ('I', '\u{308}') => '\u{CF}',        // Ï
        ('O', '\u{308}') => '\u{D6}',        // Ö
        ('U', '\u{308}') => '\u{DC}',        // Ü
        ('Y', '\u{308}') => '\u{178}',       // Ÿ
        ('\u{406}', '\u{308}') => '\u{407}', // Ї
        ('\u{415}', '\u{308}') => '\u{401}', // Ё
        ('A', '\u{30A}') => '\u{C5}',        // Å
        ('U', '\u{30A}') => '\u{16E}',       // Ů
        ('O', '\u{30B}') => '\u{150}',       // Ő
        ('U', '\u{30B}') => '\u{170}',       // Ű
        ('C', '\u{30C}') => '\u{10C}',       // Č
        ('D', '\u{30C}') => '\u{10E}',       // Ď
        ('E', '\u{30C}') => '\u{11A}',       // Ě
        ('L', '\u{30C}') => '\u{13D}',       // Ľ
        ('N', '\u{30C}') => '\u{147}',       // Ň
        ('R', '\u{30C}') => '\u{158}',       // Ř
        ('S', '\u{30C}') => '\u{160}',       // Š
        ('T', '\u{30C}') => '\u{164}',       // Ť
        ('Z', '\u{30C}') => '\u{17D}',       // Ž
        ('S', '\u{326}') => '\u{218}',       // Ș
        ('T', '\u{326}') => '\u{21A}',       // Ț
        ('C', '\u{327}') => '\u{C7}',        // Ç
        ('G', '\u{327}') => '\u{122}',       // Ģ
        ('K', '\u{327}') => '\u{136}',       // Ķ
        ('L', '\u{327}') => '\u{13B}',       // Ļ
        ('N', '\u{327}') => '\u{145}',       // Ņ
        ('R', '\u{327}') => '\u{156}',       // Ŗ
        ('S', '\u{327}') => '\u{15E}',       // Ş
        ('T', '\u{327}') => '\u{162}',       // Ţ
        ('A', '\u{328}') => '\u{104}',       // Ą
        ('E', '\u{328}') => '\u{118}',       // Ę
        ('I', '\u{328}') => '\u{12E}',       // Į
        ('U', '\u{328}') => '\u{172}',       // Ų
        _ => return None,
    })
}

/// What a character that is not a letter does to a name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Sign {
    /// It ends a name component: a space, a hyphen, or a comma.
    Separator,
    /// It is left out: an apostrophe or other punctuation.
    Omitted,
}

/// Tells whether `scalar` is punctuation that section 4.6 of the standard
/// gives a rule for, and which rule.
///
/// The standard names the apostrophe, the hyphen, the comma, and "other
/// punctuation". What counts as each is this crate's reading of those
/// words. Spaces are not named. A space between two names is what makes
/// them two components, so it is a separator too.
///
/// The separators are complete: every space and every dash of Unicode, the
/// controls that break a line, and the commas. The punctuation that is left
/// out is a list, and a character that is not on it is unmapped.
///
/// Symbols are not punctuation. `+`, `=`, `$`, and the like are unmapped.
/// So is `<` for a strict converter, so that a string which already is an
/// MRZ line is rejected instead of losing its fillers. A `lenient`
/// converter reads `<` as the filler that it is.
pub(super) fn sign(scalar: char, lenient: bool) -> Option<Sign> {
    Some(match scalar {
        // The space, and the controls that break a line or a page.
        ' ' | '\t' | '\n' | '\u{B}' | '\u{C}' | '\r' | '\u{85}' => Sign::Separator,
        // The hyphen and the minus sign. The other dashes are at the end.
        '-' | '\u{2212}' => Sign::Separator,
        // The comma, and the commas of Arabic and of Chinese and Japanese,
        // with their small, fullwidth, and halfwidth forms.
        ',' | '\u{60C}' | '\u{3001}' | '\u{FE50}' | '\u{FE51}' | '\u{FF0C}' | '\u{FF64}' => {
            Sign::Separator
        }
        // The dot that Japanese puts between the parts of a foreign name,
        // and its halfwidth form.
        '\u{30FB}' | '\u{FF65}' => Sign::Separator,
        '<' if lenient => Sign::Separator,
        // The apostrophe and the characters that are typed for it: the
        // grave and acute accents, the ʻokina, the modifier apostrophe,
        // and the single quotation marks.
        '\'' | '`' | '\u{B4}' | '\u{2BB}' | '\u{2BC}' | '\u{2018}' | '\u{2019}' => Sign::Omitted,
        // The other punctuation of ASCII.
        '!' | '"' | '#' | '%' | '&' | '(' | ')' | '*' | '.' | '/' | ':' | ';' | '?' | '@' | '['
        | '\\' | ']' | '_' | '{' | '}' => Sign::Omitted,
        // `¡`, `«`, `·`, `»`, `¿`, the low and double quotation marks, the
        // ellipsis, and the single angle quotation marks.
        '\u{A1}'
        | '\u{AB}'
        | '\u{B7}'
        | '\u{BB}'
        | '\u{BF}'
        | '\u{201A}'
        | '\u{201C}'..='\u{201E}'
        | '\u{2026}'
        | '\u{2039}'
        | '\u{203A}' => Sign::Omitted,
        // Every other space and dash: the general categories Z and Pd.
        _ if !scalar.is_ascii() && context::is_space_or_dash(scalar) => Sign::Separator,
        _ => return None,
    })
}

/// What to write for one character of a name, or for a run of them.
#[derive(Clone, Copy, Debug)]
enum Piece<'text> {
    /// Letters or fillers that every spelling of the name has.
    Text(&'static str),
    /// A letter with more than one spelling.
    Choice(&'static Choice),
    /// A run of ASCII letters, as it stands in the name. It is written in
    /// capitals.
    Letters(&'text str),
    /// A run of letters that the tables do not have, as it stands in the
    /// name. A lenient converter writes the letters of its ordinary
    /// spelling. The run has at least one.
    Converted(&'text str),
}

impl Piece<'_> {
    /// Whether the piece writes nothing, as the soft sign does.
    fn is_empty(self) -> bool {
        matches!(self, Self::Text(""))
    }
}

/// Returns the text of a `choice` that `alternative` selects.
fn chosen(choice: &Choice, alternative: Alternative) -> &'static str {
    match alternative {
        Alternative::First => choice.first,
        Alternative::Plain => choice.plain,
        Alternative::Escaped => choice.escaped,
    }
}

/// Returns the capital of an ASCII letter, as text, and `None` for any other
/// byte.
fn capital_letter(byte: u8) -> Option<&'static str> {
    let index = usize::from(byte.to_ascii_uppercase().checked_sub(b'A')?);
    LETTERS.get(index..index.checked_add(1)?)
}

/// A sink for the ordinary converter that keeps the ASCII letters of what
/// is written to it, as capitals, and passes them on to a caller's sink.
struct Capitals<'sink, W: ?Sized>(&'sink mut W);

impl<W: fmt::Write + ?Sized> Sink for Capitals<'_, W> {
    type Error = fmt::Error;

    fn write_str(&mut self, text: &str) -> fmt::Result {
        for letter in text.bytes().filter_map(capital_letter) {
            self.0.write_str(letter)?;
        }
        Ok(())
    }

    fn write_char(&mut self, character: char) -> fmt::Result {
        match u8::try_from(character).ok().and_then(capital_letter) {
            Some(letter) => self.0.write_str(letter),
            None => Ok(()),
        }
    }
}

/// The same for a `String`, which refuses no write.
struct PushCapitals<'sink>(&'sink mut String);

impl Sink for PushCapitals<'_> {
    type Error = Infallible;

    fn write_str(&mut self, text: &str) -> Result<(), Infallible> {
        for letter in text.bytes().filter_map(capital_letter) {
            self.0.push_str(letter);
        }
        Ok(())
    }

    fn write_char(&mut self, character: char) -> Result<(), Infallible> {
        if let Some(letter) = u8::try_from(character).ok().and_then(capital_letter) {
            self.0.push_str(letter);
        }
        Ok(())
    }
}

/// Why a [`Probe`] stopped a conversion.
enum Stop {
    /// A letter came, and the probe was told to stop at the first one.
    Letter,
    /// A letter of the run has no spelling.
    Unmapped(UnmappedCharacter),
}

/// A sink that writes nothing. It notes whether a letter came, and stops at
/// a letter that the converter has no spelling for.
struct Probe {
    /// Whether an ASCII letter was written.
    letters: bool,
    /// Whether to stop at the first letter. That is enough for a run that
    /// was read before and had a spelling for each of its letters.
    first_letter_only: bool,
}

impl Probe {
    fn note(&mut self, letters: bool) -> Result<(), Stop> {
        self.letters |= letters;
        if self.letters && self.first_letter_only {
            return Err(Stop::Letter);
        }
        Ok(())
    }
}

impl Sink for Probe {
    type Error = Stop;

    fn write_str(&mut self, text: &str) -> Result<(), Stop> {
        self.note(text.bytes().any(|byte| byte.is_ascii_alphabetic()))
    }

    fn write_char(&mut self, character: char) -> Result<(), Stop> {
        self.note(character.is_ascii_alphabetic())
    }

    /// A letter without a spelling would be lost without a trace, so it is
    /// an error. A mark without one adds nothing to a name.
    fn unmapped(&mut self, unmapped: UnmappedCharacter) -> Result<(), Stop> {
        if context::is_letter(unmapped.character) {
            Err(Stop::Unmapped(unmapped))
        } else {
            Ok(())
        }
    }
}

/// Tells whether the ordinary spelling of `run` holds a letter. The error is
/// the first letter of the run that the converter has no spelling for, with
/// its place in the run.
///
/// `checked` says that the run was read before without an error. The
/// conversion then stops at the first letter that it writes.
fn spelled(
    converter: &Transliterator,
    run: &str,
    checked: bool,
) -> Result<bool, UnmappedCharacter> {
    let mut probe = Probe {
        letters: false,
        first_letter_only: checked,
    };
    match converter.append(run, &mut probe, &[]) {
        Ok(()) => Ok(probe.letters),
        Err(Stop::Letter) => Ok(true),
        Err(Stop::Unmapped(unmapped)) => Err(unmapped),
    }
}

/// Appends the letters of the ordinary spelling of `run` to `output`, as
/// capitals.
fn push_converted(converter: &Transliterator, run: &str, output: &mut String) {
    match converter.append(run, &mut PushCapitals(output), &[]) {
        Ok(()) => {}
        // `Infallible` has no values, so this arm needs no code.
        Err(never) => match never {},
    }
}

/// Returns the ASCII letters that `text` starts with and that are written
/// as their capitals whatever follows them. The last letter of a run stays
/// behind when a character that is not ASCII follows it, because that can
/// be a combining mark that makes another letter of it.
fn plain_letters(text: &str) -> &str {
    let bytes = text.as_bytes();
    let letters = bytes
        .iter()
        .position(|byte| !byte.is_ascii_alphabetic())
        .unwrap_or(bytes.len());
    let joined = bytes.get(letters).is_some_and(|byte| !byte.is_ascii());
    text.get(..letters.saturating_sub(usize::from(joined)))
        .unwrap_or_default()
}

/// Appends ASCII `letters` to `output`, as capitals.
fn push_letters(output: &mut String, letters: &str) {
    let start = output.len();
    output.push_str(letters);
    if let Some(added) = output.get_mut(start..) {
        added.make_ascii_uppercase();
    }
}

/// Writes ASCII `letters` to `output`, as capitals.
fn write_letters(letters: &str, output: &mut (impl fmt::Write + ?Sized)) -> fmt::Result {
    let mut buffer = [0_u8; 32];
    let mut rest = letters.as_bytes();
    while !rest.is_empty() {
        let (chunk, later) = rest.split_at_checked(buffer.len()).unwrap_or((rest, &[]));
        let mut length: usize = 0;
        for (slot, byte) in buffer.iter_mut().zip(chunk) {
            *slot = byte.to_ascii_uppercase();
            length = length.saturating_add(1);
        }
        let capitals = buffer
            .get(..length)
            .and_then(|bytes| core::str::from_utf8(bytes).ok())
            .ok_or(fmt::Error)?;
        output.write_str(capitals)?;
        rest = later;
    }
    Ok(())
}

/// Reads one identifier and yields its [`Piece`]s, with a filler between
/// two name components.
#[derive(Clone, Debug)]
struct Pieces<'text> {
    /// The whole identifier.
    text: &'text str,
    /// The part that is still to read.
    rest: &'text str,
    language: Language,
    practice: Practice,
    /// Whether a letter that the tables do not have is converted. If not,
    /// it is an error.
    lenient: bool,
    /// The converter for those letters. `None` in a build without the
    /// rules of the locale, which makes such a letter an error.
    ordinary: Option<Transliterator>,
    /// Whether the identifier was read before without an error, so that
    /// its letters need no second check.
    checked: bool,
    /// Whether a letter has been written. A filler never comes first.
    written: bool,
    /// Whether a separator was read since the last letter that was written.
    separated: bool,
    /// The letter that follows a filler, kept for the next call.
    held: Option<Piece<'text>>,
}

impl<'text> Pieces<'text> {
    fn new(text: &'text str, converter: &Icao9303) -> Self {
        Self {
            text,
            rest: text,
            language: converter.language,
            practice: converter.practice,
            lenient: converter.strictness == Strictness::Lenient,
            ordinary: converter.ordinary,
            checked: false,
            written: false,
            separated: false,
            held: None,
        }
    }

    /// Returns the piece for `letter`, a capital, or `None` when no table
    /// has it. `first` tells whether it is the first letter of a name
    /// component. `after` is the text that follows it, and is moved past a
    /// second letter that is read together with the first.
    fn letter(&self, letter: char, first: bool, after: &mut &'text str) -> Option<Piece<'text>> {
        if letter.is_ascii() {
            // The capitals are the only ASCII characters of the tables.
            if !letter.is_ascii_uppercase() {
                return None;
            }
            return capital_letter(u8::try_from(letter).ok()?).map(Piece::Text);
        }
        // Table B lies in U+0400 to U+04FF, and table A outside it.
        if !matches!(letter, '\u{400}'..='\u{4FF}') {
            if !matches!(letter, '\u{C0}'..='\u{21A}' | '\u{1E9E}') {
                return None;
            }
            if let Some(choice) = alternatives(letter) {
                return Some(Piece::Choice(choice));
            }
            return row(LATIN, letter).map(Piece::Text);
        }
        let national = self.practice == Practice::National;
        if self.language == Language::Ukrainian {
            // Ukraine writes `зг` as `ZGH`, to keep it apart from `ZH`,
            // which is `ж`. The rows of the table give `ZH`.
            if national && letter == 'З' {
                let mut following = after.chars();
                // `г` with an acute accent is another letter, `ѓ`.
                let pair = following.next().map(capital) == Some('Г')
                    && !following
                        .clone()
                        .next()
                        .is_some_and(|mark| compose('Г', mark).is_some());
                if pair {
                    *after = following.as_str();
                    return Some(Piece::Text("ZGH"));
                }
            }
            if first {
                if let Some(spelling) = first_character(letter) {
                    return Some(Piece::Text(spelling));
                }
            }
        }
        if national && self.language == Language::Bulgarian {
            if let Some(rest) = self.bulgarian_ending(letter, after) {
                *after = rest;
                return Some(Piece::Text("IA"));
            }
            if let Some(spelling) = bulgarian(letter) {
                return Some(Piece::Text(spelling));
            }
        }
        // Serbia enters a name in Serbian Latin script, where `г` is `g`
        // (Law on Travel Documents, article 26).
        if national && self.language == Language::Serbian && letter == 'Г' {
            return Some(Piece::Text("G"));
        }
        exception(self.language, letter)
            .or_else(|| cyrillic(letter))
            .map(Piece::Text)
    }

    /// Returns the text behind `ия` when `letter`, a capital, and the start
    /// of `after` are that pair and it ends a name component. Bulgaria
    /// writes the pair `IA` there, as in `Мария`, `MARIA`, and `IYA`
    /// elsewhere.
    ///
    /// The component ends at a separator and at the end of the identifier.
    /// What is left out of the name, such as an apostrophe, does not end
    /// it: `Мария'н` is one component.
    fn bulgarian_ending(&self, letter: char, after: &'text str) -> Option<&'text str> {
        if letter != 'И' {
            return None;
        }
        let mut following = after.chars();
        if following.next().map(capital) != Some('Я') {
            return None;
        }
        let rest = following.as_str();
        let ends = match rest.chars().find(|scalar| !self.is_left_out(*scalar)) {
            Some(next) => sign(next, self.lenient) == Some(Sign::Separator),
            None => true,
        };
        ends.then_some(rest)
    }

    /// Whether `scalar` adds nothing to a name and does not end a
    /// component: a mark, punctuation that is left out, and for a lenient
    /// converter anything that is not a letter.
    fn is_left_out(&self, scalar: char) -> bool {
        match sign(scalar, self.lenient) {
            Some(Sign::Omitted) => true,
            Some(Sign::Separator) => false,
            None => context::is_any_mark(scalar) || (self.lenient && !context::is_letter(scalar)),
        }
    }

    /// Whether `text` starts with a letter that a table has.
    fn starts_with_table_letter(&self, text: &'text str) -> bool {
        let mut scalars = text.chars();
        let Some(scalar) = scalars.next() else {
            return false;
        };
        let mut letter = capital(scalar);
        let mut after = scalars.as_str();
        if let Some(composed) = scalars.next().and_then(|mark| compose(letter, mark)) {
            letter = composed;
        }
        // Every table has the same letters, whatever their place in a name.
        self.letter(letter, false, &mut after).is_some()
    }

    /// Returns the run of letters that no table has and that `run` starts
    /// with. `run` starts with one such letter, and `after` is the text
    /// behind it. The run ends in front of a letter of the tables, and in
    /// front of anything that is not a letter or a mark.
    fn run_outside_tables(&self, run: &'text str, mut after: &'text str) -> &'text str {
        loop {
            let mut scalars = after.chars();
            let more = scalars.next().is_some_and(|scalar| {
                (context::is_letter(scalar) || context::is_any_mark(scalar))
                    && sign(scalar, self.lenient).is_none()
                    && !self.starts_with_table_letter(after)
            });
            if !more {
                return context::before(run, after);
            }
            after = scalars.as_str();
        }
    }

    /// Yields `piece`, with a filler in front of it when a separator was
    /// read since the last piece.
    fn yield_piece(&mut self, piece: Piece<'text>) -> Piece<'text> {
        self.written = true;
        if self.separated {
            self.separated = false;
            self.held = Some(piece);
            return Piece::Text(FILLER);
        }
        piece
    }

    /// Ends the reading with an error for `character` at `byte_offset`.
    fn fail(&mut self, character: char, byte_offset: usize) -> UnmappedCharacter {
        self.rest = "";
        UnmappedCharacter {
            character,
            byte_offset,
        }
    }
}

impl<'text> Iterator for Pieces<'text> {
    type Item = Result<Piece<'text>, UnmappedCharacter>;

    /// Returns the next piece, or the first character that no rule covers.
    /// After an error the identifier counts as read to its end.
    fn next(&mut self) -> Option<Self::Item> {
        if let Some(piece) = self.held.take() {
            return Some(Ok(piece));
        }
        loop {
            let mut scalars = self.rest.chars();
            let scalar = scalars.next()?;
            let mut after = scalars.as_str();
            if let Some(sign) = sign(scalar, self.lenient) {
                self.rest = after;
                self.separated |= sign == Sign::Separator && self.written;
                continue;
            }
            if scalar.is_ascii_alphabetic() {
                let letters = plain_letters(self.rest);
                if !letters.is_empty() {
                    self.rest = self.rest.get(letters.len()..).unwrap_or_default();
                    return Some(Ok(self.yield_piece(Piece::Letters(letters))));
                }
            }
            // The first letter of a name component: nothing is written yet,
            // or a separator came since. What is left out between two
            // letters, such as an apostrophe, does not start a component.
            let first = !self.written || self.separated;
            let mut letter = capital(scalar);
            let mut marks = after.chars();
            if let Some(composed) = marks.next().and_then(|mark| compose(letter, mark)) {
                letter = composed;
                after = marks.as_str();
            }
            let piece = if let Some(piece) = self.letter(letter, first, &mut after) {
                piece
            } else {
                let offset = context::before(self.text, self.rest).len();
                if !self.lenient {
                    return Some(Err(self.fail(scalar, offset)));
                }
                let is_letter = context::is_letter(scalar);
                if !is_letter && !context::is_any_mark(scalar) {
                    // A digit, a symbol, or an emoji: left out.
                    self.rest = after;
                    continue;
                }
                let Some(converter) = self.ordinary else {
                    // This build has no rules for the locale. A letter
                    // cannot be spelled, and a mark alone adds nothing.
                    if is_letter {
                        return Some(Err(self.fail(scalar, offset)));
                    }
                    self.rest = after;
                    continue;
                };
                let run = self.run_outside_tables(self.rest, after);
                after = self.rest.get(run.len()..).unwrap_or_default();
                match spelled(&converter, run, self.checked) {
                    Ok(true) => Piece::Converted(run),
                    Ok(false) => Piece::Text(""),
                    Err(unmapped) => {
                        let offset = offset.saturating_add(unmapped.byte_offset);
                        return Some(Err(self.fail(unmapped.character, offset)));
                    }
                }
            };
            self.rest = after;
            if piece.is_empty() {
                continue;
            }
            return Some(Ok(self.yield_piece(piece)));
        }
    }
}

/// Reads a primary and a secondary identifier and yields the pieces of the
/// whole name, with `<<` between the two when neither is empty.
#[derive(Clone, Debug)]
struct NamePieces<'text> {
    primary: Pieces<'text>,
    secondary: Pieces<'text>,
    /// Whether the secondary identifier has begun.
    joined: bool,
    /// The first piece of the secondary identifier, kept while `<<` is
    /// returned in front of it.
    held: Option<Piece<'text>>,
}

impl NamePieces<'_> {
    /// Marks the name as read before without an error.
    fn checked(mut self) -> Self {
        self.primary.checked = true;
        self.secondary.checked = true;
        self
    }
}

impl<'text> Iterator for NamePieces<'text> {
    type Item = Result<Piece<'text>, Icao9303Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(piece) = self.held.take() {
            return Some(Ok(piece));
        }
        if let Some(piece) = self.primary.next() {
            return Some(piece.map_err(Icao9303Error::Primary));
        }
        let piece = match self.secondary.next()? {
            Ok(piece) => piece,
            Err(unmapped) => return Some(Err(Icao9303Error::Secondary(unmapped))),
        };
        if self.primary.written && !self.joined {
            self.held = Some(piece);
            self.joined = true;
            return Some(Ok(Piece::Text(IDENTIFIER_BREAK)));
        }
        self.joined = true;
        Some(Ok(piece))
    }
}

/// Writes a name as ICAO Doc 9303 puts it in the machine-readable zone
/// (MRZ) of a passport or an identity card.
///
/// The MRZ is the block of capitals, digits, and `<` that a document reader
/// scans. A name in it has only the letters `A` to `Z`. `<` stands between
/// its parts, and `<<` between the family name and the given names:
///
/// ```
/// use text_transliterate::Icao9303;
///
/// let mrz = Icao9303::default();
/// assert_eq!(mrz.name("Eriksson", "Anna Maria")?, "ERIKSSON<<ANNA<MARIA");
/// assert_eq!(mrz.name("D’Artagnan", "Marie-Élise")?, "DARTAGNAN<<MARIE<ELISE");
///
/// let ukrainian = Icao9303::new("uk")?;
/// assert_eq!(ukrainian.name("Яременко", "Юлія")?, "YAREMENKO<<YULIIA");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The rules are those of ICAO Doc 9303, *Machine Readable Travel
/// Documents*, Part 3, eighth edition (2021, amended 2022 and 2024): section 4.6 for the layout of
/// a name, and the tables A (Latin) and B (Cyrillic) of section 6 for its
/// letters.
///
/// # What it is for, and what it is not
///
/// Use it to compare a name that a person typed, or that a register holds,
/// with the name read from an MRZ. [`name`](Self::name) gives one spelling
/// of the name, and [`name_variants`](Self::name_variants) gives every
/// spelling that the standard allows.
///
/// - **It is the spelling of the MRZ, not the name printed on the
///   document.** The printed name can keep its accents and its own script,
///   and the standard says that the two can differ.
/// - **A State can write a name otherwise.** The tables are
///   recommendations. Bulgaria writes the names in its documents by its own
///   table, where `Ъ` is `A` and `Я` is `YA`, and table B has `IE` and
///   `IA`. [`with_practice`](Self::with_practice) selects Bulgaria's rule.
///   A State can also let a citizen choose: Belarus and Bulgaria both do.
/// - **An older document can predate the rule.** The Ukrainian rules for
///   the start of a word are in the eighth edition, of 2021, and not in the
///   seventh, of 2015. A document carries the spelling of the day it was
///   issued.
/// - **The name is not cut or padded to the length of an MRZ line.** Parts
///   4 to 7 of the standard set the lengths and the way to shorten a name.
///   This crate does not implement them.
/// - **Titles and suffixes are yours to leave out.** The standard keeps
///   `Dr.`, `Jr.`, and the like out of the MRZ, unless the State counts
///   them as part of the name. This type cannot tell, and converts what
///   it is given. Numbers are not allowed either: a strict converter
///   rejects a digit.
/// - **Arabic has no table here.** Table C of the standard and its
///   Appendix B are not implemented. A strict converter rejects Arabic
///   letters, and a lenient one gives them this crate's ordinary spelling,
///   which is not the one of table C.
///
/// # How a name is written
///
/// | In the name | In the output |
/// | --- | --- |
/// | `A` to `Z`, in either case | the capital |
/// | A letter of table A or B, in either case, composed or as a letter and a combining mark | its spelling in capitals |
/// | A space, a dash, or a comma between two parts, or several together | one `<` |
/// | An apostrophe, and the other punctuation listed below | nothing |
/// | Anything else: a digit, a symbol such as `<` or `+`, a letter that the tables do not have | an error that names the character, unless the converter is [lenient](Strictness::Lenient) |
///
/// The separators are every space and every dash of Unicode (the general
/// categories Z and Pd, which hold the no-break space, the en and em
/// dashes, and the Hebrew maqaf), the tab and the controls that break a
/// line, the minus sign, the commas `,` `،` `、` `，` with their small and
/// halfwidth forms, and the dot `・` that Japanese puts between the parts of
/// a foreign name, with its halfwidth form.
///
/// The apostrophes are `'`, `` ` ``, `´`, `ʻ`, `ʼ`, `‘`, and `’`. The
/// other punctuation that is left out is that of ASCII without the symbols
/// (`! " # % & ( ) * . / : ; ? @ [ \ ] _ { }`), and `¡ « · » ¿ ‚ “ ” „ … ‹ ›`.
/// The standard says to leave out all other punctuation. A strict
/// converter rejects a punctuation mark that is not on this list, which
/// is safe: it never writes a name that the standard would not.
///
/// What is left out does not end a part of a name. `O'Connor` is
/// `OCONNOR`, and `A.B.` is `AB`.
///
/// To split a name that is written in one field with a comma, such as
/// `ERIKSSON, ANNA MARIA`, split it at the comma and pass the two halves
/// to [`name`](Self::name). A comma inside an identifier is a separator
/// like any other.
///
/// The output never holds `?`. A strict converter, which is the default,
/// leaves nothing out but the punctuation above and the Cyrillic soft sign.
///
/// # Letters that the tables do not have
///
/// The tables hold the letters of the European languages written in Latin
/// and Cyrillic. Vietnamese `ễ`, Kazakh `ұ`, and all of Greek, Arabic, and
/// Chinese are outside them. [`with_strictness`](Self::with_strictness)
/// decides what happens to such a letter:
///
/// - **[`Strictness::Strict`]**, the default, returns an error that names
///   it.
/// - **[`Strictness::Lenient`]** writes the spelling that
///   [`Transliterator`] gives it, in capitals, and leaves out whatever is
///   not a letter. `Nguyễn` is `NGUYEN`, and with the Greek locale
///   `Ευάγγελος` is `EVANGELOS`. A letter that the crate has no spelling
///   for is still an error, so that no letter is lost in silence.
///
/// # Languages
///
/// Table B gives five languages spellings of their own.
/// [`new`](Self::new) selects them:
///
/// | Language | Code | Its spellings |
/// | --- | --- | --- |
/// | Belarusian | `be` | `Ё` `IO`, `Г` `H` |
/// | Bulgarian | `bg` | `Щ` `SHT`, `Ь` `Y`. Bulgaria's own rule differs in five more letters: see [`Practice`]. |
/// | Macedonian | `mk` | `Ѓ` `GJ`, `Ќ` `KJ`, `Џ` `DJ`, `Х` `H`, `Ц` `C` |
/// | Serbian | `sr` | `Г` `H`, `Ж` `Z`, `Х` `H`, `Ц` `C`, `Ч` `C`, `Ш` `S` |
/// | Ukrainian | `uk` | `Г` `H`, `И` `Y`, and `Є Ї Й Ю Я` as `YE YI Y YU YA` when the letter is the first of a part of a name |
///
/// The table says "first character" and no more. This type reads it as
/// the first letter of each part of a name: at the start of an identifier
/// and after a separator. An apostrophe and other punctuation that is left
/// out do not start a part, so `Мар'яна` is `MARIANA` whichever apostrophe
/// was typed, and `Марія-Юлія` is `MARIIA<YULIIA`.
///
/// # Where this type departs from the printed tables
///
/// Table B of the eighth edition has rows at the wrong code point and lacks
/// others. Earlier editions show where a row belongs, and the rules of the
/// States fill the rows that are missing. Where the table prints a
/// spelling, this type writes it, also where a State writes another: that
/// is what [`Practice::National`] is for. These are all the departures:
///
/// | Letter | The standard prints | This type writes | Reason |
/// | --- | --- | --- | --- |
/// | `Ь`, the soft sign | no row | nothing, and `Y` for Bulgarian | Ukraine's rule says that it is not written. Russia's table has no row for it either. Bulgaria's regulation writes `Y`. |
/// | `Ѓ` U+0403 | no row | `G`, and `GJ` for Macedonian | The row is printed at `Ғ`, U+0492, a letter that Macedonian does not have. The sixth edition has it where `Ѓ` stands in the alphabet. |
/// | `Ћ` U+040B | no row | `C` | The row is printed at `Һ`, U+04BA. The sixth edition has it where `Ћ` stands in the alphabet. |
/// | `Һ` U+04BA | `C` | an error | The row belongs to `Ћ`. Kazakhstan, which uses `Һ`, publishes no table for its passports, so the letter is unmapped. A lenient converter writes `H`. |
/// | `Ș` U+0218, `Ț` U+021A | no row | `S`, `T` | The Romanian letters of the rows `Ş` and `Ţ`, in their newer encoding. |
///
/// Four spellings are kept as printed and are worth knowing. `Ђ`, U+0402,
/// is `D`, though its row shows the glyph of `Ћ`. `Ғ`, U+0492, is `G`, and
/// `GJ` for Macedonian. Serbian `Г` is `H`, which no Serbian document
/// writes. Ukrainian `зг` is `ZH`, letter by letter, where Ukraine writes
/// `ZGH`. [`Practice::National`] writes `G` and `ZGH` for the last two.
///
/// # What the States' own rules say
///
/// Each rule was read in its legal text.
///
/// | State | Its rule | Against the tables |
/// | --- | --- | --- |
/// | Ukraine | Resolution 55 of 2010 of the Cabinet of Ministers | The same, but for `зг`, which Ukraine writes `ZGH`. [`Practice::National`] writes it. |
/// | Russia | Order 02 of 2025 of the Ministry of Foreign Affairs, annex to Appendix 3 | The same. It has no row for `Ь`. |
/// | North Macedonia | The law on travel documents, article 28, names Doc 9303. The orthography of 2017, section 353, gives the letters for passports. | The same: `Ѓ` `GJ`, `Ќ` `KJ`, `Џ` `DJ`, `Ж` `ZH`, `Ч` `CH`, `Ш` `SH`. |
/// | Serbia | The Law on Travel Documents, article 26: the name is entered in Serbian Latin script. No letter table. | The MRZ follows table A from the Latin name. That gives the Serbian spellings of table B, but for `Г`, which is `G`. [`Practice::National`] writes it. |
/// | Belarus | Resolution 251 of 2024 of the Ministry of Internal Affairs, point 9.3 | The same, unless the applicant asks for the instruction of 2008 (resolution 288), which writes `Г` `G`, `Й` `J`, `Ў` `W`, and `Е Ё Ю Я` by their place in the word. That instruction is not implemented. |
/// | Bulgaria | Annex 1 to the Regulation on the issuing of Bulgarian identity documents (decree 13 of 2010) | Different for `Й Х Ъ Ю Я`. [`Practice::National`] writes it. |
/// | Kazakhstan | Order 532 of 2023 of the Minister of Internal Affairs: a passport is also filled in in English. No letter table. | Unknown. The Kazakh letters are outside table B. |
///
/// For Serbia, that `Đ` is `D` and not `DJ` rests on table A and on what
/// the Ministry of the Interior told the press in 2009. No official
/// specimen that shows the letter was found.
///
/// The editions of Doc 9303 that were compared are the sixth (2006), the
/// seventh (2015), and the eighth (2021).
#[derive(Clone, Copy, Debug)]
pub struct Icao9303 {
    language: Language,
    alternative: Alternative,
    practice: Practice,
    strictness: Strictness,
    /// The converter of the locale, for the letters that the tables do not
    /// have. Only a lenient conversion uses it. `None` in a build without
    /// the Cargo feature of the locale's rules.
    ordinary: Option<Transliterator>,
}

impl Default for Icao9303 {
    /// The tables without the exceptions of a language, strict, with the
    /// first alternative and the spellings that the standard prints.
    fn default() -> Self {
        Self {
            language: Language::Other,
            alternative: Alternative::First,
            practice: Practice::Standard,
            strictness: Strictness::Strict,
            ordinary: Some(Transliterator::default()),
        }
    }
}

impl Icao9303 {
    /// The most combinations of spellings that
    /// [`name_variants`](Self::name_variants) builds. A name with more is
    /// an error.
    pub const MAX_VARIANTS: usize = 1024;

    /// Creates a converter with the spellings that table B gives the
    /// language of `locale`.
    ///
    /// The name is one that [`Transliterator::new`] accepts: a bare
    /// language code (`uk`), a glibc locale name (`uk_UA`, `sr_RS@latin`),
    /// or the same with hyphens (`uk-UA`). The languages with spellings of
    /// their own are Belarusian (`be`), Bulgarian (`bg`), Macedonian
    /// (`mk`), Serbian (`sr`), and Ukrainian (`uk`). Any other locale gives
    /// the tables without exceptions, as [`Icao9303::default`] does.
    ///
    /// The tables of this type are in every build. No Cargo feature turns
    /// them on or off, and a locale is accepted without the feature of its
    /// rules, where [`Transliterator::new`] returns
    /// [`TransliterationError::LocaleFeatureDisabled`]. Only a
    /// [lenient](Strictness::Lenient) converter uses those rules. Without
    /// them it reports every letter outside the tables as an error.
    ///
    /// # Errors
    ///
    /// [`TransliterationError::UnknownLocale`] when the name is not a
    /// locale this crate knows.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::{Icao9303, TransliterationError};
    ///
    /// // `Г` is `G` in the table, and `H` for Ukrainian and Belarusian.
    /// assert_eq!(Icao9303::new("ru_RU")?.identifier("Гончаренко")?, "GONCHARENKO");
    /// assert_eq!(Icao9303::new("uk_UA")?.identifier("Гончаренко")?, "HONCHARENKO");
    /// assert_eq!(Icao9303::new("be")?.identifier("Ганна")?, "HANNA");
    /// assert_eq!(Icao9303::new("sr-RS")?.identifier("Милошевић")?, "MILOSEVIC");
    /// assert_eq!(Icao9303::new("mk")?.identifier("Ѓорѓиев")?, "GJORGJIEV");
    /// assert_eq!(Icao9303::new("bg")?.identifier("Щерев")?, "SHTEREV");
    ///
    /// assert_eq!(
    ///     Icao9303::new("ua").unwrap_err(),
    ///     TransliterationError::UnknownLocale
    /// );
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// [`Transliterator::new`]: crate::Transliterator::new
    pub fn new(locale: &str) -> Result<Self, TransliterationError> {
        let mut buffer = [0; 64];
        let name =
            normalized_locale(locale, &mut buffer).ok_or(TransliterationError::UnknownLocale)?;
        let ordinary = match glibc::profile(name) {
            Ok(profile) => Some(Transliterator {
                profile,
                unmapped: Unmapped::Drop,
                names: true,
            }),
            // The tables of the standard are in every build, so the locale
            // is accepted. Its own rules are not in this one. A Cargo
            // feature never changes a spelling, so a lenient conversion
            // does not fall back to the neutral rules: a letter outside
            // the tables stays an error.
            Err(TransliterationError::LocaleFeatureDisabled(_)) => None,
            Err(error) => return Err(error),
        };
        let language = match name.split(['_', '@']).next() {
            Some("be") => Language::Belarusian,
            Some("bg") => Language::Bulgarian,
            Some("mk") => Language::Macedonian,
            Some("sr") => Language::Serbian,
            Some("uk") => Language::Ukrainian,
            _ => Language::Other,
        };
        Ok(Self {
            language,
            alternative: Alternative::First,
            practice: Practice::Standard,
            strictness: Strictness::Strict,
            ordinary,
        })
    }

    /// Sets which spelling to write for `Ä`, `Å`, `Ñ`, `Ö`, and `Ü`.
    ///
    /// The default is [`Alternative::First`]. The setting has no effect on
    /// [`name_variants`](Self::name_variants), which returns every
    /// spelling.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::icao9303::{Alternative, Icao9303};
    ///
    /// // The example of Appendix B to Part 3 of the standard.
    /// let escaped = Icao9303::default().with_alternative(Alternative::Escaped);
    /// assert_eq!(escaped.name("CAÑON", "Térèsa")?, "CANXXON<<TERESA");
    /// # Ok::<(), text_transliterate::Icao9303Error>(())
    /// ```
    #[must_use]
    pub const fn with_alternative(mut self, alternative: Alternative) -> Self {
        self.alternative = alternative;
        self
    }

    /// Sets whose spelling to write where the rule of an issuing State
    /// differs from the tables.
    ///
    /// The default is [`Practice::Standard`], the tables. With
    /// [`Practice::National`] the converter writes the rule of the State
    /// whose language [`new`](Self::new) was given, where this crate has
    /// one. [`Practice`] lists them.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::icao9303::{Icao9303, Practice};
    ///
    /// let bulgarian = Icao9303::new("bg_BG")?.with_practice(Practice::National);
    /// assert_eq!(bulgarian.name("Илиев", "Илия")?, "ILIEV<<ILIA");
    /// assert_eq!(bulgarian.name("Янев", "Йордан")?, "YANEV<<YORDAN");
    ///
    /// // A language without a rule of its own here is written by the tables.
    /// let russian = Icao9303::new("ru")?.with_practice(Practice::National);
    /// assert_eq!(russian.identifier("Юрий")?, "IURII");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn with_practice(mut self, practice: Practice) -> Self {
        self.practice = practice;
        self
    }

    /// Sets what to do with a character that the tables do not have.
    ///
    /// The default is [`Strictness::Strict`], which makes it an error. With
    /// [`Strictness::Lenient`] a letter outside the tables gets the
    /// spelling of [`Transliterator`] for the locale that
    /// [`new`](Self::new) was given, and anything that is not a letter is
    /// left out. Only a letter that this build has no spelling for is an
    /// error then. [`Strictness`] says when that happens.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::icao9303::{Icao9303, Strictness};
    ///
    /// let lenient = Icao9303::default().with_strictness(Strictness::Lenient);
    /// assert_eq!(lenient.name("Hồ", "Chí Minh")?, "HO<<CHI<MINH");
    /// # #[cfg(feature = "script-cyrillic")]
    /// // `ұ` and `ә` are Kazakh letters, which table B does not have.
    /// assert_eq!(lenient.name("Назарбаев", "Нұрсұлтан Әбішұлы")?, "NAZARBAEV<<NURSULTAN<ABISHULY");
    ///
    /// # #[cfg(feature = "el")] {
    /// // The Greek locale spells by ELOT 743, the standard of Greek passports.
    /// let greek = Icao9303::new("el")?.with_strictness(Strictness::Lenient);
    /// assert_eq!(greek.name("Παπαδόπουλος", "Ευάγγελος")?, "PAPADOPOULOS<<EVANGELOS");
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn with_strictness(mut self, strictness: Strictness) -> Self {
        self.strictness = strictness;
        self
    }

    /// Converts one identifier: the family name, or the given names.
    ///
    /// The parts of the identifier are joined with one `<`. See the
    /// [type](Self) for the rules.
    ///
    /// # Errors
    ///
    /// Returns the first character that neither table has, with its place
    /// in `text`. A [lenient](Strictness::Lenient) converter returns the
    /// first letter that it has no spelling for.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Icao9303;
    ///
    /// let mrz = Icao9303::default();
    /// assert_eq!(mrz.identifier("Marie-Élise")?, "MARIE<ELISE");
    /// assert_eq!(mrz.identifier("Anna, Maria")?, "ANNA<MARIA");
    /// assert_eq!(mrz.identifier("O'Connor St. John")?, "OCONNOR<ST<JOHN");
    /// // A decomposed letter reads as the composed one does.
    /// assert_eq!(mrz.identifier("Mu\u{308}ller")?, "MUELLER");
    ///
    /// let error = mrz.identifier("Anna 2").unwrap_err();
    /// assert_eq!((error.character, error.byte_offset), ('2', 5));
    /// # Ok::<(), text_transliterate::UnmappedCharacter>(())
    /// ```
    pub fn identifier(&self, text: &str) -> Result<String, UnmappedCharacter> {
        let mut output = String::with_capacity(text.len());
        for piece in Pieces::new(text, self) {
            self.push(piece?, &mut output);
        }
        Ok(output)
    }

    /// Converts a whole name: the primary identifier, `<<`, and the
    /// secondary identifier.
    ///
    /// The primary identifier is the family name on most documents, and the
    /// secondary one holds the given names. When either is empty, or holds
    /// nothing that is written, the other stands alone without `<<`. The
    /// standard has a name with one part as its primary identifier.
    ///
    /// The result is not cut or padded to the length of an MRZ line.
    ///
    /// # Errors
    ///
    /// [`Icao9303Error::Primary`] or [`Icao9303Error::Secondary`] with the
    /// first character that neither table has, and its place in that
    /// identifier.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::{Icao9303, Icao9303Error};
    ///
    /// let mrz = Icao9303::default();
    /// assert_eq!(mrz.name("Eriksson", "Anna Maria")?, "ERIKSSON<<ANNA<MARIA");
    /// assert_eq!(mrz.name("Sukarno", "")?, "SUKARNO");
    ///
    /// // A name written with a comma between the two identifiers.
    /// let (primary, secondary) = "ERIKSSON, ANNA MARIA".split_once(',').unwrap();
    /// assert_eq!(mrz.name(primary, secondary)?, "ERIKSSON<<ANNA<MARIA");
    ///
    /// let Err(Icao9303Error::Secondary(unmapped)) = mrz.name("Ito", "博文") else {
    ///     unreachable!()
    /// };
    /// assert_eq!((unmapped.character, unmapped.byte_offset), ('博', 0));
    /// # Ok::<(), Icao9303Error>(())
    /// ```
    pub fn name(&self, primary: &str, secondary: &str) -> Result<String, Icao9303Error> {
        let mut output = String::with_capacity(
            primary
                .len()
                .saturating_add(secondary.len())
                .saturating_add(IDENTIFIER_BREAK.len())
                .min(MAX_CAPACITY),
        );
        for piece in self.pieces(primary, secondary) {
            self.push(piece?, &mut output);
        }
        Ok(output)
    }

    /// Converts a whole name, as [`name`](Self::name) does, and writes it
    /// to `output`.
    ///
    /// The sink can be anything that implements [`core::fmt::Write`], such
    /// as a fixed-size buffer on a target without a heap. The conversion
    /// does not allocate. The name is checked before the first write, so
    /// nothing is written for a name that has an unmapped character.
    ///
    /// # Errors
    ///
    /// - [`Icao9303Error::Primary`] or [`Icao9303Error::Secondary`] for a
    ///   character that neither table has.
    /// - [`Icao9303Error::Output`] when the sink refuses a write. What it
    ///   accepted before that stays written.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::Icao9303;
    ///
    /// let mut line = String::from("P<UTO");
    /// Icao9303::default().write_name("Eriksson", "Anna Maria", &mut line)?;
    /// assert_eq!(line, "P<UTOERIKSSON<<ANNA<MARIA");
    /// # Ok::<(), text_transliterate::Icao9303Error>(())
    /// ```
    pub fn write_name(
        &self,
        primary: &str,
        secondary: &str,
        output: &mut (impl fmt::Write + ?Sized),
    ) -> Result<(), Icao9303Error> {
        for piece in self.pieces(primary, secondary) {
            piece?;
        }
        for piece in self.pieces(primary, secondary).checked() {
            let written = match piece? {
                Piece::Text(text) => output.write_str(text),
                Piece::Choice(choice) => output.write_str(chosen(choice, self.alternative)),
                Piece::Letters(letters) => write_letters(letters, output),
                Piece::Converted(run) => match self.ordinary {
                    Some(converter) => converter.append(run, &mut Capitals(&mut *output), &[]),
                    None => Ok(()),
                },
            };
            written.map_err(|_| Icao9303Error::Output)?;
        }
        Ok(())
    }

    /// Returns every spelling of a name that the standard allows.
    ///
    /// Table A gives two spellings to `Ä`, `Å`, `Ñ`, and `Ö`, and three to
    /// `Ü`. The standard leaves the choice to the issuing State. A name
    /// with such letters therefore has several spellings, and an MRZ can
    /// hold any of them. The result has each one once, in ascending order.
    /// The first of them is not more likely than the others.
    ///
    /// The number of combinations is the product of the number of
    /// spellings of each such letter: 2 for a name with one `Ö`, and 18 for
    /// one with two `Ü` and an `Ä`. Two combinations can give one spelling,
    /// which is then returned once: `ÅÅ` is `AAA` both as `AA` `A` and as
    /// `A` `AA`. A name without such letters has one spelling, that of
    /// [`name`](Self::name).
    ///
    /// The call can hold as many strings as there are combinations, each
    /// as long as the name. That is at most
    /// [`MAX_VARIANTS`](Self::MAX_VARIANTS) times the length of the name.
    ///
    /// The language of the converter applies, and its
    /// [`Alternative`] does not.
    ///
    /// # Errors
    ///
    /// - [`Icao9303Error::Primary`] or [`Icao9303Error::Secondary`] for a
    ///   character that neither table has, anywhere in the name.
    /// - [`Icao9303Error::TooManyVariants`] when the number of combinations
    ///   is more than [`MAX_VARIANTS`](Self::MAX_VARIANTS), which is 1024.
    ///   Ten letters with two spellings, or six `Ü`, are still within it.
    ///   The check comes before any spelling is built.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::{Icao9303, Icao9303Error};
    ///
    /// let mrz = Icao9303::default();
    /// assert_eq!(
    ///     mrz.name_variants("Müller", "Jörg")?,
    ///     [
    ///         "MUELLER<<JOERG",
    ///         "MUELLER<<JORG",
    ///         "MULLER<<JOERG",
    ///         "MULLER<<JORG",
    ///         "MUXXLLER<<JOERG",
    ///         "MUXXLLER<<JORG",
    ///     ]
    /// );
    ///
    /// // Does the name in an MRZ belong to this person?
    /// let read = "CANXXON<<TERESA";
    /// assert!(mrz.name_variants("Cañon", "Térèsa")?.iter().any(|name| name == read));
    ///
    /// // Eleven letters with two spellings each make 2048 names.
    /// assert_eq!(
    ///     mrz.name_variants("ööööööööööö", ""),
    ///     Err(Icao9303Error::TooManyVariants)
    /// );
    /// # Ok::<(), Icao9303Error>(())
    /// ```
    pub fn name_variants(
        &self,
        primary: &str,
        secondary: &str,
    ) -> Result<Vec<String>, Icao9303Error> {
        // The first pass finds an unmapped character and counts the
        // combinations, so that nothing is built for a name that fails. An
        // unmapped character anywhere in the name comes before the bound,
        // as it does for `name`.
        let mut count: Option<usize> = Some(1);
        let mut length: usize = 0;
        for piece in self.pieces(primary, secondary) {
            let piece = piece?;
            if let Piece::Choice(choice) = piece {
                count = count
                    .and_then(|count| count.checked_mul(choice.all.len()))
                    .filter(|count| *count <= Self::MAX_VARIANTS);
            }
            length = length.saturating_add(match piece {
                Piece::Text(text) => text.len(),
                // The escaped spelling is the longest of each letter.
                Piece::Choice(choice) => choice.escaped.len(),
                Piece::Letters(run) | Piece::Converted(run) => run.len(),
            });
        }
        let count = count.ok_or(Icao9303Error::TooManyVariants)?;
        let length = length.min(MAX_CAPACITY);
        let mut variants = vec![String::with_capacity(length)];
        for piece in self.pieces(primary, secondary).checked() {
            match piece? {
                Piece::Text(text) => {
                    for variant in &mut variants {
                        variant.push_str(text);
                    }
                }
                Piece::Letters(letters) => {
                    for variant in &mut variants {
                        push_letters(variant, letters);
                    }
                }
                Piece::Converted(run) => {
                    let mut spelling = String::new();
                    self.push(Piece::Converted(run), &mut spelling);
                    for variant in &mut variants {
                        variant.push_str(&spelling);
                    }
                }
                Piece::Choice(choice) => {
                    let mut longer = Vec::with_capacity(count);
                    for variant in &variants {
                        for spelling in choice.all {
                            let mut next = String::with_capacity(length);
                            next.push_str(variant);
                            next.push_str(spelling);
                            longer.push(next);
                        }
                    }
                    variants = longer;
                }
            }
        }
        // Two choices can give one spelling: `ÅÅ` is `AAA` both as `AA` and
        // `A` and as `A` and `AA`.
        variants.sort_unstable();
        variants.dedup();
        Ok(variants)
    }

    /// Appends a piece to a `String`.
    fn push(&self, piece: Piece<'_>, output: &mut String) {
        match piece {
            Piece::Text(text) => output.push_str(text),
            Piece::Choice(choice) => output.push_str(chosen(choice, self.alternative)),
            Piece::Letters(letters) => push_letters(output, letters),
            Piece::Converted(run) => {
                if let Some(converter) = self.ordinary {
                    push_converted(&converter, run, output);
                }
            }
        }
    }

    /// The pieces of a whole name in the language of this converter.
    fn pieces<'text>(&self, primary: &'text str, secondary: &'text str) -> NamePieces<'text> {
        NamePieces {
            primary: Pieces::new(primary, self),
            secondary: Pieces::new(secondary, self),
            joined: false,
            held: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [`row`] searches by halving, which needs the rows in order.
    #[test]
    fn the_tables_are_sorted_by_code_point_and_hold_capitals() {
        for table in [LATIN, CYRILLIC] {
            assert!(table.windows(2).all(|pair| pair[0].0 < pair[1].0));
            for &(letter, spelling) in table {
                assert_eq!(capital(letter), letter, "{letter}");
                assert!(spelling.bytes().all(|byte| byte.is_ascii_uppercase()));
            }
        }
    }

    /// A letter with several spellings has its first one in [`LATIN`], and
    /// each of the three ways to choose picks one that the table lists.
    #[test]
    fn every_choice_is_a_row_of_table_a() {
        for letter in ['Ä', 'Å', 'Ñ', 'Ö', 'Ü'] {
            let choice = alternatives(letter).unwrap();
            assert_eq!(row(LATIN, letter), Some(choice.first), "{letter}");
            assert_eq!(choice.all.first(), Some(&choice.first), "{letter}");
            assert!(choice.all.contains(&choice.plain), "{letter}");
            assert!(choice.all.contains(&choice.escaped), "{letter}");
        }
    }

    /// A composed letter is one of the tables, and its base letter is a
    /// capital, as [`Pieces::next`] passes it.
    #[test]
    fn composition_gives_letters_of_the_tables() {
        for mark in '\u{300}'..='\u{36f}' {
            for base in ('A'..='Z').chain('\u{400}'..='\u{4ff}') {
                if let Some(composed) = compose(base, mark) {
                    assert!(
                        row(LATIN, composed).or(row(CYRILLIC, composed)).is_some(),
                        "{base} {mark:?}"
                    );
                    assert_eq!(capital(base), base);
                }
            }
        }
    }
}
