use super::*;

use alloc::{boxed::Box, vec};

#[test]
fn ascii_prefix_padding_never_copies_a_non_ascii_byte() {
    // Every placement of non-ASCII bytes within a word.
    for pattern in 0..=255u8 {
        let mut input = [0; 8];
        for (index, byte) in input.iter_mut().enumerate() {
            let high_bit = (pattern >> index & 1) << 7;
            *byte = high_bit | (b'A' + index as u8);
        }
        let length = input.iter().take_while(|byte| byte.is_ascii()).count();
        let (actual, padded) = padded_ascii_prefix(input);
        assert_eq!(actual, length);
        assert_eq!(&padded[..length], &input[..length]);
        assert!(padded[length..].iter().all(|byte| *byte == 0));
    }
}

#[test]
fn a_short_tail_ends_its_ascii_prefix_with_the_input() {
    let input = b"abcdefghij";
    for length in 0..=input.len() {
        let (count, _) = padded_ascii_prefix(leading_word(&input[..length]));
        assert_eq!(count, length.min(8));
    }
}

#[test]
fn chunks_of_any_size_write_every_byte_in_order() {
    fn written<const SIZE: usize>() -> String {
        let mut output = String::new();
        let mut bytes = [0; SIZE];
        let mut chunk = AsciiChunk {
            bytes: &mut bytes,
            used: 0,
        };
        for length in (0..=9).cycle().take(200) {
            chunk.push(b"abcdefgh", length, &mut output).unwrap();
        }
        chunk.flush(&mut output).unwrap();
        output
    }
    let expected: String = (0..=9)
        .cycle()
        .take(200)
        .map(|length: usize| &"abcdefgh"[..length.min(8)])
        .collect();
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
            assert!(index == 0 || scalars::OUTPUTS[index].len() > 7);
        } else {
            assert!(length <= 7);
            assert!(entry[..length].is_ascii());
        }
    }
    assert!(scalars::OUTPUTS.iter().all(|output| output.is_ascii()));
}

#[test]
fn packed_lookup_matches_compact_tables_for_every_scalar() {
    for scalar in (0..=0x10ffff).filter_map(char::from_u32) {
        let script = compact_supplemental(scalar);
        let neutral = glibc::BASE.scalar(scalar).filter(|value| value.is_ascii());
        assert_eq!(
            direct_scalar(scalar),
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
