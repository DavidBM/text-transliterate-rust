//! Arabic script: Arabic by the United Nations system, and Persian.
//!
//! The tables spell each letter as the romanization that the Arabic-speaking
//! countries agreed on spells it, without the dots and lines under the
//! letters: `ش` is `sh`, `ح` is `h`, `ع` is `` ` `` and the hamza is `'`.
//! That system is the one of the United Nations: *Romanization system from
//! Arabic letters to Latinized letters 2007*, resolution XI/3 of 2017, which
//! replaced the Beirut system of 1972 (UNGEGN Working Group on Romanization
//! Systems, *Report on the current status of United Nations romanization
//! systems for geographical names: Arabic*, version 5.0, 2018,
//! <https://www.eki.ee/wgrs/rom1_ar.pdf>).
//!
//! This module adds what that system says about letters that are read
//! together, and what the spelling of a word tells about its vowels:
//!
//! | Arabic | Latin | Rule |
//! | --- | --- | --- |
//! | `فاطمة` `رضا` | `fatmah` `rda` | alif is the long `a`. At the start of a word it carries a short vowel that is not written, and is `a` too |
//! | `مَا` `مُو` `مِي` | `ma` `mu` `mi` | a long vowel is written once: alif after fatha, `و` after damma, `ي` after kasra |
//! | `مُحَمَّد` | `muhammad` | shadda doubles its consonant, whether it stands before or after the vowel mark |
//! | `يوسف` `سعيد` `علي` `أبو` | `yusf` `` s`id `` `` `li `` `abu` | without vowel marks, `و` and `ي` between two consonants, or last after a consonant, are the long vowels `u` and `i` |
//! | `وليد` `جواد` `نايف` `الوليد` `عيون` | `wlid` `jwad` `nayf` `alwlid` `` `yun `` | they are the consonants `w` and `y` at the start of a word, also after the article, before or after an alif, and before another `و` or `ي` |
//! | `يَوْم` `حُسَيْن` | `yawm` `husayn` | after fatha they are `w` and `y` |
//! | `أحمد` `إبراهيم` `الأمين` | `ahmd` `ibrahim` `alamin` | a hamza at the start of a word is not written. Its seat tells the vowel: `أ` is `a` and `إ` is `i` |
//! | `سأل` `فؤاد` `بئر` `علاء` | `s'l` `fu'ad` `bi'r` `` `la' `` | a hamza inside or at the end of a word is `'` |
//! | `فائز` `تفاؤل` | `fa'iz` `tfa'ul` | after an alif the seat of the hamza tells the vowel that follows it |
//! | `مُؤْمِن` `سُئِلَ` | `mu'min` `su'ila` | where the vowels are written, the seat of a hamza is not spelled |
//! | `فاطمة` `مَكَّة` `حياة` | `fatmah` `makkah` `hyah` | ta marbuta is `ah`: it always follows an `a`. It is `h` where that `a` is already written |
//! | `مَدِينَةُ` | `madinatu` | ta marbuta with a vowel of its own is `t` |
//! | `مصطفى` `مُوسَى` | `mstfa` `musa` | alif maqsura is `a`, once |
//! | `رَحْمٰن` | `rahman` | the dagger alif is `a`, once |
//! | `شُكْرًا` `جَبَلٌ` | `shukran` `jabal` | fathatan is `an`, and the alif that seats it is silent. The other two tanwin are not written |
//! | `الله` `عبدالله` | `allah` `` `bdallah `` | the long `a` of the word *Allah* is never written in Arabic, and is added |
//! | `الشَّمْس` | `ashshams` | where a shadda shows that the `l` of the article is assimilated, it is not written |
//!
//! # What was decided, and why
//!
//! - **`و` and `ي` without vowel marks.** ICAO Doc 9303 (part 3, eighth
//!   edition, 2021, section 6 table C and appendix B) writes them `W` and `Y`
//!   in every place, because it must be reversible: `ABW BKR`. The United
//!   Nations system writes them `ū` and `ī` where they are long vowels. A
//!   word of Arabic cannot start with a long vowel, and a long vowel cannot
//!   stand beside an alif, so in those places the letter is a consonant.
//!   Elsewhere it is a long vowel far more often than not.
//!   `tests/data/measured-arabic.tsv` gives the count.
//! - **Ayn and hamza** stay `` ` `` and `'`, the ASCII forms of the `‘` and
//!   `’` of the United Nations system. A passport leaves both out
//!   (`Abdullah`, `Aisha`, `Ismail`): ICAO says its own examples of the
//!   visual zone are "commonly a phonetic equivalent", and its machine
//!   readable zone uses the codes `E` and `XE`. Nothing but the two marks
//!   tells `سعيد` from `سيد`, so they are kept, and a caller that wants
//!   letters only can drop them.
//! - **The hamza at the start of a word** is not written, as note A of the
//!   United Nations table says. ICAO writes `إ` as `I` for the same reason:
//!   "alef with hamza below often commences names such as Ibrahim".
//! - **Ta marbuta** is `h` in the United Nations system and `AH` at the end
//!   of a name in ICAO Doc 9303, as in `Fatimah`.
//!
//! # Persian
//!
//! With `persian`, the module reads the letters as Persian does. It follows
//! the system that Iran adopted in 2003 and the United Nations approved in
//! 2012, resolution X/8 (*Report on the current status of United Nations
//! romanization systems for geographical names: Persian*, version 4.0, 2013,
//! <https://www.eki.ee/wgrs/rom1_fa.pdf>), with the digraphs of the earlier
//! national system of 1966 in place of its letters with a háček (`sh`, `ch`,
//! `zh`, `kh`, `gh`), as BGN/PCGN 1958 writes them (*Romanization of Persian*,
//! 2019,
//! <https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/320272/Persian_Romanisation.pdf>).
//!
//! | Persian | Latin | Rule |
//! | --- | --- | --- |
//! | `رضا` `ذبیح` `ظریف` | `rza` `zbih` `zrif` | `ض ذ ظ` are `z` |
//! | `ثریا` | `srya` | `ث` is `s` |
//! | `وحید` `پروین` | `vhid` `prvin` | `و` as a consonant is `v` |
//! | `فاطمه` `کاوه` | `fatmeh` `kaveh` | a last `ه` after a consonant is the vowel `eh` |
//! | `شاه` `کوه` | `shah` `kuh` | after a long vowel it is `h` |
//! | `مرضیه` | `mrziyeh` | the ending `یه` is `iyeh` |
//! | `سعید` `علی` | `s'id` `li` | `ع` is `'`, as a hamza is, and is not written at the start of a word |
//! | `ایران` `او` | `iran` `u` | an alif at the start of a word, before `ی` or `و`, only seats the long vowel |
//! | `روح‌الله` `عبدالله` | `ruhollah` `bdollah` | *Allah* at the end of a longer name is `ollah` |
//! | `مُحَمَّد` `حُسَین` `فِردُوس` | `mohammad` `hoseyn` `ferdows` | the short vowels are `a e o`, and `ey` and `ow` before `ی` and `و` |
//!
//! The zero-width non-joiner is not written, and it ends a word for the rules
//! above, as in `خانه‌ها`, `khanehha`.
//!
//! No published rule for the names in Iranian passports was found. The
//! applicant's own spelling is common there, with `gh` for `ق` and `ou` or
//! `oo` for the long `u`, and no rule gives those.
//!
//! # What the module does not do
//!
//! - It does not guess a short vowel that is not written: `محمد` is `mhmd`.
//!   Only a list of names could give `Muhammad`. The same holds for the
//!   vowel of a bare alif at the start of a word, which is `a` here:
//!   `اسامة` is `asamah`, not `Usamah`.
//! - Without vowel marks it cannot tell the diphthongs `aw` and `ay` from
//!   the long vowels: `حسين` is `hsin`, and `فوزي` is `fuzi`.
//! - It does not assimilate the article where no shadda shows it:
//!   `الشمس` is `alshms`.
//! - The article inside a name that is written as one word is not seen:
//!   `عبدالوهاب` is `` `bdaluhab ``.
//! - A silent `و`, as in `عمرو`, is read as a vowel.
//! - It does not mark the place where two letters read like one of the
//!   pairs `sh`, `th`, `dh`, `kh`, `gh`: `سهيل` is `shil`. The United Nations
//!   system allows a middle dot there, `S·hayl`, which is not ASCII.
//! - It does not read the presentation forms, U+FB50 to U+FEFC. The tables
//!   spell those one by one, the ligature of lam and alif as `la`.
//! - The letters of Urdu, Pashto, Kurdish, Sindhi, and Uyghur are spelled as
//!   the tables spell them. They take part in the rules for marks only.
//! - Digits and punctuation are left to the tables.
//!
//! # Speed
//!
//! Every letter of a text comes through [`read`], so the code is laid out
//! for the letter that is met most often: one without marks, between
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

