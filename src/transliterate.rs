use alloc::borrow::Cow;
use alloc::string::String;
use core::{convert::Infallible, error::Error, fmt, str};

#[rustfmt::skip]
#[path = "generated_glibc.rs"]
mod glibc;
#[cfg(all(feature = "script-data", any(test, not(feature = "all-scripts"))))]
#[rustfmt::skip]
#[path = "generated_scripts.rs"]
mod scripts;
#[cfg(feature = "all-scripts")]
#[rustfmt::skip]
#[path = "generated_scalars.rs"]
mod scalars;

#[derive(Clone, Copy, Debug)]
struct RuleTable {
    records: &'static [u8],
    output: &'static str,
    sequences: &'static [(&'static str, &'static str)],
    ascii_starts: &'static [u8],
}

/// Returns record `index` of a table packed as `N`-byte records.
fn record<const N: usize>(table: &[u8], index: usize) -> Option<&[u8; N]> {
    let start = index.checked_mul(N)?;
    table.get(start..start.checked_add(N)?)?.try_into().ok()
}

impl RuleTable {
    fn scalar(&self, scalar: char) -> Option<&'static str> {
        const LATIN_START: u32 = 0x80;
        const LATIN_COUNT: usize = 256;
        const LATIN_BYTES: usize = LATIN_COUNT * 4;
        let key = u32::from(scalar);
        let (latin, mut records) = self.records.split_at_checked(LATIN_BYTES)?;
        let slot = key.checked_sub(LATIN_START).map(|slot| slot as usize);
        if let Some(slot) = slot.filter(|slot| *slot < LATIN_COUNT) {
            return self.replacement(u32::from_le_bytes(*record(latin, slot)?));
        }

        // Binary search over eight-byte rows: a scalar, then its replacement.
        // Each step drops the probed row, so the search always ends.
        loop {
            let middle = (records.len() / 2) & !7;
            let (lower, rest) = records.split_at_checked(middle)?;
            let (row, upper) = rest.split_first_chunk::<8>()?;
            let row = u64::from_le_bytes(*row);
            let (point, packed) = (row as u32, (row >> 32) as u32);
            if point == key {
                return self.replacement(packed);
            }
            records = if point < key { upper } else { lower };
        }
    }

    fn replacement(&self, packed: u32) -> Option<&'static str> {
        let start = (packed >> 8) as usize;
        let length = (packed & 0xff) as usize;
        self.output.get(start..)?.get(..length)
    }

    /// Finds the first sequence rule that `text` starts with. Returns its
    /// replacement and the text after the match.
    fn sequence<'text>(&self, first: char, text: &'text str) -> Option<(&'static str, &'text str)> {
        let (last, _) = self.sequences.last()?;
        if last.as_bytes().first()? < text.as_bytes().first()? {
            return None;
        }
        let offset = self
            .sequences
            .partition_point(|(input, _)| input.chars().next() < Some(first));
        self.sequences
            .get(offset..)?
            .iter()
            .take_while(|(input, _)| input.starts_with(first))
            .find_map(|&(input, replacement)| Some((replacement, text.strip_prefix(input)?)))
    }
}

/// The packed entry of a scalar without a replacement.
#[cfg(feature = "all-scripts")]
static UNMAPPED_ENTRY: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 0xff];

#[cfg(feature = "all-scripts")]
#[inline]
fn packed_scalar(scalar: char) -> &'static [u8; 8] {
    // The generated tables cover every scalar. A lookup outside them reads
    // as unmapped.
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

#[cfg(feature = "all-scripts")]
fn long_replacement(packed: &[u8; 8]) -> Option<&'static str> {
    let [low, high, ..] = *packed;
    match usize::from(u16::from_le_bytes([low, high])) {
        0 => None,
        index => scalars::OUTPUTS.get(index).copied(),
    }
}

