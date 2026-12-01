//! Armenian letters that are read by their place in a word.
//!
//! The tables spell each Armenian letter as the BGN/PCGN system of 1981
//! does. This module adds the readings of that system which a table of
//! single letters cannot hold. The source is the report on Armenian of the
//! UNGEGN Working Group on Romanization Systems (version 4.0, 2016,
//! <https://arhiiv.eki.ee/wgrs/rom2_hy.pdf>), which quotes its rules.
//!
//! | Armenian | Latin | Rule | Applies |
//! | --- | --- | --- | --- |
//! | `Արթուր` | `Art'ur` | `ու` is one vowel, `u`, although it is written with two letters | in every profile |
//! | `Երևան` | `Yerevan` | `ե` at the start of a word is `ye` | in the locale `hy` |
//! | `Ոսկան` | `Voskan` | `ո` at the start of a word is `vo`, but `ով` is `ov` | in the locale `hy` |
//! | `և` | `yev` | `և` at the start of a word is `yev` | in the locale `hy` |
//!
//! The system also writes `ye` and `yev` after a vowel. The module does
//! not: Armenians write `Mariam` and `Daniel`, not `Mariyam`.

use super::{Spelled, Spelling};
use crate::engine::context::{self, Around, Shape};

/// Whether `scalar` starts something that only the locale `hy` reads.
pub(super) fn reads_at_word_start(scalar: char) -> bool {
    matches!(scalar, 'ե' | 'Ե' | 'և')
}

/// Whether a word starts after `before`: the last character is no letter
/// and no mark on one.
fn starts_word(before: &str) -> bool {
    !before
        .chars()
        .next_back()
        .is_some_and(|scalar| context::is_letter(scalar) || context::is_any_mark(scalar))
}

/// Reads the letter at the start of `text` where its place decides its
/// spelling. `before` is the input up to `text`, and `armenian` tells
/// whether the profile is the locale `hy`.
///
/// Returns `None` for a letter that the tables spell.
pub(super) fn read<'text>(
    armenian: bool,
    before: &str,
    text: &'text str,
) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    let rest = scalars.as_str();
    let capital = matches!(first, 'Ո' | 'Ե');
    let next = scalars.next();
    let initial = armenian && starts_word(before);
    let (latin, rest) = match (first, next) {
        ('ո' | 'Ո', Some('ւ' | 'Ւ')) => ("u", scalars.as_str()),
        ('ո' | 'Ո', next) if initial && !matches!(next, Some('վ' | 'Վ')) => ("vo", rest),
        ('ե' | 'Ե', _) if initial => ("ye", rest),
        ('և', _) if initial => ("yev", rest),
        _ => return None,
    };
    // A capital that becomes two letters takes the case of its word.
    let around = Around {
        before,
        after: rest,
    };
    let shape = match (capital, next, around.case()) {
        (false, _, _) => Shape::Plain,
        (true, Some('Ւ'), _) | (true, _, Shape::Upper) => Shape::Upper,
        (true, _, _) => Shape::Title,
    };
    Some(Spelled {
        spelling: Spelling::of(latin),
        shape,
        rest,
    })
}
