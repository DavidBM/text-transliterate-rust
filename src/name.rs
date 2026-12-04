//! Names of people: [`NameTransliterator`].
//!
//! A name is converted like any text, and then fitted to what a record of a
//! person needs:
//!
//! - **Letters only.** The result holds the letters `A` to `Z` in either
//!   case, with one space or one hyphen between two words. Anything else is
//!   left out ([`cleaned`] for the input, [`letters`] for the output).
//! - **A capital at the start of each word**, for the scripts that have no
//!   capitals ([`NameTransliterator::shaped`]).
//! - **The reading that a family name has**, where it differs from the
//!   reading of the same characters in other words.
//! - **Every spelling in use**, for matching ([`Variants`]).
//!
//! The converter reads a name one word at a time ([`words`]). A word is
//! converted by the locale's [`Transliterator`], so every rule of the
//! locale applies to names too.

use super::context;
use super::icao::{sign, Icao9303, Practice, Sign};
use super::reading::{self, Place};
use super::{normalized_locale, Standard, Transliterator};
use crate::error::{CustomRuleError, TransliterationError, UnmappedCharacter};
use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

#[path = "chinese_names.rs"]
mod chinese_names;
#[rustfmt::skip]
#[path = "generated_korean_names.rs"]
mod korean_names;
#[cfg(any(feature = "script-arabic", feature = "script-hebrew"))]
#[rustfmt::skip]
#[path = "generated_name_spellings.rs"]
mod name_spellings;
#[cfg(all(test, feature = "all-scripts", feature = "all-locales"))]
#[path = "name_tests.rs"]
mod name_tests;
#[path = "wade_giles.rs"]
mod wade_giles;

/// Which part of a name a text is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Position {
    Family,
    Given,
}

/// What stands between two words of a name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Separator {
    Space,
    Hyphen,
}

impl Separator {
    fn letter(self) -> char {
        match self {
            Self::Space => ' ',
            Self::Hyphen => '-',
        }
    }
}

/// One word of a name as it stands in the input, with what separates it
/// from the word before.
#[derive(Clone, Copy, Debug)]
struct Word<'text> {
    /// The separator in front of the word. The first word has none.
    separator: Option<Separator>,
    /// The word, with whatever is in it that a name does not keep.
    text: &'text str,
    /// Where the word starts in the name, in bytes.
    offset: usize,
}

/// Whether `scalar` separates two words of a name.
///
/// These are the separators of [`Icao9303`]: the spaces, the dashes, the
/// commas, and the dot between the parts of a name in katakana.
fn separates(scalar: char) -> bool {
    sign(scalar, true) == Some(Sign::Separator)
}

/// Whether the separator `scalar` is a hyphen or another dash. Every other
/// separator reads as a space.
fn is_dash(scalar: char) -> bool {
    let space = matches!(
        scalar,
        ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
    );
    scalar == '-'
        || scalar == '\u{2212}'
        || (!space && !scalar.is_ascii() && context::is_space_or_dash(scalar))
}

/// Splits a name into its words.
///
/// Separators at the start and at the end are dropped. A run of separators
/// is one hyphen when all of them are dashes, and one space otherwise:
/// `Anne - Marie` has a space.
fn words(name: &str) -> impl Iterator<Item = Word<'_>> {
    let mut rest = name;
    let mut first = true;
    core::iter::from_fn(move || {
        let mut separator = None;
        let leading = rest.find(|scalar| !separates(scalar)).unwrap_or(rest.len());
        let (gap, word) = rest.split_at_checked(leading)?;
        if !gap.is_empty() {
            separator = Some(if gap.chars().all(is_dash) {
                Separator::Hyphen
            } else {
                Separator::Space
            });
        }
        let length = word.find(separates).unwrap_or(word.len());
        let (text, after) = word.split_at_checked(length)?;
        if text.is_empty() {
            return None;
        }
        let offset = name.len().saturating_sub(word.len());
        rest = after;
        let separator = if first { None } else { separator };
        first = false;
        Some(Word {
            separator,
            text,
            offset,
        })
    })
}

/// Whether a word keeps `scalar` on its way into the conversion.
///
/// Letters and their marks are kept. So are the characters that change how
/// a letter beside them is read, although none of them is written: the
/// apostrophe inside a Ukrainian word, the joiners of the Indian scripts
/// and of Persian, and the spacing voicing marks of Japanese. Digits,
/// symbols, and other punctuation are dropped.
fn keeps(scalar: char) -> bool {
    context::is_letter(scalar)
        || context::is_any_mark(scalar)
        || matches!(
            scalar,
            '\'' | '\u{2019}' | '\u{200c}' | '\u{200d}' | '\u{309b}' | '\u{309c}'
        )
}

/// A word without the characters that a name does not keep. Most words are
/// returned as they are.
fn cleaned(word: &str) -> Cow<'_, str> {
    if word.chars().all(keeps) {
        Cow::Borrowed(word)
    } else {
        Cow::Owned(word.chars().filter(|scalar| keeps(*scalar)).collect())
    }
}

/// The byte offset in `word` of the character that is at `offset` in
/// [`cleaned`]`(word)`.
fn offset_in_word(word: &str, offset: usize) -> usize {
    let mut kept: usize = 0;
    for (index, scalar) in word.char_indices() {
        if keeps(scalar) {
            if kept >= offset {
                return index;
            }
            kept = kept.saturating_add(scalar.len_utf8());
        }
    }
    word.len()
}

/// Appends the ASCII letters of `text` to `output`, and leaves out
/// everything else: an apostrophe that a spelling carries, or a digit that
/// a custom rule wrote.
fn letters(text: &str, output: &mut String) {
    output.extend(text.chars().filter(char::is_ascii_alphabetic));
}

/// What a word is written in, which decides how its spelling is shaped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Script {
    /// A script with capitals, such as Latin or Cyrillic. The word keeps
    /// the case it has.
    Cased,
    /// Han characters alone: one syllable each.
    Han,
    /// Kana alone.
    Kana,
    /// Hangul alone.
    Hangul,
    /// Any other script without capitals, or a mix.
    Other,
}

