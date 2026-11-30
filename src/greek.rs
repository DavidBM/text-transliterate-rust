//! ELOT 743, the Greek standard for writing Greek in Latin letters.
//!
//! Greek passports and identity cards use it. This module is its
//! transcription table (ELOT 743:2001 table 2, the same as ISO 843 type 2),
//! applied the way the Hellenic Passport Centre's converter applies it:
//! accents and diaereses decide how a pair of letters is read, and are then
//! left out of the output.
//!
//! Most letters have one spelling, and those match the neutral profile. The
//! standard adds these readings of two letters together, which a table of
//! single characters cannot hold:
//!
//! | Greek | Latin | When |
//! | --- | --- | --- |
//! | `αυ` `ευ` `ηυ` | `av` `ev` `iv` | before a vowel or `β γ δ ζ λ μ ν ρ` |
//! | `αυ` `ευ` `ηυ` | `af` `ef` `if` | before `θ κ ξ π σ τ φ χ ψ`, and at the end of a word |
//! | `ου` | `ou` | always |
//! | `γγ` `γξ` `γχ` | `ng` `nx` `nch` | always |
//! | `μπ` | `b` | at the start and at the end of a word |
//! | `μπ` | `mp` | inside a word |
//!
//! A vowel and `υ` are read one by one, `υ` as `y`, when the vowel carries
//! the accent or the `υ` carries a diaeresis: `άυ` and `αϋ` are both `ay`.
//!
//! The module reads the monotonic letters, U+0386 to U+03CE, with or without
//! combining marks. A polytonic letter, such as `ἁ`, is left to the tables.

use super::context::{Around, Latin, Shape};

/// One Greek letter, with what its accents say.
#[derive(Clone, Copy, Debug)]
struct Letter {
    /// The small, unaccented letter. A final sigma is `σ`.
    base: char,
    /// Whether the letter is a capital.
    upper: bool,
    /// Whether it carries an accent.
    accent: bool,
    /// Whether it carries a diaeresis.
    diaeresis: bool,
}

/// Reads the letter at the start of `text` and the combining marks after
/// it. Returns the letter and the text that follows.
fn letter(text: &str) -> Option<(Letter, &str)> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    let plain = |base, upper| (base, upper, false, false);
    let (base, upper, mut accent, mut diaeresis) = match first {
        'α'..='ρ' | 'σ'..='ω' => plain(first, false),
        'ς' => plain('σ', false),
        // A capital is 32 places before its small letter.
        'Α'..='Ρ' | 'Σ'..='Ω' => {
            let small = u32::from(first)
                .checked_add(0x20)
                .and_then(char::from_u32)?;
            plain(small, true)
        }
        'ά' => ('α', false, true, false),
        'έ' => ('ε', false, true, false),
        'ή' => ('η', false, true, false),
        'ί' => ('ι', false, true, false),
        'ό' => ('ο', false, true, false),
        'ύ' => ('υ', false, true, false),
        'ώ' => ('ω', false, true, false),
        'ϊ' => ('ι', false, false, true),
        'ϋ' => ('υ', false, false, true),
        'ΐ' => ('ι', false, true, true),
        'ΰ' => ('υ', false, true, true),
        'Ά' => ('α', true, true, false),
        'Έ' => ('ε', true, true, false),
        'Ή' => ('η', true, true, false),
        'Ί' => ('ι', true, true, false),
        'Ό' => ('ο', true, true, false),
        'Ύ' => ('υ', true, true, false),
        'Ώ' => ('ω', true, true, false),
        'Ϊ' => ('ι', true, false, true),
        'Ϋ' => ('υ', true, false, true),
        _ => return None,
    };
    let mut rest = scalars.as_str();
    // Each pass drops one mark, so the loop ends.
    loop {
        let mut marks = rest.chars();
        match marks.next() {
            // Grave, acute, and the Greek circumflex.
            Some('\u{300}' | '\u{301}' | '\u{342}') => accent = true,
            Some('\u{308}') => diaeresis = true,
            // Diaeresis and accent in one mark.
            Some('\u{344}') => (accent, diaeresis) = (true, true),
            Some('\u{300}'..='\u{36f}') => {}
            _ => break,
        }
        rest = marks.as_str();
    }
    let letter = Letter {
        base,
        upper,
        accent,
        diaeresis,
    };
    Some((letter, rest))
}

