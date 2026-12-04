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
//! one character for each of the 11,172 blocks. Text in normalization form
//! D holds the same block as two or three letters (conjoining jamo), and
//! this module reads both alike.
//!
//! # A syllable
//!
//! | Hangul | Latin | Rule |
//! | --- | --- | --- |
//! | `김` | `Gim` | `ㄱ ㄷ ㅂ` are `g d b` as an initial (chapter 2, clause 2, note 1) |
//! | `라` | `Ra` | `ㄹ` is `r` as an initial (note 2) |
//! | `옥` | `Ok` | the initial `ㅇ` has no sound |
//! | `옷` | `Ot` | a final is written as it sounds at the end of a word: one of `k n t l m p ng` |
//! | `값` | `Gap` | of two final consonants, the one that is pronounced |
//! | `ᄇ` `ᅡ` `ᆨ`, `가` `ᆨ` | `Bak`, `Gak` | letters that make a syllable are read as that syllable |
//!
//! The tables hold this spelling of each block, for a block on its own.
//!
//! # A word
//!
//! A word is a run of syllables with nothing between them. It starts with
//! a capital, and the standard writes the sound changes between its
//! syllables (chapter 3, clause 1). The Standard Pronunciation (표준 발음법,
//! part 2 of 표준어 규정, notice 2017-13 of the Ministry of Culture, Sports
//! and Tourism,
//! <https://korean.go.kr/kornorms/regltn/regltnView.do?regltn_code=0002>)
//! says what the changes are:
//!
//! | Hangul | Latin | Rule |
//! | --- | --- | --- |
//! | `한국어` `백암` `설악` | `Hangugeo` `Baegam` `Seorak` | a final before a vowel is the initial of that vowel (§13): `g d b r`, and each letter with its own sound, `옷이` `Osi` |
//! | `값이` `닭이` | `Gapsi` `Dalgi` | of two finals, the second moves (§14) |
//! | `좋아` `많아` | `Joa` `Mana` | a final `ㅎ` before a vowel is silent (§12.4) |
//! | `백마` `독립문` `왕십리` | `Baengma` `Dongnimmun` `Wangsimni` | `k t p` before `ㄴ ㅁ` are `ng n m` (§18), and `ㄹ` after any final but `ㄴ ㄹ` is `n` (§19) |
//! | `종로` `강릉` | `Jongno` `Gangneung` | the same after `ng` and `m` |
//! | `신라` `별내` `울릉` | `Silla` `Byeollae` `Ulleung` | `ㄴ` and `ㄹ` that meet are `ll` (§20) |
//! | `신문로` `강변로` | `Sinmunno` `Gangbyeonno` | but `nn` in the ending `로` of a word of three syllables or more, which is a road (§20, 다만: `횡단로`) |
//! | `해돋이` `같이` `굳히다` | `Haedoji` `Gachi` `Guchida` | `ㄷ ㅌ` before `이`, `여`, `히`, `혀` are `j ch` (§17) |
//! | `좋고` `놓다` `낳지` | `Joko` `Nota` `Nachi` | a final `ㅎ` and the `ㄱ ㄷ ㅈ` after it are `k t ch` (§12.1) |
//! | `묵호` `집현전` | `Mukho` `Jiphyeonjeon` | `ㅎ` after `ㄱ ㄷ ㅂ` is written, as the standard has it for nouns |
//! | `압구정` `울산` | `Apgujeong` `Ulsan` | a consonant that is spoken tense after a final is not written so |
//!
//! # A name
//!
//! The standard writes no sound change inside the name of a person
//! (chapter 3, clause 4: "이름에서 일어나는 음운 변화는 표기에 반영하지
//! 않는다": `한복남` Han Boknam, `홍빛나` Hong Bitna). `NameTransliterator`
//! and `Icao9303` therefore read every syllable on its own: `한복남` is
//! `Hanboknam` as a name. Plain text is read as words, so a name that goes
//! through `Transliterator` is spelled as a word would be: `Hanbongnam`,
//! and `박민수` is `Bangminsu` there and `Bakminsu` as a name. Text does
//! not say which of its words are names, so the caller does:
//! `Transliterator::with_content` with `Content::Names` reads every
//! syllable on its own too. A name still has one capital, at its start.
//!
//! # What this module does not do
//!
//! - It does not know words. A sound that Korean adds between the parts of
//!   a compound is not written: `학여울` is Hangnyeoul in the standard, and
//!   `Hagyeoul` here. A final before a vowel always moves as it is, also
//!   where a new word starts inside a compound: `옷안` is `Osan`.
//! - It cannot tell a verb from a noun. `ㅎ` after `ㄱ ㅂ` is written, which
//!   is right for nouns: `잡혀` is `japyeo` in the standard, and `Japhyeo`
//!   here.
//! - `ㄴ` before `ㄹ` is `ll`, except in the ending `로`. Some other words
//!   of three syllables have `nn`: `생산량` is `Saengsallyang` here.
//! - It writes no hyphen and no space, so it does not set off the unit of
//!   an address: `종로구` is `Jongnogu`, and Jongno-gu in the standard.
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