/// Whether `scalar` is a kana, or a mark that stands with kana.
fn is_kana(scalar: char) -> bool {
    matches!(
        scalar,
        '\u{3041}'..='\u{309f}' | '\u{30a0}'..='\u{30ff}' | '\u{ff66}'..='\u{ff9f}'
    )
}

/// Whether `scalar` is a Hangul syllable or one of its letters.
fn is_hangul(scalar: char) -> bool {
    matches!(
        scalar,
        '\u{1100}'..='\u{11ff}' | '\u{3131}'..='\u{318e}' | '\u{a960}'..='\u{a97f}' | '\u{ac00}'..='\u{d7fb}'
    )
}

/// Whether `scalar` is a Georgian letter. Unicode files the letters that
/// Georgian is written in as small letters, with capitals that are used for
/// headlines only. A Georgian name has no capital, so it gets one here.
fn is_georgian(scalar: char) -> bool {
    matches!(scalar, '\u{10d0}'..='\u{10ff}')
}

/// The script of a word, classified in a single pass.
fn script(word: &str) -> Script {
    let mut all_han = true;
    let mut all_kana = true;
    let mut all_hangul = true;
    for scalar in word.chars() {
        if !context::is_letter(scalar) {
            continue;
        }
        if context::is_uppercase(scalar) || (context::is_lowercase(scalar) && !is_georgian(scalar))
        {
            return Script::Cased;
        }
        all_han &= reading::is_han(scalar);
        all_kana &= is_kana(scalar);
        all_hangul &= is_hangul(scalar);
    }
    if all_han {
        Script::Han
    } else if all_kana {
        Script::Kana
    } else if all_hangul {
        Script::Hangul
    } else {
        Script::Other
    }
}

/// The spellings of one word: the one that [`NameTransliterator::family`]
/// and [`given`](NameTransliterator::given) write, and then the others in
/// use.
#[derive(Clone, Debug, Default)]
struct Variants {
    spellings: Vec<String>,
}

impl Variants {
    /// Adds a spelling, unless it is empty or already there.
    fn add(&mut self, spelling: String) {
        if !spelling.is_empty() && !self.spellings.contains(&spelling) {
            self.spellings.push(spelling);
        }
    }
}

/// Writes `word` with a capital first and small letters after it.
fn capitalized(word: &str) -> String {
    let mut output = String::with_capacity(word.len());
    for (index, scalar) in word.chars().enumerate() {
        output.push(if index == 0 {
            scalar.to_ascii_uppercase()
        } else {
            scalar.to_ascii_lowercase()
        });
    }
    output
}

/// A stretch of a name that all of its spellings share, or a place where
/// they differ.
#[derive(Clone, Copy, Debug)]
enum Part<'text> {
    Same(&'text str),
    Choice(&'static [&'static str]),
}

/// Splits a Japanese name into the places where its spellings differ and
/// the stretches between them.
///
/// `romaji` is the name as the kana spell it, in small letters. A long
/// vowel is written in full (`satou`), without its second letter as on a
/// passport (`sato`), or with `h` for a long `o`, which passports allow
/// (`satoh`). `n` before `b`, `m`, and `p` is `m` on a passport (`namba`).
///
/// Kana do not tell a long vowel from two vowels that meet, so `ou` in
/// `Inoue` is a choice as well. A spelling too many does no harm in a
/// search.
///
/// `marked` says that the name has a long vowel mark, as `サトー` has. The
/// mark repeats the vowel before it, so every doubled vowel is a choice
/// then: `Maaku` is also `Maku`. A long `o` and a long `e` from a mark are
/// also given as hiragana write them, `Satou` and `Keiko`.
fn japanese_parts(romaji: &str, marked: bool) -> Vec<Part<'_>> {
    let mut parts = Vec::new();
    let mut rest = romaji;
    // The start of the stretch that no choice has interrupted yet.
    let mut same = romaji;
    while let Some(first) = rest.chars().next() {
        let after = rest.get(first.len_utf8()..).unwrap_or_default();
        let (choice, taken): (&'static [&'static str], usize) = match (first, after.chars().next())
        {
            ('o', Some('u')) => (&["ou", "o", "oh"], 2),
            ('o', Some('o')) if marked => (&["oo", "o", "oh", "ou"], 2),
            ('o', Some('o')) => (&["oo", "o", "oh"], 2),
            ('u', Some('u')) => (&["uu", "u"], 2),
            ('a', Some('a')) if marked => (&["aa", "a"], 2),
            ('i', Some('i')) if marked => (&["ii", "i"], 2),
            ('e', Some('e')) if marked => (&["ee", "e", "ei"], 2),
            ('n', Some('b' | 'm' | 'p')) => (&["n", "m"], 1),
            _ => {
                rest = after;
                continue;
            }
        };
        let before = same.len().saturating_sub(rest.len());
        if let Some(stretch) = same.get(..before).filter(|stretch| !stretch.is_empty()) {
            parts.push(Part::Same(stretch));
        }
        parts.push(Part::Choice(choice));
        rest = rest.get(taken..).unwrap_or_default();
        same = rest;
    }
    if !same.is_empty() {
        parts.push(Part::Same(same));
    }
    parts
}

/// A word after the custom rules whose replacement is not ASCII: text in
/// another script, such as the kana of a kanji name, which is read like
/// the rest of the word.
#[derive(Debug)]
struct Expanded<'word> {
    /// The word with each such replacement in the place of what it
    /// replaces.
    text: Cow<'word, str>,
    /// The part of `text` that no rule with an ASCII replacement takes.
    /// The tables read it, so its script is the script of the word. It is
    /// empty for a word that such rules take whole.
    read: Cow<'word, str>,
    /// Where each replacement stands: its start and its length in `text`,
    /// and the start and the length of what it replaced in the word.
    replaced: Vec<[usize; 4]>,
}