/// The stroke that stretches a word, as in `مـحـمـد`. It is not a letter, and
/// the letters on its two sides are neighbours.
const TATWEEL: char = '\u{640}';

/// The zero-width non-joiner, which Persian writes between the parts of a
/// word.
const NON_JOINER: char = '\u{200c}';

/// How many marks are read with one letter. No word of Arabic puts more than
/// four on a letter. Marks beyond these are left to the tables.
const MARKS: usize = 8;

/// How many characters back a rule looks for the letters before a letter.
const LOOK: usize = 16;

/// A short vowel, by the mark that writes it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Vowel {
    /// Fatha, `a`.
    A,
    /// Damma, `u`.
    U,
    /// Kasra, `i`.
    I,
}

/// What the marks on one letter say.
///
/// It is a set, with one bit for each thing that a mark can say. Reading a
/// mark, and asking for any of several at once, is then one step, and a
/// letter without marks is the number zero.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Marks(u16);

impl Marks {
    /// No mark.
    const NONE: Self = Self(0);
    /// Fatha: the short vowel `a` follows the letter.
    const FATHA: Self = Self(0x001);
    /// Damma: the short vowel `u` follows the letter.
    const DAMMA: Self = Self(0x002);
    /// Kasra: the short vowel `i` follows the letter.
    const KASRA: Self = Self(0x004);
    /// Fathatan: the ending `an`.
    const NUNATION: Self = Self(0x008);
    /// Dammatan or kasratan: a case ending, which is not read out.
    const CASE: Self = Self(0x010);
    /// Shadda: the consonant is double.
    const SHADDA: Self = Self(0x020);
    /// Sukun: no vowel follows.
    const SUKUN: Self = Self(0x040);
    /// The dagger alif: a long `a` follows.
    const DAGGER: Self = Self(0x080);
    /// The combining hamza above, U+0654.
    const HAMZA_ABOVE: Self = Self(0x100);
    /// The combining hamza below, U+0655.
    const HAMZA_BELOW: Self = Self(0x200);
    /// The combining madda, U+0653.
    const MADDA: Self = Self(0x400);

    /// A short vowel, whichever it is. A letter has one at most: the mark
    /// that is read last counts.
    const VOWEL: Self = Self::FATHA.with(Self::DAMMA).with(Self::KASRA);
    /// A mark that writes a sound after the letter: a short vowel, the
    /// ending `an`, or the long `a` of the dagger alif.
    const SOUND: Self = Self::VOWEL.with(Self::NUNATION).with(Self::DAGGER);
    /// A mark that says how the letter is followed: by a vowel, or by
    /// none. A letter with such a mark stands in text with its vowels
    /// written.
    const VOICED: Self = Self::SOUND.with(Self::CASE).with(Self::SUKUN);
    /// A mark for which an `a` is written, so that an alif after it only
    /// makes that `a` long.
    const OPEN: Self = Self::FATHA.with(Self::NUNATION).with(Self::DAGGER);
    /// A mark that makes another letter of the one it stands on. See
    /// [`composed`].
    const COMPOSING: Self = Self::MADDA.with(Self::HAMZA_ABOVE).with(Self::HAMZA_BELOW);

    /// The marks of `self` and of `other`.
    const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// What `scalar` says if it is a mark, and nothing if it is not one.
    /// The marks are U+064B to U+0655, and U+0670.
    const fn of(scalar: char) -> Self {
        match scalar {
            '\u{64b}' => Self::NUNATION,
            '\u{64c}' | '\u{64d}' => Self::CASE,
            '\u{64e}' => Self::FATHA,
            '\u{64f}' => Self::DAMMA,
            '\u{650}' => Self::KASRA,
            '\u{651}' => Self::SHADDA,
            '\u{652}' => Self::SUKUN,
            '\u{653}' => Self::MADDA,
            '\u{654}' => Self::HAMZA_ABOVE,
            '\u{655}' => Self::HAMZA_BELOW,
            '\u{670}' => Self::DAGGER,
            _ => Self::NONE,
        }
    }

    /// Whether any of `marks` is among these.
    fn has(self, marks: Self) -> bool {
        self.0 & marks.0 != 0
    }

    /// Takes note of one more mark on the letter.
    fn add(&mut self, mark: Self) {
        if mark.has(Self::VOWEL) {
            self.0 &= !Self::VOWEL.0;
        }
        self.0 |= mark.0;
    }

    /// The short vowel after the letter.
    fn vowel(self) -> Option<Vowel> {
        if self.has(Self::FATHA) {
            Some(Vowel::A)
        } else if self.has(Self::DAMMA) {
            Some(Vowel::U)
        } else if self.has(Self::KASRA) {
            Some(Vowel::I)
        } else {
            None
        }
    }

    /// Whether the marks say how the letter is followed. See
    /// [`Self::VOICED`].
    fn voiced(self) -> bool {
        self.has(Self::VOICED)
    }

    /// Whether an `a` was written for the marks. See [`Self::OPEN`].
    fn open(self) -> bool {
        self.has(Self::OPEN)
    }
}

/// `و` and `ي`, the two letters that are a consonant in one place and a long
/// vowel in another.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Weak {
    /// `و`: `w`, or a long `u`.
    Waw,
    /// `ي`, and the Persian `ی`: `y`, or a long `i`.
    Yeh,
}

/// The rule that reads a letter. [`read`] takes one path for each.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    /// Not a letter that the module reads: a mark, a digit, a sign, a
    /// character of another block.
    Unread,
    /// A consonant that has one spelling in every place. No other letter
    /// changes it.
    Consonant,
    /// `ا` and `ٱ`: an alif with nothing on it.
    Alif,
    /// `آ`: an alif with a madda, the long `a`.
    AlifWithMadda,
    /// `أ`: a hamza seated on an alif.
    HamzaOnAlif,
    /// `إ`: a hamza under an alif.
    HamzaUnderAlif,
    /// `ؤ`: a hamza seated on a waw.
    HamzaOnWaw,
    /// `ئ`: a hamza seated on a yeh.
    HamzaOnYeh,
    /// `ء`: a hamza with no seat.
    Hamza,
    /// `ة`, the ta marbuta.
    TehMarbuta,
    /// `ى`, the alif maqsura.
    AlifMaqsura,
    /// `ه`, which Persian reads as a vowel at the end of a word.
    Heh,
    /// `ع`, which Persian reads as a hamza.
    Ain,
    /// `و`.
    Waw,
    /// `ي`, and the Persian `ی`.
    Yeh,
    /// `ل`, which the word *Allah* and the article read with the letters
    /// after it.
    Lam,
}

impl Kind {
    /// The rule that reads `letter`.
    const fn of(letter: char) -> Self {
        if !reads(letter) {
            return Self::Unread;
        }
        match letter {
            'ا' | 'ٱ' => Self::Alif,
            'آ' => Self::AlifWithMadda,
            'أ' => Self::HamzaOnAlif,
            'إ' => Self::HamzaUnderAlif,
            'ؤ' => Self::HamzaOnWaw,
            'ئ' => Self::HamzaOnYeh,
            'ء' => Self::Hamza,
            'ة' => Self::TehMarbuta,
            'ى' => Self::AlifMaqsura,
            'ه' => Self::Heh,
            'ع' => Self::Ain,
            'و' => Self::Waw,
            'ي' | 'ی' => Self::Yeh,
            'ل' => Self::Lam,
            _ => match consonant(letter, false) {
                Some(_) => Self::Consonant,
                None => Self::Unread,
            },
        }
    }
}

/// Whether this module reads `scalar`: the letters of the Arabic block.
const fn reads(scalar: char) -> bool {
    matches!(
        scalar,
        '\u{620}'..='\u{63f}'
            | '\u{641}'..='\u{64a}'
            | '\u{66e}'..='\u{66f}'
            | '\u{671}'..='\u{6d3}'
            | '\u{6d5}'
            | '\u{6ee}'..='\u{6ef}'
            | '\u{6fa}'..='\u{6fc}'
            | '\u{6ff}'
    )
}

