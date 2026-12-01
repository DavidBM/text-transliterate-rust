//! `NameTransliterator`: the names of people.
//!
//! `data/names-people.tsv` lists names with every spelling the crate gives
//! them. The other tests state what holds for any input.

#![cfg(all(feature = "all-scripts", feature = "all-locales"))]

use text_transliterate::{NameTransliterator, Transliterator};

/// The lines of the data file as (locale, part, input, spellings, note).
fn rows() -> impl Iterator<Item = [&'static str; 5]> {
    include_str!("data/names-people.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut columns: Vec<&str> = line.split('\t').collect();
            // A line may end after its input, when nothing is written.
            columns.resize(5, "");
            columns.try_into().unwrap()
        })
}

fn converter(locale: &str) -> NameTransliterator<'static> {
    match locale {
        "-" => NameTransliterator::default(),
        name => NameTransliterator::new(name).unwrap(),
    }
}

#[test]
fn every_listed_name_gives_its_listed_spellings() {
    let mut count = 0;
    for [locale, part, input, spellings, note] in rows() {
        let names = converter(locale);
        let (first, all) = match part {
            "family" => (names.family(input), names.family_variants(input)),
            "given" => (names.given(input), names.given_variants(input)),
            other => panic!("{other:?} is no part of a name"),
        };
        if locale == "ja" && spellings.is_empty() {
            assert!(first.is_err() && all.is_err(), "{input:?} ({note})");
            continue;
        }
        let expected: Vec<&str> = spellings.split('|').collect();
        // A spelling that is listed twice shows that two rules agree.
        let mut distinct = expected.clone();
        distinct.dedup();
        assert_eq!(
            first.unwrap(),
            expected[0],
            "{input:?} with locale {locale} ({note})"
        );
        assert_eq!(
            all.unwrap(),
            distinct,
            "{input:?} with locale {locale} ({note})"
        );
        count += 1;
    }
    assert!(count >= 40);
}

/// A sample of text in many scripts, with punctuation and symbols.
fn samples() -> Vec<String> {
    let pieces = [
        "Anna",
        "MARIA",
        "o'brien",
        "Жуков",
        "ЩУКА",
        "Юлія",
        "きょうこ",
        "ｼﾞｮﾝ",
        "さとう",
        "山田",
        "張偉",
        "김민준",
        "წერეთელი",
        "Արտուր",
        "محمد",
        "שָׁלוֹם",
        "สมชาย",
        "शर्मा",
        "Ελένη",
        "-",
        " ",
        "  ",
        ",",
        "・",
        "'",
        "’",
        ".",
        "12",
        "🚀",
        "\u{301}",
        "\u{200d}",
        "<",
        "\t",
        "–",
        "\u{10ffff}",
        "ß",
        "Æ",
        "ǅ",
    ];
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |limit: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % limit as u64) as usize
    };
    (0..4000)
        .map(|_| {
            (0..1 + next(6))
                .map(|_| pieces[next(pieces.len())])
                .collect()
        })
        .collect()
}

/// Whatever the input: letters, with single spaces and hyphens between
/// them, and none at either end.
#[test]
fn a_name_is_letters_with_single_separators_between_them() {
    for locale in [
        "-", "ru", "uk", "bg", "de", "el", "ko", "zh_CN", "zh_TW", "zh_HK",
    ] {
        let names = converter(locale);
        for sample in samples() {
            for result in [
                names.family_variants(&sample),
                names.given_variants(&sample),
            ] {
                let Ok(spellings) = result else { continue };
                assert!(!spellings.is_empty());
                assert!(spellings.len() <= NameTransliterator::MAX_VARIANTS);
                for spelling in &spellings {
                    assert!(
                        spelling
                            .bytes()
                            .all(|byte| byte.is_ascii_alphabetic() || byte == b' ' || byte == b'-'),
                        "{sample:?} gives {spelling:?}"
                    );
                    for (index, byte) in spelling.bytes().enumerate() {
                        if !byte.is_ascii_alphabetic() {
                            let around = [
                                spelling.as_bytes().get(index.wrapping_sub(1)),
                                spelling.as_bytes().get(index + 1),
                            ];
                            assert!(
                                around
                                    .iter()
                                    .all(|byte| byte.is_some_and(u8::is_ascii_alphabetic)),
                                "{sample:?} gives {spelling:?}"
                            );
                        }
                    }
                }
                // No spelling twice.
                let mut sorted = spellings.clone();
                sorted.sort();
                sorted.dedup();
                assert_eq!(
                    sorted.len(),
                    spellings.len(),
                    "{sample:?} gives {spellings:?}"
                );
            }
        }
    }
}

