//! Hebrew, by the simple transliteration of the Academy of the Hebrew
//! Language.
//!
//! The Academy set the rules in 2006, for "passports, certificates, official
//! forms, notices, stamps, and signs". They were published in the official
//! gazette (*Reshumot, Yalkut HaPirsumim* 5764, 17 January 2008, pages 1428
//! to 1431) and the United Nations adopted them in 2007, resolution IX/9.
//! The text read for this module is האקדמיה ללשון העברית, *התעתיק מעברית
//! לאותיות לטיניות*, edition of 2025,
//! <https://old.hebrew-academy.org.il/wp-content/uploads/taatik-ivrit-latinit-2025-1.pdf>,
//! and UNGEGN Working Group on Romanization Systems, *Report on the current
//! status of United Nations romanization systems for geographical names:
//! Hebrew*, version 4.0, 2013, <https://www.eki.ee/wgrs/rom1_he.pdf>. The
//! Academy's `ẖ` for `ח` is `h` here.
//!
//! The rules need the points, the dots and strokes that write the vowels.
//! Unicode puts the points of one letter in a fixed order, the vowel before
//! the dot in the letter, so a letter is read with all of its points:
//!
//! | Hebrew | Latin | Rule |
//! | --- | --- | --- |
//! | `בּ` `כּ` `פּ` | `b` `k` `p` | the dot in the letter (dagesh) hardens `v` `kh` `f` |
//! | `שָׁלוֹם` `שָׂרָה` | `shalom` `sara` | the dot on `ש` tells `sh` from `s`, wherever it stands among the points |
//! | `יוֹסֵף` `וּמִגְדָּל` `מִצְוֹת` | `yosef` `umigdal` `mitsvot` | `ו` with a holam is `o`, and with a dagesh `u`. After a letter that has its own vowel it is the consonant `v` |
//! | `גִּיל` `אֵיתָן` | `gil` `etan` | `י` after `i` or `e` only makes the vowel long, and is not written |
//! | `גַּנּוֹת` `אַיָּלוֹן` | `gannot` `ayyalon` | a dagesh after a vowel doubles the letter, |
//! | `מְנַשֶּׁה` `חֲבַצֶּלֶת` `נַהֲרִיָּה` | `menashe` `havatselet` `nahariya` | but not `sh` and `ts`, and not `y` after `i`, |
//! | `הַכֶּרֶם` `מִטּוּדֵלָה` | `hakerem` `mitudela` | and not after the article and the other one-letter words written joined to the next |
//! | `יָאִיר` `אַהֲרֹן` `גֵּרָא` `רִאשׁוֹן` | `ya'ir` `aharon` `gera` `rishon` | `א` is `'` inside a word. It is not written at the start or the end, or where it is silent |
//! | `יָעֵל` `עֵין` `גֶּבַע` | `ya'el` `en` `geva` | `ע` is `'` inside a word only |
//! | `שִׁירָה` `עֲשָׂהאֵל` `נֹגַהּ` | `shira` `asa'el` `nogah` | `ה` without a vowel is silent, unless it has the dot |
//! | `גִּלְבּוֹעַ` `נֹחַ` | `gilboa` `noah` | a patah under a last `ע ח הּ` is read before the letter |
//! | `רְחוֹבוֹת` `גְּאוּלִים` `כְּפַר` `בְּנֵי בְּרָק` | `rehovot` `ge'ulim` `kfar` `bne brak` | sheva is `e` only where it is sounded (see below) |
//! | `יָקְנְעָם` `נָעֳמִי` | `yokne'am` `no'omi` | qamats is `o` before a sheva or a hataf qamats, and `a` elsewhere |
//! | `יִצְהָר` `הַקְהֵל` | `yits'har` `hak'hel` | an apostrophe keeps `ts` or `k` apart from an `h` that follows at once |
//! | `ג׳וֹרְג׳` `ז׳` `צ׳` | `jorj` `zh` `ch` | `ג ז צ` with a geresh write foreign sounds |
//! | `ג'בל` `ג׳בל` | `jvl` `jvl` | an apostrophe after these letters is a geresh too, and the word goes on after either sign |
//!
//! The cantillation accents and the meteg are read with the letter and not
//! written. The maqaf, the gershayim, and a geresh after any other letter are
//! left to the tables: `-`, `"`, `'`.
//!
//! # Sheva
//!
//! The Academy writes `e` for a sheva "only where it is sounded", and gives
//! `Kfar Vradim`, `Bne Brak`, `Rehovot`, `Ge'ulim`. In Israeli Hebrew a sheva
//! is sounded in these places, which the module follows (the table of
//! conditions in "Shva", Wikipedia, section "Pronunciation in Modern
//! Hebrew", <https://en.wikipedia.org/wiki/Shva>, read in December 2026):
//!
//! - under the first letter of a word, if that letter is one of `י ל מ נ ר`,
//!   or the second letter is one of `א ה ע`;
//! - under the first of two letters that are the same: `הַסּוֹלְלִים`,
//!   `hasolelim`;
//! - under a letter inside a word, after a letter that has a sheva too:
//!   `יָקְנְעָם`.
//!
//! A sheva under a one-letter word that is joined to the next (`בְּ`, `לְ`,
//! `וְ`) is sounded as well. Only the meaning tells such a word from the
//! first letter of a longer one, so the module does not write it:
//! `בְּרֵאשִׁית` is `breshit`.
//!
//! # Without points
//!
//! Most Hebrew is written without points, and then no rule can tell the
//! vowels: `דוד` is `dvd`. Three rules need no points:
//!
//! | Hebrew | Latin | Rule |
//! | --- | --- | --- |
//! | `בן` `כרמל` `פתח` | `bn` `krml` `pth` | `ב`, `כ`, and `פ` at the start of a word are `b`, `k`, and `p`. No Hebrew word starts with their soft sounds. A foreign name that starts with `f` is read with `p` too (`פרידמן`, `Friedman`, is `prydmn`), since the letters do not tell it from a Hebrew one. In a word with points, a `פ` without the dot is `f` wherever it stands: that is how such a name is pointed (`פְרַנְץ`, `Franz`) |
//! | `שלום` | `shlvm` | `ש` without a dot is `sh`, which it is far more often than `s` |
//! | `אברהם` `מאיר` `עמוס` `יהושע` | `vrhm` `m'yr` `mvs` `yhvsh` | `א` and `ע` are written inside a word only |
//!
//! # What the module does not do
//!
//! - It does not add vowels to text without points.
//! - It does not know a qamats that is `o` by the grammar of the word alone,
//!   as in `כָּל`. A verb such as `שָׁמְרוּ`, `shamru`, is read `shomru`,
//!   unless a meteg marks the long vowel.
//! - It does not know a sounded sheva under a joined one-letter word, as
//!   said above.
//! - It does not tell Yiddish from Hebrew. The Yiddish letter pairs are
//!   spelled as in the tables, with `ײַ` as `ay`. `אָ` is the Hebrew `a`, not
//!   the Yiddish `o`.
//! - A name with a spelling of its own (`Cohen`, `Jerusalem`) is not known.
//! - The presentation forms, U+FB1D to U+FB4F, are left to the tables.
//!
//! # Speed
//!
//! Every letter of a text comes through [`read`], so the code is laid out
//! for the letter that is met most often: one without points, between
//! letters of the same block.
//!
//! - The facts about a character are in two tables, `SIGNS` and
//!   `CONSONANTS`, with one entry for each character of the block. The
//!   functions that state the facts fill them when the crate is compiled.
//! - A character of the block is found by its two bytes, without decoding
//!   it.
//! - A spelling that is known when the crate is compiled is a `Latin`,
//!   which holds it ready as one block of bytes.
//! - `read` looks up the rule of the letter and goes to one function for
//!   that rule. Each has the arguments of `read`.
//! - The look at the letter before and at the letter after sees the common
//!   case by two bytes, in line. The loops for the other cases are
//!   functions of their own, so that the common case stays short.

