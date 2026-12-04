//! Tests of the packed table and the fast loop. The compact script tables
//! serve as the reference for every character.

use super::super::reading::Reading;
use super::super::{compact_supplemental, Content, Standard, Strict, Unmapped};
use super::*;

use alloc::{boxed::Box, format, string::String, vec};
use core::fmt;

#[test]
fn ascii_prefix_length_stops_at_the_first_non_ascii_byte() {
    // Every placement of non-ASCII bytes within a word.
    for pattern in 0..=255u8 {
        let mut input = [0; 8];
        for (index, byte) in input.iter_mut().enumerate() {
            let high_bit = (pattern >> index & 1) << 7;
            *byte = high_bit | (b'A' + index as u8);
        }
        let length = input.iter().take_while(|byte| byte.is_ascii()).count();
        assert_eq!(ascii_prefix_len(input), length);
    }
}

#[test]
fn a_short_tail_ends_its_ascii_prefix_with_the_input() {
    let input = b"abcdefghij";
    for length in 0..=input.len() {
        let count = ascii_prefix_len(leading_word(&input[..length]));
        assert_eq!(count, length.min(8));
    }
}

/// A deterministic source of test input. The tests need variety, not
/// unpredictability, and a fixed sequence makes a failure reproducible.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }

    /// Text that mixes everything the fast loop tells apart: ASCII runs
    /// around the lengths where it changes strategy, characters of two,
    /// three, and four bytes, deletions, long replacements, characters
    /// without a mapping, and replacements that depend on their neighbours.
    fn text(&mut self, pieces: usize) -> String {
        const OTHER: [&str; 30] = [
            "Æ",
            "Щ",
            "ЩУКА",
            "Θ",
            "¾",
            "７",
            "é",
            "ß",
            "Ж",
            "привет",
            "你",
            "好世界",
            "か",
            "カナ",
            "مرحبا",
            "🚀",
            "½",
            "\u{308}",
            "\u{10ffff}",
            "\u{e000}",
            "…",
            "한글",
            // Characters that are read together (the `reading` module).
            "きょ",
            "ッ",
            "ジ",
            "ﾊﾟ",
            "\u{3099}",
            "ゞ",
            "々",
            "ァ",
        ];
        const RUNS: [usize; 16] = [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 200];
        let mut text = String::new();
        for _ in 0..pieces {
            for _ in 0..RUNS[self.below(RUNS.len())] {
                text.push(char::from(b' ' + self.below(95) as u8));
            }
            for _ in 0..self.below(4) {
                text.push_str(OTHER[self.below(OTHER.len())]);
            }
        }
        text
    }
}

/// A sink that accepts a limited number of bytes, like a fixed buffer.
struct Limited {
    text: String,
    limit: usize,
}

impl fmt::Write for Limited {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if self.text.len() + text.len() > self.limit {
            return Err(fmt::Error);
        }
        self.text.push_str(text);
        Ok(())
    }
}

/// What the general loop writes for `text`, with the neutral profile.
fn general<S: Sink>(engine: &Transliterator, text: &str, output: &mut S) -> Result<(), S::Error> {
    engine.append_general(text, output, &[])
}