#[cfg(feature = "all-scripts")]
#[inline]
fn direct_scalar(scalar: char) -> Option<&'static str> {
    let packed = packed_scalar(scalar);
    let [.., length] = *packed;
    if length <= 7 {
        str::from_utf8(packed.get(..usize::from(length))?).ok()
    } else {
        long_replacement(packed)
    }
}

#[cfg(feature = "all-scripts")]
fn supplemental(scalar: char) -> Option<&'static str> {
    if glibc::BASE.scalar(scalar).is_some_and(str::is_ascii) {
        scalars::SHADOWED.scalar(scalar)
    } else {
        direct_scalar(scalar)
    }
}

#[cfg(all(feature = "script-data", not(feature = "all-scripts")))]
fn supplemental(scalar: char) -> Option<&'static str> {
    compact_supplemental(scalar)
}

#[cfg(all(feature = "script-data", any(test, not(feature = "all-scripts"))))]
fn compact_supplemental(scalar: char) -> Option<&'static str> {
    let scalar_value = u32::from(scalar);
    let position = scripts::RANGES.partition_point(|&(first, _, _)| first <= scalar_value);
    let &(_, end, table) = scripts::RANGES.get(position.checked_sub(1)?)?;
    if scalar_value <= end {
        scripts::TABLES.get(table)?.as_ref()?.scalar(scalar)
    } else {
        None
    }
}

#[cfg(not(feature = "script-data"))]
fn supplemental(_: char) -> Option<&'static str> {
    None
}

/// The requested locale is unknown, or its Cargo feature is disabled.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransliterationError {
    /// The locale identifier could not be resolved.
    UnknownLocale,
    /// The Cargo feature named in this variant is required for the locale.
    LocaleFeatureDisabled(&'static str),
}

impl fmt::Display for TransliterationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownLocale => formatter.write_str("unknown transliteration locale"),
            Self::LocaleFeatureDisabled(feature) => {
                write!(
                    formatter,
                    "transliteration locale requires Cargo feature {feature}"
                )
            }
        }
    }
}

impl Error for TransliterationError {}

/// The first unmapped input character in a strict conversion.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnmappedCharacter {
    /// The source Unicode scalar.
    pub character: char,
    /// The character's byte offset in the original UTF-8 input.
    pub byte_offset: usize,
}

impl fmt::Display for UnmappedCharacter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "unmapped character {:?} at byte {}",
            self.character, self.byte_offset
        )
    }
}

impl Error for UnmappedCharacter {}

/// A custom rule failed validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustomRuleError {
    /// This rule would consume no input.
    EmptyInput(usize),
    /// This rule's replacement contains non-ASCII text.
    NonAsciiOutput(usize),
}

impl fmt::Display for CustomRuleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput(index) => write!(formatter, "custom rule {index} has empty input"),
            Self::NonAsciiOutput(index) => {
                write!(formatter, "custom rule {index} has non-ASCII output")
            }
        }
    }
}

impl Error for CustomRuleError {}

/// An output whose error type states how a conversion can fail.
///
/// Writing to a `String` cannot fail, so its error is [`Infallible`] and the
/// compiler checks that no failure is left unhandled.
trait Sink {
    type Error;
    /// A strict sink rejects unmapped input and needs its byte offset.
    #[cfg(feature = "all-scripts")]
    const STRICT: bool = false;

    fn write_str(&mut self, text: &str) -> Result<(), Self::Error>;
    fn write_char(&mut self, character: char) -> Result<(), Self::Error>;

    /// Called for an unmapped scalar before the fallback is written.
    fn unmapped(&mut self, _: UnmappedCharacter) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl Sink for String {
    type Error = Infallible;

    fn write_str(&mut self, text: &str) -> Result<(), Infallible> {
        self.push_str(text);
        Ok(())
    }

    fn write_char(&mut self, character: char) -> Result<(), Infallible> {
        self.push(character);
        Ok(())
    }
}

/// A `String` that stops at the first unmapped scalar.
struct Strict<'a>(&'a mut String);