/// The spelling of one precomposed syllable on its own, with a capital
/// first: `박` is `Bak`. `None` for any other character.
///
/// The tables hold the same spelling for every syllable (the generator
/// computes it with `hangul.py`, and a test compares the two).
#[cfg(test)]
pub(super) fn syllable(scalar: char) -> Option<Spelling> {
    Syllable::of(scalar).map(|syllable| written(syllable, None, None))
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

// The initials and the finals that a rule names, by their index.

/// The initial `ㄱ`.
const INITIAL_G: u32 = 0;
/// The initial `ㄴ`.
const INITIAL_N: u32 = 2;
/// The initial `ㄷ`.
const INITIAL_D: u32 = 3;
/// The initial `ㄹ`.
const INITIAL_R: u32 = 5;
/// The initial `ㅁ`.
const INITIAL_M: u32 = 6;
/// The initial `ㅅ`.
const INITIAL_S: u32 = 9;
/// The initial `ㅇ`, which has no sound: the syllable starts with its vowel.
const INITIAL_NONE: u32 = 11;
/// The initial `ㅈ`.
const INITIAL_J: u32 = 12;
/// The initial `ㅎ`.
const INITIAL_H: u32 = 18;
/// The vowel `ㅕ`.
const VOWEL_YEO: u32 = 6;
/// The vowel `ㅗ`.
const VOWEL_O: u32 = 8;
/// The vowel `ㅣ`.
const VOWEL_I: u32 = 20;
/// The final `ㄴ`.
const FINAL_N: u32 = 4;
/// The final `ㄵ`.
const FINAL_NJ: u32 = 5;
/// The final `ㄶ`.
const FINAL_NH: u32 = 6;
/// The final `ㄷ`.
const FINAL_D: u32 = 7;
/// The final `ㄾ`.
const FINAL_LT: u32 = 13;
/// The final `ㅀ`.
const FINAL_LH: u32 = 15;
/// The final `ㅈ`.
const FINAL_J: u32 = 22;
/// The final `ㅌ`.
const FINAL_T: u32 = 25;
/// The final `ㅎ`.
const FINAL_H: u32 = 27;

/// The 28 finals before a vowel, in the order of [`FINALS`]. The consonant
/// starts the syllable of the vowel, so it has its own sound there, as an
/// initial has (표준 발음법 §13). Of two consonants the first stays and the
/// second moves (§14). `ㅎ` is silent (§12.4).
const LINKED: [&str; 28] = [
    "", "g", "kk", "ks", "n", "nj", "n", "d", "r", "lg", "lm", "lb", "ls", "lt", "lp", "r", "m",
    "b", "ps", "s", "ss", "ng", "j", "ch", "k", "t", "p", "",
];

/// One syllable: the indexes of its initial, its vowel, and its final. The
/// final is 0 where the syllable has none.
#[derive(Clone, Copy, Debug)]
pub(super) struct Syllable {
    pub(super) initial: u32,
    pub(super) vowel: u32,
    pub(super) last: u32,
}

impl Syllable {
    /// The syllable of a precomposed block. `None` for any other character.
    pub(super) fn of(scalar: char) -> Option<Self> {
        let (initial, vowel, last) = parts(scalar)?;
        Some(Self {
            initial,
            vowel,
            last,
        })
    }
}

/// The final with the index `last` as it sounds at the end of a word: one
/// of `k n t l m p ng`, or nothing.
fn closing(last: u32) -> &'static str {
    letters(&FINALS, last)
}

