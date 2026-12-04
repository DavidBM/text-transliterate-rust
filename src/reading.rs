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
//! A call to a module costs twenty to forty times a table lookup. Three lists
//! of the generator keep most Japanese, Arabic, Greek, and unpointed Hebrew
//! text away from the modules. `PLAIN` names the characters that a module
//! spells as the table does unless a character of `JOINERS` follows in a
//! matching pair group, and the fast loop writes those from the table. Add a
//! character to `PLAIN` only if its module has no rule for it that looks at
//! another letter. A test tries each one in many surroundings, but it cannot
//! try every word: the Arabic `ل` passed it, and is read with the letters
//! after it in `الله`.
//!
//! `PLAIN_JOINERS` names the characters that are both. A Greek `υ` on its
//! own is `y` from the table, and after `ο` it is the second letter of the
//! pair `ου`. Byte 5 of a plain or joining entry holds four-bit start and end
//! group masks, so `α` followed by `π` or `γ` stays in the table without
//! calling the Greek module, and fixed Greek pairs (`ου`, `γγ`, `γξ`, `γχ`)
//! are written straight from `append_plain` when no combining mark follows.
//!
//! For scripts whose characters depend on their neighbours throughout a word,
//! the neutral fast loop uses streaming `write_run` entry points that write
//! straight into the output chunk buffer:
//!
//! - Hangul (`hangul::write_run`) reads consecutive precomposed words from
//!   generated junction tables (`src/generated_hangul.rs`) at one eight-byte
//!   store per syllable, falling back to `hangul::read` for names, conjoining
//!   jamo, and the `-로` road-name rule.
//! - Indic (`indic::write_run`) carries backward context and decoded
//!   lookahead across syllables in a word.
//! - Arabic (`arabic::write_run`) carries the preceding letter and marks
//!   across a word and has a direct path for unpointed `ا`.
//!
//! Short static spellings in Arabic, Hebrew, and Indic tables are stored as a
//! packed [`Word`] (eight bytes) and appended in one shift via
//! [`Spelling::push_word`].
//!
//! A locale that follows a [`Standard`] reads a script in its own way, and
//! its loop writes runs all the same. `hangul::write_run` stops before a
//! syllable beside a Han character for `ko`, `arabic::write_run` reads as
//! Persian for `fa`, and `indic::write_run` follows the usage of `mr` and
//! `sa`. A standard that leaves most letters to the tables, as the
//! Bulgarian and the Armenian do, is asked about the letters that
//! `reads_differently` in the `packed` module names, and about no other.
//! Add a letter there when a module starts to read it for a standard.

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

/// Up to seven ASCII letters packed little-endian into a single `u64`, with
/// the byte count in the highest byte.
///
/// Modules store short compile-time spellings as a [`Word`] instead of
/// `&'static str` or a full [`Spelling`], shrinking static tables and letting
/// callers append them with a single [`Spelling::with_word`] shift.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Word(u64);

impl Word {
    /// An empty word (zero letters).
    pub(super) const EMPTY: Self = Self(0);

    /// Whether `text` fits in a [`Word`]: ASCII and at most seven bytes.
    pub(super) const fn fits(text: &str) -> bool {
        text.is_ascii() && text.len() <= 7
    }

    /// Packs up to seven ASCII bytes into a word at compile time.
    pub(super) const fn of(text: &str) -> Self {
        let mut rest = text.as_bytes();
        let mut bits: u64 = 0;
        let mut shift: u32 = 0;
        let mut len: u64 = 0;
        while let [byte, after @ ..] = rest {
            if *byte < 0x80 && len < 7 {
                bits |= (*byte as u64).wrapping_shl(shift);
                shift = shift.wrapping_add(8);
                len = len.wrapping_add(1);
            }
            rest = after;
        }
        Self(bits | len.wrapping_shl(56))
    }

    /// Builds a [`Word`] from pre-packed low bytes and a byte count (`0..=7`).
    pub(super) const fn from_parts(bits: u64, count: usize) -> Self {
        let count = if count > 7 { 7 } else { count } as u64;
        Self((bits & 0x00ff_ffff_ffff_ffff) | count.wrapping_shl(56))
    }

    /// How many letters are packed in this word.
    pub(super) const fn len(self) -> usize {
        (self.0 >> 56) as usize
    }

    /// Whether this word holds no letters.
    pub(super) const fn is_empty(self) -> bool {
        self.len() == 0
    }

    /// The packed letters in the low bytes and their count, ready for
    /// [`Spelling::with_word`].
    pub(super) const fn parts(self) -> (u64, usize) {
        (self.0 & 0x00ff_ffff_ffff_ffff, self.len())
    }