impl Sink for Strict<'_> {
    type Error = UnmappedCharacter;
    #[cfg(feature = "all-scripts")]
    const STRICT: bool = true;

    fn write_str(&mut self, text: &str) -> Result<(), UnmappedCharacter> {
        self.0.push_str(text);
        Ok(())
    }

    fn write_char(&mut self, character: char) -> Result<(), UnmappedCharacter> {
        self.0.push(character);
        Ok(())
    }

    fn unmapped(&mut self, unmapped: UnmappedCharacter) -> Result<(), UnmappedCharacter> {
        Err(unmapped)
    }
}

/// A caller's `fmt::Write` sink, which can refuse any write.
struct Formatted<'a, W: ?Sized>(&'a mut W);

impl<W: fmt::Write + ?Sized> Sink for Formatted<'_, W> {
    type Error = fmt::Error;

    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.0.write_str(text)
    }

    fn write_char(&mut self, character: char) -> fmt::Result {
        self.0.write_char(character)
    }
}

/// The treatment of characters without a mapping to ASCII.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Unmapped {
    /// Write one question mark per unmapped Unicode scalar.
    #[default]
    Replace,
    /// Omit unmapped characters.
    Drop,
}

/// Transliterate text to ASCII using the neutral locale.
///
/// Already-ASCII input is borrowed. Unmapped characters become question marks.
/// Use [`Transliterator`] to select a locale or reuse an output buffer.
///
/// ```
/// assert_eq!(text_transliterate::transliterate("Straße"), "Strasse");
/// ```
pub fn transliterate(text: &str) -> Cow<'_, str> {
    Transliterator::default().transliterate(text)
}

/// Transliterate with the neutral locale and report the first unmapped scalar.
pub fn try_transliterate(text: &str) -> Result<Cow<'_, str>, UnmappedCharacter> {
    Transliterator::default().try_transliterate(text)
}

/// A reusable Unicode-to-ASCII transliterator with locale-specific rules.
///
/// Construct it once and reuse it across strings. It borrows ASCII input and
/// supports writing into an existing string to reuse its capacity.
///
/// ```
/// use text_transliterate::Transliterator;
///
/// # #[cfg(feature = "de")] {
/// let german = Transliterator::new("de-DE")?;
/// assert_eq!(german.transliterate("Grüße aus Köln"), "Gruesse aus Koeln");
/// # }
/// # Ok::<(), text_transliterate::TransliterationError>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Transliterator {
    profile: Option<&'static RuleTable>,
    unmapped: Unmapped,
}

impl Transliterator {
    /// Select locale rules once. Accepts glibc locale names, short language
    /// codes, and language-region tags such as `de-CH`. Locale suffixes such
    /// as `.UTF-8` are ignored because Rust strings are UTF-8.
    pub fn new(locale: &str) -> Result<Self, TransliterationError> {
        let mut buffer = [0; 64];
        let mut length = 0;
        let mut skip_encoding = false;
        for byte in locale.bytes() {
            match byte {
                b'.' if !skip_encoding => {
                    skip_encoding = true;
                    continue;
                }
                b'@' => skip_encoding = false,
                b'_' | b'-' | b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' => {}
                _ => return Err(TransliterationError::UnknownLocale),
            }
            if !skip_encoding {
                let slot = buffer
                    .get_mut(length)
                    .ok_or(TransliterationError::UnknownLocale)?;
                *slot = if byte == b'-' {
                    b'_'
                } else {
                    byte.to_ascii_lowercase()
                };
                length = length.saturating_add(1);
            }
        }
        let normalized = buffer
            .get(..length)
            .and_then(|bytes| str::from_utf8(bytes).ok())
            .ok_or(TransliterationError::UnknownLocale)?;
        Ok(Self {
            profile: glibc::profile(normalized)?,
            unmapped: Unmapped::Replace,
        })
    }

