//! Tests of the packed table and the fast loop. The compact script tables
//! serve as the reference for every character.

use super::super::{compact_supplemental, Strict, Unmapped};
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
    /// three, and four bytes, deletions, long replacements, and characters
    /// without a mapping.
    fn text(&mut self, pieces: usize) -> String {
        const OTHER: [&str; 16] = [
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
    let rounds = if cfg!(miri) { 12 } else { 3000 };
    for round in 0..rounds {
        let text = random.text(1 + round % 9);
        for engine in [
            Transliterator::default(),
            Transliterator::default().with_unmapped(Unmapped::Drop),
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
    let lengths = if cfg!(miri) {
        vec![0, 7, 8, 31, 64, 97]
    } else {
        (0..200).collect()
    };
    for length in lengths {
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
fn pushed(mut buffer: impl Gather<Sink = String>) {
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

#[cfg(feature = "unsafe-speed")]
mod spare {
    use super::*;
    use crate::engine::packed::unchecked::Spare;
    use crate::engine::Formatted;
    use core::convert::Infallible;

    #[test]
    fn spare_capacity_of_any_size_receives_every_byte_in_order() {
        let expected = expected_pushes();
        for capacity in (0..40).chain([64, 100, 199, 200, 201, 1000]) {
            let mut output = String::with_capacity(capacity);
            pushed(Spare::new(&mut output));
            assert_eq!(output, expected, "capacity {capacity}");
            // The same after existing content.
            let mut output = String::with_capacity(capacity + 2);
            output.push('é');
            pushed(Spare::new(&mut output));
            assert_eq!(output.strip_prefix("é"), Some(&*expected));
        }
    }

    #[test]
    fn a_push_can_only_store_ascii() {
        // No caller does this. The buffer must keep the string valid anyway.
        let mut output = String::with_capacity(64);
        let mut buffer = Spare::new(&mut output);
        buffer.push(&[0xff; 8], 8).unwrap();
        buffer.push(b"\xc3\xa9\xf0\x9f\x9a\x80ab", 8).unwrap();
        buffer.push(&[0x80; 8], 100).unwrap();
        buffer.sink().unwrap();
        assert_eq!(output.len(), 24);
        assert!(output.is_ascii());
        assert!(core::str::from_utf8(output.as_bytes()).is_ok());
    }

    #[test]
    fn output_that_was_not_passed_on_is_not_part_of_the_string() {
        let mut output = String::with_capacity(64);
        {
            let mut buffer = Spare::new(&mut output);
            buffer.push(b"abcdefgh", 8).unwrap();
            buffer.push(b"abcdefgh", 3).unwrap();
            // Dropped without a call to `sink`.
        }
        assert_eq!(output, "");
        let mut strict = Strict(&mut output);
        let mut buffer = Spare::new(&mut strict);
        buffer.push(b"abcdefgh", 2).unwrap();
        buffer.sink().unwrap();
        assert_eq!(output, "ab");
    }

    /// A sink that breaks the one thing the buffer could be tempted to
    /// trust: it moves its string between calls.
    struct Moving(String);

    impl Sink for Moving {
        type Error = Infallible;

        fn write_str(&mut self, text: &str) -> Result<(), Infallible> {
            self.0.push_str(text);
            Ok(())
        }

        fn write_char(&mut self, character: char) -> Result<(), Infallible> {
            self.0.push(character);
            Ok(())
        }

        fn string(&mut self) -> Option<&mut String> {
            let moved = String::with_capacity(self.0.capacity() + 16) + &self.0;
            self.0 = moved;
            Some(&mut self.0)
        }
    }

    #[test]
    fn a_sink_that_moves_its_string_loses_output_but_stays_valid() {
        let mut sink = Moving(String::from("kept"));
        let mut buffer = Spare::new(&mut sink);
        for _ in 0..40 {
            buffer.push(b"abcdefgh", 8).unwrap();
        }
        buffer.sink().unwrap();
        assert!(sink.0.starts_with("kept"));
        assert!(sink.0.is_ascii());
    }

    #[test]
    fn a_sink_without_a_string_takes_the_checked_path() {
        let mut output = String::new();
        pushed_through_a_formatter(&mut output);
        assert_eq!(output, "abcab");
    }

    fn pushed_through_a_formatter(output: &mut String) {
        let mut sink = Formatted(output);
        let mut buffer = Spare::new(&mut sink);
        buffer.push(b"abcdefgh", 3).unwrap();
        buffer.push(b"abcdefgh", 2).unwrap();
        buffer.sink().unwrap();
    }
}

#[test]
#[cfg_attr(miri, ignore = "a scan of every table entry, with no unsafe code")]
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
#[cfg_attr(miri, ignore = "a scan of every table entry, with no unsafe code")]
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
            assert!(index == 0 || scalars::OUTPUTS[index].len() > 7);
        } else {
            assert!(length <= 7);
            assert!(entry[..length].is_ascii());
        }
    }
    assert!(scalars::OUTPUTS.iter().all(|output| output.is_ascii()));
}

#[test]
#[cfg_attr(miri, ignore = "a scan of every table entry, with no unsafe code")]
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
