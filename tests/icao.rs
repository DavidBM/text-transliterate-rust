//! Names as ICAO Doc 9303 writes them in the machine-readable zone: Part 3,
//! eighth edition (2021), section 4.6 and the tables A and B of section 6.
//!
//! `data/icao-9303.tsv` holds every row of the two tables, as the standard
//! prints it and as the crate writes it where the two differ. Nothing here
//! depends on a Cargo feature: the tables are in every build.

use std::collections::BTreeSet;
use std::fmt::{self, Write};
use text_transliterate::icao9303::{Alternative, Icao9303, Icao9303Error, Practice, Strictness};
use text_transliterate::{TransliterationError, Transliterator, Unmapped, UnmappedCharacter};

/// The languages that table B has spellings for, and one that it has none
/// for.
const LANGUAGES: [&str; 6] = ["be", "bg", "mk", "sr", "uk", "ru"];

/// One line of `data/icao-9303.tsv`.
struct Row {
    letter: char,
    /// What the standard prints, or `-`.
    printed: &'static str,
    /// What the crate writes: the column `decided`, or else `printed`.
    written: &'static str,
    /// The letter as a base letter and a combining mark.
    decomposed: Option<String>,
}

impl Row {
    /// The spellings without a language, in the order of the table. A
    /// letter that is not written has the one spelling `""`. `None` is a
    /// letter that is an error.
    fn spellings(&self) -> Option<Vec<&'static str>> {
        match self.written.split(' ').next().unwrap() {
            "unmapped" => None,
            "omitted" => Some(vec![""]),
            spellings => Some(spellings.split('|').collect()),
        }
    }

    /// The spelling for `language`, apart from the Ukrainian rule for the
    /// start of a word.
    fn spelling(&self, language: &str) -> Option<&'static str> {
        let exception = self
            .written
            .split(' ')
            .skip(1)
            .filter_map(|exception| exception.split_once('='))
            .find(|(code, _)| *code == language);
        match exception {
            Some((_, spelling)) => Some(spelling),
            None => self.spellings().map(|spellings| spellings[0]),
        }
    }

    /// The Ukrainian spelling at the start of a word, where the row has one.
    fn at_the_start(&self) -> Option<&'static str> {
        self.written
            .split(' ')
            .find_map(|exception| exception.strip_prefix("uk1="))
    }

    /// The letter in each form that a name can hold it in: the capital, the
    /// small letter, and both as a base letter with a combining mark.
    fn forms(&self) -> Vec<String> {
        let mut forms = vec![
            self.letter.to_string(),
            self.letter.to_lowercase().collect(),
        ];
        if let Some(decomposed) = &self.decomposed {
            forms.push(decomposed.clone());
            forms.push(decomposed.to_lowercase());
        }
        forms
    }
}

fn rows() -> Vec<Row> {
    include_str!("data/icao-9303.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            let [_table, code, printed, decided, decomposition] = columns[..] else {
                panic!("a line of icao-9303.tsv does not have five columns: {line:?}");
            };
            let scalar = |code: &str| char::from_u32(u32::from_str_radix(code, 16).unwrap());
            let decomposed: String = decomposition
                .split_whitespace()
                .filter_map(scalar)
                .collect();
            Row {
                letter: scalar(code).unwrap(),
                printed,
                written: if decided.is_empty() { printed } else { decided },
                decomposed: (!decomposed.is_empty()).then_some(decomposed),
            }
        })
        .collect()
}

fn converter(language: &str) -> Icao9303 {
    Icao9303::new(language).unwrap()
}

/// Converts an identifier, and checks that the three other ways to convert
/// it agree.
fn identifier(language: &str, text: &str) -> Result<String, UnmappedCharacter> {
    let mrz = converter(language);
    let result = mrz.identifier(text);
    let as_primary = mrz.name(text, "");
    let as_secondary = mrz.name("", text);
    let mut written = String::new();
    let as_written = mrz.write_name(text, "", &mut written).map(|()| written);
    match &result {
        Ok(value) => {
            assert_eq!(as_primary.as_ref(), Ok(value), "{text}");
            assert_eq!(as_secondary.as_ref(), Ok(value), "{text}");
            assert_eq!(as_written.as_ref(), Ok(value), "{text}");
        }
        Err(unmapped) => {
            assert_eq!(as_primary, Err(Icao9303Error::Primary(*unmapped)), "{text}");
            assert_eq!(
                as_secondary,
                Err(Icao9303Error::Secondary(*unmapped)),
                "{text}"
            );
            assert_eq!(as_written, Err(Icao9303Error::Primary(*unmapped)), "{text}");
        }
    }
    result
}

