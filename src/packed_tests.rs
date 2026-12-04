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
                second_bytes: &[u64::MAX; 64],
                direct: 0x80,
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

/// Pieces of the scripts that some locale reads in its own way, each with
/// the neighbours that change its reading: the letters of the standards
/// that are code, the marks and the Han characters that end a run, and the
/// letters that a table of a locale replaces.
#[cfg(feature = "all-locales")]
const LOCAL: &[&str] = &[
    // Ukrainian and Bulgarian.
    "з",
    "г",
    "З",
    "Г",
    "є",
    "Є",
    "ї",
    "й",
    "Й",
    "ю",
    "я",
    "Я",
    "ь",
    "Ь",
    "ж",
    "Щ",
    "а",
    "А",
    "і",
    "'",
    "\u{2019}",
    "\u{2bc}",
    "ы",
    "-",
    "и",
    "И",
    "б",
    "Б",
    "ъ",
    "Ъ",
    "лгария",
    "ЛГАРИЯ",
    // Greek, with the marks that only the locale reads.
    "α",
    "υ",
    "ύ",
    "ο",
    "γ",
    "ξ",
    "μ",
    "π",
    "Μ",
    "Π",
    "ϊ",
    "ς",
    "Θ",
    "\u{301}",
    "\u{308}",
    "\u{342}",
    // Hangul, kana, and Han characters.
    "박",
    "민",
    "값",
    "읽",
    "朴",
    "金",
    "李",
    "々",
    "\u{fe00}",
    "ᄀ",
    "ᅡ",
    "か",
    "っ",
    "ゃ",
    "ん",
    "ー",
    "カ",
    "ッ",
    "漢",
    "香",
    "港",
    "陳",
    "\u{20000}",
    // The Arabic script, as Arabic and as Persian.
    "ا",
    "ل",
    "ه",
    "و",
    "ي",
    "ی",
    "ع",
    "ب",
    "ة",
    "ء",
    "آ",
    "أ",
    "ئ",
    "\u{64e}",
    "\u{651}",
    "\u{654}",
    "\u{200c}",
    "عبدالله",
    "ایران",
    // The scripts of India.
    "क",
    "र",
    "्",
    "ा",
    "ि",
    "ं",
    "ँ",
    "़",
    "ह",
    "अ",
    "ज",
    "ञ",
    "ळ",
    "ऋ",
    "த",
    "ம",
    "்",
    "ব",
    "\u{200d}",
    // Armenian, Hebrew, and Thai.
    "ո",
    "Ո",
    "ւ",
    "Ւ",
    "ե",
    "Ե",
    "և",
    "վ",
    "ա",
    "Ա",
    "։",
    "ש",
    "ל",
    "\u{5b0}",
    "ก",
    "า",
    "เ",
    // Latin letters that locales replace, and characters of other kinds.
    "ä",
    "Ä",
    "ö",
    "Ü",
    "ß",
    "å",
    "Å",
    "ø",
    "æ",
    "ḍ",
    "Ḍ",
    "a",
    "A",
    "n",
    "\u{30a}",
    "½",
    "🚀",
    "\u{10ffff}",
];

/// Every locale of the crate, and `zh-HK`, which is another name of `yue`.
#[cfg(feature = "all-locales")]
const LOCALES: [&str; 45] = [
    "az", "be", "bg", "ckb", "da", "de", "dsb", "el", "fa", "fo", "hak", "hr", "hsb", "hy", "ja",
    "ka", "kl", "ko", "lzh", "mfe", "mk", "mn", "mnw", "mr", "my", "nan", "nb", "nn", "nso", "pa",
    "ps", "ru", "sa", "scn", "sr", "sv", "tk", "ug", "uk", "ur", "uz", "wae", "yue", "zh", "zh-HK",
];

#[cfg(feature = "all-locales")]
impl Random {
    /// Text of the pieces of [`LOCAL`], with a space or another ASCII
    /// character between some of them.
    fn local(&mut self, pieces: usize) -> String {
        let mut text = String::new();
        for _ in 0..pieces {
            match self.below(6) {
                0 => text.push(' '),
                1 => text.push(char::from(b' ' + self.below(95) as u8)),
                _ => text.push_str(LOCAL[self.below(LOCAL.len())]),
            }
        }
        text
    }
}