impl Expanded<'_> {
    /// The byte offset in the word of the character that is at `offset`
    /// in `text`. A character of a replacement has the offset of what was
    /// replaced.
    fn offset_in_word(&self, offset: usize) -> usize {
        // How much longer `text` is than the word, up to the replacement
        // at hand.
        let mut longer: usize = 0;
        let mut shorter: usize = 0;
        for [start, length, from, taken] in self.replaced.iter().copied() {
            if offset < start {
                break;
            }
            if offset < start.saturating_add(length) {
                return from;
            }
            longer = longer.saturating_add(length);
            shorter = shorter.saturating_add(taken);
        }
        offset.saturating_add(shorter).saturating_sub(longer)
    }
}

/// Applies the rules of `rules` whose replacement is not ASCII to `word`.
/// The rules with an ASCII replacement are left to the conversion, and
/// what they take is left out of [`Expanded::read`].
///
/// A rule matches as in [`Transliterator::with_rules`]: the longest input
/// wins, and the first rule among those of one length.
fn expanded<'word>(word: &'word str, rules: &[(&str, &str)]) -> Expanded<'word> {
    let mut expanded = Expanded {
        text: Cow::Borrowed(word),
        read: Cow::Borrowed(word),
        replaced: Vec::new(),
    };
    if rules.is_empty() {
        return expanded;
    }
    let mut text = String::with_capacity(word.len());
    let mut read = String::with_capacity(word.len());
    let mut rest = word;
    // Each pass goes on with a shorter `rest`: no rule has an empty input.
    while let Some(first) = rest.chars().next() {
        let at = word.len().saturating_sub(rest.len());
        match super::matching_rule(rules, rest) {
            Some((output, after)) if !output.is_ascii() => {
                let taken = rest.len().saturating_sub(after.len());
                expanded
                    .replaced
                    .push([text.len(), output.len(), at, taken]);
                text.push_str(output);
                read.push_str(output);
                rest = after;
            }
            Some((_, after)) => {
                let taken = rest.len().saturating_sub(after.len());
                text.push_str(rest.get(..taken).unwrap_or_default());
                rest = after;
            }
            None => {
                text.push(first);
                read.push(first);
                rest = rest.get(first.len_utf8()..).unwrap_or_default();
            }
        }
    }
    if text != word {
        expanded.text = Cow::Owned(text);
    }
    if read != word {
        expanded.read = Cow::Owned(read);
    }
    expanded
}

/// Every way to choose one spelling at each choice of `parts`, joined, up
/// to `limit` of them. The first takes the first spelling of every choice.
///
/// Past the limit, the choices that are left keep their first spelling, so
/// the result is cut the same way every time.
fn combinations(parts: &[Part<'_>], limit: usize) -> Vec<String> {
    let mut spellings = alloc::vec![String::new()];
    for part in parts {
        let (first, others): (&str, &[&str]) = match part {
            Part::Same(text) => (text, &[]),
            Part::Choice(choice) => match choice.split_first() {
                Some((first, others)) => (first, others),
                None => continue,
            },
        };
        let room = limit.checked_div(spellings.len()).unwrap_or(limit);
        let mut added = Vec::new();
        for other in others.iter().take(room.saturating_sub(1)) {
            for spelling in &spellings {
                let mut longer = spelling.clone();
                longer.push_str(other);
                added.push(longer);
            }
        }
        for spelling in &mut spellings {
            spelling.push_str(first);
        }
        spellings.append(&mut added);
    }
    spellings
}

/// How the Han characters of a Chinese name are written in Latin letters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HanStyle {
    /// Hanyu Pinyin, as in mainland China: the syllables of a name are one
    /// word, `Xiaoming`.
    Pinyin,
    /// Wade-Giles, as on most passports of Taiwan: a hyphen between the
    /// syllables of a name, `Hsiao-ming`.
    WadeGiles,
    /// Cantonese as the Hong Kong government spells it: each syllable is a
    /// word, `Siu Ming`.
    HongKong,
}

/// Splits a spelling at its capitals: `ZhangWei` is `Zhang` and `Wei`. The
/// tables start every syllable of a Han character with a capital.
fn syllables(spelling: &str) -> Vec<&str> {
    let mut syllables = Vec::new();
    let mut rest = spelling;
    while !rest.is_empty() {
        let end = rest
            .char_indices()
            .skip(1)
            .find(|(_, letter)| letter.is_ascii_uppercase())
            .map_or(rest.len(), |(index, _)| index);
        let (syllable, after) = rest.split_at_checked(end).unwrap_or((rest, ""));
        syllables.push(syllable);
        rest = after;
    }
    syllables
}

/// Every way to choose one spelling for each syllable of a name, up to
/// `limit` of them. The first takes the first spelling of every syllable.
///
/// Past the limit, the syllables that are left keep their first spelling.
fn chosen(choices: &[Vec<String>], limit: usize) -> Vec<Vec<&str>> {
    let mut names: Vec<Vec<&str>> = alloc::vec![Vec::new()];
    for choice in choices {
        let room = limit.checked_div(names.len()).unwrap_or(1).max(1);
        let mut longer = Vec::new();
        for spelling in choice.iter().take(room) {
            for name in &names {
                let mut name = name.clone();
                name.push(spelling.as_str());
                longer.push(name);
            }
        }
        if !longer.is_empty() {
            names = longer;
        }
    }
    names
}

/// Writes the syllables of a Chinese name as `style` joins them.
fn joined(syllables: &[&str], style: HanStyle) -> String {
    let mut name = String::new();
    for (index, syllable) in syllables.iter().enumerate() {
        match style {
            HanStyle::Pinyin => name.push_str(syllable),
            HanStyle::WadeGiles | HanStyle::HongKong => {
                if index > 0 {
                    name.push(if style == HanStyle::HongKong {
                        ' '
                    } else {
                        '-'
                    });
                }
                if index > 0 && style == HanStyle::WadeGiles {
                    name.push_str(&syllable.to_ascii_lowercase());
                } else {
                    name.push_str(&capitalized(syllable));
                }
            }
        }
    }
    if style == HanStyle::Pinyin {
        capitalized(&name)
    } else {
        name
    }
}