fn mrz(language: &str, text: &str) -> String {
    identifier(language, text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

#[test]
fn the_data_holds_every_row_of_the_standard() {
    let rows = rows();
    let printed = |from: u32, to: u32| {
        rows.iter()
            .filter(|row| row.printed != "-" && (from..=to).contains(&u32::from(row.letter)))
            .count()
    };
    // Table A has 95 rows and table B has 48.
    assert_eq!(printed(0x00C0, 0x03FF) + printed(0x1E00, 0x1EFF), 95);
    assert_eq!(printed(0x0400, 0x04FF), 48);
    assert_eq!(rows.len(), 95 + 48 + 5, "the rows that the crate adds");
}

/// Every row of both tables, in each form of the letter, and in each
/// language.
#[test]
fn every_row_converts_as_the_data_says() {
    for row in rows() {
        for form in row.forms() {
            for language in LANGUAGES {
                let expected = row.spelling(language);
                // After a letter, where no Ukrainian word starts.
                let inside = format!("A{form}");
                match expected {
                    Some(spelling) => {
                        assert_eq!(
                            mrz(language, &inside),
                            format!("A{spelling}"),
                            "{language} {form:?}"
                        );
                        let first = match row.at_the_start() {
                            Some(first) if language == "uk" => first,
                            _ => spelling,
                        };
                        assert_eq!(mrz(language, &form), first, "{language} {form:?}");
                    }
                    None => {
                        let unmapped = identifier(language, &inside).unwrap_err();
                        assert_eq!(unmapped.byte_offset, 1, "{language} {form:?}");
                        assert_eq!(Some(unmapped.character), form.chars().next());
                    }
                }
            }
        }
    }
}

/// A row with several spellings gives all of them as variants, and one of
/// them for each [`Alternative`].
#[test]
fn every_alternative_of_table_a_is_offered() {
    let mut letters = String::new();
    for row in rows() {
        let Some(spellings) = row.spellings().filter(|spellings| spellings.len() > 1) else {
            continue;
        };
        letters.push(row.letter);
        let plain = *spellings
            .iter()
            .find(|spelling| spelling.len() == 1)
            .unwrap();
        let escaped = *spellings
            .iter()
            .find(|spelling| spelling.ends_with("XX"))
            .unwrap_or(&spellings[0]);
        let mut sorted: Vec<String> = spellings.iter().map(ToString::to_string).collect();
        sorted.sort();
        for form in row.forms() {
            let default = Icao9303::default();
            assert_eq!(default.identifier(&form).unwrap(), spellings[0], "{form:?}");
            let choose = |alternative| {
                default
                    .with_alternative(alternative)
                    .identifier(&form)
                    .unwrap()
            };
            assert_eq!(choose(Alternative::First), spellings[0], "{form:?}");
            assert_eq!(choose(Alternative::Plain), plain, "{form:?}");
            assert_eq!(choose(Alternative::Escaped), escaped, "{form:?}");
            assert_eq!(
                default.name_variants(&form, "").unwrap(),
                sorted,
                "{form:?}"
            );
            assert_eq!(
                default.name_variants("", &form).unwrap(),
                sorted,
                "{form:?}"
            );
        }
    }
    assert_eq!(letters, "ÄÅÑÖÜ");
}

/// Every separator: the spaces and dashes of Unicode 18 (general categories
/// Zs, Zl, Zp, and Pd), the controls that break a line, the minus sign, the
/// commas, and the Japanese middle dot, with their small and halfwidth
/// forms.
fn separators() -> Vec<char> {
    let spaces_and_dashes = [
        (0x20, 0x20),
        (0x2D, 0x2D),
        (0xA0, 0xA0),
        (0x58A, 0x58A),
        (0x5BE, 0x5BE),
        (0x1400, 0x1400),
        (0x1680, 0x1680),
        (0x1806, 0x1806),
        (0x2000, 0x200A),
        (0x2010, 0x2015),
        (0x2028, 0x2029),
        (0x202F, 0x202F),
        (0x205F, 0x205F),
        (0x2E17, 0x2E17),
        (0x2E1A, 0x2E1A),
        (0x2E3A, 0x2E3B),
        (0x2E40, 0x2E40),
        (0x2E5D, 0x2E5D),
        (0x3000, 0x3000),
        (0x301C, 0x301C),
        (0x3030, 0x3030),
        (0x30A0, 0x30A0),
        (0xFE31, 0xFE32),
        (0xFE58, 0xFE58),
        (0xFE63, 0xFE63),
        (0xFF0D, 0xFF0D),
        (0x10D6E, 0x10D6E),
        (0x10EAD, 0x10EAD),
    ];
    spaces_and_dashes
        .into_iter()
        .flat_map(|(first, last)| first..=last)
        .filter_map(char::from_u32)
        .chain(
            "\t\n\u{B}\u{C}\r\u{85}\u{2212},\u{60C}\u{3001}\u{FE50}\u{FE51}\u{FF0C}\u{FF64}\
             \u{30FB}\u{FF65}"
                .chars(),
        )
        .collect()
}

/// Every separator stands between two parts of a name, in both modes. `<`
/// does so for a lenient converter alone.
#[test]
fn every_separator_separates() {
    let strict = Icao9303::default();
    let lenient = strict.with_strictness(Strictness::Lenient);
    let separators = separators();
    assert_eq!(separators.len(), 62);
    for separator in separators {
        let text = format!("Anna{separator}Maria");
        assert_eq!(
            strict.identifier(&text).unwrap(),
            "ANNA<MARIA",
            "{separator:?}"
        );
        assert_eq!(
            lenient.identifier(&text).unwrap(),
            "ANNA<MARIA",
            "{separator:?}"
        );
    }
    assert!(strict.identifier("ERIKSSON<<ANNA<MARIA").is_err());
    assert_eq!(
        lenient.identifier("ERIKSSON<<ANNA<MARIA").unwrap(),
        "ERIKSSON<ANNA<MARIA"
    );
    // A soft hyphen and a zero-width joiner are not separators.
    for text in ["Anna\u{AD}Maria", "Anna\u{200D}Maria"] {
        assert!(strict.identifier(text).is_err());
        assert_eq!(lenient.identifier(text).unwrap(), "ANNAMARIA");
    }
}

/// No character converts but the letters of the data, `A` to `Z`, and the
/// punctuation that the standard gives a rule for. The output is `A` to `Z`.
#[test]
fn nothing_else_converts() {
    let rows = rows();
    let mut letters: BTreeSet<char> = ('A'..='Z').chain('a'..='z').collect();
    for row in rows.iter().filter(|row| row.spellings().is_some()) {
        letters.insert(row.letter);
        let mut small = row.letter.to_lowercase();
        if let (Some(small), None) = (small.next(), small.next()) {
            letters.insert(small);
        }
    }
    // The apostrophes, the other punctuation that is left out, and the
    // soft sign.
    let mut unwritten: BTreeSet<char> =
        "'`\u{B4}\u{2BB}\u{2BC}\u{2018}\u{2019}!\"#%&()*./:;?@[\\]_{}\u{A1}\u{AB}\u{B7}\
         \u{BB}\u{BF}\u{201A}\u{201C}\u{201D}\u{201E}\u{2026}\u{2039}\u{203A}ьЬ"
            .chars()
            .collect();
    unwritten.extend(separators());
    let default = Icao9303::default();
    for scalar in '\0'..=char::MAX {
        let mut buffer = [0; 4];
        let text: &str = scalar.encode_utf8(&mut buffer);
        match default.identifier(text) {
            Ok(output) if output.is_empty() => {
                assert!(unwritten.contains(&scalar), "{scalar:?} is left out");
            }
            Ok(output) => {
                assert!(letters.contains(&scalar), "{scalar:?} converts to {output}");
                assert!(output.bytes().all(|byte| byte.is_ascii_uppercase()));
            }
            Err(unmapped) => {
                assert!(!letters.contains(&scalar), "{scalar:?}");
                assert!(!unwritten.contains(&scalar), "{scalar:?}");
                assert_eq!((unmapped.character, unmapped.byte_offset), (scalar, 0));
            }
        }
    }
}

/// The examples of section 4.6 and of Appendix B to Part 3.
#[test]
fn the_examples_of_the_standard_convert_as_it_says() {
    assert_eq!(mrz("und", "D’ARTAGNAN"), "DARTAGNAN");
    assert_eq!(mrz("und", "D'ARTAGNAN"), "DARTAGNAN");
    assert_eq!(mrz("und", "MARIE-ELISE"), "MARIE<ELISE");
    assert_eq!(mrz("und", "ANNA, MARIA"), "ANNA<MARIA");

    let default = Icao9303::default();
    let (primary, secondary) = "ERIKSSON, ANNA MARIA".split_once(',').unwrap();
    assert_eq!(
        default.name(primary, secondary).unwrap(),
        "ERIKSSON<<ANNA<MARIA"
    );

    // The appendix writes `Ñ` with its escape, `NXX`.
    let escaped = default.with_alternative(Alternative::Escaped);
    assert_eq!(escaped.name("CAÑON", "Térèsa").unwrap(), "CANXXON<<TERESA");
    assert_eq!(default.name("CAÑON", "Térèsa").unwrap(), "CANON<<TERESA");
    assert_eq!(
        default.name_variants("CAÑON", "Térèsa").unwrap(),
        ["CANON<<TERESA", "CANXXON<<TERESA"]
    );
}

#[test]
fn small_letters_and_decomposed_letters_read_as_capitals_do() {
    for (language, composed, decomposed) in [
        (
            "de",
            "Jürgen Müller-Lüdenscheidt",
            "Ju\u{308}rgen Mu\u{308}ller-Lu\u{308}denscheidt",
        ),
        ("es", "Begoña Núñez", "Begon\u{303}a Nu\u{301}n\u{303}ez"),
        ("sv", "Åsa Sjöström", "A\u{30a}sa Sjo\u{308}stro\u{308}m"),
        (
            "tr",
            "İbrahim Çağlayan",
            "I\u{307}brahim C\u{327}ag\u{306}layan",
        ),
        ("ro", "Ștefan Țiriac", "S\u{326}tefan T\u{326}iriac"),
        ("uk", "Їжакевич Йосип", "І\u{308}жакевич И\u{306}осип"),
        ("ru", "Фёдор Королёв", "Фе\u{308}дор Короле\u{308}в"),
        ("mk", "Ѓорѓи Ќосев", "Г\u{301}орг\u{301}и К\u{301}осев"),
        ("be", "Быкаў", "Быкау\u{306}"),
    ] {
        let expected = mrz(language, composed);
        assert_eq!(mrz(language, decomposed), expected, "{composed}");
        for text in [composed, decomposed] {
            assert_eq!(mrz(language, &text.to_uppercase()), expected, "{text}");
            assert_eq!(mrz(language, &text.to_lowercase()), expected, "{text}");
        }
    }
    assert_eq!(
        mrz("de", "Jürgen Müller-Lüdenscheidt"),
        "JUERGEN<MUELLER<LUEDENSCHEIDT"
    );
    assert_eq!(mrz("tr", "İbrahim Çağlayan"), "IBRAHIM<CAGLAYAN");
    assert_eq!(mrz("tr", "IŞIK ışık"), "ISIK<ISIK");
    assert_eq!(mrz("de", "Weiß WEIẞ"), "WEISS<WEISS");
}

#[test]
fn the_parts_of_a_name_are_joined_with_one_filler() {
    for (input, expected) in [
        ("Anna Maria", "ANNA<MARIA"),
        ("Anna  Maria", "ANNA<MARIA"),
        ("  Anna\tMaria\u{A0}Luisa \n", "ANNA<MARIA<LUISA"),
        ("Jean-Pierre", "JEAN<PIERRE"),
        ("Jean - Pierre", "JEAN<PIERRE"),
        ("Jean–Pierre", "JEAN<PIERRE"),
        ("-Jean-", "JEAN"),
        ("Anna,Maria", "ANNA<MARIA"),
        (", Anna ,", "ANNA"),
        // An apostrophe and other punctuation join what they stand between.
        ("O'Connor", "OCONNOR"),
        ("O’Connor", "OCONNOR"),
        ("Oʻahu", "OAHU"),
        ("d`Artagnan", "DARTAGNAN"),
        ("St. John", "ST<JOHN"),
        ("J.R.R. Tolkien", "JRR<TOLKIEN"),
        ("Smith (Jones)", "SMITH<JONES"),
        ("Иван «Ваня»", "IVAN<VANIA"),
        ("Col·lectiu", "COLLECTIU"),
        ("A/B", "AB"),
        ("", ""),
        (" - , ", ""),
        ("...", ""),
    ] {
        assert_eq!(mrz("und", input), expected, "{input:?}");
    }
}

#[test]
fn two_identifiers_are_joined_with_two_fillers() {
    let default = Icao9303::default();
    for (primary, secondary, expected) in [
        ("Eriksson", "Anna Maria", "ERIKSSON<<ANNA<MARIA"),
        ("van der Berg", "Jan-Willem", "VAN<DER<BERG<<JAN<WILLEM"),
        (" Eriksson, ", " Anna ", "ERIKSSON<<ANNA"),
        // One identifier stands alone, whichever it is.
        ("Sukarno", "", "SUKARNO"),
        ("", "Sukarno", "SUKARNO"),
        ("Sukarno", " . ", "SUKARNO"),
        ("-", "Sukarno", "SUKARNO"),
        ("", "", ""),
    ] {
        assert_eq!(default.name(primary, secondary).unwrap(), expected);
        let mut written = String::new();
        default
            .write_name(primary, secondary, &mut written)
            .unwrap();
        assert_eq!(written, expected);
        assert_eq!(
            default.name_variants(primary, secondary).unwrap(),
            [expected]
        );
    }
}

/// A digit, a symbol, and a letter of a script without a table each stop
/// the conversion. The output never holds `?`.
#[test]
fn a_character_outside_the_tables_is_an_error() {
    for (input, character, byte_offset) in [
        ("John 3", '3', 5),
        ("Jo<hn", '<', 2),
        ("ANNA<MARIA", '<', 4),
        ("A+B", '+', 1),
        ("Smith$", '$', 5),
        ("Smith\u{AD}son", '\u{AD}', 5),
        ("Ελένη", 'Ε', 0),
        ("Müller 博文", '博', 8),
        ("محمد", 'م', 0),
        ("Anna 🙂", '🙂', 5),
        // Letters of Latin and Cyrillic that the tables do not have.
        ("Nguyễn", 'ễ', 4),
        ("Әлия", 'Ә', 0),
        ("Гауһар", 'һ', 6),
        // A combining mark that does not make a letter of the tables.
        ("Ива\u{301}н", '\u{301}', 6),
        ("Mu\u{308}\u{301}ller", '\u{301}', 4),
        ("\u{308}", '\u{308}', 0),
        ("ſ", 'ſ', 0),
    ] {
        let expected = UnmappedCharacter {
            character,
            byte_offset,
        };
        assert_eq!(identifier("und", input), Err(expected), "{input}");
        assert!(input[byte_offset..].starts_with(character));
    }
    let default = Icao9303::default();
    let in_primary = Icao9303Error::Primary(UnmappedCharacter {
        character: '1',
        byte_offset: 1,
    });
    let in_secondary = Icao9303Error::Secondary(UnmappedCharacter {
        character: '2',
        byte_offset: 0,
    });
    assert_eq!(default.name("A1", "2B"), Err(in_primary));
    assert_eq!(default.name("A", "2B"), Err(in_secondary));
    assert_eq!(default.name_variants("A", "2B"), Err(in_secondary));
    assert_eq!(
        in_primary.to_string(),
        "primary identifier: unmapped character '1' at byte 1"
    );
    assert_eq!(
        in_secondary.to_string(),
        "secondary identifier: unmapped character '2' at byte 0"
    );
    assert_eq!(
        Icao9303Error::TooManyVariants.to_string(),
        "the name has more than 1024 combinations of spellings"
    );
    assert_eq!(
        Icao9303Error::Output.to_string(),
        "the output refused a write"
    );
    // The text names the cause, so a chain of sources would print it twice.
    assert!(std::error::Error::source(&in_primary).is_none());
    assert!(std::error::Error::source(&Icao9303Error::Output).is_none());
}

/// Each place where the crate does not write what the eighth edition
/// prints. `src/icao.rs` gives the reason for each.
#[test]
fn the_departures_from_the_printed_table_are_these() {
    // The soft sign has no row. It is not written, and Bulgarian writes `Y`.
    assert_eq!(mrz("ru", "Игорь Татьяна"), "IGOR<TATIANA");
    assert_eq!(mrz("uk", "Донецьк"), "DONETSK");
    assert_eq!(mrz("be", "Васіль"), "VASIL");
    assert_eq!(mrz("bg", "Кьосев"), "KYOSEV");
    // U+0403 has no row. Its rule is printed at U+0492, which is kept.
    assert_eq!(mrz("mk", "Ѓорѓи"), "GJORGJI");
    assert_eq!(mrz("und", "Ѓорѓи"), "GORGI");
    assert_eq!(mrz("und", "Ғани"), "GANI");
    assert_eq!(mrz("mk", "Ғ"), "GJ");
    // U+040B has no row. Its rule is printed at U+04BA, which is an error.
    assert_eq!(mrz("sr", "Ћирић"), "CIRIC");
    assert_eq!(mrz("und", "Ћирић"), "CIRIC");
    for text in ["Һ", "һ"] {
        assert!(identifier("und", text).is_err());
    }
    // U+0402 is `D` as its code point says, whatever glyph the row shows.
    assert_eq!(mrz("sr", "Ђорђевић"), "DORDEVIC");
    // The standard prints `H` for Serbian `Г`, and so does the crate.
    assert_eq!(mrz("sr", "Гордана Хаџић"), "HORDANA<HADZIC");
    assert_eq!(mrz("be", "Ганна"), "HANNA");
    assert_eq!(mrz("uk", "Ганна"), "HANNA");
    assert_eq!(mrz("ru", "Ганна"), "GANNA");
    // Ukrainian `зг` is written by its two rows.
    assert_eq!(
        mrz("uk", "Згурський Розгон ЗГОРАНИ"),
        "ZHURSKYI<ROZHON<ZHORANY"
    );
    assert_eq!(mrz("uk", "з г"), "Z<H");
    assert_eq!(mrz("ru", "Згурский"), "ZGURSKII");
    // The Romanian letters with a comma below.
    assert_eq!(mrz("ro", "Ștefan Țiriac"), "STEFAN<TIRIAC");
    assert_eq!(mrz("ro", "Ştefan Ţiriac"), "STEFAN<TIRIAC");
    // Kept as printed: Belarusian `Ё` is `IO` in every place.
    assert_eq!(mrz("be", "Ёрш Алёна Кавалёў"), "IORSH<ALIONA<KAVALIOU");
}

/// Resolution 55 of 2010 of the Cabinet of Ministers of Ukraine, whose
/// rules table B takes over for Ukrainian. These are the examples of its
/// table and of its first note, as the Ukrainian locale also has them.
#[test]
fn ukrainian_names_follow_the_resolution_of_2010() {
    for (input, expected) in [
        ("Алушта", "ALUSHTA"),
        ("Андрій", "ANDRII"),
        ("Борщагівка", "BORSHCHAHIVKA"),
        ("Борисенко", "BORYSENKO"),
        ("Вінниця", "VINNYTSIA"),
        ("Володимир", "VOLODYMYR"),
        ("Гадяч", "HADIACH"),
        ("Богдан", "BOHDAN"),
        ("Згурський", "ZGHURSKYI"),
        ("Ґалаґан", "GALAGAN"),
        ("Ґорґани", "GORGANY"),
        ("Донецьк", "DONETSK"),
        ("Дмитро", "DMYTRO"),
        ("Рівне", "RIVNE"),
        ("Олег", "OLEH"),
        ("Есмань", "ESMAN"),
        ("Єнакієве", "YENAKIIEVE"),
        ("Гаєвич", "HAIEVYCH"),
        ("Короп'є", "KOROPIE"),
        ("Житомир", "ZHYTOMYR"),
        ("Жанна", "ZHANNA"),
        ("Жежелів", "ZHEZHELIV"),
        ("Закарпаття", "ZAKARPATTIA"),
        ("Казимирчук", "KAZYMYRCHUK"),
        ("Медвин", "MEDVYN"),
        ("Михайленко", "MYKHAILENKO"),
        ("Іванків", "IVANKIV"),
        ("Іващенко", "IVASHCHENKO"),
        ("Їжакевич", "YIZHAKEVYCH"),
        ("Кадиївка", "KADYIVKA"),
        ("Мар'їне", "MARINE"),
        ("Йосипівка", "YOSYPIVKA"),
        ("Стрий", "STRYI"),
        ("Олексій", "OLEKSII"),
        ("Київ", "KYIV"),
        ("Коваленко", "KOVALENKO"),
        ("Лебедин", "LEBEDYN"),
        ("Леонід", "LEONID"),
        ("Миколаїв", "MYKOLAIV"),
        ("Маринич", "MARYNYCH"),
        ("Ніжин", "NIZHYN"),
        ("Наталія", "NATALIIA"),
        ("Одеса", "ODESA"),
        ("Онищенко", "ONYSHCHENKO"),
        ("Полтава", "POLTAVA"),
        ("Петро", "PETRO"),
        ("Решетилівка", "RESHETYLIVKA"),
        ("Рибчинський", "RYBCHYNSKYI"),
        ("Суми", "SUMY"),
        ("Соломія", "SOLOMIIA"),
        ("Тернопіль", "TERNOPIL"),
        ("Троць", "TROTS"),
        ("Ужгород", "UZHHOROD"),
        ("Уляна", "ULIANA"),
        ("Фастів", "FASTIV"),
        ("Філіпчук", "FILIPCHUK"),
        ("Харків", "KHARKIV"),
        ("Христина", "KHRYSTYNA"),
        ("Біла Церква", "BILA<TSERKVA"),
        ("Стеценко", "STETSENKO"),
        ("Чернівці", "CHERNIVTSI"),
        ("Шевченко", "SHEVCHENKO"),
        ("Шостка", "SHOSTKA"),
        ("Кишеньки", "KYSHENKY"),
        ("Щербухи", "SHCHERBUKHY"),
        ("Гоща", "HOSHCHA"),
        ("Гаращенко", "HARASHCHENKO"),
        ("Юрій", "YURII"),
        ("Корюківка", "KORIUKIVKA"),
        ("Яготин", "YAHOTYN"),
        ("Ярошенко", "YAROSHENKO"),
        ("Костянтин", "KOSTIANTYN"),
        ("Знам'янка", "ZNAMIANKA"),
        ("Феодосія", "FEODOSIIA"),
        ("Згорани", "ZGHORANY"),
        ("Розгон", "ROZGHON"),
    ] {
        // The resolution is Ukraine's own rule. The table of the standard
        // differs from it in `зг` alone.
        assert_eq!(national("uk", input), expected, "{input}");
        assert_eq!(national("uk_UA", &input.to_uppercase()), expected);
        assert_eq!(national("uk-UA", &input.to_lowercase()), expected);
        assert_eq!(mrz("uk", input), expected.replace("ZGH", "ZH"), "{input}");
    }
}

/// `Є Ї Й Ю Я` are `YE YI Y YU YA` as the first letter of a name component,
/// and `IE I I IU IA` elsewhere. A component starts at the start of the
/// identifier and after a separator.
#[test]
fn ukrainian_letters_at_the_start_of_a_word() {
    for (input, expected) in [
        ("Єва", "YEVA"),
        ("Їжак", "YIZHAK"),
        ("Йосип", "YOSYP"),
        ("Юрій", "YURII"),
        ("Яна", "YANA"),
        ("ЯНА", "YANA"),
        ("яна", "YANA"),
        // After a space, a hyphen, or a comma, which start a name component.
        ("Ганна Юлія", "HANNA<YULIIA"),
        ("Ганна-Юлія", "HANNA<YULIIA"),
        ("Ганна, Юлія", "HANNA<YULIIA"),
        ("Нечуй-Левицький", "NECHUI<LEVYTSKYI"),
        ("Олена-Яна Євгенія", "OLENA<YANA<YEVHENIIA"),
        // Inside a name component, and after an apostrophe inside it,
        // whichever of the seven apostrophes was typed.
        ("Мар'яна", "MARIANA"),
        ("Мар’яна", "MARIANA"),
        ("Марʼяна", "MARIANA"),
        ("Мар`яна", "MARIANA"),
        ("Мар´яна", "MARIANA"),
        ("Мар‘яна", "MARIANA"),
        ("Марʻяна", "MARIANA"),
        ("Дем'ян Лук'яненко", "DEMIAN<LUKIANENKO"),
        ("В'ячеслав", "VIACHESLAV"),
        ("Соломія", "SOLOMIIA"),
        ("Гаєвський", "HAIEVSKYI"),
        ("Андрій", "ANDRII"),
        // Punctuation that is left out does not start a component. In
        // front of the first letter it changes nothing.
        ("\"Яна\"", "YANA"),
        ("'Яна'", "YANA"),
        ("О.Яна", "OIANA"),
        ("Стеф·юк", "STEFIUK"),
        // A decomposed letter.
        ("И\u{306}осип", "YOSYP"),
        ("і\u{308}жак", "YIZHAK"),
        ("Стрии\u{306}", "STRYI"),
    ] {
        assert_eq!(mrz("uk", input), expected, "{input}");
    }
    // The rule is Ukrainian only.
    assert_eq!(mrz("ru", "Юлия Яна Йошкар"), "IULIIA<IANA<IOSHKAR");
    assert_eq!(mrz("be", "Юлія Яна"), "IULIIA<IANA");
    assert_eq!(mrz("bg", "Юлия Янев"), "IULIIA<IANEV");
    // The two identifiers are read apart: each starts a word.
    let ukrainian = converter("uk");
    assert_eq!(
        ukrainian.name("Яременко", "Юлія").unwrap(),
        "YAREMENKO<<YULIIA"
    );
    assert_eq!(ukrainian.name("Маяк", "Юрій").unwrap(), "MAIAK<<YURII");
}

/// Names in each language that table B has spellings for, and in Russian,
/// which has the table as it stands.
#[test]
fn names_convert_by_the_rules_of_their_language() {
    for (language, input, expected) in [
        ("be", "Ганна Сяргееўна", "HANNA<SIARHEEUNA"),
        ("be", "Алёна Кавалёва", "ALIONA<KAVALIOVA"),
        ("be", "Васіль Быкаў", "VASIL<BYKAU"),
        ("be", "Міхась Жыткевіч", "MIKHAS<ZHYTKEVICH"),
        ("be", "Дар'я Шчасная", "DARIA<SHCHASNAIA"),
        ("bg", "Георги Иванов", "GEORGI<IVANOV"),
        ("bg", "Щерев", "SHTEREV"),
        ("bg", "Цветелина Чавдарова", "TSVETELINA<CHAVDAROVA"),
        // The table's spelling. Bulgaria's own table writes `DIMITAR`.
        ("bg", "Димитър", "DIMITIER"),
        ("mk", "Ѓорѓи Ќосев", "GJORGJI<KJOSEV"),
        ("mk", "Џамбазов", "DJAMBAZOV"),
        ("mk", "Христијан Цветковски", "HRISTIJAN<CVETKOVSKI"),
        ("mk", "Љубица Жаклина Шаќири", "LJUBICA<ZHAKLINA<SHAKJIRI"),
        ("mk", "Ѕвонко Чавдар", "DZVONKO<CHAVDAR"),
        ("sr", "Милош Ђорђевић", "MILOS<DORDEVIC"),
        ("sr", "Гордана Живковић", "HORDANA<ZIVKOVIC"),
        ("sr", "Љиљана Његош", "LJILJANA<NJEHOS"),
        ("sr", "Џајић Хаџић Цветковић", "DZAJIC<HADZIC<CVETKOVIC"),
        ("sr", "Чедомир Шабан", "CEDOMIR<SABAN"),
        ("uk", "Наталія Згурська", "NATALIIA<ZHURSKA"),
        ("uk", "Ганна-Марія Ковальчук", "HANNA<MARIIA<KOVALCHUK"),
        ("ru", "Подъячев", "PODIEIACHEV"),
        ("ru", "Фёдор Щукин", "FEDOR<SHCHUKIN"),
        ("ru", "Юлия Цой", "IULIIA<TSOI"),
        ("ru", "Наталья Хрущёва", "NATALIA<KHRUSHCHEVA"),
        ("ru", "Эльвира Крылова", "ELVIRA<KRYLOVA"),
        // The Latin letters are the same in every language.
        ("uk", "Zoë Müller", "ZOE<MUELLER"),
        ("pl", "Łukasz Żółkiewski", "LUKASZ<ZOLKIEWSKI"),
        ("cs", "Jiří Dvořák", "JIRI<DVORAK"),
        ("is", "Þórður Æsa Guðrún", "THORDUR<AESA<GUDRUN"),
        ("da", "Søren Kierkegård", "SOEREN<KIERKEGAARD"),
        ("fr", "Œuvre Noël", "OEUVRE<NOEL"),
        ("nl", "Ĳsbrand", "IJSBRAND"),
    ] {
        assert_eq!(mrz(language, input), expected, "{language} {input}");
    }
}

#[test]
fn a_locale_name_selects_the_language() {
    for name in ["uk", "uk_UA", "uk-UA", "UK-ua", "uk_UA.UTF-8"] {
        assert_eq!(mrz(name, "Гуляй"), "HULIAI", "{name}");
    }
    for name in ["sr", "sr_RS", "sr-ME", "sr_RS@latin", "sr_RS.UTF-8@latin"] {
        assert_eq!(mrz(name, "Жижић"), "ZIZIC", "{name}");
    }
    for name in ["be", "be_BY", "be_BY@latin"] {
        assert_eq!(mrz(name, "Ёлкін"), "IOLKIN", "{name}");
    }
    for name in ["bg", "bg_BG"] {
        assert_eq!(mrz(name, "Щ"), "SHT", "{name}");
    }
    for name in ["mk", "mk_MK"] {
        assert_eq!(mrz(name, "Ќ"), "KJ", "{name}");
    }
    // Any other locale has the tables without exceptions.
    for name in ["ru", "ru_UA", "de_DE", "kk", "C", "POSIX", "und"] {
        assert!(Icao9303::new(name).is_ok(), "{name}");
        assert_eq!(
            mrz(name, "Гуляй Жижић Ёлкін Щ Ќ"),
            "GULIAI<ZHIZHIC<ELKIN<SHCH<K"
        );
    }
    for name in ["", "ua", "uk_XX", "ukr", "not-a-locale", "uk UA", "zh-Hans"] {
        assert_eq!(
            Icao9303::new(name).err(),
            Some(TransliterationError::UnknownLocale),
            "{name}"
        );
    }
}

#[test]
fn the_variants_are_every_combination_once_and_in_order() {
    let default = Icao9303::default();
    assert_eq!(
        default.name_variants("Smith", "John").unwrap(),
        ["SMITH<<JOHN"]
    );
    assert_eq!(
        default.name_variants("Müller", "Jörg").unwrap(),
        [
            "MUELLER<<JOERG",
            "MUELLER<<JORG",
            "MULLER<<JOERG",
            "MULLER<<JORG",
            "MUXXLLER<<JOERG",
            "MUXXLLER<<JORG",
        ]
    );
    assert_eq!(
        default.name_variants("Åström", "Åke").unwrap(),
        [
            "AASTROEM<<AAKE",
            "AASTROEM<<AKE",
            "AASTROM<<AAKE",
            "AASTROM<<AKE",
            "ASTROEM<<AAKE",
            "ASTROEM<<AKE",
            "ASTROM<<AAKE",
            "ASTROM<<AKE",
        ]
    );
    // `AA` and `A`, or `A` and `AA`: one spelling, listed once.
    assert_eq!(
        default.name_variants("ÅÅ", "").unwrap(),
        ["AA", "AAA", "AAAA"]
    );
    assert_eq!(
        default.name_variants("Ää", "").unwrap(),
        ["AA", "AAE", "AEA", "AEAE"]
    );

    for (primary, secondary) in [
        ("Müller-Lüdenscheidt", "Jürgen Äneas"),
        ("Peña Güell", "Íñigo"),
        ("Åkesson", "Björn Östen"),
    ] {
        let variants = default.name_variants(primary, secondary).unwrap();
        assert!(variants.windows(2).all(|pair| pair[0] < pair[1]));
        // The setting that picks one spelling picks one of these.
        for alternative in [Alternative::First, Alternative::Plain, Alternative::Escaped] {
            let chosen = default.with_alternative(alternative);
            let name = chosen.name(primary, secondary).unwrap();
            assert!(variants.contains(&name), "{name}");
            assert_eq!(chosen.name_variants(primary, secondary).unwrap(), variants);
        }
    }
    assert_eq!(
        default
            .name_variants("Müller-Lüdenscheidt", "Jürgen Äneas")
            .unwrap()
            .len(),
        3 * 3 * 3 * 2
    );

    // The language applies to the variants.
    assert_eq!(
        converter("uk")
            .name_variants("Гончаренко", "Zoë Jörg")
            .unwrap(),
        ["HONCHARENKO<<ZOE<JOERG", "HONCHARENKO<<ZOE<JORG"]
    );
}

#[test]
fn a_name_with_too_many_variants_is_an_error() {
    let default = Icao9303::default();
    assert_eq!(Icao9303::MAX_VARIANTS, 1024);
    // 2^10 is the limit, and 3^6 is 729.
    assert_eq!(
        default.name_variants(&"ö".repeat(10), "").unwrap().len(),
        1024
    );
    assert_eq!(default.name_variants("öööööö", "ñäåö").unwrap().len(), 1024);
    assert_eq!(
        default.name_variants(&"ü ".repeat(6), "").unwrap().len(),
        729
    );
    for (primary, secondary) in [
        ("ööööööööööö", ""),
        ("öööööö", "ñäåöö"),
        ("üüüüüüü", ""),
        ("öööööööööö", "ü"),
    ] {
        assert_eq!(
            default.name_variants(primary, secondary),
            Err(Icao9303Error::TooManyVariants),
            "{primary} {secondary}"
        );
        // One spelling of such a name is no problem.
        assert!(default.name(primary, secondary).is_ok());
    }
    // A very long name fails at once, and does not overflow the count.
    let long = "ü".repeat(100_000);
    assert_eq!(
        default.name_variants(&long, &long),
        Err(Icao9303Error::TooManyVariants)
    );
    // An unmapped character is reported first when it comes first.
    let unmapped = UnmappedCharacter {
        character: '1',
        byte_offset: 0,
    };
    assert_eq!(
        default.name_variants("1", &long),
        Err(Icao9303Error::Primary(unmapped))
    );
}

/// A sink with room for `N` bytes.
struct Fixed<const N: usize> {
    bytes: [u8; N],
    used: usize,
}

impl<const N: usize> Write for Fixed<N> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.used + text.len();
        self.bytes
            .get_mut(self.used..end)
            .ok_or(fmt::Error)?
            .copy_from_slice(text.as_bytes());
        self.used = end;
        Ok(())
    }
}