/// The buffered locale loop writes what the general loop writes, for every
/// locale: through each way of taking the output, with the standards that
/// are code, with the scripts that a module writes a run at a time, and
/// with the rules, sequences, capitals, and fractions of the tables.
#[cfg(feature = "all-locales")]
#[test]
fn the_buffered_locale_loop_matches_the_general_loop() {
    let mut random = Random(0x517c_c1b7_2722_0a95);
    let fixed = [
        "Grüße aus Köln. Die Straße endet in einer Sackgasse. Ma\u{308}dchen und A\u{308}PFEL. ",
        "Привет мир. Москва. Объект и подъезд. 12½ ２½ ḍḍ ḌḌ Ḍḍ ",
        "독립문 한복남 a\u{308}한글 αä αυ απ مرحبا שלום 🚀 \u{10ffff}",
        "Київ, Згурський, п'ять, Запоріжжя, ЗГ зг Є Ї Й Ю Я ь, Мар\u{2019}яна, з\u{2bc}їзд",
        "България и ия ИЯ Мария българия БЪЛГАРИЯ бълга биб",
        "Αθήνα αυ\u{301}το ευ\u{308} Γιώργος μπ α\u{301} ΟΥ γγ ΓΧ Ευάγγελος",
        "한국 金박 박金 값朴々 李\u{fe00}민 대한민국 서울 ᄀ",
        "Երևան ու Ոսկան եւ և Ո ե",
        "ایران عبدالله خانه فاطمه مرضیه کوه علی\u{200c}رضا مؤمن رئیس",
        "ज्ञान मराठी संस्कृत विजय சென்னை বাংলা",
        "香港 陳大文 かな カナ 漢字 々",
    ];
    for locale in LOCALES {
        for engine in [
            Transliterator::new(locale).unwrap(),
            Transliterator::new(locale)
                .unwrap()
                .with_content(Content::Names),
            Transliterator::new(locale)
                .unwrap()
                .with_unmapped(Unmapped::Drop),
        ] {
            let check = |text: &str| {
                let mut expected = String::new();
                let Ok(()) = general(&engine, text, &mut expected);
                assert_eq!(engine.transliterate(text), expected, "{locale} {text:?}");

                // A sink that fails part of the way gets a start of the text.
                let mut limited = Limited {
                    text: String::new(),
                    limit: expected.len() / 2,
                };
                let result = engine.write_transliteration(text, &mut limited);
                assert_eq!(result.is_err(), expected.len() > limited.limit);
                assert!(expected.starts_with(&limited.text), "{locale} {text:?}");

                // Strict conversion: the same text, or the same first error.
                let mut strict = String::new();
                let reference = general(&engine, text, &mut Strict(&mut strict));
                match engine.try_transliterate(text) {
                    Ok(output) => {
                        assert_eq!(reference, Ok(()));
                        assert_eq!(output, strict, "{locale} {text:?}");
                    }
                    Err(error) => assert_eq!(reference, Err(error), "{locale} {text:?}"),
                }
            };
            for sample in fixed {
                check(sample);
            }
            for round in 0..150 {
                check(&random.text(1 + round % 6));
            }
            for round in 0..600 {
                check(&random.local(1 + round % 40));
            }
        }
    }
}

/// A letter that the locale loop writes at once for `uk` is the letter
/// that the standard converts to the same text wherever it stands.
#[cfg(feature = "uk")]
#[test]
fn a_ukrainian_letter_written_at_once_has_one_spelling_in_every_place() {
    use super::super::ukrainian;

    let engine = Transliterator::new("uk").unwrap();
    let before = ["", " ", "а", "А", "з", "З", "'", "-", "я", "X", "\u{301}"];
    let after = ["", " ", "а", "А", "г", "Г", "'", "\u{301}", "я", "x"];
    let mut plain = 0;
    for scalar in '\u{400}'..='\u{4ff}' {
        let Some(word) = ukrainian::plain(scalar) else {
            continue;
        };
        plain += 1;
        let (bits, count) = word.parts();
        let bytes = bits.to_le_bytes();
        let spelling = core::str::from_utf8(&bytes[..count]).unwrap();
        for start in before {
            for end in after {
                let text = format!("{start}{scalar}{end}");
                let mut expected = String::new();
                let Ok(()) = general(&engine, &text, &mut expected);
                assert_eq!(engine.transliterate(&text), expected, "{text:?}");
                // The letter in its place is the spelling, whatever follows.
                let mut alone = String::new();
                let Ok(()) = general(&engine, &format!("{start}{scalar}"), &mut alone);
                let mut lead = String::new();
                let Ok(()) = general(&engine, start, &mut lead);
                // `з` before is read with a `г`, and an apostrophe before
                // is not written inside a word.
                if !matches!(start, "з" | "З" | "'") {
                    assert_eq!(alone, format!("{lead}{spelling}"), "{text:?}");
                }
            }
        }
    }
    // Most of the alphabet: the letters with two spellings are the rest.
    assert_eq!(plain, 48);
    for scalar in ['з', 'є', 'ї', 'й', 'ю', 'я', 'Ж', 'Я', 'ы', 'ѓ'] {
        assert_eq!(ukrainian::plain(scalar), None, "{scalar}");
    }
}

