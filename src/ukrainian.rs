//! The Ukrainian standard for writing Ukrainian in Latin letters.
//!
//! Resolution 55 of the Cabinet of Ministers of Ukraine, of 27 January 2010,
//! sets the spelling that Ukrainian passports use. Most letters have one
//! spelling. Five have two, by their place in the word, which a table of
//! single characters cannot hold:
//!
//! | Letter | At the start of a word | Elsewhere |
//! | --- | --- | --- |
//! | `є` | `ye` | `ie` |
//! | `ї` | `yi` | `i` |
//! | `й` | `y` | `i` |
//! | `ю` | `yu` | `iu` |
//! | `я` | `ya` | `ia` |
//!
//! `зг` is `zgh`, to keep it apart from `zh`, which is `ж`. The soft sign
//! and the apostrophe are not written: `Знам'янка` is `Znamianka`.
//!
//! A word starts at the start of the text and after anything that is not a
//! letter or an apostrophe, a hyphen included. The resolution does not say
//! so. The converters of the State Migration Service and of the Ministry of
//! Digital Transformation both read it that way.
//!
//! The module reads the 33 letters of the Ukrainian alphabet. The letters
//! that only Russian has, `ё ъ ы э`, are left to the tables.

use super::context::{self, Around, Latin, Shape};

/// Returns the small form of a Ukrainian letter, and whether `scalar` is
/// its capital.
fn letter(scalar: char) -> Option<(char, bool)> {
    Some(match scalar {
        'ъ' | 'ы' | 'э' | 'Ъ' | 'Ы' | 'Э' => return None,
        'а'..='я' | 'є' | 'і' | 'ї' | 'ґ' => (scalar, false),
        // A capital of the main block is 32 places before its small letter.
        'А'..='Я' => {
            let small = u32::from(scalar)
                .checked_add(0x20)
                .and_then(char::from_u32)?;
            (small, true)
        }
        'Є' => ('є', true),
        'І' => ('і', true),
        'Ї' => ('ї', true),
        'Ґ' => ('ґ', true),
        _ => return None,
    })
}

/// Whether `scalar` is one of the apostrophes that Ukrainian is written
/// with: the ASCII one, U+2019, and U+02BC.
fn is_apostrophe(scalar: char) -> bool {
    matches!(scalar, '\'' | '\u{2019}' | '\u{2bc}')
}

/// The last character of `before` that is not a combining mark.
fn previous(before: &str) -> Option<char> {
    before
        .chars()
        .rev()
        .find(|scalar| !context::is_mark(*scalar))
}

/// Whether a letter after `before` starts a word.
///
/// A letter in front of it means that it does not. So does an apostrophe
/// with a letter in front, as in `м'я`. An apostrophe that opens a
/// quotation has no letter in front, and the word starts after it.
fn starts_word(before: &str) -> bool {
    let is_letter = |scalar: char| context::is_lowercase(scalar) || context::is_uppercase(scalar);
    let mut earlier = before
        .chars()
        .rev()
        .filter(|scalar| !context::is_mark(*scalar));
    match earlier.next() {
        Some(scalar) if is_apostrophe(scalar) => !earlier.next().is_some_and(is_letter),
        Some(scalar) => !is_letter(scalar),
        None => true,
    }
}

/// Whether an apostrophe between `before` and `after` stands inside a
/// Ukrainian word, with a Ukrainian letter on each side.
fn inside_word(before: &str, after: &str) -> bool {
    let is_letter = |scalar: char| letter(scalar).is_some();
    previous(before).is_some_and(is_letter) && after.chars().next().is_some_and(is_letter)
}

/// Drops the ASCII apostrophe that `text` starts with, when it stands
/// inside a Ukrainian word. Returns the text after it.
///
/// The engine copies ASCII without a look at it, so this one case has its
/// own entry point.
pub(super) fn apostrophe<'text>(before: &str, text: &'text str) -> Option<&'text str> {
    let after = text.strip_prefix('\'')?;
    inside_word(before, after).then_some(after)
}

/// Converts the Ukrainian letter, pair `зг`, or apostrophe at the start of
/// `text`.
///
/// `before` is the input up to `text`. Returns the Latin spelling and the
/// text after the letters, or `None` when `text` does not start with
/// something this module reads.
pub(super) fn convert<'text>(before: &str, text: &'text str) -> Option<(Latin, &'text str)> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    let rest = scalars.as_str();
    if is_apostrophe(first) {
        let unwritten = Latin {
            text: "",
            shape: Shape::Plain,
        };
        return inside_word(before, rest).then_some((unwritten, rest));
    }
    let (small, upper) = letter(first)?;
    if small == 'з' {
        let mut following = rest.chars();
        if let Some(('г', second_upper)) = following.next().and_then(letter) {
            // The pair takes the case of its own two letters.
            let shape = match (upper, second_upper) {
                (false, _) => Shape::Plain,
                (true, false) => Shape::Title,
                (true, true) => Shape::Upper,
            };
            let text = "zgh";
            return Some((Latin { text, shape }, following.as_str()));
        }
    }
    let initial = starts_word(before);
    let text = match (small, initial) {
        ('а', _) => "a",
        ('б', _) => "b",
        ('в', _) => "v",
        ('г', _) => "h",
        ('ґ', _) => "g",
        ('д', _) => "d",
        ('е', _) => "e",
        ('є', true) => "ye",
        ('є', false) => "ie",
        ('ж', _) => "zh",
        ('з', _) => "z",
        ('и', _) => "y",
        ('і', _) => "i",
        ('ї', true) => "yi",
        ('ї', false) => "i",
        ('й', true) => "y",
        ('й', false) => "i",
        ('к', _) => "k",
        ('л', _) => "l",
        ('м', _) => "m",
        ('н', _) => "n",
        ('о', _) => "o",
        ('п', _) => "p",
        ('р', _) => "r",
        ('с', _) => "s",
        ('т', _) => "t",
        ('у', _) => "u",
        ('ф', _) => "f",
        ('х', _) => "kh",
        ('ц', _) => "ts",
        ('ч', _) => "ch",
        ('ш', _) => "sh",
        ('щ', _) => "shch",
        // The soft sign is not written.
        ('ь', _) => "",
        ('ю', true) => "yu",
        ('ю', false) => "iu",
        ('я', true) => "ya",
        ('я', false) => "ia",
        _ => return None,
    };
    let around = Around {
        before,
        after: rest,
    };
    let shape = match (upper, around.case()) {
        (false, _) => Shape::Plain,
        // `Щ` is `SHCH` among capitals and `Shch` everywhere else.
        (true, Shape::Upper) => Shape::Upper,
        (true, _) => Shape::Title,
    };
    Some((Latin { text, shape }, rest))
}
