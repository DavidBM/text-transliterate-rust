//! Hangul, by the Revised Romanization of Korean.
//!
//! The standard is 국어의 로마자 표기법 (Ministry of Culture and Tourism,
//! notice 2000-8 of 7 July 2000, amended by notice 2014-42 of the Ministry
//! of Culture, Sports and Tourism, 5 December 2014). The National Institute
//! of Korean Language publishes it in Korean at
//! <https://korean.go.kr/kornorms/regltn/regltnView.do?regltn_code=0004>
//! and in English at <https://www.korean.go.kr/front_eng/roman/roman_01.do>.
//!
//! Hangul writes a syllable as one block: an initial consonant, a vowel,
//! and sometimes a final consonant. `박` is `ㅂ` + `ㅏ` + `ㄱ`. Unicode has
//! one character for each of the 11,172 blocks, and the tables spell those.
//! Text in normalization form D holds the same block as two or three
//! letters (conjoining jamo). This module reads such letters together, and
//! gives the spelling that the tables hold for the block:
//!
//! | Hangul | Latin | Rule |
//! | --- | --- | --- |
//! | `ᄇ` `ᅡ` `ᆨ` (`박`) | `Bak` | an initial, a vowel, and a final are one syllable |
//! | `ᄀ` `ᅵ` `ᆷ` (`김`) | `Gim` | `ㄱ ㄷ ㅂ` are `g d b` as an initial (chapter 2, clause 2, note 1) |
//! | `ᄅ` `ᅡ` (`라`) | `Ra` | `ㄹ` is `r` as an initial (note 2) |
//! | `ᄋ` `ᅩ` `ᆨ` (`옥`) | `Ok` | the initial `ㅇ` has no sound |
//! | `ᄋ` `ᅩ` `ᆺ` (`옷`) | `Ot` | a final is written as it sounds at the end of a word: one of `k n t l m p ng` |
//! | `ᄀ` `ᅡ` `ᆹ` (`값`) | `Gap` | of two final consonants, the one that is pronounced |
//! | `가` `ᆨ` | `Gak` | a final after a block without one belongs to it |
//!
//! Every syllable is spelled on its own, and starts with a capital, which
//! shows where it begins: `한복남` is `HanBokNam`. That is the standard's
//! rule for a personal name (chapter 3, clause 4: "이름에서 일어나는 음운
//! 변화는 표기에 반영하지 않는다", sound changes inside a name are not
//! written: `한복남` Han Boknam, `홍빛나` Hong Bitna).
//!
//! What this module does not do:
//!
//! - It applies no sound change between two syllables. The standard does,
//!   outside names: `종로` is Jongno and `신라` is Silla there, and
//!   `JongRo` and `SinRa` here. A family name and a given name are written
//!   without a space, so a rule across syllables would turn `박민수` into
//!   `Bangminsu`.
//! - It does not carry a final consonant over to a vowel that follows:
//!   `백암` is Baegam in the standard, and `BaekAm` here.
//! - It writes no hyphen and no space.
//! - It does not read a letter on its own, a compatibility letter such as
//!   `ㄱ` (U+3131), or a letter of old Korean. The tables spell those.

// A build without the locale `ko` uses only the part that reads letters.
#![cfg_attr(not(feature = "ko"), allow(dead_code))]

use super::{Spelled, Spelling};
use crate::engine::context::Shape;

/// The first precomposed syllable, `가`.
const FIRST_SYLLABLE: u32 = 0xac00;

/// How many syllables one initial has: 21 vowels with 28 finals each.
const PER_INITIAL: u32 = 588;

/// How many syllables one initial and one vowel have: the 28 finals, of
/// which the first is no final.
const PER_VOWEL: u32 = 28;

