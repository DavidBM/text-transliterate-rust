//! Japanese kana, by the Hepburn system.
//!
//! One kana is one syllable, and the tables spell each as Hepburn does:
//! `か` is `ka`, `し` is `shi`. This module adds what Hepburn says about kana
//! that are read together:
//!
//! | Kana | Latin | Rule |
//! | --- | --- | --- |
//! | `きょ` `しゃ` `じゅ` | `kyo` `sha` `ju` | a small `ゃ ゅ ょ` after a kana in `i` replaces that `i` |
//! | `ファ` `ティ` `ヴァ` `ウィ` `シェ` | `fa` `ti` `va` `wi` `she` | a small vowel changes the vowel of the kana before it, in the pairs that write foreign sounds |
//! | `がっこう` `まっちゃ` | `gakkou` `matcha` | `っ` doubles the consonant after it, and is `t` before `ch` |
//! | `か` + U+3099, `ﾊﾟ` | `ga` `pa` | a voicing mark changes the consonant of the kana before it |
//! | `こゝろ` `いすゞ` | `kokoro` `isuzu` | an iteration mark repeats the kana before it, `ゞ` with a voiced consonant |
//! | `ユーコ` `ラーメン` `らーめん` | `yuuko` `raamen` `raamen` | the long vowel mark `ー` repeats the vowel before it |
//!
//! Hiragana, katakana, and half-width katakana are read alike.
//!
//! Long vowels are written as the kana write them: `さとう` is `satou` and
//! `おおの` is `oono`. Hepburn writes `satō`, and a passport `SATO`, but kana
//! alone do not tell a long vowel from two vowels that meet: `いのうえ` is
//! `Inoue`. The long vowel mark is written in the same way, as the vowel
//! that it makes long, so that a name has one spelling in both kinds of
//! kana: `ユーコ` and `ゆうこ` are both `yuuko`. After `o` the mark writes
//! `o` where hiragana mostly write `う`: `サトー` is `satoo`, and `さとう` is
//! `satou`. A mark with no vowel before it is not written.
//!
//! `ん` is always `n`. A particle is spelled as it is written: `は` is `ha`.

use super::Spelled;
use super::Spelling;
use crate::engine::context::Shape;

/// What a kana does in a word.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    /// A syllable of full size.
    Full,
    /// A small vowel, `ぁ ぃ ぅ ぇ ぉ`.
    SmallVowel,
    /// A small `ゃ ゅ ょ`.
    SmallY,
    /// A small `ゎ`.
    SmallWa,
    /// The doubling mark `っ`.
    Doubling,
    /// Anything else that is read on its own: `ん`, and the small `ゕ ゖ`.
    Other,
}

/// One kana as Hepburn spells it: a consonant, which can be empty, and a
/// vowel. `ん` has no vowel, which is a zero here.
#[derive(Clone, Copy, Debug)]
struct Kana {
    onset: &'static str,
    vowel: u8,
    kind: Kind,
}

impl Kana {
    const fn new(onset: &'static str, vowel: u8, kind: Kind) -> Self {
        Self { onset, vowel, kind }
    }

    /// The kana on its own.
    fn spelling(self) -> Spelling {
        let mut spelling = Spelling::of(self.onset);
        if self.vowel != 0 {
            spelling.push_byte(self.vowel);
        }
        spelling
    }
}

/// The katakana of full width for the half-width ones from U+FF66 to
/// U+FF9D, in that order. U+FF70 is the long vowel mark.
const FULL_WIDTH: [char; 56] = [
    'ヲ', 'ァ', 'ィ', 'ゥ', 'ェ', 'ォ', 'ャ', 'ュ', 'ョ', 'ッ', 'ー', 'ア', 'イ', 'ウ', 'エ', 'オ',
    'カ', 'キ', 'ク', 'ケ', 'コ', 'サ', 'シ', 'ス', 'セ', 'ソ', 'タ', 'チ', 'ツ', 'テ', 'ト', 'ナ',
    'ニ', 'ヌ', 'ネ', 'ノ', 'ハ', 'ヒ', 'フ', 'ヘ', 'ホ', 'マ', 'ミ', 'ム', 'メ', 'モ', 'ヤ', 'ユ',
    'ヨ', 'ラ', 'リ', 'ル', 'レ', 'ロ', 'ワ', 'ン',
];

