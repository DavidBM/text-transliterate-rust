//! Han characters as Korean reads them (hanja), for the locale `ko`.
//!
//! The tables give a Han character its reading in Mandarin: `李` is `Li`.
//! A Korean reads the same character in Korean, as one Hangul syllable:
//! `李` is `이`. This module finds that syllable, and `hangul.rs` spells it
//! by the Revised Romanization: `I`.
//!
//! The readings come from the field kHangul of the Unicode Han database
//! (Unihan 18.0.0, <https://www.unicode.org/reports/tr38/#kHangul>), which
//! holds the readings of the Korean character sets KS X 1001 and KS X 1002,
//! of the 1,800 characters taught in schools, and of the characters allowed
//! in personal names. `hanja.py` builds the table from it, and says how it
//! chooses one reading where a character has several.
//!
//! The table holds the reading that a character has inside a word. At the
//! start of a word Korean changes some sounds, by the initial sound rule
//! (두음법칙) of the Korean orthography (한글 맞춤법, notice 2017-12 of the
//! Ministry of Culture, Sports and Tourism, 28 March 2017, first issued as
//! notice 88-1 of the Ministry of Education in 1988, §10 to §12,
//! <https://korean.go.kr/kornorms/regltn/regltnView.do?regltn_code=0001>):
//!
//! | Hanja | Hangul | Latin | Rule |
//! | --- | --- | --- | --- |
//! | `朴敏洙` | `박민수` | `Bangminsu` | one character, one syllable. The syllables of a word are spelled as they sound together (the `hangul` module); the name API reads a name a syllable at a time, `Bakminsu` |
//! | `女子` | `여자` | `Yeoja` | §10: `녀 뇨 뉴 니` are `여 요 유 이` at the start of a word |
//! | `男女` | `남녀` | `Namnyeo` | and keep their sound inside one |
//! | `李` `柳` `林` | `이` `유` `임` | `I` `Yu` `Im` | §11: `랴 려 례 료 류 리` are `야 여 예 요 유 이` at the start |
//! | `盧` `羅` `來日` | `노` `나` `내일` | `No` `Na` `Naeil` | §12: `라 래 로 뢰 루 르` are `나 내 노 뇌 누 느` at the start |
//! | `羅列` `比率` | `나열` `비율` | `Nayeol` `Biyul` | §11: `렬` and `률` are `열` and `율` after a vowel or `ㄴ` |
//! | `金敏俊` | `김민준` | `Gimminjun` | `金` is `김` at the start of a word, as the family name is |
//! | `李金姬` | `이금희` | `Igeumhui` | and `금` inside one |
//! | `年々` | `연년` | `Yeonnyeon` | `々` repeats the character before it |
//!
//! A word starts at the start of the text, and after any character that is
//! neither a Han character nor Hangul.
//!
//! `金` and `沈` have a reading of their own as a family name: `김` and
//! `심`, where the words have `금` and `침`. Hanja are written today mostly
//! in names, and a Korean name starts with the family name, so the start
//! of a word takes the family-name reading. One Korean in five is a `김`.
//!
//! What this module does not do:
//!
//! - It does not know words. `金融` (finance) is `금융` and comes out as
//!   `Gimyung`, and `沈默` (silence) is `침묵` and comes out as `Simmuk`.
//!   A character with two readings always has the one in the table: `樂` is
//!   `락`, so `音樂` (`음악`, music) comes out as `Eumnak`.
//! - It does not know where a family name ends. Korean applies the initial
//!   sound rule to a given name too: `李龍洙` is `이용수`. Here the name is
//!   one word, and comes out as `Iryongsu`. Convert the two parts of a name
//!   one at a time to get `I` and `Yongsu`.
//! - It does not know the names that keep their old sound. Some families
//!   write `柳` as `류` and `羅` as `라`, and the orthography allows it
//!   (§11, note 2, for names such as `申砬` `신립`). Here they are `Yu`
//!   and `Na`.
//! - It does not know the words that the rule leaves alone at the start: a
//!   counting word such as `年` in `十年` (`십 년`) or `里` (`몇 리`).
//! - It does not know where a word starts inside a compound. `新女性` is
//!   `신여성`, because `女性` is a word of its own, and comes out as
//!   `Sinnyeoseong`. A number is read digit by digit in Korean, so
//!   `六十六` is `육십육`, and comes out as `Yuksimnyuk`.
//! - A Han character without a Korean reading in the database has no
//!   spelling: the simplified characters of China and most characters that
//!   only Japan uses.

