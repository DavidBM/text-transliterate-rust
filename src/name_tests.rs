//! Tests of the data behind `NameTransliterator`: Wade-Giles against the
//! table of Taiwan's Bureau of Consular Affairs, and the family names of
//! China and Taiwan.

extern crate std;

use super::{chinese_names, wade_giles, NameTransliterator};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use std::{assert, assert_eq, assert_ne, format, panic};

/// The lines of a data file that are not comments, as columns.
fn rows(file: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    file.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split('\t').collect())
}

#[test]
fn every_row_of_the_bureaus_table_has_its_wade_giles_spelling() {
    let mut checked = 0;
    for row in rows(include_str!("../tests/data/wade-giles-boca.tsv")) {
        let (zhuyin, allowed, hanyu) = (row[0], row[1], row[4]);
        // The tables' spelling of the syllable: a capital, and `ü` after `l`
        // and `n` as the passport rule of China has it. The Bureau prints
        // `LU` for both ㄌㄨ and ㄌㄩ, and the Zhuyin tells them apart.
        let mut pinyin = format!("{}{}", &hanyu[..1], hanyu[1..].to_ascii_lowercase());
        if zhuyin.contains('ㄩ') && (hanyu.starts_with('L') || hanyu.starts_with('N')) {
            pinyin = match pinyin.as_str() {
                "Lu" => "Lyu".to_string(),
                "Nu" => "Nyu".to_string(),
                // `lüe`, `nüe`, and `lüan`, which has no character.
                _ => pinyin,
            };
        }
        let spelled =
            wade_giles::wade_giles(&pinyin).unwrap_or_else(|| panic!("{pinyin} has no spelling"));
        let allowed: Vec<&str> = allowed.split('/').collect();
        assert!(
            allowed.contains(&spelled.to_ascii_uppercase().as_str()),
            "{zhuyin} {pinyin}: {spelled}, the Bureau has {allowed:?}"
        );
        match wade_giles::other_spelling(&pinyin) {
            Some(other) => {
                assert_eq!(allowed.len(), 2, "{pinyin}");
                assert_ne!(other, spelled);
                assert!(
                    allowed.contains(&other.to_ascii_uppercase().as_str()),
                    "{pinyin}: {other}"
                );
            }
            None => assert_eq!(allowed.len(), 1, "{pinyin}"),
        }
        checked += 1;
    }
    assert_eq!(checked, 409);
}

#[test]
fn syllables_that_share_a_wade_giles_spelling_are_listed() {
    for row in rows(include_str!("../tests/data/wade-giles-merged.tsv")) {
        let syllables: Vec<&str> = row[1].split(' ').collect();
        assert!(syllables.len() > 1);
        for syllable in syllables {
            assert_eq!(wade_giles::wade_giles(syllable), Some(row[0]), "{syllable}");
        }
    }
}

/// The 100 most common family names of Taiwan, by the Bureau's table.
#[test]
fn the_family_names_of_taiwan_have_their_wade_giles_spelling() {
    let taiwan = NameTransliterator::new("zh-TW").unwrap();
    let mut all = 0;
    for row in rows(include_str!("../tests/data/measured-wade-giles.tsv")) {
        let (name, official) = (row[1], row[2]);
        let spelled = taiwan.family(name).unwrap().replace('-', "");
        assert!(
            official
                .split('/')
                .any(|allowed| allowed.eq_ignore_ascii_case(&spelled)),
            "{name} is {spelled}, officially {official}"
        );
        all += 1;
    }
    assert_eq!(all, 100);
}

#[test]
fn a_family_name_is_read_as_listed_and_not_as_the_tables_read_it() {
    let chinese = NameTransliterator::new("zh-CN").unwrap();
    let mut listed = 0;
    for row in rows(include_str!("../tests/data/chinese-family-names.tsv")) {
        let (name, reading, table) = (row[0], row[1], row[2]);
        // The tables read the characters as they are read in other words.
        assert_eq!(crate::transliterate(name), table, "{name}");
        assert_ne!(reading, table, "{name}");
        let count = name.chars().count();
        assert_eq!(
            chinese_names::family_name(name),
            Some((reading, count)),
            "{name}"
        );
        // With a given name after it, the name is still found.
        let person = format!("{name}伟");
        assert_eq!(
            chinese_names::family_name(&person),
            Some((reading, count)),
            "{person}"
        );
        // The name API writes the reading as one word.
        let expected: String = reading
            .chars()
            .enumerate()
            .map(|(index, letter)| {
                if index == 0 {
                    letter
                } else {
                    letter.to_ascii_lowercase()
                }
            })
            .collect();
        assert_eq!(chinese.family(name).unwrap(), expected, "{name}");
        assert_ne!(chinese.given(name).unwrap(), expected, "{name}");
        listed += 1;
    }
    assert_eq!(listed, 33);
}