/// The form of an Arabic word that the table of names is searched with,
/// or `None` for a word that the table cannot hold: one with a letter of
/// another script, or with a vowel mark, which says how to read it.
///
/// One name is typed in several ways, and all of them have one key. The
/// hamza of an alif is often left out (`احمد` for `أحمد`), Egypt writes a
/// final `ي` without its dots (`على`), a final `ة` is typed as `ه`, and a
/// Persian keyboard gives `ی` and `ک`. The lengthening stroke, the
/// doubling mark, and the joiner that Persian writes inside a name are
/// left out. `arabic_key` in `tools/name_spellings.py` makes the same key
/// of the words of the table.
#[cfg(feature = "script-arabic")]
fn arabic_key(word: &str) -> Option<String> {
    let mut key = String::with_capacity(word.len());
    for scalar in word.chars() {
        key.push(match scalar {
            ARABIC_STROKE | ARABIC_DOUBLING | JOINER => continue,
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ی' | 'ى' => 'ي',
            'ک' => 'ك',
            'ة' => 'ه',
            'ء'..='غ' | 'ف'..='ي' | 'پ' | 'چ' | 'ژ' | 'گ' => scalar,
            _ => return None,
        });
    }
    Some(key).filter(|key| !key.is_empty())
}

/// The lengthening stroke of Arabic, U+0640, which stands for no sound.
#[cfg(feature = "script-arabic")]
const ARABIC_STROKE: char = '\u{640}';
/// The doubling mark of Arabic, U+0651.
#[cfg(feature = "script-arabic")]
const ARABIC_DOUBLING: char = '\u{651}';
/// The zero-width non-joiner, U+200C.
#[cfg(feature = "script-arabic")]
const JOINER: char = '\u{200c}';

/// The spellings in use for `word`, if it is a common name in a script
/// that does not write its vowels: Arabic or Hebrew, without vowel marks.
/// A word with marks is read as its marks say. `persian` says that the
/// locale reads the Arabic script as Persian, which has its own table.
///
/// `second` is the word after `word`, if the two can be one name: `عبد`
/// and a second word (`عبد الله`, Abdullah), or a word and `الدين` (`نور
/// الدين`, Noureddine). The table holds such a name under its two words
/// without a space, as it is also typed.
fn unvoweled(
    word: &str,
    second: Option<&str>,
    persian: bool,
) -> impl Iterator<Item = &'static str> {
    #[cfg_attr(
        not(any(feature = "script-arabic", feature = "script-hebrew")),
        allow(unused_mut)
    )]
    let mut found = "".split('|');
    #[cfg(feature = "script-arabic")]
    if let Some(mut key) = arabic_key(word) {
        let whole = match second.map(arabic_key) {
            Some(Some(second)) if key == "عبد" || second == "الدين" => {
                key.push_str(&second);
                true
            }
            Some(_) => false,
            None => true,
        };
        if whole {
            found = name_spellings::arabic(&key, persian);
        }
    }
    #[cfg(feature = "script-hebrew")]
    if second.is_none() && word.chars().all(|scalar| ('א'..='ת').contains(&scalar)) {
        found = name_spellings::hebrew(word);
    }
    #[cfg(not(feature = "script-arabic"))]
    let _ = (second, persian);
    #[cfg(not(any(feature = "script-arabic", feature = "script-hebrew")))]
    let _ = word;
    found.filter(|spelling| !spelling.is_empty())
}

/// Adds the spellings that the bearers of the Korean family name `hangul`
/// use in their passports, most common first: `김` is `Kim` far more often
/// than the `Gim` of the standard.
fn add_korean_family_names(hangul: &str, variants: &mut Variants) {
    for spelling in korean_names::family_name_spellings(hangul) {
        variants.add(String::from(*spelling));
    }
}