use super::han::is_ideograph;
use super::hangul;
use super::Spelled;
use crate::engine::context::Shape;

/// The table of readings that `hanja.py` builds. Its format is described
/// there, and in [`lookup`].
const TABLE: &[u8] = include_bytes!("generated/hanja_ko.readings");

/// The version of the table's format that this code reads.
const FORMAT_VERSION: u8 = 1;

/// The bytes before the list of pages: the letters `HJ`, the version, a
/// zero, and three numbers.
const HEADER: usize = 10;

/// How many precomposed Hangul syllables there are. A reading is the index
/// of one.
const SYLLABLES: u32 = 11_172;

/// The index of the initial consonant `ㄴ`.
const NIEUN: u32 = 2;
/// The index of the initial consonant `ㄹ`.
const RIEUL: u32 = 5;
/// The index of the initial `ㅇ`, which has no sound.
const IEUNG: u32 = 11;

/// The index of the vowel `ㅏ`. This and the eleven after it are the
/// vowels that the initial sound rule names.
const A: u32 = 0;
/// The index of the vowel `ㅐ`.
const AE: u32 = 1;
/// The index of the vowel `ㅑ`.
const YA: u32 = 2;
/// The index of the vowel `ㅕ`.
const YEO: u32 = 6;
/// The index of the vowel `ㅖ`.
const YE: u32 = 7;
/// The index of the vowel `ㅗ`.
const O: u32 = 8;
/// The index of the vowel `ㅚ`.
const OE: u32 = 11;
/// The index of the vowel `ㅛ`.
const YO: u32 = 12;
/// The index of the vowel `ㅜ`.
const U: u32 = 13;
/// The index of the vowel `ㅠ`.
const YU: u32 = 17;
/// The index of the vowel `ㅡ`.
const EU: u32 = 18;
/// The index of the vowel `ㅣ`.
const I: u32 = 20;

/// The index of a syllable's final when it has none.
const NO_FINAL: u32 = 0;
/// The index of the final `ㄴ`.
const FINAL_NIEUN: u32 = 4;
/// The index of the final `ㄹ`.
const FINAL_RIEUL: u32 = 8;

/// Whether `scalar` is an iteration mark, which stands for the Han
/// character before it.
pub(super) fn is_iteration_mark(scalar: char) -> bool {
    matches!(scalar, '々' | '〻')
}

/// The number in the two bytes of `table` at `offset`, low byte first.
fn number(table: &[u8], offset: usize) -> Option<usize> {
    let low = *table.get(offset)?;
    let high = *table.get(offset.checked_add(1)?)?;
    Some(usize::from(u16::from_le_bytes([low, high])))
}

/// How many bits are set in `bytes`.
fn bits(bytes: &[u8]) -> usize {
    bytes.iter().fold(0, |count: usize, byte| {
        count.saturating_add(byte.count_ones() as usize)
    })
}