#[test]
fn the_fast_loop_matches_the_general_loop_on_every_output_path() {
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for round in 0..3000 {
        let text = random.text(1 + round % 9);
        for engine in [
            Transliterator::default(),
            Transliterator::default().with_unmapped(Unmapped::Drop),
            Transliterator::default().with_content(Content::Names),
        ] {
            let mut expected = String::new();
            let Ok(()) = general(&engine, &text, &mut expected);
            assert!(expected.is_ascii());

            // The returned value. ASCII input is borrowed and never gets here.
            assert_eq!(engine.transliterate(&text), expected, "{text:?}");

            // Appending, with every amount of spare capacity near the need.
            for spare in [0, 1, 7, 8, 9, expected.len(), expected.len() + 8] {
                let mut output = String::with_capacity(3 + spare);
                output.push_str("<p>");
                engine.transliterate_into(&text, &mut output);
                assert_eq!(output.strip_prefix("<p>"), Some(&*expected), "{text:?}");
            }

            // A sink, and a sink that fails part of the way.
            let mut written = String::new();
            engine.write_transliteration(&text, &mut written).unwrap();
            assert_eq!(written, expected, "{text:?}");
            let mut limited = Limited {
                text: String::new(),
                limit: expected.len() / 2,
            };
            let result = engine.write_transliteration(&text, &mut limited);
            assert_eq!(result.is_err(), expected.len() > limited.limit);
            assert!(expected.starts_with(&limited.text), "{text:?}");

            // Strict conversion: the same text, or the same first error.
            let mut strict = String::new();
            let reference = general(&engine, &text, &mut Strict(&mut strict));
            match engine.try_transliterate(&text) {
                Ok(output) => {
                    assert_eq!(reference, Ok(()));
                    assert_eq!(output, strict, "{text:?}");
                }
                Err(error) => assert_eq!(reference, Err(error), "{text:?}"),
            }
        }
    }
}

#[test]
fn ascii_runs_of_every_length_are_copied_whole() {
    // Runs shorter and longer than a word, a block, and a long run, at
    // every offset that the buffer can be at when the run starts.
    let neutral = Transliterator::default();
    for length in 0..200 {
        let run: String = (0..length)
            .map(|index| char::from(b'a' + (index % 26) as u8))
            .collect();
        for lead in 0..9 {
            let prefix = "é".repeat(lead);
            for tail in ["ß", "你", "🚀", "\u{10ffff}"] {
                let input = format!("{prefix}{run}{tail}{run}");
                let converted = neutral.transliterate(tail);
                let expected = format!("{}{run}{converted}{run}", "e".repeat(lead));
                assert_eq!(neutral.transliterate(&input), expected);
            }
        }
    }
    assert_eq!(ascii_blocks(&[b'a'; 31]), 0);
    assert_eq!(ascii_blocks(&[b'a'; 40]), 32);
    assert_eq!(ascii_blocks(&[b'a'; 64]), 64);
    let mut bytes = [b'a'; 96];
    bytes[40] = 0x80;
    assert_eq!(ascii_blocks(&bytes), 32);
    let run = "a".repeat(63);
    assert_eq!(long_ascii_run(&run), None);
    assert_eq!(long_ascii_run(&format!("{run}\u{e9}")), None);
    let run = "a".repeat(100);
    assert_eq!(long_ascii_run(&run), Some((&run[..96], "aaaa")));
    let text = format!("{run}\u{e9}");
    assert_eq!(long_ascii_run(&text), Some((&text[..96], "aaaa\u{e9}")));
    assert_eq!(
        full_ascii_word("abcdefgh\u{e9}"),
        Some((b"abcdefgh", "\u{e9}"))
    );
    assert_eq!(full_ascii_word("abcdefg\u{e9}"), None);
    assert_eq!(full_ascii_word("abc"), None);
}

/// Pushes words of every counted length through a buffer and returns what
/// reached the sink. The bytes after the counted ones are not ASCII, and
/// must never be written.
fn pushed<const SIZE: usize>(mut buffer: AsciiChunk<'_, SIZE, String>) {
    for length in (0..=9).cycle().take(200) {
        let mut word = [0xff; 8];
        let counted = length.min(8);
        word[..counted].copy_from_slice(&b"abcdefgh"[..counted]);
        buffer.push(&word, length).unwrap();
        if length == 5 {
            buffer.sink().unwrap().push('|');
        }
    }
    buffer.sink().unwrap();
}

fn expected_pushes() -> String {
    let mut expected = String::new();
    for length in (0..=9).cycle().take(200) {
        expected.push_str(&"abcdefgh"[..length.min(8)]);
        if length == 5 {
            expected.push('|');
        }
    }
    expected
}

