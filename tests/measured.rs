//! How often the crate gives the spelling that people and governments use.
//!
//! `data/measured-indic.tsv` holds real names in the scripts of India with
//! their spelling in English, and `data/measured-thai.tsv` the official
//! names of the provinces and districts of Thailand. No rule gets all of
//! them: a name is spelled as its bearer likes, and a Thai compound has
//! vowels that only a reader who knows the word can add. The tests count
//! how many come out the same, and fail when a count moves, so that a
//! change of the rules shows what it does to real names. A count that rises
//! is good news: record it here.

#![cfg(all(feature = "all-scripts", feature = "all-locales"))]

use std::collections::BTreeMap;
use text_transliterate::Transliterator;

/// A spelling without capitals, spaces, and punctuation.
fn folded(spelling: &str) -> String {
    spelling
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_lowercase())
        .collect()
}

/// For each group of the file: how many names come out as listed, and how
/// many names there are. The columns are group, locale, name, spelling, and
/// source. Only Marathi and Sanskrit have a reading of their own.
fn scores(file: &'static str) -> BTreeMap<&'static str, (usize, usize)> {
    let mut scores: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for line in file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let columns: Vec<&str> = line.split('\t').collect();
        let [group, locale, input, official, _source] = columns[..] else {
            panic!("a line does not have five columns: {line:?}");
        };
        let converter = match locale {
            "mr" | "sa" => Transliterator::new(locale).unwrap(),
            _ => Transliterator::default(),
        };
        let score = scores.entry(group).or_default();
        score.0 += usize::from(folded(&converter.transliterate(input)) == folded(official));
        score.1 += 1;
    }
    scores
}

#[test]
fn the_names_of_india_are_measured_as_recorded() {
    let scores = scores(include_str!("data/measured-indic.tsv"));
    let recorded = [
        ("Bengali people", (245, 363)),
        ("Bengali places", (51, 81)),
        ("Gujarati places", (28, 33)),
        ("Hindi people", (304, 396)),
        ("Hindi places", (229, 300)),
        ("Kannada places", (14, 26)),
        ("Malayalam places", (10, 14)),
        ("Marathi people", (222, 302)),
        ("Marathi places", (25, 32)),
        ("Odia places", (13, 29)),
        ("Punjabi people", (101, 135)),
        ("Punjabi places", (19, 24)),
        ("Tamil people", (24, 56)),
        ("Tamil places", (14, 38)),
        ("Telugu people", (171, 225)),
        ("Telugu places", (26, 54)),
    ];
    let found: Vec<(&str, (usize, usize))> = scores.into_iter().collect();
    assert_eq!(found, recorded);
    let right: usize = found.iter().map(|(_, (right, _))| right).sum();
    let all: usize = found.iter().map(|(_, (_, all))| all).sum();
    assert_eq!((right, all), (1496, 2108));
}

/// How many names of a Thai data file come out as listed, and how many
/// there are, by the last column where the file has three. Spaces and
/// hyphens are not compared: Thai writes no spaces, and the crate adds
/// none.
fn thai(file: &'static str) -> Vec<(&'static str, (usize, usize))> {
    let neutral = Transliterator::default();
    let mut scores: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for line in file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let columns: Vec<&str> = line.split('\t').collect();
        let (input, official, kind) = match columns[..] {
            [input, official] => (input, official, "all"),
            [input, official, kind, ..] => (input, official, kind),
            _ => panic!("a line does not have two columns: {line:?}"),
        };
        let score = scores.entry(kind).or_default();
        score.0 += usize::from(folded(&neutral.transliterate(input)) == folded(official));
        score.1 += 1;
    }
    scores.into_iter().collect()
}

/// The provinces and districts of Thailand, by the Royal Institute's list
/// of names in Roman letters.
#[test]
fn the_places_of_thailand_are_measured_as_recorded() {
    assert_eq!(
        thai(include_str!("data/measured-thai.tsv")),
        [("district", (822, 841)), ("province", (77, 77))]
    );
}

/// Names that the rules were not fitted to: places and things, and the
/// given names and family names of people, with the spelling that an
/// article of the English Wikipedia gives. Its editors do not always follow
/// the Royal Thai system, so the true score is higher than this count.
#[test]
fn thai_names_that_the_rules_were_not_fitted_to_are_measured_as_recorded() {
    let total = |scores: Vec<(&str, (usize, usize))>| {
        scores
            .iter()
            .fold((0, 0), |sum, (_, score)| (sum.0 + score.0, sum.1 + score.1))
    };
    assert_eq!(
        total(thai(include_str!("data/measured-thai-unseen.tsv"))),
        (778, 1068)
    );
    assert_eq!(
        total(thai(include_str!("data/measured-thai-people.tsv"))),
        (1247, 1527)
    );
}
