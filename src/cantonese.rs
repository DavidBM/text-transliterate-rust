//! Han characters in Cantonese, as the Hong Kong government spells names.
//!
//! In Hong Kong a name is written in Latin letters by its Cantonese sound:
//! `陳` is `Chan`, where the Mandarin of the tables is `Chen`. The spelling is
//! the one the Immigration Department puts on an identity card and the Lands
//! Department on a street sign. Linguists call it the Hong Kong Government
//! Cantonese Romanisation. The government has never published its rules.
//!
//! This module reads one Han character at a time, in the locales `zh-HK` and
//! `yue`:
//!
//! | Step | Example | Source |
//! | --- | --- | --- |
//! | The character's Cantonese reading | `張` is `zoeng1` | Unihan 18.0.0, the field kCantonese: one reading for a character, "the most customary" one. A simplified character without one is read as its traditional form, and a compatibility character as the character it copies |
//! | The reading without its tone | `zoeng` | the government writes no tones |
//! | The government's spelling of that sound | `Cheung` | see below |
//!
//! The spellings that the government uses for each sound are those of its
//! code book of 1971 (Three Way Chinese Commercial/Telegraphic Code Book),
//! as listed by Kataoka Shin, “香港政府粵語拼音”：一個亂中有序的系統, Newsletter
//! of Chinese Language 93(1), 2014, The Chinese University of Hong Kong,
//! <https://www.cuhk.edu.hk/ics/clrc/crcl_93_1/kataoka.pdf>. For many sounds
//! the book has two or three: `ch` and `ts`, `s` and `sh`, `u` and `oo`.
//! Where it does, the spelling here is the one most frequent for that
//! syllable among 9,744 people in lists that the government publishes with
//! names in both languages (honours, Justices of the Peace, District
//! Councils), and after that in its street names. `tools/hk_counts.py` names
//! the lists and counts them, and `tools/cantonese.py` chooses.
//!
//! | Sound (Jyutping) | Spelling | Example |
//! | --- | --- | --- |
//! | `b d g` and `p t k` | `p t k`: the puff of breath is not written | `鄧` `dang` `Tang`, `譚` `taam` `Tam` |
//! | `gw kw` | `kw` | `郭` `gwok` `Kwok`, `關` `gwaan` `Kwan` |
//! | `z c` | `ch`, and `ts` in some syllables | `陳` `can` `Chan`, `張` `zoeng` `Cheung`, `謝` `ze` `Tse`, `曾` `zang` `Tsang`, `徐` `ceoi` `Tsui` |
//! | `s` | `s`, and `sh` in some syllables | `蘇` `sou` `So`, `石` `sek` `Shek`, `成` `sing` `Shing` |
//! | `j` | `y` | `楊` `joeng` `Yeung`, `葉` `jip` `Yip` |
//! | `aa` and `a` | both `a` | `譚` `taam` `Tam`, `林` `lam` `Lam` |
//! | `oe` `eo` | `eu` and `u` | `梁` `loeng` `Leung`, `孫` `syun` `Suen`, `秦` `ceon` `Chun` |
//! | `eoi` | `ui` | `徐` `Tsui`, `許` `Hui`, `呂` `Lui` |
//! | `ou` | `o` | `盧` `lou` `Lo`, `高` `gou` `Ko` |
//! | `yu` | `u`, `ue` before `n t` | `朱` `zyu` `Chu`, `袁` `jyun` `Yuen` |
//! | `i` after `z c s` | `Chi`, and `Sze` for `si` | `志` `Chi`, `施` `Sze` |
//! | `ng` `m` | `Ng` `M` | `吳` `Ng` |
//!
//! The spelling has a capital at the start of each syllable, as the tables
//! write Mandarin: `陳大文` is `ChanTaiMan`.
//!
//! What this module does not do:
//!
//! - It does not know the word. A character with two Cantonese readings gets
//!   its most customary one: `行` is `Hang` and never `Hong`.
//! - A family name with a reading of its own has the common reading here:
//!   `區` is `Kui`, as in `地區`, and the family name is `Au`. [`family_name`]
//!   holds those names, for the name API.
//! - The government's spelling goes with the character, by the sound it had
//!   in the nineteenth century: `石` is `Shek` and `錫` is `Sik`, and both are
//!   `sek` today. This module spells by today's sound, so both are `Shek`.
//!   [`alternatives`] gives the other spellings in use for the sound.
//! - A person may spell a name in any way. `李` is `Lee` for two people in
//!   three and `Li` for the third.
//! - It does not write a hyphen or a space: `Tai-man` is the caller's choice.
//! - A character without a Cantonese reading in Unihan is not read. `read`
//!   returns `None`, and the caller decides what stands for it.
//! - Macau spells Cantonese in the Portuguese way (`Chan`, but `Ieong` for
//!   `楊` and `Leong` for `梁`), which is not covered.
//!
//! The table is `src/generated/cantonese.bin`, 60 kilobytes (59,581 bytes) for 30,944
//! characters: ten bits for each character of the two large blocks, four
//! bytes for each character elsewhere, and each spelling once. Its
//! layout is described in `tools/cantonese.py`, which builds it. A table that
//! is cut short or damaged reads as "no reading" and never as a panic.