use super::Spelled;
use super::Spelling;
use super::Word;
use crate::engine::context::Shape;

/// How many points and accents are read with one letter. A letter of the
/// Bible carries four at most. Marks beyond these are left to the tables.
const MARKS: usize = 10;

/// The geresh, a stroke after a letter. The apostrophe of a keyboard and
/// the curved one of a word processor stand for it in most text.
const GERESH: [char; 3] = ['\u{5f3}', '\'', '\u{2019}'];

/// The Yiddish double yod, `ײ`.
const DOUBLE_YOD: char = '\u{5f2}';

/// A vowel point. The numbers are those that [`Points`] keeps.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Vowel {
    /// No vowel, or a short `e`.
    Sheva = 1,
    HatafSegol,
    HatafPatah,
    HatafQamats,
    Hiriq,
    Tsere,
    Segol,
    Patah,
    Qamats,
    Holam,
    Qubuts,
    /// The qamats that Unicode marks as the short one, U+05C7.
    QamatsQatan,
}

impl Vowel {
    /// The vowel with the number `number`, and none for zero.
    fn of(number: u16) -> Option<Self> {
        Some(match number {
            1 => Self::Sheva,
            2 => Self::HatafSegol,
            3 => Self::HatafPatah,
            4 => Self::HatafQamats,
            5 => Self::Hiriq,
            6 => Self::Tsere,
            7 => Self::Segol,
            8 => Self::Patah,
            9 => Self::Qamats,
            10 => Self::Holam,
            11 => Self::Qubuts,
            12 => Self::QamatsQatan,
            _ => return None,
        })
    }
}

/// What the points on one letter say, or what one point says.
///
/// It is one number: the vowel in the four low bits, a second vowel in the
/// next four, and one bit for each of the other points. Reading a point is
/// then a few steps on a number, with nothing written to memory, and a
/// letter without points is the number zero.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Points(u16);

impl Points {
    /// No point: the letter of a text that is written without points.
    const NONE: Self = Self(0);
    /// The vowel under or over the letter: the number of a [`Vowel`], and
    /// zero for none.
    const VOWEL: u16 = 0x000f;
    /// A second vowel, four bits higher. Only `יְרוּשָׁלִַם` is written with
    /// two.
    const SECOND: u16 = 0x00f0;
    /// The dot in the letter. It hardens `ב כ פ`, doubles a letter, makes a
    /// `ו` the vowel `u`, and makes a last `ה` sound.
    const DAGESH: Self = Self(0x0100);
    /// The dot on the right of `ש`: `sh`.
    const SHIN: Self = Self(0x0200);
    /// The dot on the left of `ש`: `s`.
    const SIN: Self = Self(0x0400);
    /// The line over a letter that says it is soft.
    const RAFE: Self = Self(0x0800);
    /// The stroke beside a vowel that says it is long.
    const METEG: Self = Self(0x1000);
    /// The holam that Unicode keeps for a `ו` that is a consonant, U+05BA.
    const AFTER_VAV: Self = Self(0x2000);
    /// A cantillation accent, which is read with the letter and says
    /// nothing. The bit tells an accent from a character that is no point.
    /// [`Self::add`] does not keep it.
    const ACCENT: Self = Self(0x8000);

    /// The point that writes `vowel`.
    const fn vowel_point(vowel: Vowel) -> Self {
        Self(vowel as u16)
    }

