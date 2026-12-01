//! Bulgarian, by the Bulgarian law on transliteration.
//!
//! The Transliteration Act of 2009 (Закон за транслитерацията, State Gazette
//! 19 of 13 March 2009) says how Bulgarian names of places and other words
//! are written in Latin letters. Annex 1 to the Regulation on the issuing
//! of Bulgarian identity documents (decree 13 of the Council of Ministers
//! of 2010) has the same letters for the names of citizens. Most of it is a
//! table of letters, which the generator holds (`LOCALE_RULES` in
//! `tools/generate.py`). This module adds the two rules of the act that
//! look at more than one letter:
//!
//! | Bulgarian | Latin | Rule |
//! | --- | --- | --- |
//! | `Мария` `София` | `Maria` `Sofia` | Article 5(2): `ия` at the end of a word is `ia`, not `iya` |
//! | `България` | `Bulgaria` | Article 6: the name of the Bulgarian state keeps its established spelling, where the table would give `Balgaria` |
//!
//! A hyphen ends a word: the act's own example is `София-юг`, `Sofia-yug`.
//! The act names the state alone, so a word derived from its name follows
//! the table: `Българин` is `Balgarin`.

use super::{Spelled, Spelling};
use crate::engine::context::{self, Shape};

/// Whether `scalar` can start something this module reads.
pub(super) fn reads(scalar: char) -> bool {
    matches!(scalar, 'и' | 'И' | 'б' | 'Б')
}

/// Whether a word ends where `after` starts: the next character that is not
/// a mark is no letter.
fn ends_word(after: &str) -> bool {
    !after
        .chars()
        .find(|scalar| !context::is_any_mark(*scalar))
        .is_some_and(context::is_letter)
}

/// Whether a word starts after `before`: the last character is no letter
/// and no mark on one.
fn starts_word(before: &str) -> bool {
    !before
        .chars()
        .next_back()
        .is_some_and(|scalar| context::is_letter(scalar) || context::is_any_mark(scalar))
}

/// The text after `word` at the start of `text`, when `text` starts with
/// it in small letters, in capitals, or with a capital first.
///
/// Returns the shape that the capitals call for, too. `word` is in small
/// letters.
fn after_word<'text>(text: &'text str, word: &str) -> Option<(Shape, &'text str)> {
    let mut rest = text.chars();
    let mut capitals: usize = 0;
    let mut first_is_capital = false;
    let mut letters: usize = 0;
    for small in word.chars() {
        let letter = rest.next()?;
        // A Bulgarian capital is 32 places before its small letter.
        let capital = u32::from(small).checked_sub(0x20).and_then(char::from_u32);
        if Some(letter) == capital {
            capitals = capitals.saturating_add(1);
            first_is_capital |= letters == 0;
        } else if letter != small {
            return None;
        }
        letters = letters.saturating_add(1);
    }
    let shape = match capitals {
        0 => Shape::Plain,
        1 if first_is_capital => Shape::Title,
        _ if capitals == letters => Shape::Upper,
        // Capitals in the middle of the word: not the word as it is written.
        _ => return None,
    };
    Some((shape, rest.as_str()))
}

/// Reads `ия` at the end of a word, and the word `България`, at the start
/// of `text`. `before` is the input up to `text`.
///
/// Returns `None` for everything else, which the tables spell.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let (latin, (shape, rest)) = match text.chars().next()? {
        'и' | 'И' => ("ia", after_word(text, "ия")?),
        'б' | 'Б' if starts_word(before) => ("bulgaria", after_word(text, "българия")?),
        _ => return None,
    };
    ends_word(rest).then(|| Spelled {
        spelling: Spelling::of(latin),
        shape,
        rest,
    })
}
