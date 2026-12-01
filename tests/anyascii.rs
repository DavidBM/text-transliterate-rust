//! The neutral profile against AnyAscii, which is its reference.
//!
//! The crate takes AnyAscii's spelling for every character that AnyAscii
//! maps, apart from a short list of exceptions. These tests hold that list
//! to account with the `any_ascii` crate itself: a character that differs
//! without being listed fails, and so does a listed one that does not differ.

#![cfg(all(feature = "all-scripts", feature = "all-locales"))]

use std::collections::BTreeMap;
use text_transliterate::{transliterate, try_transliterate, Transliterator};

/// The lines of a data file that are not comments, split into columns.
fn rows(file: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    file.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split('\t').collect())
}

#[test]
fn every_character_matches_anyascii_except_the_listed_ones() {
    // Code point -> (this crate, AnyAscii).
    let mut listed = BTreeMap::new();
    for row in rows(include_str!("data/anyascii-differences.tsv")) {
        let [point, _, ours, theirs, _] = row[..] else {
            panic!("a line of anyascii-differences.tsv does not have five columns: {row:?}");
        };
        let point = u32::from_str_radix(point.trim_start_matches("U+"), 16).unwrap();
        listed.insert(point, (ours, theirs));
    }
    assert!(!listed.is_empty());

    let mut found = BTreeMap::new();
    for scalar in (0x80..=0x10ffff).filter_map(char::from_u32) {
        let text = scalar.to_string();
        // AnyAscii writes nothing for a character it does not map.
        let ours = try_transliterate(&text).map(|output| output.into_owned());
        let ours = ours.unwrap_or_default();
        let theirs = any_ascii::any_ascii_char(scalar);
        if ours != theirs {
            found.insert(u32::from(scalar), (ours, theirs));
        }
    }
    for (point, (ours, theirs)) in &found {
        assert_eq!(
            listed.get(point),
            Some(&(ours.as_str(), *theirs)),
            "U+{point:04X} gives {ours:?} here and {theirs:?} in AnyAscii, \
             and anyascii-differences.tsv says otherwise"
        );
    }
    for point in listed.keys() {
        assert!(
            found.contains_key(point),
            "U+{point:04X} is listed in anyascii-differences.tsv, but does not differ"
        );
    }
}

#[test]
fn names_and_addresses_convert_as_recorded() {
    let mut differences = 0;
    let mut lines = 0;
    for row in rows(include_str!("data/names.tsv")) {
        let [language, locale, input, expected, anyascii] = row[..] else {
            panic!("a line of names.tsv does not have five columns: {row:?}");
        };
        let output = match locale {
            "-" => transliterate(input).into_owned(),
            name => {
                let converter = Transliterator::new(name).unwrap();
                converter.transliterate(input).into_owned()
            }
        };
        assert_eq!(output, expected, "{language} ({locale}): {input}");
        assert!(output.is_ascii());
        let theirs = any_ascii::any_ascii(input);
        if anyascii == "=" {
            assert_eq!(theirs, expected, "AnyAscii, {language}: {input}");
        } else {
            assert_eq!(theirs, anyascii, "AnyAscii, {language}: {input}");
            assert_ne!(
                anyascii, expected,
                "{language}: {input} is listed as a difference"
            );
            differences += 1;
        }
        lines += 1;
    }
    assert!(lines > 200, "only {lines} lines were read");
    assert!(differences > 30, "only {differences} differences were read");
}