    /// What `scalar` says if it is a point or an accent, and nothing if it
    /// is not one.
    const fn of(scalar: char) -> Self {
        match scalar {
            // The cantillation accents, which are not written.
            '\u{591}'..='\u{5af}' => Self::ACCENT,
            '\u{5b0}' => Self::vowel_point(Vowel::Sheva),
            '\u{5b1}' => Self::vowel_point(Vowel::HatafSegol),
            '\u{5b2}' => Self::vowel_point(Vowel::HatafPatah),
            '\u{5b3}' => Self::vowel_point(Vowel::HatafQamats),
            '\u{5b4}' => Self::vowel_point(Vowel::Hiriq),
            '\u{5b5}' => Self::vowel_point(Vowel::Tsere),
            '\u{5b6}' => Self::vowel_point(Vowel::Segol),
            '\u{5b7}' => Self::vowel_point(Vowel::Patah),
            '\u{5b8}' => Self::vowel_point(Vowel::Qamats),
            '\u{5b9}' => Self::vowel_point(Vowel::Holam),
            '\u{5ba}' => Self(Self::vowel_point(Vowel::Holam).0 | Self::AFTER_VAV.0),
            '\u{5bb}' => Self::vowel_point(Vowel::Qubuts),
            '\u{5c7}' => Self::vowel_point(Vowel::QamatsQatan),
            '\u{5bc}' => Self::DAGESH,
            '\u{5bd}' => Self::METEG,
            '\u{5bf}' => Self::RAFE,
            '\u{5c1}' => Self::SHIN,
            '\u{5c2}' => Self::SIN,
            _ => Self::NONE,
        }
    }

    /// Takes note of one more point or accent on the letter. The first
    /// vowel that is read is the vowel of the letter, and the last of the
    /// others is the second.
    fn add(&mut self, point: Self) {
        let vowel = point.0 & Self::VOWEL;
        if vowel != 0 {
            if self.0 & Self::VOWEL == 0 {
                self.0 |= vowel;
            } else {
                self.0 = (self.0 & !Self::SECOND) | vowel.wrapping_shl(4);
            }
        }
        self.0 |= point.0 & !(Self::VOWEL | Self::ACCENT.0);
    }

    /// Whether the point `point` is among these.
    fn has(self, point: Self) -> bool {
        self.0 & point.0 != 0
    }

    /// The vowel under or over the letter.
    fn vowel(self) -> Option<Vowel> {
        Vowel::of(self.0 & Self::VOWEL)
    }

    /// A second vowel.
    fn second(self) -> Option<Vowel> {
        Vowel::of((self.0 & Self::SECOND).wrapping_shr(4))
    }

    /// Whether the letter has the dot in it.
    fn dagesh(self) -> bool {
        self.has(Self::DAGESH)
    }

    /// Whether the letter has a vowel that is sounded for certain: any but
    /// a sheva.
    fn full(self) -> bool {
        self.vowel().is_some_and(|vowel| vowel != Vowel::Sheva)
    }

    /// Whether these are the points of a `ו` that is a vowel: a holam or a
    /// dagesh and nothing else.
    fn of_vowel_vav(self) -> bool {
        match self.vowel() {
            Some(Vowel::Holam) => !self.has(Self::AFTER_VAV) && self.second().is_none(),
            None => self.dagesh(),
            Some(_) => false,
        }
    }
}

/// Latin letters that are known when the crate is compiled, packed into one
/// machine word ([`Word`]).
///
/// Holding eight bytes instead of a `&str` and a full [`Spelling`] shrinks
/// [`CONSONANTS`] sixfold (1 KB instead of 6 KB) and lets callers append a
/// spelling in one shift via [`Spelling::push_word`].
#[derive(Clone, Copy, Debug)]
struct Latin(Word);

impl Latin {
    /// Whether [`Self::of`] can hold `text`: ASCII and at most seven bytes.
    /// Every use of `of` checks this when the crate is compiled.
    const fn fits(text: &str) -> bool {
        Word::fits(text)
    }

    /// The letters `text`, which [`Self::fits`].
    const fn of(text: &'static str) -> Self {
        Self(Word::of(text))
    }

    /// The packed word of these letters.
    const fn word(self) -> Word {
        self.0
    }

    /// These letters as a finished [`Spelling`].
    const fn ready(self) -> Spelling {
        self.0.spelling()
    }
}

/// The letters of a text that is written in the code, made when the crate
/// is compiled.
macro_rules! latin {
    ($text:literal) => {
        &const {
            assert!(Latin::fits($text));
            Latin::of($text)
        }
    };
}

/// The rule that reads a letter. [`read`] takes one path for each.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    /// Not a letter that the module reads: a point, a sign, a character of
    /// another block.
    Unread,
    /// A consonant that no other letter changes. Without points it has one
    /// spelling, which [`unpointed`] gives.
    Consonant,
    /// `ג ז צ ץ`: such a consonant, which a geresh after it makes another
    /// sound.
    Geresh,
    /// `א`.
    Alef,
    /// `ע`.
    Ayin,
    /// `ה`.
    He,
    /// `ו`.
    Vav,
    /// `י`.
    Yod,
    /// `ב`, which is `b` or `v` by its place in the word.
    Bet,
    /// `כ` and `ך`, which are `k` or `kh` by their place in the word.
    Kaf,
    /// `פ`, which is `p` or `f` by its place in the word.
    Pe,
    /// The Yiddish double yod, `ײ`.
    DoubleYod,
}

impl Kind {
    /// The rule that reads `letter`.
    const fn of(letter: char) -> Self {
        match letter {
            'א' => Self::Alef,
            'ע' => Self::Ayin,
            'ה' => Self::He,
            'ו' => Self::Vav,
            'י' => Self::Yod,
            'ב' => Self::Bet,
            'כ' | 'ך' => Self::Kaf,
            'פ' => Self::Pe,
            'ג' | 'ז' | 'צ' | 'ץ' => Self::Geresh,
            DOUBLE_YOD => Self::DoubleYod,
            _ => match unpointed(letter) {
                Some(_) => Self::Consonant,
                None => Self::Unread,
            },
        }
    }
}

