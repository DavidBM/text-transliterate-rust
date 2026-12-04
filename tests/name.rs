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
}

/// A rule can give the reading of a name in another script. The reading is
/// converted like any text of that script, with every spelling in use.
#[test]
fn a_rule_can_give_a_reading_in_kana() {
    let rules = [("佐藤", "さとう"), ("山田", "やまだ"), ("優子", "ゆうこ")];
    let japanese = converter("ja").with_rules(&rules).unwrap();
    assert_eq!(japanese.family("佐藤").unwrap(), "Satou");
    assert_eq!(
        japanese.family_variants("佐藤").unwrap(),
        ["Satou", "Sato", "Satoh"]
    );
    assert_eq!(japanese.given_variants("優子").unwrap(), ["Yuuko", "Yuko"]);
    // A name of which a rule reads one part.
    assert_eq!(
        japanese.family_variants("山田さとう").unwrap(),
        ["Yamadasatou", "Yamadasato", "Yamadasatoh"]
    );
    // An unmapped character is reported where it stands in the name, also
    // after a reading that is longer than what it replaces.
    let error = japanese.family("ab佐藤x鈴").unwrap_err();
    assert_eq!((error.character, error.byte_offset), ('鈴', 9));
    // A reading that cannot be converted is an error at the place of the
    // name that the rule took.
    let unreadable = [("山", "山")];
    let error = converter("ja")
        .with_rules(&unreadable)
        .unwrap()
        .family("小山")
        .unwrap_err();
    assert_eq!((error.character, error.byte_offset), ('小', 0));
    let error = converter("ja")
        .with_rules(&unreadable)
        .unwrap()
        .family("あ山")
        .unwrap_err();
    assert_eq!((error.character, error.byte_offset), ('山', 3));
}

/// A rule that writes ASCII for a part of a name leaves the rest of the
/// name its spellings.
#[test]
fn a_rule_for_a_part_of_a_name_keeps_the_spellings_of_the_rest() {
    let rules = [("山田", "yamada")];
    let japanese = converter("ja").with_rules(&rules).unwrap();
    assert_eq!(
        japanese.family_variants("山田さとう").unwrap(),
        ["Yamadasatou", "Yamadasato", "Yamadasatoh"]
    );
    assert_eq!(japanese.family_variants("山田").unwrap(), ["Yamada"]);
    // A name in letters with capitals keeps them.
    let rules = [("ß", "ss")];
    let german = converter("de").with_rules(&rules).unwrap();
    assert_eq!(german.family("STRAßER").unwrap(), "STRAssER");
}

/// The long vowel mark of katakana writes the vowel a second time, and a
/// name with one has the spellings of a name that hiragana write.
#[test]
fn a_long_vowel_mark_gives_the_spellings_of_a_long_vowel() {
    let names = NameTransliterator::default();
    assert_eq!(names.given_variants("ユーコ").unwrap(), ["Yuuko", "Yuko"]);
    assert_eq!(
        names.given_variants("ゆうこ").unwrap(),
        names.given_variants("ユーコ").unwrap()
    );
    assert_eq!(
        names.family_variants("サトー").unwrap(),
        ["Satoo", "Sato", "Satoh", "Satou"]
    );
    assert_eq!(
        names.given_variants("ケーコ").unwrap(),
        ["Keeko", "Keko", "Keiko"]
    );
    assert_eq!(names.given_variants("マーク").unwrap(), ["Maaku", "Maku"]);
    // Without a mark, a doubled `a` is two vowels.
    assert_eq!(names.given_variants("まあや").unwrap(), ["Maaya"]);
}

/// Arabic and Hebrew do not write their short vowels. A common name has
/// the spellings that its bearers use, from the tables of names.
#[test]
fn a_common_name_without_vowels_has_the_spellings_of_its_bearers() {
    let names = NameTransliterator::default();
    assert_eq!(names.given("محمد").unwrap(), "Mohamed");
    let spellings = names.given_variants("محمد").unwrap();
    for spelling in ["Mohamed", "Mohammed", "Mohammad", "Muhammad"] {
        assert!(spellings.iter().any(|ours| ours == spelling), "{spelling}");
    }
    assert_eq!(names.family("حسين").unwrap(), "Hussein");
    assert_eq!(names.given("יוסף").unwrap(), "Yosef");
    assert_eq!(names.given("דוד").unwrap(), "David");
    assert_eq!(names.family("כהן").unwrap(), "Cohen");
    // Each word of a name is looked up on its own.
    assert_eq!(names.given("محمد حسين").unwrap(), "Mohamed Hussein");
    assert_eq!(names.given("דוד-משה").unwrap(), "David-Moshe");
    // The spellings of two words are combined.
    let both = names.given_variants("محمد حسين").unwrap();
    assert!(both.iter().any(|name| name == "Muhammad Hussain"));
    assert!(both.len() <= NameTransliterator::MAX_VARIANTS);
    // A word with vowel marks is read as the marks say.
    assert_eq!(names.given("مُحَمَّد").unwrap(), "Muhammad");
    assert_eq!(names.given_variants("مُحَمَّد").unwrap(), ["Muhammad"]);
    assert_eq!(names.given("יוֹסֵף").unwrap(), "Yosef");
    // A name that the tables do not hold is spelled from its letters.
    assert_eq!(names.family("نتنياهو").unwrap(), "Ntnyahu");
    assert_eq!(names.family("נתניהו").unwrap(), "Ntnyhv");
    // `Transliterator` reads the letters: a word of ordinary text is not
    // always a name.
    assert_eq!(Transliterator::default().transliterate("محمد"), "mhmd");
}

