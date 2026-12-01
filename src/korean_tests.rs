//! Tests of the Korean modules: the Rust code against the tables that
//! `tools/hangul.py` fills, the table of Han readings, and the measurement
//! against official spellings (`tests/data/measured-korean.tsv` and
//! `measured-hanja.tsv`).

extern crate std;

use super::{hangul, hanja};
use crate::engine::neutral_scalar;
use crate::Transliterator;
use alloc::string::String;
use alloc::vec::Vec;
use std::collections::HashMap;
use std::{assert, assert_eq, assert_ne, panic};

/// The lines of a data file that are not comments, as columns.
fn rows(file: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    file.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split('\t').collect())
}

/// What the crate writes for `input`, in the neutral profile or in the
/// locale `ko`.
fn convert(korean: bool, input: &str) -> String {
    let converter = if korean {
        Transliterator::new("ko").unwrap()
    } else {
        Transliterator::default()
    };
    converter.transliterate(input).into_owned()
}

/// The letters of a spelling: capitals, spaces, and hyphens are not
/// compared.
fn letters(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
}

/// The conjoining jamo of a precomposed syllable (normalization form D).
fn decomposed(syllable: char) -> String {
    let index = syllable as u32 - 0xac00;
    let mut jamo = String::new();
    jamo.push(char::from_u32(0x1100 + index / 588).unwrap());
    jamo.push(char::from_u32(0x1161 + index % 588 / 28).unwrap());
    if index % 28 != 0 {
        jamo.push(char::from_u32(0x11a7 + index % 28).unwrap());
    }
    jamo
}

/// The tables hold what `tools/hangul.py` spells, and `hangul.rs` spells
/// the same syllables for Han characters and for letters. The two must
/// agree.
#[test]
fn the_module_and_the_tables_spell_every_syllable_alike() {
    for syllable in '가'..='힣' {
        let spelling = hangul::syllable(syllable).unwrap();
        assert_eq!(
            Some(spelling.letters().as_str()),
            neutral_scalar(syllable),
            "{syllable}"
        );
    }
    assert!(hangul::syllable('a').is_none());
}

/// Text in normalization form D gives the output of the precomposed text,
/// for every syllable, alone and after another syllable.
#[test]
fn letters_are_read_as_the_syllable_they_make() {
    for syllable in '가'..='힣' {
        let expected = convert(false, &String::from(syllable));
        assert_eq!(
            convert(false, &decomposed(syllable)),
            expected,
            "{syllable}"
        );
        let after = std::format!("한{}", decomposed(syllable));
        assert_eq!(
            convert(false, &after),
            std::format!("Han{expected}"),
            "{syllable}"
        );
    }
}

/// A table that is cut short or damaged gives no reading, or the reading
/// of some syllable, and never a panic.
#[test]
fn a_corrupt_table_gives_no_reading() {
    let table = include_bytes!("generated/hanja_ko.readings");
    let probes = [
        '金',
        '李',
        '一',
        '龥',
        '\u{3400}',
        '\u{f9e1}',
        '\u{2f800}',
        '\u{20000}',
        'a',
        '가',
    ];
    assert_eq!(hanja::lookup(table, '金'), Some('금'));
    // Cut short at every length: the numbers in the header no longer agree
    // with the length, and nothing is read.
    for length in 0..table.len() {
        for probe in probes {
            assert_eq!(
                hanja::lookup(&table[..length], probe),
                None,
                "cut at {length}"
            );
        }
    }
    // One byte too many.
    let mut longer = table.to_vec();
    longer.push(0);
    assert_eq!(hanja::lookup(&longer, '金'), None);
    // Another version of the format.
    let mut other = table.to_vec();
    other[2] = 2;
    assert_eq!(hanja::lookup(&other, '金'), None);
    // Random damage: any byte may change. A reading is still a syllable.
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |limit: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % limit as u64) as usize
    };
    for _ in 0..20_000 {
        let mut damaged = table.to_vec();
        for _ in 0..1 + next(4) {
            // Half of the damage goes to the header and the list of pages,
            // where it does the most harm.
            let position = if next(2) == 0 {
                next(400)
            } else {
                next(damaged.len())
            };
            damaged[position] = next(256) as u8;
        }
        for probe in probes {
            if let Some(syllable) = hanja::lookup(&damaged, probe) {
                assert!(('가'..='힣').contains(&syllable));
            }
        }
    }
    // Readings that are not syllables: every reading set to 0xFFFF.
    let mut invalid = table.to_vec();
    let readings = u16::from_le_bytes([table[8], table[9]]) as usize;
    let start = invalid.len() - 2 * readings;
    invalid[start..].fill(0xff);
    for scalar in ('\u{4e00}'..='\u{9fff}').step_by(7) {
        assert_eq!(hanja::lookup(&invalid, scalar), None);
    }
    // No table at all.
    assert_eq!(hanja::lookup(&[], '金'), None);
}