#[test]
fn chunks_of_any_size_write_every_byte_in_order() {
    fn written<const SIZE: usize>() -> String {
        let mut output = String::new();
        let mut bytes = [0; SIZE];
        pushed(AsciiChunk::new(&mut bytes, &mut output));
        output
    }
    let expected = expected_pushes();
    assert_eq!(written::<0>(), expected);
    assert_eq!(written::<7>(), expected);
    assert_eq!(written::<8>(), expected);
    assert_eq!(written::<9>(), expected);
    assert_eq!(written::<128>(), expected);
}

#[test]
fn corrupt_tables_read_as_unmapped_instead_of_panicking() {
    let mut output = String::new();
    write_ascii(&mut output, b"a\xffb\xc3").unwrap();
    assert_eq!(output, "a?b?");
    assert_eq!(record::<8>(&[0; 15], 1), None);
    assert_eq!(record::<8>(&[0; 16], usize::MAX), None);

    // Offsets past the output, inside a scalar, and rows cut short.
    for fill in [0x00, 0x01, 0x80, 0xff] {
        for length in [0, 3, 1023, 1024, 1031, 1032, 1047] {
            let table = RuleTable {
                records: Box::leak(vec![fill; length].into_boxed_slice()),
                output: "\u{e9}",
                sequences: &[("", "empty input")],
                ascii_starts: &[],
                lead_bytes: [u64::MAX; 4],
                standard: crate::engine::Standard::None,
            };
            for scalar in [
                '\u{80}',
                '\u{81}',
                '\u{17f}',
                '\u{180}',
                '\u{4f60}',
                '\u{10ffff}',
            ] {
                assert_eq!(table.scalar(scalar).unwrap_or_default(), "");
                assert_eq!(table.sequence(scalar, "\u{4f60}"), None);
            }
        }
    }
}

#[test]
fn packed_tables_have_valid_pages_and_ascii_replacements() {
    assert_eq!(scalars::PREFIX.len(), scalars::DIRECT_LIMIT * 8);
    assert_eq!(scalars::PAGES.len(), (0x110000 / 64) * 2);
    assert_eq!(scalars::BLOCKS.len() % (64 * 8), 0);
    let pages = scalars::BLOCKS.len() / (64 * 8);
    for entry in scalars::PAGES.chunks(2) {
        let page = u16::from_le_bytes([entry[0], entry[1]]);
        assert!(usize::from(page) < pages, "invalid page {page}");
    }
    assert_eq!(scalars::OUTPUTS[0], "");
    for entry in scalars::PREFIX.chunks(8).chain(scalars::BLOCKS.chunks(8)) {
        let length = usize::from(entry[7]);
        if length == 255 {
            let index = usize::from(u16::from_le_bytes([entry[0], entry[1]]));
            assert!(index < scalars::OUTPUTS.len(), "invalid output {index}");
        } else if length == 254 {
            let cased = usize::from(entry[6]);
            assert!((2..=6).contains(&cased));
            assert!(entry[..cased].is_ascii() && entry[0].is_ascii_uppercase());
            // The title-case form: no capital after the first letter.
            assert!(!entry[1..cased].iter().any(u8::is_ascii_uppercase));
        } else if length == 253 || length == 251 {
            let read = usize::from(entry[6] & 7);
            if read == 7 {
                // The spelling is not in the entry: an index into the
                // outputs, which is zero where the tables have none.
                let index = usize::from(u16::from_le_bytes([entry[0], entry[1]]));
                assert!(index < scalars::OUTPUTS.len(), "invalid output {index}");
                assert!(index == 0 || scalars::OUTPUTS[index].len() > 6);
            } else {
                assert!(length == 253 || read <= 5);
                assert!(entry[..read].is_ascii());
            }
            assert!((1..=9).contains(&(entry[6] >> 3)));
        } else if length == 252 || length == 250 {
            let plain = usize::from(entry[6] & 7);
            assert!(plain <= 5);
            assert!(entry[..plain].is_ascii());
            assert!((1..=9).contains(&(entry[6] >> 3)));
        } else {
            assert!(length <= 7);
            assert!(entry[..length].is_ascii());
        }
    }
    assert!(scalars::OUTPUTS.iter().all(|output| output.is_ascii()));
}