/// The 19 initial consonants, in the order of Unicode: `ㄱ ㄲ ㄴ ㄷ ㄸ ㄹ ㅁ
/// ㅂ ㅃ ㅅ ㅆ ㅇ ㅈ ㅉ ㅊ ㅋ ㅌ ㅍ ㅎ`. An initial stands before a vowel, where
/// the standard writes `ㄱ ㄷ ㅂ` as `g d b` and `ㄹ` as `r`. `ㅇ` has no sound
/// there.
const INITIALS: [&str; 19] = [
    "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p",
    "h",
];

/// The 21 vowels, in the order of Unicode: `ㅏ ㅐ ㅑ ㅒ ㅓ ㅔ ㅕ ㅖ ㅗ ㅘ ㅙ ㅚ ㅛ ㅜ
/// ㅝ ㅞ ㅟ ㅠ ㅡ ㅢ ㅣ` (chapter 2, clause 1 of the standard).
const VOWELS: [&str; 21] = [
    "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we",
    "wi", "yu", "eu", "ui", "i",
];

/// The 28 finals, in the order of Unicode: none, then `ㄱ ㄲ ㄳ ㄴ ㄵ ㄶ ㄷ ㄹ ㄺ
/// ㄻ ㄼ ㄽ ㄾ ㄿ ㅀ ㅁ ㅂ ㅄ ㅅ ㅆ ㅇ ㅈ ㅊ ㅋ ㅌ ㅍ ㅎ`.
///
/// Each is written as it sounds at the end of a word. Korean pronounces
/// only seven sounds there, and the Standard Pronunciation (표준 발음법,
/// part 2 of 표준어 규정, notice 2017-13 of the Ministry of Culture, Sports
/// and Tourism, §8 to §12,
/// <https://korean.go.kr/kornorms/regltn/regltnView.do?regltn_code=0002>)
/// says which one each written final has: `ㄲ ㅋ ㄳ ㄺ` sound as
/// `ㄱ`, `ㅅ ㅆ ㅈ ㅊ ㅌ ㅎ` as `ㄷ`, `ㅍ ㅄ ㄿ` as `ㅂ`, and so on. The standard
/// writes those seven as `k n t l m p ng`.
const FINALS: [&str; 28] = [
    "", "k", "k", "k", "n", "n", "n", "t", "l", "k", "m", "l", "l", "l", "p", "l", "m", "p", "p",
    "t", "t", "ng", "t", "t", "k", "t", "p", "t",
];

/// The place of a letter in its row of conjoining jamo, which starts at
/// `first` and ends at `last`.
fn place(scalar: char, first: char, last: char) -> Option<u32> {
    if (first..=last).contains(&scalar) {
        u32::from(scalar).checked_sub(u32::from(first))
    } else {
        None
    }
}

/// The index of an initial consonant, U+1100 to U+1112.
fn initial_index(scalar: char) -> Option<u32> {
    place(scalar, '\u{1100}', '\u{1112}')
}

/// The index of a vowel, U+1161 to U+1175.
fn vowel_index(scalar: char) -> Option<u32> {
    place(scalar, '\u{1161}', '\u{1175}')
}

/// The index of a final consonant, U+11A8 to U+11C2. The first final is
/// index 1, because index 0 is a syllable without a final.
fn final_index(scalar: char) -> Option<u32> {
    place(scalar, '\u{11a8}', '\u{11c2}')?.checked_add(1)
}

/// The three parts of a precomposed syllable, U+AC00 to U+D7A3: the indexes
/// of its initial, its vowel, and its final. The final is 0 when the
/// syllable has none. `None` for any other character.
pub(super) fn parts(scalar: char) -> Option<(u32, u32, u32)> {
    let index = place(scalar, '가', '힣')?;
    let initial = index.checked_div(PER_INITIAL)?;
    let vowel = index.checked_rem(PER_INITIAL)?.checked_div(PER_VOWEL)?;
    let last = index.checked_rem(PER_VOWEL)?;
    Some((initial, vowel, last))
}

