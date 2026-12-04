//! The fast loops, in builds with every script table: one for the neutral
//! profile and one for a locale.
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
//! plain   | replacement (0..5)  | grp | m:l | 252 |  groups, module, len
//!         +----+----+----+----+----+----+----+-----+
//! joining | replacement (0..5)  | grp | m:l | 251 |  groups, module, len
//!         +----+----+----+----+----+----+----+-----+
//! both    | replacement (0..5)  | grp | m:l | 250 |  groups, module, len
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
//! spelling in the low three: 0 to 6. A length of 7 says that the spelling
//! is not in the entry. Its first two bytes then index `OUTPUTS`, as in a
//! long entry: zero for a character that the tables do not spell, and the
//! place of a spelling of seven letters, such as `Kkwaeng` for `꽹`.
//!
//! A plain entry is such a character whose module writes the entry's
//! spelling, and reads the character alone, unless the next character has a
//! joining entry in a matching pair group: `か` is `ka` before anything but
//! a small kana or a voicing mark, and `α` is `a` before anything but `υ` or
//! `ύ`. Byte 5 holds two four-bit group masks: the groups this character can
//! start in the high nibble, and the groups it can end in the low nibble. The
//! loop calls the module only when `(first >> 4) & second != 0`.
//!
//! A joining entry is a read entry of a character that changes the reading
//! of the one in front of it: a small kana, a voicing mark, an Arabic vowel
//! mark, or a Greek capital `Χ`.
//!
//! An entry of the kind "both" is a plain entry and a joining entry in one.
//! The character is written from its entry like a plain one, and a plain
//! character in front of it needs its module when their pair groups overlap.
//! The second letter of a Greek pair is one: `υ` is `y` on its own, and
//! makes `ο` and itself `ou`.
//!
//! The entries of characters below `DIRECT_LIMIT` (U+3100) are found by
//! position in `PREFIX`. That covers Latin, Greek, Cyrillic, and kana. The
//! rest are found in two steps: `PAGES` names the block of 64 entries that a
//! character belongs to, and `BLOCKS` holds the distinct blocks.
//!
//! [`Transliterator::append_neutral`] is the loop built on this table. It
//! copies ASCII eight bytes at a time, and hands a long run of ASCII to the
//! sink whole. The rest of its output is gathered in a buffer, an [`AsciiChunk`],
//! so that the sink receives a few large writes. It also handles
//! `Content::Names`, writes fixed Greek pairs (`ου`, `γγ`, `γξ`, `γχ`)
//! directly inside `append_plain`, and hands Hangul, Indic, and Arabic runs
//! to streaming `write_run` writers that fill the chunk buffer directly.
//!
//! # A locale
//!
//! [`Transliterator::append_locale`] is the loop for a locale. It has the
//! same buffer and the same table, and it is the neutral loop for every
//! character that the locale does not spell in its own way. One test of the
//! lead byte tells most of those apart, with two sets of lead bytes:
//!
//! - The table of the locale names the lead bytes that its rules start
//!   with, and the second bytes after each ([`RuleTable::starts_rule`]). A
//!   character of two bytes is named exactly, so a Cyrillic locale with six
//!   rules is asked about six letters.
//! - A [`Standard`] names the lead bytes of the letters that it converts or
//!   reads in code (`coded_leads`). Among those, `plain_letter` holds the
//!   letters that the standard writes in one way wherever they stand, which
//!   are written at once, and `asks` tells which of the others the standard
//!   has anything to say about.
//!
//! What is left takes the steps of the general loop, in `append_local`. A
//! script that a module writes a run at a time is written so here too,
//! with the reading of the locale: Hangul for `ko`, the Arabic script for
//! `fa`, the scripts of India for `mr` and `sa`.
//!
//! Each of the sets may name more characters than the locale spells in its
//! own way, and never fewer. A character that is named for nothing takes
//! the long way to the same spelling. One that is missing would be written
//! as the neutral profile writes it. `src/packed_tests.rs` compares the
//! loop with the general one for every locale.

use super::context::{self, Around, Shape};
#[cfg(feature = "el")]
use super::greek;
use super::reading;
#[cfg(feature = "uk")]
use super::ukrainian;
use super::{
    glibc, record, RuleTable, Sink, Standard, Transliterator, Unmapped, UnmappedCharacter,
};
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