/// Whether `scalar` is a letter of the Arabic script outside the Arabic
/// block. Such a letter is part of a word, and the tables spell it.
const fn is_letter_elsewhere(scalar: char) -> bool {
    matches!(
        scalar,
        '\u{750}'..='\u{77f}'
            | '\u{8a0}'..='\u{8c9}'
            | '\u{fb50}'..='\u{fbb1}'
            | '\u{fbd3}'..='\u{fd3d}'
            | '\u{fd50}'..='\u{fdfb}'
            | '\u{fe80}'..='\u{fefc}'
    )
}

/// The spelling of a consonant that has one spelling in every place. These
/// are the spellings of the tables.
///
/// With `persian`, the four letters that Persian reads as `s` and `z` are
/// spelled so.
const fn consonant(letter: char, persian: bool) -> Option<&'static str> {
    Some(match letter {
        'ث' if persian => "s",
        'ذ' | 'ض' | 'ظ' if persian => "z",
        'ب' | '\u{66e}' | '\u{67b}' => "b",
        'ت' | 'ط' | '\u{679}' | '\u{67c}'..='\u{67d}' => "t",
        'ث' | '\u{67a}' | '\u{67f}' | '\u{69f}' => "th",
        'ج' | '\u{684}' => "j",
        'ح' | 'ه' | '\u{6be}' | '\u{6c1}'..='\u{6c3}' | '\u{6ff}' => "h",
        'خ' => "kh",
        'د' | 'ض' | '\u{688}'..='\u{68a}' | '\u{68f}'..='\u{690}' | '\u{697}' | '\u{6ee}' => "d",
        // `ظ` is `dh` in the tables, as in `Abu Dhabi`.
        'ذ' | 'ظ' | '\u{68c}'..='\u{68e}' => "dh",
        'ر' | '\u{691}'..='\u{695}' | '\u{699}' | '\u{6ef}' => "r",
        'ز' => "z",
        'س' | 'ص' | '\u{69b}' | '\u{6fa}' => "s",
        'ش' | '\u{69a}' => "sh",
        'ع' => "`",
        'غ' => "gh",
        'ف' | '\u{6a1}'..='\u{6a2}' => "f",
        'ق' | '\u{66f}' | '\u{6a7}' => "q",
        // The Arabic and the Persian kaf.
        'ك' | 'ک' | '\u{6aa}' => "k",
        'ل' | '\u{6b5}'..='\u{6b8}' | '\u{6fb}' => "l",
        'م' => "m",
        'ن' | '\u{683}' | '\u{6b1}' | '\u{6b9}'..='\u{6bc}' | '\u{6bf}' | '\u{6fc}' => "n",
        'پ' | '\u{6a3}' => "p",
        'چ' | '\u{687}' | '\u{69c}' | '\u{69e}' => "ch",
        'ژ' | '\u{696}' => "zh",
        'گ' | '\u{63b}'..='\u{63c}' | '\u{6a8}' | '\u{6ab}'..='\u{6ac}' | '\u{6b2}'..='\u{6b4}' => {
            "g"
        }
        // The letters below are those of other languages, as the tables
        // spell them.
        '\u{620}' | '\u{63d}' => "y",
        '\u{63e}'..='\u{63f}' | '\u{678}' => "i",
        '\u{672}' | '\u{675}' => "a",
        '\u{673}' => "u'",
        '\u{674}' | '\u{6c0}' | '\u{6ce}' | '\u{6d0}' | '\u{6d2}' | '\u{6d5}' => "e",
        '\u{676}' | '\u{6c4}'..='\u{6c6}' => "o",
        '\u{677}' | '\u{6c7}'..='\u{6ca}' => "u",
        '\u{680}' => "bh",
        '\u{681}'..='\u{682}' => "dz",
        '\u{685}' | '\u{69d}' => "ts",
        '\u{68b}' => "dd",
        '\u{6a0}' | '\u{6ad}' => "ng",
        '\u{6a4}'..='\u{6a5}' | '\u{6cb}' | '\u{6cf}' => "v",
        '\u{6a6}' => "ph",
        '\u{6ae}' => "kp",
        '\u{6b0}' => "gg",
        '\u{6bd}' | '\u{6d1}' => "ny",
        '\u{6cd}' => "ey",
        '\u{6d3}' => "e'",
        _ => return None,
    })
}

/// Latin letters that are known when the crate is compiled, packed into one
/// machine word ([`Word`]).
///
/// Holding eight bytes instead of a `&str` and a full [`Spelling`] shrinks
/// [`CONSONANTS`] sixfold (4 KB instead of 24 KB) and lets callers append a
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

    /// Whether there are no letters.
    const fn is_empty(self) -> bool {
        self.0.is_empty()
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

/// What the rules ask about one character: whether it is a letter, which
/// rule reads it, and what it says as a mark.
///
/// [`SIGNS`] holds one for every character of the Arabic block, so that
/// each question is answered by one look into a table. The functions that
/// state the facts ([`reads`], [`Kind::of`], [`Marks::of`]) run when the
/// crate is compiled, and only there.
#[derive(Clone, Copy, Debug)]
struct Sign {
    /// Whether the character is a letter of the Arabic script. A word is a
    /// run of letters, and of marks.
    letter: bool,
    /// The rule that reads it.
    kind: Kind,
    /// What it says as a mark. Nothing, if it is not one.
    mark: Marks,
}

impl Sign {
    /// A character that the rules do not know: it ends a word.
    const OTHER: Self = Self {
        letter: false,
        kind: Kind::Unread,
        mark: Marks::NONE,
    };

    /// A letter of the Arabic script outside the Arabic block.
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
            letter: reads(scalar),
            kind: Kind::of(scalar),
            mark: Marks::of(scalar),
        }
    }
}

/// The spelling of one character as a consonant, in the neutral reading and
/// as Persian reads the letter. Both are empty for a character that
/// [`consonant`] does not spell.
#[derive(Clone, Copy, Debug)]
struct Consonant {
    neutral: Latin,
    persian: Latin,
}

impl Consonant {
    /// The spellings of the character with the number `point`.
    const fn at(point: u32) -> Self {
        Self {
            neutral: Self::latin(point, false),
            persian: Self::latin(point, true),
        }
    }

    /// The spelling of the character with the number `point`, and nothing
    /// if it has none.
    const fn latin(point: u32, persian: bool) -> Latin {
        let Some(scalar) = char::from_u32(point) else {
            return Latin::of("");
        };
        match consonant(scalar, persian) {
            Some(latin) => Latin::of(latin),
            None => Latin::of(""),
        }
    }
}

/// The first character of the Arabic block, U+0600 to U+06FF.
const BLOCK: u32 = 0x600;