    /// Turns this word directly into a [`Spelling`].
    pub(super) const fn spelling(self) -> Spelling {
        Spelling {
            words: [self.0 & 0x00ff_ffff_ffff_ffff, 0, 0],
            length: (self.0 >> 56) as u8,
        }
    }
}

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
    /// How many letters there are. Kept as a byte so `Spelled` fits the
    /// shape in the padding beside it.
    length: u8,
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
        let length = self.length as usize;
        // The place of the letter in its word, in bits.
        let shift = ((length & 7) as u32).wrapping_mul(8);
        let letter = (byte as u64).wrapping_shl(shift);
        let [first, second, third] = self.words;
        let words = match length >> 3 {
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

    /// This spelling with up to eight more letters at once. `word` holds
    /// them as a spelling does, the first in the lowest byte, and `count`
    /// says how many they are.
    ///
    /// A module that knows its letters as words adds them this way, without
    /// a step for each letter. A byte that is not ASCII loses its highest
    /// bit, so that the output is ASCII whatever a module does. Letters
    /// that do not fit are left out.
    #[inline]
    pub(super) const fn with_word(self, word: u64, count: usize) -> Self {
        let length = self.length as usize;
        let room = Self::CAPACITY.saturating_sub(length);
        let most = if room < 8 { room } else { 8 };
        let count = if count < most { count } else { most };
        // The bytes of the letters that are kept.
        let kept = match (count as u32).wrapping_mul(8) {
            bits @ 0..=63 => 1_u64.wrapping_shl(bits).wrapping_sub(1),
            _ => u64::MAX,
        };
        let word = word & kept & 0x7f7f_7f7f_7f7f_7f7f;
        // The place of the first letter in its word, in bits. The letters
        // that pass the end of that word start the next one.
        let shift = ((length & 7) as u32).wrapping_mul(8);
        let low = word.wrapping_shl(shift);
        let high = match shift {
            0 => 0,
            shift => word.wrapping_shr(64_u32.wrapping_sub(shift)),
        };
        let [first, second, third] = self.words;
        let words = match length >> 3 {
            0 => [first | low, second | high, third],
            1 => [first, second | low, third | high],
            2 => [first, second, third | low],
            _ => return self,
        };
        Self {
            words,
            length: self.length.saturating_add(count as u8),
        }
    }

    /// Appends a packed [`Word`] in one shift, without a loop over bytes.
    pub(super) fn push_word(&mut self, word: Word) {
        let (bits, count) = word.parts();
        *self = self.with_word(bits, count);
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
        self.length as usize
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
            usize::from(self.length).min(Self::CAPACITY),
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
    #[cfg(feature = "script-greek")]
    Greek,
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
        #[cfg(feature = "script-greek")]
        Some(Script::Greek) => 9,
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
        // The Greek letters that can be one of two that are read together.
        #[cfg(feature = "script-greek")]
        0x03 if super::greek::reads(scalar) => Some(Script::Greek),
        0x05 => match scalar {
            #[cfg(feature = "script-armenian")]
            'ո' | 'Ո' => Some(Script::Armenian),
            // The Hebrew letters, the Yiddish double yod, and the Hebrew
            // points and accents (so a plain letter in front of a point is
            // known to need the module, matching `JOINERS` in the generator).
            #[cfg(feature = "script-hebrew")]
            '\u{591}'..='\u{5af}'
            | '\u{5b0}'..='\u{5bd}'
            | '\u{5bf}'
            | '\u{5c1}'..='\u{5c2}'
            | '\u{5c7}'
            | 'א'..='ת'
            | '\u{5f2}' => Some(Script::Hebrew),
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
        // The syllables of Korean, each read with the ones beside it.
        #[cfg(feature = "script-hangul")]
        0xac..=0xd7 if matches!(scalar, '가'..='힣') => Some(Script::Hangul),
        0x30 | 0xff => match scalar {
            #[cfg(feature = "script-han")]
            '々' | '〻' => Some(Script::Han),
            #[cfg(feature = "script-kana")]
            'ぁ'..='ゖ'
            | '\u{3099}'..='ゞ'
            | 'ァ'..='ヺ'
            | 'ー'..='ヾ'
            | '\u{ff66}'..='\u{ff9f}' => Some(Script::Kana),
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
///
/// `names` says that the text is the name of a person, which changes how
/// Korean is read: every syllable on its own (the `hangul` module).
pub(super) fn read<'text>(
    standard: Standard,
    names: bool,
    before: &str,
    text: &'text str,
) -> Reading<'text> {
    let Some(first) = text.chars().next() else {
        return Reading::Table;
    };
    if let Some(spelled) = read_by_standard(standard, before, text) {
        return Reading::Spelled(spelled);
    }
    match script(first) {
        Some(script) => read_with(script, standard, names, before, text),
        None if reads_han(standard, first) => read_han(standard, names, before, text),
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
    names: bool,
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
        4 => {
            if names {
                hangul::read(before, text, true)
            } else {
                hangul::read_run(before, text)
            }
        }
        #[cfg(feature = "script-hebrew")]
        5 => hebrew::read(before, text),
        #[cfg(feature = "script-indic")]
        6 => indic::read(before, text, indic::Usage::Common),
        #[cfg(feature = "script-kana")]
        7 => kana::read(before, text),
        #[cfg(feature = "script-southeast-asian")]
        8 => thai::read(before, text),
        #[cfg(feature = "script-greek")]
        9 => super::greek::read(before, text),
        _ => None,
    }
}

/// The module number of Arabic in `MODULE_NUMBERS` in the generator.
pub(super) const ARABIC: u8 = 1;

/// The module number of Hangul in `MODULE_NUMBERS` in the generator.
pub(super) const HANGUL: u8 = 4;

/// The module number of Indic in `MODULE_NUMBERS` in the generator.
pub(super) const INDIC: u8 = 6;

/// Writes consecutive Arabic letters at the start of `text` straight into
/// `out`, carrying backward context across letters, as `standard` reads
/// them. Returns the bytes written and the text after them, or `None` if
/// nothing was consumed.
#[cfg(feature = "script-arabic")]
pub(super) fn arabic_run<'text>(
    standard: Standard,
    input: &str,
    text: &'text str,
    out: &mut [u8],
) -> Option<(usize, &'text str)> {
    arabic::write_run(input, text, out, standard == Standard::Persian)
}

/// A build without Arabic has no Arabic run writer.
#[cfg(not(feature = "script-arabic"))]
pub(super) fn arabic_run<'text>(
    _: Standard,
    _: &str,
    _: &'text str,
    _: &mut [u8],
) -> Option<(usize, &'text str)> {
    None
}