/// The spelling of a consonant in a text without points, where no other
/// letter changes it: `ש` without a dot is `sh`, and a last `ף` is `f`.
/// `None` for the letters that are spelled by their place in the word, and
/// for a character that is not a letter.
const fn unpointed(letter: char) -> Option<&'static str> {
    Some(match letter {
        'ג' => "g",
        'ד' => "d",
        'ז' => "z",
        'ח' => "h",
        'ט' | 'ת' => "t",
        'ל' => "l",
        'מ' | 'ם' => "m",
        'נ' | 'ן' => "n",
        'ס' => "s",
        'ף' => "f",
        'צ' | 'ץ' => "ts",
        'ק' => "k",
        'ר' => "r",
        'ש' => "sh",
        _ => return None,
    })
}

/// Whether `scalar` is a Hebrew letter, in any block. A word is a run of
/// these, and of points.
const fn is_letter(scalar: char) -> bool {
    matches!(
        scalar,
        'א'..='ת' | '\u{5ef}'..='\u{5f2}' | '\u{fb1d}' | '\u{fb1f}'..='\u{fb28}' | '\u{fb2a}'..='\u{fb4f}'
    )
}

/// What the rules ask about one character: whether it is a letter, which
/// rule reads it, and what it says as a point.
///
/// [`SIGNS`] holds one for every character of the Hebrew block, so that
/// each question is answered by one look into a table. The functions that
/// state the facts ([`is_letter`], [`Kind::of`], [`Points::of`]) run when
/// the crate is compiled, and only there.
#[derive(Clone, Copy, Debug)]
struct Sign {
    /// Whether the character is a Hebrew letter.
    letter: bool,
    /// The rule that reads it.
    kind: Kind,
    /// What it says as a point on a letter. Nothing, if it is not one.
    point: Points,
}

impl Sign {
    /// A character that the rules do not know: it ends a word.
    const OTHER: Self = Self {
        letter: false,
        kind: Kind::Unread,
        point: Points::NONE,
    };

    /// A Hebrew letter outside the Hebrew block.
    const LETTER_ELSEWHERE: Self = Self {
        letter: true,
        ..Self::OTHER
    };

    /// The sign of the character with the number `point`.
    const fn at(point: u32) -> Self {
        let Some(scalar) = char::from_u32(point) else {
            return Self::OTHER;
        };
        Self {
            letter: is_letter(scalar),
            kind: Kind::of(scalar),
            point: Points::of(scalar),
        }
    }
}

/// The spelling of the character with the number `point` in a text without
/// points, and nothing where [`unpointed`] gives none.
const fn consonant(point: u32) -> Latin {
    let Some(scalar) = char::from_u32(point) else {
        return Latin::of("");
    };
    match unpointed(scalar) {
        Some(latin) => Latin::of(latin),
        None => Latin::of(""),
    }
}

/// The first character of the part of Unicode that the tables cover:
/// U+0580 to U+05FF. The Hebrew block is U+0590 to U+05FF. The 16
/// characters before it are Armenian, and stand in the tables as
/// characters that the rules do not know, because that makes the place of
/// a character in the tables the low seven bits of its number.
const BLOCK: u32 = 0x580;

/// Writes a table with one entry for every character from [`BLOCK`] on, in
/// their order. `$entry` makes the entry of a character from its number.
///
/// The lints of the crate do not let code write to a place of an array by
/// its number, also not when the crate is compiled. So a table is written
/// as a list of its 128 entries, and this macro writes the list: 16 entries
/// for each of the 8 rows.
macro_rules! block {
    ($entry:path) => {
        block!($entry: 0x580 0x590 0x5a0 0x5b0 0x5c0 0x5d0 0x5e0 0x5f0)
    };
    ($entry:path: $($row:literal)*) => {
        [$(
            $entry($row), $entry($row + 1), $entry($row + 2), $entry($row + 3),
            $entry($row + 4), $entry($row + 5), $entry($row + 6), $entry($row + 7),
            $entry($row + 8), $entry($row + 9), $entry($row + 10), $entry($row + 11),
            $entry($row + 12), $entry($row + 13), $entry($row + 14), $entry($row + 15),
        )*]
    };
}

/// The sign of every character of the Hebrew block. An entry is four
/// bytes, so that the whole table is in the memory nearest to the processor
/// while a text is read.
static SIGNS: [Sign; 128] = block!(Sign::at);

/// The spelling of every consonant of the Hebrew block in a text without
/// points. It is apart from [`SIGNS`], because only a consonant that is
/// being read needs its spelling, and every letter beside it needs its
/// sign.
static CONSONANTS: [Latin; 128] = block!(consonant);

/// Every spelling of [`unpointed`] fits a [`Latin`]. A spelling that does
/// not stops the build here.
const _: () = {
    let mut point = BLOCK;
    while point < BLOCK + 128 {
        if let Some(scalar) = char::from_u32(point) {
            if let Some(latin) = unpointed(scalar) {
                assert!(Latin::fits(latin));
            }
        }
        point += 1;
    }
};

/// The place in the tables of the character that the two bytes `lead` and
/// `trail` encode.
///
/// UTF-8 writes every character of the tables in two bytes. The first is
/// 0xD6 or 0xD7 and holds the high bit of the character's place, and the
/// second holds the six low bits. Reading the place from the bytes saves
/// decoding the character and comparing it with the block.
#[inline(always)]
fn place(lead: u8, trail: u8) -> usize {
    usize::from(lead & 0x01).wrapping_shl(6) | usize::from(trail & 0x3f)
}

/// The character that the two bytes `lead` and `trail` encode, and what the
/// rules ask about it.
#[inline(always)]
fn in_block(lead: u8, trail: u8) -> Option<(char, &'static Sign)> {
    let place = place(lead, trail);
    Some((char::from_u32(BLOCK | place as u32)?, SIGNS.get(place)?))
}

/// What the rules ask about a character outside the Hebrew block.
fn elsewhere(scalar: char) -> &'static Sign {
    if is_letter(scalar) {
        &Sign::LETTER_ELSEWHERE
    } else {
        &Sign::OTHER
    }
}