    /// Set how to handle characters outside the available tables.
    #[must_use]
    pub const fn with_unmapped(mut self, unmapped: Unmapped) -> Self {
        self.unmapped = unmapped;
        self
    }

    /// Apply immutable caller-owned rules before bundled rules at each position.
    ///
    /// The longest input match wins. Equal matches use the first rule. An empty
    /// ASCII replacement deletes the match. Rule errors report a zero-based index.
    pub fn with_rules<'rules>(
        self,
        rules: &'rules [(&'rules str, &'rules str)],
    ) -> Result<CustomTransliterator<'rules>, CustomRuleError> {
        for (index, (input, output)) in rules.iter().enumerate() {
            if input.is_empty() {
                return Err(CustomRuleError::EmptyInput(index));
            }
            if !output.is_ascii() {
                return Err(CustomRuleError::NonAsciiOutput(index));
            }
        }
        Ok(CustomTransliterator { base: self, rules })
    }

    /// Transliterate `text`, borrowing it when it is already ASCII.
    pub fn transliterate<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.convert(text, &[])
    }

    /// Transliterate and report the first unmapped scalar with its byte offset.
    ///
    /// This check applies regardless of the configured fallback policy.
    pub fn try_transliterate<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, UnmappedCharacter> {
        self.convert_strict(text, &[])
    }

    /// Append a transliteration to an existing buffer.
    pub fn transliterate_into(&self, text: &str, output: &mut String) {
        if text.is_ascii() {
            output.push_str(text);
        } else {
            output.reserve(text.len());
            match self.append(text, output, &[]) {
                Ok(()) => {}
                Err(never) => match never {},
            }
        }
    }

    /// Write directly to a sink without allocating an intermediate string.
    ///
    /// If the sink returns an error, any output it already accepted remains.
    pub fn write_transliteration(
        &self,
        text: &str,
        output: &mut (impl fmt::Write + ?Sized),
    ) -> fmt::Result {
        self.write_with_rules(text, output, &[])
    }

    fn convert<'a>(&self, text: &'a str, rules: &[(&str, &str)]) -> Cow<'a, str> {
        if rules.is_empty() && text.is_ascii() {
            return Cow::Borrowed(text);
        }
        let mut output = self.output_for(text);
        match self.append(text, &mut output, rules) {
            Ok(()) => Cow::Owned(output),
            Err(never) => match never {},
        }
    }

    fn convert_strict<'a>(
        &self,
        text: &'a str,
        rules: &[(&str, &str)],
    ) -> Result<Cow<'a, str>, UnmappedCharacter> {
        if rules.is_empty() && text.is_ascii() {
            return Ok(Cow::Borrowed(text));
        }
        let mut output = self.output_for(text);
        self.append(text, &mut Strict(&mut output), rules)?;
        Ok(Cow::Owned(output))
    }

    fn output_for(&self, text: &str) -> String {
        // A small allowance avoids reallocating after a short expansion.
        let padding = if cfg!(feature = "all-scripts") && self.profile.is_none() && text.len() < 128
        {
            16
        } else {
            0
        };
        String::with_capacity(text.len().saturating_add(padding))
    }

    fn write_with_rules(
        &self,
        text: &str,
        output: &mut (impl fmt::Write + ?Sized),
        rules: &[(&str, &str)],
    ) -> fmt::Result {
        if rules.is_empty() && text.is_ascii() {
            return output.write_str(text);
        }
        self.append(text, &mut Formatted(output), rules)
    }

    fn glibc_scalar(&self, scalar: char) -> Option<&'static str> {
        self.profile
            .and_then(|table| table.scalar(scalar))
            .or_else(|| glibc::BASE.scalar(scalar))
    }

    fn append<S: Sink + ?Sized>(
        &self,
        mut text: &str,
        output: &mut S,
        rules: &[(&str, &str)],
    ) -> Result<(), S::Error> {
        #[cfg(feature = "all-scripts")]
        if !S::STRICT
            && rules.is_empty()
            && self.profile.is_none()
            && glibc::BASE.sequences.is_empty()
        {
            return if text.len() < 128 {
                self.append_default::<128, S>(text, output)
            } else {
                self.append_default::<512, S>(text, output)
            };
        }
        let input_len = text.len();
        let local_starts = self.profile.map_or(&[][..], |table| table.ascii_starts);
        // Every pass either stops or continues with a shorter `text`.
        while let Some(first) = text.chars().next() {
            if let Some((replacement, rest)) = matching_rule(rules, text) {
                output.write_str(replacement)?;
                text = rest;
                continue;
            }
            if rules.is_empty() && first.is_ascii() {
                let bytes = text.as_bytes();
                let run = bytes.iter().take_while(|byte| byte.is_ascii()).count();
                // A decomposed rule can start on the final ASCII character,
                // but only if that character appears in a sequence table.
                let final_ascii = run.checked_sub(1).and_then(|last| bytes.get(last));
                let starts_sequence = run < bytes.len()
                    && final_ascii.is_some_and(|byte| {
                        local_starts.contains(byte) || glibc::BASE.ascii_starts.contains(byte)
                    });
                let copy = run.saturating_sub(usize::from(starts_sequence));
                if let Some((ascii, rest)) = text.split_at_checked(copy) {
                    output.write_str(ascii)?;
                    text = rest;
                    if !starts_sequence && !ascii.is_empty() {
                        continue;
                    }
                }
            }

            let mut scalars = text.chars();
            let Some(first) = scalars.next() else { break };
            let sequence = self
                .profile
                .and_then(|table| table.sequence(first, text))
                .or_else(|| glibc::BASE.sequence(first, text));
            if let Some((replacement, rest)) = sequence {
                if self.append_replacement(replacement, output)? {
                    text = rest;
                    continue;
                }
            }
            if first.is_ascii() {
                output.write_char(first)?;
            } else if !self.append_scalar(first, output)? {
                output.unmapped(UnmappedCharacter {
                    character: first,
                    byte_offset: input_len.saturating_sub(text.len()),
                })?;
                self.write_unmapped(output)?;
            }
            text = scalars.as_str();
        }
        Ok(())
    }

    #[cfg(feature = "all-scripts")]
    fn append_default<const CHUNK_SIZE: usize, S: Sink + ?Sized>(
        &self,
        mut text: &str,
        output: &mut S,
    ) -> Result<(), S::Error> {
        let mut bytes = [0; CHUNK_SIZE];
        let mut chunk = AsciiChunk {
            bytes: &mut bytes,
            used: 0,
        };
        // Every pass either stops or continues with a shorter `text`.
        while let Some(first) = text.as_bytes().first() {
            if first.is_ascii() {
                let (count, prefix) = padded_ascii_prefix(leading_word(text.as_bytes()));
                // The prefix holds `first`, so it is not empty. ASCII bytes
                // are whole scalars, so it ends on a character boundary.
                let rest = match text.get(count..) {
                    Some(rest) if count > 0 => rest,
                    _ => break,
                };
                chunk.push(&prefix, count, output)?;
                text = rest;
            } else {
                let mut scalars = text.chars();
                let Some(scalar) = scalars.next() else { break };
                text = scalars.as_str();
                let packed = packed_scalar(scalar);
                let [.., length] = *packed;
                if length <= 7 {
                    chunk.push(packed, usize::from(length), output)?;
                } else {
                    chunk.flush(output)?;
                    if let Some(value) = long_replacement(packed) {
                        output.write_str(value)?;
                    } else if !self.append_indirect(glibc::BASE.scalar(scalar), output)? {
                        self.write_unmapped(output)?;
                    }
                }
            }
        }
        chunk.flush(output)
    }

    fn append_scalar<S: Sink + ?Sized>(
        &self,
        scalar: char,
        output: &mut S,
    ) -> Result<bool, S::Error> {
        let local = self.profile.and_then(|table| table.scalar(scalar));
        #[cfg(feature = "all-scripts")]
        if local.is_none() {
            if let Some(replacement) = direct_scalar(scalar) {
                output.write_str(replacement)?;
                return Ok(true);
            } else {
                return self.append_indirect(glibc::BASE.scalar(scalar), output);
            }
        }
        let glibc = local.or_else(|| glibc::BASE.scalar(scalar));
        if let Some(value) = glibc
            .filter(|value| value.is_ascii())
            .or_else(|| supplemental(scalar))
        {
            output.write_str(value)?;
            Ok(true)
        } else {
            self.append_indirect(glibc, output)
        }
    }

    #[cold]
    fn append_indirect<S: Sink + ?Sized>(
        &self,
        candidate: Option<&str>,
        output: &mut S,
    ) -> Result<bool, S::Error> {
        match candidate {
            Some(candidate) => self.append_replacement(candidate, output),
            None => Ok(false),
        }
    }

    fn write_unmapped<S: Sink + ?Sized>(&self, output: &mut S) -> Result<(), S::Error> {
        match self.unmapped {
            Unmapped::Replace => output.write_char('?'),
            Unmapped::Drop => Ok(()),
        }
    }

    fn append_replacement<S: Sink + ?Sized>(
        &self,
        replacement: &str,
        output: &mut S,
    ) -> Result<bool, S::Error> {
        if replacement.is_ascii() {
            output.write_str(replacement)?;
            return Ok(true);
        }
        // A sink cannot undo output. Resolve the whole candidate before
        // writing it, just as the owned API treats a candidate atomically.
        if replacement
            .chars()
            .any(|scalar| !scalar.is_ascii() && self.folded_scalar(scalar).is_none())
        {
            return Ok(false);
        }
        for scalar in replacement.chars() {
            if scalar.is_ascii() {
                output.write_char(scalar)?;
            } else if let Some(folded) = self.folded_scalar(scalar) {
                output.write_str(folded)?;
            }
        }
        Ok(true)
    }

    fn folded_scalar(&self, scalar: char) -> Option<&'static str> {
        self.glibc_scalar(scalar)
            .filter(|value| value.is_ascii())
            .or_else(|| supplemental(scalar))
    }
}

