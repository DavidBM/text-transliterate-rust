//! ELOT 743, the Greek standard for writing Greek in Latin letters.
//!
//! Greek passports and identity cards use it. This module is its
//! transcription table (ELOT 743:2001 table 2, the same as ISO 843 type 2),
//! applied the way the Hellenic Passport Centre's converter applies it:
//! accents and diaereses decide how a pair of letters is read, and are then
//! left out of the output.
//!
//! Most letters have one spelling, which the tables hold. The standard adds
//! these readings of two letters together, which a table of single
//! characters cannot hold:
//!
//! | Greek | Latin | When |
//! | --- | --- | --- |
//! | `αυ` `ευ` `ηυ` | `av` `ev` `iv` | before a vowel or `β γ δ ζ λ μ ν ρ` |
//! | `αυ` `ευ` `ηυ` | `af` `ef` `if` | before `θ κ ξ π σ τ φ χ ψ`, and at the end of a word |
//! | `ου` | `ou` | always |
//! | `γγ` `γξ` `γχ` | `ng` `nx` `nch` | always |
//! | `μπ` | `b` | at the start and at the end of a word |
//! | `μπ` | `mp` | inside a word |
//!
//! A vowel and `υ` are read one by one, `υ` as `y`, when the vowel carries
//! the accent or the `υ` carries a diaeresis: `άυ` and `αϋ` are both `ay`.
//!
//! The module reads the monotonic letters, U+0386 to U+03CE, with or without
//! combining marks. A polytonic letter, such as `ἁ`, is left to the tables.
//!
//! # Every profile reads the pairs
//!
//! The pairs are read in every profile, not in Greek alone ([`read`]). Greek
//! is the one language that is written in these letters, and `Georgioy` for
//! `Γεωργίου` is right in none. The locale `el` goes through [`convert`],
//! which also reads a pair whose first letter is followed by a combining
//! mark. The other profiles read a pair only where its two letters stand
//! side by side, as they do in text that is in normalization form C.

#[cfg(feature = "el")]
use super::context::Around;
use super::context::{Latin, Shape};
use super::reading::{Spelled, Spelling};

/// One Greek letter, with what its accents say.
#[derive(Clone, Copy, Debug)]
struct Letter {
    /// The small, unaccented letter. A final sigma is `σ`.
    base: char,
    /// Whether the letter is a capital.
    upper: bool,
    /// Whether it carries an accent.
    accent: bool,
    /// Whether it carries a diaeresis.
    diaeresis: bool,
}

/// Reads the letter at the start of `text` and the combining marks after
/// it. Returns the letter and the text that follows.
fn letter(text: &str) -> Option<(Letter, &str)> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    let plain = |base, upper| (base, upper, false, false);
    let (base, upper, mut accent, mut diaeresis) = match first {
        'α'..='ρ' | 'σ'..='ω' => plain(first, false),
        'ς' => plain('σ', false),
        // A capital is 32 places before its small letter.
        'Α'..='Ρ' | 'Σ'..='Ω' => {
            let small = u32::from(first)
                .checked_add(0x20)
                .and_then(char::from_u32)?;
            plain(small, true)
        }
        'ά' => ('α', false, true, false),
        'έ' => ('ε', false, true, false),
        'ή' => ('η', false, true, false),
        'ί' => ('ι', false, true, false),
        'ό' => ('ο', false, true, false),
        'ύ' => ('υ', false, true, false),
        'ώ' => ('ω', false, true, false),
        'ϊ' => ('ι', false, false, true),
        'ϋ' => ('υ', false, false, true),
        'ΐ' => ('ι', false, true, true),
        'ΰ' => ('υ', false, true, true),
        'Ά' => ('α', true, true, false),
        'Έ' => ('ε', true, true, false),
        'Ή' => ('η', true, true, false),
        'Ί' => ('ι', true, true, false),
        'Ό' => ('ο', true, true, false),
        'Ύ' => ('υ', true, true, false),
        'Ώ' => ('ω', true, true, false),
        'Ϊ' => ('ι', true, false, true),
        'Ϋ' => ('υ', true, false, true),
        _ => return None,
    };
    let mut rest = scalars.as_str();
    // Each pass drops one mark, so the loop ends.
    loop {
        let mut marks = rest.chars();
        match marks.next() {
            // Grave, acute, and the Greek circumflex.
            Some('\u{300}' | '\u{301}' | '\u{342}') => accent = true,
            Some('\u{308}') => diaeresis = true,
            // Diaeresis and accent in one mark.
            Some('\u{344}') => (accent, diaeresis) = (true, true),
            Some('\u{300}'..='\u{36f}') => {}
            _ => break,
        }
        rest = marks.as_str();
    }
    let letter = Letter {
        base,
        upper,
        accent,
        diaeresis,
    };
    Some((letter, rest))
}

