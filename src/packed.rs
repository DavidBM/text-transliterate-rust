//! The fast path for the neutral profile, in builds with every script table.
//!
//! With every script compiled in, the generator merges the ASCII rules of the
//! shared glibc table and all script tables into one table, `scalars`. It has
//! an eight-byte entry for every character, so a single lookup yields the
//! bytes to write:
//!
//! ```text
//! byte      0    1    2    3    4    5    6    7
//!         +----+----+----+----+----+----+----+-----+
//! inline  | replacement, padded with zeros   | len |  len is 0 to 7
//!         +----+----+----+----+----+----+----+-----+
//! long    |  index  |          unused        | 255 |  index into OUTPUTS
//!         +----+----+----+----+----+----+----+-----+
//! cased   | replacement, zero padded    | len | 254 |  len is 2 to 6
//!         +----+----+----+----+----+----+----+-----+
//! read    | replacement, zero padded    | m:l | 253 |  module and len
//!         +----+----+----+----+----+----+----+-----+
//! plain   | replacement, zero padded    | m:l | 252 |  module and len
//!         +----+----+----+----+----+----+----+-----+
//! joining | replacement, zero padded    | m:l | 251 |  module and len
//!         +----+----+----+----+----+----+----+-----+
//! ```
//!
//! An inline entry is written to the output buffer as one eight-byte store,
//! and only `len` of those bytes count. A length of zero is a rule that
//! deletes the character. A long entry with index zero is a character with
//! no replacement.
//!
//! A cased entry is a capital that becomes several letters, such as `Ж`,
//! which is `Zh`. The entry holds the title-case form, and the loop writes
//! it in capitals where the neighbours are capitals (the `context` module).
//! Any other replacement that depends on its neighbours has a long entry.
//!
//! A read entry is a character that a module of the `reading` module reads
//! together with its neighbours, such as a Japanese kana. The entry holds
//! the spelling of the character on its own, which is written where the
//! module leaves the character to the tables. Its seventh byte has the
//! number of the module in the high five bits, and the length of the
//! spelling in the low three: 0 to 6, or 7 for a character that the tables
//! do not spell.
//!
//! A plain entry is such a character whose module writes the entry's
//! spelling, and reads the character alone, unless the next character has a
//! joining entry: `か` is `ka` before anything but a small kana or a voicing
//! mark. The loop writes it like an inline entry after one look at the next
//! character, and so most Japanese and Arabic text never calls a module.
//!
//! A joining entry is a read entry of a character that changes the reading
//! of the one in front of it: a small kana, a voicing mark, an Arabic vowel
//! mark.
//!
//! The entries of characters below `DIRECT_LIMIT` (U+3100) are found by
//! position in `PREFIX`. That covers Latin, Greek, Cyrillic, and kana. The
//! rest are found in two steps: `PAGES` names the block of 64 entries that a
//! character belongs to, and `BLOCKS` holds the distinct blocks.
//!
//! [`Transliterator::append_neutral`] is the loop built on this table. It
//! copies ASCII eight bytes at a time, and hands a long run of ASCII to the
//! sink whole. The rest of its output is gathered in a buffer, an [`AsciiChunk`],
//! so that the sink receives a few large writes.

use super::context::{self, Around, Shape};
use super::reading;
use super::{glibc, record, RuleTable, Sink, Transliterator, UnmappedCharacter};
use core::{mem, str};

#[rustfmt::skip]
#[path = "generated_scalars.rs"]
mod scalars;

/// The entry of a character without a replacement: a long entry with index
/// zero.
static UNMAPPED_ENTRY: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0xff];

/// The last byte of a cased entry.
const CASED: u8 = 254;

/// The last byte of a read entry.
const READ: u8 = 253;

/// The last byte of a plain entry.
const PLAIN: u8 = 252;

/// The last byte of a joining entry.
const JOINS: u8 = 251;

/// Returns the entry of one character.
///
/// The generated tables cover every character. A lookup that falls outside
/// them, which only a corrupt table causes, reads as unmapped.
#[inline]
fn packed_scalar(scalar: char) -> &'static [u8; 8] {
    let key = scalar as usize;
    if key < scalars::DIRECT_LIMIT {
        record(scalars::PREFIX, key).unwrap_or(&UNMAPPED_ENTRY)
    } else {
        record::<2>(scalars::PAGES, key >> 6)
            .and_then(|page| {
                let page = usize::from(u16::from_le_bytes(*page));
                record(scalars::BLOCKS, (page << 6) | (key & 63))
            })
            .unwrap_or(&UNMAPPED_ENTRY)
    }
}

