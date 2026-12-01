//! Scripts that are read in code.
//!
//! A table gives each character one spelling. In some scripts a character is
//! spelled by what stands beside it: `き` is `ki`, and `ky` before a small
//! `ょ`. Each module below reads the characters of one such script together.
//!
//! [`read`] is called with the text at a character for which [`reads`] is
//! true. It answers with a [`Reading`]: the Latin letters for one or more
//! characters and the text after them, or the word that the tables decide.
//!
//! The modules are not generic and write into a [`Spelling`], a small buffer
//! on the stack. Each exists once in a build, whichever loop and sink call
//! it.
//!
//! The generator gives the same characters a scripted entry in the packed
//! table (`READ_IN_CODE` in `tools/generate.py`), so that the fast loop
//! comes here for them. A test compares the two sets.
//!
//! # Adding a script
//!
//! 1. Write the module, with a `read(before, text)` that returns
//!    `Option<Spelled>`. `None` leaves the character to the tables.
//! 2. Name its characters in [`script`] and in `READ_IN_CODE`.
//! 3. The spelling of a character on its own must be the one its table
//!    holds. Where that differs from AnyAscii, list it in `RESPELLED` in
//!    the generator, with the reason.
//!
//! # Speed
//!
//! A call to a module costs twenty to forty times a table lookup. Two lists
//! of the generator keep most Japanese and Arabic text away from the
//! modules. `PLAIN` names the characters that a module spells as the table
//! does unless a character of `JOINERS` follows, and the fast loop writes
//! those from the table. Add a character to `PLAIN` only if its module has
//! no rule for it that looks at another letter. A test tries each one in
//! many surroundings, but it cannot try every word: the Arabic `ل` passed
//! it, and is read with the letters after it in `الله`.

// A build with some of the scripts leaves parts of this unused.
#![cfg_attr(not(feature = "all-scripts"), allow(dead_code, unused_variables))]

use super::context::Shape;
use super::Standard;

#[cfg(feature = "script-arabic")]
#[path = "arabic.rs"]
mod arabic;
#[cfg(feature = "script-armenian")]
#[path = "armenian.rs"]
mod armenian;
#[cfg(feature = "bg")]
#[path = "bulgarian.rs"]
mod bulgarian;
#[cfg(any(feature = "zh", feature = "yue"))]
#[path = "cantonese.rs"]
mod cantonese;
#[cfg(all(test, feature = "zh", feature = "all-scripts"))]
#[path = "cantonese_tests.rs"]
mod cantonese_tests;
#[cfg(feature = "script-han")]
#[path = "han.rs"]
mod han;
#[cfg(feature = "script-hangul")]
#[path = "hangul.rs"]
mod hangul;
#[cfg(feature = "ko")]
#[path = "hanja.rs"]
mod hanja;
#[cfg(feature = "script-hebrew")]
#[path = "hebrew.rs"]
mod hebrew;
#[cfg(feature = "script-indic")]
#[path = "indic.rs"]
mod indic;
#[cfg(feature = "script-kana")]
#[path = "kana.rs"]
mod kana;
#[cfg(all(test, feature = "ko", feature = "all-scripts"))]
#[path = "korean_tests.rs"]
mod korean_tests;
#[cfg(feature = "script-southeast-asian")]
#[path = "thai.rs"]
mod thai;

/// The Latin letters for the characters that a module read: up to 24 ASCII
/// letters on the stack.
///
/// The letters are kept in three machine words and not in an array of
/// bytes. A module adds letters one at a time, and the loop that takes the
/// spelling reads eight at a time. With an array, the processor has to wait
/// for the single bytes before it can read them as one word, which costs
/// about as much as a whole rule. A word is changed and read as a whole.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spelling {
    /// The letters, eight to a word, the first in the lowest byte. The
    /// bytes after the last letter are zero.
    words: [u64; 3],
    /// How many letters there are.
    length: usize,
}

impl Spelling {
    /// The longest spelling. A module reads a few characters at a time, and
    /// none of them comes near this. Letters beyond it are left out.
    pub(super) const CAPACITY: usize = 24;

    /// An empty spelling, which writes nothing for the characters read.
    pub(super) const fn new() -> Self {
        Self {
            words: [0; 3],
            length: 0,
        }
    }

    /// The spelling that holds `text`. A text that is written in the code
    /// is turned into its spelling when the crate is compiled.
    pub(super) const fn of(text: &str) -> Self {
        let mut spelling = Self::new();
        let mut rest = text.as_bytes();
        while let [byte, after @ ..] = rest {
            spelling = spelling.with(*byte);
            rest = after;
        }
        spelling
    }