/// The fast loop writes an inline entry without a look at its neighbours.
/// The generator therefore has to give a long entry to every replacement
/// that depends on them, by the same test as [`context::kind`].
#[test]
fn an_entry_is_long_exactly_when_it_is_too_long_or_depends_on_its_neighbours() {
    let mut dependent = 0;
    for scalar in (0x80..=0x10ffff).filter_map(char::from_u32) {
        let entry = packed_scalar(scalar);
        let Some(value) = neutral_scalar(scalar) else {
            continue;
        };
        let kind = context::kind(scalar, value);
        dependent += usize::from(kind.is_some());
        // A character that is read in code has its own kind of entry.
        if (250..=253).contains(&entry[7]) {
            continue;
        }
        assert_eq!(
            entry[7] > 7,
            value.len() > 7 || kind.is_some(),
            "{scalar:?} -> {value:?}"
        );
        // A cased entry is only ever a capital that becomes several letters.
        if entry[7] == 254 {
            assert_eq!(kind, Some(context::Kind::Cased), "{scalar:?} -> {value:?}");
        }
    }
    assert!(
        dependent > 300,
        "only {dependent} entries depend on their neighbours"
    );
}

#[test]
fn packed_lookup_matches_compact_tables_for_every_scalar() {
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let script = compact_supplemental(scalar);
        let neutral = glibc::BASE.scalar(scalar).filter(|value| value.is_ascii());
        assert_eq!(
            neutral_scalar(scalar),
            neutral.or(script),
            "neutral mapping for {scalar:?}"
        );
        assert_eq!(
            supplemental(scalar),
            script,
            "script mapping for {scalar:?}"
        );
    }
}

/// The fast loop goes to a module of the `reading` module for a character
/// with a read entry. The generator therefore has to give one to every
/// character that a module reads, and to no other.
#[test]
fn an_entry_is_a_read_entry_exactly_when_a_module_reads_the_character() {
    let mut read = 0;
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let reads = reading::reads(Standard::None, scalar);
        read += usize::from(reads);
        let kind = packed_scalar(scalar)[7];
        assert_eq!((250..=253).contains(&kind), reads, "{scalar:?}");
        // The entry names the module that reads the character.
        if reads {
            assert_eq!(
                packed_scalar(scalar)[6] >> 3,
                reading::number(scalar),
                "{scalar:?}"
            );
        }
    }
    assert!(read > 200, "only {read} characters are read in code");
}

/// A module spells a character on its own as the tables do, so that the two
/// ways to ask for a character's spelling agree.
#[test]
fn a_module_spells_a_character_on_its_own_as_the_tables_do() {
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        if !reading::reads(Standard::None, scalar) {
            continue;
        }
        let text = String::from(scalar);
        match reading::read(Standard::None, false, "", &text) {
            Reading::Spelled(spelled) => {
                assert_eq!(spelled.rest, "", "{scalar:?}");
                assert_eq!(
                    Some(spelled.spelling.letters().as_str()),
                    neutral_scalar(scalar),
                    "{scalar:?}"
                );
            }
            Reading::Table => {}
            Reading::Unmapped => panic!("{scalar:?} is unmapped in the neutral profile"),
        }
    }
}

/// A small generator of numbers, the same on every run.
fn numbers(seed: u64) -> impl FnMut(usize) -> usize {
    let mut state = seed;
    move |limit| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % limit as u64) as usize
    }
}

/// The characters with a read entry or a plain entry, and a few others that
/// stand between them in real text.
fn read_characters() -> alloc::vec::Vec<char> {
    let mut characters: alloc::vec::Vec<char> = (0x80..=0x10ffff)
        .filter_map(char::from_u32)
        .filter(|scalar| (250..=253).contains(&packed_scalar(*scalar)[7]))
        .collect();
    characters.extend([
        ' ', 'a', 'B', '\'', '-', '1', '\u{200c}', '\u{200d}', 'é', '你',
    ]);
    characters
}