/// Reads a long entry: a replacement of more than seven bytes, such as
/// `:rocket:`. Returns `None` for an unmapped character.
fn long_replacement(packed: &[u8; 8]) -> Option<&'static str> {
    let [low, high, ..] = *packed;
    match usize::from(u16::from_le_bytes([low, high])) {
        0 => None,
        index => scalars::OUTPUTS.get(index).copied(),
    }
}

/// The neutral profile's ASCII replacement for one character: the shared
/// glibc rule when it is ASCII, or else the script tables' replacement.
#[inline]
pub(super) fn neutral_scalar(scalar: char) -> Option<&'static str> {
    let packed = packed_scalar(scalar);
    let [.., cased_length, length] = *packed;
    match length {
        0..=7 => str::from_utf8(packed.get(..usize::from(length))?).ok(),
        CASED => str::from_utf8(packed.get(..usize::from(cased_length))?).ok(),
        READ | PLAIN | JOINS => match usize::from(cased_length & 7) {
            7 => None,
            read_length => str::from_utf8(packed.get(..read_length)?).ok(),
        },
        _ => long_replacement(packed),
    }
}

/// The script tables' replacement for one character, without any glibc rule.
///
/// The packed table stores a character's glibc rule when it has an ASCII
/// one, which hides the script tables' replacement. `SHADOWED` keeps those
/// hidden replacements. A locale needs one when its own rule for the
/// character is a candidate that cannot be used.
pub(super) fn supplemental(scalar: char) -> Option<&'static str> {
    if glibc::BASE.scalar(scalar).is_some_and(str::is_ascii) {
        scalars::SHADOWED.scalar(scalar)
    } else {
        neutral_scalar(scalar)
    }
}

impl Transliterator {
    /// Converts `text` with the neutral profile and no custom rules.
    ///
    /// The output is the same as the general loop's. Only the buffer that
    /// gathers the output differs between builds and sinks.
    pub(super) fn append_neutral<S: Sink>(
        &self,
        text: &str,
        output: &mut S,
    ) -> Result<(), S::Error> {
        // The array is zeroed on entry, which a short text would notice, so
        // short texts get a smaller one.
        if text.len() < 128 {
            let mut bytes = [0; 128];
            self.append_gathered(text, AsciiChunk::new(&mut bytes, output))
        } else {
            let mut bytes = [0; 512];
            self.append_gathered(text, AsciiChunk::new(&mut bytes, output))
        }
    }

    /// The loop of [`append_neutral`](Self::append_neutral).
    ///
    /// Each pass handles up to eight bytes of ASCII or one other character.
    /// Both end in one eight-byte store into `buffer`.
    fn append_gathered<const SIZE: usize, S: Sink>(
        &self,
        mut text: &str,
        mut buffer: AsciiChunk<'_, SIZE, S>,
    ) -> Result<(), S::Error> {
        let input = text;
        // Every pass either stops or continues with a shorter `text`.
        while let Some(first) = text.as_bytes().first() {
            if first.is_ascii() {
                let word = leading_word(text.as_bytes());
                let count = ascii_prefix_len(word);
                // The run holds `first`, so it is not empty. ASCII bytes are
                // whole characters, so it ends on a character boundary.
                let rest = match text.get(count..) {
                    Some(rest) if count > 0 => rest,
                    _ => break,
                };
                buffer.push(&word, count)?;
                text = rest;
                if count == word.len() {
                    text = Self::append_ascii_words(text, &mut buffer)?;
                }
            } else {
                let mut scalars = text.chars();
                let Some(scalar) = scalars.next() else { break };
                let packed = packed_scalar(scalar);
                let [.., length] = *packed;
                if length <= 7 {
                    buffer.push(packed, usize::from(length))?;
                    text = scalars.as_str();
                    continue;
                }
                if length == PLAIN {
                    if let Some(rest) = Self::append_plain(packed, scalars.as_str(), &mut buffer)? {
                        text = rest;
                        continue;
                    }
                }
                let before = context::before(input, text);
                text = if (JOINS..=READ).contains(&length) {
                    self.append_read(scalar, packed, before, text, &mut buffer)?
                } else {
                    self.append_unpacked(scalar, before, text, &mut buffer)?
                };
            }
        }
        buffer.sink()?;
        Ok(())
    }