/// Writes a table with one entry for every character of the Arabic block,
/// in the order of the block. `$entry` makes the entry of a character from
/// its number.
///
/// The lints of the crate do not let code write to a place of an array by
/// its number, also not when the crate is compiled. So a table is written
/// as a list of its 256 entries, and this macro writes the list: 16 entries
/// for each of the 16 rows of the block.
macro_rules! block {
    ($entry:path) => {
        block!($entry: 0x600 0x610 0x620 0x630 0x640 0x650 0x660 0x670
            0x680 0x690 0x6a0 0x6b0 0x6c0 0x6d0 0x6e0 0x6f0)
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

/// The sign of every character of the Arabic block. An entry is four bytes,
/// so that the whole table is in the memory nearest to the processor while
/// a text is read.
static SIGNS: [Sign; 256] = block!(Sign::at);

/// The spellings of every character of the Arabic block as a consonant.
/// It is apart from [`SIGNS`], because only a consonant that is being read
/// needs its spelling, and every letter beside it needs its sign.
static CONSONANTS: [Consonant; 256] = block!(Consonant::at);

/// Every spelling of [`consonant`] fits a [`Latin`]. A spelling that does
/// not stops the build here.
const _: () = {
    let mut point = BLOCK;
    while point < BLOCK + 256 {
        if let Some(scalar) = char::from_u32(point) {
            if let Some(latin) = consonant(scalar, false) {
                assert!(Latin::fits(latin));
            }
            if let Some(latin) = consonant(scalar, true) {
                assert!(Latin::fits(latin));
            }
        }
        point += 1;
    }
};

/// The place in the Arabic block of the character that the two bytes
/// `lead` and `trail` encode.
///
/// UTF-8 writes every character of the block in two bytes. The first is
/// 0xD8 to 0xDB and holds the two high bits of the character's place in the
/// block, and the second holds the six low bits. Reading the place from the
/// bytes saves decoding the character and comparing it with the block.
#[inline(always)]
fn place(lead: u8, trail: u8) -> usize {
    usize::from(lead & 0x03).wrapping_shl(6) | usize::from(trail & 0x3f)
}

/// The character of the Arabic block that the two bytes `lead` and `trail`
/// encode, and what the rules ask about it.
#[inline(always)]
fn in_block(lead: u8, trail: u8) -> Option<(char, &'static Sign)> {
    let place = place(lead, trail);
    Some((char::from_u32(BLOCK | place as u32)?, SIGNS.get(place)?))
}

/// What the rules ask about a character outside the Arabic block.
fn elsewhere(scalar: char) -> &'static Sign {
    if is_letter_elsewhere(scalar) {
        &Sign::LETTER_ELSEWHERE
    } else {
        &Sign::OTHER
    }
}

/// The first character of `text`, what the rules ask about it, and the text
/// after it.
#[inline]
fn first(text: &str) -> Option<(char, &'static Sign, &str)> {
    if let [lead @ 0xd8..=0xdb, trail, ..] = *text.as_bytes() {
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
    if let [.., lead @ 0xd8..=0xdb, trail] = *text.as_bytes() {
        let (scalar, sign) = in_block(lead, trail)?;
        return Some((scalar, sign, text.get(..text.len().checked_sub(2)?)?));
    }
    let mut scalars = text.chars();
    let scalar = scalars.next_back()?;
    Some((scalar, elsewhere(scalar), scalars.as_str()))
}

/// What the first character of `text` says, if it is a mark, and the text
/// after it.
#[inline(always)]
fn mark(text: &str) -> Option<(Marks, &str)> {
    let [lead @ 0xd8..=0xdb, trail, ..] = *text.as_bytes() else {
        return None;
    };
    let (_, sign) = in_block(lead, trail)?;
    if sign.mark == Marks::NONE {
        return None;
    }
    Some((sign.mark, text.get(2..)?))
}

/// Reads the marks at the start of `text`, in any order. Returns them and
/// the text that follows.
///
/// Most letters have no marks. That is seen here, and the loop over the
/// marks is apart, so that the callers stay short.
#[inline(always)]
fn marks(text: &str) -> (Marks, &str) {
    if mark(text).is_none() {
        return (Marks::NONE, text);
    }
    more_marks(text)
}

/// [`all_marks`], as a function of its own for [`marks`].
#[inline(never)]
fn more_marks(text: &str) -> (Marks, &str) {
    all_marks(text)
}

/// [`marks`] for text that starts with a mark, and for any other.
#[inline(always)]
fn all_marks(text: &str) -> (Marks, &str) {
    let mut marks = Marks::NONE;
    let mut rest = text;
    for _ in 0..MARKS {
        let Some((mark, after)) = mark(rest) else {
            break;
        };
        marks.add(mark);
        rest = after;
    }
    (marks, rest)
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

/// The letter before a letter, and the marks on it.
#[derive(Clone, Copy, Debug)]
struct Previous {
    /// `None` at the start of a word.
    letter: Option<char>,
    marks: Marks,
}

impl Previous {
    /// No letter: the start of a word.
    const NONE: Self = Self {
        letter: None,
        marks: Marks::NONE,
    };
}

/// The last letter of `before` and its marks.
///
/// Most often the character before is a letter of the block, or it is
/// ASCII, such as a space. Both are seen here by the last bytes alone. The
/// look further back, over marks and strokes, is apart.
#[inline(always)]
fn previous(before: &str) -> Previous {
    match *before.as_bytes() {
        [.., lead @ 0xd8..=0xdb, trail] => match in_block(lead, trail) {
            Some((letter, sign)) if sign.letter => Previous {
                letter: Some(letter),
                marks: Marks::NONE,
            },
            _ => previous_far(before),
        },
        [] => Previous::NONE,
        [.., last] if last.is_ascii() => Previous::NONE,
        _ => previous_far(before),
    }
}

/// [`previous`] for a letter that has marks or is followed by a stroke, and
/// for any other. The marks are read from the last to the first, so of two
/// vowel marks on the letter the first one counts here.
#[inline(never)]
fn previous_far(before: &str) -> Previous {
    let mut marks = Marks::NONE;
    let mut rest = before;
    for _ in 0..LOOK {
        let Some((scalar, sign, earlier)) = last(rest) else {
            break;
        };
        if sign.letter {
            return Previous {
                letter: Some(scalar),
                marks,
            };
        }
        if sign.mark != Marks::NONE {
            marks.add(sign.mark);
        } else if scalar != TATWEEL {
            break;
        }
        rest = earlier;
    }
    Previous::NONE
}

/// The last four letters of the word that `before` ends in, the nearest
/// first. `None` stands where the word has no more letters.
fn tail(before: &str) -> [Option<char>; 4] {
    let mut letters = [None; 4];
    let mut slots = letters.iter_mut();
    let mut rest = before;
    for _ in 0..LOOK {
        let Some((scalar, sign, earlier)) = last(rest) else {
            break;
        };
        if sign.letter {
            match slots.next() {
                Some(slot) => *slot = Some(scalar),
                None => break,
            }
        } else if sign.mark == Marks::NONE && scalar != TATWEEL {
            break;
        }
        rest = earlier;
    }
    letters
}

/// A letter after the one that is read: the letter, its marks, and the text
/// after them. `None` at the end of a word.
type Next<'text> = Option<(char, Marks, &'text str)>;

/// The letter at the start of `text`, its marks, and the text after them.
/// `None` at the end of a word.
///
/// Most often the character is a letter of the block, or it comes before
/// the block in Unicode, as a space and all of ASCII do, and so is no
/// letter of this script. Both are seen here by the first bytes alone. A
/// word that is stretched, and a letter of another block, are read apart.
#[inline(always)]
fn next(text: &str) -> Next<'_> {
    match *text.as_bytes() {
        [lead @ 0xd8..=0xdb, trail, ..] => {
            let (letter, sign) = in_block(lead, trail)?;
            if !sign.letter {
                return next_far(text);
            }
            let (marks, rest) = marks(text.get(2..)?);
            Some((letter, marks, rest))
        }
        [] => None,
        [lead, ..] if lead < 0xd8 => None,
        _ => next_far(text),
    }
}

/// [`next`] for a word that is stretched by strokes, for a letter of
/// another block, and for any other text.
#[inline(never)]
fn next_far(text: &str) -> Next<'_> {
    let (mut letter, mut sign, mut rest) = first(text)?;
    // A word is not stretched by more strokes than this in one place.
    for _ in 0..4 {
        if letter != TATWEEL {
            break;
        }
        (letter, sign, rest) = first(rest)?;
    }
    if !sign.letter {
        return None;
    }
    let (marks, rest) = marks(rest);
    Some((letter, marks, rest))
}

/// Which of the two weak letters `letter` is, if either.
fn weak(letter: char) -> Option<Weak> {
    match letter {
        'و' => Some(Weak::Waw),
        'ي' | 'ی' => Some(Weak::Yeh),
        _ => None,
    }
}

/// Whether `letter` is an alif, in any of the forms that have no consonant
/// of their own. `و` or `ي` after one is a consonant.
fn is_alif(letter: char) -> bool {
    matches!(letter, 'ا' | 'آ' | 'أ' | 'ٱ')
}

/// Whether `letter` writes a vowel that a `و` or `ي` before it must lead as
/// a consonant: an alif, an alif maqsura, or a ta marbuta.
fn opens(letter: char) -> bool {
    matches!(letter, 'ا' | 'آ' | 'ٱ' | 'ى' | 'ة')
}

/// Whether the word that `before` ends in is the article `ال` so far, alone
/// or after one of the one-letter words that are written joined to it. The
/// letter that follows is then the first of a word.
#[inline(never)]
fn after_article(before: &str) -> bool {
    let joined = |letter: Option<char>, rest: Option<char>| match letter {
        None => true,
        Some('و' | 'ف' | 'ب' | 'ك' | 'ل') => rest.is_none(),
        Some(_) => false,
    };
    match tail(before) {
        // `الوليد`, `والوليد`.
        [Some('ل'), Some('ا' | 'ٱ'), third, fourth] => joined(third, fourth),
        // `للوليد`.
        [Some('ل'), Some('ل'), third, fourth] => {
            third.is_none() || (matches!(third, Some('و' | 'ف')) && fourth.is_none())
        }
        _ => false,
    }
}

/// Whether the `ل` after `before` is the `l` of the article: it follows the
/// alif of `ال` at the start of a word, or the `ل` of `لل`.
#[inline(never)]
fn in_article(before: &str) -> bool {
    matches!(
        tail(before),
        // `ال`, `وال`, and `لل`.
        [Some('ا' | 'ٱ'), None, ..]
            | [Some('ا' | 'ٱ'), Some('و' | 'ف' | 'ب' | 'ك'), None, _]
            | [Some('ل'), None, ..]
    )
}