#[test]
fn a_name_is_written_to_any_sink() {
    let escaped = Icao9303::default().with_alternative(Alternative::Escaped);
    let mut sink = Fixed::<15> {
        bytes: [0; 15],
        used: 0,
    };
    escaped.write_name("CAÑON", "Térèsa", &mut sink).unwrap();
    assert_eq!(&sink.bytes[..sink.used], b"CANXXON<<TERESA");

    // A sink that is too small refuses a write, and keeps what it took.
    let mut small = Fixed::<8> {
        bytes: [0; 8],
        used: 0,
    };
    assert_eq!(
        escaped.write_name("CAÑON", "Térèsa", &mut small),
        Err(Icao9303Error::Output)
    );
    assert_eq!(&small.bytes[..small.used], b"CANXXON");

    // Nothing is written for a name with an unmapped character.
    let mut untouched = String::from("kept");
    let error = escaped.write_name("Cañon", "Teresa 2", &mut untouched);
    assert!(matches!(error, Err(Icao9303Error::Secondary(_))));
    assert_eq!(untouched, "kept");
}

fn lenient(language: &str) -> Icao9303 {
    converter(language).with_strictness(Strictness::Lenient)
}

/// Converts a name leniently, and checks that the other ways to convert it
/// agree.
fn lenient_name(language: &str, primary: &str, secondary: &str) -> String {
    let mrz = lenient(language);
    let name = mrz.name(primary, secondary).unwrap();
    let mut written = String::new();
    mrz.write_name(primary, secondary, &mut written).unwrap();
    assert_eq!(written, name, "{primary} {secondary}");
    let variants = mrz.name_variants(primary, secondary).unwrap();
    assert!(variants.contains(&name), "{primary} {secondary}");
    if secondary.is_empty() {
        assert_eq!(mrz.identifier(primary).unwrap(), name, "{primary}");
    }
    name
}