    /// This spelling with one more letter. A byte that is not ASCII is left
    /// out, so that the output is ASCII whatever a module does, and so is a
    /// letter that does not fit.
    #[inline]
    const fn with(self, byte: u8) -> Self {
        if !byte.is_ascii() {
            return self;
        }
        // The place of the letter in its word, in bits.
        let shift = ((self.length & 7) as u32).wrapping_mul(8);
        let letter = (byte as u64).wrapping_shl(shift);
        let [first, second, third] = self.words;
        let words = match self.length >> 3 {
            0 => [first | letter, second, third],
            1 => [first, second | letter, third],
            2 => [first, second, third | letter],
            _ => return self,
        };
        Self {
            words,
            length: self.length.saturating_add(1),
        }
    }

    /// Appends `text`, which the modules keep ASCII.
    #[inline]
    pub(super) fn push(&mut self, text: &str) {
        for byte in text.bytes() {
            *self = self.with(byte);
        }
    }

    /// Appends one ASCII letter.
    #[inline]
    pub(super) fn push_byte(&mut self, byte: u8) {
        *self = self.with(byte);
    }

    /// Appends the letters of `other`.
    pub(super) fn append(&mut self, other: &Self) {
        let letters = other.letters();
        self.push(letters.as_str());
    }

    /// How many letters the spelling has.
    #[inline]
    pub(super) const fn len(&self) -> usize {
        self.length
    }

    /// Whether the spelling has no letters.
    #[inline]
    pub(super) const fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// The letters, eight to a word in the order of the text, with their
    /// number. The fast loop writes them a word at a time.
    #[inline]
    pub(super) fn words(&self) -> ([[u8; 8]; 3], usize) {
        (
            self.words.map(u64::to_le_bytes),
            self.length.min(Self::CAPACITY),
        )
    }

    /// The letters as text.
    pub(super) fn letters(&self) -> Letters {
        let (words, length) = self.words();
        let mut bytes = [0; Self::CAPACITY];
        for (slot, byte) in bytes.iter_mut().zip(words.iter().flatten()) {
            *slot = *byte;
        }
        Letters { bytes, length }
    }
}

/// The letters of a [`Spelling`] as text, for the places that write a
/// `str`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Letters {
    bytes: [u8; Spelling::CAPACITY],
    length: usize,
}

impl Letters {
    /// The letters.
    pub(super) fn as_str(&self) -> &str {
        self.bytes
            .get(..self.length)
            .and_then(|bytes| core::str::from_utf8(bytes).ok())
            .unwrap_or_default()
    }
}

/// The characters that a module read, as Latin letters.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spelled<'text> {
    pub(super) spelling: Spelling,
    /// The case to write the spelling in. Scripts without capitals use
    /// `Plain`.
    pub(super) shape: Shape,
    /// The text after the characters that were read. It is shorter than the
    /// text the module was given.
    pub(super) rest: &'text str,
}

/// What a module says about the character at the start of a text.
#[derive(Clone, Copy, Debug)]
pub(super) enum Reading<'text> {
    /// The tables decide, as for a character that no module reads.
    Table,
    /// The module read the character, and perhaps more after it.
    Spelled(Spelled<'text>),
    /// The character has no spelling in this profile, whatever the tables
    /// hold: a kanji in Japanese text, whose reading no rule can tell.
    Unmapped,
}

/// A script with a module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Script {
    #[cfg(feature = "script-arabic")]
    Arabic,
    #[cfg(feature = "script-armenian")]
    Armenian,
    #[cfg(feature = "script-han")]
    Han,
    #[cfg(feature = "script-hangul")]
    Hangul,
    #[cfg(feature = "script-hebrew")]
    Hebrew,
    #[cfg(feature = "script-indic")]
    Indic,
    #[cfg(feature = "script-kana")]
    Kana,
    #[cfg(feature = "script-southeast-asian")]
    Thai,
}

