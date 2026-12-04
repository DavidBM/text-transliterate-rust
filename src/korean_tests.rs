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

/// What a reader of the `hangul` module writes for all of `text`, one call
/// after another, as the conversion loop calls it. A character that the
/// reader leaves to the tables is a `?`.
fn read_through(
    text: &str,
    read: impl for<'text> Fn(&str, &'text str) -> Option<super::Spelled<'text>>,
) -> String {
    let mut output = String::new();
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let before = &text[..text.len() - rest.len()];
        match read(before, rest) {
            Some(spelled) => {
                assert!(spelled.rest.len() < rest.len(), "{text}");
                output.push_str(spelled.spelling.letters().as_str());
                rest = spelled.rest;
            }
            None => {
                output.push('?');
                rest = &rest[first.len_utf8()..];
            }
        }
    }
    output
}

/// What [`hangul::write_run`] writes for all of `text`, falling back to
/// [`hangul::read_any`] where `write_run` declines, and writing `?` for
/// anything else (matching [`read_through`]). `buf_len` sets the output
/// window size so tests can force mid-word stops and resumptions.
fn write_through(text: &str, buf_len: usize) -> String {
    let mut output = String::new();
    let mut buf = alloc::vec![0u8; buf_len];
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let before = &text[..text.len() - rest.len()];
        if let Some((written, after)) = hangul::write_run(before, rest, &mut buf, false) {
            assert!(after.len() < rest.len(), "{text}");
            output.push_str(core::str::from_utf8(&buf[..written]).unwrap());
            rest = after;
        } else if let Some(spelled) = hangul::read_any(before, rest, false) {
            assert!(spelled.rest.len() < rest.len(), "{text}");
            output.push_str(spelled.spelling.letters().as_str());
            rest = spelled.rest;
        } else {
            output.push('?');
            rest = &rest[first.len_utf8()..];
        }
    }
    output
}

/// The module has a short way for blocks among blocks, and reads three at
/// once for the fast loop. Both give what the long way gives, for a block
/// with every final and every initial around it, at the start, in the
/// middle, and at the end of a word, and beside letters.
#[test]
fn the_short_way_reads_a_block_as_the_long_way_does() {
    let block = |initial, vowel, last| hangul::compose(initial, vowel, last).unwrap();
    // What stands before the block: nothing, another script, a block with
    // each final, two blocks (a road has three syllables), and letters.
    let mut lefts: Vec<String> = ["", "a ", "가신", "신문", "\u{1100}\u{1161}", "가\u{11ab}"]
        .iter()
        .map(|left| String::from(*left))
        .collect();
    lefts.extend((0..28).map(|last| String::from(block(0, 0, last))));
    // What stands after it: the same, with every initial, the vowels that
    // change a final, and the ending of a road.
    let mut rights: Vec<String> = [
        "",
        " a",
        "로",
        "로가",
        "로\u{11ab}",
        "이",
        "여",
        "히",
        "혀",
        "\u{1100}\u{1161}",
        "\u{11ab}",
        "\u{11ab}로",
        "가\u{11ab}",
    ]
    .iter()
    .map(|right| String::from(*right))
    .collect();
    rights.extend((0..19).map(|initial| String::from(block(initial, 0, 0))));
    let mut compared = 0;
    for initial in 0..19 {
        // `ㅏ`, `ㅕ`, `ㅗ`, `ㅣ`: the vowels that a rule names, and one
        // that none does.
        for vowel in [0, 6, 8, 20] {
            for last in 0..28 {
                let middle = block(initial, vowel, last);
                for left in &lefts {
                    for right in &rights {
                        let text = alloc::format!("{left}{middle}{right}");
                        let long = read_through(&text, |before, text| {
                            hangul::read_any(before, text, false)
                        });
                        let short =
                            read_through(&text, |before, text| hangul::read(before, text, false));
                        let run = read_through(&text, hangul::read_run);
                        let direct = write_through(&text, 128);
                        assert_eq!(short, long, "{text:?}");
                        assert_eq!(run, long, "{text:?}");
                        assert_eq!(direct, long, "{text:?}");
                        compared += 1;
                    }
                }
            }
        }
    }
    assert_eq!(compared, 19 * 4 * 28 * 34 * 32);
    // A name is read a syllable at a time, on both ways.
    for syllable in '가'..='힣' {
        for text in [
            alloc::format!("{syllable}"),
            alloc::format!("가{syllable}나"),
            alloc::format!("{syllable}\u{11ab}"),
        ] {
            assert_eq!(
                read_through(&text, |before, text| hangul::read(before, text, true)),
                read_through(&text, |before, text| hangul::read_any(before, text, true)),
                "{text:?}"
            );
        }
    }
}