    /// Writes a run of characters with plain entries from their entries,
    /// without a call to a module. `packed` is the entry of the first, and
    /// `after` is the text that follows that character.
    ///
    /// Returns the text to go on with. `None` says that nothing was
    /// written: a joining character follows the first, which therefore
    /// needs its module.
    ///
    /// The entry of each next character is looked up once, here, and is the
    /// entry that the next pass writes.
    #[inline(always)]
    fn append_plain<'text, const SIZE: usize, S: Sink>(
        mut packed: &'static [u8; 8],
        mut after: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<Option<&'text str>, S::Error> {
        // The text at the character of `packed`, from the second one on.
        let mut at = None;
        // Each pass ends the run or goes on with a shorter `after`.
        loop {
            let mut following = after.chars();
            let next = following.next().map(packed_scalar);
            if let Some([.., JOINS]) = next {
                return Ok(at);
            }
            let [.., length, _] = *packed;
            buffer.push(packed, usize::from(length & 7).min(6))?;
            match next {
                Some(entry @ [.., PLAIN]) => {
                    at = Some(after);
                    packed = entry;
                    after = following.as_str();
                }
                _ => return Ok(Some(after)),
            }
        }
    }

    /// Continues a run of ASCII after its first eight bytes, and returns the
    /// text after the part it wrote.
    ///
    /// Whole words go to the buffer one by one. Most runs end within a few
    /// words, and they should pay for nothing else. Once [`PROBE_AFTER`]
    /// words have gone by, the run is likely to be a long one, and one test
    /// decides whether the rest of it can go to the sink in a single write.
    #[inline(always)]
    fn append_ascii_words<'text, const SIZE: usize, S: Sink>(
        mut text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<&'text str, S::Error> {
        let mut words: usize = 1;
        while let Some((word, rest)) = full_ascii_word(text) {
            if words == PROBE_AFTER {
                if let Some((plain, rest)) = long_ascii_run(text) {
                    buffer.sink()?.write_str(plain)?;
                    return Ok(rest);
                }
            }
            buffer.push(word, word.len())?;
            text = rest;
            words = words.saturating_add(1);
        }
        Ok(text)
    }

    /// Writes a character that a module of the `reading` module reads, and
    /// perhaps the characters after it that are read with it. `text` starts
    /// with the character, whose entry is `packed`, and `before` is the
    /// input up to it. Returns the text after what was read.
    ///
    /// Where the module leaves the character to the tables, the entry's own
    /// spelling is written, like any other entry that is not inline.
    #[inline(never)]
    fn append_read<'text, const SIZE: usize, S: Sink>(
        &self,
        scalar: char,
        packed: &[u8; 8],
        before: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<&'text str, S::Error> {
        // The entry names the module.
        let [.., module, _] = *packed;
        let Some(spelled) = reading::read_numbered(module >> 3, before, text) else {
            // The module leaves the character to the tables, and the entry
            // holds their spelling. Most such spellings are written as they
            // are. One that takes its shape from the neighbours goes the
            // long way, like any other entry that is not inline.
            let length = usize::from(module & 7);
            let plain = packed
                .get(..length)
                .and_then(|bytes| str::from_utf8(bytes).ok())
                .filter(|value| length <= 6 && !context::may_depend(value));
            return match plain {
                Some(_) => {
                    buffer.push(packed, length)?;
                    Ok(text.get(scalar.len_utf8()..).unwrap_or_default())
                }
                None => self.append_unpacked(scalar, before, text, buffer),
            };
        };
        if spelled.shape == Shape::Plain {
            // The letters go into the buffer a word at a time. A spelling
            // is ASCII, and nearly always shorter than one word.
            let (words, length) = spelled.spelling.words();
            let mut written: usize = 0;
            for word in &words {
                let count = length.saturating_sub(written).min(8);
                buffer.push(word, count)?;
                written = written.saturating_add(count);
                if written >= length {
                    break;
                }
            }
        } else {
            buffer.write(spelled.spelling.letters().as_str(), spelled.shape)?;
        }
        Ok(spelled.rest)
    }

    /// Writes a character whose entry is not inline: a long replacement, one
    /// that depends on its neighbours, a candidate, or no mapping at all.
    /// `text` starts with the character and `before` is the input up to it.
    ///
    /// Returns the text after what was written for. That is the text after
    /// the character, or after several characters that were read together.
    #[inline(never)]
    fn append_unpacked<'text, const SIZE: usize, S: Sink>(
        &self,
        scalar: char,
        before: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<&'text str, S::Error> {
        let after = text.get(scalar.len_utf8()..).unwrap_or_default();
        let around = Around { before, after };
        let packed = packed_scalar(scalar);
        if let [.., length, CASED] = *packed {
            // The entry holds the title-case form, which is also the form
            // for a capital with no letter beside it.
            let [a, b, c, d, e, f, ..] = *packed;
            let mut word = [a, b, c, d, e, f, 0, 0];
            if around.case() == Shape::Upper {
                word.make_ascii_uppercase();
            }
            buffer.push(&word, usize::from(length))?;
            return Ok(after);
        }
        if let Some(value) = neutral_scalar(scalar) {
            buffer.write(value, self.shape(scalar, value, around))?;
            return Ok(after);
        }
        let output = buffer.sink()?;
        if !self.append_candidate(scalar, output)? {
            self.append_unmapped(scalar, before, output)?;
        }
        Ok(after)
    }

    /// Reports `scalar`, which comes after `before`, as a character without
    /// a mapping, and writes the fallback for it.
    fn append_unmapped<S: Sink>(
        &self,
        scalar: char,
        before: &str,
        output: &mut S,
    ) -> Result<(), S::Error> {
        output.unmapped(UnmappedCharacter {
            character: scalar,
            byte_offset: before.len(),
        })?;
        self.write_unmapped(output)
    }
}