/// The last byte of an entry that is plain and joining.
const BOTH: u8 = 250;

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
        READ | PLAIN | JOINS | BOTH => match usize::from(cased_length & 7) {
            7 => long_replacement(packed),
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

    /// Converts `text` with the locale `profile`, and no custom rules.
    ///
    /// Gathers output in an [`AsciiChunk`] like [`append_neutral`](Self::append_neutral),
    /// asks the locale only about the characters that it may spell in its
    /// own way, and writes every other character as the neutral loop does.
    /// The module documentation says how the two are told apart.
    pub(super) fn append_locale<S: Sink>(
        &self,
        profile: &'static RuleTable,
        text: &str,
        output: &mut S,
    ) -> Result<(), S::Error> {
        if text.len() < 128 {
            let mut bytes = [0; 128];
            self.append_locale_gathered(profile, text, AsciiChunk::new(&mut bytes, output))
        } else {
            let mut bytes = [0; 512];
            self.append_locale_gathered(profile, text, AsciiChunk::new(&mut bytes, output))
        }
    }

    /// The buffered loop of [`append_locale`](Self::append_locale).
    ///
    /// It is a function of its own, and is not merged into its caller, so
    /// that the loop of the neutral profile is compiled as if there were
    /// no locales.
    #[inline(never)]
    fn append_locale_gathered<const SIZE: usize, S: Sink>(
        &self,
        profile: &'static RuleTable,
        mut text: &str,
        mut buffer: AsciiChunk<'_, SIZE, S>,
    ) -> Result<(), S::Error> {
        let input = text;
        let standard = profile.standard;
        let [.., touched] = profile.lead_bytes;
        let coded = coded_leads(standard, text);
        let special = Special {
            leads: touched | coded,
            coded,
            standard,
            profile: Some(profile),
        };
        let has_ascii_sequences = !profile.ascii_starts.is_empty();
        // Whether a sequence of the table can start outside ASCII.
        let has_long_sequences = profile
            .sequences
            .last()
            .and_then(|(source, _)| source.as_bytes().first())
            .is_some_and(|byte| !byte.is_ascii());
        // A run of words of one script is written without a look at the
        // locale, and with the ASCII character between two words. So the
        // locale must have nothing to say about the script or about ASCII.
        let runs =
            |first: u8, last: u8| !has_ascii_sequences && touched & lead_bits(first, last) == 0;
        let hangul_runs = runs(0xea, 0xed);
        let other_runs = runs(0xd8, 0xdb) && runs(0xe0, 0xe0);
        // Whether the locale has a rule that starts with an ASCII character:
        // a sequence, or the apostrophe that Ukrainian leaves out.
        let ascii_rules = has_ascii_sequences || standard == Standard::Ukrainian2010;
        while let Some(&lead) = text.as_bytes().first() {
            if lead.is_ascii() {
                let word = leading_word(text.as_bytes());
                let mut count = ascii_prefix_len(word);
                // One test for the few locales with a rule about ASCII.
                if ascii_rules {
                    #[cfg(feature = "uk")]
                    if lead == b'\'' && standard == Standard::Ukrainian2010 {
                        let before = context::before(input, text);
                        if let Some(rest) = ukrainian::apostrophe(before, text) {
                            text = rest;
                            continue;
                        }
                    }
                    // A sequence may start with the last letter of the run.
                    if text
                        .as_bytes()
                        .get(count)
                        .is_some_and(|next| !next.is_ascii())
                        && count
                            .checked_sub(1)
                            .and_then(|last| word.get(last))
                            .is_some_and(|byte| profile.ascii_starts.contains(byte))
                    {
                        count = count.saturating_sub(1);
                    }
                }
                if count > 0 {
                    let Some(rest) = text.get(count..) else { break };
                    buffer.push(&word, count)?;
                    text = rest;
                    if !has_ascii_sequences && count == word.len() {
                        text = Self::append_ascii_words(text, &mut buffer)?;
                    }
                    continue;
                }
                let first = char::from(lead);
                if let Some((replacement, rest)) = profile.sequence(first, text) {
                    let shape = self.sequence_shape(first, replacement, input, text, rest);
                    if shape == Shape::Plain && replacement.is_ascii() && replacement.len() <= 8 {
                        buffer.push(&packed_word(replacement.as_bytes()), replacement.len())?;
                        text = rest;
                        continue;
                    }
                    if self.append_replacement(replacement, shape, buffer.sink()?)? {
                        text = rest;
                        continue;
                    }
                }
                buffer.push(&[lead, 0, 0, 0, 0, 0, 0, 0], 1)?;
                text = text.get(1..).unwrap_or_default();
                continue;
            }
            let mut scalars = text.chars();
            let Some(scalar) = scalars.next() else { break };
            // Most characters are none of the locale's, and one test of
            // the lead byte tells. They are written as the neutral profile
            // writes them.
            let bit = 1u64.wrapping_shl(u32::from(lead & 63));
            if special.leads & bit != 0 {
                let mut is_coded = coded & bit != 0;
                if is_coded {
                    // A letter that the standard writes in one way.
                    if let Some(word) = plain_letter(standard, scalar) {
                        let (bits, count) = word.parts();
                        buffer.push(&bits.to_le_bytes(), count)?;
                        text = scalars.as_str();
                        continue;
                    }
                    is_coded = asks(standard, scalar, scalars.as_str());
                }
                let second = text.as_bytes().get(1).copied().unwrap_or_default();
                let ruled = profile.starts_rule(lead, second);
                // A rule of the table for the one character, with nothing
                // to ask first: a sequence, or the standard.
                let rule = if ruled && !is_coded && !has_long_sequences {
                    profile.scalar(scalar)
                } else {
                    None
                };
                match rule {
                    // Most rules are a few ASCII letters, written as they
                    // are.
                    Some(local)
                        if local.len() <= 8 && local.is_ascii() && !context::may_depend(local) =>
                    {
                        buffer.push(&packed_word(local.as_bytes()), local.len())?;
                        text = scalars.as_str();
                        continue;
                    }
                    // A rule whose capitals follow the letters beside it.
                    Some(local) if local.is_ascii() && context::may_depend(local) => {
                        let around = Around {
                            before: context::before(input, text),
                            after: scalars.as_str(),
                        };
                        buffer.write(local, self.shape(scalar, local, around))?;
                        text = scalars.as_str();
                        continue;
                    }
                    // No rule after all: the tables spell the character.
                    None if !is_coded && !(ruled && has_long_sequences) => {}
                    _ => {
                        if let Some(rest) = self.append_local(
                            profile,
                            scalar,
                            input,
                            text,
                            &mut buffer,
                            is_coded,
                            Runs {
                                hangul: hangul_runs,
                                other: other_runs,
                            },
                        )? {
                            text = rest;
                            continue;
                        }
                    }
                }
            }
            let packed = packed_scalar(scalar);
            let [.., length] = *packed;
            if length <= 7 {
                buffer.push(packed, usize::from(length))?;
                text = scalars.as_str();
                continue;
            }
            if length == PLAIN || length == BOTH {
                if let Some(rest) =
                    Self::append_plain(packed, scalars.as_str(), &mut buffer, special)?
                {
                    text = rest;
                    continue;
                }
            }
            text = if (BOTH..=READ).contains(&length) {
                self.append_read(
                    scalar,
                    packed,
                    input,
                    text,
                    &mut buffer,
                    hangul_runs,
                    other_runs,
                )?
            } else {
                let before = context::before(input, text);
                self.append_unpacked(scalar, before, text, &mut buffer)?
            };
        }
        buffer.sink()?;
        Ok(())
    }

    /// Writes `scalar` at the start of `text` as the locale `profile`
    /// spells it, where the locale has a spelling of its own: steps 2 to 5
    /// of a conversion, as the documentation of the engine counts them. `input` is the whole text, `is_coded` tells
    /// whether the standard of the locale may read the character, and
    /// `runs` which scripts may be written a run at a time.
    ///
    /// Returns the text after what was written, or `None` when the tables
    /// spell the character, as they do in the neutral profile.
    ///
    /// It is kept out of the loop, which stays small for the characters
    /// that are none of the locale's.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn append_local<'text, const SIZE: usize, S: Sink>(
        &self,
        profile: &'static RuleTable,
        scalar: char,
        input: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
        is_coded: bool,
        runs: Runs,
    ) -> Result<Option<&'text str>, S::Error> {
        let standard = profile.standard;
        let (lead, second) = match *text.as_bytes() {
            [lead, second, ..] => (lead, second),
            _ => return Ok(None),
        };
        // The standard of the locale comes first.
        if is_coded {
            if let Some(rest) = self.append_coded(standard, scalar, input, text, buffer)? {
                return Ok(Some(rest));
            }
        }
        if profile.starts_rule(lead, second) {
            if let Some((replacement, rest)) = profile.sequence(scalar, text) {
                let shape = self.sequence_shape(scalar, replacement, input, text, rest);
                if shape == Shape::Plain && replacement.is_ascii() && replacement.len() <= 8 {
                    buffer.push(&packed_word(replacement.as_bytes()), replacement.len())?;
                    return Ok(Some(rest));
                }
                if self.append_replacement(replacement, shape, buffer.sink()?)? {
                    return Ok(Some(rest));
                }
            }
            if let Some(local) = profile.scalar(scalar) {
                let after = text.get(scalar.len_utf8()..).unwrap_or_default();
                if local.is_ascii() {
                    if !context::may_depend(local) && local.len() <= 8 {
                        buffer.push(&packed_word(local.as_bytes()), local.len())?;
                    } else if context::may_depend(local) {
                        let before = context::before(input, text);
                        let around = Around { before, after };
                        buffer.write(local, self.shape(scalar, local, around))?;
                    } else {
                        buffer.sink()?.write_str(local)?;
                    }
                } else {
                    match supplemental(scalar) {
                        Some(value) if context::may_depend(value) => {
                            self.append_shaped(scalar, value, input, after, buffer.sink()?)?;
                        }
                        Some(value) => buffer.sink()?.write_str(value)?,
                        None => {
                            let output = buffer.sink()?;
                            if !self.append_candidate(scalar, output)? {
                                self.append_unmapped(scalar, context::before(input, text), output)?;
                            }
                        }
                    }
                }
                return Ok(Some(after));
            }
        }
        // The locale has no rule of its own for the character. Its
        // standard reads it now, if it reads the script in its own way.
        if is_coded && reads_differently(standard, scalar) {
            return self
                .append_standard(standard, scalar, input, text, buffer, runs)
                .map(Some);
        }
        Ok(None)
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
                if length == PLAIN || length == BOTH {
                    if let Some(rest) =
                        Self::append_plain(packed, scalars.as_str(), &mut buffer, Nowhere)?
                    {
                        text = rest;
                        continue;
                    }
                }
                text = if (BOTH..=READ).contains(&length) {
                    self.append_read(scalar, packed, input, text, &mut buffer, true, true)?
                } else {
                    let before = context::before(input, text);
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
    /// needs its module. An entry that is plain and joining counts as
    /// both here.
    ///
    /// The entry of each next character is looked up once, here, and is the
    /// entry that the next pass writes.
    #[inline(always)]
    fn append_plain<'text, const SIZE: usize, S: Sink>(
        mut packed: &'static [u8; 8],
        mut after: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
        special: impl Stops,
    ) -> Result<Option<&'text str>, S::Error> {
        // The text at the character of `packed`, from the second one on.
        let mut at = None;
        // Each pass ends the run or goes on with a shorter `after`.
        loop {
            // An ASCII byte is never a joiner; return at once so the caller's
            // eight-byte ASCII scanner handles the run.
            if after.as_bytes().first().is_some_and(u8::is_ascii) {
                let [.., length, _] = *packed;
                buffer.push(packed, usize::from(length & 7).min(5))?;
                return Ok(Some(after));
            }
            let mut following = after.chars();
            let next = following.next().map(packed_scalar);
            // Byte 5 holds start-group bits in its high nibble and end-group
            // bits in its low nibble. Call the module only when they overlap.
            if let Some(second_entry @ [.., second, _, JOINS | BOTH]) = next {
                let [.., first, _, _] = *packed;
                let overlap = (first >> 4) & second;
                if overlap != 0 {
                    #[cfg(feature = "script-greek")]
                    if let Some((word, count)) =
                        fixed_greek_pair(overlap, packed, second_entry, following.as_str())
                    {
                        buffer.push(word, count)?;
                        let position = following.as_str();
                        if position.as_bytes().first().is_some_and(u8::is_ascii)
                            || special.has(position)
                        {
                            return Ok(Some(position));
                        }
                        match following.next().map(packed_scalar) {
                            Some(entry @ [.., PLAIN | BOTH]) => {
                                at = Some(position);
                                packed = entry;
                                after = following.as_str();
                                continue;
                            }
                            _ => return Ok(Some(position)),
                        }
                    }
                    return Ok(at);
                }
            }
            let [.., length, _] = *packed;
            buffer.push(packed, usize::from(length & 7).min(5))?;
            // The locale may have its own spelling of the next character.
            if special.has(after) {
                return Ok(Some(after));
            }
            match next {
                Some(entry @ [.., PLAIN | BOTH]) => {
                    at = Some(after);
                    packed = entry;
                    after = following.as_str();
                }
                // An inline non-ASCII entry is already in hand; push it here
                // and keep the plain run going if another plain character
                // follows, avoiding a second decode and table lookup.
                Some(entry @ [.., inline @ 0..=7]) => {
                    buffer.push(entry, usize::from(*inline))?;
                    let position = following.as_str();
                    if position.as_bytes().first().is_some_and(u8::is_ascii)
                        || special.has(position)
                    {
                        return Ok(Some(position));
                    }
                    match following.next().map(packed_scalar) {
                        Some(entry @ [.., PLAIN | BOTH]) => {
                            at = Some(position);
                            packed = entry;
                            after = following.as_str();
                        }
                        _ => return Ok(Some(position)),
                    }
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
    /// with the character, whose entry is `packed`, and `input` is the whole
    /// input string of which `text` is a tail. Returns the text after what
    /// was read.
    ///
    /// Where the module leaves the character to the tables, the entry's own
    /// spelling is written, like any other entry that is not inline.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn append_read<'text, const SIZE: usize, S: Sink>(
        &self,
        scalar: char,
        packed: &[u8; 8],
        input: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
        allow_hangul_run: bool,
        allow_stream: bool,
    ) -> Result<&'text str, S::Error> {
        let before = context::before(input, text);
        // The entry names the module. For Hangul words (not personal names),
        // and for scripts with a streaming run writer on the neutral path,
        // write straight into the free tail of the buffer.
        let [.., module, _] = *packed;
        let number = module >> 3;
        if number == reading::HANGUL && !self.names && allow_hangul_run {
            let window = buffer.free()?;
            if let Some((written, rest)) = reading::hangul_run(before, text, window, false) {
                buffer.advance(written);
                return Ok(rest);
            }
        } else if number == reading::INDIC && allow_stream {
            let window = buffer.free()?;
            if let Some((written, rest)) = reading::indic_run(Standard::None, input, text, window) {
                buffer.advance(written);
                return Ok(rest);
            }
        } else if number == reading::ARABIC && allow_stream {
            let window = buffer.free()?;
            if let Some((written, rest)) = reading::arabic_run(Standard::None, input, text, window)
            {
                buffer.advance(written);
                return Ok(rest);
            }
        }
        // Borrow the answer in place instead of moving it, so the caller reads
        // its fields straight from the slot the module filled without
        // reloading across stores of different widths.
        let answer = reading::read_numbered(number, self.names, before, text);
        let Some(spelled) = &answer else {
            return self.append_tabled(scalar, packed, before, text, buffer);
        };
        Self::push_spelled(spelled, buffer)?;
        Ok(spelled.rest)
    }

    /// Writes the spelling that the tables hold for `scalar`, whose entry
    /// is `packed`: for a character that no module reads, and for one that
    /// its module leaves to the tables. `text` starts with the character
    /// and `before` is the input up to it. Returns the text after it.
    fn append_tabled<'text, const SIZE: usize, S: Sink>(
        &self,
        scalar: char,
        packed: &[u8; 8],
        before: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<&'text str, S::Error> {
        let after = text.get(scalar.len_utf8()..).unwrap_or_default();
        let [.., module, kind] = *packed;
        if kind <= 7 {
            buffer.push(packed, usize::from(kind))?;
            return Ok(after);
        }
        if !(BOTH..=READ).contains(&kind) {
            return self.append_unpacked(scalar, before, text, buffer);
        }
        // The entry of a character with a module holds the spelling of the
        // tables. Most such spellings are written as they are. One that
        // takes its shape from the neighbours goes the long way, like any
        // other entry that is not inline.
        let length = usize::from(module & 7);
        let plain = packed
            .get(..length)
            .filter(|bytes| length <= 6 && bytes.is_ascii() && !context::may_depend_bytes(bytes));
        match plain {
            Some(_) => {
                buffer.push(packed, length)?;
                Ok(after)
            }
            None => self.append_unpacked(scalar, before, text, buffer),
        }
    }

    /// Writes what a module read into the buffer.
    fn push_spelled<const SIZE: usize, S: Sink>(
        spelled: &reading::Spelled<'_>,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<(), S::Error> {
        let (words, length) = spelled.spelling.words();
        if spelled.shape == Shape::Plain {
            // The letters go into the buffer a word at a time. A spelling
            // is ASCII, and nearly always shorter than one word.
            let mut written: usize = 0;
            for word in &words {
                let count = length.saturating_sub(written).min(8);
                buffer.push(word, count)?;
                written = written.saturating_add(count);
                if written >= length {
                    break;
                }
            }
        } else if length <= 8 && matches!(spelled.shape, Shape::Title | Shape::Upper) {
            // Apply case directly to the single word without converting via
            // `Letters` and `str::from_utf8`.
            let [mut word, ..] = words;
            if spelled.shape == Shape::Upper {
                word.make_ascii_uppercase();
            } else {
                word.make_ascii_lowercase();
                if let Some(first) = word.first_mut() {
                    first.make_ascii_uppercase();
                }
            }
            buffer.push(&word, length)?;
        } else {
            buffer.write(spelled.spelling.letters().as_str(), spelled.shape)?;
        }
        Ok(())
    }

    /// The start of step 2 of a conversion, for the locale loop: the
    /// standards that convert their own letters in code, Greek and
    /// Ukrainian. `text` starts with `scalar`, and `input` is the whole
    /// text.
    ///
    /// Returns the text after what was written, or `None` when the standard
    /// leaves the character to the steps after it.
    #[cfg_attr(not(all(feature = "el", feature = "uk")), allow(unused_variables))]
    #[cfg_attr(
        not(any(feature = "el", feature = "uk")),
        allow(clippy::unused_self, clippy::unnecessary_wraps)
    )]
    fn append_coded<'text, const SIZE: usize, S: Sink>(
        &self,
        standard: Standard,
        scalar: char,
        input: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
    ) -> Result<Option<&'text str>, S::Error> {
        match standard {
            #[cfg(feature = "uk")]
            Standard::Ukrainian2010 => {
                let before = context::before(input, text);
                let Some((latin, rest)) = ukrainian::convert(before, text) else {
                    return Ok(None);
                };
                buffer.write(latin.text, latin.shape)?;
                Ok(Some(rest))
            }
            #[cfg(feature = "el")]
            Standard::Elot743 => {
                // Every profile reads the letters and the pairs as the
                // standard does. The locale differs in one case alone: it
                // reads a letter with the combining marks after it.
                let after = text.get(scalar.len_utf8()..).unwrap_or_default();
                if !matches!(after.as_bytes().first(), Some(0xcc | 0xcd)) {
                    return Ok(None);
                }
                let before = context::before(input, text);
                let Some((latin, rest)) = greek::convert(before, text) else {
                    return Ok(None);
                };
                buffer.write(latin.text, latin.shape)?;
                Ok(Some(rest))
            }
            _ => Ok(None),
        }
    }

    /// Step 3 of a conversion, for the locale loop: `scalar` is a
    /// character that `standard` reads in its own way
    /// ([`reads_differently`]), and the locale has no rule for it. `text`
    /// starts with it, and `input` is the whole text. Returns the text
    /// after what was written.
    ///
    /// `runs` tells which scripts may be written a run at a time.
    fn append_standard<'text, const SIZE: usize, S: Sink>(
        &self,
        standard: Standard,
        scalar: char,
        input: &str,
        text: &'text str,
        buffer: &mut AsciiChunk<'_, SIZE, S>,
        runs: Runs,
    ) -> Result<&'text str, S::Error> {
        let before = context::before(input, text);
        // Korean text is mostly Hangul with no Han character in it. A run
        // of such words is read as in every profile, and the run stops
        // before a syllable that has a Han character beside it.
        #[cfg(feature = "ko")]
        if standard == Standard::Korean
            && runs.hangul
            && !self.names
            && matches!(scalar, '가'..='힣')
            && !before.chars().next_back().is_some_and(joins_hangul)
        {
            let window = buffer.free()?;
            if let Some((written, rest)) = reading::hangul_run(before, text, window, true) {
                buffer.advance(written);
                return Ok(rest);
            }
        }
        // Persian, Marathi, and Sanskrit read a run of their script in one
        // call, as the neutral profile reads the same scripts.
        if runs.other {
            let run = match standard {
                Standard::Persian if matches!(scalar, '\u{600}'..='\u{6ff}') => {
                    reading::arabic_run(standard, input, text, buffer.free()?)
                }
                Standard::Marathi | Standard::Sanskrit
                    if matches!(scalar, '\u{800}'..='\u{fff}') =>
                {
                    reading::indic_run(standard, input, text, buffer.free()?)
                }
                _ => None,
            };
            if let Some((written, rest)) = run {
                buffer.advance(written);
                return Ok(rest);
            }
        }
        if reading::reads(standard, scalar) {
            let answer = reading::read(standard, self.names, before, text);
            match &answer {
                reading::Reading::Spelled(spelled) => {
                    Self::push_spelled(spelled, buffer)?;
                    return Ok(spelled.rest);
                }
                reading::Reading::Unmapped => {
                    buffer.unmapped(UnmappedCharacter {
                        character: scalar,
                        byte_offset: before.len(),
                    })?;
                    if self.unmapped == Unmapped::Replace {
                        buffer.push(b"?\0\0\0\0\0\0\0", 1)?;
                    }
                    return Ok(text.get(scalar.len_utf8()..).unwrap_or_default());
                }
                reading::Reading::Table => {}
            }
        }
        self.append_tabled(scalar, packed_scalar(scalar), before, text, buffer)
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

    /// Reports a character without a mapping to the sink. What was pushed
    /// stays in the array unless the sink stops the conversion, and then
    /// it is passed on first, so that the sink holds all that came before
    /// the character.
    fn unmapped(&mut self, character: UnmappedCharacter) -> Result<(), S::Error> {
        match self.output.unmapped(character) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.sink()?;
                Err(error)
            }
        }
    }

    /// Lends out the free end of the array, for a module that writes a run
    /// of ASCII letters straight into it, and passes what was pushed on to
    /// the sink first when fewer than 64 bytes are free.
    /// [`advance`](Self::advance) then takes what the module wrote.
    fn free(&mut self) -> Result<&mut [u8], S::Error> {
        if self.used > SIZE.saturating_sub(64) {
            let used = mem::take(&mut self.used);
            write_full(self.output, self.bytes.get(..used).unwrap_or_default())?;
        }
        Ok(self.bytes.get_mut(self.used..).unwrap_or_default())
    }

    /// Takes the first `written` bytes of [`free`](Self::free) as pushed.
    fn advance(&mut self, written: usize) {
        self.used = self.used.saturating_add(written).min(SIZE);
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

/// What the locale loop has to ask about: the characters that a profile or
/// its standard may spell in a way of their own. Every other character is
/// written as the neutral profile writes it.
#[derive(Clone, Copy)]
struct Special {
    /// The lead bytes of such characters, from 0xC0 on: bit `lead & 63`.
    leads: u64,
    /// Those of `leads` that the standard of the profile asks about.
    coded: u64,
    /// The standard of the profile.
    standard: Standard,
    /// The table of the profile, which knows its rules more exactly than
    /// by their lead bytes.
    profile: Option<&'static RuleTable>,
}

/// The scripts that a module may write a run at a time, straight into the
/// buffer: the locale has no rule for their letters or for ASCII.
#[derive(Clone, Copy)]
struct Runs {
    /// Hangul. The locale `ko` is the one that asks.
    #[cfg_attr(not(feature = "ko"), allow(dead_code))]
    hangul: bool,
    /// The Arabic script and the scripts of India.
    other: bool,
}

/// Where a run of plain characters has to stop, because the profile may
/// spell the next character in its own way. The loop of each kind of
/// profile is compiled with its own answer, so that the neutral one pays
/// nothing for the question.
trait Stops: Copy {
    /// Whether the character at the start of `text`, which is not ASCII,
    /// may be one that the profile spells in its own way.
    fn has(self, text: &str) -> bool;
}

/// The neutral profile, where a run stops for no such reason.
#[derive(Clone, Copy)]
struct Nowhere;

impl Stops for Nowhere {
    fn has(self, _: &str) -> bool {
        false
    }
}

impl Stops for Special {
    fn has(self, text: &str) -> bool {
        let [lead, second, ..] = *text.as_bytes() else {
            return false;
        };
        let bit = 1u64.wrapping_shl(u32::from(lead & 63));
        if self.leads & bit == 0 {
            return false;
        }
        let mut scalars = text.chars();
        let coded = self.coded & bit != 0
            && scalars
                .next()
                .is_some_and(|scalar| asks(self.standard, scalar, scalars.as_str()));
        coded
            || self
                .profile
                .is_some_and(|profile| profile.starts_rule(lead, second))
    }
}

/// The bits of the lead bytes `first..=last` in a set of the lead bytes
/// from 0xC0 on: bit `lead & 63` for each.
const fn lead_bits(first: u8, last: u8) -> u64 {
    let mut set = 0;
    let mut lead = first;
    loop {
        set |= 1u64.wrapping_shl((lead & 63) as u32);
        if lead >= last {
            return set;
        }
        lead = lead.saturating_add(1);
    }
}

/// The UTF-8 lead bytes of the characters in `text` that a profile with
/// `standard` may treat in its own way, as a set like that of
/// [`lead_bits`]. The locale loop asks the standard about a character with
/// one of these lead bytes, and writes every other character as a profile
/// without a standard does.
///
/// The set may hold more than the standard reads, never less.
fn coded_leads(standard: Standard, text: &str) -> u64 {
    // Han characters and the iteration marks: U+3005 to U+9FFF, the
    // compatibility block at U+F900, and the planes above the first.
    const HAN: u64 = lead_bits(0xe3, 0xe9) | lead_bits(0xef, 0xf3);
    // The Greek letters, U+0380 to U+03FF.
    const GREEK: u64 = lead_bits(0xce, 0xcf);
    // The letters, U+0400 to U+04BF, and the apostrophes U+02BC and U+2019.
    const UKRAINIAN: u64 = lead_bits(0xd0, 0xd2) | lead_bits(0xca, 0xca) | lead_bits(0xe2, 0xe2);
    // `ո`, `ե`, `և`, and their capitals, between U+0535 and U+0587.
    const ARMENIAN: u64 = lead_bits(0xd4, 0xd6);
    // U+0400 to U+043F: `и`, `б`, and their capitals.
    const BULGARIAN: u64 = lead_bits(0xd0, 0xd0);
    // Hangul too: the letters at U+1100 and the syllables.
    const KOREAN: u64 = HAN | lead_bits(0xe1, 0xe1) | lead_bits(0xea, 0xed);
    // The scripts of India, U+0900 to U+0D7F.
    const INDIC: u64 = lead_bits(0xe0, 0xe0);
    // U+0600 to U+06FF.
    const ARABIC: u64 = lead_bits(0xd8, 0xdb);
    match standard {
        Standard::None => 0,
        // Every profile reads the Greek letters and their pairs as the
        // standard does. The locale differs in one case alone: it reads a
        // letter with the combining marks after it. Text without such a
        // mark, U+0300 to U+036F, is the usual kind, and needs no question.
        Standard::Elot743 => {
            // Every byte is looked at, with no early end, so that the
            // compiler can test many at a time.
            let marks = text
                .bytes()
                .fold(false, |found, byte| found | (byte & 0xfe == 0xcc));
            if marks {
                GREEK
            } else {
                0
            }
        }
        Standard::Ukrainian2010 => UKRAINIAN,
        Standard::Armenian => ARMENIAN,
        Standard::Bulgarian => BULGARIAN,
        Standard::Cantonese | Standard::Japanese => HAN,
        Standard::Korean => KOREAN,
        Standard::Marathi | Standard::Sanskrit => INDIC,
        Standard::Persian => ARABIC,
    }
}

/// The spelling of `scalar` where `standard` writes it in one way wherever
/// it stands, so that the locale loop can write it at once. `None` for
/// every other character, which the standard is then asked about.
#[cfg_attr(not(feature = "uk"), allow(unused_variables))]
fn plain_letter(standard: Standard, scalar: char) -> Option<reading::Word> {
    match standard {
        #[cfg(feature = "uk")]
        Standard::Ukrainian2010 => ukrainian::plain(scalar),
        _ => None,
    }
}

/// Whether the locale loop has to ask `standard` about `scalar`, a
/// character with one of the lead bytes of [`coded_leads`]: the standard
/// converts it in code, or reads it in its own way ([`reads_differently`]).
/// `after` is the text after the character.
///
/// It may be true where the standard has nothing to say, never false where
/// it has.
///
/// The loop is compiled in the crate that calls it, and asks this for each
/// such character. So this has to be compiled there too.
#[inline]
fn asks(standard: Standard, scalar: char, after: &str) -> bool {
    match standard {
        // The set of lead bytes is empty where no mark follows a letter.
        Standard::Elot743 => true,
        // The letters of the alphabet, from `Є` to `ґ`, and the apostrophes.
        Standard::Ukrainian2010 => {
            matches!(scalar, '\u{404}'..='\u{491}' | '\u{2bc}' | '\u{2019}')
        }
        // The two words that the Act spells apart start with `ия` and
        // `бъ`. A text has many an `и` and few of these.
        Standard::Bulgarian => {
            // The bytes are compared, so that no character is decoded.
            let second = match scalar {
                'и' | 'И' => ["я", "Я"],
                'б' | 'Б' => ["ъ", "Ъ"],
                _ => return false,
            };
            second.iter().any(|letter| after.starts_with(letter))
        }
        _ => reads_differently(standard, scalar),
    }
}

/// Whether a profile with `standard` may read `scalar` in another way than
/// a profile without a standard does, in step 3 of a conversion: with
/// another module, or with the same module and the rules of the language.
///
/// It may be true for more characters than that, never for fewer: the
/// locale loop then asks the modules as the general loop does.
#[inline]
fn reads_differently(standard: Standard, scalar: char) -> bool {
    match standard {
        Standard::None | Standard::Elot743 | Standard::Ukrainian2010 => false,
        Standard::Armenian => matches!(scalar, 'ո' | 'Ո' | 'ե' | 'Ե' | 'և'),
        Standard::Bulgarian => matches!(scalar, 'и' | 'И' | 'б' | 'Б'),
        Standard::Cantonese | Standard::Japanese => reading::is_han(scalar),
        Standard::Korean => {
            reading::is_han(scalar) || matches!(scalar, '\u{1100}'..='\u{11ff}' | '가'..='힣')
        }
        Standard::Marathi | Standard::Sanskrit => matches!(scalar, '\u{900}'..='\u{d7f}'),
        Standard::Persian => matches!(scalar, '\u{600}'..='\u{6ff}'),
    }
}

/// Whether a Hangul syllable after `scalar` is read with it in the locale
/// `ko`: a Han character, an iteration mark, or the variation selector
/// that picks the shape of a Han character.
#[cfg(feature = "ko")]
fn joins_hangul(scalar: char) -> bool {
    reading::is_han(scalar) || matches!(scalar, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
}

/// Returns the fixed Latin spelling of a Greek pair (`ου`, `γγ`, `γξ`, `γχ`)
/// directly from its two packed entries when no combining mark follows the
/// second letter.
///
/// Group bit 0 (`0x01`) is exclusively Greek `{α, ε, η, ο}` + `{υ, ύ}` and
/// group bit 1 (`0x02`) is exclusively `{γ, Γ}` + `{γ, ξ, χ}`, so checking
/// `overlap` and the entries' first Latin bytes identifies these pairs
/// unambiguously without calling `greek::read`.
#[cfg(feature = "script-greek")]
fn fixed_greek_pair(
    overlap: u8,
    first: &[u8; 8],
    second: &[u8; 8],
    after: &str,
) -> Option<(&'static [u8; 8], usize)> {
    // A combining mark in U+0300..=U+036F starts with 0xCC or 0xCD and may
    // add a diaeresis that splits `ου`. Leave that to `greek::read`.
    if matches!(after.as_bytes().first(), Some(0xcc | 0xcd)) {
        return None;
    }
    let [a, ..] = *first;
    let [b, ..] = *second;
    if overlap & 1 != 0 {
        return match (a, b) {
            (b'o', _) => Some((b"ou\0\0\0\0\0\0", 2)),
            (b'O', b'Y') => Some((b"OU\0\0\0\0\0\0", 2)),
            (b'O', _) => Some((b"Ou\0\0\0\0\0\0", 2)),
            _ => None,
        };
    }
    if overlap & 2 != 0 {
        return match (a, b) {
            (b'g', b'g' | b'G') => Some((b"ng\0\0\0\0\0\0", 2)),
            (b'g', b'x' | b'X') => Some((b"nx\0\0\0\0\0\0", 2)),
            (b'g', b'c' | b'C') => Some((b"nch\0\0\0\0\0", 3)),
            (b'G', b'g') => Some((b"Ng\0\0\0\0\0\0", 2)),
            (b'G', b'G') => Some((b"NG\0\0\0\0\0\0", 2)),
            (b'G', b'x') => Some((b"Nx\0\0\0\0\0\0", 2)),
            (b'G', b'X') => Some((b"NX\0\0\0\0\0\0", 2)),
            (b'G', b'c') => Some((b"Nch\0\0\0\0\0", 3)),
            (b'G', b'C') => Some((b"NCH\0\0\0\0\0", 3)),
            _ => None,
        };
    }
    None
}

/// Packs up to eight ASCII bytes into an eight-byte word in a register,
/// avoiding a byte-wise write followed by a word-wide reload on the stack.
fn packed_word(bytes: &[u8]) -> [u8; 8] {
    let mut word: u64 = 0;
    let mut shift: u32 = 0;
    for &byte in bytes {
        word |= u64::from(byte).wrapping_shl(shift);
        shift = shift.saturating_add(8);
    }
    word.to_le_bytes()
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