/// The fast loop writes a plain entry without a call to the module of the
/// character, when the next character has no joining entry. That is only right
/// if the module would write the same, and read the character alone,
/// whatever stands around it. The generator's list `PLAIN` claims so for
/// each of these characters, and this test tries every one of them with
/// every next character and many surroundings.
#[test]
fn a_plain_character_is_spelled_by_the_tables_in_every_surrounding() {
    let all = read_characters();
    let mut below = numbers(0x9e37_79b9_7f4a_7c15);
    let mut plain = 0;
    for &scalar in all
        .iter()
        .filter(|scalar| matches!(packed_scalar(**scalar)[7], 250 | 252))
    {
        plain += 1;
        let expected = neutral_scalar(scalar).unwrap();
        // The characters of the same script, which are the ones that its
        // module looks at, and the others of the list.
        let near = |other: &char| {
            (*other as u32).abs_diff(scalar as u32) < 0x200
                || !reading::reads(Standard::None, *other)
        };
        let neighbours: alloc::vec::Vec<char> = all.iter().copied().filter(near).collect();
        let entry = packed_scalar(scalar);
        let nexts = neighbours
            .iter()
            .copied()
            .filter(|next| {
                let next_entry = packed_scalar(*next);
                !(matches!(next_entry[7], 250 | 251) && ((entry[5] >> 4) & next_entry[5]) != 0)
            })
            .map(Some)
            .chain([None]);
        for next in nexts {
            for _ in 0..12 {
                let mut text = String::new();
                for _ in 0..below(4) {
                    text.push(neighbours[below(neighbours.len())]);
                }
                let before = text.len();
                text.push(scalar);
                let after = text.len();
                if let Some(next) = next {
                    text.push(next);
                    for _ in 0..below(4) {
                        text.push(neighbours[below(neighbours.len())]);
                    }
                }
                match reading::read(Standard::None, false, &text[..before], &text[before..]) {
                    Reading::Table => {}
                    Reading::Spelled(spelled) => {
                        assert_eq!(spelled.rest, &text[after..], "{text:?} at {before}");
                        assert_eq!(
                            spelled.spelling.letters().as_str(),
                            expected,
                            "{text:?} at {before}"
                        );
                        assert_eq!(spelled.shape, Shape::Plain, "{text:?} at {before}");
                    }
                    Reading::Unmapped => panic!("{text:?} at {before} is unmapped"),
                }
            }
        }
    }
    assert!(plain > 300, "only {plain} characters have a plain entry");
}

/// The two loops agree on text made of the characters that are read in
/// code, in any order. The fast loop takes its own way for a plain entry,
/// and the general loop asks the module every time.
#[test]
fn the_fast_loop_matches_the_general_loop_on_characters_read_in_code() {
    let all = read_characters();
    let mut below = numbers(0x2545_f491_4f6c_dd1d);
    let engine = Transliterator::default();
    let names = Transliterator::default().with_content(Content::Names);
    for round in 0..400_000 {
        // Half of the texts stay within one script, where the rules meet.
        let centre = all[below(all.len())];
        let mut text = String::new();
        for _ in 0..1 + below(7) {
            let mut scalar = all[below(all.len())];
            if round % 2 == 0 {
                for _ in 0..20 {
                    if (scalar as u32).abs_diff(centre as u32) < 0x100 || scalar.is_ascii() {
                        break;
                    }
                    scalar = all[below(all.len())];
                }
            }
            text.push(scalar);
        }
        let mut expected = String::new();
        let Ok(()) = general(&engine, &text, &mut expected);
        assert_eq!(engine.transliterate(&text), expected, "{text:?}");
        if round % 4 == 0 {
            let mut expected_names = String::new();
            let Ok(()) = general(&names, &text, &mut expected_names);
            assert_eq!(names.transliterate(&text), expected_names, "names {text:?}");
        }
    }
}

