//! Characters that are spelled by their neighbours.
//!
//! Each file `data/reading-*.tsv` lists inputs of one script with the output
//! the crate gives. Its last column says what the line is there to show.

#![cfg(all(feature = "all-scripts", feature = "all-locales"))]

use text_transliterate::Transliterator;

/// Every data file, with its name for the messages.
const FILES: [(&str, &str); 10] = [
    ("arabic", include_str!("data/reading-arabic.tsv")),
    ("hebrew", include_str!("data/reading-hebrew.tsv")),
    ("indic", include_str!("data/reading-indic.tsv")),
    ("caucasus", include_str!("data/reading-caucasus.tsv")),
    ("chinese", include_str!("data/reading-chinese.tsv")),
    ("cyrillic", include_str!("data/reading-cyrillic.tsv")),
    ("greek", include_str!("data/reading-greek.tsv")),
    ("kana", include_str!("data/reading-kana.tsv")),
    ("korean", include_str!("data/reading-korean.tsv")),
    ("thai", include_str!("data/reading-thai.tsv")),
];

/// The lines of a data file that are not comments, as (locale, input,
/// output, note).
fn rows(file: &'static str) -> impl Iterator<Item = [&'static str; 4]> {
    file.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            columns
                .try_into()
                .unwrap_or_else(|_| panic!("a line does not have four columns: {line:?}"))
        })
}

fn converter(locale: &str) -> Transliterator {
    match locale {
        "-" => Transliterator::default(),
        name => Transliterator::new(name).unwrap(),
    }
}

