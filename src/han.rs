//! Han characters, where a rule decides their spelling.
//!
//! The tables give each character its most common reading in Mandarin. This
//! module reads the iteration marks `々` and `〻`, which stand for the
//! character before them: `佐々木` is written for `佐佐木`.

use super::{Spelled, Spelling};
use crate::engine::context::Shape;
use crate::engine::neutral_scalar;

/// Whether `scalar` is a Han ideograph: a character of the unified blocks,
/// their extensions, or the compatibility blocks.
pub(super) fn is_ideograph(scalar: char) -> bool {
    matches!(
        scalar,
        '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{20000}'..='\u{2fa1f}'
            | '\u{30000}'..='\u{323af}'
    )
}

/// Reads an iteration mark at the start of `text` as the Han character at
/// the end of `before`. Returns `None` for anything else, and for a mark
/// with no Han character in front of it, which the tables leave out.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    read_with(before, text, neutral_scalar)
}

/// [`read`] for a profile that reads Han characters in its own way:
/// `spelling` gives the reading of a character.
pub(super) fn read_with<'text>(
    before: &str,
    text: &'text str,
    spelling: impl Fn(char) -> Option<&'static str>,
) -> Option<Spelled<'text>> {
    let mut scalars = text.chars();
    let ('々' | '〻') = scalars.next()? else {
        return None;
    };
    let repeated = before
        .chars()
        .next_back()
        .filter(|scalar| is_ideograph(*scalar))?;
    Some(Spelled {
        spelling: Spelling::of(spelling(repeated)?),
        shape: Shape::Plain,
        rest: scalars.as_str(),
    })
}