/// The number of the module that reads `scalar`, or zero. These are the
/// numbers of `MODULE_NUMBERS` in the generator, which a character's entry
/// in the packed table holds, and which [`read_numbered`] takes. The tests
/// compare this with the table.
#[cfg(test)]
pub(super) fn number(scalar: char) -> u8 {
    match script(scalar) {
        #[cfg(feature = "script-arabic")]
        Some(Script::Arabic) => 1,
        #[cfg(feature = "script-armenian")]
        Some(Script::Armenian) => 2,
        #[cfg(feature = "script-han")]
        Some(Script::Han) => 3,
        #[cfg(feature = "script-hangul")]
        Some(Script::Hangul) => 4,
        #[cfg(feature = "script-hebrew")]
        Some(Script::Hebrew) => 5,
        #[cfg(feature = "script-indic")]
        Some(Script::Indic) => 6,
        #[cfg(feature = "script-kana")]
        Some(Script::Kana) => 7,
        #[cfg(feature = "script-southeast-asian")]
        Some(Script::Thai) => 8,
        None => 0,
        #[allow(unreachable_patterns)]
        Some(_) => 0,
    }
}

/// The module that reads `scalar`, if any.
///
/// The conversion loops ask this for every character that is not ASCII, so
/// it first looks at the page of 256 characters that `scalar` is on. Most
/// pages hold nothing that is read in code.
#[inline]
fn script(scalar: char) -> Option<Script> {
    match u32::from(scalar) >> 8 {
        0x05 => match scalar {
            #[cfg(feature = "script-armenian")]
            'ո' | 'Ո' => Some(Script::Armenian),
            // The Hebrew letters, and the Yiddish double yod.
            #[cfg(feature = "script-hebrew")]
            'א'..='ת' | '\u{5f2}' => Some(Script::Hebrew),
            _ => None,
        },
        0x06 => match scalar {
            // The letters of the Arabic block, with the vowel marks and the
            // doubling mark. A letter is read with the marks after it, so
            // the module leaves a mark that it meets first to the tables.
            // The marks are here so that a letter in front of one is known
            // to need the module (`PLAIN` in the generator).
            #[cfg(feature = "script-arabic")]
            '\u{620}'..='\u{63f}'
            | '\u{641}'..='\u{655}'
            | '\u{66e}'..='\u{66f}'
            | '\u{670}'..='\u{6d3}'
            | '\u{6d5}'
            | '\u{6ee}'..='\u{6ef}'
            | '\u{6fa}'..='\u{6fc}'
            | '\u{6ff}' => Some(Script::Arabic),
            _ => None,
        },
        0x09..=0x0d => match scalar {
            // The letters and signs of the nine scripts of India that share
            // a layout, without their digits and punctuation.
            #[cfg(feature = "script-indic")]
            '\u{900}'..='\u{963}'
            | '\u{972}'..='\u{97f}'
            | '\u{980}'..='\u{9e3}'
            | '\u{9f0}'..='\u{9f1}'
            | '\u{a00}'..='\u{a63}'
            | '\u{a70}'..='\u{a75}'
            | '\u{a80}'..='\u{ae3}'
            | '\u{af9}'
            | '\u{b00}'..='\u{b63}'
            | '\u{b71}'
            | '\u{b80}'..='\u{be3}'
            | '\u{c00}'..='\u{c63}'
            | '\u{c80}'..='\u{ce3}'
            | '\u{d00}'..='\u{d63}'
            | '\u{d7a}'..='\u{d7f}' => Some(Script::Indic),
            _ => None,
        },
        0x0e => match scalar {
            // The consonants, the vowels, and the marks of Thai. `฿` and
            // the digits are left to the tables.
            #[cfg(feature = "script-southeast-asian")]
            '\u{e01}'..='\u{e3a}' | '\u{e40}'..='\u{e4e}' => Some(Script::Thai),
            _ => None,
        },
        0x11 => match scalar {
            // The letters of modern Korean that start a syllable, and the
            // finals, which can follow a precomposed syllable.
            #[cfg(feature = "script-hangul")]
            '\u{1100}'..='\u{1112}' | '\u{11a8}'..='\u{11c2}' => Some(Script::Hangul),
            _ => None,
        },
        0x30 | 0xff => match scalar {
            #[cfg(feature = "script-han")]
            '々' | '〻' => Some(Script::Han),
            #[cfg(feature = "script-kana")]
            'ぁ'..='ゖ'
            | '\u{3099}'..='ゞ'
            | 'ァ'..='ヺ'
            | 'ヽ'..='ヾ'
            | '\u{ff66}'..='\u{ff6f}'
            | '\u{ff71}'..='\u{ff9f}' => Some(Script::Kana),
            _ => None,
        },
        _ => None,
    }
}