/// A buffer on the stack that gathers the fast loop's output in front of a
/// sink.
///
/// The loop writes eight bytes at a time, and a write to the sink for each
/// would be slow. The buffer takes those stores and passes them on in bulk.
/// It holds the sink, so the loop reaches the sink only through
/// [`sink`](Self::sink), after the buffered output has been passed on.
///
/// The array is borrowed, not owned, so that `used` stays in a register.
/// The sink is handed the array's address, and a counter stored beside the
/// array would have to live in memory with it.
struct AsciiChunk<'a, const SIZE: usize, S> {
    bytes: &'a mut [u8; SIZE],
    /// How many bytes of the array hold output.
    used: usize,
    output: &'a mut S,
}

impl<'a, const SIZE: usize, S: Sink> AsciiChunk<'a, SIZE, S> {
    fn new(bytes: &'a mut [u8; SIZE], output: &'a mut S) -> Self {
        Self {
            bytes,
            used: 0,
            output,
        }
    }

    /// The next eight unused bytes, when that many remain.
    #[inline(always)]
    fn window(&mut self) -> Option<&mut [u8; 8]> {
        self.bytes.get_mut(self.used..)?.first_chunk_mut()
    }

    /// Appends the first `length` bytes of `word`, which the loop keeps
    /// ASCII.
    ///
    /// All eight bytes may be stored, which is cheaper than a store of
    /// variable length. Only `length` of them count, so the others can hold
    /// anything.
    #[inline(always)]
    fn push(&mut self, word: &[u8; 8], length: usize) -> Result<(), S::Error> {
        let length = length.min(word.len());
        // Make room for a whole word first. The compiler then knows that
        // the window below exists, and one comparison serves both.
        if self.used > SIZE.saturating_sub(word.len()) {
            let used = mem::take(&mut self.used);
            write_full(self.output, self.bytes.get(..used).unwrap_or_default())?;
        }
        match self.window() {
            Some(window) => {
                *window = *word;
                self.used = self.used.wrapping_add(length);
                Ok(())
            }
            // Only an array smaller than one word gets here.
            None => write_ascii(self.output, word.get(..length).unwrap_or_default()),
        }
    }

    /// Appends an ASCII `replacement` in `shape`.
    ///
    /// A short one goes into the buffer like an inline entry, so that
    /// capitals in a row do not each cost a write to the sink.
    fn write(&mut self, replacement: &str, shape: Shape) -> Result<(), S::Error> {
        match context::word(replacement, shape) {
            Some((word, length)) => self.push(&word, length),
            None => context::write(replacement, shape, self.sink()?),
        }
    }

    /// Passes everything pushed so far on to the sink, then lends the sink
    /// out for direct writes.
    #[inline(always)]
    fn sink(&mut self) -> Result<&mut S, S::Error> {
        let used = mem::take(&mut self.used);
        write_ascii(self.output, self.bytes.get(..used).unwrap_or_default())?;
        Ok(self.output)
    }
}

