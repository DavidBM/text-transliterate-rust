//! Replacements that depend on the characters around them.
//!
//! A table gives each character one replacement. Two kinds of replacement
//! read wrong unless the engine also looks at the neighbours:
//!
//! - **A capital letter that becomes several letters.** `Ж` is `Zh` in
//!   `Жуков` and `ZH` in `ЖУКОВ`. The table holds one form, and
//!   [`Around::case`] picks the form that fits.
//! - **A fraction.** `½` is `1/2`. After a digit it needs a space, or `12½`
//!   would read as `121/2`.
//!
//! [`kind`] tells whether a replacement is of either kind. The generator
//! applies the same test, `context_sensitive` in `tools/generate.py`, to give
//! those characters a long entry in the packed table, so that the fast loop
//! hands them to the code here.
//!
//! Case is decided from this crate's own tables, not from the standard
//! library's, so that the output does not change with the Rust version.
//!
//! The module also tells letters, marks, and separators apart for the names
//! of ICAO Doc 9303, from the same tables.

use super::Sink;

#[rustfmt::skip]
#[path = "generated_case.rs"]
mod case;

/// Capital letters whose replacement keeps its case whatever follows.
///
/// `Ĳ` is `IJ` because Dutch capitalizes both letters, as in `IJsselmeer`.
/// U+2126 is the ohm sign, a unit that Unicode files under the Greek
/// letters.
const FIXED_CASE: [char; 2] = ['\u{132}', '\u{2126}'];

/// Whether `scalar` is in a set of letters. `bits` holds the set for the
/// code points below `BITS_LIMIT`, one bit each, and `spans` holds the rest
/// as sorted `(first, last)` pairs.
fn in_set(bits: &[u64], spans: &[(u32, u32)], scalar: char) -> bool {
    let point = u32::from(scalar);
    if point < case::BITS_LIMIT {
        return bits
            .get((point >> 6) as usize)
            .is_some_and(|word| word.wrapping_shr(point & 63) & 1 != 0);
    }
    let after = spans.partition_point(|&(first, _)| first <= point);
    after
        .checked_sub(1)
        .and_then(|index| spans.get(index))
        .is_some_and(|&(_, last)| point <= last)
}

/// Whether `scalar` is a capital letter of a script that writes words in
/// both cases.
pub(super) fn is_uppercase(scalar: char) -> bool {
    // Kana, Han, and Hangul syllables have no case; skip the binary search.
    if matches!(scalar, '\u{3041}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}') {
        return false;
    }
    in_set(&case::UPPERCASE_BITS, case::UPPERCASE, scalar)
}

/// Whether `scalar` is a small letter of a script that writes words in both
/// cases.
pub(super) fn is_lowercase(scalar: char) -> bool {
    if matches!(scalar, '\u{3041}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}') {
        return false;
    }
    in_set(&case::LOWERCASE_BITS, case::LOWERCASE, scalar)
}

/// Whether `scalar` is a letter of any script. The Roman numerals and the
/// other letters that stand for numbers count, and digits do not.
pub(super) fn is_letter(scalar: char) -> bool {
    // Kana, CJK Unified Ideographs, and Hangul syllables are contiguous letter
    // spans in `case::LETTER`; skip the binary search for them.
    if matches!(
        scalar,
        '\u{3041}'..='\u{3096}'
            | '\u{30a1}'..='\u{30fa}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{ac00}'..='\u{d7a3}'
    ) {
        return true;
    }
    in_set(&case::LETTER_BITS, case::LETTER, scalar)
}

/// Whether `scalar` is a mark of any script: an accent, a vowel sign, or
/// another character that belongs to the letter in front of it.
pub(super) fn is_any_mark(scalar: char) -> bool {
    in_set(&case::MARK_BITS, case::MARK, scalar)
}

/// Whether `scalar` is a space or a dash of any script.
pub(super) fn is_space_or_dash(scalar: char) -> bool {
    in_set(&case::SEPARATOR_BITS, case::SEPARATOR, scalar)
}