/// The initial sound rule, on the syllables that §10 to §12 name and on
/// their neighbours.
#[test]
fn the_initial_sound_rule_changes_the_syllables_it_names() {
    let pairs = [
        // §10
        ("녀", "여"),
        ("뇨", "요"),
        ("뉴", "유"),
        ("니", "이"),
        ("년", "연"),
        ("념", "염"),
        ("닉", "익"),
        // §11
        ("랴", "야"),
        ("려", "여"),
        ("례", "예"),
        ("료", "요"),
        ("류", "유"),
        ("리", "이"),
        ("량", "양"),
        ("력", "역"),
        ("렬", "열"),
        ("룡", "용"),
        ("률", "율"),
        ("림", "임"),
        // §12
        ("라", "나"),
        ("래", "내"),
        ("로", "노"),
        ("뢰", "뇌"),
        ("루", "누"),
        ("르", "느"),
        ("락", "낙"),
        ("랭", "냉"),
        ("록", "녹"),
        ("릉", "능"),
        // Not named by the rule.
        ("나", "나"),
        ("노", "노"),
        ("누", "누"),
        ("냐", "냐"),
        ("네", "네"),
        ("김", "김"),
        ("이", "이"),
    ];
    for (inside, initial) in pairs {
        let inside = inside.chars().next().unwrap();
        let initial = initial.chars().next().unwrap();
        assert_eq!(hanja::initial_sound(inside), initial, "{inside}");
        assert_eq!(
            hanja::initial_sound(initial),
            initial,
            "the rule changes {initial} twice"
        );
    }
    assert_eq!(hanja::initial_sound('a'), 'a');
}

/// The family names of the census with their Han characters.
#[test]
fn a_family_name_in_han_characters_is_read_as_its_bearers_read_it() {
    let mut same = 0;
    for row in rows(include_str!("../tests/data/family-names-hanja.tsv")) {
        let mut read = String::new();
        for (index, scalar) in row[1].chars().enumerate() {
            let syllable = if index == 0 {
                hanja::family_name(scalar)
            } else {
                hanja::reading(scalar)
            };
            read.push(syllable.unwrap_or('?'));
        }
        match row[3] {
            "same" => {
                assert_eq!(read, row[0], "{}", row[1]);
                same += 1;
            }
            "no reading" => assert!(read.contains('?'), "{} is read as {read}", row[1]),
            other => assert_eq!(read, other, "{}", row[1]),
        }
    }
    assert_eq!(same, 443);
    assert_eq!(hanja::family_name('金'), Some('김'));
    assert_eq!(hanja::reading('金'), Some('금'));
    assert_eq!(hanja::family_name('沈'), Some('심'));
    assert_eq!(hanja::reading('沈'), Some('침'));
    assert_eq!(hanja::family_name('张'), None);
    // A given name is a word of its own: its first character has the
    // initial sound rule, and no family-name reading.
    assert_eq!(hanja::word_start('龍'), Some('용'));
    assert_eq!(hanja::word_start('樂'), Some('낙'));
    assert_eq!(hanja::word_start('金'), Some('금'));
    assert_eq!(hanja::word_start('张'), None);
}

/// Names of real people and the examples of the orthography, in Han
/// characters, each read as one word.
#[test]
fn han_characters_are_measured_as_reported() {
    let mut totals: HashMap<&str, (u32, u32)> = HashMap::new();
    for row in rows(include_str!("../tests/data/measured-hanja.tsv")) {
        let group = if row[2].starts_with("한글 맞춤법") {
            "orthography"
        } else {
            "names"
        };
        let total = totals.entry(group).or_default();
        total.1 += 1;
        let read = convert(true, row[1]);
        match row[3] {
            "same" => {
                assert_eq!(read, convert(true, row[0]), "{}", row[1]);
                total.0 += 1;
            }
            "no reading" => assert!(read.contains('?'), "{}: {read}", row[1]),
            other => {
                assert_ne!(other, row[0]);
                assert_eq!(read, convert(true, other), "{}", row[1]);
            }
        }
    }
    assert_eq!(totals.get("names"), Some(&(79, 82)));
    assert_eq!(totals.get("orthography"), Some(&(62, 78)));
}

/// The measurement: every line of `measured-korean.tsv` says whether the
/// crate gives the official letters, and the totals are the ones that
/// REPORT.md states.
#[test]
fn the_measurement_is_as_reported() {
    let mut totals: HashMap<&str, (u32, u32)> = HashMap::new();
    for row in rows(include_str!("../tests/data/measured-korean.tsv")) {
        let [input, official, source, result] = row[..] else {
            panic!("a line does not have four columns: {row:?}");
        };
        let output = convert(false, input);
        let same = letters(&output) == letters(official);
        assert_eq!(
            same,
            result == "same",
            "{input}: {output}, officially {official}"
        );
        let group = match source {
            source if source.starts_with("standard 3.8") => "standard, clause 8",
            source if source.starts_with("standard") => "standard",
            source => source.split(',').next().unwrap(),
        };
        let total = totals.entry(group).or_default();
        total.0 += u32::from(same);
        total.1 += 1;
    }
    let mut totals: Vec<_> = totals.into_iter().collect();
    totals.sort();
    assert_eq!(
        totals,
        [
            ("city", (82, 84)),
            ("county", (79, 81)),
            ("district", (68, 73)),
            ("family name", (105, 105)),
            ("given name", (131, 131)),
            ("standard", (60, 83)),
            ("standard, clause 8", (1, 14)),
        ]
    );
}

/// The longest spelling of a syllable is far from the 16 bytes that a
/// module may write.
#[test]
fn no_syllable_is_longer_than_seven_letters() {
    let longest = ('가'..='힣')
        .filter_map(hangul::syllable)
        .map(|spelling| spelling.letters().as_str().len())
        .max();
    assert_eq!(longest, Some(7));
}