/// Whether `scalar` is a Greek letter, monotonic or polytonic.
fn is_greek_letter(scalar: char) -> bool {
    matches!(scalar, 'Ά' | 'Έ'..='ώ' | '\u{1f00}'..='\u{1ffc}')
}

/// The spelling of one letter on its own.
#[cfg(feature = "el")]
fn single(base: char) -> Option<&'static str> {
    Some(match base {
        'α' => "a",
        'β' => "v",
        'γ' => "g",
        'δ' => "d",
        'ε' => "e",
        'ζ' => "z",
        'η' | 'ι' => "i",
        'θ' => "th",
        'κ' => "k",
        'λ' => "l",
        'μ' => "m",
        'ν' => "n",
        'ξ' => "x",
        'ο' | 'ω' => "o",
        'π' => "p",
        'ρ' => "r",
        'σ' => "s",
        'τ' => "t",
        'υ' => "y",
        'φ' => "f",
        'χ' => "ch",
        'ψ' => "ps",
        _ => return None,
    })
}

/// The spelling of `vowel` + `υ` read together. `after` is the text that
/// follows the pair.
fn with_upsilon(vowel: char, after: &str) -> Option<&'static str> {
    // A vowel or one of the voiced consonants. Everything else, and the end
    // of the word, makes the `υ` an `f`.
    let voiced = letter(after).is_some_and(|(next, _)| {
        matches!(
            next.base,
            'α' | 'ε'
                | 'η'
                | 'ι'
                | 'ο'
                | 'υ'
                | 'ω'
                | 'β'
                | 'γ'
                | 'δ'
                | 'ζ'
                | 'λ'
                | 'μ'
                | 'ν'
                | 'ρ'
        )
    });
    Some(match (vowel, voiced) {
        ('α', true) => "av",
        ('α', false) => "af",
        ('ε', true) => "ev",
        ('ε', false) => "ef",
        ('η', true) => "iv",
        ('η', false) => "if",
        ('ο', _) => "ou",
        _ => return None,
    })
}

/// Reads the two letters at the start of `text` together, if the standard
/// does: `first` is the first of them, and `rest` the text after it and its
/// marks. `before` is the input up to `text`.
///
/// Returns the Latin spelling of the pair and the text after it.
fn pair<'text>(before: &str, first: Letter, rest: &'text str) -> Option<(Latin, &'text str)> {
    let (second, after) = letter(rest)?;
    // The pair is two separate sounds when the accent is on its first
    // vowel or the `υ` has a diaeresis.
    let together = !first.accent && !second.diaeresis;
    let text = match (first.base, second.base) {
        ('α' | 'ε' | 'η' | 'ο', 'υ') if together => with_upsilon(first.base, after),
        ('γ', 'γ') => Some("ng"),
        ('γ', 'ξ') => Some("nx"),
        ('γ', 'χ') => Some("nch"),
        ('μ', 'π') => {
            let inside = before
                .chars()
                .rev()
                .find(|scalar| !super::context::is_mark(*scalar))
                .is_some_and(is_greek_letter)
                && after.chars().next().is_some_and(is_greek_letter);
            Some(if inside { "mp" } else { "b" })
        }
        _ => None,
    }?;
    // The pair takes the case of its own two letters.
    let shape = match (first.upper, second.upper) {
        (false, _) => Shape::Plain,
        (true, false) => Shape::Title,
        (true, true) => Shape::Upper,
    };
    Some((Latin { text, shape }, after))
}

/// Converts the Greek letter or pair of letters at the start of `text`.
///
/// `before` is the input up to `text`. Returns the Latin spelling and the
/// text after the letters, or `None` when `text` does not start with a
/// letter this module reads.
#[cfg(feature = "el")]
pub(super) fn convert<'text>(before: &str, text: &'text str) -> Option<(Latin, &'text str)> {
    let (first, rest) = letter(text)?;
    if let Some(pair) = pair(before, first, rest) {
        return Some(pair);
    }
    let text = single(first.base)?;
    let around = Around {
        before,
        after: rest,
    };
    let shape = match (first.upper, around.case()) {
        (false, _) => Shape::Plain,
        // `Θ` is `TH` among capitals and `Th` everywhere else.
        (true, Shape::Upper) => Shape::Upper,
        (true, _) => Shape::Title,
    };
    Some((Latin { text, shape }, rest))
}

/// Whether `scalar` can be the first letter of a pair that is read
/// together. The generator's list `PLAIN` names the same letters, with `γ`
/// in `PLAIN_JOINERS`.
fn starts_pair(scalar: char) -> bool {
    matches!(
        scalar,
        'α' | 'ε' | 'η' | 'ο' | 'γ' | 'μ' | 'Α' | 'Ε' | 'Η' | 'Ο' | 'Γ' | 'Μ'
    )
}