/// One name is typed in several ways, and all of them are found.
#[test]
fn an_arabic_name_is_found_however_it_is_typed() {
    let names = NameTransliterator::default();
    for (typed, spelling) in [
        // With and without the hamza of the alif.
        ("أحمد", "Ahmed"),
        ("احمد", "Ahmed"),
        ("إبراهيم", "Ibrahim"),
        ("ابراهيم", "Ibrahim"),
        // A final `ي` without its dots, as Egypt writes it.
        ("علي", "Ali"),
        ("على", "Ali"),
        // The letters of a Persian keyboard.
        ("علی", "Ali"),
        ("کریم", "Karim"),
        // The lengthening stroke and the doubling mark.
        ("محـمد", "Mohamed"),
        ("محمّد", "Mohamed"),
    ] {
        assert_eq!(names.given(typed).unwrap(), spelling, "{typed}");
    }
}

/// `عبد` and the word after it are one name, and so are a word and the
/// `الدين` after it. English writes them as one word more often than as
/// two.
#[test]
fn two_arabic_words_that_are_one_name_are_spelled_together() {
    let names = NameTransliterator::default();
    for typed in ["عبد الله", "عبدالله", "عبد-الله", "عبد  الله"] {
        assert_eq!(names.given(typed).unwrap(), "Abdullah", "{typed}");
    }
    assert_eq!(names.given("عبد الرحمن").unwrap(), "Abdulrahman");
    let spellings = names.given_variants("عبد الرحمن").unwrap();
    assert!(spellings.iter().any(|ours| ours == "Abdel Rahman"));
    assert!(spellings.iter().any(|ours| ours == "Abderrahmane"));
    assert_eq!(names.given("نور الدين").unwrap(), "Noureddine");
    // The pair stands inside a longer name.
    assert_eq!(
        names.given("محمد عبد الله حسين").unwrap(),
        "Mohamed Abdullah Hussein"
    );
    assert_eq!(names.family("Müller عبد الله").unwrap(), "Muller Abdullah");
    // `عبد` before a word that makes no known name with it is a word of
    // its own, and so is `عبد` at the end.
    assert_eq!(names.given("عبد محمد").unwrap(), "Abdel Mohamed");
    assert_eq!(names.given("محمد عبد").unwrap(), "Mohamed Abdel");
    // Two other words are not joined, also where a name is typed like the
    // two together.
    assert_eq!(names.given("علي رضا").unwrap(), "Ali Reda");
}

/// The locale `fa` has the names of Iranians, who spell the names they
/// share with the Arabs in their own way.
#[test]
fn persian_names_have_their_own_spellings() {
    let persian = NameTransliterator::new("fa").unwrap();
    for (name, spelling) in [
        ("محمد", "Mohammad"),
        ("حسین", "Hossein"),
        ("رضا", "Reza"),
        ("علیرضا", "Alireza"),
        // With the joiner that Persian writes inside the name.
        ("علی\u{200c}رضا", "Alireza"),
        ("عبدالله", "Abdollah"),
    ] {
        assert_eq!(persian.given(name).unwrap(), spelling, "{name}");
    }
    // The Arabic table is not used for Persian, nor the Persian one for
    // Arabic.
    assert_eq!(NameTransliterator::default().given("رضا").unwrap(), "Reda");
    assert_eq!(
        NameTransliterator::new("ar")
            .unwrap()
            .given("حسين")
            .unwrap(),
        "Hussein"
    );
}

/// A custom rule comes before the tables of names.
#[test]
fn a_custom_rule_comes_before_the_tables_of_names() {
    let rules = [("محمد", "Mehmet"), ("الله", "ullah")];
    let names = NameTransliterator::default().with_rules(&rules).unwrap();
    assert_eq!(names.given("محمد").unwrap(), "Mehmet");
    assert_eq!(names.given_variants("محمد").unwrap(), ["Mehmet"]);
    // A rule that spells one word of a pair leaves the other word to be
    // looked up on its own.
    assert_eq!(names.given("عبد الله").unwrap(), "Abdel Ullah");
    // A word that no rule touches is looked up as before.
    assert_eq!(names.given("حسين").unwrap(), "Hussein");
    // A rule can give a name in Arabic letters, which is then looked up.
    let rules = [("Mhd", "محمد")];
    let names = NameTransliterator::default().with_rules(&rules).unwrap();
    assert_eq!(names.given("Mhd").unwrap(), "Mohamed");
}
