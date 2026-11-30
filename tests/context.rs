//! Replacements that depend on their neighbours: the case of a capital
//! letter that becomes several letters, and the space before a fraction.

#![cfg(feature = "all-scripts")]

use text_transliterate::{transliterate, try_transliterate, Transliterator, Unmapped};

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
    // Custom rules run the general loop, also in a build with the fast one.
    let rules = [("\u{10ffff}", "")];
    let custom = converter.with_rules(&rules).unwrap();
    assert_eq!(custom.transliterate(text), value, "{text}");
    value
}

fn neutral(text: &str) -> String {
    converted(&Transliterator::default(), text)
}

#[test]
fn a_capital_takes_the_case_of_the_letters_around_it() {
    for (input, expected) in [
        // A small letter follows.
        ("Жуков", "Zhukov"),
        ("Þórður", "Thordur"),
        ("Æsir", "Aesir"),
        ("Œuvre", "Oeuvre"),
        ("Θεόδωρος", "Theodoros"),
        ("Ǆemal", "Dzemal"),
        // A capital follows.
        ("ЖУКОВ", "ZHUKOV"),
        ("ÞÓRÐUR", "THORDUR"),
        ("ÆSIR", "AESIR"),
        ("ŒUVRE", "OEUVRE"),
        ("ΘΕΟΔΩΡΟΣ", "THEODOROS"),
        ("ЩЕРБАКОВ", "SHCHERBAKOV"),
        // Nothing follows, and a capital comes before.
        ("НОЖ", "NOZH"),
        ("ЮЛИЯ", "YULIYA"),
        ("STRAẞE", "STRASSE"),
        ("ГОША Я", "GOSHA Ya"),
        // No letter on either side: the table's form.
        ("Ж", "Zh"),
        ("Я.", "Ya."),
        ("Ю. Гагарин", "Yu. Gagarin"),
        ("Æ", "Ae"),
        ("Ǆ", "DZ"),
        ("5Ж5", "5Zh5"),
        // Small letters are never changed.
        ("жуков ǆ æ", "zhukov dz ae"),
        // Every capital of an acronym.
        ("ЮАР, США", "YUAR, SSHA"),
        // The next letter can be an ASCII one or carry a combining mark.
        ("Жa ЖA Же\u{301} ЖЕ\u{301}", "Zha ZHA Zhe ZHE"),
        ("E\u{301}Ж", "EZH"),
    ] {
        assert_eq!(neutral(input), expected, "{input}");
    }
}

#[test]
fn some_capitals_keep_their_case() {
    // Dutch capitalizes both letters of `Ĳ`.
    assert_eq!(neutral("Ĳsselmeer, ĲSSEL, Ĳ"), "IJsselmeer, IJSSEL, IJ");
    // The ohm sign is a unit, not a letter of a word.
    assert_eq!(neutral("k\u{2126} M\u{2126}"), "kOhm MOhm");
    // Cherokee is written in its capitals alone.
    assert_eq!(neutral("ᏣᎳᎩ"), "TsaLaGi");
    // Han readings start with a capital, and Han has no case.
    assert_eq!(neutral("你好Ж"), "NiHaoZh");
}

#[test]
fn a_fraction_gets_a_space_after_a_digit() {
    for (input, expected) in [
        ("12½ Main St", "12 1/2 Main St"),
        ("½ cup", "1/2 cup"),
        ("a½", "a1/2"),
        ("3¾", "3 3/4"),
        ("1⅞\"", "1 7/8\""),
        ("½½", "1/2 1/2"),
        ("x ¼", "x 1/4"),
        // A digit that is itself converted.
        ("２½", "2 1/2"),
        ("٣½", "3 1/2"),
        // `⅟` is `1/`, and the denominator follows it.
        ("⅟9, 2⅟9", "1/9, 2 1/9"),
        ("7↉", "7 0/3"),
    ] {
        assert_eq!(neutral(input), expected, "{input}");
    }
}

#[test]
fn the_rules_see_the_input_and_not_the_output() {
    // A custom rule that writes a digit or a capital is not a neighbour.
    let rules = [("x", "5"), ("y", "Q")];
    let custom = Transliterator::default().with_rules(&rules).unwrap();
    assert_eq!(custom.transliterate("x½ 5½"), "51/2 5 1/2");
    assert_eq!(custom.transliterate("Жy ЖY"), "ZhQ ZHY");
    // A custom rule for the character itself wins outright.
    let rules = [("Ж", "J"), ("½", ".5")];
    let custom = Transliterator::default().with_rules(&rules).unwrap();
    assert_eq!(custom.transliterate("ЖУК 12½"), "JUK 12.5");
}

#[test]
fn strict_conversion_reports_offsets_next_to_shaped_characters() {
    let error = try_transliterate("ЖУК 1½ \u{10ffff}").unwrap_err();
    assert_eq!((error.character, error.byte_offset), ('\u{10ffff}', 11));
    assert_eq!(transliterate("Ж\u{10ffff}Ж"), "Zh?Zh");
}

#[cfg(feature = "de")]
#[test]
fn german_umlauts_take_the_case_of_the_letters_around_them() {
    let german = Transliterator::new("de_DE").unwrap();
    for (input, expected) in [
        ("Äpfel", "Aepfel"),
        ("ÄPFEL", "AEPFEL"),
        ("Ä", "Ae"),
        ("Ö. Müller", "Oe. Mueller"),
        ("Übung, ÜBUNG, GRÜN, Grün", "Uebung, UEBUNG, GRUEN, Gruen"),
        // The letter written as `A` and a combining diaeresis.
        (
            "A\u{308}pfel, A\u{308}PFEL, a\u{308}pfel",
            "Aepfel, AEPFEL, aepfel",
        ),
        ("Straße, STRAẞE", "Strasse, STRASSE"),
    ] {
        assert_eq!(converted(&german, input), expected, "{input}");
    }
}

#[cfg(feature = "da")]
#[test]
fn danish_letters_take_the_case_of_the_letters_around_them() {
    let danish = Transliterator::new("da_DK").unwrap();
    assert_eq!(
        converted(&danish, "Århus, ÅRHUS, Ærø, ÆRØ"),
        "Aarhus, AARHUS, Aeroe, AEROE"
    );
}

#[cfg(feature = "uk")]
#[test]
fn a_rule_for_several_letters_keeps_the_case_that_glibc_gives_it() {
    let ukrainian = Transliterator::new("uk_UA").unwrap();
    assert_eq!(converted(&ukrainian, "Зг ЗГ зг"), "Zgh ZGH zgh");
}
