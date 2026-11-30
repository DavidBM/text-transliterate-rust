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
    /// [`Transliterator::new`](crate::Transliterator::new) returns this.
    /// [`Icao9303::new`](crate::Icao9303::new) does not, because the tables
    /// of the standard are in every build.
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
/// [`Icao9303`](crate::Icao9303) returns it too, for the first character of
/// a name that it has no rule for.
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

/// Why [`Icao9303`](crate::Icao9303) could not write a name.
///
/// # Examples
///
/// ```
/// use text_transliterate::{Icao9303, Icao9303Error};
///
/// let mrz = Icao9303::default();
/// let error = mrz.name("Smith", "John 3rd").unwrap_err();
/// let Icao9303Error::Secondary(unmapped) = error else {
///     unreachable!()
/// };
/// assert_eq!((unmapped.character, unmapped.byte_offset), ('3', 5));
/// assert_eq!(
///     error.to_string(),
///     "secondary identifier: unmapped character '3' at byte 5"
/// );
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Icao9303Error {
    /// A character of the primary identifier is in neither table of the
    /// standard. The offset counts from the start of that identifier.
    Primary(UnmappedCharacter),
    /// A character of the secondary identifier is in neither table of the
    /// standard. The offset counts from the start of that identifier.
    Secondary(UnmappedCharacter),
    /// The name has more combinations of spellings than
    /// [`Icao9303::MAX_VARIANTS`](crate::Icao9303::MAX_VARIANTS). Only
    /// [`Icao9303::name_variants`](crate::Icao9303::name_variants) returns
    /// this.
    TooManyVariants,
    /// The sink refused a write. Only
    /// [`Icao9303::write_name`](crate::Icao9303::write_name) returns this.
    Output,
}

impl fmt::Display for Icao9303Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Primary(unmapped) => write!(formatter, "primary identifier: {unmapped}"),
            Self::Secondary(unmapped) => write!(formatter, "secondary identifier: {unmapped}"),
            Self::TooManyVariants => write!(
                formatter,
                "the name has more than {} combinations of spellings",
                crate::Icao9303::MAX_VARIANTS
            ),
            Self::Output => formatter.write_str("the output refused a write"),
        }
    }
}

impl Error for Icao9303Error {}