/// The hiragana for a kana in any of its three forms. The four katakana
/// that have no hiragana, `ヷ ヸ ヹ ヺ`, stay as they are.
fn hiragana(scalar: char) -> Option<char> {
    match scalar {
        'ぁ'..='ゖ' | 'ヷ'..='ヺ' => Some(scalar),
        // A katakana is 96 places after its hiragana.
        'ァ'..='ヶ' => u32::from(scalar).checked_sub(0x60).and_then(char::from_u32),
        '\u{ff66}'..='\u{ff9d}' => {
            let index = u32::from(scalar).checked_sub(0xff66)?;
            hiragana(*FULL_WIDTH.get(index as usize)?)
        }
        _ => None,
    }
}

/// The spelling of a hiragana, or of one of `ヷ ヸ ヹ ヺ`.
fn syllable(kana: char) -> Option<Kana> {
    use Kind::{Doubling, Full, Other, SmallVowel, SmallWa, SmallY};
    let full = |onset, vowel| Kana::new(onset, vowel, Full);
    Some(match kana {
        'ぁ' => Kana::new("", b'a', SmallVowel),
        'ぃ' => Kana::new("", b'i', SmallVowel),
        'ぅ' => Kana::new("", b'u', SmallVowel),
        'ぇ' => Kana::new("", b'e', SmallVowel),
        'ぉ' => Kana::new("", b'o', SmallVowel),
        'ゃ' => Kana::new("y", b'a', SmallY),
        'ゅ' => Kana::new("y", b'u', SmallY),
        'ょ' => Kana::new("y", b'o', SmallY),
        'ゎ' => Kana::new("w", b'a', SmallWa),
        'っ' => Kana::new("", 0, Doubling),
        'ん' => Kana::new("n", 0, Other),
        // Both are read `ka` or `ga` in a place name, as in `霞ヶ関`.
        'ゕ' | 'ゖ' => Kana::new("k", b'a', Other),
        'あ' => full("", b'a'),
        // `ゐ ゑ を` were `wi we wo` once, and are read `i e o` today.
        'い' | 'ゐ' => full("", b'i'),
        'う' => full("", b'u'),
        'え' | 'ゑ' => full("", b'e'),
        'お' | 'を' => full("", b'o'),
        'か' => full("k", b'a'),
        'き' => full("k", b'i'),
        'く' => full("k", b'u'),
        'け' => full("k", b'e'),
        'こ' => full("k", b'o'),
        'が' => full("g", b'a'),
        'ぎ' => full("g", b'i'),
        'ぐ' => full("g", b'u'),
        'げ' => full("g", b'e'),
        'ご' => full("g", b'o'),
        'さ' => full("s", b'a'),
        'し' => full("sh", b'i'),
        'す' => full("s", b'u'),
        'せ' => full("s", b'e'),
        'そ' => full("s", b'o'),
        'ざ' => full("z", b'a'),
        'じ' | 'ぢ' => full("j", b'i'),
        'ず' | 'づ' => full("z", b'u'),
        'ぜ' => full("z", b'e'),
        'ぞ' => full("z", b'o'),
        'た' => full("t", b'a'),
        'ち' => full("ch", b'i'),
        'つ' => full("ts", b'u'),
        'て' => full("t", b'e'),
        'と' => full("t", b'o'),
        'だ' => full("d", b'a'),
        'で' => full("d", b'e'),
        'ど' => full("d", b'o'),
        'な' => full("n", b'a'),
        'に' => full("n", b'i'),
        'ぬ' => full("n", b'u'),
        'ね' => full("n", b'e'),
        'の' => full("n", b'o'),
        'は' => full("h", b'a'),
        'ひ' => full("h", b'i'),
        'ふ' => full("f", b'u'),
        'へ' => full("h", b'e'),
        'ほ' => full("h", b'o'),
        'ば' => full("b", b'a'),
        'び' => full("b", b'i'),
        'ぶ' => full("b", b'u'),
        'べ' => full("b", b'e'),
        'ぼ' => full("b", b'o'),
        'ぱ' => full("p", b'a'),
        'ぴ' => full("p", b'i'),
        'ぷ' => full("p", b'u'),
        'ぺ' => full("p", b'e'),
        'ぽ' => full("p", b'o'),
        'ま' => full("m", b'a'),
        'み' => full("m", b'i'),
        'む' => full("m", b'u'),
        'め' => full("m", b'e'),
        'も' => full("m", b'o'),
        'や' => full("y", b'a'),
        'ゆ' => full("y", b'u'),
        'よ' => full("y", b'o'),
        'ら' => full("r", b'a'),
        'り' => full("r", b'i'),
        'る' => full("r", b'u'),
        'れ' => full("r", b'e'),
        'ろ' => full("r", b'o'),
        'わ' => full("w", b'a'),
        'ゔ' => full("v", b'u'),
        'ヷ' => full("v", b'a'),
        'ヸ' => full("v", b'i'),
        'ヹ' => full("v", b'e'),
        'ヺ' => full("v", b'o'),
        _ => return None,
    })
}

