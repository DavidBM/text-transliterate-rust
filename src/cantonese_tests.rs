//! Tests of the Cantonese table: what `tools/cantonese.py` wrote against
//! what the Rust code reads back, and the measurement against the names in
//! the Hong Kong government's lists (`tests/data/measured-cantonese.tsv`).

extern crate std;

use super::cantonese;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use std::collections::HashMap;
use std::{assert, assert_eq, format};

/// The lines of a data file that are not comments, as columns.
fn rows(file: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    file.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split('\t').collect())
}

#[test]
fn the_cantonese_table_holds_what_the_script_wrote() {
    let expected: HashMap<&str, &str> = rows(include_str!("../tests/data/cantonese-digest.tsv"))
        .map(|row| (row[0], row[1]))
        .collect();
    let mut characters = 0;
    let mut digest = 0xcbf2_9ce4_8422_2325_u64;
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let Some(usual) = cantonese::spelling(scalar) else {
            assert_eq!(cantonese::alternatives(scalar).count(), 0, "{scalar:?}");
            continue;
        };
        characters += 1;
        assert!(
            usual.len() <= 8 && usual.bytes().all(|byte| byte.is_ascii_alphabetic()),
            "{scalar:?}: {usual:?}"
        );
        assert!(
            usual.starts_with(|letter: char| letter.is_ascii_uppercase()),
            "{scalar:?}: {usual:?}"
        );
        let others: Vec<&str> = cantonese::alternatives(scalar).collect();
        assert!(
            others
                .iter()
                .all(|other| *other != usual && !other.is_empty()),
            "{scalar:?}"
        );
        for byte in format!("{scalar}\t{usual}\t{}\n", others.join(",")).bytes() {
            digest = (digest ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    assert_eq!(characters.to_string(), expected["characters"]);
    assert_eq!(format!("{digest:016x}"), expected["fnv1a64"]);
}

/// The 100 most common family names and the 150 most common characters of
/// given names in the government's lists: how many get their usual
/// spelling. A change of the table that moves the score is seen here.
#[test]
fn hong_kong_names_have_their_usual_spelling() {
    let mut score: HashMap<&str, (usize, usize)> = HashMap::new();
    for row in rows(include_str!("../tests/data/measured-cantonese.tsv")) {
        let (kind, name, usual) = (row[0], row[1], row[2]);
        let family = if kind == "family" {
            cantonese::family_name(name)
        } else {
            None
        };
        let spelled: String = match family {
            Some((spelling, _)) => spelling.to_string(),
            None => name
                .chars()
                .map(|scalar| cantonese::spelling(scalar).unwrap_or("?"))
                .collect(),
        };
        let entry = score.entry(kind).or_default();
        entry.1 += 1;
        entry.0 += usize::from(spelled == usual);
    }
    assert_eq!(score["family"], (96, 100));
    assert_eq!(score["given"], (147, 150));
}