/// The letters of the ordinary spelling of `text`, in capitals.
fn ordinary_capitals(text: &str) -> String {
    Transliterator::default()
        .with_unmapped(Unmapped::Drop)
        .transliterate(text)
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_uppercase())
        .collect()
}

/// A lenient conversion writes what a strict one does where that
/// succeeds. Any other character has the letters of its ordinary spelling,
/// or nothing. It is an error only when it is a letter that this build has
/// no spelling for.
#[test]
fn a_lenient_conversion_fails_only_for_a_letter_without_a_spelling() {
    let strict = Icao9303::default();
    let lenient = strict.with_strictness(Strictness::Lenient);
    let ordinary = Transliterator::default();
    let (mut converted, mut failed) = (0, 0);
    for scalar in '\0'..=char::MAX {
        let mut buffer = [0; 4];
        let text: &str = scalar.encode_utf8(&mut buffer);
        match (lenient.identifier(text), strict.identifier(text)) {
            (Ok(output), Ok(expected)) => assert_eq!(output, expected, "{scalar:?}"),
            (Ok(output), Err(_)) if output.is_empty() => {}
            (Ok(output), Err(_)) => {
                assert_eq!(output, ordinary_capitals(text), "{scalar:?}");
                converted += 1;
            }
            (Err(unmapped), strict) => {
                assert!(strict.is_err(), "{scalar:?}");
                assert_eq!((unmapped.character, unmapped.byte_offset), (scalar, 0));
                assert!(ordinary.try_transliterate(text).is_err(), "{scalar:?}");
                failed += 1;
            }
        }
    }
    // The build without script tables still has the Latin letters.
    assert!(converted > 500, "{converted}");
    // No build spells every letter of Unicode.
    assert!(failed > 0);
}