/// Writes bytes that the ASCII scan and the generated tables keep ASCII.
fn write_ascii<S: Sink>(output: &mut S, bytes: &[u8]) -> Result<(), S::Error> {
    match str::from_utf8(bytes) {
        Ok(text) => output.write_str(text),
        // Only a corrupt table reaches this arm. The output stays ASCII.
        Err(_) => bytes.iter().try_for_each(|byte| {
            output.write_char(if byte.is_ascii() {
                char::from(*byte)
            } else {
                '?'
            })
        }),
    }
}

/// [`write_ascii`] for a full buffer. Most pushes find room, and marking
/// this call as cold keeps it out of their way.
#[cold]
fn write_full<S: Sink>(output: &mut S, bytes: &[u8]) -> Result<(), S::Error> {
    write_ascii(output, bytes)
}

/// The first eight bytes of `bytes`. A shorter input is padded with `0xFF`,
/// which is not ASCII, so its ASCII run ends where the input ends.
///
/// `b"abc"` gives `b"abc\xff\xff\xff\xff\xff"`.
#[inline]
fn leading_word(bytes: &[u8]) -> [u8; 8] {
    match bytes.first_chunk() {
        Some(word) => *word,
        None => {
            let mut word = [0xff; 8];
            for (padded, byte) in word.iter_mut().zip(bytes) {
                *padded = *byte;
            }
            word
        }
    }
}

/// The high bit of each byte of a word. A byte is ASCII when its bit is
/// clear.
const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

/// Counts the ASCII bytes at the start of `word`.
///
/// `b"ab\xc3\xa4cdef"` gives 2, and eight ASCII bytes give 8.
///
/// Read as a little-endian integer, the word has its first byte in the
/// lowest bits, so the lowest set high bit belongs to the first non-ASCII
/// byte. A word without one has 64 trailing zeros, which is a count of 8.
#[inline]
fn ascii_prefix_len(word: [u8; 8]) -> usize {
    let high_bits = u64::from_le_bytes(word) & HIGH_BITS;
    (high_bits.trailing_zeros() / 8) as usize
}

/// Splits off the first eight bytes of `text` when all of them are ASCII.
///
/// The test folds the word's two halves together and uses a 32-bit mask.
/// A second use of the 64-bit [`HIGH_BITS`] in the loop would make the
/// compiler keep that constant in a register, and the loop has none to
/// spare.
#[inline]
fn full_ascii_word(text: &str) -> Option<(&[u8; 8], &str)> {
    let word = text.as_bytes().first_chunk::<8>()?;
    let bits = u64::from_le_bytes(*word);
    if (bits | (bits >> 32)) as u32 & 0x8080_8080 == 0 {
        Some((word, text.get(8..)?))
    } else {
        None
    }
}

/// A run of ASCII is tested for being long after this many of its words.
/// A text with a non-ASCII character every twenty bytes or so never reaches
/// the test.
const PROBE_AFTER: usize = 4;

/// At least this many more bytes of ASCII make a run long. They skip the
/// buffer and go to the sink in one write. Below it, the cost of that write
/// outweighs the saving.
const LONG_RUN: usize = 64;

/// Splits off the ASCII that `text` starts with, when there are at least
/// [`LONG_RUN`] bytes of it. The run is cut to a whole number of blocks, and
/// the loop handles what is left of it.
///
/// The test of the first `LONG_RUN` bytes is inline, because every run of
/// eight bytes or more pays for it. It combines the bytes one by one, which
/// the compiler turns into a few vector instructions. Like
/// [`full_ascii_word`], it must not use the [`HIGH_BITS`] constant.
#[inline]
fn long_ascii_run(text: &str) -> Option<(&str, &str)> {
    let (head, tail) = text.as_bytes().split_first_chunk::<LONG_RUN>()?;
    if head.iter().fold(0, |bits, byte| bits | byte) >= 0x80 {
        return None;
    }
    text.split_at_checked(LONG_RUN.saturating_add(ascii_blocks(tail)))
}

/// Counts the ASCII bytes at the start of `bytes` in whole blocks of 32,
/// and stops counting at the first block that is not all ASCII.
///
/// Forty ASCII bytes give 32, and thirty give 0. On x86-64 a block compiles
/// to four 8-byte tests. A 16-byte vector form measured the same speed.
#[inline(never)]
fn ascii_blocks(mut bytes: &[u8]) -> usize {
    let mut length: usize = 0;
    while let Some((block, rest)) = bytes.split_first_chunk::<32>() {
        if !block.is_ascii() {
            break;
        }
        length = length.saturating_add(block.len());
        bytes = rest;
    }
    length
}

#[cfg(test)]
#[path = "packed_tests.rs"]
mod tests;