use super::{Spelled, Spelling};
use crate::engine::context::Shape;

/// The table: for each Han character the number of a spelling, and the
/// spellings once.
static TABLE: &[u8] = include_bytes!("generated/cantonese.bin");

/// The first four bytes of a table.
const MAGIC: &[u8] = b"YUE1";
/// Where the list of blocks starts, and the size of one block's entry.
const BLOCKS_AT: usize = 20;
const BLOCK_SIZE: usize = 16;
/// The most blocks a table has. A damaged count cannot make a search long.
const MOST_BLOCKS: usize = 16;

/// Reads the Han character at the start of `text` in Cantonese. Returns
/// `None` for a character that is not a Han character or has no Cantonese
/// reading. `before` is not used: a character is read on its own.
pub(super) fn read<'text>(_before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    Some(Spelled {
        spelling: Spelling::of(spelling(first)?),
        shape: Shape::Plain,
        rest: scalars.as_str(),
    })
}

/// The government's usual spelling of `scalar` in Cantonese, with a capital:
/// `Cheung` for `張`.
pub(super) fn spelling(scalar: char) -> Option<&'static str> {
    spelling_in(TABLE, scalar)
}

/// The other spellings in use for the sound of `scalar`, the most frequent
/// first: `Cheong` for `昌`, whose usual spelling is `Cheung`. Most sounds
/// have none. The name API can offer them as variants of a name.
pub(super) fn alternatives(scalar: char) -> Alternatives {
    alternatives_in(TABLE, scalar)
}

/// The spelling of a family name of Hong Kong that is read in its own way,
/// where the character has another reading in most words, and the number of
/// characters of the name. `text` starts with the family name.
///
/// | Name | Common reading | As a family name |
/// | --- | --- | --- |
/// | `區` `区` | `keoi`, `Kui` | `au`, `Au` |
/// | `單` `单` | `daan`, `Tan` | `sin`, `Sin` |
/// | `翟` | `dik`, `Tik` | `zaak`, `Chak` |
/// | `易` | `ji`, `Yee` | `jik`, `Yick` |
/// | `仇` | `sau`, `Sau` | `kau`, `Kau` |
///
/// The readings are those that 商務新字典 (2003) pairs with the Mandarin
/// reading of the family name (Unihan, kSMSZD2003Readings). All but `仇`
/// are also the usual spelling of at least four people of that name in the
/// government's lists. `覃` is left out: the dictionary has `cam` for the
/// family name, four people in the lists write `Chum`, and others `Tam`.
pub(super) fn family_name(text: &str) -> Option<(&'static str, usize)> {
    let spelling = match text.chars().next()? {
        '區' | '区' => "Au",
        '單' | '单' => "Sin",
        '翟' => "Chak",
        '易' => "Yick",
        '仇' => "Kau",
        _ => return None,
    };
    Some((spelling, 1))
}

/// The spellings of [`alternatives`], one after another.
#[derive(Clone, Debug)]
pub(super) struct Alternatives {
    /// The spellings not yet given, with a comma between them.
    rest: &'static [u8],
}

impl Iterator for Alternatives {
    type Item = &'static str;

    fn next(&mut self) -> Option<&'static str> {
        if self.rest.is_empty() {
            return None;
        }
        let mut pieces = self.rest.splitn(2, |byte| *byte == b',');
        let first = pieces.next().unwrap_or_default();
        self.rest = pieces.next().unwrap_or_default();
        core::str::from_utf8(first).ok()
    }
}