/// A letter without a spelling is an error with its place in the name, and
/// nothing of the name is written.
#[cfg(feature = "all-scripts")]
#[test]
fn lenient_names_a_letter_that_it_cannot_spell() {
    let lenient = Icao9303::default().with_strictness(Strictness::Lenient);
    // U+9FB3 is an ideograph that the tables of this crate do not have.
    let unmapped = lenient.identifier("王\u{9FB3}").unwrap_err();
    assert_eq!((unmapped.character, unmapped.byte_offset), ('\u{9FB3}', 3));
    let error = lenient.name("王", "小\u{9FB3}明").unwrap_err();
    let Icao9303Error::Secondary(unmapped) = error else {
        panic!("{error:?}")
    };
    assert_eq!((unmapped.character, unmapped.byte_offset), ('\u{9FB3}', 3));
    let mut written = String::new();
    assert!(lenient
        .write_name("王", "小\u{9FB3}明", &mut written)
        .is_err());
    assert_eq!(written, "");
    // A mark without a spelling adds nothing, and an emoji is left out.
    assert_eq!(
        lenient.identifier("\u{1F600}\u{FE0F} Anna").unwrap(),
        "ANNA"
    );
}

/// A build without the rules of a locale does not spell by other rules: a
/// letter outside the tables is an error, as for a strict converter.
#[cfg(not(feature = "el"))]
#[test]
fn lenient_needs_the_rules_of_its_locale() {
    let greek = Icao9303::new("el")
        .unwrap()
        .with_strictness(Strictness::Lenient);
    let unmapped = greek.identifier("Anna Ελένη").unwrap_err();
    assert_eq!((unmapped.character, unmapped.byte_offset), ('Ε', 5));
    // The tables, and what is not a letter, are as in every build.
    assert_eq!(greek.identifier("Müller-Çelik 2").unwrap(), "MUELLER<CELIK");
}