#[test]
fn every_listed_input_gives_its_listed_output() {
    let mut failures = Vec::new();
    for (name, file) in FILES {
        let mut count = 0;
        for [locale, input, expected, note] in rows(file) {
            let output = converter(locale).transliterate(input);
            if output != expected {
                failures.push(format!(
                    "{name}: {input:?} [{locale}] gives {output:?}, expected {expected:?} ({note})"
                ));
            }
            count += 1;
        }
        assert!(count >= 20, "{name} lists only {count} inputs");
    }
    assert!(
        failures.is_empty(),
        "{} lines fail:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The general loop reads a character with the same modules as the fast
/// loop. A custom rule that matches nothing sends the text through it.
/// A rule that asks where a word starts or ends has to take the ends of the
/// text for the ends of a word. Each listed input is one or more whole
/// words, so it reads the same alone, between spaces, and between lines.
#[test]
fn an_input_reads_the_same_wherever_it_stands() {
    let mut failures = Vec::new();
    for (name, file) in FILES {
        for [locale, input, expected, _] in rows(file) {
            let converter = converter(locale);
            for (front, back) in [(" ", ""), ("", " "), (" ", " "), ("\n", "\n"), ("a ", " a")] {
                let text = format!("{front}{input}{back}");
                let output = converter.transliterate(&text);
                if *output != format!("{front}{expected}{back}") {
                    failures.push(format!(
                        "{name}: {input:?} [{locale}] between {front:?} and {back:?} gives {output:?}"
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} inputs read differently:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn the_general_loop_gives_the_same_output() {
    let rules = [("\u{10FFFF}", "")];
    for (name, file) in FILES {
        for [locale, input, expected, _] in rows(file) {
            let custom = converter(locale).with_rules(&rules).unwrap();
            assert_eq!(custom.transliterate(input), expected, "{name}: {input:?}");
        }
    }
}

/// A strict conversion gives the same text, and reports exactly the
/// characters that a lossy one writes as `?`.
#[test]
fn a_strict_conversion_agrees_with_a_lossy_one() {
    for (name, file) in FILES {
        for [locale, input, expected, _] in rows(file) {
            match converter(locale).try_transliterate(input) {
                Ok(output) => assert_eq!(output, expected, "{name}: {input:?}"),
                Err(error) => {
                    let position = input[..error.byte_offset].chars().count();
                    assert_eq!(input.chars().nth(position), Some(error.character));
                    assert!(
                        expected.contains('?'),
                        "{name}: {input:?} fails, and {expected:?} has no `?`"
                    );
                }
            }
        }
    }
}

/// Each prefix of an input converts without a panic, and to ASCII: a module
/// that reads ahead has to cope with a text that ends anywhere.
#[test]
fn every_prefix_of_an_input_converts_to_ascii() {
    for (_, file) in FILES {
        for [locale, input, _, _] in rows(file) {
            let converter = converter(locale);
            for (end, _) in input.char_indices() {
                assert!(converter.transliterate(&input[..end]).is_ascii());
            }
        }
    }
}

/// Every character of the data files, and what stands between words.
fn pool() -> Vec<char> {
    let mut pool: Vec<char> = FILES
        .iter()
        .flat_map(|(_, file)| rows(file))
        .flat_map(|[_, input, _, _]| input.chars())
        .collect();
    pool.extend([
        ' ',
        '-',
        '\'',
        'a',
        'B',
        '1',
        '\u{301}',
        '\u{200c}',
        '\u{200d}',
        '\u{10ffff}',
    ]);
    pool.sort_unstable();
    pool.dedup();
    pool
}

/// The locales of the data files.
fn locales() -> Vec<&'static str> {
    let mut locales: Vec<&str> = FILES
        .iter()
        .flat_map(|(_, file)| rows(file))
        .map(|[locale, _, _, _]| locale)
        .collect();
    locales.sort_unstable();
    locales.dedup();
    locales
}

/// A deterministic source of numbers.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}

/// The characters that are read together, in any order: the output is
/// ASCII, the two loops agree, and a strict conversion fails exactly where
/// a lossy one writes `?` for a character without a mapping.
#[test]
fn text_in_any_order_converts_the_same_way_in_both_loops() {
    let pool = pool();
    let rules = [("\u{10FFFE}", "")];
    let mut numbers = Numbers(0x1234_5678_9abc_def1);
    for locale in locales() {
        let converter = converter(locale);
        let general = converter.with_rules(&rules).unwrap();
        for _ in 0..40_000 {
            let text: String = (0..1 + numbers.below(9))
                .map(|_| pool[numbers.below(pool.len())])
                .collect();
            let output = converter.transliterate(&text);
            assert!(output.is_ascii(), "{text:?} gives {output:?}");
            assert!(
                output.len() <= text.len() * 8 + 8,
                "{text:?} gives {output:?}"
            );
            assert_eq!(
                general.transliterate(&text),
                output,
                "{text:?} with locale {locale}"
            );
            let mut written = String::new();
            converter
                .write_transliteration(&text, &mut written)
                .unwrap();
            assert_eq!(written, output, "{text:?} with locale {locale}");
            match converter.try_transliterate(&text) {
                Ok(strict) => assert_eq!(strict, output, "{text:?} with locale {locale}"),
                Err(error) => {
                    assert_eq!(
                        text[error.byte_offset..].chars().next(),
                        Some(error.character)
                    );
                    assert!(output.contains('?'), "{text:?} with locale {locale}");
                    assert_eq!(general.try_transliterate(&text), Err(error), "{text:?}");
                }
            }
        }
    }
}

/// The marks on a letter can come in any order. Unicode sorts them when it
/// normalizes text, and a keyboard gives them as they were typed.
#[test]
fn the_order_of_the_marks_on_a_letter_does_not_matter() {
    let is_mark = |scalar: char| matches!(scalar, '\u{591}'..='\u{5bd}' | '\u{5bf}' | '\u{5c1}'..='\u{5c2}' | '\u{5c7}' | '\u{64b}'..='\u{655}' | '\u{670}');
    let mut checked = 0;
    for (name, file) in FILES {
        if !matches!(name, "arabic" | "hebrew") {
            continue;
        }
        for [locale, input, _, _] in rows(file) {
            // The same text with the marks of every letter in the opposite
            // order.
            let mut turned = String::new();
            let mut marks = Vec::new();
            for scalar in input.chars() {
                if is_mark(scalar) {
                    marks.push(scalar);
                } else {
                    turned.extend(marks.drain(..).rev());
                    turned.push(scalar);
                }
            }
            turned.extend(marks.drain(..).rev());
            if turned != input {
                let converter = converter(locale);
                assert_eq!(
                    converter.transliterate(&turned),
                    converter.transliterate(input),
                    "{input:?}"
                );
                checked += 1;
            }
        }
    }
    assert!(
        checked > 40,
        "only {checked} lines have two marks on a letter"
    );
}

/// Conversion takes time in proportion to the length of the text. A rule
/// that looked back to the start of the text would not finish these: each
/// is one character or one line of the data, repeated to 60,000 bytes.
#[test]
fn long_text_is_read_in_one_pass() {
    let mut units: Vec<String> = pool().into_iter().map(String::from).collect();
    for (_, file) in FILES {
        units.extend(
            rows(file)
                .step_by(7)
                .map(|[_, input, _, _]| input.to_string()),
        );
    }
    let neutral = Transliterator::default();
    let started = std::time::Instant::now();
    let mut bytes = 0;
    for unit in units.iter().filter(|unit| !unit.is_empty()) {
        let text = unit.repeat(60_000 / unit.len() + 1);
        bytes += text.len();
        assert!(neutral.transliterate(&text).is_ascii());
    }
    // A debug build converts some megabytes a second. Quadratic time would
    // take hours.
    let seconds = started.elapsed().as_secs();
    assert!(seconds < 600, "{bytes} bytes took {seconds} seconds");
}