/// Searches the `count` sorted records of `table` that start at `start`
/// and are `size` bytes each, for the one whose `key` is `wanted`. Returns
/// its number.
///
/// Each pass halves the range, and a table holds fewer than 65,536
/// records, so the loop ends after 16 passes.
fn search(
    table: &[u8],
    start: usize,
    size: usize,
    count: usize,
    wanted: u32,
    key: impl Fn(&[u8]) -> Option<u32>,
) -> Option<usize> {
    let (mut low, mut high) = (0usize, count);
    while low < high {
        let middle = low.checked_add(high.checked_sub(low)?.checked_div(2)?)?;
        let offset = start.checked_add(middle.checked_mul(size)?)?;
        let found = key(table.get(offset..offset.checked_add(size)?)?)?;
        match found.cmp(&wanted) {
            core::cmp::Ordering::Equal => return Some(middle),
            core::cmp::Ordering::Less => low = middle.checked_add(1)?,
            core::cmp::Ordering::Greater => high = middle,
        }
    }
    None
}

/// The reading of `scalar` in `table`: a Hangul syllable.
///
/// The table is a header and four lists:
///
/// | Bytes | Contents |
/// | --- | --- |
/// | 10 | `HJ`, the version, a zero, and the numbers P, S, and R |
/// | 4·P | the pages, sorted: the page (code point / 256) and the index of its first reading |
/// | 32·P | one bitmap per page: which of its 256 code points have a reading |
/// | 3·S | single code points, sorted, for the pages with few characters |
/// | 2·R | the readings, as indexes of syllables: those of the pages, then those of the single code points |
///
/// A character of a page finds its reading by counting the bits of the
/// bitmap that stand before its own.
///
/// Nothing here trusts the table. A table that is cut short, or whose
/// numbers do not agree with its length, has no readings at all, and a
/// reading that is not a syllable is no reading.
pub(super) fn lookup(table: &[u8], scalar: char) -> Option<char> {
    let code = u32::from(scalar);
    let [b'H', b'J', FORMAT_VERSION, 0] = *table.get(..4)? else {
        return None;
    };
    let pages = number(table, 4)?;
    let singles = number(table, 6)?;
    let readings = number(table, 8)?;
    let bitmaps = HEADER.checked_add(pages.checked_mul(4)?)?;
    let entries = bitmaps.checked_add(pages.checked_mul(32)?)?;
    let values = entries.checked_add(singles.checked_mul(3)?)?;
    if table.len() != values.checked_add(readings.checked_mul(2)?)? {
        return None;
    }
    let page = code.checked_shr(8)?;
    let found = search(table, HEADER, 4, pages, page, |record| {
        Some(u32::from(u16::from_le_bytes([
            *record.first()?,
            *record.get(1)?,
        ])))
    });
    let index = match found {
        Some(found) => {
            let first = number(
                table,
                HEADER.checked_add(found.checked_mul(4)?)?.checked_add(2)?,
            )?;
            let start = bitmaps.checked_add(found.checked_mul(32)?)?;
            let bitmap = table.get(start..start.checked_add(32)?)?;
            let low = usize::try_from(code & 0xff).ok()?;
            let byte = low.checked_div(8)?;
            let mask = 1u8.checked_shl(u32::try_from(low.checked_rem(8)?).ok()?)?;
            let own = *bitmap.get(byte)?;
            if own & mask == 0 {
                return None;
            }
            // The bits before the character's own: whole bytes, and the
            // lower bits of its own byte.
            let before = bits(bitmap.get(..byte)?)
                .saturating_add((own & mask.checked_sub(1)?).count_ones() as usize);
            first.checked_add(before)?
        }
        None => {
            let found = search(table, entries, 3, singles, code, |record| {
                Some(u32::from_le_bytes([
                    *record.first()?,
                    *record.get(1)?,
                    *record.get(2)?,
                    0,
                ]))
            })?;
            readings.checked_sub(singles)?.checked_add(found)?
        }
    };
    if index >= readings {
        return None;
    }
    let reading = u32::try_from(number(table, values.checked_add(index.checked_mul(2)?)?)?).ok()?;
    if reading >= SYLLABLES {
        return None;
    }
    char::from_u32(u32::from('가').checked_add(reading)?)
}