/// The rest of the word *Allah* after its first `ل`: a second `ل` and a `ه`
/// that ends the word. `second` is the letter after the first `ل`. Returns
/// the marks of the `ه` and the text after it.
#[inline(always)]
fn allah(second: Next<'_>) -> Option<(Marks, &str)> {
    let ('ل', _, rest) = second? else {
        return None;
    };
    allah_ends(rest)
}

/// The end of the word *Allah* after its two `ل`: a `ه` that ends the word.
/// Returns the marks of the `ه` and the text after it.
#[inline(never)]
fn allah_ends(text: &str) -> Option<(Marks, &str)> {
    let (last, marks, rest) = next(text)?;
    (last == 'ه' && next(rest).is_none()).then_some((marks, rest))
}

/// The text after `following` if it is a `ل` without marks, or nothing.
fn rest_after_lam(following: Next<'_>) -> &str {
    match following {
        Some(('ل', marks, rest)) if !marks.has(Marks::VOICED.with(Marks::SHADDA)) => rest,
        _ => "",
    }
}

/// The long vowel that `following` writes, where it is a `و` or `ي` that
/// has no marks and no letter after it makes it a consonant. Returns the
/// vowel and the text after that letter.
fn seated(following: Next<'_>) -> Option<(&'static Latin, &str)> {
    let (letter, marks, rest) = following?;
    if marks.has(Marks::VOICED.with(Marks::SHADDA)) {
        return None;
    }
    let kind = weak(letter)?;
    if next(rest).is_some_and(|(after, ..)| opens(after) || weak(after).is_some()) {
        return None;
    }
    match kind {
        Weak::Waw => Some((latin!("u"), rest)),
        Weak::Yeh => Some((latin!("i"), rest)),
    }
}

/// A letter with its marks, and what stands after it. The rules that need
/// nothing more are here. Those that look at the letters before are in
/// [`Place`].
#[derive(Clone, Copy, Debug)]
struct Letter<'text> {
    /// The marks on the letter.
    marks: Marks,
    /// The text after the letter and its marks.
    rest: &'text str,
    /// Whether the text is read as Persian.
    persian: bool,
}

impl<'text> Letter<'text> {
    /// The letter at the start of `text`, which is a letter of the Arabic
    /// block.
    #[inline(always)]
    fn at(text: &'text str, persian: bool) -> Option<Self> {
        let (marks, rest) = marks(text.get(2..)?);
        Some(Self {
            marks,
            rest,
            persian,
        })
    }

    /// The letter after this one.
    fn following(self) -> Option<char> {
        next(self.rest).map(|(letter, ..)| letter)
    }

    /// Whether the letter is the last of its word.
    fn last(self) -> bool {
        next(self.rest).is_none()
    }

    /// The short vowel `vowel` as this language writes it. Persian reads the
    /// three as `a e o`.
    #[inline(always)]
    fn short(self, vowel: Vowel) -> &'static Latin {
        match (vowel, self.persian) {
            (Vowel::A, _) => latin!("a"),
            (Vowel::U, false) => latin!("u"),
            (Vowel::U, true) => latin!("o"),
            (Vowel::I, false) => latin!("i"),
            (Vowel::I, true) => latin!("e"),
        }
    }

    /// The `و` or `ي` after this letter, if it has no vowel of its own and
    /// so glides from this letter's vowel: `aw`, `ay`.
    #[inline(never)]
    fn glide(self) -> Option<Weak> {
        let (letter, marks, rest) = next(self.rest)?;
        let kind = weak(letter)?;
        let free = !marks.has(Marks::SOUND.with(Marks::SHADDA));
        let leads = || next(rest).is_some_and(|(after, ..)| opens(after));
        (free && !leads()).then_some(kind)
    }

    /// What the marks on the letter write after it.
    #[inline(always)]
    fn vowel(self) -> &'static Latin {
        if self.marks.has(Marks::NUNATION) {
            return latin!("an");
        }
        match self.marks.vowel() {
            // Persian says `ow` and `ey` where Arabic says `aw` and `ay`.
            Some(Vowel::A) if self.persian => match self.glide() {
                Some(Weak::Waw) => latin!("o"),
                Some(Weak::Yeh) => latin!("e"),
                None => latin!("a"),
            },
            Some(vowel) => self.short(vowel),
            None if self.marks.has(Marks::DAGGER) => latin!("a"),
            None => latin!(""),
        }
    }

    /// A consonant spelled `latin`, double under a shadda, with its vowel.
    #[inline(always)]
    fn consonant(self, latin: &Latin) -> Spelling {
        if self.marks == Marks::NONE {
            // Most letters have no marks, and their spelling is ready.
            return latin.ready();
        }
        self.marked(latin)
    }

    /// [`Self::consonant`] for a letter with marks.
    #[inline]
    fn marked(self, latin: &Latin) -> Spelling {
        let mut spelling = latin.ready();
        if self.marks.has(Marks::SHADDA) {
            spelling.push_word(latin.word());
        }
        spelling.push_word(self.vowel().word());
        spelling
    }

    /// The glottal stop `'` and its vowel.
    #[inline(always)]
    fn stop(self) -> Spelling {
        self.consonant(latin!("'"))
    }

    /// `إ`: a hamza under an alif, which is followed by `i`. It stands at
    /// the start of a word only.
    fn hamza_under_alif(self) -> (Spelling, &'text str) {
        if let Some(vowel) = self.marks.vowel() {
            return (self.short(vowel).ready(), self.rest);
        }
        match next(self.rest) {
            // `إيمان` is `iman`: the `ي` makes the `i` long.
            following @ Some(('ي' | 'ی', ..)) => match seated(following) {
                Some((long, after)) => (long.ready(), after),
                None => (self.short(Vowel::I).ready(), self.rest),
            },
            _ => (self.short(Vowel::I).ready(), self.rest),
        }
    }

    /// `ل`. `before` is the input before it.
    #[inline(always)]
    fn lam(self, before: &str) -> (Spelling, &'text str) {
        if !self.marks.has(Marks::VOICED.with(Marks::SHADDA)) {
            let second = next(self.rest);
            if let Some((marks, rest)) = allah(second) {
                // `الله`: the two `ل`, the long `a` that is never written,
                // and the `ه`.
                let last = Self {
                    marks,
                    rest,
                    ..self
                };
                let mut spelling = latin!("llah").ready();
                spelling.push_word(last.vowel().word());
                return (spelling, rest);
            }
            let assimilated = second.is_some_and(|(_, marks, _)| marks.has(Marks::SHADDA));
            if assimilated && in_article(before) {
                // `الشَّمْس`: the shadda says that the `l` is not sounded.
                return (Spelling::new(), self.rest);
            }
        }
        (self.consonant(latin!("l")), self.rest)
    }
}

/// An alif without marks in the two places where Persian reads it with the
/// letters after it. `before` is the input before the alif, `rest` the text
/// after it, and `first` says whether it is the first letter of its word.
/// Returns the spelling and the text after the letters that it spells, and
/// `None` in any other place.
#[inline(never)]
fn persian_alif<'text>(
    before: &str,
    rest: &'text str,
    first: bool,
) -> Option<(&'static Latin, &'text str)> {
    let following = next(rest);
    let joined = !first || before.ends_with(NON_JOINER);
    if joined && allah(next(rest_after_lam(following))).is_some() {
        // `عبدالله` is `Abdollah` in Persian.
        return Some((latin!("o"), rest));
    }
    if first {
        // `ایران` is `Iran`: the alif only seats the long vowel.
        return seated(following);
    }
    None
}

/// A letter, and what stands before it.
#[derive(Clone, Copy, Debug)]
struct Place<'before, 'text> {
    /// The letter, with its marks and the text after it.
    letter: Letter<'text>,
    /// The input before the letter.
    before: &'before str,
    /// The letter before, with its marks.
    previous: Previous,
}

impl<'before, 'text> Place<'before, 'text> {
    /// The letter at the start of `text`, which is a letter of the Arabic
    /// block, after `before`.
    #[inline(always)]
    fn at(before: &'before str, text: &'text str, persian: bool) -> Option<Self> {
        Some(Self {
            letter: Letter::at(text, persian)?,
            before,
            previous: previous(before),
        })
    }

    /// Whether the letter is the first of its word.
    fn first(self) -> bool {
        self.previous.letter.is_none()
    }