/// Whether a module reads `scalar` in a profile that follows `standard`.
/// The conversion loops ask this before they call [`read`], and it is false
/// for nearly every character.
///
/// With `Standard::None`, this is the set that the generator marks in the
/// packed table.
#[inline]
pub(super) fn reads(standard: Standard, scalar: char) -> bool {
    script(scalar).is_some() || reads_han(standard, scalar) || reads_by_standard(standard, scalar)
}

/// Whether the module of `standard` itself reads `scalar`, which belongs
/// to a script that has no module for every profile.
fn reads_by_standard(standard: Standard, scalar: char) -> bool {
    match standard {
        #[cfg(feature = "script-armenian")]
        Standard::Armenian => armenian::reads_at_word_start(scalar),
        #[cfg(feature = "bg")]
        Standard::Bulgarian => bulgarian::reads(scalar),
        _ => false,
    }
}

/// Reads the character at the start of `text` with the module of
/// `standard`, like [`reads_by_standard`].
fn read_by_standard<'text>(
    standard: Standard,
    before: &str,
    text: &'text str,
) -> Option<Spelled<'text>> {
    match standard {
        #[cfg(feature = "script-armenian")]
        Standard::Armenian => armenian::read(true, before, text),
        #[cfg(feature = "bg")]
        Standard::Bulgarian => bulgarian::read(before, text),
        _ => None,
    }
}

/// Whether `scalar` is a Han character, or the mark that repeats one.
#[cfg(feature = "script-han")]
pub(super) fn is_han(scalar: char) -> bool {
    han::is_ideograph(scalar) || matches!(scalar, '々' | '〻')
}

/// A build without Han characters knows none.
#[cfg(not(feature = "script-han"))]
pub(super) fn is_han(_: char) -> bool {
    false
}

/// Whether the profile has its own reading of the Han character `scalar`.
#[cfg(feature = "script-han")]
fn reads_han(standard: Standard, scalar: char) -> bool {
    matches!(
        standard,
        Standard::Cantonese | Standard::Japanese | Standard::Korean
    ) && han::is_ideograph(scalar)
}

/// A build without Han characters reads none.
#[cfg(not(feature = "script-han"))]
fn reads_han(_: Standard, _: char) -> bool {
    false
}

/// Reads the character at the start of `text` with the module of its script.
/// `before` is the input up to `text`, and `standard` is the profile's.
pub(super) fn read<'text>(standard: Standard, before: &str, text: &'text str) -> Reading<'text> {
    let Some(first) = text.chars().next() else {
        return Reading::Table;
    };
    if let Some(spelled) = read_by_standard(standard, before, text) {
        return Reading::Spelled(spelled);
    }
    match script(first) {
        Some(script) => read_with(script, standard, before, text),
        None if reads_han(standard, first) => read_han(standard, before, text),
        None => Reading::Table,
    }
}

/// [`read`] for the neutral profile, where the caller knows the module of
/// the first character of `text` by its number. The fast loop comes here
/// for a character with a read entry, which holds that number. `None`
/// leaves the character to the tables.
///
/// The numbers are those of `MODULE_NUMBERS` in the generator. Each module
/// is called directly, so that its answer is handed on without a copy.
#[inline]
pub(super) fn read_numbered<'text>(
    number: u8,
    before: &str,
    text: &'text str,
) -> Option<Spelled<'text>> {
    match number {
        #[cfg(feature = "script-arabic")]
        1 => arabic::read(before, text, false),
        #[cfg(feature = "script-armenian")]
        2 => armenian::read(false, before, text),
        #[cfg(feature = "script-han")]
        3 => han::read(before, text),
        #[cfg(feature = "script-hangul")]
        4 => hangul::read(before, text),
        #[cfg(feature = "script-hebrew")]
        5 => hebrew::read(before, text),
        #[cfg(feature = "script-indic")]
        6 => indic::read(before, text, indic::Usage::Common),
        #[cfg(feature = "script-kana")]
        7 => kana::read(before, text),
        #[cfg(feature = "script-southeast-asian")]
        8 => thai::read(before, text),
        _ => None,
    }
}