/// Whether the final with the index `last` is `ㅎ`, alone or as the second
/// of two.
fn breathed(last: u32) -> bool {
    matches!(last, FINAL_H | FINAL_NH | FINAL_LH)
}

/// The letters at `index` of one of the tables above, or nothing for an
/// index outside it.
fn letters(table: &[&'static str], index: u32) -> &'static str {
    usize::try_from(index)
        .ok()
        .and_then(|index| table.get(index))
        .copied()
        .unwrap_or_default()
}

/// Reads the syllable at the start of `text`: a precomposed block, or an
/// initial and a vowel as letters, each with the final after it if one
/// follows as a letter. Returns the syllable and the text after it.
pub(super) fn first_syllable(text: &str) -> Option<(Syllable, &str)> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    let (initial, vowel, mut last) = match parts(first) {
        Some(parts) => parts,
        None => (initial_index(first)?, vowel_index(scalars.next()?)?, 0),
    };
    let mut rest = scalars.as_str();
    // A final after a block without one belongs to it. Unicode treats the
    // two as the same text as the block with that final.
    if last == 0 {
        if let Some(letter) = scalars.next().and_then(final_index) {
            last = letter;
            rest = scalars.as_str();
        }
    }
    let syllable = Syllable {
        initial,
        vowel,
        last,
    };
    Some((syllable, rest))
}

/// Reads the syllable at the end of `before`, in any of the forms that
/// [`first_syllable`] reads. Returns the syllable and the text before it.
pub(super) fn last_syllable(before: &str) -> Option<(Syllable, &str)> {
    let mut scalars = before.chars();
    let mut previous = scalars.next_back()?;
    // A final as a letter, after a block or after a vowel.
    let letter = final_index(previous);
    if letter.is_some() {
        previous = scalars.next_back()?;
    }
    let (initial, vowel, own) = match parts(previous) {
        Some(parts) => parts,
        None => {
            let vowel = vowel_index(previous)?;
            (initial_index(scalars.next_back()?)?, vowel, 0)
        }
    };
    let last = match letter {
        // A block with a final of its own does not take a second one.
        Some(_) if own != 0 => return None,
        Some(letter) => letter,
        None => own,
    };
    let syllable = Syllable {
        initial,
        vowel,
        last,
    };
    Some((syllable, scalars.as_str()))
}

/// The letters of the final of `syllable` before the syllable `next`, by
/// the Standard Pronunciation. `None` for `next` is the end of the word.
fn coda(syllable: Syllable, next: Option<Syllable>) -> &'static str {
    let plain = closing(syllable.last);
    let Some(next) = next else {
        return plain;
    };
    if syllable.last == 0 {
        return "";
    }
    let palatal = matches!(next.vowel, VOWEL_I | VOWEL_YEO);
    match next.initial {
        INITIAL_NONE => match syllable.last {
            // `ㄷ ㅌ` before `이` and `여` are `j ch` (§17).
            FINAL_D if palatal => "j",
            FINAL_T if palatal => "ch",
            FINAL_LT if palatal => "lch",
            _ => letters(&LINKED, syllable.last),
        },
        // `ㄷ ㅈ ㄵ` and the `ㅎ` after them are `ch`, which the next
        // syllable writes (§12.1, §17).
        INITIAL_H => match syllable.last {
            FINAL_D if palatal => "",
            FINAL_J => "",
            FINAL_NJ => "n",
            _ => plain,
        },
        // A final `ㅎ` is spoken with the `ㄱ ㄷ ㅈ` after it (§12.1), and
        // makes `ㅅ` tense, which is not written (§12.2).
        INITIAL_G | INITIAL_D | INITIAL_J | INITIAL_S if breathed(syllable.last) => {
            match syllable.last {
                FINAL_NH => "n",
                FINAL_LH => "l",
                _ => "",
            }
        }
        // Before a nasal, and before `ㄹ`, which is `n` after them, the
        // stops are nasals (§18, §19). `ㄴ` before `ㄹ` is `l` (§20).
        INITIAL_N | INITIAL_M | INITIAL_R => match plain {
            "k" => "ng",
            "t" => "n",
            "p" => "m",
            "n" if next.initial == INITIAL_R => "l",
            _ => plain,
        },
        _ => plain,
    }
}