/// Whether `scalar` can be the second letter of such a pair. The
/// generator's lists `PLAIN_JOINERS` and `JOINERS` name the same letters.
fn ends_pair(scalar: char) -> bool {
    matches!(
        scalar,
        'υ' | 'ύ' | 'γ' | 'ξ' | 'χ' | 'π' | 'Υ' | 'Ύ' | 'Γ' | 'Ξ' | 'Χ' | 'Π'
    )
}

/// Whether a profile other than Greek asks this module about `scalar`: a
/// letter that can be part of a pair.
pub(super) fn reads(scalar: char) -> bool {
    starts_pair(scalar) || ends_pair(scalar)
}

/// Bits describing the role of a Greek letter in a pair.
///
/// Low three bits (`FIRST`): 1 `α`, 2 `ε`, 3 `η`, 4 `ο`, 5 `γ`, 6 `μ`.
const FIRST: u8 = 0x07;
/// Bits 3..6 (`SECOND`): 1 `υ` or `ύ`, 2 `γ`, 3 `ξ`, 4 `χ`, 5 `π`.
const SECOND: u8 = 0x38;
/// Bit 6: a capital letter.
const UPPER: u8 = 0x40;
/// Bit 7: a vowel or voiced consonant, before which `αυ`/`ευ`/`ηυ` take `v`.
const VOICED: u8 = 0x80;

/// Returns the pair-role bits for `scalar`, or zero for any character that
/// [`letter`] does not read as a Greek letter with a role here.
fn class(scalar: char) -> u8 {
    match scalar {
        'α' => 1 | VOICED,
        'ε' => 2 | VOICED,
        'η' => 3 | VOICED,
        'ο' => 4 | VOICED,
        'γ' => 5 | (2 << 3) | VOICED,
        'μ' => 6 | VOICED,
        'υ' | 'ύ' => (1 << 3) | VOICED,
        'ξ' => 3 << 3,
        'χ' => 4 << 3,
        'π' => 5 << 3,
        'Α' => 1 | VOICED | UPPER,
        'Ε' => 2 | VOICED | UPPER,
        'Η' => 3 | VOICED | UPPER,
        'Ο' => 4 | VOICED | UPPER,
        'Γ' => 5 | (2 << 3) | VOICED | UPPER,
        'Μ' => 6 | VOICED | UPPER,
        'Υ' | 'Ύ' => (1 << 3) | VOICED | UPPER,
        'Ξ' => (3 << 3) | UPPER,
        'Χ' => (4 << 3) | UPPER,
        'Π' => (5 << 3) | UPPER,
        'ι' | 'ω' | 'β' | 'δ' | 'ζ' | 'λ' | 'ν' | 'ρ' => VOICED,
        'Ι' | 'Ω' | 'Β' | 'Δ' | 'Ζ' | 'Λ' | 'Ν' | 'Ρ' => VOICED | UPPER,
        'ά' | 'έ' | 'ή' | 'ί' | 'ό' | 'ώ' | 'ϊ' | 'ϋ' | 'ΐ' | 'ΰ' => VOICED,
        'Ά' | 'Έ' | 'Ή' | 'Ί' | 'Ό' | 'Ώ' | 'Ϊ' | 'Ϋ' => VOICED | UPPER,
        _ => 0,
    }
}

/// Precomputed pair spellings for [`read`].
const AV: Spelling = Spelling::of("av");
/// Precomputed pair spelling for `αυ` before an unvoiced sound or end of word.
const AF: Spelling = Spelling::of("af");
/// Precomputed pair spelling for `ευ` before a voiced sound.
const EV: Spelling = Spelling::of("ev");
/// Precomputed pair spelling for `ευ` before an unvoiced sound or end of word.
const EF: Spelling = Spelling::of("ef");
/// Precomputed pair spelling for `ηυ` before a voiced sound.
const IV: Spelling = Spelling::of("iv");
/// Precomputed pair spelling for `ηυ` before an unvoiced sound or end of word.
const IF: Spelling = Spelling::of("if");
/// Precomputed pair spelling for `ου`.
const OU: Spelling = Spelling::of("ou");
/// Precomputed pair spelling for `γγ`.
const NG: Spelling = Spelling::of("ng");
/// Precomputed pair spelling for `γξ`.
const NX: Spelling = Spelling::of("nx");
/// Precomputed pair spelling for `γχ`.
const NCH: Spelling = Spelling::of("nch");
/// Precomputed pair spelling for `μπ` inside a word.
const MP: Spelling = Spelling::of("mp");
/// Precomputed pair spelling for `μπ` at the start or end of a word.
const B: Spelling = Spelling::of("b");