/// Reads the character at the start of `text` with the module of `script`.
///
/// A build that has none of the scripts has no `Script`, and nothing here
/// can be reached then.
#[inline]
#[allow(unused_variables, unreachable_code)]
fn read_with<'text>(
    script: Script,
    standard: Standard,
    before: &str,
    text: &'text str,
) -> Reading<'text> {
    let spelled: Option<Spelled<'text>> = match script {
        #[cfg(feature = "script-arabic")]
        Script::Arabic => arabic::read(before, text, standard == Standard::Persian),
        #[cfg(feature = "script-hebrew")]
        Script::Hebrew => hebrew::read(before, text),
        #[cfg(feature = "script-armenian")]
        Script::Armenian => armenian::read(false, before, text),
        #[cfg(feature = "script-han")]
        Script::Han => match standard {
            // The mark repeats a kanji, which has no reading here.
            Standard::Japanese => return Reading::Unmapped,
            #[cfg(feature = "ko")]
            Standard::Korean => hanja::read(before, text),
            #[cfg(any(feature = "zh", feature = "yue"))]
            Standard::Cantonese => han::read_with(before, text, cantonese::spelling),
            _ => han::read(before, text),
        },
        #[cfg(feature = "script-hangul")]
        Script::Hangul => hangul::read(before, text),
        #[cfg(feature = "script-indic")]
        Script::Indic => {
            let usage = match standard {
                Standard::Marathi => indic::Usage::Marathi,
                Standard::Sanskrit => indic::Usage::Sanskrit,
                _ => indic::Usage::Common,
            };
            indic::read(before, text, usage)
        }
        #[cfg(feature = "script-kana")]
        Script::Kana => kana::read(before, text),
        #[cfg(feature = "script-southeast-asian")]
        Script::Thai => thai::read(before, text),
    };
    spelled.map_or(Reading::Table, Reading::Spelled)
}

/// Reads the Han character at the start of `text` in a profile that has
/// its own reading of Han characters. A character that the profile cannot
/// read is unmapped: the Mandarin reading of the tables would look like a
/// name, and be wrong.
#[cfg_attr(
    not(any(feature = "ko", feature = "zh", feature = "yue")),
    allow(unused_variables)
)]
fn read_han<'text>(standard: Standard, before: &str, text: &'text str) -> Reading<'text> {
    let spelled = match standard {
        #[cfg(feature = "ko")]
        Standard::Korean => hanja::read(before, text),
        #[cfg(any(feature = "zh", feature = "yue"))]
        Standard::Cantonese => cantonese::read(before, text),
        // Japanese: no rule can tell which reading of a kanji a word uses.
        _ => None,
    };
    spelled.map_or(Reading::Unmapped, Reading::Spelled)
}

/// Where a Han character stands in a Korean name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Place {
    /// The first character of a family name: `金` is `김`.
    FamilyStart,
    /// The first character of a given name, which is read as at the start
    /// of any word: `金` is `금`, and `龍` is `용`.
    GivenStart,
    /// Any later character: `龍` is `룡`.
    Inside,
}

/// The Hangul syllable that Korean reads the Han character `scalar` as, at
/// `place` in a name. `None` for a character without a Korean reading, and
/// in a build without Korean.
#[cfg(feature = "ko")]
pub(super) fn korean_syllable(scalar: char, place: Place) -> Option<char> {
    match place {
        Place::FamilyStart => hanja::family_name(scalar),
        Place::GivenStart => hanja::word_start(scalar),
        Place::Inside => hanja::reading(scalar),
    }
}

/// A build without Korean reads no Han character in Korean.
#[cfg(not(feature = "ko"))]
pub(super) fn korean_syllable(_: char, _: Place) -> Option<char> {
    None
}

/// What the name API asks about a Han character in Cantonese, as Hong Kong
/// spells names (the `cantonese` module).
#[cfg(any(feature = "zh", feature = "yue"))]
pub(super) mod hong_kong {
    use super::cantonese;

    /// The other spellings in use for the sound of `scalar`, most frequent
    /// first: `Cheong` for a character whose usual spelling is `Cheung`.
    pub(in crate::engine) fn alternatives(scalar: char) -> impl Iterator<Item = &'static str> {
        cantonese::alternatives(scalar)
    }

    /// The spelling of the family name at the start of `text` that is read
    /// in its own way, such as `Au` for `區`, and how many characters it has.
    pub(in crate::engine) fn family_name(text: &str) -> Option<(&'static str, usize)> {
        cantonese::family_name(text)
    }
}

/// A build without Cantonese has nothing to say.
#[cfg(not(any(feature = "zh", feature = "yue")))]
pub(super) mod hong_kong {
    /// No alternatives.
    pub(in crate::engine) fn alternatives(_: char) -> impl Iterator<Item = &'static str> {
        core::iter::empty()
    }

    /// No family names.
    pub(in crate::engine) fn family_name(_: &str) -> Option<(&'static str, usize)> {
        None
    }
}