/// Whether `scalar` is a combining diacritical mark, U+0300 to U+036F. A
/// mark belongs to the letter before it, so the search for a neighbouring
/// letter skips it: the letter after `Ж` in `Же\u{301}` is `е`.
pub(super) fn is_mark(scalar: char) -> bool {
    matches!(scalar, '\u{300}'..='\u{36f}')
}

/// The input on both sides of the characters being replaced.
#[derive(Clone, Copy, Debug)]
pub(super) struct Around<'text> {
    /// Everything before the characters.
    pub(super) before: &'text str,
    /// Everything after them.
    pub(super) after: &'text str,
}

impl Around<'_> {
    /// The shape for the replacement of a capital letter.
    ///
    /// ```text
    /// Жуков   a small letter follows                  Title   Zhukov
    /// ЖУКОВ   a capital follows                       Upper   ZHUKOV
    /// НОЖ     nothing follows, a capital comes before Upper   NOZH
    /// Ж.      no letter on either side                Plain   Zh.
    /// ```
    ///
    /// `Plain` writes what the table holds, which is the title-case form
    /// for nearly every letter.
    pub(super) fn case(self) -> Shape {
        let next = self.after.chars().find(|scalar| !is_mark(*scalar));
        match next {
            Some(next) if is_lowercase(next) => Shape::Title,
            Some(next) if is_uppercase(next) => Shape::Upper,
            _ => {
                let previous = self.before.chars().rev().find(|scalar| !is_mark(*scalar));
                if previous.is_some_and(is_uppercase) {
                    Shape::Upper
                } else {
                    Shape::Plain
                }
            }
        }
    }
}

/// How a replacement is written at one place in the text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Shape {
    /// As the table holds it.
    Plain,
    /// The first letter as a capital and the others small: `Zh`.
    Title,
    /// Every letter as a capital: `ZH`.
    Upper,
    /// As the table holds it, after a space: ` 1/2`.
    Spaced,
}

/// Letters of another script written in Latin letters, by a standard that
/// the engine follows in code.
#[cfg(any(feature = "script-greek", feature = "uk"))]
pub(super) struct Latin {
    /// The spelling, in small letters.
    pub(super) text: &'static str,
    /// The case to write it in.
    pub(super) shape: Shape,
}

/// The two kinds of replacement that depend on their neighbours.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    /// A capital letter that becomes two or more letters.
    Cased,
    /// Digits, a slash, and perhaps more digits: `1/2`, or `1/` for `⅟`.
    Fraction,
}

/// Whether `replacement` can be of either [`Kind`]: both hold two bytes or
/// more and start with a capital or a digit. The conversion loops ask this
/// first, because it is cheap and false for nearly every replacement.
#[inline]
pub(super) fn may_depend(replacement: &str) -> bool {
    may_depend_bytes(replacement.as_bytes())
}

/// [`may_depend`] for the bytes of a replacement, which a table entry holds.
#[inline]
pub(super) fn may_depend_bytes(replacement: &[u8]) -> bool {
    match replacement {
        [first, _, ..] => first.is_ascii_uppercase() || first.is_ascii_digit(),
        _ => false,
    }
}

/// The part of `input` that comes before `rest`, its tail.
pub(super) fn before<'text>(input: &'text str, rest: &str) -> &'text str {
    input
        .get(..input.len().saturating_sub(rest.len()))
        .unwrap_or_default()
}

/// Tells whether the `replacement` of `source` depends on its neighbours.
///
/// This must stay the same test as `context_sensitive` in
/// `tools/generate.py`. A test compares the two for every character.
pub(super) fn kind(source: char, replacement: &str) -> Option<Kind> {
    let bytes = replacement.as_bytes();
    let first = bytes.first()?;
    if first.is_ascii_digit() {
        // Digits, then one slash, then digits or nothing.
        let mut slashes: usize = 0;
        for byte in bytes {
            match byte {
                b'0'..=b'9' => {}
                b'/' => slashes = slashes.saturating_add(1),
                _ => return None,
            }
        }
        return (slashes == 1).then_some(Kind::Fraction);
    }
    // A second letter: the replacement holds at least two.
    let mut letters = bytes.iter().filter(|byte| byte.is_ascii_alphabetic());
    let cased = first.is_ascii_uppercase()
        && replacement.is_ascii()
        && letters.nth(1).is_some()
        && !FIXED_CASE.contains(&source)
        && is_uppercase(source);
    cased.then_some(Kind::Cased)
}