/// A reusable transliterator with validated rules borrowed from the caller.
#[derive(Clone, Copy, Debug)]
pub struct CustomTransliterator<'rules> {
    base: Transliterator,
    rules: &'rules [(&'rules str, &'rules str)],
}

impl CustomTransliterator<'_> {
    /// Transliterate using the custom rules and the selected locale.
    pub fn transliterate<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.base.convert(text, self.rules)
    }

    /// Transliterate and report the first unmapped input scalar.
    pub fn try_transliterate<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, UnmappedCharacter> {
        self.base.convert_strict(text, self.rules)
    }

    /// Write a transliteration directly to a caller-owned sink.
    pub fn write_transliteration(
        &self,
        text: &str,
        output: &mut (impl fmt::Write + ?Sized),
    ) -> fmt::Result {
        self.base.write_with_rules(text, output, self.rules)
    }
}

/// Finds the longest rule that `text` starts with. Returns its replacement
/// and the text after the match, which is always shorter than `text`.
fn matching_rule<'rules, 'text>(
    rules: &'rules [(&'rules str, &'rules str)],
    text: &'text str,
) -> Option<(&'rules str, &'text str)> {
    let mut matched = None;
    let mut longest = 0;
    for &(input, output) in rules {
        if input.len() > longest {
            if let Some(rest) = text.strip_prefix(input) {
                matched = Some((output, rest));
                longest = input.len();
            }
        }
    }
    matched
}