/// Whether `scalar` is a Greek letter, monotonic or polytonic.
fn is_greek_letter(scalar: char) -> bool {
    matches!(scalar, 'Ά' | 'Έ'..='ώ' | '\u{1f00}'..='\u{1ffc}')
}

/// The spelling of one letter on its own.
fn single(base: char) -> Option<&'static str> {
    Some(match base {
        'α' => "a",
        'β' => "v",
        'γ' => "g",
        'δ' => "d",
        'ε' => "e",
        'ζ' => "z",
        'η' | 'ι' => "i",
        'θ' => "th",
        'κ' => "k",
        'λ' => "l",
        'μ' => "m",
        'ν' => "n",
        'ξ' => "x",
        'ο' | 'ω' => "o",
        'π' => "p",
        'ρ' => "r",
        'σ' => "s",
        'τ' => "t",
        'υ' => "y",
        'φ' => "f",
        'χ' => "ch",
        'ψ' => "ps",
        _ => return None,
    })
}

/// The spelling of `vowel` + `υ` read together. `after` is the text that
/// follows the pair.
fn with_upsilon(vowel: char, after: &str) -> Option<&'static str> {
    // A vowel or one of the voiced consonants. Everything else, and the end
    // of the word, makes the `υ` an `f`.
    let voiced = letter(after).is_some_and(|(next, _)| {
        matches!(
            next.base,
            'α' | 'ε'
                | 'η'
                | 'ι'
                | 'ο'
                | 'υ'
                | 'ω'
                | 'β'
                | 'γ'
                | 'δ'
                | 'ζ'
                | 'λ'
                | 'μ'
                | 'ν'
                | 'ρ'
        )
    });
    Some(match (vowel, voiced) {
        ('α', true) => "av",
        ('α', false) => "af",
        ('ε', true) => "ev",
        ('ε', false) => "ef",
        ('η', true) => "iv",
        ('η', false) => "if",
        ('ο', _) => "ou",
        _ => return None,
    })
}

/// Converts the Greek letter or pair of letters at the start of `text`.
///
/// `before` is the input up to `text`. Returns the Latin spelling and the
/// text after the letters, or `None` when `text` does not start with a
/// letter this module reads.
pub(super) fn convert<'text>(before: &str, text: &'text str) -> Option<(Latin, &'text str)> {
    let (first, rest) = letter(text)?;
    if let Some((second, after)) = letter(rest) {
        // The pair is two separate sounds when the accent is on its first
        // vowel or the `υ` has a diaeresis.
        let together = !first.accent && !second.diaeresis;
        let pair = match (first.base, second.base) {
            ('α' | 'ε' | 'η' | 'ο', 'υ') if together => with_upsilon(first.base, after),
            ('γ', 'γ') => Some("ng"),
            ('γ', 'ξ') => Some("nx"),
            ('γ', 'χ') => Some("nch"),
            ('μ', 'π') => {
                let inside = before
                    .chars()
                    .rev()
                    .find(|scalar| !super::context::is_mark(*scalar))
                    .is_some_and(is_greek_letter)
                    && after.chars().next().is_some_and(is_greek_letter);
                Some(if inside { "mp" } else { "b" })
            }
            _ => None,
        };
        if let Some(text) = pair {
            // The pair takes the case of its own two letters.
            let shape = match (first.upper, second.upper) {
                (false, _) => Shape::Plain,
                (true, false) => Shape::Title,
                (true, true) => Shape::Upper,
            };
            return Some((Latin { text, shape }, after));
        }
    }
    let text = single(first.base)?;
    let around = Around {
        before,
        after: rest,
    };
    let shape = match (first.upper, around.case()) {
        (false, _) => Shape::Plain,
        // `Θ` is `TH` among capitals and `Th` everywhere else.
        (true, Shape::Upper) => Shape::Upper,
        (true, _) => Shape::Title,
    };
    Some((Latin { text, shape }, rest))
}