/// Writes one or more words of precomposed Hangul blocks at the start of
/// `text` straight into `out`, for the fast loop. Returns the bytes written
/// and the text after them, or `None` when the general module path is needed.
#[cfg(feature = "script-hangul")]
pub(super) fn hangul_run<'text>(
    before: &str,
    text: &'text str,
    out: &mut [u8],
    han: bool,
) -> Option<(usize, &'text str)> {
    hangul::write_run(before, text, out, han)
}

/// A build without Hangul has no Hangul run writer.
#[cfg(not(feature = "script-hangul"))]
pub(super) fn hangul_run<'text>(
    _: &str,
    _: &'text str,
    _: &mut [u8],
    _: bool,
) -> Option<(usize, &'text str)> {
    None
}

/// Writes consecutive Indic syllables at the start of `text` straight into
/// `out`, carrying backward context and decoded lookahead across steps, as
/// `standard` reads them. Returns the bytes written and the text after
/// them, or `None` if nothing was consumed.
#[cfg(feature = "script-indic")]
pub(super) fn indic_run<'text>(
    standard: Standard,
    input: &str,
    text: &'text str,
    out: &mut [u8],
) -> Option<(usize, &'text str)> {
    indic::write_run(input, text, out, indic_usage(standard))
}

/// A build without Indic has no Indic run writer.
#[cfg(not(feature = "script-indic"))]
pub(super) fn indic_run<'text>(
    _: Standard,
    _: &str,
    _: &'text str,
    _: &mut [u8],
) -> Option<(usize, &'text str)> {
    None
}

/// Whose habits `standard` follows in the scripts of India.
#[cfg(feature = "script-indic")]
fn indic_usage(standard: Standard) -> indic::Usage {
    match standard {
        Standard::Marathi => indic::Usage::Marathi,
        Standard::Sanskrit => indic::Usage::Sanskrit,
        _ => indic::Usage::Common,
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
    names: bool,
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
        #[cfg(feature = "script-greek")]
        Script::Greek => super::greek::read(before, text),
        #[cfg(feature = "script-han")]
        Script::Han => match standard {
            // The mark repeats a kanji, which has no reading here.
            Standard::Japanese => return Reading::Unmapped,
            #[cfg(feature = "ko")]
            Standard::Korean => hanja::read(before, text, names),
            #[cfg(any(feature = "zh", feature = "yue"))]
            Standard::Cantonese => han::read_with(before, text, cantonese::spelling),
            _ => han::read(before, text),
        },
        #[cfg(feature = "script-hangul")]
        Script::Hangul => match standard {
            // A Han character beside a syllable belongs to its word.
            #[cfg(feature = "ko")]
            Standard::Korean => hanja::read_hangul(before, text, names),
            _ => hangul::read(before, text, names),
        },
        #[cfg(feature = "script-indic")]
        Script::Indic => indic::read(before, text, indic_usage(standard)),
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
#[cfg_attr(not(feature = "ko"), allow(unused_variables))]
fn read_han<'text>(
    standard: Standard,
    names: bool,
    before: &str,
    text: &'text str,
) -> Reading<'text> {
    let spelled = match standard {
        #[cfg(feature = "ko")]
        Standard::Korean => hanja::read(before, text, names),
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