/// A voicing mark.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mark {
    /// The two strokes that voice a consonant: `か` becomes `が`.
    Voiced,
    /// The circle that turns `は` into `ぱ`.
    Half,
}

/// The voicing mark at the start of `text`, in its combining, spacing, or
/// half-width form, and the text after it.
fn mark(text: &str) -> Option<(Mark, &str)> {
    let mut scalars = text.chars();
    let mark = match scalars.next()? {
        '\u{3099}' | '\u{309b}' | '\u{ff9e}' => Mark::Voiced,
        '\u{309a}' | '\u{309c}' | '\u{ff9f}' => Mark::Half,
        _ => return None,
    };
    Some((mark, scalars.as_str()))
}

/// The hiragana that `kana` becomes under a voicing mark. `None` is a kana
/// that the mark does not apply to.
fn marked(kana: char, mark: Mark) -> Option<char> {
    Some(match (kana, mark) {
        ('う', Mark::Voiced) => 'ゔ',
        ('わ', Mark::Voiced) => 'ヷ',
        ('ゐ', Mark::Voiced) => 'ヸ',
        ('ゑ', Mark::Voiced) => 'ヹ',
        ('を', Mark::Voiced) => 'ヺ',
        // In these rows the voiced kana is the next character.
        (
            'か' | 'き' | 'く' | 'け' | 'こ' | 'さ' | 'し' | 'す' | 'せ' | 'そ' | 'た' | 'ち'
            | 'つ' | 'て' | 'と' | 'は' | 'ひ' | 'ふ' | 'へ' | 'ほ',
            Mark::Voiced,
        ) => u32::from(kana).checked_add(1).and_then(char::from_u32)?,
        // And the one with the circle is the one after that.
        ('は' | 'ひ' | 'ふ' | 'へ' | 'ほ', Mark::Half) => {
            u32::from(kana).checked_add(2).and_then(char::from_u32)?
        }
        _ => return None,
    })
}

/// The kana without its voicing: `が` and `か` are both `か`.
fn unmarked(kana: char) -> char {
    let step = match kana {
        'ゔ' => return 'う',
        'が' | 'ぎ' | 'ぐ' | 'げ' | 'ご' | 'ざ' | 'じ' | 'ず' | 'ぜ' | 'ぞ' | 'だ' | 'ぢ'
        | 'づ' | 'で' | 'ど' | 'ば' | 'び' | 'ぶ' | 'べ' | 'ぼ' => 1,
        'ぱ' | 'ぴ' | 'ぷ' | 'ぺ' | 'ぽ' => 2,
        _ => return kana,
    };
    u32::from(kana)
        .checked_sub(step)
        .and_then(char::from_u32)
        .unwrap_or(kana)
}

/// Reads the kana at the start of `text` and the voicing mark after it.
/// Returns its hiragana, with the mark applied, and the text that follows.
///
/// A mark that does not apply to the kana is read with it and changes
/// nothing, so that it is not written on its own.
fn letter(text: &str) -> Option<(char, &str)> {
    let mut scalars = text.chars();
    let kana = hiragana(scalars.next()?)?;
    let rest = scalars.as_str();
    match mark(rest) {
        Some((mark, after)) => Some((marked(kana, mark).unwrap_or(kana), after)),
        None => Some((kana, rest)),
    }
}

/// The spelling of a kana and the small kana after it, where Hepburn reads
/// the two as one syllable.
fn joined(kana: Kana, small: Kana) -> Option<Spelling> {
    let palatal = matches!(kana.onset, "sh" | "ch" | "j");
    let (onset, glide): (&str, &str) = match (small.kind, kana.onset, kana.vowel, small.vowel) {
        // `きゃ` is `kya`, and `しゃ` is `sha`.
        (Kind::SmallY, onset, b'i', _) if !onset.is_empty() => {
            (onset, if palatal { "" } else { "y" })
        }
        // `テュ` `デュ` `フュ` `ヴュ`.
        (Kind::SmallY, "t" | "d", b'e', b'u') | (Kind::SmallY, "f" | "v", b'u', _) => {
            (kana.onset, "y")
        }
        // `ウィ` is `wi`. `うぅ` is a long `u`, and is read letter by letter.
        (Kind::SmallVowel, "", b'u', b'a' | b'i' | b'e' | b'o') => ("w", ""),
        // `ファ` `ヴァ` `ツァ`.
        (Kind::SmallVowel, "f" | "v" | "ts", b'u', b'a' | b'i' | b'e' | b'o') => (kana.onset, ""),
        // `クァ` and `グヮ`.
        (Kind::SmallVowel, "k" | "g", b'u', b'a' | b'i' | b'e' | b'o')
        | (Kind::SmallWa, "k" | "g", b'u', _) => (kana.onset, "w"),
        // `スィ` and `ズィ`.
        (Kind::SmallVowel, "s" | "z", b'u', b'i') => (kana.onset, ""),
        // `トゥ` and `ドゥ`.
        (Kind::SmallVowel, "t" | "d", b'o', b'u') => (kana.onset, ""),
        // `ティ` and `ディ`.
        (Kind::SmallVowel, "t" | "d", b'e', b'i') => (kana.onset, ""),
        // `シェ` is `she`, `イェ` is `ye`, and `キェ` is `kye`.
        (Kind::SmallVowel, onset, b'i', b'e') => (onset, if palatal { "" } else { "y" }),
        _ => return None,
    };
    let mut spelling = Spelling::of(onset);
    spelling.push(glide);
    spelling.push_byte(small.vowel);
    Some(spelling)
}