/// What is not a letter is left out, and a filler is written only between
/// two parts that are.
#[test]
fn lenient_leaves_out_what_is_not_a_letter() {
    for (primary, secondary, expected) in [
        ("Anna 2", "", "ANNA"),
        ("2 Anna", "", "ANNA"),
        ("Anna 2 Maria", "", "ANNA<MARIA"),
        ("Anna2Maria", "", "ANNAMARIA"),
        ("Anna", "3", "ANNA"),
        ("7", "Anna", "ANNA"),
        ("Smith", "John 3rd", "SMITH<<JOHN<RD"),
        // A Roman numeral is a letter that stands for a number.
        ("Smith", "John \u{2162}", "SMITH<<JOHN<III"),
        ("A<<B", "", "A<B"),
        ("\u{20AC}uro $", "+", "URO"),
        ("\u{1F600}", "\u{1F600}", ""),
        ("123", "", ""),
        // A stress mark on a Cyrillic letter is not a row of the table.
        ("\u{416}\u{435}\u{301}\u{43D}\u{44F}", "", "ZHENIA"),
        // U+10FFFF is a noncharacter, which nothing maps.
        ("A\u{10FFFF}B", "", "AB"),
    ] {
        assert_eq!(
            lenient_name("C", primary, secondary),
            expected,
            "{primary:?} {secondary:?}"
        );
    }
    for text in ["Anna 2", "A<<B", "\u{1F600}", "A\u{10FFFF}B"] {
        assert!(Icao9303::default().identifier(text).is_err(), "{text:?}");
    }
}