/// The first character of `text`, what the rules ask about it, and the text
/// after it.
#[inline]
fn first(text: &str) -> Option<(char, &'static Sign, &str)> {
    if let [lead @ 0xd6..=0xd7, trail, ..] = *text.as_bytes() {
        let (scalar, sign) = in_block(lead, trail)?;
        return Some((scalar, sign, text.get(2..)?));
    }
    let mut scalars = text.chars();
    let scalar = scalars.next()?;
    Some((scalar, elsewhere(scalar), scalars.as_str()))
}

/// The last character of `text`, what the rules ask about it, and the text
/// before it.
#[inline]
fn last(text: &str) -> Option<(char, &'static Sign, &str)> {
    if let [.., lead @ 0xd6..=0xd7, trail] = *text.as_bytes() {
        let (scalar, sign) = in_block(lead, trail)?;
        return Some((scalar, sign, text.get(..text.len().checked_sub(2)?)?));
    }
    let mut scalars = text.chars();
    let scalar = scalars.next_back()?;
    Some((scalar, elsewhere(scalar), scalars.as_str()))
}

/// What the first character of `text` says, if it is a point or an accent,
/// and the text after it.
#[inline(always)]
fn point(text: &str) -> Option<(Points, &str)> {
    let [lead @ 0xd6..=0xd7, trail, ..] = *text.as_bytes() else {
        return None;
    };
    let (_, sign) = in_block(lead, trail)?;
    if sign.point == Points::NONE {
        return None;
    }
    Some((sign.point, text.get(2..)?))
}

/// Reads the points at the start of `text`, in any order. Returns them and
/// the text that follows.
///
/// Most Hebrew is written without points. That is seen here, and the loop
/// over the points is apart, so that the callers stay short.
#[inline(always)]
fn points(text: &str) -> (Points, &str) {
    if point(text).is_none() {
        return (Points::NONE, text);
    }
    more_points(text)
}

/// [`all_points`], as a function of its own for [`points`].
#[inline(never)]
fn more_points(text: &str) -> (Points, &str) {
    all_points(text)
}

/// [`points`] for text that starts with a point, and for any other.
#[inline(always)]
fn all_points(text: &str) -> (Points, &str) {
    let mut points = Points::NONE;
    let mut rest = text;
    for _ in 0..MARKS {
        let Some((point, after)) = point(rest) else {
            break;
        };
        points.add(point);
        rest = after;
    }
    (points, rest)
}

/// The answer of a rule: `spelling` for the letters up to `rest`.
#[inline(always)]
fn spelled((spelling, rest): (Spelling, &str)) -> Spelled<'_> {
    Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    }
}

/// A letter that stands before the one being read.
///
/// It is 16 bytes, and so is handed from function to function in the
/// registers of the processor. The input before the letter is not kept
/// here, only its length.
#[derive(Clone, Copy, Debug)]
struct Letter {
    letter: char,
    points: Points,
    /// How many bytes of the input stand before this letter.
    start: usize,
}

impl Letter {
    /// Whether the letter is the first of its word. `before` is the input
    /// before the letter that is read, which this letter is a part of.
    fn first(self, before: &str) -> bool {
        before.get(..self.start).and_then(previous).is_none()
    }

    /// Whether the letter is one of the one-letter words that Hebrew joins
    /// to the next word, with the vowel that doubles the letter after it:
    /// the article `הַ`, and `בַּ כַּ לַ מִ שֶׁ וַ`. `before` is as in
    /// [`Self::first`].
    fn joined(self, before: &str) -> bool {
        let fits = matches!(
            (self.letter, self.points.vowel()),
            ('ה' | 'ב' | 'כ' | 'ל' | 'ו', Some(Vowel::Patah))
                | ('מ', Some(Vowel::Hiriq))
                | ('ש', Some(Vowel::Segol))
        );
        fits && self.first(before)
    }

    /// Whether the letter is spelled `s`, `ts`, or `k`, with no vowel after
    /// it. An `h` straight after it would read as part of `sh` or `kh`.
    /// `before` is as in [`Self::first`].
    fn joins_h(self, before: &str) -> bool {
        let ends_so = match self.letter {
            'ס' | 'צ' | 'ץ' | 'ק' => true,
            'ש' => self.points.has(Points::SIN),
            'כ' | 'ך' => {
                self.points.dagesh() || (!self.points.has(Points::RAFE) && self.first(before))
            }
            _ => false,
        };
        ends_so && !self.points.full()
    }
}

/// The last letter of `before`, with its points. `None` at the start of a
/// word.
///
/// In a text without points the character before is a letter of the block,
/// or it is ASCII, such as a space. Both are seen here by the last bytes
/// alone. The look further back, over points, is apart.
#[inline(always)]
fn previous(before: &str) -> Option<Letter> {
    match *before.as_bytes() {
        [.., lead @ 0xd6..=0xd7, trail] => match in_block(lead, trail) {
            Some((letter, sign)) if sign.letter => Some(Letter {
                letter,
                points: Points::NONE,
                start: before.len().checked_sub(2)?,
            }),
            _ => previous_far(before),
        },
        [] => None,
        // An apostrophe may be a geresh, which does not end the word.
        [.., b'\''] => previous_far(before),
        [.., last] if last.is_ascii() => None,
        _ => previous_far(before),
    }
}

/// [`previous`] for a letter with points, and for any other. The points
/// are read from the last to the first, so of two vowels on the letter the
/// last one is its vowel here.
#[inline(never)]
fn previous_far(before: &str) -> Option<Letter> {
    let mut points = Points::NONE;
    let mut rest = before;
    // Whether an apostrophe stands between the letter and the one read.
    let mut apostrophe = false;
    for _ in 0..=MARKS {
        let (scalar, sign, earlier) = last(rest)?;
        rest = earlier;
        if sign.point != Points::NONE {
            points.add(sign.point);
            continue;
        }
        // A geresh belongs to the letter before it.
        if scalar == '\u{5f3}' {
            continue;
        }
        // So does an apostrophe that `read` takes for a geresh: one after
        // `ג ז צ ץ`. The same word then reads the same with either sign.
        // After any other letter an apostrophe ends the word.
        if !apostrophe && matches!(scalar, '\'' | '\u{2019}') {
            apostrophe = true;
            continue;
        }
        if apostrophe && !matches!(sign.kind, Kind::Geresh) {
            return None;
        }
        return sign.letter.then_some(Letter {
            letter: scalar,
            points,
            start: rest.len(),
        });
    }
    None
}