/// Converts the names of people to ASCII, for records and for matching.
///
/// A name is not ordinary text. A record wants it in letters alone, with
/// capitals where a reader expects them, and a search has to find a person
/// under every spelling that their documents may carry. This type does
/// those three things on top of the conversion that [`Transliterator`]
/// does:
///
/// | | [`Transliterator`] | `NameTransliterator` |
/// | --- | --- | --- |
/// | Output | any ASCII | the letters `A` to `Z` in either case, one space or hyphen between two words |
/// | A script without capitals | small letters, or a capital per syllable | a capital at the start of each word |
/// | A character without a mapping | `?`, or an error from `try_transliterate` | always an error |
/// | Spellings | one | one from [`family`](Self::family) and [`given`](Self::given), all in use from the `_variants` methods |
///
/// The family name and the given names are converted apart, because some
/// rules hold for one of them only. The crate does not put them together:
/// the order and what stands between them belong to your record.
///
/// ```
/// use text_transliterate::NameTransliterator;
///
/// # #[cfg(feature = "all-scripts")] {
/// let names = NameTransliterator::default();
/// // Japanese kana have no capitals, and the name gets one.
/// assert_eq!(names.given("きょうこ")?, "Kyouko");
/// // A Georgian name is written without the apostrophes of its ejectives.
/// assert_eq!(names.family("წერეთელი")?, "Tsereteli");
/// // Latin and Cyrillic names keep the capitals they have.
/// assert_eq!(names.family("van der Berg")?, "van der Berg");
/// assert_eq!(names.family("O’Brien-Müller")?, "OBrien-Muller");
/// # }
/// # Ok::<(), text_transliterate::UnmappedCharacter>(())
/// ```
///
/// # What is left out
///
/// Everything that is not a letter: apostrophes, full stops, digits,
/// symbols. `O'Brien` is `OBrien` and `St. John` is `St John`, as in the
/// machine-readable zone of a passport. A hyphen stays a hyphen, and a
/// comma or any kind of space is one space.
///
/// # Spellings in use
///
/// One name has several Latin spellings where the documents of a country
/// have followed different rules over time, or let the holder choose.
/// [`family_variants`](Self::family_variants) and
/// [`given_variants`](Self::given_variants) return them all, with the
/// spelling of [`family`](Self::family) or [`given`](Self::given) first:
///
/// | Names | Spellings |
/// | --- | --- |
/// | Japanese in kana | A long vowel in full, without its second letter, and `oh` for a long `o`: `Satou`, `Sato`, `Satoh`. `n` and `m` before `b`, `m`, `p`: `Nanba`, `Namba`. A name with the long vowel mark has the same spellings, and the one that hiragana would give: `サトー` is `Satoo`, `Sato`, `Satoh`, `Satou`. |
/// | Cyrillic | The spelling of the locale, and the two of ICAO Doc 9303 that [`Icao9303`] writes: `Yuliya`, `Iuliia`. |
/// | Chinese | A family name has the reading it has as a name: `曾` is `Zeng`, and `Ceng` in other words. `Lyu` is also `Lu`, as passports had it before 2012. A few family names have two readings in use, and both are given: `乐` is `Yue` and `Le`. |
/// | Chinese, locale `zh-TW` | Wade-Giles as Taiwan's passports print it, with a hyphen in a name of two syllables, and then Hanyu Pinyin, which a citizen may choose: `Chang`, `Zhang`. |
/// | Chinese, locales `zh-HK` and `yue` | Cantonese as the Hong Kong government spells it, one word per syllable, and then the other spellings in use for the same sound: `Cheung`, `Cheong`. |
/// | Korean family names | The spelling by the Revised Romanization, and the ones that passports show, most common first: `Gim`, `Kim`. The standard leaves the spelling of family names open, and 99 of 100 people named `김` write `Kim`. The table has the 164 family names that nearly all Koreans bear. |
/// | Arabic and Hebrew, without vowel marks | The spellings that the bearers of a common name use, most common first: `محمد` is `Mohamed`, `Mohammed`, `Mohammad`, `Mohamad`, `Muhammad`, and `יוסף` is `Yosef`, `Yousef`. The two scripts do not write their short vowels, so no rule can read `mhmd`. `عبد` and the word after it are one name: `عبد الله` is `Abdullah`. |
/// | Persian, locale `fa` | The same for the names of Iranians: `محمد` is `Mohammad`, and `حسین` is `Hossein`. |
///
/// Search with all of them. Store the first.
///
/// # Names without vowels
///
/// An Arabic or a Hebrew name is looked up in a table of common names,
/// because its letters do not say how it is read. The first spelling is
/// the one that most bearers of the name use among the people the table
/// was counted from (`tests/data/arabic-name-spellings.tsv` and its
/// neighbours say who they are). Know its limits:
///
/// - **The first spelling is the most common one, not this person's.** A
///   Saudi `محمد` is more often `Mohammed`, and an Egyptian `Mohamed`. The
///   table does not know the country. Search with the variants.
/// - **A name that is not in the table is spelled from its letters**,
///   without its short vowels: `نتنياهو` is `Ntnyahu`. The tables hold
///   given names better than family names, which are many and rare.
/// - **A word with vowel marks is read as the marks say**, and has that
///   one spelling: `مُحَمَّد` is `Muhammad`.
/// - **[`Transliterator`] does not use the tables.** In ordinary text a
///   word such as `علي` is not always a name.
///
/// ```
/// use text_transliterate::NameTransliterator;
///
/// # #[cfg(feature = "all-scripts")] {
/// let names = NameTransliterator::default();
/// assert_eq!(names.given("محمد")?, "Mohamed");
/// assert!(names.given_variants("محمد")?.contains(&"Muhammad".to_string()));
/// assert_eq!(names.given("عبد الله")?, "Abdullah");
/// assert_eq!(names.given("דוד")?, "David");
/// # }
/// # #[cfg(all(feature = "all-scripts", feature = "fa"))] {
/// let persian = NameTransliterator::new("fa")?;
/// assert_eq!(persian.given("محمد")?, "Mohammad");
/// # }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct NameTransliterator<'rules> {
    base: Transliterator,
    /// The converter of the same locale for a passport's spelling.
    passport: Icao9303,
    /// Whether the locale is Taiwan's, where names are in Wade-Giles.
    taiwan: bool,
    rules: &'rules [(&'rules str, &'rules str)],
}

impl NameTransliterator<'static> {
    /// Creates a converter for names with the rules of `locale`.
    ///
    /// The name of the locale is read as [`Transliterator::new`] reads it.
    /// [`NameTransliterator::default`] is the neutral profile.
    ///
    /// # Errors
    ///
    /// The errors of [`Transliterator::new`]: the name is no locale, or the
    /// build leaves out the Cargo feature that holds its rules.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::NameTransliterator;
    ///
    /// # #[cfg(feature = "bg")] {
    /// let bulgarian = NameTransliterator::new("bg-BG")?;
    /// assert_eq!(bulgarian.given("Христо")?, "Hristo");
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn new(locale: &str) -> Result<Self, TransliterationError> {
        let mut buffer = [0; 64];
        let taiwan = normalized_locale(locale, &mut buffer)
            .is_some_and(|name| name == "zh_tw" || name.starts_with("zh_tw@"));
        Ok(Self {
            base: Transliterator::new(locale)?,
            passport: Icao9303::new(locale)?,
            taiwan,
            rules: &[],
        })
    }
}

impl<'rules> NameTransliterator<'rules> {
    /// The most spellings that [`family_variants`](Self::family_variants)
    /// and [`given_variants`](Self::given_variants) return.
    ///
    /// A name with more is cut to this many, always in the same way: its
    /// last words keep their first spelling.
    pub const MAX_VARIANTS: usize = 256;