/// The letter that a doubling mark writes in front of `text`: the first
/// letter of the consonant that follows, and `t` before `ch`. Nothing is
/// written before a vowel, before `n`, and where no kana follows.
fn doubled(text: &str) -> Spelling {
    let next = letter(text).and_then(|(kana, _)| syllable(kana));
    let mut spelling = Spelling::new();
    if let Some(next) = next.filter(|next| next.kind == Kind::Full) {
        match next.onset.as_bytes() {
            [b'c', ..] => spelling.push_byte(b't'),
            [first, ..] => spelling.push_byte(*first),
            [] => {}
        }
    }
    spelling
}

/// The kana that an iteration mark at the end of `before` repeats: the last
/// kana, without its voicing.
fn repeated(before: &str) -> Option<char> {
    let mut scalars = before.chars().rev();
    let last = scalars.next()?;
    // A voicing mark belongs to the kana in front of it.
    let last = if mark(last.encode_utf8(&mut [0; 4])).is_some() {
        scalars.next()?
    } else {
        last
    };
    hiragana(last).map(unmarked)
}

/// Whether `scalar` is the long vowel mark, of full or of half width.
fn is_long_mark(scalar: char) -> bool {
    matches!(scalar, 'ー' | '\u{ff70}')
}

/// The vowel that a long vowel mark at the end of `before` makes long: the
/// vowel of the kana before the mark. `None` where no kana with a vowel
/// stands there, as after `ん` and at the start of a word.
///
/// A second and a third mark in a row repeat the same vowel. The search
/// goes no further back than that, so a long run of marks costs no more
/// than any other text.
fn lengthened(before: &str) -> Option<u8> {
    let mut scalars = before.chars().rev();
    let mut last = scalars.next()?;
    for _ in 0..2 {
        if !is_long_mark(last) {
            break;
        }
        last = scalars.next()?;
    }
    // A voicing mark belongs to the kana in front of it.
    if mark(last.encode_utf8(&mut [0; 4])).is_some() {
        last = scalars.next()?;
    }
    let vowel = syllable(hiragana(last)?)?.vowel;
    (vowel != 0).then_some(vowel)
}

/// Reads the kana at the start of `text`, with the kana and marks after it
/// that belong to the same syllable. `before` is the input up to `text`.
///
/// Returns `None` for a character that is not a kana, and for a mark with
/// nothing to act on, which the tables leave out.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let spelled = |spelling, rest| Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    };
    let mut scalars = text.chars();
    let first = scalars.next()?;
    if let 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' = first {
        let kana = repeated(before)?;
        let kana = if matches!(first, 'ゞ' | 'ヾ') {
            marked(kana, Mark::Voiced).unwrap_or(kana)
        } else {
            kana
        };
        return Some(spelled(syllable(kana)?.spelling(), scalars.as_str()));
    }
    if is_long_mark(first) {
        let mut spelling = Spelling::new();
        spelling.push_byte(lengthened(before)?);
        return Some(spelled(spelling, scalars.as_str()));
    }
    let (kana, rest) = letter(text)?;
    let kana = syllable(kana)?;
    match kana.kind {
        Kind::Doubling => Some(spelled(doubled(rest), rest)),
        Kind::Full => {
            let pair = letter(rest)
                .and_then(|(small, after)| Some((joined(kana, syllable(small)?)?, after)));
            match pair {
                Some((spelling, after)) => Some(spelled(spelling, after)),
                None => Some(spelled(kana.spelling(), rest)),
            }
        }
        _ => Some(spelled(kana.spelling(), rest)),
    }
}
