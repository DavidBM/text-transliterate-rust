//! `Content`: what the caller says the text is. With `Content::Names`, the
//! plain converter reads Korean a syllable at a time, as the Revised
//! Romanization does for the name of a person, and changes nothing else.

#![cfg(feature = "all-scripts")]

use text_transliterate::{Content, NameTransliterator, Transliterator, Unmapped};

/// Converts `text` through every output path and checks that they agree.
fn converted(converter: &Transliterator, text: &str) -> String {
    let value = converter.transliterate(text).into_owned();
    let mut appended = String::from("x");
    converter.transliterate_into(text, &mut appended);
    assert_eq!(appended.strip_prefix('x'), Some(value.as_str()), "{text}");
    let mut written = String::new();
    converter.write_transliteration(text, &mut written).unwrap();
    assert_eq!(written, value, "{text}");
    assert_eq!(converter.try_transliterate(text).unwrap(), value, "{text}");
    let dropping = converter.with_unmapped(Unmapped::Drop);
    assert_eq!(dropping.transliterate(text), value, "{text}");
    // Custom rules keep what the converter was told about the text.
    let rules = [("\u{10ffff}", "")];
    let custom = converter.with_rules(&rules).unwrap();
    assert_eq!(custom.transliterate(text), value, "{text}");
    value
}

fn text(input: &str) -> String {
    converted(&Transliterator::default(), input)
}

fn names(input: &str) -> String {
    converted(
        &Transliterator::default().with_content(Content::Names),
        input,
    )
}

#[test]
fn text_is_the_default() {
    assert_eq!(Content::default(), Content::Text);
    let set = Transliterator::default().with_content(Content::Text);
    for input in ["박민수", "종로구", "한복남 (1984)"] {
        assert_eq!(set.transliterate(input), text(input));
    }
    // The last setting counts.
    let back = Transliterator::default()
        .with_content(Content::Names)
        .with_content(Content::Text);
    assert_eq!(back.transliterate("박민수"), "Bangminsu");
}

/// The standard writes no sound change inside the name of a person (clause
/// 3.4: `한복남` Han Boknam, `홍빛나` Hong Bitna). A word has them.
#[test]
fn a_korean_name_is_read_a_syllable_at_a_time() {
    for (input, as_text, as_name) in [
        ("박민수", "Bangminsu", "Bakminsu"),
        ("한복남", "Hanbongnam", "Hanboknam"),
        ("홍빛나", "Hongbinna", "Hongbitna"),
        ("복남", "Bongnam", "Boknam"),
        ("석류", "Seongnyu", "Seokryu"),
        // Nothing changes where no rule applies between the syllables.
        ("민수", "Minsu", "Minsu"),
        ("김", "Gim", "Gim"),
        // A place is not a name: say so, and it is read as a word.
        ("종로구", "Jongnogu", "Jongrogu"),
        ("독립문", "Dongnimmun", "Dokripmun"),
    ] {
        assert_eq!(text(input), as_text, "{input}");
        assert_eq!(names(input), as_name, "{input}");
    }
}

/// The setting changes how the text is read and nothing else: one capital
/// at the start of a word, and everything that is not a letter stays.
#[test]
fn a_name_keeps_the_shape_of_text() {
    assert_eq!(names("박 민수"), "Bak Minsu");
    assert_eq!(names("박민수 (1984), 대표"), "Bakminsu (1984), Daepyo");
    assert_eq!(names("김-민수"), "Gim-Minsu");
    assert_eq!(names("Kim 민수"), "Kim Minsu");
    // Text in decomposed letters is the same name.
    assert_eq!(names("\u{1107}\u{1161}\u{11a8}민수"), "Bakminsu");
    assert_eq!(
        names("\u{1112}\u{1161}\u{11ab}\u{1107}\u{1169}\u{11a8}남"),
        "Hanboknam"
    );
}

/// A custom rule takes its text first, and the syllables around it are
/// still read on their own.
#[test]
fn custom_rules_keep_the_content() {
    let rules = [("박", "Park ")];
    let custom = Transliterator::default()
        .with_content(Content::Names)
        .with_rules(&rules)
        .unwrap();
    assert_eq!(custom.transliterate("박복남"), "Park boknam");
    let custom = Transliterator::default().with_rules(&rules).unwrap();
    assert_eq!(custom.transliterate("박복남"), "Park bongnam");
}

/// In the locale `ko` a Han character is a syllable of the name.
#[cfg(feature = "ko")]
#[test]
fn a_korean_name_in_han_characters_is_read_the_same_way() {
    let korean = Transliterator::new("ko").unwrap();
    let names = korean.with_content(Content::Names);
    for (input, as_text, as_name) in [
        ("朴敏洙", "Bangminsu", "Bakminsu"),
        ("朴민수", "Bangminsu", "Bakminsu"),
        ("박敏洙", "Bangminsu", "Bakminsu"),
        ("韓福男", "Hanbongnam", "Hanboknam"),
    ] {
        assert_eq!(converted(&korean, input), as_text, "{input}");
        assert_eq!(converted(&names, input), as_name, "{input}");
    }
}

/// The plain converter with `Content::Names` and the name API read a
/// Korean name alike: the same letters, for every name of the sample of
/// official spellings.
#[test]
fn the_name_api_reads_the_same_letters() {
    let people = NameTransliterator::default();
    let mut compared = 0;
    for line in include_str!("data/measured-korean.tsv").lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let input = line.split('\t').next().unwrap();
        assert_eq!(names(input), people.given(input).unwrap(), "{input}");
        compared += 1;
    }
    assert!(compared > 500, "{compared}");
}

/// Only Korean depends on the content. Every other character has the same
/// spelling with both, beside itself and beside a letter.
#[test]
fn every_other_script_is_spelled_the_same() {
    let text = Transliterator::default();
    let names = text.with_content(Content::Names);
    let mut input = String::new();
    let mut korean = 0;
    for scalar in '\u{80}'..=char::MAX {
        input.clear();
        input.extend([scalar, scalar, 'a', scalar]);
        if text.transliterate(&input) != names.transliterate(&input) {
            assert!(
                matches!(scalar, '가'..='힣' | '\u{1100}'..='\u{11ff}'),
                "{scalar:?}"
            );
            korean += 1;
        }
    }
    // Some syllables do change beside themselves: `막막` is `Makmak` as a
    // name and `Mangmak` as a word.
    assert!(korean > 0);
}