/// The Korean reading of a Han character, as the Hangul syllable it has
/// inside a word: `李` is `리`, `女` is `녀`, `金` is `금`. `None` for a
/// character that has no Korean reading in the database.
pub(super) fn reading(scalar: char) -> Option<char> {
    lookup(TABLE, scalar)
}

/// The initial sound rule (두음법칙): what a Sino-Korean syllable becomes
/// at the start of a word. Any other syllable stays as it is.
///
/// - §10: `녀 뇨 뉴 니` become `여 요 유 이`. `女` `녀` is `여`.
/// - §11: `랴 려 례 료 류 리` become `야 여 예 요 유 이`. `李` `리` is `이`.
/// - §12: `라 래 로 뢰 루 르` become `나 내 노 뇌 누 느`. `盧` `로` is `노`.
///
/// The rule names the initial and the vowel. The final does not matter:
/// `林` `림` is `임`, and `年` `년` is `연`.
pub(super) fn initial_sound(syllable: char) -> char {
    let Some((initial, vowel, last)) = hangul::parts(syllable) else {
        return syllable;
    };
    let changed = match (initial, vowel) {
        (NIEUN, YEO | YO | YU | I) | (RIEUL, YA | YEO | YE | YO | YU | I) => IEUNG,
        (RIEUL, A | AE | O | OE | U | EU) => NIEUN,
        _ => return syllable,
    };
    hangul::compose(changed, vowel, last).unwrap_or(syllable)
}

/// The reading of a Han character at the start of a word, as a Hangul
/// syllable: [`reading`] with the initial sound rule. `女` is `여`, and `金`
/// is `금`.
///
/// This is the reading of the first character of a given name: Korean
/// treats the given name as a word, so `李龍洙` is `이` and `용수`.
pub(super) fn word_start(scalar: char) -> Option<char> {
    reading(scalar).map(initial_sound)
}

/// The reading of a Han character that starts a family name, as a Hangul
/// syllable: `金` is `김`, `李` is `이`, `柳` is `유`.
///
/// Two family names have a reading that no word has: `金` is `김` (`금` in
/// words) and `沈` is `심` (`침` in words). Every other is read as at the
/// start of any word. The second character of a family name of two, such
/// as `南宮`, is [`reading`].
///
/// The name API calls this for the family name, and [`word_start`] for the
/// given name. [`read`] calls it at the start of every word, for the
/// reason that the module comment gives.
pub(super) fn family_name(scalar: char) -> Option<char> {
    match scalar {
        '金' => Some('김'),
        '沈' => Some('심'),
        _ => word_start(scalar),
    }
}

/// The reading of a character inside a word, after a syllable whose final
/// is `previous_final`: `렬` and `률` are `열` and `율` after a vowel or `ㄴ`
/// (§11: `羅列` is `나열`, `分裂` is `분열`, `比率` is `비율`). After any
/// other final they keep their sound: `合格率` is `합격률`.
fn inside(reading: char, previous_final: Option<u32>) -> char {
    match (hangul::parts(reading), previous_final) {
        (Some((RIEUL, vowel @ (YEO | YU), FINAL_RIEUL)), Some(NO_FINAL | FINAL_NIEUN)) => {
            hangul::compose(IEUNG, vowel, FINAL_RIEUL).unwrap_or(reading)
        }
        _ => reading,
    }
}

/// The last character of `before`, if the text after it goes on in the
/// same word: a Han character, an iteration mark, or Hangul. A variation
/// selector after it, which picks the shape of a Han character, is passed
/// over.
fn previous(before: &str) -> Option<char> {
    let mut scalars = before.chars().rev();
    let last = scalars.next()?;
    let last = match last {
        '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}' => scalars.next()?,
        _ => last,
    };
    (is_ideograph(last) || is_iteration_mark(last) || hangul::is_hangul(last)).then_some(last)
}