    /// Whether the letter follows the article, and so is the first of a
    /// word. The article ends in `ل`, and only after that letter is the
    /// word before looked at.
    #[inline(always)]
    fn after_article(self) -> bool {
        self.previous.letter == Some('ل') && after_article(self.before)
    }

    /// Whether the vowels of this letter or the one before are written, so
    /// that the seat of a hamza has nothing to add.
    fn pointed(self) -> bool {
        self.letter.marks.voiced() || self.previous.marks.voiced()
    }

    /// An alif with nothing on it.
    fn alif(self) -> (Spelling, &'text str) {
        let letter = self.letter;
        let spelling = |latin: &Latin| (latin.ready(), letter.rest);
        if letter.marks.has(Marks::NUNATION.with(Marks::VOWEL)) {
            // `شكراً`, with the mark on the alif. Or the alif seats a short
            // vowel: `اِسم`.
            return spelling(match letter.marks.vowel() {
                Some(vowel) if !letter.marks.has(Marks::NUNATION) => letter.short(vowel),
                _ => latin!("an"),
            });
        }
        if letter.persian {
            if let Some((latin, after)) = persian_alif(self.before, letter.rest, self.first()) {
                return (latin.ready(), after);
            }
        }
        if self.first() {
            // The short vowel that the alif carries is not written.
            return spelling(latin!("a"));
        }
        if self.previous.marks.open() {
            // The `a` is written already, and the alif makes it long.
            return spelling(latin!(""));
        }
        spelling(latin!("a"))
    }

    /// `أ`: a hamza seated on an alif.
    fn hamza_on_alif(self) -> Spelling {
        if self.first() || self.after_article() {
            // At the start of a word the hamza is not written, and the
            // vowel is `a` unless a mark says otherwise.
            let vowel = self.letter.vowel();
            return if vowel.is_empty() {
                latin!("a").ready()
            } else {
                vowel.ready()
            };
        }
        self.letter.stop()
    }

    /// `ؤ`: a hamza seated on a waw. The seat is chosen by the vowels
    /// around the hamza, so where they are not written it tells one.
    fn hamza_on_waw(self) -> Spelling {
        if self.pointed() {
            return self.letter.stop();
        }
        let latin = match (self.previous.letter, self.letter.following()) {
            // On its own, as in the tables.
            (None, None) => latin!("u'"),
            // After a long `a` the hamza takes this seat for its own `u`.
            (Some('ا' | 'آ'), _) if self.letter.persian => latin!("'o"),
            (Some('ا' | 'آ'), _) => latin!("'u"),
            // `رؤوف`: the next letter writes the `u`.
            (_, Some('و')) => latin!("'"),
            // The Persian systems do not spell the seat.
            _ if self.letter.persian => latin!("'"),
            // `مؤمن`, `فؤاد`: the `u` comes before.
            _ => latin!("u'"),
        };
        latin.ready()
    }

    /// `ئ`: a hamza seated on a yeh. See [`Self::hamza_on_waw`].
    fn hamza_on_yeh(self) -> Spelling {
        if self.pointed() {
            return self.letter.stop();
        }
        let latin = match (self.previous.letter, self.letter.following()) {
            (None, None) => latin!("i'"),
            // `رئيس`: the next letter writes the `i`.
            (_, Some('ي' | 'ی')) => latin!("'"),
            // `فائز`: after a long `a` the hamza takes this seat for its
            // own `i`.
            (Some('ا' | 'آ'), _) if self.letter.persian => latin!("'e"),
            (Some('ا' | 'آ'), _) => latin!("'i"),
            _ if self.letter.persian => latin!("'"),
            // `بئر`: the `i` comes before.
            _ => latin!("i'"),
        };
        latin.ready()
    }

    /// `ء`: a hamza with no seat.
    fn hamza(self) -> Spelling {
        if self.first() && !self.letter.last() {
            // Not written at the start of a word.
            return self.letter.vowel().ready();
        }
        self.letter.stop()
    }

    /// `ة`, the ta marbuta: the `t` of the feminine ending, which is silent
    /// unless a vowel follows it.
    fn teh_marbuta(self) -> Spelling {
        if self.letter.marks.has(Marks::NUNATION.with(Marks::VOWEL)) {
            let mut spelling = latin!("t").ready();
            spelling.push_word(self.letter.vowel().word());
            return spelling;
        }
        let previous = self.previous;
        let written = previous.marks.voiced() || matches!(previous.letter, Some('ا' | 'آ' | 'ى'));
        let latin = match (self.first() || written, self.letter.persian) {
            (true, _) => latin!("h"),
            // An `a` always comes before it, and is never written.
            (false, false) => latin!("ah"),
            (false, true) => latin!("eh"),
        };
        latin.ready()
    }

    /// `ى`, the alif maqsura: a long `a` at the end of a word.
    fn alif_maqsura(self) -> Spelling {
        let previous = self.previous.marks;
        let latin = if self.letter.marks.has(Marks::NUNATION) {
            latin!("an")
        } else if previous.open() || previous.has(Marks::KASRA) {
            // The vowel is written already. After kasra the letter is a
            // `ي` written without its dots, as Egypt writes it.
            latin!("")
        } else {
            latin!("a")
        };
        latin.ready()
    }

    /// `و` or `ي`.
    #[inline(always)]
    fn weak(self, kind: Weak) -> Spelling {
        let (consonant, long) = match (kind, self.letter.persian) {
            (Weak::Waw, false) => (latin!("w"), latin!("u")),
            (Weak::Waw, true) => (latin!("v"), latin!("u")),
            (Weak::Yeh, _) => (latin!("y"), latin!("i")),
        };
        let glide = match kind {
            Weak::Waw => latin!("w"),
            Weak::Yeh => latin!("y"),
        };
        let marks = self.letter.marks;
        let previous = self.previous;
        if marks.has(Marks::SOUND.with(Marks::SHADDA)) {
            let bare = !marks.has(Marks::SOUND);
            let ending =
                kind == Weak::Yeh && marks.has(Marks::SHADDA) && bare && self.letter.last();
            return match previous.marks.vowel() {
                // `عَلِيّ`: the ending `iyy` is a long `i`.
                Some(Vowel::I) if ending => Spelling::new(),
                None if ending && !self.first() && !previous.marks.voiced() => latin!("i").ready(),
                _ => self.letter.marked(consonant),
            };
        }
        if self.first() {
            return consonant.ready();
        }
        let following = next(self.letter.rest);
        let leads = following.is_some_and(|(after, ..)| opens(after));
        let same = matches!(
            (previous.marks.vowel(), kind),
            (Some(Vowel::U), Weak::Waw) | (Some(Vowel::I), Weak::Yeh)
        );
        let latin = match previous.marks.vowel() {
            // `رِياض`: an alif follows, so this is `iya`.
            Some(_) if leads => consonant,
            // Persian writes `ow` and `ey` with these marks.
            Some(Vowel::A) => glide,
            Some(_) if same && self.letter.persian => glide,
            // `مُو`, `مِي`: the mark wrote the vowel, and the letter makes it
            // long.
            Some(_) if same => latin!(""),
            Some(_) => consonant,
            None if previous.marks.open() => glide,
            None if previous.marks.voiced() => consonant,
            None if self.leads_unpointed(following) => consonant,
            None => long,
        };
        latin.ready()
    }

    /// Whether a `و` or `ي` in a word without vowel marks is a consonant by
    /// its place. `following` is the letter after it. The first letter of
    /// the word is settled before this.
    #[inline(always)]
    fn leads_unpointed(self, following: Next<'_>) -> bool {
        let leads = match following {
            // Before an alif, an alif maqsura, or a ta marbuta: `جواد`,
            // `يحيى`, `مروة`.
            Some((after, ..)) if opens(after) => true,
            // Before a second weak letter: `عيون`. Where that one leads an
            // alif it is the consonant, and this one a vowel: `ديوان`.
            Some((after, _, rest)) if weak(after).is_some() => {
                !next(rest).is_some_and(|(third, ..)| opens(third))
            }
            _ => false,
        };
        leads
            // After an alif: `نايف`, `داود`, `أيمن`.
            || self.previous.letter.is_some_and(is_alif)
            // After the article: `الوليد`.
            || self.after_article()
    }