/// A Latin letter outside table A is written without its marks, in every
/// build.
#[test]
fn lenient_writes_latin_letters_outside_the_table() {
    for (primary, secondary, expected) in [
        ("Nguy\u{1EC5}n", "V\u{103}n An", "NGUYEN<<VAN<AN"),
        ("H\u{1ED3}", "Ch\u{ED} Minh", "HO<<CHI<MINH"),
        // The table letters around the run keep their alternatives.
        ("M\u{FC}ller", "Tr\u{1EA7}n", "MUELLER<<TRAN"),
    ] {
        assert_eq!(lenient_name("C", primary, secondary), expected);
    }
    let variants = lenient("C").name_variants("M\u{FC}ller", "Tr\u{1EA7}n");
    assert_eq!(
        variants.unwrap(),
        ["MUELLER<<TRAN", "MULLER<<TRAN", "MUXXLLER<<TRAN"]
    );
}

/// Letters of other scripts have the spelling of the locale's converter.
#[cfg(feature = "all-scripts")]
#[test]
fn lenient_writes_the_ordinary_spelling_of_other_scripts() {
    for (language, primary, secondary, expected) in [
        // Kazakh letters between letters of table B.
        (
            "C",
            "Назарбаев",
            "Нұрсұлтан Әбішұлы",
            "NAZARBAEV<<NURSULTAN<ABISHULY",
        ),
        ("C", "Һади", "", "HADI"),
        ("C", "Δημήτρης", "", "DIMITRIS"),
        ("C", "王", "小明", "WANG<<XIAOMING"),
        ("C", "김", "정은", "GIM<<JEONGEUN"),
        ("C", "राम", "कुमार", "RAM<<KUMAR"),
        ("C", "محمد", "عبد الله", "MHMD<<BD<ALLAH"),
    ] {
        assert_eq!(lenient_name(language, primary, secondary), expected);
    }
}

