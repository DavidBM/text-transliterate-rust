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
// The locale loop, which a build with every script has, is the one reader
// of the table of plain letters below.
#[cfg(feature = "all-scripts")]
use super::reading::Word;

/// A table with one entry of [`plain_at`] for each of the 16 characters
/// from each `row` on.
#[cfg(feature = "all-scripts")]
macro_rules! page {
    ($($row:literal)*) => {
        [$(
            plain_at($row), plain_at($row + 1), plain_at($row + 2), plain_at($row + 3),
            plain_at($row + 4), plain_at($row + 5), plain_at($row + 6), plain_at($row + 7),
            plain_at($row + 8), plain_at($row + 9), plain_at($row + 10), plain_at($row + 11),
            plain_at($row + 12), plain_at($row + 13), plain_at($row + 14), plain_at($row + 15),
        )*]
    };
}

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
    // Only five letters are spelled by their place in the word.
    let initial = matches!(small, 'є' | 'ї' | 'й' | 'ю' | 'я') && starts_word(before);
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
    let shape = if upper {
        let around = Around {
            before,
            after: rest,
        };
        // `Щ` is `SHCH` among capitals and `Shch` everywhere else.
        match around.case() {
            Shape::Upper => Shape::Upper,
            _ => Shape::Title,
        }
    } else {
        Shape::Plain
    };
    Some((Latin { text, shape }, rest))
}

/// The spelling of a letter that [`convert`] writes in one way wherever it
/// stands: a small letter that is no part of a pair and has one spelling,
/// and a capital that becomes one Latin letter. The locale loop writes
/// these without a look at the letters beside them, and asks [`convert`]
/// for the others.
///
/// A test compares the two for every character, in many surroundings.
#[cfg(feature = "all-scripts")]
pub(super) fn plain(scalar: char) -> Option<Word> {
    let place = u32::from(scalar).checked_sub(PAGE)?;
    PLAIN.get(place as usize).copied().flatten()
}

/// The first character of the Cyrillic page, which holds every letter of
/// the alphabet.
#[cfg(feature = "all-scripts")]
const PAGE: u32 = 0x400;

/// [`plain_at`] for every character of the page, so that [`plain`] is one
/// look into a table.
#[cfg(feature = "all-scripts")]
static PLAIN: [Option<Word>; 256] = page!(
    0x400 0x410 0x420 0x430 0x440 0x450 0x460 0x470 0x480 0x490 0x4a0 0x4b0 0x4c0 0x4d0 0x4e0 0x4f0
);

/// What [`plain`] answers for the character at `point`. It runs when the
/// crate is compiled.
#[cfg(feature = "all-scripts")]
const fn plain_at(point: u32) -> Option<Word> {
    let Some(scalar) = char::from_u32(point) else {
        return None;
    };
    /// The soft sign is not written.
    const NOTHING: Word = Word::of("");
    Some(match scalar {
        'а' => Word::of("a"),
        'б' => Word::of("b"),
        'в' => Word::of("v"),
        'г' => Word::of("h"),
        'ґ' => Word::of("g"),
        'д' => Word::of("d"),
        'е' => Word::of("e"),
        'ж' => Word::of("zh"),
        'и' => Word::of("y"),
        'і' => Word::of("i"),
        'к' => Word::of("k"),
        'л' => Word::of("l"),
        'м' => Word::of("m"),
        'н' => Word::of("n"),
        'о' => Word::of("o"),
        'п' => Word::of("p"),
        'р' => Word::of("r"),
        'с' => Word::of("s"),
        'т' => Word::of("t"),
        'у' => Word::of("u"),
        'ф' => Word::of("f"),
        'х' => Word::of("kh"),
        'ц' => Word::of("ts"),
        'ч' => Word::of("ch"),
        'ш' => Word::of("sh"),
        'щ' => Word::of("shch"),
        'ь' | 'Ь' => NOTHING,
        'А' => Word::of("A"),
        'Б' => Word::of("B"),
        'В' => Word::of("V"),
        'Г' => Word::of("H"),
        'Ґ' => Word::of("G"),
        'Д' => Word::of("D"),
        'Е' => Word::of("E"),
        'И' => Word::of("Y"),
        'І' => Word::of("I"),
        'К' => Word::of("K"),
        'Л' => Word::of("L"),
        'М' => Word::of("M"),
        'Н' => Word::of("N"),
        'О' => Word::of("O"),
        'П' => Word::of("P"),
        'Р' => Word::of("R"),
        'С' => Word::of("S"),
        'Т' => Word::of("T"),
        'У' => Word::of("U"),
        'Ф' => Word::of("F"),
        _ => return None,
    })
}