/// The usual spelling of `scalar` in `table`.
fn spelling_in(table: &[u8], scalar: char) -> Option<&str> {
    let entry = entry(table, scalar)?;
    let usual = entry.split(|byte| *byte == b',').next()?;
    core::str::from_utf8(usual).ok()
}

/// The alternatives of `scalar` in `table`.
fn alternatives_in(table: &'static [u8], scalar: char) -> Alternatives {
    let rest = entry(table, scalar)
        .and_then(|entry| {
            let comma = entry.iter().position(|byte| *byte == b',')?;
            entry.get(comma.checked_add(1)?..)
        })
        .unwrap_or_default();
    Alternatives { rest }
}

/// The two bytes of `table` at `at` as a number.
fn u16_at(table: &[u8], at: usize) -> Option<usize> {
    let bytes = table.get(at..at.checked_add(2)?)?;
    Some(usize::from(u16::from_le_bytes(bytes.try_into().ok()?)))
}

/// The four bytes of `table` at `at` as a number.
fn u32_at(table: &[u8], at: usize) -> Option<usize> {
    let bytes = table.get(at..at.checked_add(4)?)?;
    usize::try_from(u32::from_le_bytes(bytes.try_into().ok()?)).ok()
}

/// The entry of `scalar` in `table`: its usual spelling, and its
/// alternatives after commas. `None` for a character without a reading, and
/// for a table that is not whole: every step checks what it reads.
fn entry(table: &[u8], scalar: char) -> Option<&[u8]> {
    if table.get(..4)? != MAGIC || u32_at(table, 4)? != table.len() {
        return None;
    }
    let spellings = u16_at(table, 8)?;
    let blocks = u16_at(table, 10)?.min(MOST_BLOCKS);
    let offsets = u32_at(table, 12)?;
    let text = u32_at(table, 16)?;
    let code = usize::try_from(u32::from(scalar)).ok()?;
    let index = (0..blocks).find_map(|block| index_in_block(table, block, code))?;
    if index == 0 || index > spellings {
        return None;
    }
    let slot = offsets.checked_add(index.checked_mul(2)?)?;
    let start = text.checked_add(u16_at(table, slot.checked_sub(2)?)?)?;
    let end = text.checked_add(u16_at(table, slot)?)?;
    let entry = table.get(start..end)?;
    let letters = entry
        .iter()
        .all(|byte| byte.is_ascii_alphabetic() || *byte == b',');
    (letters && entry.first().is_some_and(u8::is_ascii_uppercase)).then_some(entry)
}