/// The first variant is the spelling of `family` and `given`, and the two
/// kinds of call fail on the same character.
#[test]
fn the_first_variant_is_the_one_spelling() {
    for locale in ["-", "ru", "ja", "ko", "zh_CN", "zh_TW", "zh_HK"] {
        let names = converter(locale);
        for sample in samples() {
            match (names.family(&sample), names.family_variants(&sample)) {
                (Ok(first), Ok(all)) => assert_eq!(all[0], first, "{sample:?}"),
                (Err(first), Err(all)) => assert_eq!(first, all, "{sample:?}"),
                (first, all) => panic!("{sample:?}: {first:?} and {all:?}"),
            }
            match (names.given(&sample), names.given_variants(&sample)) {
                (Ok(first), Ok(all)) => assert_eq!(all[0], first, "{sample:?}"),
                (Err(first), Err(all)) => assert_eq!(first, all, "{sample:?}"),
                (first, all) => panic!("{sample:?}: {first:?} and {all:?}"),
            }
        }
    }
}

/// An error names a letter of the name, at its place in the name.
#[test]
fn an_error_points_at_the_letter_in_the_name() {
    let japanese = converter("ja");
    for sample in samples() {
        if let Err(error) = japanese.given(&sample) {
            assert_eq!(
                sample[error.byte_offset..].chars().next(),
                Some(error.character),
                "{sample:?}"
            );
            // The character is one that the locale itself cannot convert.
            let alone = error.character.to_string();
            assert!(Transliterator::new("ja")
                .unwrap()
                .try_transliterate(&alone)
                .is_err());
        }
    }
    let error = japanese.family("O'山田").unwrap_err();
    assert_eq!((error.character, error.byte_offset), ('山', 2));
    let error = japanese.family("12 山").unwrap_err();
    assert_eq!((error.character, error.byte_offset), ('山', 3));
}

/// A name with many choices is cut to the limit, with the one spelling
/// first.
#[test]
fn a_name_with_many_choices_is_cut_to_the_limit() {
    let names = NameTransliterator::default();
    let long = "こうこう".repeat(6);
    let spellings = names.given_variants(&long).unwrap();
    // Twelve long vowels with three spellings each: 3^5 is the last power
    // of three within the limit.
    assert_eq!(spellings.len(), 243);
    assert!(spellings.len() <= NameTransliterator::MAX_VARIANTS);
    assert_eq!(spellings[0], names.given(&long).unwrap());
    let many = "こう ".repeat(40);
    let spellings = names.given_variants(&many).unwrap();
    assert!(spellings.len() <= NameTransliterator::MAX_VARIANTS);
    assert_eq!(spellings[0], names.given(&many).unwrap());
}

/// Custom rules come first, and their output is fitted like any other.
#[test]
fn custom_rules_read_what_no_rule_can() {
    let rules = [("山田", "yamada"), ("太郎", "TAROU"), ("髙", "taka'")];
    let japanese = converter("ja").with_rules(&rules).unwrap();
    assert_eq!(japanese.family("山田").unwrap(), "Yamada");
    assert_eq!(japanese.given("太郎").unwrap(), "Tarou");
    assert_eq!(japanese.family("髙").unwrap(), "Taka");
    assert!(japanese.family("田").is_err());
    assert!(converter("ja").with_rules(&[("", "x")]).is_err());
    assert!(converter("ja").with_rules(&[("x", "é")]).is_err());
}