    /// `ه` at the end of a Persian word without vowel marks.
    fn final_heh(self) -> Spelling {
        let letters = tail(self.before);
        // A `و` or `ی` before the `ه` is a long vowel if a consonant comes
        // before it, as in `کوه`, and a consonant after an alif or at the
        // start of the word, as in `کاوه`.
        let long = matches!(letters, [_, Some(before), ..] if !is_alif(before));
        let latin = match self.previous.letter.map(|letter| (letter, weak(letter))) {
            // `شاه`.
            Some(('ا' | 'آ', _)) => latin!("h"),
            // `کوه`.
            Some((_, Some(Weak::Waw))) if long => latin!("h"),
            // `مرضیه`.
            Some((_, Some(Weak::Yeh))) if long => latin!("yeh"),
            // `فاطمه`, `کاوه`.
            _ => latin!("eh"),
        };
        latin.ready()
    }

    /// `ه`, as Persian reads it.
    fn heh(self) -> Spelling {
        let bare = !self.letter.marks.has(Marks::VOICED.with(Marks::SHADDA));
        if bare && !self.first() && !self.previous.marks.voiced() && self.letter.last() {
            return self.final_heh();
        }
        self.letter.consonant(latin!("h"))
    }

    /// `ع`, as Persian reads it.
    fn ain(self) -> Spelling {
        if self.first() && !self.letter.last() {
            // Persian does not sound it at the start of a word.
            return self.letter.vowel().ready();
        }
        self.letter.stop()
    }
}

/// The letter that `letter` is with the combining hamza or madda among its
/// marks: `ا` and U+0654 are `أ`.
fn composed(letter: char, marks: Marks) -> char {
    match letter {
        'ا' if marks.has(Marks::MADDA) => 'آ',
        'ا' if marks.has(Marks::HAMZA_ABOVE) => 'أ',
        'ا' if marks.has(Marks::HAMZA_BELOW) => 'إ',
        'و' if marks.has(Marks::HAMZA_ABOVE) => 'ؤ',
        'ي' | 'ی' | 'ى' if marks.has(Marks::HAMZA_ABOVE) => 'ئ',
        _ => letter,
    }
}

/// Reads the letter at the start of `text` as the letter that a combining
/// hamza or madda among `marks` makes of it. `None` if they make no other
/// letter of it, which is so for nearly every letter.
///
/// The four rules for the letters that can carry such a mark ask this
/// before they read the letter themselves.
#[inline]
fn recomposed<'text>(
    marks: Marks,
    before: &str,
    text: &'text str,
    persian: bool,
) -> Option<Option<Spelled<'text>>> {
    if !marks.has(Marks::COMPOSING) {
        return None;
    }
    read_composed(marks, before, text, persian)
}

/// [`recomposed`] for a letter that has such a mark.
#[cold]
#[inline(never)]
fn read_composed<'text>(
    marks: Marks,
    before: &str,
    text: &'text str,
    persian: bool,
) -> Option<Option<Spelled<'text>>> {
    let (first, ..) = first(text)?;
    let letter = composed(first, marks);
    if letter == first {
        return None;
    }
    let place = u32::from(letter).wrapping_sub(BLOCK) as usize;
    Some(rule(place, before, text, persian))
}

// The rules. Each of the functions below reads the letter at the start of
// `text` by one rule, and has the arguments of `read`. They are apart, and
// not parts of one large function, so that a letter pays only for the rule
// that reads it: `read` looks the rule up and goes there.

/// A consonant that has one spelling in every place, `latin`.
#[inline(always)]
fn plain<'text>(latin: &Latin, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let after = text.get(2..)?;
    if mark(after).is_none() {
        // Most letters of a text are consonants without marks. Their
        // spelling is ready, and nothing around them is looked at.
        return Some(spelled((latin.ready(), after)));
    }
    marked(latin, after, persian)
}

/// A consonant spelled `latin` with the marks at the start of `text`.
#[inline(never)]
fn marked<'text>(latin: &Latin, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let (marks, rest) = all_marks(text);
    let letter = Letter {
        marks,
        rest,
        persian,
    };
    Some(spelled((letter.marked(latin), rest)))
}

/// `ا` and `ٱ`. See [`Place::alif`].
#[inline(never)]
fn alif<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let place = Place::at(before, text, persian)?;
    if let Some(other) = recomposed(place.letter.marks, before, text, persian) {
        return other;
    }
    Some(spelled(place.alif()))
}

/// `آ`: an alif with a madda, the long `a`.
#[inline(never)]
fn alif_with_madda<'text>(_: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let letter = Letter::at(text, persian)?;
    Some(spelled((latin!("a").ready(), letter.rest)))
}

/// `إ`. See [`Letter::hamza_under_alif`].
#[inline(never)]
fn hamza_under_alif<'text>(_: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    Some(spelled(Letter::at(text, persian)?.hamza_under_alif()))
}

/// `ل`. See [`Letter::lam`].
#[inline(never)]
fn lam<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    Some(spelled(Letter::at(text, persian)?.lam(before)))
}

/// `و`. See [`Place::weak`].
#[inline(never)]
fn waw<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let place = Place::at(before, text, persian)?;
    if let Some(other) = recomposed(place.letter.marks, before, text, persian) {
        return other;
    }
    Some(spelled((place.weak(Weak::Waw), place.letter.rest)))
}

/// `ي` and the Persian `ی`. See [`Place::weak`].
#[inline(never)]
fn yeh<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let place = Place::at(before, text, persian)?;
    if let Some(other) = recomposed(place.letter.marks, before, text, persian) {
        return other;
    }
    Some(spelled((place.weak(Weak::Yeh), place.letter.rest)))
}

/// `ى`. See [`Place::alif_maqsura`].
#[inline(never)]
fn alif_maqsura<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let place = Place::at(before, text, persian)?;
    if let Some(other) = recomposed(place.letter.marks, before, text, persian) {
        return other;
    }
    Some(spelled((place.alif_maqsura(), place.letter.rest)))
}

/// Makes the function that reads a letter by a rule of [`Place`] that
/// spells one letter: the function has the name of the rule.
macro_rules! placed {
    ($(#[$doc:meta])* $rule:ident) => {
        $(#[$doc])*
        #[inline(never)]
        fn $rule<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
            let place = Place::at(before, text, persian)?;
            Some(spelled((place.$rule(), place.letter.rest)))
        }
    };
}

placed! {
    /// `أ`. See [`Place::hamza_on_alif`].
    hamza_on_alif
}
placed! {
    /// `ؤ`. See [`Place::hamza_on_waw`].
    hamza_on_waw
}
placed! {
    /// `ئ`. See [`Place::hamza_on_yeh`].
    hamza_on_yeh
}
placed! {
    /// `ء`. See [`Place::hamza`].
    hamza
}
placed! {
    /// `ة`. See [`Place::teh_marbuta`].
    teh_marbuta
}
placed! {
    /// `ه`, as Persian reads it. See [`Place::heh`].
    heh
}
placed! {
    /// `ع`, as Persian reads it. See [`Place::ain`].
    ain
}

/// Reads the letter at the start of `text` by the rule of the letter at
/// `place` in the block. That is the letter itself, or the letter that its
/// marks make of it.
#[inline(always)]
fn rule<'text>(
    place: usize,
    before: &str,
    text: &'text str,
    persian: bool,
) -> Option<Spelled<'text>> {
    let consonant = CONSONANTS.get(place)?;
    match SIGNS.get(place)?.kind {
        Kind::Unread => None,
        Kind::Consonant if persian => plain(&consonant.persian, text, persian),
        Kind::Consonant => plain(&consonant.neutral, text, persian),
        // In the neutral reading, `ه` and `ع` are consonants like any
        // other.
        Kind::Heh | Kind::Ain if !persian => plain(&consonant.neutral, text, persian),
        Kind::Alif => alif(before, text, persian),
        Kind::AlifWithMadda => alif_with_madda(before, text, persian),
        Kind::HamzaUnderAlif => hamza_under_alif(before, text, persian),
        Kind::Lam => lam(before, text, persian),
        Kind::Waw => waw(before, text, persian),
        Kind::Yeh => yeh(before, text, persian),
        Kind::AlifMaqsura => alif_maqsura(before, text, persian),
        Kind::HamzaOnAlif => hamza_on_alif(before, text, persian),
        Kind::HamzaOnWaw => hamza_on_waw(before, text, persian),
        Kind::HamzaOnYeh => hamza_on_yeh(before, text, persian),
        Kind::Hamza => hamza(before, text, persian),
        Kind::TehMarbuta => teh_marbuta(before, text, persian),
        Kind::Heh => heh(before, text, persian),
        Kind::Ain => ain(before, text, persian),
    }
}