/// Returns one byte of an ASCII `replacement` as it is written in `shape`.
/// `index` is the byte's position in the replacement.
fn shaped(byte: u8, index: usize, shape: Shape) -> u8 {
    match shape {
        Shape::Plain | Shape::Spaced => byte,
        Shape::Upper => byte.to_ascii_uppercase(),
        Shape::Title if index == 0 => byte.to_ascii_uppercase(),
        Shape::Title => byte.to_ascii_lowercase(),
    }
}

/// Writes `replacement` in `shape`.
///
/// Every shape but `Plain` is only chosen for an ASCII replacement.
pub(super) fn write<S: Sink>(
    replacement: &str,
    shape: Shape,
    output: &mut S,
) -> Result<(), S::Error> {
    match shape {
        Shape::Plain => output.write_str(replacement),
        Shape::Spaced => {
            output.write_char(' ')?;
            output.write_str(replacement)
        }
        Shape::Title | Shape::Upper => {
            // One write for a replacement that fits into a word, which
            // nearly all of them do.
            if let Some((word, length)) = word(replacement, shape) {
                if let Some(Ok(text)) = word.get(..length).map(core::str::from_utf8) {
                    return output.write_str(text);
                }
            }
            // The index is counted by hand: `enumerate` checks its counter
            // for overflow, which the no-panic proof cannot always rule out.
            let mut index: usize = 0;
            for byte in replacement.bytes() {
                // A byte that is not ASCII stays as it is, so the output is
                // the replacement's own text whatever the table holds.
                if !byte.is_ascii() {
                    return output.write_str(replacement.get(index..).unwrap_or_default());
                }
                output.write_char(char::from(shaped(byte, index, shape)))?;
                index = index.saturating_add(1);
            }
            Ok(())
        }
    }
}

/// Returns an ASCII `replacement` in `shape` as the first bytes of a word,
/// with their count, when it fits into one. The fast loop stores such a word
/// in its buffer without a call to the sink.
pub(super) fn word(replacement: &str, shape: Shape) -> Option<([u8; 8], usize)> {
    let mut word = [0; 8];
    let mut slots = word.iter_mut();
    let mut length: usize = 0;
    if shape == Shape::Spaced {
        *slots.next()? = b' ';
        length = 1;
    }
    let mut index: usize = 0;
    for byte in replacement.bytes() {
        if !byte.is_ascii() {
            return None;
        }
        *slots.next()? = shaped(byte, index, shape);
        index = index.saturating_add(1);
        length = length.saturating_add(1);
    }
    Some((word, length))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that the CJK/Hangul/kana range shortcuts in `is_letter`,
    /// `is_uppercase`, and `is_lowercase` match the generated sets for every
    /// Unicode scalar.
    #[test]
    fn range_shortcuts_match_generated_sets_for_every_scalar() {
        for scalar in (0..=0x10ffffu32).filter_map(char::from_u32) {
            assert_eq!(
                is_letter(scalar),
                in_set(&case::LETTER_BITS, case::LETTER, scalar),
                "is_letter({scalar:?})"
            );
            assert_eq!(
                is_uppercase(scalar),
                in_set(&case::UPPERCASE_BITS, case::UPPERCASE, scalar),
                "is_uppercase({scalar:?})"
            );
            assert_eq!(
                is_lowercase(scalar),
                in_set(&case::LOWERCASE_BITS, case::LOWERCASE, scalar),
                "is_lowercase({scalar:?})"
            );
        }
    }
}