/// The number of the spelling that block `block` of `table` holds for the
/// code point `code`. `None` where the block does not cover the code point.
/// A zero is a character without a reading.
fn index_in_block(table: &[u8], block: usize, code: usize) -> Option<usize> {
    let at = BLOCKS_AT.checked_add(block.checked_mul(BLOCK_SIZE)?)?;
    let first = u32_at(table, at)?;
    let count = u32_at(table, at.checked_add(4)?)?;
    let data = u32_at(table, at.checked_add(8)?)?;
    let kind = u32_at(table, at.checked_add(12)?)?;
    let position = code.checked_sub(first)?;
    match kind {
        // A run of characters with ten bits each. Ten bits that start at an
        // even bit of a byte end within the next byte.
        0 if position < count => {
            let bit = position.checked_mul(10)?;
            let pair = u16_at(table, data.checked_add(bit.checked_div(8)?)?)?;
            let shift = u32::try_from(bit.checked_rem(8)?).ok()?;
            Some(pair.checked_shr(shift)? & 0x3ff)
        }
        // Single characters in order: the distance from the first code point
        // and the number, two bytes each. The search halves the range, so a
        // damaged count ends it after 32 steps at most.
        1 => {
            let (mut low, mut high) = (0, count);
            while low < high {
                let middle = low.checked_add(high.checked_sub(low)?.checked_div(2)?)?;
                let entry = data.checked_add(middle.checked_mul(4)?)?;
                match u16_at(table, entry)?.cmp(&position) {
                    core::cmp::Ordering::Less => low = middle.checked_add(1)?,
                    core::cmp::Ordering::Greater => high = middle,
                    core::cmp::Ordering::Equal => return u16_at(table, entry.checked_add(2)?),
                }
            }
            None
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{alternatives, entry, family_name, spelling, spelling_in, TABLE};

    #[test]
    fn the_names_of_the_task_are_spelled_as_in_hong_kong() {
        assert_eq!(spelling('陳'), Some("Chan"));
        assert_eq!(spelling('黃'), Some("Wong"));
        assert_eq!(spelling('劉'), Some("Lau"));
        assert_eq!(spelling('梁'), Some("Leung"));
        assert_eq!(spelling('吳'), Some("Ng"));
        assert_eq!(spelling('林'), Some("Lam"));
    }

    #[test]
    fn a_simplified_character_is_read_like_its_traditional_form() {
        assert_eq!(spelling('陈'), Some("Chan"));
        assert_eq!(spelling('刘'), Some("Lau"));
        assert_eq!(spelling('张'), Some("Cheung"));
    }

    #[test]
    fn a_character_outside_the_two_runs_is_found() {
        // U+20001 is read `cat`, U+2F9D4 `gun`, U+32054 `lai`, and the
        // compatibility characters U+F928 `long` and U+FA17 `jik`.
        assert_eq!(spelling('\u{20001}'), Some("Chat"));
        assert_eq!(spelling('\u{2f9d4}'), Some("Koon"));
        assert_eq!(spelling('\u{32054}'), Some("Lai"));
        assert_eq!(spelling('\u{f928}'), Some("Long"));
        assert_eq!(spelling('\u{fa17}'), Some("Yick"));
        // A compatibility character is read as the character it copies.
        assert_eq!(spelling('\u{f900}'), spelling('豈'));
        assert_eq!(spelling('\u{f9e1}'), Some("Lee"));
        assert_eq!(spelling('\u{2f800}'), spelling('丽'));
        // A character without a Cantonese reading.
        assert_eq!(spelling('\u{20bb7}'), None);
    }

    #[test]
    fn a_character_that_is_not_han_has_no_spelling() {
        assert_eq!(spelling('a'), None);
        assert_eq!(spelling('あ'), None);
        assert_eq!(spelling('\u{10ffff}'), None);
        assert_eq!(alternatives('a').next(), None);
    }

    #[test]
    fn the_other_spellings_of_a_sound_are_kept() {
        let mut others = alternatives('昌');
        assert_eq!(spelling('昌'), Some("Cheung"));
        assert_eq!(others.next(), Some("Cheong"));
        assert_eq!(others.next(), None);
        assert_eq!(alternatives('陳').next(), None);
        assert!(alternatives('蔡').any(|other| other == "Tsoi"));
    }

    #[test]
    fn a_family_name_with_its_own_reading() {
        assert_eq!(spelling('區'), Some("Kui"));
        assert_eq!(family_name("區家麟"), Some(("Au", 1)));
        assert_eq!(family_name("单"), Some(("Sin", 1)));
        assert_eq!(family_name("陳"), None);
        assert_eq!(family_name(""), None);
    }

    /// A table that is cut short has no reading for any character, and a
    /// table with a wrong byte gives letters or nothing. Neither panics.
    #[test]
    fn a_damaged_table_reads_as_no_reading() {
        extern crate alloc;
        use alloc::vec::Vec;
        let characters = ['陳', '一', '\u{3400}', '\u{9fff}', '\u{20bb7}', '\u{323af}'];
        for length in [
            0,
            3,
            4,
            19,
            20,
            100,
            8000,
            40000,
            TABLE.len().saturating_sub(1),
        ] {
            let cut: Vec<u8> = TABLE.iter().copied().take(length).collect();
            for scalar in characters {
                assert_eq!(spelling_in(&cut, scalar), None);
            }
        }
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut damaged: Vec<u8> = TABLE.to_vec();
        for round in 0..20_000_usize {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            // The first hundred bytes in turn, and then bytes anywhere.
            let at = if round < 100 {
                round
            } else {
                usize::try_from(state % TABLE.len() as u64).unwrap_or(0)
            };
            let before = damaged.get(at).copied().unwrap_or(0);
            if let Some(byte) = damaged.get_mut(at) {
                *byte = before.wrapping_add(1).wrapping_mul(31);
            }
            for scalar in characters {
                if let Some(found) = entry(&damaged, scalar) {
                    assert!(found
                        .iter()
                        .all(|byte| byte.is_ascii_alphabetic() || *byte == b','));
                }
            }
            if let Some(byte) = damaged.get_mut(at) {
                *byte = before;
            }
        }
        assert_eq!(damaged, TABLE);
    }
}