/// The letters of the initial of `syllable` after a syllable with the
/// final `previous`, by the Standard Pronunciation. `None` is the start of
/// the word, and 0 a syllable without a final.
fn onset(syllable: Syllable, previous: Option<u32>) -> &'static str {
    let plain = letters(&INITIALS, syllable.initial);
    let Some(previous) = previous.filter(|previous| *previous != 0) else {
        return plain;
    };
    let palatal = matches!(syllable.vowel, VOWEL_I | VOWEL_YEO);
    match syllable.initial {
        // `ll` after `ㄴ` and `ㄹ` (§20), and `n` after every other final
        // (§19).
        INITIAL_R if matches!(closing(previous), "l" | "n") => "l",
        INITIAL_R => "n",
        INITIAL_N if closing(previous) == "l" => "l",
        INITIAL_G if breathed(previous) => "k",
        INITIAL_D if breathed(previous) => "t",
        INITIAL_J if breathed(previous) => "ch",
        INITIAL_H => match previous {
            FINAL_D if palatal => "ch",
            FINAL_J | FINAL_NJ => "ch",
            _ => plain,
        },
        _ => plain,
    }
}

/// Whether `ending` is the syllable `로` and `previous` ends in `ㄴ`. The
/// two are the end of a road such as `신문로` where the word has a
/// syllable before them and none after.
fn road(ending: Syllable, previous: Syllable) -> bool {
    previous.last == FINAL_N
        && (ending.initial, ending.vowel, ending.last) == (INITIAL_R, VOWEL_O, 0)
}

/// The spelling of `syllable` in its word. `previous` is the final of the
/// syllable before it, and `None` at the start of the word, where the
/// spelling gets its capital. `next` is the syllable after it, if any.
pub(super) fn written(
    syllable: Syllable,
    previous: Option<u32>,
    next: Option<Syllable>,
) -> Spelling {
    spelling(
        onset(syllable, previous),
        syllable,
        coda(syllable, next),
        previous.is_none(),
    )
}

/// The spelling of `syllable` on its own, as in the name of a person: no
/// syllable beside it changes a letter. `start` says that it starts its
/// word, where the spelling gets its capital.
pub(super) fn written_alone(syllable: Syllable, start: bool) -> Spelling {
    spelling(onset(syllable, None), syllable, coda(syllable, None), start)
}

/// The letters of one part of a syllable as a word, the first in the lowest
/// byte, and how many they are. No part in the tables of this module has
/// more than three letters: `yae` and `lch` are the longest.
fn packed(part: &str) -> (u64, u32) {
    match *part.as_bytes() {
        [first] => (u64::from(first), 1),
        [first, second] => (u64::from(first) | u64::from(second) << 8, 2),
        [first, second, third] => (
            u64::from(first) | u64::from(second) << 8 | u64::from(third) << 16,
            3,
        ),
        _ => (0, 0),
    }
}

/// Puts the letters of a syllable together as one word, the first in the
/// lowest byte, with a capital first if `capital` is set. Returns the word
/// and the number of letters, which is eight at most: two of an initial,
/// three of a vowel, and three of a final.
///
/// The parts are joined as words and not a letter at a time. Korean text
/// has a syllable for every three bytes, and each one comes here.
fn joined(first: &str, syllable: Syllable, end: &str, capital: bool) -> (u64, usize) {
    let vowel = letters(&VOWELS, syllable.vowel);
    let mut word: u64 = 0;
    let mut count: u32 = 0;
    for part in [first, vowel, end] {
        let (part, length) = packed(part);
        word |= part.wrapping_shl(count.wrapping_mul(8));
        count = count.saturating_add(length);
    }
    // Every letter of the tables is a small one, and a capital differs
    // from it in one bit.
    if capital && count > 0 {
        word &= !0x20;
    }
    (word, usize::try_from(count).unwrap_or_default())
}

/// The spelling of the parts that [`joined`] puts together.
fn spelling(first: &str, syllable: Syllable, end: &str, capital: bool) -> Spelling {
    let (word, count) = joined(first, syllable, end, capital);
    Spelling::new().with_word(word, count)
}