/// The buffered locale loop matches the general loop on every `Standard::None`
/// locale across mixed scripts, sequences, fractions, capitals, and names.
#[cfg(feature = "all-locales")]
#[test]
fn the_buffered_locale_loop_matches_the_general_loop() {
    let locales = [
        "de", "da", "ru", "hr", "mk", "mn", "sr", "az", "ka", "scn", "be",
    ];
    let mut random = Random(0x517c_c1b7_2722_0a95);
    let fixed = [
        "Grüße aus Köln. Die Straße endet in einer Sackgasse. Ma\u{308}dchen und A\u{308}PFEL. ",
        "Привет мир. Москва. Объект и подъезд. 12½ ２½ ḍḍ ḌḌ Ḍḍ ",
        "독립문 한복남 a\u{308}한글 αä αυ απ مرحبا שלום 🚀 \u{10ffff}",
    ];
    for locale in locales {
        for engine in [
            Transliterator::new(locale).unwrap(),
            Transliterator::new(locale)
                .unwrap()
                .with_content(Content::Names),
            Transliterator::new(locale)
                .unwrap()
                .with_unmapped(Unmapped::Drop),
        ] {
            for &sample in &fixed {
                let mut expected = String::new();
                let Ok(()) = general(&engine, sample, &mut expected);
                assert_eq!(
                    engine.transliterate(sample),
                    expected,
                    "{locale} {sample:?}"
                );
            }
            for round in 0..200 {
                let text = random.text(1 + round % 6);
                let mut expected = String::new();
                let Ok(()) = general(&engine, &text, &mut expected);
                assert_eq!(engine.transliterate(&text), expected, "{locale} {text:?}");
            }
        }
    }
}

/// Every fixed Greek pair handled inside `append_plain` (`ου`, `γγ`, `γξ`, `γχ`,
/// in every case combination, with and without combining marks and trailing
/// characters) matches the general loop.
#[test]
fn fixed_greek_pairs_in_append_plain_match_the_general_loop() {
    let engine = Transliterator::default();
    let pairs = [
        ("ο", "υ"),
        ("ο", "ύ"),
        ("ο", "Υ"),
        ("ο", "Ύ"),
        ("Ο", "υ"),
        ("Ο", "ύ"),
        ("Ο", "Υ"),
        ("Ο", "Ύ"),
        ("γ", "γ"),
        ("γ", "Γ"),
        ("Γ", "γ"),
        ("Γ", "Γ"),
        ("γ", "ξ"),
        ("γ", "Ξ"),
        ("Γ", "ξ"),
        ("Γ", "Ξ"),
        ("γ", "χ"),
        ("γ", "Χ"),
        ("Γ", "χ"),
        ("Γ", "Χ"),
    ];
    let prefixes = ["", "α", "π", "A", " "];
    let suffixes = [
        "",
        " ",
        "α",
        "υ",
        "γ",
        "π",
        "β",
        "a",
        "\u{301}",
        "\u{308}",
        "\u{344}",
        "\u{308}α",
    ];
    for &(first, second) in &pairs {
        for &prefix in &prefixes {
            for &suffix in &suffixes {
                let mut text = String::new();
                text.push_str(prefix);
                text.push_str(first);
                text.push_str(second);
                text.push_str(suffix);
                let mut expected = String::new();
                let Ok(()) = general(&engine, &text, &mut expected);
                assert_eq!(engine.transliterate(&text), expected, "{text:?}");
            }
        }
    }
}

