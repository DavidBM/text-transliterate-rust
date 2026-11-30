//! The errors this crate reports.
//!
//! Each one is a small `Copy` value that implements [`core::error::Error`],
//! so it works with `?`, `Box<dyn Error>`, and error-handling crates.

use core::{error::Error, fmt};

/// A locale name did not select a set of rules.
///
/// Returned by [`Transliterator::new`](crate::Transliterator::new).
///
/// # Examples
///
/// ```
/// use text_transliterate::{TransliterationError, Transliterator};
///
/// let error = Transliterator::new("not-a-locale").unwrap_err();
/// assert_eq!(error, TransliterationError::UnknownLocale);
/// assert_eq!(error.to_string(), "unknown transliteration locale");
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransliterationError {
    /// The name is not a locale this crate knows.
    ///
    /// Names with characters other than ASCII letters, digits, `_`, `-`, `.`,
    /// and `@` also end here, as does the empty name.
    UnknownLocale,
    /// The locale has its own rules, and the build left them out.
    ///
    /// The value names the Cargo feature that includes them. A build with
    /// `default-features = false` and no `de` feature reports
    /// `LocaleFeatureDisabled("de")` for `de-DE`.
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

/// The first character that a strict conversion could not map to ASCII.
///
/// Returned by [`try_transliterate`](crate::try_transliterate) and the
/// `try_transliterate` methods.
///
/// # Examples
///
/// ```
/// use text_transliterate::try_transliterate;
///
/// let input = "Straße\u{10FFFF}";
/// let error = try_transliterate(input).unwrap_err();
/// assert_eq!(error.character, '\u{10FFFF}');
/// assert_eq!(error.byte_offset, "Straße".len());
/// // The offset is a character boundary of the input.
/// assert!(input[error.byte_offset..].starts_with(error.character));
/// assert_eq!(error.to_string(), "unmapped character '\\u{10ffff}' at byte 7");
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnmappedCharacter {
    /// The character that has no mapping.
    pub character: char,
    /// Where the character starts in the input, in UTF-8 bytes.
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

/// A custom rule that [`Transliterator::with_rules`] rejected.
///
/// Each variant holds the zero-based position of the rule in the slice.
///
/// # Examples
///
/// ```
/// use text_transliterate::{CustomRuleError, Transliterator};
///
/// let neutral = Transliterator::default();
/// assert_eq!(
///     neutral.with_rules(&[("ß", "ss"), ("", "x")]).unwrap_err(),
///     CustomRuleError::EmptyInput(1)
/// );
/// assert_eq!(
///     neutral.with_rules(&[("ß", "ẞ")]).unwrap_err(),
///     CustomRuleError::NonAsciiOutput(0)
/// );
/// ```
///
/// [`Transliterator::with_rules`]: crate::Transliterator::with_rules
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CustomRuleError {
    /// The rule's input is empty, so it would match everywhere and consume
    /// nothing.
    EmptyInput(usize),
    /// The rule's replacement contains a character outside ASCII.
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