/// What stands beside a block in the text.
enum Beside {
    /// Another block, which is a syllable of the same word.
    Block(Syllable),
    /// A conjoining letter, U+1100 to U+11FF. It can be a part of a
    /// syllable, or the final of the block before it.
    Letter,
    /// Anything else, or the end of the text: the word ends here.
    Other,
}

/// What `scalar` is to the block beside it.
fn beside(scalar: Option<char>) -> Beside {
    match scalar {
        Some('\u{1100}'..='\u{11ff}') => Beside::Letter,
        Some(scalar) => Syllable::of(scalar).map_or(Beside::Other, Beside::Block),
        None => Beside::Other,
    }
}

/// How many syllables [`read_run`] reads at once. Each has eight letters at
/// most, so three fit a [`Spelling`].
const RUN: usize = 3;

/// Reads up to `most` precomposed blocks at the start of `text`, where
/// there are only blocks around them. That is nearly all Korean text, and
/// this is the short way for it: [`read_any`] gives the same spelling for
/// each block, and a test compares the two.
///
/// Falls back to [`read_any`] directly where the first block needs the long
/// way: a letter stands beside it, or it is a part of the ending `로` of a
/// road. Calling [`read_any`] here lets [`read`] and [`read_run`] return by
/// tail call without copying the result. A later block that needs the long
/// way ends what is read here, and is read on its own turn.
fn read_blocks<'text>(
    before: &str,
    text: &'text str,
    alone: bool,
    most: usize,
) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let Some(mut syllable) = scalars.next().and_then(Syllable::of) else {
        return read_any(before, text, alone);
    };
    let mut previous = match beside(before.chars().next_back()) {
        Beside::Block(previous) => Some(previous),
        Beside::Letter => return read_any(before, text, alone),
        Beside::Other => None,
    };
    let mut spelling = Spelling::new();
    let mut rest = text;
    let mut count: usize = 0;
    loop {
        // The text after `syllable`.
        let after = scalars.as_str();
        let next = match beside(scalars.next()) {
            Beside::Block(next) => Some(next),
            Beside::Other => None,
            Beside::Letter => break,
        };
        let (word, length) = if alone {
            joined(
                onset(syllable, None),
                syllable,
                coda(syllable, None),
                previous.is_none(),
            )
        } else {
            let ending = previous.is_some_and(|previous| road(syllable, previous));
            if ending || next.is_some_and(|next| road(next, syllable)) {
                break;
            }
            joined(
                onset(syllable, previous.map(|previous| previous.last)),
                syllable,
                coda(syllable, next),
                previous.is_none(),
            )
        };
        spelling = spelling.with_word(word, length);
        rest = after;
        count = count.saturating_add(1);
        match next {
            Some(next) if count < most => {
                previous = Some(syllable);
                syllable = next;
            }
            _ => break,
        }
    }
    if count == 0 {
        return read_any(before, text, alone);
    }
    Some(Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    })
}

/// Reads the syllable at the start of `text` as a part of its word.
/// `before` is the input up to `text`.
///
/// With `alone` set, the syllable is read on its own, as the standard
/// reads the syllables of a personal name. The word still has one capital,
/// at its start.
///
/// Returns `None` for a letter that makes no syllable with its neighbours,
/// which the tables spell.
pub(super) fn read<'text>(before: &str, text: &'text str, alone: bool) -> Option<Spelled<'text>> {
    read_blocks(before, text, alone, 1)
}

/// [`read`] for the fast loop: up to three syllables of a word at once.
///
/// The loop spends more time on the way to a module and back than a
/// syllable takes to read, and three syllables share that way here. Only
/// the fast loop may read like this. It has no custom rules, and the
/// general loop looks for a rule at every syllable. In the locale `ko` a
/// Han character beside a syllable is read with it.
pub(super) fn read_run<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    read_blocks(before, text, false, RUN)
}