/// The lead bytes and second bytes of a table name the start of every
/// rule and sequence, so that the locale loop asks the table for each of
/// them, and the place of the direct rows finds the rules that it holds.
#[cfg(feature = "all-locales")]
#[test]
fn a_rule_table_names_the_start_of_each_of_its_rules() {
    for locale in LOCALES {
        let Some(table) = Transliterator::new(locale).unwrap().profile else {
            continue;
        };
        let [.., touched] = table.lead_bytes;
        let starts = |scalar: char| {
            let mut bytes = [0; 4];
            let [lead, second, ..] = *scalar.encode_utf8(&mut bytes).as_bytes() else {
                return true;
            };
            touched >> (lead & 63) & 1 == 1 && table.starts_rule(lead, second)
        };
        let mut rules = 0;
        for scalar in ('\u{80}'..='\u{d7ff}').chain('\u{e000}'..='\u{10ffff}') {
            if table.scalar(scalar).is_some() {
                rules += 1;
                assert!(starts(scalar), "{locale} {scalar:?}");
            }
        }
        for (source, _) in table.sequences {
            let first = source.chars().next().unwrap();
            assert!(first.is_ascii() || starts(first), "{locale} {source:?}");
        }
        // Each row of the table is one rule, wherever the direct rows are.
        let rows = table.records.len().saturating_sub(256 * 4) / 8;
        let direct = (0..256)
            .filter_map(|place| char::from_u32(table.direct + place))
            .filter(|scalar| table.scalar(*scalar).is_some())
            .count();
        assert_eq!(rules, rows + direct, "{locale}");
        assert!(!table.starts_rule(b'a', 0x80), "{locale}");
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
        "ज्ञान यज्ञ सिंह संस्कृतम् रामः कृष्ण ऋषि मराठी महाराष्ट्र पुणे कोल्हापूर",
    ];
    let arabic_samples = [
        "مرحبا بالعالم. محمد علي وفاطمة في القاهرة. عبد الله.",
        "بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ الشَّمْسُ وَالْقَمَرُ",
        "إيمان إِسم أَحمد ؤ رَؤُوف مُؤمن رئيس فائز بئر شيء شُكراً",
        "مروة فاطمة حياة عليّ مو مي رياض جواد يحيى ديوان نايف داود الوليد",
        "ا\u{654}حمد ا\u{653}دم ا\u{655}يمان و\u{654} ي\u{654} ك\u{64e}\u{64f}ت\u{650}ب كـتـاب",
        "ایران عبدالله خانه فاطمه مرضیه کوه علی\u{200c}رضا مؤمن رئیس عالی معلم",
        "اَلله اِیران هِ عَ ه\u{651} ای او آب اُ",
        // An alif that Persian reads with the letter after it, before a
        // letter that looks at the one before.
        "ایه اوه ایة ایؤ اوئ ایء ایا",
    ];

    // The neutral reading, and the locales that read the scripts in their
    // own way.
    let mut indic: alloc::vec::Vec<(Standard, Transliterator)> =
        vec![(Standard::None, Transliterator::default())];
    let mut arabic = indic.clone();
    #[cfg(feature = "mr")]
    indic.push((Standard::Marathi, Transliterator::new("mr").unwrap()));
    #[cfg(feature = "sa")]
    indic.push((Standard::Sanskrit, Transliterator::new("sa").unwrap()));
    #[cfg(feature = "fa")]
    arabic.push((Standard::Persian, Transliterator::new("fa").unwrap()));

    // The run writers with tight buffers, so that stopping in a word and
    // going on keeps the context behind, and the loops that call them.
    let run = |standard, indic: bool, input, text, out: &mut [u8]| {
        if indic {
            reading::indic_run(standard, input, text, out)
        } else {
            reading::arabic_run(standard, input, text, out)
        }
    };
    let cases = [
        (&indic, &indic_samples[..], true),
        (&arabic, &arabic_samples[..], false),
    ];
    for (engines, samples, is_indic) in cases {
        for (standard, engine) in engines {
            for &sample in samples {
                let mut expected = String::new();
                let Ok(()) = general(engine, sample, &mut expected);
                assert_eq!(
                    engine.transliterate(sample),
                    expected,
                    "{standard:?} {sample:?}"
                );
                for size in [24usize, 25, 26, 31, 32, 48] {
                    let mut actual = String::new();
                    let mut rest = sample;
                    while !rest.is_empty() {
                        let mut buf = vec![0u8; size];
                        if let Some((written, after)) =
                            run(*standard, is_indic, sample, rest, &mut buf)
                        {
                            actual.push_str(core::str::from_utf8(&buf[..written]).unwrap());
                            rest = after;
                            continue;
                        }
                        let before = context::before(sample, rest);
                        if let reading::Reading::Spelled(spelled) =
                            reading::read(*standard, false, before, rest)
                        {
                            actual.push_str(spelled.spelling.letters().as_str());
                            rest = spelled.rest;
                        } else {
                            // The tables spell it, as in every profile.
                            let ch = rest.chars().next().unwrap();
                            let (one, next) = rest.split_at(ch.len_utf8());
                            let Ok(()) = general(engine, one, &mut actual);
                            rest = next;
                        }
                    }
                    assert_eq!(actual, expected, "{standard:?} size={size} {sample:?}");
                }
            }
        }
    }
}