/// The Hangul syllable of the Han character or the iteration mark at the
/// start of `text`, by its place in the word. `before` is the input up to
/// `text`.
///
/// Returns `None` for a character without a Korean reading, and for an
/// iteration mark with no such character in front of it.
fn syllable_at(before: &str, text: &str) -> Option<char> {
    let first = text.chars().next()?;
    Some(match previous(before) {
        // The mark repeats a character, so it is never the start of a word.
        Some(repeated) if is_iteration_mark(first) => reading(repeated)?,
        None if is_iteration_mark(first) => return None,
        None => family_name(first)?,
        Some(previous) if is_ideograph(previous) => {
            let last = reading(previous)
                .and_then(hangul::parts)
                .map(|(_, _, last)| last);
            inside(reading(first)?, last)
        }
        Some(_) => inside(reading(first)?, hangul::final_before(before)),
    })
}

/// The final of the syllable that ends `before`, which is Hangul or a Han
/// character: 0 for a syllable without one. `None` where no syllable of
/// the same word stands there.
fn final_behind(before: &str) -> Option<u32> {
    match previous(before) {
        Some(previous) if is_ideograph(previous) => {
            let (_, _, last) = hangul::parts(reading(previous)?)?;
            Some(last)
        }
        Some(_) => hangul::last_syllable(before).map(|(syllable, _)| syllable.last),
        None => None,
    }
}

/// The syllable at the start of `rest`, which is Hangul or a Han
/// character, after a syllable with the final `last`. `None` where the
/// word ends.
fn syllable_ahead(rest: &str, last: u32) -> Option<hangul::Syllable> {
    if let Some((syllable, _)) = hangul::first_syllable(rest) {
        return Some(syllable);
    }
    let next = rest.chars().next().filter(|next| is_ideograph(*next))?;
    hangul::Syllable::of(inside(reading(next)?, Some(last)))
}

/// Reads the Han character or the iteration mark at the start of `text`
/// in Korean, as a part of its word. `before` is the input up to `text`.
///
/// With `alone` set, the character is read on its own, as the standard
/// reads the syllables of a personal name. The word still has one capital,
/// at its start.
///
/// Returns `None` for a character without a Korean reading, and for an
/// iteration mark with no such character in front of it.
pub(super) fn read<'text>(before: &str, text: &'text str, alone: bool) -> Option<Spelled<'text>> {
    let syllable = hangul::Syllable::of(syllable_at(before, text)?)?;
    let mut scalars = text.chars();
    scalars.next()?;
    let rest = scalars.as_str();
    let spelling = if alone {
        hangul::written_alone(syllable, final_behind(before).is_none())
    } else {
        hangul::written(
            syllable,
            final_behind(before),
            syllable_ahead(rest, syllable.last),
        )
    };
    Some(Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    })
}

/// Reads the Hangul syllable at the start of `text` in the locale `ko`,
/// where a Han character beside it is a syllable of the same word.
/// `before` is the input up to `text`.
///
/// A word of Hangul alone is read by [`hangul::read`], which also knows
/// the ending of a road.
pub(super) fn read_hangul<'text>(
    before: &str,
    text: &'text str,
    alone: bool,
) -> Option<Spelled<'text>> {
    let Some((syllable, rest)) = hangul::first_syllable(text) else {
        return hangul::stray_final(before, text);
    };
    let behind = previous(before).filter(|previous| is_ideograph(*previous));
    let ahead = rest.chars().next().filter(|next| is_ideograph(*next));
    if alone && behind.is_some() && final_behind(before).is_some() {
        // A Han character that is read stands before it, so the syllable
        // does not start the word.
        return Some(Spelled {
            spelling: hangul::written_alone(syllable, false),
            shape: Shape::Plain,
            rest,
        });
    }
    if alone || (behind.is_none() && ahead.is_none()) {
        return hangul::read(before, text, alone);
    }
    Some(Spelled {
        spelling: hangul::written(
            syllable,
            final_behind(before),
            syllable_ahead(rest, syllable.last),
        ),
        shape: Shape::Plain,
        rest,
    })
}