/// [`read`] the long way, for a syllable in any form: a block, or letters
/// that make one, with blocks or letters around it.
///
/// A final that stands as a letter after a block without one is also read
/// here when it starts `text`, as it does after a custom rule that took
/// the block.
pub(super) fn read_any<'text>(
    before: &str,
    text: &'text str,
    alone: bool,
) -> Option<Spelled<'text>> {
    let Some((syllable, rest)) = first_syllable(text) else {
        return stray_final(before, text);
    };
    let spelled = |spelling| Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    };
    let previous = last_syllable(before);
    if alone {
        return Some(spelled(written_alone(syllable, previous.is_none())));
    }
    let next = first_syllable(rest);
    let mut first = onset(syllable, previous.map(|(previous, _)| previous.last));
    let mut end = coda(syllable, next.map(|(next, _)| next));
    // `ㄴ` and `ㄹ` are `nn` and not `ll` in the ending `로` of a word of
    // three syllables or more (표준 발음법 §20, 다만: `횡단로` is `횡단노`).
    // Each of the two syllables finds that out on its turn.
    match (previous, next) {
        (Some((previous, earlier)), None)
            if road(syllable, previous) && last_syllable(earlier).is_some() =>
        {
            first = "n";
        }
        (Some(_), Some((next, after)))
            if road(next, syllable) && first_syllable(after).is_none() =>
        {
            end = "n";
        }
        _ => {}
    }
    Some(spelled(spelling(first, syllable, end, previous.is_none())))
}

/// Reads a final that stands as a letter at the start of `text`, after a
/// block without a final at the end of `before`.
pub(super) fn stray_final<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let last = final_index(scalars.next()?)?;
    let (_, _, 0) = parts(before.chars().next_back()?)? else {
        return None;
    };
    Some(Spelled {
        spelling: Spelling::of(letters(&FINALS, last)),
        shape: Shape::Plain,
        rest: scalars.as_str(),
    })
}

#[rustfmt::skip]
#[path = "generated_hangul.rs"]
mod junctions;

/// Exposes the generated junction tables to tests for exhaustive verification
/// against [`written`].
#[cfg(test)]
pub(super) fn junction_tables() -> (&'static [u64; 1064], &'static [u32; 21], &'static [u32; 28]) {
    (
        &junctions::JUNCTIONS,
        &junctions::VOWEL_WORDS,
        &junctions::FINAL_WORDS,
    )
}

/// The index of the block `로` among the precomposed syllables.
const RO: u32 = 5 * PER_INITIAL + 8 * PER_VOWEL;

/// The index of the precomposed syllable at the start of `bytes`, if there
/// is one.
fn block_index(bytes: &[u8]) -> Option<u32> {
    let [first, second, third] = *bytes.first_chunk::<3>()?;
    // Valid UTF-8 with lead byte 0xE0..=0xEF always holds a three-byte
    // scalar.
    if first & 0xf0 != 0xe0 {
        return None;
    }
    let point = (u32::from(first) & 0x0f) << 12
        | (u32::from(second) & 0x3f) << 6
        | (u32::from(third) & 0x3f);
    let index = point.wrapping_sub(FIRST_SYLLABLE);
    (index < 11_172).then_some(index)
}

/// Stores `word` at `used` in `out`, when eight bytes are free there.
fn store(out: &mut [u8], used: usize, word: u64) -> Option<()> {
    *out.get_mut(used..)?.first_chunk_mut::<8>()? = word.to_le_bytes();
    Some(())
}

/// The initial, the vowel, and the final of the precomposed block `index`.
fn split(index: u32) -> (u32, u32, u32) {
    (
        index / PER_INITIAL,
        (index / PER_VOWEL) % 21,
        index % PER_VOWEL,
    )
}

/// The entry in [`junctions::JUNCTIONS`] for a syllable with `initial` and
/// `vowel` after a syllable with the final `previous`.
pub(super) fn junction_cell(previous: u32, initial: u32, vowel: u32) -> usize {
    let palatal = u32::from(vowel == VOWEL_I || vowel == VOWEL_YEO);
    previous
        .wrapping_mul(38)
        .wrapping_add(initial.wrapping_mul(2))
        .wrapping_add(palatal) as usize
}