/// The language of the converter still applies to the letters of table B
/// that stand next to a letter outside it.
#[cfg(all(feature = "all-scripts", feature = "uk"))]
#[test]
fn lenient_keeps_the_language_of_the_converter() {
    assert_eq!(lenient_name("uk", "Яценко", "Юлія Қ"), "YATSENKO<<YULIIA<Q");
}

/// The Greek locale reads pairs of letters together, by ELOT 743.
#[cfg(feature = "el")]
#[test]
fn lenient_greek_follows_elot_743() {
    assert_eq!(
        lenient_name("el", "Παπαδόπουλος", "Ευάγγελος Μπάμπης"),
        "PAPADOPOULOS<<EVANGELOS<BAMPIS"
    );
    assert_eq!(lenient_name("el_GR", "ΘΕΟΔΩΡΟΣ", ""), "THEODOROS");
}

fn national(language: &str, text: &str) -> String {
    let mrz = converter(language).with_practice(Practice::National);
    let output = mrz.identifier(text).unwrap();
    let mut written = String::new();
    mrz.write_name(text, "", &mut written).unwrap();
    assert_eq!(written, output, "{text}");
    assert_eq!(mrz.name_variants(text, "").unwrap(), [output.as_str()]);
    output
}

/// Annex 1 to the Regulation on the issuing of Bulgarian identity documents
/// (decree 13 of 2010): every letter of the Bulgarian alphabet.
#[test]
fn bulgarian_practice_is_the_table_of_the_regulation() {
    let annex = [
        ('А', "A"),
        ('Б', "B"),
        ('В', "V"),
        ('Г', "G"),
        ('Д', "D"),
        ('Е', "E"),
        ('Ж', "ZH"),
        ('З', "Z"),
        ('И', "I"),
        ('Й', "Y"),
        ('К', "K"),
        ('Л', "L"),
        ('М', "M"),
        ('Н', "N"),
        ('О', "O"),
        ('П', "P"),
        ('Р', "R"),
        ('С', "S"),
        ('Т', "T"),
        ('У', "U"),
        ('Ф', "F"),
        ('Х', "H"),
        ('Ц', "TS"),
        ('Ч', "CH"),
        ('Ш', "SH"),
        ('Щ', "SHT"),
        ('Ъ', "A"),
        ('Ь', "Y"),
        ('Ю', "YU"),
        ('Я', "YA"),
    ];
    assert_eq!(annex.len(), 30);
    for (letter, spelling) in annex {
        let capital = letter.to_string();
        let small: String = letter.to_lowercase().collect();
        assert_eq!(national("bg", &capital), spelling, "{letter}");
        assert_eq!(national("bg_BG", &small), spelling, "{letter}");
    }
}

/// Names and the examples of the Bulgarian Transliteration Act of 2009,
/// whose table the regulation repeats. `ия` at the end of a name is `IA`.
#[test]
fn bulgarian_names_follow_the_bulgarian_rule() {
    for (text, expected) in [
        ("Димитър", "DIMITAR"),
        ("Йордан Янев", "YORDAN<YANEV"),
        ("Христо Ботев", "HRISTO<BOTEV"),
        ("Жельо Щерев", "ZHELYO<SHTEREV"),
        ("Юлия", "YULIA"),
        ("Мария", "MARIA"),
        ("МАРИЯ", "MARIA"),
        ("Мария-Луиза", "MARIA<LUIZA"),
        ("Илия Илиев", "ILIA<ILIEV"),
        // Inside a name the pair is written letter by letter.
        ("Юлиянова", "YULIYANOVA"),
        ("Иянов", "IYANOV"),
        ("Джурджев", "DZHURDZHEV"),
        ("Йорданка", "YORDANKA"),
        // Articles 5, 7, and 8 of the Act.
        ("София", "SOFIA"),
        ("Стара планина", "STARA<PLANINA"),
        ("Централен Балкан", "TSENTRALEN<BALKAN"),
        ("Горна Оряховица", "GORNA<ORYAHOVITSA"),
        ("Златни пясъци", "ZLATNI<PYASATSI"),
    ] {
        assert_eq!(national("bg", text), expected, "{text}");
    }
    // The tables of the standard, for the same names.
    assert_eq!(mrz("bg", "Димитър"), "DIMITIER");
    assert_eq!(mrz("bg", "Мария"), "MARIIA");
    assert_eq!(mrz("bg", "Йордан Янев"), "IORDAN<IANEV");
}

/// The setting changes nothing for a language without a rule of its own.
#[test]
fn national_practice_is_the_table_where_no_rule_differs() {
    let text = "Гуляй Жижић Ёлкін Щ Ќ Юрій Їжак Мария Димитър Згурський";
    for language in ["C", "ru", "mk", "be", "kk", "de"] {
        assert_eq!(national(language, text), mrz(language, text), "{language}");
    }
}

/// Serbia enters a name in Serbian Latin script, where `г` is `g`. Every
/// edition of the standard prints `H` for Serbian `Г`.
#[test]
fn serbian_practice_writes_g() {
    for (text, table, serbian) in [
        ("Гордана Живковић", "HORDANA<ZIVKOVIC", "GORDANA<ZIVKOVIC"),
        ("Гаврило Принцип", "HAVRILO<PRINCIP", "GAVRILO<PRINCIP"),
        ("Драган Ђорђевић", "DRAHAN<DORDEVIC", "DRAGAN<DORDEVIC"),
        ("Београд", "BEOHRAD", "BEOGRAD"),
        // Nothing else differs.
        (
            "Џајић Хаџић Цветковић",
            "DZAJIC<HADZIC<CVETKOVIC",
            "DZAJIC<HADZIC<CVETKOVIC",
        ),
    ] {
        assert_eq!(mrz("sr", text), table, "{text}");
        for name in ["sr", "sr_RS", "sr-ME", "sr_RS@latin"] {
            assert_eq!(national(name, text), serbian, "{text}");
        }
    }
}

/// Ukraine writes `зг` as `ZGH`. The rows of the table give `ZH`.
#[test]
fn ukrainian_practice_writes_zgh() {
    for (text, table, ukrainian) in [
        ("Згурський", "ZHURSKYI", "ZGHURSKYI"),
        ("Розгон ЗГОРАНИ", "ROZHON<ZHORANY", "ROZGHON<ZGHORANY"),
        ("Наталія Згурська", "NATALIIA<ZHURSKA", "NATALIIA<ZGHURSKA"),
        // Two words are not the pair.
        ("з г", "Z<H", "Z<H"),
        ("Житомир", "ZHYTOMYR", "ZHYTOMYR"),
    ] {
        assert_eq!(mrz("uk", text), table, "{text}");
        assert_eq!(national("uk", text), ukrainian, "{text}");
    }
    // Only the Ukrainian language has the rule.
    assert_eq!(national("ru", "Згурский"), "ZGURSKII");
}