/// The letter at the start of `text`, its points, and the text after them.
/// `None` at the end of a word.
///
/// Most often the character is a letter of the block, or it comes before
/// the block in Unicode, as a space and all of ASCII do, and so is no
/// Hebrew letter. Both are seen here by the first bytes alone.
#[inline(always)]
fn next(text: &str) -> Option<(char, Points, &str)> {
    match *text.as_bytes() {
        [lead @ 0xd6..=0xd7, trail, ..] => {
            let (letter, sign) = in_block(lead, trail)?;
            if !sign.letter {
                return None;
            }
            let (points, rest) = points(text.get(2..)?);
            Some((letter, points, rest))
        }
        [] => None,
        [lead, ..] if lead < 0xd6 => None,
        _ => next_far(text),
    }
}

/// [`next`] for a Hebrew letter of another block, and for any other text.
#[inline(never)]
fn next_far(text: &str) -> Option<(char, Points, &str)> {
    let (letter, sign, rest) = first(text)?;
    if !sign.letter {
        return None;
    }
    let (points, rest) = points(rest);
    Some((letter, points, rest))
}

/// The letter that `letter` is inside a word: a last `ך` is a `כ`.
fn medial(letter: char) -> char {
    match letter {
        'ך' => 'כ',
        'ם' => 'מ',
        'ן' => 'נ',
        'ף' => 'פ',
        'ץ' => 'צ',
        other => other,
    }
}

/// A letter with its points, and what stands around it.
#[derive(Clone, Copy, Debug)]
struct Place<'before, 'text> {
    letter: char,
    points: Points,
    /// The input before the letter.
    before: &'before str,
    /// The letter before.
    previous: Option<Letter>,
    /// The text after the letter and its points.
    rest: &'text str,
}

impl<'before, 'text> Place<'before, 'text> {
    /// The letter at the start of `text`, which is a character of the
    /// Hebrew block, after `before`.
    #[inline(always)]
    fn at(before: &'before str, text: &'text str) -> Option<Self> {
        let [lead @ 0xd6..=0xd7, trail, ..] = *text.as_bytes() else {
            return None;
        };
        let (letter, _) = in_block(lead, trail)?;
        let (points, rest) = points(text.get(2..)?);
        Some(Self {
            letter,
            points,
            before,
            previous: previous(before),
            rest,
        })
    }

    /// Whether the letter is the first of its word.
    #[inline(always)]
    fn first(self) -> bool {
        self.previous.is_none()
    }

    /// Whether the letter is the last of its word.
    #[inline(always)]
    fn last(self) -> bool {
        next(self.rest).is_none()
    }

    /// Whether the letter before has a vowel, so that the word is written
    /// with its points.
    #[inline(always)]
    fn after_vowel(self) -> bool {
        self.previous
            .is_some_and(|previous| previous.points.full() || previous.points.of_vowel_vav())
    }

    /// Whether the next letter is a `ו` that writes `o` or `u`. The vowel
    /// then belongs to this letter.
    fn before_vowel_vav(self) -> bool {
        next(self.rest).is_some_and(|(letter, points, _)| letter == 'ו' && points.of_vowel_vav())
    }

    /// Whether a sheva under this letter is sounded. See the module
    /// comment.
    fn sheva_sounds(self) -> bool {
        let Some((after, ..)) = next(self.rest) else {
            return false;
        };
        if medial(after) == self.letter {
            return true;
        }
        match self.previous {
            None => {
                matches!(self.letter, 'י' | 'ל' | 'מ' | 'נ' | 'ר')
                    || matches!(after, 'א' | 'ה' | 'ע')
            }
            Some(previous) => previous.points.vowel() == Some(Vowel::Sheva),
        }
    }

    /// Whether a qamats under this letter is the short one, `o`: before a
    /// hataf qamats, and before a sheva that is not on the last letter.
    fn qamats_is_short(self) -> bool {
        if self.points.has(Points::METEG) {
            return false;
        }
        next(self.rest).is_some_and(|(_, points, rest)| match points.vowel() {
            Some(Vowel::HatafQamats) => true,
            Some(Vowel::Sheva) => next(rest).is_some(),
            _ => false,
        })
    }