/// The streaming Indic and Arabic run writers match the general loop across
/// scripts, marks, multi-letter rules, cross-script boundaries, and tight
/// output buffers that force mid-word resumption.
#[test]
fn streaming_indic_and_arabic_runs_match_the_general_loop() {
    let engine = Transliterator::default();
    let indic_samples = [
        "विजय शर्मा और लता मंगेशकर। महात्मा गांधी। गाँव। क़िला फ़ारसी।",
        "কাজী নজরুল ইসলাম অ্যাডাম গাঁও বাংলা।",
        "ਸਿੰਘ ਗੁਰੂ ਨਾਨਕ ਸਿੱਖ ਮਹਿਤਾ ਫ਼ਤਿਹ।",
        "અમદાવાદ ગુજરાત સુરત।",
        "ଓଡ଼ିଶା ଭୁବନେଶ୍ୱର କଟକ।",
        "இராமன் முருகன் கிருஷ்ணன் குமார் சேகர் மகா மோகன் ஃபாதர்।",
        "తెలుగు విజయవాడ రామయ్య రెడ్డీ।",
        "ಕನ್ನಡ ಬೆಂಗಳೂರು ಅಯ್ಯ ರೆಡ್ಡಿ।",
        "മലയാളം കേരളം കൊച്ചി തിരുവനന്തപുരം।",
        "नमस्ते\u{200d}भारत नमस्ते\u{200c}भारत विजय বাংলা മലയാളം",
    ];
    let arabic_samples = [
        "مرحبا بالعالم. محمد علي وفاطمة في القاهرة. عبد الله.",
        "بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ الشَّمْسُ وَالْقَمَرُ",
        "إيمان إِسم أَحمد ؤ رَؤُوف مُؤمن رئيس فائز بئر شيء شُكراً",
        "مروة فاطمة حياة عليّ مو مي رياض جواد يحيى ديوان نايف داود الوليد",
        "ا\u{654}حمد ا\u{653}دم ا\u{655}يمان و\u{654} ي\u{654} ك\u{64e}\u{64f}ت\u{650}ب كـتـاب",
    ];

    for sample in indic_samples.iter().chain(arabic_samples.iter()) {
        let mut expected = String::new();
        let Ok(()) = general(&engine, sample, &mut expected);
        assert_eq!(engine.transliterate(sample), expected, "{sample:?}");
    }

    // Exercise tight buffer sizes directly on `indic_run` and `arabic_run` so
    // stopping mid-word and resuming preserves backward context identically.
    for &size in &[24usize, 25, 26, 31, 32, 48] {
        for &sample in &indic_samples {
            let mut actual = String::new();
            let mut rest = sample;
            while !rest.is_empty() {
                let mut buf = alloc::vec![0u8; size];
                if let Some((written, after)) = reading::indic_run(sample, rest, &mut buf) {
                    actual.push_str(core::str::from_utf8(&buf[..written]).unwrap());
                    rest = after;
                } else {
                    let ch = rest.chars().next().unwrap();
                    let next = &rest[ch.len_utf8()..];
                    let before = context::before(sample, rest);
                    let mut piece = String::new();
                    let Ok(()) = general(&engine, &rest[..ch.len_utf8()], &mut piece);
                    if let reading::Reading::Spelled(spelled) =
                        reading::read(Standard::None, false, before, rest)
                    {
                        actual.push_str(spelled.spelling.letters().as_str());
                        rest = spelled.rest;
                    } else {
                        actual.push_str(&piece);
                        rest = next;
                    }
                }
            }
            let mut expected = String::new();
            let Ok(()) = general(&engine, sample, &mut expected);
            assert_eq!(actual, expected, "indic size={size} {sample:?}");
        }
        for &sample in &arabic_samples {
            let mut actual = String::new();
            let mut rest = sample;
            while !rest.is_empty() {
                let mut buf = alloc::vec![0u8; size];
                if let Some((written, after)) = reading::arabic_run(sample, rest, &mut buf) {
                    actual.push_str(core::str::from_utf8(&buf[..written]).unwrap());
                    rest = after;
                } else {
                    let ch = rest.chars().next().unwrap();
                    let next = &rest[ch.len_utf8()..];
                    let before = context::before(sample, rest);
                    if let reading::Reading::Spelled(spelled) =
                        reading::read(Standard::None, false, before, rest)
                    {
                        actual.push_str(spelled.spelling.letters().as_str());
                        rest = spelled.rest;
                    } else {
                        let mut piece = String::new();
                        let Ok(()) = general(&engine, &rest[..ch.len_utf8()], &mut piece);
                        actual.push_str(&piece);
                        rest = next;
                    }
                }
            }
            let mut expected = String::new();
            let Ok(()) = general(&engine, sample, &mut expected);
            assert_eq!(actual, expected, "arabic size={size} {sample:?}");
        }
    }
}