/// Reads one or more words of precomposed Hangul blocks at the start of
/// `text` straight into `out`, using the generated junction tables. Returns
/// the bytes written and the text after what was read.
///
/// Stops before a road ending (`ㄴ` + `로`), a conjoining jamo
/// (`U+1100..=U+11FF`), or when fewer than 16 bytes remain in `out`. Carries
/// on across a single ASCII byte between two Hangul words so a Korean
/// sentence is written in one call; only the fast loop, which copies every
/// ASCII byte verbatim, may call this.
///
/// With `han`, for the locale `ko`, it also stops before a syllable that a
/// Han character follows: the two are one word there, which the `hanja`
/// module reads. The caller looks at the character before the first
/// syllable.
pub(super) fn write_run<'text>(
    before: &str,
    text: &'text str,
    out: &mut [u8],
    han: bool,
) -> Option<(usize, &'text str)> {
    let limit = out.len().checked_sub(16)?;
    let mut rest = text;
    let index = block_index(rest.as_bytes())?;
    let (mut initial, mut vowel, mut last) = split(index);
    // The letters before the vowel, and the mask that capitalizes the first
    // letter of a word.
    let (mut junction, mut mask) = match beside(before.chars().next_back()) {
        Beside::Block(previous) => {
            if previous.last == FINAL_N && index == RO {
                return None;
            }
            // The syllable before was already written whole by an earlier
            // call, so only this syllable's onset is left to write.
            let syllable = Syllable {
                initial,
                vowel,
                last,
            };
            let (letters, count) = packed(onset(syllable, Some(previous.last)));
            (letters | u64::from(count) << 56, u64::MAX)
        }
        Beside::Letter => return None,
        Beside::Other => (
            junctions::JUNCTIONS
                .get(junction_cell(0, initial, vowel))
                .copied()?,
            !0x20,
        ),
    };
    let mut used: usize = 0;
    // The final of the last syllable written in the current word, still to be
    // closed when the next syllable is read.
    let mut pending: Option<u32> = None;
    loop {
        let after = rest.get(3..)?;
        let next = block_index(after.as_bytes());
        // Stop for a road ending, a conjoining jamo beside the block, or a
        // full buffer.
        let stop = match next {
            Some(next) => last == FINAL_N && next == RO,
            None => after.chars().next().is_some_and(|beside| {
                matches!(beside, '\u{1100}'..='\u{11ff}') || (han && super::is_han(beside))
            }),
        };
        if stop || used > limit {
            break;
        }
        let sound = junctions::VOWEL_WORDS.get(vowel as usize).copied()?;
        let first = (junction >> 56) as u32;
        let word = (junction | u64::from(sound).wrapping_shl(first.wrapping_mul(8))) & mask;
        store(out, used, word)?;
        used = used.wrapping_add(first.wrapping_add(sound >> 24) as usize);
        rest = after;
        let Some(next) = next else {
            // The word ends, so close its last syllable.
            let end = junctions::FINAL_WORDS.get(last as usize).copied()?;
            store(out, used, u64::from(end))?;
            used = used.wrapping_add((end >> 24) as usize);
            // Carry on across one ASCII byte directly into the next Hangul
            // word, when there is room.
            let Some((&between, word)) = rest.as_bytes().split_first() else {
                return Some((used, rest));
            };
            let follower = block_index(word);
            let (Some(follower), true, true) = (follower, between.is_ascii(), used < limit) else {
                return Some((used, rest));
            };
            store(out, used, u64::from(between))?;
            used = used.wrapping_add(1);
            rest = rest.get(1..)?;
            pending = None;
            (initial, vowel, last) = split(follower);
            junction = junctions::JUNCTIONS
                .get(junction_cell(0, initial, vowel))
                .copied()?;
            mask = !0x20;
            continue;
        };
        pending = Some(last);
        let previous = last;
        (initial, vowel, last) = split(next);
        junction = junctions::JUNCTIONS
            .get(junction_cell(previous, initial, vowel))
            .copied()?;
        mask = u64::MAX;
    }
    // The block at `rest` goes the long way. If a syllable of the current word
    // is still open, close it as it sounds before that block.
    match pending {
        Some(last_final) => {
            let previous = Syllable {
                initial: 0,
                vowel: 0,
                last: last_final,
            };
            let next = Syllable {
                initial,
                vowel,
                last,
            };
            let (end, count) = packed(coda(previous, Some(next)));
            store(out, used, end)?;
            Some((used.wrapping_add(count as usize), rest))
        }
        None if used > 0 => Some((used, rest)),
        None => None,
    }
}