/// The short way joins the parts of a syllable as words of three letters
/// at most. No part in the tables is longer, and no syllable has more than
/// the eight letters of one word.
#[test]
fn a_syllable_in_a_word_has_eight_letters_at_most() {
    let mut longest = 0;
    for syllable in '가'..='힣' {
        for next in ["", "이", "히", "나", "가", "라"] {
            for previous in ["", "간", "갈", "갛", "각"] {
                let text = alloc::format!("{previous}{syllable}{next}");
                let before = &text[..previous.len()];
                let spelled = hangul::read_any(before, &text[previous.len()..], false).unwrap();
                longest = longest.max(spelled.spelling.len());
            }
        }
    }
    assert_eq!(longest, 8);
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
        // Inside a word, where the syllable before changes the spelling.
        for first in ['한', '독', '가'] {
            assert_eq!(
                convert(false, &std::format!("{first}{}", decomposed(syllable))),
                convert(false, &std::format!("{first}{syllable}")),
                "{first}{syllable}"
            );
            assert_eq!(
                convert(false, &std::format!("{}{first}", decomposed(syllable))),
                convert(false, &std::format!("{syllable}{first}")),
                "{syllable}{first}"
            );
        }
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
/// crate gives the official letters, and the totals are the ones below.
#[test]
fn the_measurement_is_as_reported() {
    let mut totals: HashMap<&str, (u32, u32)> = HashMap::new();
    for row in rows(include_str!("../tests/data/measured-korean.tsv")) {
        let [input, official, source, result] = row[..] else {
            panic!("a line does not have four columns: {row:?}");
        };
        // The name of a person is read a syllable at a time.
        let name = source.starts_with("standard 3.4")
            || source.starts_with("family name")
            || source.starts_with("given name");
        let output = if name {
            crate::NameTransliterator::default().given(input).unwrap()
        } else {
            convert(false, input)
        };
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
            ("city", (84, 84)),
            ("county", (81, 81)),
            ("district", (73, 73)),
            ("family name", (105, 105)),
            ("given name", (131, 131)),
            ("standard", (78, 83)),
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

/// Every entry of the generated Hangul tables (`JUNCTIONS`, `VOWEL_WORDS`,
/// `FINAL_WORDS`) agrees with [`hangul::written`].
#[test]
fn every_cell_of_the_hangul_tables_matches_written() {
    let (junctions, vowel_words, final_words) = hangul::junction_tables();
    let unpack64 = |word: u64| -> String {
        let len = (word >> 56) as usize;
        assert!(len <= 4, "junction length {len} exceeds 4");
        String::from(core::str::from_utf8(&word.to_le_bytes()[..len]).unwrap())
    };
    let unpack32 = |word: u32| -> String {
        let len = (word >> 24) as usize;
        assert!(len <= 3, "part length {len} exceeds 3");
        String::from(core::str::from_utf8(&word.to_le_bytes()[..len]).unwrap())
    };

    // VOWEL_WORDS: compare against a syllable with empty initial (`ㅇ` = 11) and no final.
    for vowel in 0..21u32 {
        let syllable = hangul::Syllable {
            initial: 11,
            vowel,
            last: 0,
        };
        let expected = String::from(hangul::written(syllable, Some(0), None).letters().as_str());
        assert_eq!(
            unpack32(vowel_words[vowel as usize]),
            expected,
            "vowel {vowel}"
        );
    }

    // FINAL_WORDS: compare against `아` (empty initial, vowel `a` = 0) with each final.
    for last in 0..28u32 {
        let syllable = hangul::Syllable {
            initial: 11,
            vowel: 0,
            last,
        };
        let letters = hangul::written(syllable, Some(0), None).letters();
        let expected = String::from(letters.as_str().strip_prefix('a').unwrap());
        assert_eq!(
            unpack32(final_words[last as usize]),
            expected,
            "final {last}"
        );
    }

    // JUNCTIONS: every (previous_final, initial, palatal) cell against `written`.
    for previous in 0..28u32 {
        let first = hangul::Syllable {
            initial: 11,
            vowel: 0,
            last: previous,
        };
        for initial in 0..19u32 {
            for vowel in [0u32, 6, 20] {
                let second = hangul::Syllable {
                    initial,
                    vowel,
                    last: 0,
                };
                let vowel_text = unpack32(vowel_words[vowel as usize]);
                let first_letters = hangul::written(first, Some(0), Some(second)).letters();
                let first_coda = first_letters.as_str().strip_prefix('a').unwrap();
                let second_letters = hangul::written(second, Some(previous), None).letters();
                let second_onset = second_letters
                    .as_str()
                    .strip_suffix(vowel_text.as_str())
                    .unwrap();
                let expected = alloc::format!("{first_coda}{second_onset}");
                let cell = hangul::junction_cell(previous, initial, vowel);
                assert_eq!(
                    unpack64(junctions[cell]),
                    expected,
                    "previous={previous} initial={initial} vowel={vowel}"
                );
            }
        }
    }
}

/// Calling [`hangul::write_run`] in the middle of a word must write only the
/// remaining syllables without repeating the previous syllable's coda, and
/// stopping mid-word due to a tight buffer must resume cleanly.
#[test]
fn write_run_starting_in_the_middle_of_a_word_matches_read_any() {
    let block = |initial, vowel, last| hangul::compose(initial, vowel, last).unwrap();
    let mut buf = [0u8; 64];
    for prev_last in 0..28u32 {
        let prev = String::from(block(0, 0, prev_last));
        for initial in 0..19u32 {
            for vowel in [0u32, 6, 8, 20] {
                let cur = block(initial, vowel, 4);
                let tail = block(11, 20, 0);
                let rest = alloc::format!("{cur}{tail}");
                let expected_cur = hangul::read_any(&prev, &rest, false).unwrap();
                let expected_tail =
                    hangul::read_any(&alloc::format!("{prev}{cur}"), expected_cur.rest, false)
                        .unwrap();
                let expected = alloc::format!(
                    "{}{}",
                    expected_cur.spelling.letters().as_str(),
                    expected_tail.spelling.letters().as_str()
                );
                let actual = match hangul::write_run(&prev, &rest, &mut buf, false) {
                    Some((written, after)) => {
                        assert_eq!(after, "");
                        String::from(core::str::from_utf8(&buf[..written]).unwrap())
                    }
                    None => {
                        // Road ending `ㄴ` + `로`: `write_run` declines cleanly.
                        assert_eq!(prev_last, 4);
                        assert_eq!(cur, '로');
                        continue;
                    }
                };
                assert_eq!(
                    actual, expected,
                    "prev={prev} rest={rest} (prev_last={prev_last}, initial={initial}, vowel={vowel})"
                );
            }
        }
    }

    // Tight buffer sizes force mid-word stops and resumptions across words
    // and ASCII separators, including a road ending after an ASCII space.
    for sentence in [
        "대한민국의 수도는 서울특별시이다. 종로구 세종대로와 독립문, 한국어와 한글.",
        "가 신로 나 신문로 다 신로가 라\u{11ab} 마",
        "한글한글한글한글한글한글한글한글한글한글",
    ] {
        let mut expected = String::new();
        let mut rest = sentence;
        while let Some(first) = rest.chars().next() {
            let before = &sentence[..sentence.len() - rest.len()];
            if let Some(spelled) = hangul::read_any(before, rest, false) {
                expected.push_str(spelled.spelling.letters().as_str());
                rest = spelled.rest;
            } else {
                expected.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }
        for size in [16usize, 17, 18, 20, 24, 32, 64] {
            let mut actual = String::new();
            let mut buf = alloc::vec![0u8; size];
            let mut rest = sentence;
            while let Some(first) = rest.chars().next() {
                let before = &sentence[..sentence.len() - rest.len()];
                if let Some((written, after)) = hangul::write_run(before, rest, &mut buf, false) {
                    actual.push_str(core::str::from_utf8(&buf[..written]).unwrap());
                    rest = after;
                } else if let Some(spelled) = hangul::read_any(before, rest, false) {
                    actual.push_str(spelled.spelling.letters().as_str());
                    rest = spelled.rest;
                } else {
                    actual.push(first);
                    rest = &rest[first.len_utf8()..];
                }
            }
            assert_eq!(actual, expected, "size={size} sentence={sentence:?}");
        }
    }
}