    /// The letters for one vowel point.
    fn sound(self, vowel: Vowel) -> &'static str {
        match vowel {
            Vowel::Sheva if self.sheva_sounds() => "e",
            Vowel::Sheva => "",
            Vowel::HatafSegol | Vowel::Tsere | Vowel::Segol => "e",
            Vowel::HatafPatah | Vowel::Patah => "a",
            Vowel::Qamats if self.qamats_is_short() => "o",
            Vowel::Qamats => "a",
            Vowel::HatafQamats | Vowel::Holam | Vowel::QamatsQatan => "o",
            Vowel::Hiriq => "i",
            Vowel::Qubuts => "u",
        }
    }

    /// What the points write after the letter.
    fn vowel(self) -> &'static str {
        match (self.points.vowel(), self.points.second()) {
            // `יְרוּשָׁלִַם`: the two points stand for `ayi`.
            (Some(Vowel::Hiriq), Some(Vowel::Patah)) | (Some(Vowel::Patah), Some(Vowel::Hiriq)) => {
                "ayi"
            }
            (Some(vowel), _) => self.sound(vowel),
            (None, _) => "",
        }
    }

    /// Whether the dagesh in this letter doubles it: after a vowel, but not
    /// after a joined one-letter word.
    fn doubled(self) -> bool {
        self.points.dagesh()
            // The letters of the throat, and `ר`, are never double. A dot
            // in a last `ה` only says that it is sounded.
            && !matches!(self.letter, 'א' | 'ה' | 'ח' | 'ע' | 'ר')
            && self.after_vowel()
            && !self
                .previous
                .is_some_and(|previous| previous.joined(self.before))
    }

    /// Whether the letter is `b` or `k` and not `v` or `kh`: with a
    /// dagesh, and at the start of a word.
    #[inline(always)]
    fn hard(self) -> bool {
        self.points.dagesh() || (!self.points.has(Points::RAFE) && self.first() && !self.last())
    }

    /// Whether a patah under this letter is read before it: under a last
    /// `ח` or `הּ`.
    fn furtive(self) -> bool {
        let patah = self.points.vowel() == Some(Vowel::Patah) && self.points.second().is_none();
        let takes = self.letter == 'ח' || (self.letter == 'ה' && self.points.dagesh());
        patah && takes && self.last() && !self.first()
    }

    /// A consonant spelled `latin`, with its vowel. One letter is written
    /// twice where the dagesh doubles it. `sh` and `ts` never are.
    #[inline(always)]
    fn consonant(self, latin: &Latin) -> Spelling {
        if self.points == Points::NONE {
            // Without points, the spelling is ready.
            return latin.ready();
        }
        self.pointed(latin.word())
    }

    /// [`Self::consonant`] for a letter with points.
    #[inline]
    fn pointed(self, word: Word) -> Spelling {
        let mut spelling = Spelling::new();
        if self.furtive() {
            spelling.push_byte(b'a');
            spelling.push_word(word);
            return spelling;
        }
        spelling.push_word(word);
        if word.len() == 1 && self.doubled() {
            spelling.push_word(word);
        }
        spelling.push(self.vowel());
        spelling
    }

    /// `א`.
    #[inline(always)]
    fn alef(self) -> Spelling {
        let marked = self.points.vowel().is_some();
        let silent = match (self.first(), self.last()) {
            // On its own, as in the tables.
            (true, true) => marked,
            // Not written at the start of a word and at the end.
            (true, false) | (false, true) => true,
            // Inside a word it is silent where it has no vowel, as in
            // `רִאשׁוֹן`. Without points nothing tells.
            (false, false) => !marked && self.after_vowel() && !self.before_vowel_vav(),
        };
        self.stop(!silent)
    }

    /// The `'` that `א` and `ע` write where `written` says so, and the
    /// vowel of the letter.
    #[inline(always)]
    fn stop(self, written: bool) -> Spelling {
        let mut spelling = if written {
            latin!("'").ready()
        } else {
            Spelling::new()
        };
        if self.points != Points::NONE {
            spelling.push(self.vowel());
        }
        spelling
    }

    /// `ע`.
    #[inline(always)]
    fn ayin(self) -> Spelling {
        let written = match (self.first(), self.last()) {
            (true, true) => self.points.vowel().is_none(),
            (false, false) => true,
            _ => false,
        };
        self.stop(written)
    }

    /// `ה`.
    #[inline(always)]
    fn he(self) -> Spelling {
        let bare = self.points.vowel().is_none() && !self.points.dagesh();
        if bare && self.after_vowel() && !self.before_vowel_vav() {
            // `שִׁירָה`, `עֲשָׂהאֵל`: a letter of spelling, not of sound.
            return Spelling::new();
        }
        let joins = self
            .previous
            .is_some_and(|previous| previous.joins_h(self.before));
        if joins && (!bare || !self.last()) {
            let mut spelling = latin!("'h").ready();
            if self.points != Points::NONE {
                spelling.push(self.vowel());
            }
            return spelling;
        }
        self.consonant(latin!("h"))
    }

    /// `ו`.
    #[inline(always)]
    fn vav(self) -> Spelling {
        let points = self.points;
        let previous = self.previous.map(|previous| previous.points);
        let follows_vowel = previous.is_some_and(|previous| previous.vowel().is_some());
        match points.vowel() {
            Some(Vowel::Holam) if points.second().is_none() => {
                // `מִצְוֹת`: the letter before has its own point, so this
                // one is a consonant with a vowel.
                if points.has(Points::AFTER_VAV) || follows_vowel {
                    latin!("vo").ready()
                } else {
                    latin!("o").ready()
                }
            }
            // `צִוָּה` has a vowel of its own. `צִוּוּי` has two of these, the
            // first a double consonant.
            None if points.dagesh() => {
                if previous.is_some_and(Points::full) {
                    latin!("vv").ready()
                } else {
                    latin!("u").ready()
                }
            }
            // `שָׁלֹום`, with the holam on the letter before.
            None if previous.is_some_and(|previous| previous.vowel() == Some(Vowel::Holam)) => {
                Spelling::new()
            }
            _ => self.consonant(latin!("v")),
        }
    }

    /// `י`.
    #[inline(always)]
    fn yod(self) -> Spelling {
        let bare = self.points.vowel().is_none() && !self.points.dagesh();
        let before = self.previous.and_then(|previous| previous.points.vowel());
        if bare {
            let silent = match before {
                Some(Vowel::Hiriq | Vowel::Tsere | Vowel::Segol) => true,
                // `עָלָיו` is `alav`.
                Some(Vowel::Qamats) => matches!(
                    next(self.rest),
                    Some(('ו', points, rest)) if points.vowel().is_none()
                        && !points.dagesh()
                        && next(rest).is_none()
                ),
                _ => false,
            };
            if silent && !self.before_vowel_vav() {
                return Spelling::new();
            }
        }
        if before == Some(Vowel::Hiriq) {
            // `נַהֲרִיָּה`: `y` is not doubled after `i`.
            let mut spelling = latin!("y").ready();
            spelling.push(self.vowel());
            return spelling;
        }
        self.consonant(latin!("y"))
    }

    /// `ב`.
    #[inline(always)]
    fn bet(self) -> Spelling {
        self.consonant(if self.hard() {
            latin!("b")
        } else {
            latin!("v")
        })
    }

    /// `כ` and `ך`.
    #[inline(always)]
    fn kaf(self) -> Spelling {
        self.consonant(if self.hard() {
            latin!("k")
        } else {
            latin!("kh")
        })
    }

    /// `פ`: `p` with a dagesh, and at the start of a word that is written
    /// without points. Under a `פ` with a vowel point and no dagesh, the
    /// writer has left the dot out on purpose, and the letter is `f`.
    #[inline(always)]
    fn pe(self) -> Spelling {
        let starts = self.points == Points::NONE && self.first() && !self.last();
        self.consonant(if self.points.dagesh() || starts {
            latin!("p")
        } else {
            latin!("f")
        })
    }

    /// The letter as the sound that a geresh after it makes of it.
    fn with_geresh(self) -> Option<&'static str> {
        match self.letter {
            'ג' => Some("j"),
            'ז' => Some("zh"),
            'צ' | 'ץ' => Some("ch"),
            _ => None,
        }
    }

    /// A consonant that no other letter changes, with its points.
    #[inline(always)]
    fn read(self) -> Option<Spelling> {
        Some(match self.letter {
            'ף' if self.points.dagesh() => self.consonant(latin!("p")),
            'ף' => self.consonant(latin!("f")),
            'ש' if self.points.has(Points::SIN) => self.consonant(latin!("s")),
            'ש' => self.consonant(latin!("sh")),
            'ג' => self.consonant(latin!("g")),
            'ד' => self.consonant(latin!("d")),
            'ז' => self.consonant(latin!("z")),
            'ח' => self.consonant(latin!("h")),
            'ט' | 'ת' => self.consonant(latin!("t")),
            'ל' => self.consonant(latin!("l")),
            'מ' | 'ם' => self.consonant(latin!("m")),
            'נ' | 'ן' => self.consonant(latin!("n")),
            'ס' => self.consonant(latin!("s")),
            'צ' | 'ץ' => self.consonant(latin!("ts")),
            'ק' => self.consonant(latin!("k")),
            'ר' => self.consonant(latin!("r")),
            _ => return None,
        })
    }
}