/// The precomposed syllable of three indexes. `None` if one of them is out
/// of range.
pub(super) fn compose(initial: u32, vowel: u32, last: u32) -> Option<char> {
    if initial >= 19 || vowel >= 21 || last >= 28 {
        return None;
    }
    let index = initial
        .checked_mul(PER_INITIAL)?
        .checked_add(vowel.checked_mul(PER_VOWEL)?)?
        .checked_add(last)?;
    char::from_u32(FIRST_SYLLABLE.checked_add(index)?)
}

/// The spelling of a syllable with these parts, with a capital first:
/// `Bak`. The capital marks where the syllable starts, as in the tables.
fn spelled(initial: u32, vowel: u32, last: u32) -> Option<Spelling> {
    let letters = [
        INITIALS.get(usize::try_from(initial).ok()?)?,
        VOWELS.get(usize::try_from(vowel).ok()?)?,
        FINALS.get(usize::try_from(last).ok()?)?,
    ];
    let mut spelling = Spelling::new();
    let mut capital = true;
    for byte in letters.iter().flat_map(|part| part.bytes()) {
        spelling.push_byte(if capital {
            byte.to_ascii_uppercase()
        } else {
            byte
        });
        capital = false;
    }
    Some(spelling)
}

/// The spelling of one precomposed syllable, with a capital first: `박` is
/// `Bak`. `None` for any other character.
///
/// The tables hold the same spelling for every syllable (the generator
/// computes it with `hangul.py`, and a test compares the two). This is for
/// code that reaches a syllable without a character of the text to look
/// up: a Han character that is read in Korean.
pub(super) fn syllable(scalar: char) -> Option<Spelling> {
    let (initial, vowel, last) = parts(scalar)?;
    spelled(initial, vowel, last)
}

/// Whether `scalar` is Hangul: a syllable, or a letter in any of its
/// forms. A Han character after one is inside a word.
pub(super) fn is_hangul(scalar: char) -> bool {
    matches!(
        scalar,
        '가'..='힣'
            | '\u{1100}'..='\u{11ff}'
            | '\u{3131}'..='\u{318e}'
            | '\u{a960}'..='\u{a97c}'
            | '\u{d7b0}'..='\u{d7fb}'
            | '\u{ffa0}'..='\u{ffdc}'
    )
}

/// The final consonant of the syllable that ends `before`, as an index: 0
/// if it has none. `None` if `before` does not end with Hangul that this
/// module reads.
pub(super) fn final_before(before: &str) -> Option<u32> {
    let previous = before.chars().next_back()?;
    match parts(previous) {
        Some((_, _, last)) => Some(last),
        // In normalization form D a syllable ends with its vowel or its
        // final.
        None if vowel_index(previous).is_some() => Some(0),
        None => final_index(previous),
    }
}

/// Reads the conjoining jamo at the start of `text` that make one syllable:
/// an initial and a vowel, and the final after them if there is one.
/// `before` is the input up to `text`.
///
/// A final is also read when the character before it is a precomposed
/// syllable without a final. Unicode treats the two as the same text as
/// the one syllable with that final, so they get the same spelling.
///
/// Returns `None` for a letter that makes no syllable with its neighbours,
/// which the tables spell.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    if let Some(last) = final_index(first) {
        let (_, _, 0) = parts(before.chars().next_back()?)? else {
            return None;
        };
        return Some(Spelled {
            spelling: Spelling::of(FINALS.get(usize::try_from(last).ok()?)?),
            shape: Shape::Plain,
            rest: scalars.as_str(),
        });
    }
    let initial = initial_index(first)?;
    let vowel = vowel_index(scalars.next()?)?;
    let after_vowel = scalars.as_str();
    let (last, rest) = match scalars.next().and_then(final_index) {
        Some(last) => (last, scalars.as_str()),
        None => (0, after_vowel),
    };
    Some(Spelled {
        spelling: spelled(initial, vowel, last)?,
        shape: Shape::Plain,
        rest,
    })
}