    /// Adds your own rules, which take precedence over the bundled ones.
    ///
    /// The rules match as those of [`Transliterator::with_rules`]. Use them
    /// for names that no rule can read, such as Japanese names in kanji.
    ///
    /// A replacement is the reading of the name in another script, or its
    /// spelling in ASCII:
    ///
    /// - **Text in another script** is read like the rest of the name, and
    ///   has every spelling that such a name has. Give the kana of a kanji
    ///   name, as a dictionary of names does. The other rules apply to the
    ///   replacement too.
    /// - **ASCII** is written as it is, with the capitals of a name.
    ///
    /// ```
    /// use text_transliterate::NameTransliterator;
    ///
    /// # #[cfg(feature = "ja")] {
    /// let japanese = NameTransliterator::new("ja")?;
    /// // A kanji has several readings, and the crate does not guess.
    /// assert_eq!(japanese.family("佐藤").unwrap_err().character, '佐');
    ///
    /// let readings = [("佐藤", "さとう"), ("山田", "yamada")];
    /// let japanese = japanese.with_rules(&readings)?;
    /// assert_eq!(japanese.family("佐藤")?, "Satou");
    /// assert_eq!(japanese.family_variants("佐藤")?, ["Satou", "Sato", "Satoh"]);
    /// assert_eq!(japanese.family("山田")?, "Yamada");
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the position of the first rule whose input is empty.
    pub fn with_rules<'new>(
        self,
        rules: &'new [(&'new str, &'new str)],
    ) -> Result<NameTransliterator<'new>, CustomRuleError> {
        if let Some(index) = rules.iter().position(|(input, _)| input.is_empty()) {
            return Err(CustomRuleError::EmptyInput(index));
        }
        Ok(NameTransliterator {
            base: self.base,
            passport: self.passport,
            taiwan: self.taiwan,
            rules,
        })
    }

    /// Converts a family name.
    ///
    /// # Errors
    ///
    /// Returns the first letter that has no mapping, and its byte offset in
    /// `name`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::NameTransliterator;
    ///
    /// # #[cfg(feature = "all-scripts")] {
    /// let names = NameTransliterator::default();
    /// assert_eq!(names.family("Жуков")?, "Zhukov");
    /// assert_eq!(names.family("ЖУКОВ")?, "ZHUKOV");
    /// assert_eq!(names.family("D'Angelo, Jr.")?, "DAngelo Jr");
    ///
    /// # }
    /// # Ok::<(), text_transliterate::UnmappedCharacter>(())
    /// ```
    pub fn family(&self, name: &str) -> Result<String, UnmappedCharacter> {
        self.first(name, Position::Family)
    }

    /// Converts the given names of a person.
    ///
    /// # Errors
    ///
    /// Returns the first letter that has no mapping, and its byte offset in
    /// `name`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::NameTransliterator;
    ///
    /// # #[cfg(feature = "all-scripts")] {
    /// let names = NameTransliterator::default();
    /// assert_eq!(names.given("Anne-Sophie  Élise")?, "Anne-Sophie Elise");
    /// assert_eq!(names.given("ジョン・スミス")?, "Jon Sumisu");
    /// # }
    /// # Ok::<(), text_transliterate::UnmappedCharacter>(())
    /// ```
    pub fn given(&self, name: &str) -> Result<String, UnmappedCharacter> {
        self.first(name, Position::Given)
    }

    /// Returns every spelling in use of a family name, for matching. The
    /// first is the one that [`family`](Self::family) returns.
    ///
    /// The type's documentation lists which names have more than one. There
    /// are at most [`MAX_VARIANTS`](Self::MAX_VARIANTS).
    ///
    /// # Errors
    ///
    /// Returns the first letter that has no mapping, and its byte offset in
    /// `name`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::NameTransliterator;
    ///
    /// # #[cfg(feature = "all-scripts")] {
    /// let names = NameTransliterator::default();
    /// assert_eq!(names.family_variants("さとう")?, ["Satou", "Sato", "Satoh"]);
    /// assert_eq!(names.family_variants("Smith")?, ["Smith"]);
    /// # }
    /// # Ok::<(), text_transliterate::UnmappedCharacter>(())
    /// ```
    pub fn family_variants(&self, name: &str) -> Result<Vec<String>, UnmappedCharacter> {
        self.all(name, Position::Family)
    }

    /// Returns every spelling in use of a person's given names, for
    /// matching. The first is the one that [`given`](Self::given) returns.
    ///
    /// # Errors
    ///
    /// Returns the first letter that has no mapping, and its byte offset in
    /// `name`.
    ///
    /// # Examples
    ///
    /// ```
    /// use text_transliterate::NameTransliterator;
    ///
    /// # #[cfg(feature = "ru")] {
    /// let russian = NameTransliterator::new("ru")?;
    /// assert_eq!(russian.given_variants("Юлия")?, ["Yuliya", "Iuliia"]);
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn given_variants(&self, name: &str) -> Result<Vec<String>, UnmappedCharacter> {
        self.all(name, Position::Given)
    }

    /// The spellings of `word` from the table of names that are written
    /// without their vowels, or of `word` and `second` as one name. Empty
    /// for a word that the table does not hold. With `all` unset, only the
    /// first is given.
    fn unvoweled(&self, word: &str, second: Option<&str>, all: bool) -> Variants {
        let persian = self.base.standard() == Standard::Persian;
        let mut variants = Variants::default();
        let most = if all { usize::MAX } else { 1 };
        for spelling in unvoweled(word, second, persian).take(most) {
            variants.add(String::from(spelling));
        }
        variants
    }

    /// The spellings of `word` and the word after it, if the two are one
    /// name that the table of names holds: `عبد الله` is `Abdullah`. A
    /// custom rule that takes a part of either word comes first.
    fn pair(&self, word: Word<'_>, second: Option<&Word<'_>>, all: bool) -> Option<Variants> {
        let second = second?;
        // Two-word entries exist only in the Arabic block; avoid cleaning and
        // expanding words of every other script.
        let has_arabic = |text: &str| {
            text.chars()
                .any(|scalar| ('\u{600}'..='\u{6ff}').contains(&scalar))
        };
        if !has_arabic(word.text) || !has_arabic(second.text) {
            return None;
        }
        let first = cleaned(word.text);
        let second = cleaned(second.text);
        if !self.rules.is_empty() {
            let untouched = |text: &str| expanded(text, self.rules).read == text;
            if !untouched(&first) || !untouched(&second) {
                return None;
            }
        }
        Some(self.unvoweled(&first, Some(&second), all))
            .filter(|variants| !variants.spellings.is_empty())
    }

    /// The spellings of the word at the start of `words`, and how many
    /// words they stand for: two where the first two are one name.
    fn next<'text>(
        &self,
        words: &[Word<'text>],
        position: Position,
        all: bool,
    ) -> Result<Option<(Variants, Word<'text>, usize)>, UnmappedCharacter> {
        let Some(word) = words.first().copied() else {
            return Ok(None);
        };
        if let Some(variants) = self.pair(word, words.get(1), all) {
            return Ok(Some((variants, word, 2)));
        }
        Ok(Some((self.word(word, position, all)?, word, 1)))
    }

    /// The one spelling of `name`.
    fn first(&self, name: &str, position: Position) -> Result<String, UnmappedCharacter> {
        let mut output = String::with_capacity(name.len());
        let mut iter = words(name).peekable();
        while let Some(word) = iter.next() {
            // A pure ASCII-alphabetic word with no custom rules needs no
            // cleaning, script scan, or temporary allocations.
            if self.rules.is_empty() && word.text.bytes().all(|byte| byte.is_ascii_alphabetic()) {
                if let Some(separator) = word.separator.filter(|_| !output.is_empty()) {
                    output.push(separator.letter());
                }
                output.push_str(word.text);
                continue;
            }
            let variants = if let Some(variants) = self.pair(word, iter.peek(), false) {
                iter.next();
                variants
            } else {
                self.word(word, position, false)?
            };
            let Some(spelling) = variants.spellings.first() else {
                continue;
            };
            if let Some(separator) = word.separator.filter(|_| !output.is_empty()) {
                output.push(separator.letter());
            }
            output.push_str(spelling);
        }
        Ok(output)
    }

    /// Every spelling of `name`: each choice of one spelling per word.
    fn all(&self, name: &str, position: Position) -> Result<Vec<String>, UnmappedCharacter> {
        let mut names = alloc::vec![String::new()];
        let words: Vec<Word<'_>> = words(name).collect();
        let mut rest = words.as_slice();
        while let Some((variants, word, taken)) = self.next(rest, position, true)? {
            rest = rest.get(taken..).unwrap_or_default();
            if variants.spellings.is_empty() {
                continue;
            }
            let room = Self::MAX_VARIANTS
                .checked_div(names.len())
                .unwrap_or(1)
                .max(1);
            let mut longer = Vec::new();
            for spelling in variants.spellings.iter().take(room) {
                for name in &names {
                    let mut name = name.clone();
                    if let Some(separator) = word.separator.filter(|_| !name.is_empty()) {
                        name.push(separator.letter());
                    }
                    name.push_str(spelling);
                    longer.push(name);
                }
            }
            names = longer;
        }
        Ok(names)
    }

    /// The spellings of one word. With `all` unset, only the first is
    /// worked out.
    fn word(
        &self,
        word: Word<'_>,
        position: Position,
        all: bool,
    ) -> Result<Variants, UnmappedCharacter> {
        let cleaned = cleaned(word.text);
        // The rules that write ASCII, which the conversion applies. A rule
        // with any other replacement has been applied by then.
        let written: Cow<'_, [(&str, &str)]> = if self.rules.iter().all(|(_, to)| to.is_ascii()) {
            Cow::Borrowed(self.rules)
        } else {
            let ascii = self.rules.iter().filter(|(_, to)| to.is_ascii());
            Cow::Owned(ascii.copied().collect())
        };
        let expanded = expanded(&cleaned, self.rules);
        let source: &str = &expanded.text;
        let unmapped = |error: UnmappedCharacter, covered: usize| UnmappedCharacter {
            character: error.character,
            byte_offset: word.offset.saturating_add(offset_in_word(
                word.text,
                expanded.offset_in_word(covered.saturating_add(error.byte_offset)),
            )),
        };
        let source_script = script(source);
        if let (Script::Han, Some(style)) = (source_script, self.han_style()) {
            return self.chinese_word(source, &written, position, style, all, unmapped);
        }
        // The script of the part that the tables read. A word that the
        // rules write whole has the script it is written in.
        let script = if expanded.read == source {
            source_script
        } else if expanded.read.chars().any(context::is_letter) {
            script(&expanded.read)
        } else {
            source_script
        };
        // A common name of Arabic or Hebrew, which is written without its
        // vowels, has the spellings that its bearers use. A rule of the
        // caller that spells a part of the word comes first.
        if script == Script::Other && expanded.read == source {
            let variants = self.unvoweled(source, None, all);
            if !variants.spellings.is_empty() {
                return Ok(variants);
            }
        }
        let korean = self.base.standard() == Standard::Korean && script == Script::Han;
        // In Korean, the first character of a given name is read as at the
        // start of any word, where the engine reads a family name.
        let given = match source.chars().next() {
            Some(first) if korean && position == Position::Given => {
                reading::korean_syllable(first, Place::GivenStart).map(|syllable| {
                    let mut respelled = String::from(syllable);
                    respelled.push_str(source.get(first.len_utf8()..).unwrap_or_default());
                    respelled
                })
            }
            _ => None,
        };
        let converted = self
            .base
            .for_names()
            .convert_strict(given.as_deref().unwrap_or(source), &written)
            .map_err(|error| unmapped(error, 0))?;
        let mut spelling = String::with_capacity(converted.len());
        letters(&converted, &mut spelling);
        let mut variants = Variants::default();
        if all && script == Script::Kana {
            variants.add(Self::shaped(&spelling, script));
            let romaji = spelling.to_ascii_lowercase();
            let marked = source.contains(['ー', '\u{ff70}']);
            let parts = japanese_parts(&romaji, marked);
            for romaji in combinations(&parts, Self::MAX_VARIANTS) {
                variants.add(capitalized(&romaji));
            }
            return Ok(variants);
        }
        variants.add(Self::shape_owned(spelling, script));
        if all {
            match script {
                Script::Cased => self.add_passport_spellings(source, &mut variants),
                Script::Hangul if position == Position::Family => {
                    add_korean_family_names(source, &mut variants);
                }
                Script::Han if korean && position == Position::Family => {
                    let hangul: Option<String> = source
                        .chars()
                        .enumerate()
                        .map(|(index, scalar)| {
                            let place = if index == 0 {
                                Place::FamilyStart
                            } else {
                                Place::Inside
                            };
                            reading::korean_syllable(scalar, place)
                        })
                        .collect();
                    add_korean_family_names(&hangul.unwrap_or_default(), &mut variants);
                }
                Script::Han | Script::Kana | Script::Hangul | Script::Other => {}
            }
        }
        Ok(variants)
    }

    /// How this converter writes a Chinese name. `None` for a locale that
    /// reads Han characters in another language, or not at all.
    fn han_style(&self) -> Option<HanStyle> {
        match self.base.standard() {
            Standard::Cantonese => Some(HanStyle::HongKong),
            Standard::Japanese | Standard::Korean => None,
            _ if self.taiwan => Some(HanStyle::WadeGiles),
            _ => Some(HanStyle::Pinyin),
        }
    }

    /// The spellings of one word in Han characters, as a Chinese name.
    ///
    /// The characters are read one syllable each. A family name that has a
    /// reading of its own gets it, and the syllables are joined as `style`
    /// joins them.
    fn chinese_word(
        &self,
        source: &str,
        rules: &[(&str, &str)],
        position: Position,
        style: HanStyle,
        all: bool,
        unmapped: impl Fn(UnmappedCharacter, usize) -> UnmappedCharacter,
    ) -> Result<Variants, UnmappedCharacter> {
        // The reading of the family name, where it is not the reading that
        // its characters have in other words.
        let own = match (position, style) {
            (Position::Given, _) => None,
            (Position::Family, HanStyle::HongKong) => reading::hong_kong::family_name(source),
            (Position::Family, _) => chinese_names::family_name(source),
        };
        let (reading, covered) = own.unwrap_or(("", 0));
        let covered: usize = source.chars().take(covered).map(char::len_utf8).sum();
        let rest = source.get(covered..).unwrap_or_default();
        let converted = self
            .base
            .for_names()
            .convert_strict(rest, rules)
            .map_err(|error| unmapped(error, covered))?;
        let mut spelling = String::from(reading);
        letters(&converted, &mut spelling);
        let pinyin = syllables(&spelling);

        // The spellings of each syllable, the one that is written first.
        let characters: Vec<char> = source.chars().collect();
        let mut choices: Vec<Vec<String>> = Vec::with_capacity(pinyin.len());
        for (index, syllable) in pinyin.iter().enumerate() {
            let mut choice = Vec::new();
            match style {
                HanStyle::Pinyin => {
                    choice.push(String::from(*syllable));
                    // A passport from before the rule of 2012 has `LU`.
                    match *syllable {
                        "Lyu" => choice.push(String::from("Lu")),
                        "Nyu" => choice.push(String::from("Nu")),
                        _ => {}
                    }
                }
                HanStyle::WadeGiles => {
                    choice.push(String::from(
                        wade_giles::wade_giles(syllable).unwrap_or(syllable),
                    ));
                    choice.extend(wade_giles::other_spelling(syllable).map(String::from));
                }
                HanStyle::HongKong => {
                    choice.push(String::from(*syllable));
                    // One character, one syllable, unless a custom rule
                    // read several characters together.
                    if characters.len() == pinyin.len() && own.is_none() {
                        let character = characters.get(index).copied().unwrap_or_default();
                        choice
                            .extend(reading::hong_kong::alternatives(character).map(String::from));
                    }
                }
            }
            choices.push(choice);
        }
        // The second reading that some families of the name use.
        if all && position == Position::Family && style != HanStyle::HongKong {
            if let (Some((other, _)), Some(first)) =
                (chinese_names::other_reading(source), choices.first_mut())
            {
                first.push(match style {
                    HanStyle::WadeGiles => {
                        String::from(wade_giles::wade_giles(other).unwrap_or(other))
                    }
                    _ => String::from(other),
                });
            }
        }

        let mut variants = Variants::default();
        let limit = if all { Self::MAX_VARIANTS } else { 1 };
        for name in chosen(&choices, limit) {
            variants.add(joined(&name, style));
        }
        if variants.spellings.is_empty() {
            // Nothing was written, as for a custom rule with no letters.
            return Ok(variants);
        }
        // Taiwan lets a citizen choose Hanyu Pinyin too, and prints its `ü`
        // as `U`.
        if all && style == HanStyle::WadeGiles {
            variants.add(joined(&pinyin, HanStyle::Pinyin));
            let plain: Vec<&str> = pinyin
                .iter()
                .map(|syllable| match *syllable {
                    "Lyu" => "Lu",
                    "Nyu" => "Nu",
                    other => other,
                })
                .collect();
            variants.add(joined(&plain, HanStyle::Pinyin));
        }
        Ok(variants)
    }

    /// Gives the letters of a converted word the capitals of a name. A word
    /// of a script with capitals keeps its own. Any other word gets one
    /// capital, at its start.
    /// Shapes an already-owned ASCII `spelling` in place to avoid a second
    /// allocation when the caller no longer needs the unshaped letters.
    fn shape_owned(mut spelling: String, script: Script) -> String {
        match script {
            Script::Cased => spelling,
            Script::Han | Script::Kana | Script::Hangul | Script::Other => {
                spelling.make_ascii_lowercase();
                if let Some(first) = spelling.get_mut(..1) {
                    first.make_ascii_uppercase();
                }
                spelling
            }
        }
    }

    fn shaped(spelling: &str, script: Script) -> String {
        match script {
            Script::Cased => String::from(spelling),
            Script::Han | Script::Kana | Script::Hangul | Script::Other => capitalized(spelling),
        }
    }

    /// Adds the spellings that a passport has for a word in Cyrillic
    /// letters: the tables of ICAO Doc 9303 as printed, and the rule of the
    /// State where it differs.
    ///
    /// A passport is in capitals. The spelling takes the capitals of the
    /// word instead: all of them when the word has no small letter, and
    /// the first otherwise.
    fn add_passport_spellings(&self, word: &str, variants: &mut Variants) {
        if !word
            .chars()
            .any(|scalar| matches!(scalar, '\u{400}'..='\u{52f}'))
        {
            return;
        }
        let capitals = !word.chars().any(context::is_lowercase);
        for practice in [Practice::Standard, Practice::National] {
            let Ok(passport) = self.passport.with_practice(practice).identifier(word) else {
                continue;
            };
            let mut spelling = String::with_capacity(passport.len());
            letters(&passport, &mut spelling);
            variants.add(if capitals {
                spelling
            } else {
                capitalized(&spelling)
            });
        }
    }
}
