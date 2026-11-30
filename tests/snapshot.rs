//! A digest of the whole output, so that no output changes unnoticed.
//!
//! Users store converted text and search by it, so a change of output for
//! any input is a breaking change. `data/output-digests.tsv` holds one
//! digest for the neutral profile and one for each locale table. The test
//! fails when any of them moves.
//!
//! An intended change needs two steps: list it in `CHANGELOG.md`, then run
//!
//! ```sh
//! UPDATE_SNAPSHOT=1 cargo test --test snapshot
//! ```
//!
//! To see which characters changed, write the full output of two checkouts
//! with `DUMP_OUTPUT=<directory> cargo test --test snapshot`, and compare
//! the files.

#![cfg(all(feature = "all-scripts", feature = "all-glibc"))]

use std::fmt::Write;
use text_transliterate::Transliterator;

const DIGESTS: &str = "tests/data/output-digests.tsv";

/// One locale name for each table of rules. `C` is the neutral profile.
const PROFILES: [&str; 17] = [
    "C",
    "az_AZ",
    "be_BY@latin",
    "da_DK",
    "de_AT",
    "el_GR",
    "hr_HR",
    "ja_JP",
    "ko_KR",
    "mn_MN",
    "pa_PK",
    "scn_IT",
    "sr_RS",
    "tk_TM",
    "uk_UA",
    "uz_UZ",
    "uz_UZ@cyrillic",
];

/// The output for every character in four places: on its own, before a
/// small letter, before a capital, and after a digit. Those are the places
/// that decide the case of a capital and the space before a fraction.
///
/// Most of the code space has no mapping. A block of characters that all
/// come out as `?` on their own is recorded once and not tried in the other
/// three places, which they cannot change.
fn output(locale: &str) -> String {
    let converter = Transliterator::new(locale).unwrap();
    let mut output = String::new();
    for start in (0..=0x10ffffu32).step_by(4096) {
        let scalars = || (start..start + 4096).filter_map(char::from_u32);
        let alone: String = scalars().flat_map(|scalar| [scalar, '|']).collect();
        let before = output.len();
        converter.transliterate_into(&alone, &mut output);
        if output[before..]
            .bytes()
            .all(|byte| byte == b'?' || byte == b'|')
        {
            continue;
        }
        let mut text = String::new();
        for scalar in scalars() {
            writeln!(text, "{scalar}a{scalar}A1{scalar}").unwrap();
        }
        converter.transliterate_into(&text, &mut output);
    }
    output
}

/// FNV-1a, 64 bits.
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn the_output_for_every_character_is_the_recorded_one() {
    let mut current = String::from(
        "# A digest of the output for every character, for each table of rules.\n\
         # tests/snapshot.rs explains how to update it.\n",
    );
    // One thread for each profile: the scan is slow in a debug build.
    let digests: Vec<u64> = std::thread::scope(|scope| {
        let scans: Vec<_> = PROFILES
            .iter()
            .map(|locale| {
                scope.spawn(move || {
                    let output = output(locale);
                    if let Some(directory) = std::env::var_os("DUMP_OUTPUT") {
                        let name = format!("{}.txt", locale.replace('@', "_"));
                        std::fs::write(std::path::Path::new(&directory).join(name), &output)
                            .unwrap();
                    }
                    digest(&output)
                })
            })
            .collect();
        scans.into_iter().map(|scan| scan.join().unwrap()).collect()
    });
    for (locale, digest) in PROFILES.iter().zip(digests) {
        writeln!(current, "{locale}\t{digest:016x}").unwrap();
    }
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(DIGESTS, &current).unwrap();
        return;
    }
    let recorded = std::fs::read_to_string(DIGESTS).unwrap();
    let changed: Vec<_> = current
        .lines()
        .zip(recorded.lines().chain(std::iter::repeat("")))
        .filter(|(now, before)| now != before)
        .map(|(now, _)| now)
        .collect();
    assert!(
        changed.is_empty() && current.lines().count() == recorded.lines().count(),
        "the output changed for {changed:?}. If that is intended, list the change in \
         CHANGELOG.md and run `UPDATE_SNAPSHOT=1 cargo test --test snapshot`."
    );
}