/// Reads the letter at the start of `text` with the marks on it, and in a
/// few words the letters after it. `before` is the input up to `text`. With
/// `persian`, the letters are read as Persian reads them.
///
/// Returns `None` for a character that is not a letter of the Arabic block:
/// a mark with no letter before it, a digit, a sign.
pub(super) fn read<'text>(before: &str, text: &'text str, persian: bool) -> Option<Spelled<'text>> {
    let [lead @ 0xd8..=0xdb, trail, ..] = *text.as_bytes() else {
        return None;
    };
    rule(place(lead, trail), before, text, persian)
}

/// Copies a packed [`Word`] straight into `out` starting at `*used`, using an
/// eight-byte store when `out` has room.
fn write_word(out: &mut [u8], used: &mut usize, word: super::Word) {
    let (bits, count) = word.parts();
    if count == 0 {
        return;
    }
    let at = *used;
    if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<8>) {
        *dst = bits.to_le_bytes();
        *used = at.saturating_add(count);
    }
}

/// Copies the ASCII letters of `spelling` straight into `out` starting at
/// `*used`, using eight-byte stores when `out` has room.
fn write_spelling(out: &mut [u8], used: &mut usize, spelling: &Spelling) {
    let (words, length) = spelling.words();
    let mut written = 0;
    for word in &words {
        let count = length.saturating_sub(written).min(8);
        if count == 0 {
            break;
        }
        let at = *used;
        if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<8>) {
            *dst = *word;
            *used = at.saturating_add(count);
        }
        written = written.saturating_add(count);
        if written >= length {
            break;
        }
    }
}

/// Reads consecutive Arabic letters at the start of `text` straight into
/// `out`, carrying [`Previous`] across letters and across single ASCII word
/// separators. `input` is the whole input string of which `text` is a tail.
/// With `persian`, the letters are read as Persian reads them.
///
/// Every letter is spelled as [`read`] spells it in its place. The run
/// stops before a letter that it cannot read that way.
///
/// Returns the bytes written and the text after the last character read, or
/// `None` if nothing was consumed.
pub(super) fn write_run<'text>(
    input: &str,
    text: &'text str,
    out: &mut [u8],
    persian: bool,
) -> Option<(usize, &'text str)> {
    let mut cur = text;
    let mut used = 0;
    let mut prev: Option<Previous> = None;

    while out.len().saturating_sub(used) > Spelling::CAPACITY {
        let (lead, trail) = match *cur.as_bytes() {
            [lead @ 0xd8..=0xdb, trail, ..] => (lead, trail),
            [ascii, lead @ 0xd8..=0xdb, trail, ..] if ascii.is_ascii() && used > 0 => {
                let Some(slot) = out.get_mut(used) else {
                    break;
                };
                *slot = ascii;
                used = used.wrapping_add(1);
                prev = Some(Previous::NONE);
                let Some(rest) = cur.get(1..) else {
                    break;
                };
                cur = rest;
                (lead, trail)
            }
            _ => break,
        };
        let index = place(lead, trail);
        let Some(sign) = SIGNS.get(index) else {
            break;
        };
        let Some(consonant) = CONSONANTS.get(index) else {
            break;
        };
        let Some(scalar) = char::from_u32(BLOCK.wrapping_add(index as u32)) else {
            break;
        };
        let Some(after) = cur.get(2..) else {
            break;
        };
        let next_prev = |marks: Marks, rest: &str| -> Option<Previous> {
            // One or zero marks gives the same `Marks` forward and backward;
            // multiple marks on one letter defer to `previous(before)`.
            let consumed = after.len().saturating_sub(rest.len());
            (consumed <= 2).then_some(Previous {
                letter: Some(scalar),
                marks,
            })
        };
        // In the neutral reading, `ه` and `ع` are consonants like any
        // other.
        let kind = match sign.kind {
            Kind::Heh | Kind::Ain if !persian => Kind::Consonant,
            kind => kind,
        };
        match kind {
            Kind::Unread => break,
            Kind::Consonant => {
                let latin = if persian {
                    &consonant.persian
                } else {
                    &consonant.neutral
                };
                if mark(after).is_none() {
                    write_word(out, &mut used, latin.word());
                    prev = Some(Previous {
                        letter: Some(scalar),
                        marks: Marks::NONE,
                    });
                    cur = after;
                } else {
                    let (marks, rest) = all_marks(after);
                    let letter = Letter {
                        marks,
                        rest,
                        persian,
                    };
                    write_spelling(out, &mut used, &letter.marked(latin));
                    prev = next_prev(marks, rest);
                    cur = rest;
                }
            }
            Kind::Alif => {
                // Persian reads an alif with the letters after it in two
                // places, so the rule itself decides there.
                if !persian && mark(after).is_none() {
                    let previous =
                        prev.unwrap_or_else(|| previous(super::super::context::before(input, cur)));
                    if !previous.marks.open() {
                        if let Some(slot) = out.get_mut(used) {
                            *slot = b'a';
                            used = used.wrapping_add(1);
                        }
                    }
                    prev = Some(Previous {
                        letter: Some(scalar),
                        marks: Marks::NONE,
                    });
                    cur = after;
                } else {
                    let (marks, after_marks) = all_marks(after);
                    if marks.has(Marks::COMPOSING) {
                        break;
                    }
                    let before = super::super::context::before(input, cur);
                    let place = Place {
                        letter: Letter {
                            marks,
                            rest: after_marks,
                            persian,
                        },
                        before,
                        previous: prev.unwrap_or_else(|| previous(before)),
                    };
                    let (spelling, rest) = place.alif();
                    write_spelling(out, &mut used, &spelling);
                    // The letter before the next one is the alif, unless
                    // the alif was read with letters after it.
                    prev = if rest.len() == after_marks.len() {
                        next_prev(marks, rest)
                    } else {
                        None
                    };
                    cur = rest;
                }
            }
            Kind::AlifWithMadda => {
                let (marks, rest) = marks(after);
                write_word(out, &mut used, latin!("a").word());
                prev = next_prev(marks, rest);
                cur = rest;
            }
            Kind::HamzaUnderAlif => {
                let (marks, after_marks) = marks(after);
                let letter = Letter {
                    marks,
                    rest: after_marks,
                    persian,
                };
                let (spelling, rest) = letter.hamza_under_alif();
                write_spelling(out, &mut used, &spelling);
                prev = if rest.len() == after_marks.len() {
                    next_prev(marks, rest)
                } else {
                    None
                };
                cur = rest;
            }
            Kind::Lam => {
                let (marks, after_marks) = marks(after);
                let before = super::super::context::before(input, cur);
                let letter = Letter {
                    marks,
                    rest: after_marks,
                    persian,
                };
                let (spelling, rest) = letter.lam(before);
                write_spelling(out, &mut used, &spelling);
                prev = if rest.len() == after_marks.len() {
                    next_prev(marks, rest)
                } else {
                    None
                };
                cur = rest;
            }
            Kind::Waw | Kind::Yeh | Kind::AlifMaqsura => {
                let (marks, rest) = marks(after);
                if marks.has(Marks::COMPOSING) {
                    break;
                }
                let before = super::super::context::before(input, cur);
                let place = Place {
                    letter: Letter {
                        marks,
                        rest,
                        persian,
                    },
                    before,
                    previous: prev.unwrap_or_else(|| previous(before)),
                };
                let spelling = match kind {
                    Kind::Waw => place.weak(Weak::Waw),
                    Kind::Yeh => place.weak(Weak::Yeh),
                    _ => place.alif_maqsura(),
                };
                write_spelling(out, &mut used, &spelling);
                prev = next_prev(marks, rest);
                cur = rest;
            }
            Kind::HamzaOnAlif
            | Kind::HamzaOnWaw
            | Kind::HamzaOnYeh
            | Kind::Hamza
            | Kind::TehMarbuta
            | Kind::Heh
            | Kind::Ain => {
                let (marks, rest) = marks(after);
                let before = super::super::context::before(input, cur);
                let place = Place {
                    letter: Letter {
                        marks,
                        rest,
                        persian,
                    },
                    before,
                    previous: prev.unwrap_or_else(|| previous(before)),
                };
                let spelling = match kind {
                    Kind::HamzaOnAlif => place.hamza_on_alif(),
                    Kind::HamzaOnWaw => place.hamza_on_waw(),
                    Kind::HamzaOnYeh => place.hamza_on_yeh(),
                    Kind::Hamza => place.hamza(),
                    Kind::Heh => place.heh(),
                    Kind::Ain => place.ain(),
                    _ => place.teh_marbuta(),
                };
                write_spelling(out, &mut used, &spelling);
                prev = next_prev(marks, rest);
                cur = rest;
            }
        }
    }
    if cur.len() == text.len() {
        return None;
    }
    Some((used, cur))
}