/// Batches short ASCII writes so that the sink receives larger strings.
///
/// The buffer is borrowed so that `used` stays in a register. The sink sees
/// the buffer's address, and a counter stored beside it would stay in memory.
#[cfg(feature = "all-scripts")]
struct AsciiChunk<'a, const SIZE: usize> {
    bytes: &'a mut [u8; SIZE],
    used: usize,
}

#[cfg(feature = "all-scripts")]
impl<const SIZE: usize> AsciiChunk<'_, SIZE> {
    /// The next eight unused bytes, when that many remain.
    #[inline(always)]
    fn window(&mut self) -> Option<&mut [u8; 8]> {
        self.bytes.get_mut(self.used..)?.first_chunk_mut()
    }

    /// Appends the first `length` bytes of `word`. The whole word is stored
    /// and the next write replaces the bytes after `length`.
    #[inline(always)]
    fn push<S: Sink + ?Sized>(
        &mut self,
        word: &[u8; 8],
        length: usize,
        output: &mut S,
    ) -> Result<(), S::Error> {
        let length = length.min(word.len());
        match self.window() {
            Some(window) => {
                *window = *word;
                self.used = self.used.wrapping_add(length);
            }
            // Only a chunk smaller than one word gets here.
            None => {
                self.flush(output)?;
                write_ascii(output, word.get(..length).unwrap_or_default())?;
            }
        }
        // Keep room for a whole word, so the next push finds its window.
        if self.used > SIZE.saturating_sub(word.len()) {
            self.flush(output)?;
        }
        Ok(())
    }

    #[inline(always)]
    fn flush<S: Sink + ?Sized>(&mut self, output: &mut S) -> Result<(), S::Error> {
        let pending = self.bytes.get(..self.used).unwrap_or_default();
        self.used = 0;
        write_ascii(output, pending)
    }
}