/// Reads the pair of letters at the start of `text`, for a profile that is
/// not Greek. `before` is the input up to `text`.
///
/// The two letters have to stand side by side. Returns `None` for anything
/// else, and for two letters that the standard reads one by one. The
/// tables spell those, as the standard does.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let first = class(scalars.next()?);
    let second = class(scalars.next()?);
    if first & FIRST == 0 || second & SECOND == 0 {
        return None;
    }
    let after = scalars.as_str();
    let follower = after.chars().next();
    // A combining mark on the second letter (such as `ου` + U+0308) goes the
    // long way so `letter` can inspect all marks on it.
    if follower.is_some_and(super::context::is_mark) {
        return read_slow(before, text);
    }
    let spelling = match (first & FIRST, (second & SECOND) >> 3) {
        (1, 1) => {
            if follower.is_some_and(|next| class(next) & VOICED != 0) {
                AV
            } else {
                AF
            }
        }
        (2, 1) => {
            if follower.is_some_and(|next| class(next) & VOICED != 0) {
                EV
            } else {
                EF
            }
        }
        (3, 1) => {
            if follower.is_some_and(|next| class(next) & VOICED != 0) {
                IV
            } else {
                IF
            }
        }
        (4, 1) => OU,
        (5, 2) => NG,
        (5, 3) => NX,
        (5, 4) => NCH,
        (6, 5) => {
            let inside = before
                .chars()
                .rev()
                .find(|scalar| !super::context::is_mark(*scalar))
                .is_some_and(is_greek_letter)
                && follower.is_some_and(is_greek_letter);
            if inside {
                MP
            } else {
                B
            }
        }
        _ => return None,
    };
    let shape = match (first & UPPER != 0, second & UPPER != 0) {
        (false, _) => Shape::Plain,
        (true, false) => Shape::Title,
        (true, true) => Shape::Upper,
    };
    Some(Spelled {
        spelling,
        shape,
        rest: after,
    })
}

/// The full [`read`] path via [`letter`] and [`pair`], used when a combining
/// mark follows the second letter of a candidate pair.
fn read_slow<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    scalars.next().filter(|first| starts_pair(*first))?;
    scalars.next().filter(|second| ends_pair(*second))?;
    let (first, rest) = letter(text)?;
    let (latin, rest) = pair(before, first, rest)?;
    Some(Spelled {
        spelling: Spelling::of(latin.text),
        shape: latin.shape,
        rest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    /// Verifies that the bit-table [`read`] agrees with [`read_slow`] on every
    /// Greek pair, before and after every monotonic letter, polytonic letter,
    /// combining mark, and ASCII character.
    #[test]
    fn fast_pair_reader_matches_slow_reader() {
        let starts: &[char] = &[
            'α', 'ε', 'η', 'ο', 'γ', 'μ', 'Α', 'Ε', 'Η', 'Ο', 'Γ', 'Μ', 'β', 'θ', 'ά',
        ];
        let seconds: &[char] = &[
            'υ', 'ύ', 'γ', 'ξ', 'χ', 'π', 'Υ', 'Ύ', 'Γ', 'Ξ', 'Χ', 'Π', 'α', 'ϋ', 'θ',
        ];
        let mut followers: alloc::vec::Vec<Option<char>> = alloc::vec![
            None,
            Some(' '),
            Some('a'),
            Some('\u{301}'),
            Some('\u{308}'),
            Some('\u{344}'),
            Some('\u{1f00}'),
        ];
        for cp in 0x0386u32..=0x03ceu32 {
            if let Some(ch) = char::from_u32(cp) {
                followers.push(Some(ch));
            }
        }
        let befores = ["", " ", "α", "α\u{301}", "\u{1f00}"];
        for &first in starts {
            for &second in seconds {
                for &follower in &followers {
                    let mut text = String::new();
                    text.push(first);
                    text.push(second);
                    if let Some(next) = follower {
                        text.push(next);
                        if super::super::context::is_mark(next) {
                            text.push('β');
                        }
                    }
                    for &before in &befores {
                        let fast = read(before, &text);
                        let slow = read_slow(before, &text);
                        match (fast, slow) {
                            (Some(f), Some(s)) => {
                                assert_eq!(
                                    f.spelling.letters().as_str(),
                                    s.spelling.letters().as_str(),
                                    "before={before:?} text={text:?}"
                                );
                                assert_eq!(f.shape, s.shape, "before={before:?} text={text:?}");
                                assert_eq!(f.rest, s.rest, "before={before:?} text={text:?}");
                            }
                            (None, None) => {}
                            (f, s) => panic!("mismatch for before={before:?} text={text:?}: fast={f:?} slow={s:?}"),
                        }
                    }
                }
            }
        }
    }
}