// The rules. Each of the functions below reads the letter at the start of
// `text` by one rule, and has the arguments of `read`. They are apart, and
// not parts of one large function, so that a letter pays only for the rule
// that reads it: `read` looks the rule up and goes there.

/// Makes the function that reads a letter by a rule of [`Place`]: the
/// function has the name of the rule.
macro_rules! placed {
    ($(#[$doc:meta])* $rule:ident) => {
        $(#[$doc])*
        #[inline(never)]
        fn $rule<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
            let place = Place::at(before, text)?;
            Some(spelled((place.$rule(), place.rest)))
        }
    };
}

placed! {
    /// `א`. See [`Place::alef`].
    alef
}
placed! {
    /// `ע`. See [`Place::ayin`].
    ayin
}
placed! {
    /// `ה`. See [`Place::he`].
    he
}
placed! {
    /// `ו`. See [`Place::vav`].
    vav
}
placed! {
    /// `י`. See [`Place::yod`].
    yod
}
placed! {
    /// `ב`. See [`Place::bet`].
    bet
}
placed! {
    /// `כ` and `ך`. See [`Place::kaf`].
    kaf
}
placed! {
    /// `פ`. See [`Place::pe`].
    pe
}

/// A consonant that no other letter changes, which `latin` spells in a text
/// without points.
#[inline(always)]
fn plain<'text>(latin: &Latin, before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let after = text.get(2..)?;
    if point(after).is_none() {
        // Most letters of a text are consonants without points. Their
        // spelling is ready, and nothing around them is looked at.
        return Some(spelled((latin.ready(), after)));
    }
    pointed(before, text)
}

/// A consonant that no other letter changes, with its points.
#[inline(never)]
fn pointed<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let place = Place::at(before, text)?;
    Some(spelled((place.read()?, place.rest)))
}

/// `ג ז צ ץ`: a consonant that no other letter changes, and a geresh after
/// it makes another sound of it.
#[inline(never)]
fn geresh<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let place = Place::at(before, text)?;
    if let (Some(sound), Some(after)) = (place.with_geresh(), place.rest.strip_prefix(GERESH)) {
        // A single letter with a geresh is a number or a short form, such
        // as `ג׳` for "third", and is left to the tables.
        if !place.first() || next(after).is_some() {
            let mut spelling = Spelling::of(sound);
            spelling.push(place.vowel());
            return Some(spelled((spelling, after)));
        }
    }
    Some(spelled((place.read()?, place.rest)))
}

/// The Yiddish `ײ`: `ay` with a patah, and `ey` without.
#[inline(never)]
fn double_yod<'text>(_: &str, text: &'text str) -> Option<Spelled<'text>> {
    let after = text.get(2..)?;
    Some(spelled(match after.strip_prefix('\u{5b7}') {
        Some(rest) => (latin!("ay").ready(), rest),
        None => (latin!("ey").ready(), after),
    }))
}

/// Reads the letter at the start of `text` with the points on it, and a
/// geresh that changes its sound. `before` is the input up to `text`.
///
/// Returns `None` for a character that is not a Hebrew letter: a point with
/// no letter before it, a maqaf, a sign.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let [lead @ 0xd6..=0xd7, trail, ..] = *text.as_bytes() else {
        return None;
    };
    let place = place(lead, trail);
    match SIGNS.get(place)?.kind {
        Kind::Unread => None,
        Kind::Consonant => plain(CONSONANTS.get(place)?, before, text),
        Kind::Geresh => geresh(before, text),
        Kind::Alef => alef(before, text),
        Kind::Ayin => ayin(before, text),
        Kind::He => he(before, text),
        Kind::Vav => vav(before, text),
        Kind::Yod => yod(before, text),
        Kind::Bet => bet(before, text),
        Kind::Kaf => kaf(before, text),
        Kind::Pe => pe(before, text),
        Kind::DoubleYod => double_yod(before, text),
    }
}