/// Writes bytes that the ASCII scan and the generated tables keep ASCII.
#[cfg(feature = "all-scripts")]
fn write_ascii<S: Sink + ?Sized>(output: &mut S, bytes: &[u8]) -> Result<(), S::Error> {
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

/// The first eight bytes of `bytes`. A shorter input is padded with a
/// non-ASCII byte, so its ASCII prefix ends where the input ends.
///
/// The padding must not be 0x80. That word equals the mask in
/// `padded_ascii_prefix`, and the compiler then keeps the shared constant in
/// a register that the conversion loop needs, which slows short inputs by a
/// quarter.
#[cfg(feature = "all-scripts")]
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

/// Returns the length of an ASCII prefix and replaces the following bytes
/// with zeros. Little-endian order puts each byte's high bit in input order.
#[cfg(feature = "all-scripts")]
#[inline]
fn padded_ascii_prefix(bytes: [u8; 8]) -> (usize, [u8; 8]) {
    let word = u64::from_le_bytes(bytes);
    let high_bits = word & 0x8080_8080_8080_8080;
    if high_bits == 0 {
        return (8, bytes);
    }
    // The lowest set bit marks the first non-ASCII byte. The XOR selects
    // that byte and all bytes below it, and the shift drops the byte itself.
    let length = high_bits.trailing_zeros() / 8;
    let mask = (high_bits ^ high_bits.wrapping_sub(1)) >> 8;
    (length as usize, (word & mask).to_le_bytes())
}

#[cfg(all(test, feature = "all-scripts"))]
#[path = "packed_tests.rs"]
mod packed_tests;

/// Compatibility entry point for callers migrating from the original API.
#[derive(Debug, Default)]
pub struct TextTransliterate;

impl TextTransliterate {
    pub fn new() -> Self {
        Self
    }

    pub fn transliterate<S: Into<String>>(
        &self,
        text: S,
        locale: S,
    ) -> Result<String, TransliterationError> {
        let text = text.into();
        let converter = Transliterator::new(&locale.into())?;
        match converter.transliterate(&text) {
            Cow::Borrowed(_) => Ok(text),
            Cow::Owned(output) => Ok(output),
        }
    }
}
