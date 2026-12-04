//! The scripts of India, as India writes its names in English.
//!
//! Nine scripts are read here: Devanagari (Hindi, Marathi, Nepali, Sanskrit),
//! Bengali, Gurmukhi (Punjabi), Gujarati, Oriya, Tamil, Telugu, Kannada, and
//! Malayalam. Their blocks in Unicode share one layout, taken from the Indian
//! standard ISCII: a letter has the same place in each block. So one reader
//! serves all nine, with a few rules for each script.
//!
//! In these scripts a consonant letter stands for a syllable. `क` is `ka`.
//! A sign after it changes the vowel (`कि` is `ki`), and the sign called
//! virama removes it (`क्` is `k`). A table of single characters cannot
//! tell which is meant, and spells `राम` as `rm`. This module reads a
//! consonant together with its signs, and decides whether the vowel that is
//! not written is spoken.
//!
//! # The letters
//!
//! The spelling is that of the Hunterian system, which the Survey of India
//! uses and which Indian names in English follow, without its diacritics.
//! "The Hunterian system is the actually used national system of
//! romanization in India" (United Nations Group of Experts on Geographical
//! Names, Working Group on Romanization Systems, *Report on the Current
//! Status of United Nations Romanization Systems for Geographical Names*,
//! version 4.0, 2016, section Hindi, <https://www.eki.ee/wgrs/rom1_hi.pdf>).
//! That report prints the table of each language (`rom1_bn.pdf`,
//! `rom1_pa.pdf`, `rom1_ta.pdf`, and so on) and how Hunterian differs from
//! it: no marks, `sh` for both `श` and `ष`, `ng` and `ny` for the nasals,
//! `n` or `m` for the nasal sign, `w` or `v`. The other values are in the
//! table of *Hunterian transliteration* (Wikipedia, as of September 2026,
//! <https://en.wikipedia.org/wiki/Hunterian_transliteration>): `ri`, `ksh`,
//! `gy` for Hindi and `jn` for Sanskrit, `q kh gh z r rh f` for the dotted
//! letters.
//!
//! | Written | Latin | Rule |
//! | --- | --- | --- |
//! | `च` `छ` `श` `ष` | `ch` `chh` `sh` `sh` | Hunterian. The dental and the retroflex letters are spelled alike: `t th d dh n` |
//! | `कृष्ण` `ऋषि` | `krishna` `rishi` | the vowel `ri` |
//! | `क़` `ख़` `ग़` `ज़` `ड़` `ढ़` `फ़` | `q` `kh` `gh` `z` `r` `rh` `f` | a letter with a dot (nukta), typed as one character or as two |
//! | `फरीदाबाद` | `faridabad` | the plain `फ` is `f` too in the north: in the sample below it stands for `f` eleven times in twelve |
//! | `लक्ष्मी` `ज्ञान` | `lakshmi` `gyan` | `ksh`; `jn` is `gy` (Hindi, Bengali, Punjabi, Odia), `gn` (Gujarati, Telugu), `jn` (Kannada, Malayalam, Sanskrit), `dny` (Marathi) |
//! | `संजय` `मुंबई` `चाँद` | `sanjay` `mumbai` `chand` | the nasal sign is `n`, and `m` before `p ph b bh m` |
//! | `सिंह` | `singh` | the nasal sign before `h` is `ng` in Devanagari. India's most common surname is written so. Marathi and Gujarati write `sinh` |
//! | `स्वामी` `तिवारी` `विजय` | `swami` `tiwari` `vijay` | `व` is `w` after another consonant, and in Hindi and Punjabi before `a` inside a word. Elsewhere it is `v` |
//! | `राव` `गाँव` | `rao` `gaon` | `av` at the end of a word after a long `a` |
//! | `भाटिया` `प्रिया` | `bhatia` `priya` | `iya` is `ia`, but not in the first syllable and not after `pr` |
//! | `जयपुर` | `jaipur` | `ay` is `ai` in the first syllable, before a consonant |
//! | `विठ्ठल` `वर्द्धन` | `vitthal` `vardhan` | a doubled `th` is `tth`, and a consonant that is doubled after `r` is written once |
//!
//! # The vowel that is not written
//!
//! | Script | At the end of a word | Inside a word |
//! | --- | --- | --- |
//! | Devanagari, Gujarati, Gurmukhi | silent: `राम` `ram`. Spoken after two consonants of which the last is `y r l v n m`: `कृष्ण` `krishna`, `मिश्र` `mishra`. Spoken in a word of one consonant, and in `iya`: `प्रिय` `priya` | silent between a vowel and a consonant that has a spoken vowel: `कमला` `kamla`, `कानपुर` `kanpur` |
//! | Bengali | silent: `ঠাকুর` `thakur`. Spoken after any two consonants: `দত্ত` `datta`, but not in the ending `ganj` | as in Devanagari: `সরকার` `sarkar` |
//! | Oriya | as in Bengali | always spoken: `ଗଜପତି` `gajapati` |
//! | Tamil, Telugu, Kannada, Malayalam | always spoken. These scripts write a final consonant with a virama or with a letter of its own: `ராமன்` `raman` | always spoken |
//!
//! The rule for the end of a word is in the report of the United Nations
//! (section Hindi, note 1): "the vowel अ (a) should always be romanized
//! except when it ends a name". The rule inside a word is the one of the
//! Hindi grammars, "ə → ∅ / VC_CV": the vowel is silent between a vowel and
//! a consonant that has a vowel. It is applied from the end of the word, so
//! `अमरनाथ` is `amarnath` and not `amranath`. The source is M. Choudhury,
//! A. Basu, S. Sarkar, *A Diachronic Approach for Schwa Deletion in Indo
//! Aryan Languages*, ACL SIGPHON 2004, as given in *Schwa deletion in
//! Indo-Aryan languages* (Wikipedia,
//! <https://en.wikipedia.org/wiki/Schwa_deletion_in_Indo-Aryan_languages>),
//! which also gives the Bengali rule and says that Odia keeps the vowel.
//! Three things stop the rule, each measured on the sample below:
//!
//! - The vowel stays after two consonants (`अर्चना` `archana`) and after a
//!   nasal sign on a short vowel (`अंजना` `anjana`).
//! - `pr` starts a syllable, so the vowel before it is silent: `रामप्रसाद`
//!   `ramprasad`.
//! - The ending `nagar` of town names is read as a word of its own:
//!   `रामनगर` `ramnagar`. It is the only word the reader knows.
//!
//! Gurmukhi does not join consonants, so the same rule decides every pair:
//! `ਗੁਰਪ੍ਰੀਤ` is `gurprit`. Its names are mostly a short word and a longer
//! one, so where a word ends in three consonants without signs, those are
//! read as a word of their own: `ਹਰਭਜਨ` is `harbhajan`.
//!
//! # The rules of each script
//!
//! | Script | Written | Latin | Rule |
//! | --- | --- | --- | --- |
//! | Bengali | `যমুনা` `সত্য` | `jamuna` `satya` | `য` is `j`, and `y` under another consonant. `য়` is `y` |
//! | Bengali | `বাংলা` `বিশ্বাস` | `bangla` `bishwas` | the nasal sign is `ng`; `ব` under another consonant is `w` |
//! | Bengali | `বিজয়` `নোয়াখালী` | `bijoy` `noakhali` | `oy` at the end of a word; no `y` between `o` or `u` and `a` |
//! | Gurmukhi | `ਗਿੱਲ` `ਸਿੱਖ` | `gill` `sikh` | the addak doubles the next consonant, if that is one letter in Latin |
//! | Gurmukhi | `ਸਿੰਘ` `ਜੰਮੂ` | `singh` `jammu` | the tippi and the bindi are `n`, and `m` before `p b m` |
//! | Gurmukhi | `ਰਾਜਿੰਦਰ` | `rajinder` | the ending `inder` |
//! | Gurmukhi | `ਫ਼ਤਹਿਗੜ੍ਹ` `ਮਹਿਤਾ` | `fatehgarh` `mehta` | a short `i` written on `h`, or before `h`, is an `e` before the `h` |
//! | Oriya | `ଓଡ଼ିଶା` `ଯାଜପୁର` | `odisha` `jajapur` | `ଡ଼` is `d`, as in the name of the state since 2011; `ଯ` is `j` |
//! | Tamil | `தங்கம்` `அன்பு` `பாண்டியன்` | `tangam` `anbu` `pandiyan` | `k t p` and the retroflex `t` are `g d b d` after their nasal. One Tamil letter stands for both sounds |
//! | Tamil | `நாடு` `முத்து` `செல்வம்` | `nadu` `muthu` `selvam` | the retroflex `t` is `d` between vowels; the dental one is `th`, and `t` at the start of a word; `ச` is `s` |
//! | Tamil | `முருகன்` `சிவகுமார்` `மகேஷ்` | `murugan` `sivakumar` `mahesh` | `k` is `g` between vowels. It stays `k` in Krishnan, Kumar, and Sekar, and is `h` in Maha, Mahe, and Mohan |
//! | Tamil | `வெற்றி` `மன்றம்` | `vetri` `mandram` | `ற்ற` is `tr` and `ன்ற` is `ndr` |
//! | Tamil | `ராஜேந்திரன்` `கிருஷ்ணன்` | `rajendran` `krishnan` | Tamil writes a vowel into `ndr` and `kr`. It is left out in these two |
//! | Telugu, Kannada | `పార్వతీపురం` `రెడ్డి` | `parvathipuram` `reddy` | the dental `t` is `th` between vowels and after `r`; the name Reddy |
//! | Telugu, Kannada | `రోశయ్య` `రావు` | `rosaiah` `rao` | the endings `aiah` and Rao |
//! | Telugu, Malayalam | `విశాఖపట్నం` | `visakhapatnam` | `శ` is `s` |
//! | South | `నరసింహ` `ఖమ్మం` | `narasimha` `khammam` | the nasal sign is `m`, and `n` before a stop |
//! | Malayalam | `തിരുവനന്തപുരം` `ആലപ്പുഴ` | `thiruvananthapuram` `alappuzha` | `th` for the dental `t`, `zh` for `ഴ`, as the State of Kerala writes (UN report, section Malayalam) |
//! | Malayalam | `ഇടുക്കി` `കൊച്ചി` | `idukki` `kochi` | a single retroflex `t` is `d` after a vowel; a doubled `ch` or `th` is written once |
//!
//! Sanskrit (the locale `sa`) keeps every vowel and writes `v`, `jn`, and
//! `m` for the nasal sign: `राम` is `rama` and `सिंह` is `simha`.
//!
//! # Order of the characters
//!
//! Some vowel signs are drawn before their consonant, as in `कि`. Unicode
//! stores every sign after its consonant, in the order of speech, and the
//! sign is moved only when it is drawn (The Unicode Standard, chapter 12,
//! section 12.1, "Rendering Devanagari"). So nothing is moved here: the
//! test data has such signs in five scripts. A vowel in two parts, such as
//! the Tamil `o`, is read whether it is one character or two.
//!
//! # Measured
//!
//! `tests/data/measured-indic.tsv` holds 2108 names of districts and members
//! of parliament in ten languages, with their spelling in English.
//! `tests/measure.rs` compares. The reader spells 71 in 100 as the bearer or
//! the government does, against 23 for the tables alone. The numbers for
//! each language are in that test.
//!
//! # How the reader is made quick
//!
//! - What a character is, on its own, is worked out when the crate is
//!   compiled: its kind, its Latin letters, and the rule that spells it
//!   are in one table, [`TABLE`]. The reader looks a character up there
//!   each time it meets it.
//! - The text is read as bytes. Every character of the nine blocks is
//!   three bytes long, so the table is reached from two of them, forwards
//!   and backwards.
//! - A consonant looks at its neighbours only where a rule asks: [`Site`]
//!   finds out what stands before it, and where the word ends, on the
//!   first question. Most consonants are spelled without either.
//! - The letters after a consonant are read once, and handed from rule to
//!   rule ([`Unit`]).
//!
//! # What the reader does not do
//!
//! - It does not know words. A vowel inside a word is silent or spoken by
//!   the shape of the word alone, and that is wrong for about one name in
//!   ten that the rule touches: `गुजरात` is read `gujrat`, and `भारतीय` is
//!   `bhartiya`, as the Hindi words are spoken, where English writes
//!   Gujarat and Bharatiya.
//! - It does not write long vowels double. `दीपक` is `dipak`, as Hunterian
//!   has it, and many people write Deepak.
//! - It cannot tell the sounds that one Tamil letter stands for where no
//!   rule decides: `மதுரை` is `mathurai`, not Madurai, and `கணேசன்` is
//!   `kanesan`, not Ganesan. A name from Sanskrit keeps the sound it had
//!   there, and the Tamil letters do not show it.
//! - It does not restore the letters of another language. `ज` without a dot
//!   is `j` also where an Urdu name has `z`, and the Bengali vowel that is
//!   spoken `o` is written `a`, except in `oy`.
//! - It does not give an English name: `কলকাতা` is `kalkata`, and `ಮೈಸೂರು`
//!   is `maisuru`.
//! - Digits, the danda, and other punctuation are left to the tables. So are
//!   Sinhala and the other scripts of the region.

use super::Spelled;
use super::Word;
use crate::engine::context::Shape;
use core::cell::Cell;

/// Packs a short ASCII literal into a [`Word`] at compile time.
macro_rules! word {
    ($text:literal) => {
        const {
            assert!(Word::fits($text));
            Word::of($text)
        }
    };
}

/// An optional [`Word`] packed into eight bytes, with bit 63 marking `Some`.
///
/// Storing this in [`Entry`] instead of `Option<&'static str>` shrinks each
/// table entry from 24 bytes to 16 bytes (saving ~9 KB across the nine script
/// blocks) and avoids string-slice loads when building a [`super::Spelling`].
#[derive(Clone, Copy, Debug)]
struct OptionalWord(u64);

impl OptionalWord {
    /// No spelling.
    const NONE: Self = Self(0);

    /// Packs `text` into `Some(Word)`, checking at compile time that it fits.
    const fn some(text: &str) -> Self {
        assert!(Word::fits(text));
        let (bits, count) = Word::of(text).parts();
        Self(bits | ((count as u64) << 56) | (1_u64 << 63))
    }

    /// Converts an `Option<&str>` into an [`OptionalWord`] at compile time.
    const fn of(text: Option<&str>) -> Self {
        match text {
            Some(text) => Self::some(text),
            None => Self::NONE,
        }
    }

    /// Extracts the packed [`Word`], or `None` when absent.
    const fn get(self) -> Option<Word> {
        if self.0 & (1_u64 << 63) == 0 {
            return None;
        }
        let bits = self.0 & 0x00ff_ffff_ffff_ffff;
        let count = ((self.0 >> 56) & 0x7f) as usize;
        Some(Word::from_parts(bits, count))
    }
}

/// Whose habits the reader follows where the languages of one script
/// differ. A profile chooses one by its locale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Usage {
    /// The main language of each script: Hindi for Devanagari. This is the
    /// neutral profile.
    Common,
    /// Marathi, in Devanagari: `ज्ञ` is `dny` and `सिंह` is `sinh`.
    Marathi,
    /// Sanskrit, in any of the scripts: every vowel is spoken, and the
    /// letters are those of the scholars without their marks.
    Sanskrit,
}

/// One of the nine scripts that share a layout.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Script {
    /// Hindi, Marathi, Nepali, Sanskrit, and many more. U+0900.
    Devanagari,
    /// Bengali and Assamese. U+0980.
    Bengali,
    /// Punjabi. U+0A00.
    Gurmukhi,
    /// U+0A80.
    Gujarati,
    /// Odia. Unicode keeps the older name of the script. U+0B00.
    Oriya,
    /// U+0B80.
    Tamil,
    /// U+0C00.
    Telugu,
    /// U+0C80.
    Kannada,
    /// U+0D00.
    Malayalam,
}

// The place of each letter and sign in its block. The nine blocks descend
// from one standard of India (ISCII), so a letter has the same place in
// each of them.

/// The chandrabindu, a sign that makes a vowel nasal.
const CANDRABINDU: u8 = 0x01;
/// The anusvara, the sign of a nasal sound before a consonant. In Gurmukhi it is the bindi.
const ANUSVARA: u8 = 0x02;
/// The letter `ka`.
const KA: u8 = 0x15;
/// The letter `kha`.
const KHA: u8 = 0x16;
/// The letter `ga`.
const GA: u8 = 0x17;
/// The letter `gha`.
const GHA: u8 = 0x18;
/// The nasal of `ka` and `ga`.
const NGA: u8 = 0x19;
/// The letter `ca`, which is spoken and written `cha`.
const CA: u8 = 0x1a;
/// The letter `cha`, which is written `chha`.
const CHA: u8 = 0x1b;
/// The letter `ja`.
const JA: u8 = 0x1c;
/// The letter `jha`.
const JHA: u8 = 0x1d;
/// The nasal of `ca` and `ja`.
const NYA: u8 = 0x1e;
/// The `ta` of the hard palate (retroflex).
const TTA: u8 = 0x1f;
/// The `tha` of the hard palate.
const TTHA: u8 = 0x20;
/// The `da` of the hard palate.
const DDA: u8 = 0x21;
/// The `dha` of the hard palate.
const DDHA: u8 = 0x22;
/// The `na` of the hard palate.
const NNA: u8 = 0x23;
/// The `ta` of the teeth (dental).
const TA: u8 = 0x24;
/// The `tha` of the teeth.
const THA: u8 = 0x25;
/// The `da` of the teeth.
const DA: u8 = 0x26;
/// The `dha` of the teeth.
const DHA: u8 = 0x27;
/// The `na` of the teeth.
const NA: u8 = 0x28;
/// A third `na`, of Tamil and Malayalam.
const NNNA: u8 = 0x29;
/// The letter `pa`.
const PA: u8 = 0x2a;
/// The letter `pha`.
const PHA: u8 = 0x2b;
/// The letter `ba`.
const BA: u8 = 0x2c;
/// The letter `bha`.
const BHA: u8 = 0x2d;
/// The letter `ma`.
const MA: u8 = 0x2e;
/// The letter `ya`.
const YA: u8 = 0x2f;
/// The letter `ra`.
const RA: u8 = 0x30;
/// A second `ra`, of the south.
const RRA: u8 = 0x31;
/// The letter `la`.
const LA: u8 = 0x32;
/// The `la` of the hard palate.
const LLA: u8 = 0x33;
/// A third `la`, of Tamil and Malayalam, which Kerala writes `zh`.
const LLLA: u8 = 0x34;
/// The letter `va`.
const VA: u8 = 0x35;
/// The `sha` of the palate.
const SHA: u8 = 0x36;
/// The `sha` of the hard palate.
const SSA: u8 = 0x37;
/// The letter `sa`.
const SA: u8 = 0x38;
/// The letter `ha`.
const HA: u8 = 0x39;
/// The nukta, a dot below a consonant that makes another letter of it.
const NUKTA: u8 = 0x3c;
/// The sign of the long `a`.
const SIGN_AA: u8 = 0x3e;
/// The sign of the short `i`.
const SIGN_I: u8 = 0x3f;
/// The sign of the long `i`.
const SIGN_II: u8 = 0x40;
/// The sign of the short `u`.
const SIGN_U: u8 = 0x41;
/// The sign of the long `u`.
const SIGN_UU: u8 = 0x42;
/// The sign of the short `e` of the south.
const SIGN_SHORT_E: u8 = 0x46;
/// The sign of `e`.
const SIGN_E: u8 = 0x47;
/// The sign of `o`.
const SIGN_O: u8 = 0x4b;
/// A mark that makes the vowel before it long, in Telugu and Kannada.
const LENGTH: u8 = 0x55;
/// The second part of the vowel `ai`.
const AI_LENGTH: u8 = 0x56;
/// The second part of the vowel `au`.
const AU_LENGTH: u8 = 0x57;
/// `ka` with a dot: `qa`.
const QA: u8 = 0x58;
/// `kha` with a dot.
const KHHA: u8 = 0x59;
/// `ga` with a dot.
const GHHA: u8 = 0x5a;
/// `ja` with a dot: `za`.
const ZA: u8 = 0x5b;
/// `dda` with a dot, a quick `r`.
const FLAP: u8 = 0x5c;
/// `ddha` with a dot.
const FLAP_HA: u8 = 0x5d;
/// `pha` with a dot: `fa`.
const FA: u8 = 0x5e;
/// `ya` with a dot, the `y` of Bengali and Odia.
const YYA: u8 = 0x5f;
/// The tippi of Gurmukhi, a nasal sign after a short vowel.
const TIPPI: u8 = 0x70;

/// Whether the reader knows the character at `offset` of `script`: its
/// letters and signs. Digits and punctuation are not among them.
const fn known(script: Script, offset: u8) -> bool {
    matches!(
        (script, offset),
        (_, 0..=0x63)
            | (Script::Devanagari, 0x72..=0x7f)
            | (Script::Bengali, 0x70 | 0x71)
            | (Script::Gurmukhi, 0x70..=0x75)
            | (Script::Gujarati, 0x79)
            | (Script::Oriya, 0x71)
            | (Script::Malayalam, 0x7a..=0x7f)
    )
}

/// What a character does in a word.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    /// A consonant letter. It carries the vowel `a` unless a sign says
    /// otherwise.
    Consonant,
    /// A vowel letter, which stands where no consonant carries the vowel.
    Vowel,
    /// A vowel sign, which replaces the `a` of the consonant before it.
    Sign,
    /// The sign that removes the vowel of the consonant before it.
    Virama,
    /// The dot that makes another letter of a consonant.
    Nukta,
    /// A sign for a nasal sound: anusvara, chandrabindu, and the tippi and
    /// bindi of Gurmukhi.
    Nasal,
    /// The visarga, a breath after the vowel.
    Visarga,
    /// The addak of Gurmukhi, which doubles the consonant after it.
    Doubler,
    /// The Tamil aytham, which turns `pa` into `fa`.
    Aytham,
    /// A consonant of Malayalam in the form that has no vowel (a chillu).
    Chillu,
    /// Any other character of the script: it belongs to a word, and the
    /// tables spell it.
    Other,
}

/// What the character at `offset` of `script` does in a word.
const fn kind(script: Script, offset: u8) -> Kind {
    use Script::{
        Bengali, Devanagari, Gujarati, Gurmukhi, Kannada, Malayalam, Oriya, Tamil, Telugu,
    };
    match (script, offset) {
        (Malayalam, 0x3a) => Kind::Consonant,
        (Malayalam, 0x3b | 0x3c) => Kind::Virama,
        (Malayalam, 0x7a..=0x7f) => Kind::Chillu,
        (Tamil, 0x03) => Kind::Aytham,
        (Tamil, CANDRABINDU) => Kind::Other,
        (Gurmukhi, TIPPI) => Kind::Nasal,
        (Gurmukhi, 0x71) => Kind::Doubler,
        (_, CANDRABINDU | ANUSVARA) => Kind::Nasal,
        (_, 0x03) => Kind::Visarga,
        (Devanagari, 0x04 | 0x72..=0x77) | (_, 0x05..=0x14 | 0x60 | 0x61) => Kind::Vowel,
        (_, KA..=HA) => Kind::Consonant,
        (Devanagari | Bengali | Gurmukhi | Gujarati | Oriya | Telugu | Kannada, NUKTA) => {
            Kind::Nukta
        }
        (Devanagari, 0x3a | 0x3b | 0x4e | 0x4f | 0x55..=0x57) => Kind::Sign,
        (_, SIGN_AA..=0x4c | 0x62 | 0x63) => Kind::Sign,
        (_, 0x4d) => Kind::Virama,
        (Bengali | Tamil | Malayalam, AU_LENGTH) => Kind::Sign,
        (Oriya, AI_LENGTH | AU_LENGTH) => Kind::Sign,
        (Telugu | Kannada, LENGTH | AI_LENGTH) => Kind::Sign,
        (Devanagari, QA..=YYA | 0x78..=0x7c | 0x7e | 0x7f) => Kind::Consonant,
        (Bengali | Oriya, FLAP | FLAP_HA | YYA) => Kind::Consonant,
        (Bengali, 0x70 | 0x71) => Kind::Consonant,
        (Gurmukhi, KHHA..=FLAP | FA) => Kind::Consonant,
        (Gujarati, 0x79) => Kind::Consonant,
        (Oriya, 0x71) => Kind::Consonant,
        (Telugu, 0x58..=0x5a) => Kind::Consonant,
        (Kannada, 0x5e) => Kind::Consonant,
        _ => Kind::Other,
    }
}

/// The place of the letter that `offset` becomes under a dot (nukta). A
/// letter that takes no dot stays as it is.
const fn dotted(script: Script, offset: u8) -> u8 {
    use Script::{Bengali, Devanagari, Gurmukhi, Oriya};
    match (script, offset) {
        (Devanagari, KA) => QA,
        (Devanagari | Gurmukhi, KHA) => KHHA,
        (Devanagari | Gurmukhi, GA) => GHHA,
        (Devanagari | Gurmukhi, JA) => ZA,
        (Devanagari | Bengali | Oriya, DDA) => FLAP,
        (Devanagari | Bengali | Oriya, DDHA) => FLAP_HA,
        (Devanagari | Gurmukhi, PHA) => FA,
        (Devanagari | Bengali, YA) => YYA,
        (Gurmukhi, SA) => SHA,
        (Gurmukhi, LA) => LLA,
        _ => offset,
    }
}

/// What the reader needs to know about a vowel that stands before a
/// consonant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Quality {
    /// `a` or `aa`.
    Open,
    /// The sign of the short `i`.
    ShortI,
    /// Another `i` or `ii`.
    High,
    /// `u`, `uu`, or `o`.
    Round,
    /// Any other vowel.
    Other,
}

/// What the reader needs to know about the vowel letter or vowel sign at
/// `offset`.
const fn quality(script: Script, offset: u8) -> Quality {
    match (kind(script, offset), offset) {
        (Kind::Sign, SIGN_AA) | (Kind::Vowel, 0x05 | 0x06) => Quality::Open,
        (Kind::Sign, SIGN_I) => Quality::ShortI,
        (Kind::Sign, SIGN_II) | (Kind::Vowel, 0x07 | 0x08) => Quality::High,
        (Kind::Sign, SIGN_U | SIGN_UU | 0x4a | SIGN_O)
        | (Kind::Vowel, 0x09 | 0x0a | 0x12 | 0x13) => Quality::Round,
        _ => Quality::Other,
    }
}

/// Whether `script` has a consonant at `offset`, between `ka` and `ha`.
/// The blocks leave a place empty where a script lacks the letter.
const fn assigned(script: Script, offset: u8) -> bool {
    use Script::{
        Bengali, Devanagari, Gujarati, Gurmukhi, Kannada, Malayalam, Oriya, Tamil, Telugu,
    };
    match script {
        Devanagari | Malayalam => true,
        Bengali => !matches!(offset, NNNA | RRA | LLA | LLLA | VA),
        Gurmukhi => !matches!(offset, NNNA | RRA | LLLA | SSA),
        Gujarati | Oriya => !matches!(offset, NNNA | RRA | LLLA),
        Tamil => matches!(
            offset,
            KA | NGA | CA | JA | NYA | TTA | NNA | TA | NA | NNNA | PA | MA | YA..=HA
        ),
        Telugu => offset != NNNA,
        Kannada => !matches!(offset, NNNA | LLLA),
    }
}

/// The Latin letters of the consonant at `offset`, without its vowel, where
/// no neighbour changes them. `None` is a place with no consonant in this
/// script. The letters that a neighbour changes are named in [`turn`], and
/// [`sound`] has their rules.
const fn plain(script: Script, offset: u8) -> Option<&'static str> {
    use Script::{
        Bengali, Devanagari, Gujarati, Gurmukhi, Kannada, Malayalam, Oriya, Tamil, Telugu,
    };
    Some(match (script, offset) {
        // Tamil has one letter for the sounds that the other scripts
        // write with four or five. These are the sounds between vowels.
        (Tamil, CA) => "s",
        (Tamil, TA) => "th",
        (Tamil, LLLA) => "l",
        (Tamil, NYA) => "gn",
        (Malayalam, LLLA) => "zh",
        (Malayalam, TA) => "th",
        (Malayalam, 0x3a) => "t",
        (Malayalam, NYA) => "nj",
        (Oriya, 0x71) | (Bengali, 0x71) => "w",
        (Bengali, 0x70) => "r",
        // The letter that is `y` elsewhere is `j` in Bengali and Oriya.
        (Bengali | Oriya, YA) => "j",
        (Telugu | Malayalam | Tamil, SHA) => "s",
        (Telugu, 0x58) => "ts",
        (Telugu, 0x59) => "z",
        (Telugu, 0x5a) => "r",
        (Kannada, 0x5e) => "l",
        (Gujarati, 0x79) => "zh",
        (Devanagari, 0x78) => "d",
        (Devanagari, 0x79) => "zh",
        (Devanagari, 0x7a) => "y",
        (Devanagari, 0x7b) => "g",
        (Devanagari, 0x7c) => "j",
        (Devanagari, 0x7e) => "d",
        (Devanagari, 0x7f) => "b",
        (Devanagari, QA) => "q",
        (Devanagari | Gurmukhi, KHHA) => "kh",
        (Devanagari | Gurmukhi, GHHA) => "gh",
        (Devanagari | Gurmukhi, ZA) => "z",
        // Odisha writes its own name with a `d` for this letter.
        (Oriya, FLAP) => "d",
        (Oriya, FLAP_HA) => "dh",
        (Devanagari | Bengali | Gurmukhi, FLAP) => "r",
        (Devanagari | Bengali, FLAP_HA) => "rh",
        (Devanagari | Gurmukhi, FA) => "f",
        (Devanagari | Bengali | Oriya, YYA) => "y",
        (_, KA..=HA) if !assigned(script, offset) => return None,
        (_, KA) => "k",
        (_, KHA) => "kh",
        (_, GA) => "g",
        (_, GHA) => "gh",
        (_, NGA) => "ng",
        (_, CA) => "ch",
        (_, CHA) => "chh",
        (_, JA) => "j",
        (_, JHA) => "jh",
        (_, NYA) => "ny",
        (_, TTA | TA) => "t",
        (_, TTHA | THA) => "th",
        (_, DDA | DA) => "d",
        (_, DDHA | DHA) => "dh",
        (_, NNA | NA | NNNA) => "n",
        (_, PA) => "p",
        (_, PHA) => "ph",
        (_, BA) => "b",
        (_, BHA) => "bh",
        (_, MA) => "m",
        (_, YA) => "y",
        (_, RA | RRA) => "r",
        (_, LA | LLA | LLLA) => "l",
        (_, VA) => "v",
        (_, SHA | SSA) => "sh",
        (_, SA) => "s",
        (_, HA) => "h",
        _ => return None,
    })
}

/// A rule of [`sound`]: how the neighbours of a consonant change its Latin
/// letters. [`turn`] names the rule of each consonant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Turn {
    /// No neighbour changes the letters.
    Plain,
    /// Tamil `ka` is `g` after its nasal.
    TamilKa,
    /// Tamil `ca` is `s`, `j` after its nasal, and `ch` where it is
    /// doubled or joined to another consonant.
    TamilCa,
    /// The Tamil `ta` of the hard palate is `d` after its nasal and
    /// between vowels.
    TamilTta,
    /// The Tamil `ta` of the teeth is `th`, `t` at the start of a word,
    /// and `d` in `ndr`.
    TamilTa,
    /// Tamil `pa` is `b` after a nasal.
    TamilPa,
    /// The second `ra` of Tamil and Malayalam is `t` where it is doubled,
    /// and Tamil writes `ndr` with it.
    Rra,
    /// A doubled `ca` of Malayalam is written once.
    MalayalamCa,
    /// A doubled `ta` of Malayalam is written once.
    MalayalamTa,
    /// The Malayalam `ta` of the hard palate is `d` after its nasal and
    /// after a vowel.
    MalayalamTta,
    /// Malayalam `pa` is `b` after `ma`.
    MalayalamPa,
    /// The nasal of `ka` and `ga` is `n` before them.
    Nga,
    /// The nasal of `ca` and `ja`, which is also the second letter of
    /// `jna`.
    Nya,
    /// `ja` as the first letter of `jna`.
    Ja,
    /// `va` is `w` after another consonant and, in Hindi and Punjabi,
    /// before `a` inside a word. It is `o` in Rao and in `gaon`.
    Va,
    /// Bengali `ba` is `w` under another consonant.
    BengaliBa,
    /// The `ya` of Bengali and Oriya is `j`, and `y` only under another
    /// consonant.
    EasternYa,
    /// The `ya` of Telugu and Kannada in the ending `-aiah`.
    SouthernYa,
    /// The `ta` of the teeth is `th` between vowels and after `r`, in
    /// Telugu and Kannada.
    SouthernTa,
    /// Kannada `sha` is `s` before `r`.
    KannadaSha,
    /// `pha` is `f` in the scripts of the north, except in Sanskrit.
    NorthernPha,
    /// A doubled consonant with a breath is written `tth`, not `thth`.
    Aspirate,
}

/// The rule of [`sound`] for the consonant at `offset` of `script`.
const fn turn(script: Script, offset: u8) -> Turn {
    use Script::{
        Bengali, Devanagari, Gujarati, Gurmukhi, Kannada, Malayalam, Oriya, Tamil, Telugu,
    };
    match (script, offset) {
        (Tamil, KA) => Turn::TamilKa,
        (Tamil, CA) => Turn::TamilCa,
        (Tamil, TTA) => Turn::TamilTta,
        (Tamil, TA) => Turn::TamilTa,
        (Tamil, PA) => Turn::TamilPa,
        (Tamil | Malayalam, RRA) => Turn::Rra,
        (Malayalam, CA) => Turn::MalayalamCa,
        (Malayalam, TA) => Turn::MalayalamTa,
        (Malayalam, TTA) => Turn::MalayalamTta,
        (Malayalam, PA) => Turn::MalayalamPa,
        (_, NGA) => Turn::Nga,
        (_, NYA) => Turn::Nya,
        (_, JA) => Turn::Ja,
        (Devanagari | Gurmukhi | Gujarati | Tamil | Telugu | Kannada | Malayalam, VA) => Turn::Va,
        (Bengali, BA) => Turn::BengaliBa,
        (Bengali | Oriya, YA) => Turn::EasternYa,
        (Telugu | Kannada, YA) => Turn::SouthernYa,
        (Telugu | Kannada, TA) => Turn::SouthernTa,
        (Kannada, SHA) => Turn::KannadaSha,
        (Devanagari | Bengali | Gurmukhi | Gujarati, PHA) => Turn::NorthernPha,
        (_, KHA | GHA | JHA | TTHA | DDHA | THA | DHA | PHA | BHA) => Turn::Aspirate,
        _ => Turn::Plain,
    }
}

/// The Latin letters of the vowel letter at `offset`. `None` is a place
/// with no vowel letter in this script.
const fn vowel(script: Script, offset: u8) -> Option<&'static str> {
    use Script::{Bengali, Devanagari, Gujarati, Gurmukhi, Oriya, Tamil};
    let found = match (script, offset) {
        (Devanagari, _) => true,
        (_, 0x05..=0x0a | 0x0f | 0x10 | 0x13 | 0x14) => true,
        (Gurmukhi, _) => false,
        (Tamil, 0x0e | 0x12) => true,
        (Tamil, _) => false,
        (Gujarati, 0x0b | 0x0c | 0x0d | 0x11 | 0x60 | 0x61) => true,
        (Bengali | Oriya, 0x0b | 0x0c | 0x60 | 0x61) => true,
        (Bengali | Oriya | Gujarati, _) => false,
        (_, 0x0b | 0x0c | 0x0e | 0x12 | 0x60 | 0x61) => true,
        _ => false,
    };
    if !found {
        return None;
    }
    Some(match offset {
        0x04..=0x06 | 0x72 | 0x75 => "a",
        0x07 | 0x08 => "i",
        0x09 | 0x0a | 0x76 | 0x77 => "u",
        0x0b | 0x60 => "ri",
        0x0c | 0x61 => "l",
        0x0d..=0x0f => "e",
        0x10 => "ai",
        0x11..=0x13 | 0x73 | 0x74 => "o",
        0x14 => "au",
        _ => return None,
    })
}

/// The Latin letters of the vowel sign at `offset`.
const fn sign(script: Script, offset: u8) -> &'static str {
    match (script, offset) {
        (Script::Devanagari, 0x3a | 0x3b) => "o",
        (Script::Devanagari, 0x4e | LENGTH) => "e",
        (Script::Devanagari, 0x4f) => "a",
        (Script::Devanagari, AI_LENGTH | AU_LENGTH) => "u",
        (_, SIGN_AA) => "a",
        (_, SIGN_I | SIGN_II | AI_LENGTH) => "i",
        (_, SIGN_U | SIGN_UU | AU_LENGTH) => "u",
        (_, 0x43 | 0x44) => "ri",
        (_, 0x45..=SIGN_E) => "e",
        (_, 0x48) => "ai",
        (_, 0x49..=SIGN_O) => "o",
        (_, 0x4c) => "au",
        (_, 0x62 | 0x63) => "l",
        _ => "",
    }
}

/// What the reader knows about one character without looking at its
/// neighbours. [`TABLE`] holds one for each character.
#[derive(Clone, Copy, Debug)]
struct Entry {
    /// The script of the character.
    script: Script,
    /// Its place in the block.
    offset: u8,
    /// What it does in a word.
    kind: Kind,
    /// The place of the letter that it becomes under a dot.
    dotted: u8,
    /// What kind of vowel it is, for a vowel letter and a vowel sign.
    quality: Quality,
    /// The rule of [`sound`] that spells it, for a consonant.
    turn: Turn,
    /// Its Latin letters where no neighbour changes them: the consonant
    /// without its vowel, the vowel letter, or the vowel sign. `None` is a
    /// character that is spelled by another rule or by the tables.
    latin: OptionalWord,
}

/// The entry of the character at `offset` of `script`. `None` is a
/// character that the reader does not know: a digit or punctuation.
const fn entry(script: Script, offset: u8) -> Option<Entry> {
    if !known(script, offset) {
        return None;
    }
    let kind = kind(script, offset);
    Some(Entry {
        script,
        offset,
        kind,
        dotted: dotted(script, offset),
        quality: quality(script, offset),
        turn: turn(script, offset),
        latin: match kind {
            Kind::Consonant => OptionalWord::of(plain(script, offset)),
            Kind::Vowel => OptionalWord::of(vowel(script, offset)),
            Kind::Sign => OptionalWord::some(sign(script, offset)),
            _ => OptionalWord::NONE,
        },
    })
}

/// The entries of one block, in the order of its 128 places. The places
/// are written out because the lints of the crate forbid `table[place]`,
/// also where it is computed at compile time, and a `const fn` of Rust
/// 1.81 has no other way to fill an array in a loop.
macro_rules! block {
    ($script:expr; $($offset:literal)*) => { [$(entry($script, $offset)),*] };
    ($script:expr) => {
        block!($script;
            0x00 0x01 0x02 0x03 0x04 0x05 0x06 0x07 0x08 0x09 0x0a 0x0b 0x0c 0x0d 0x0e 0x0f
            0x10 0x11 0x12 0x13 0x14 0x15 0x16 0x17 0x18 0x19 0x1a 0x1b 0x1c 0x1d 0x1e 0x1f
            0x20 0x21 0x22 0x23 0x24 0x25 0x26 0x27 0x28 0x29 0x2a 0x2b 0x2c 0x2d 0x2e 0x2f
            0x30 0x31 0x32 0x33 0x34 0x35 0x36 0x37 0x38 0x39 0x3a 0x3b 0x3c 0x3d 0x3e 0x3f
            0x40 0x41 0x42 0x43 0x44 0x45 0x46 0x47 0x48 0x49 0x4a 0x4b 0x4c 0x4d 0x4e 0x4f
            0x50 0x51 0x52 0x53 0x54 0x55 0x56 0x57 0x58 0x59 0x5a 0x5b 0x5c 0x5d 0x5e 0x5f
            0x60 0x61 0x62 0x63 0x64 0x65 0x66 0x67 0x68 0x69 0x6a 0x6b 0x6c 0x6d 0x6e 0x6f
            0x70 0x71 0x72 0x73 0x74 0x75 0x76 0x77 0x78 0x79 0x7a 0x7b 0x7c 0x7d 0x7e 0x7f)
    };
}

/// One entry for each character of the nine blocks, in the order of
/// Unicode: U+0900 to U+0D7F.
///
/// The reader asks what a character is several times for each letter it
/// reads: for the letter, for those after it, and for those before it. The
/// rules above answer with a long list of patterns, which is slow to walk
/// through. So the compiler works the rules out once for every character,
/// and the reader looks the answer up here. The rules stay the one place
/// where a letter is described.
static TABLE: [[Option<Entry>; 128]; 9] = [
    block!(Script::Devanagari),
    block!(Script::Bengali),
    block!(Script::Gurmukhi),
    block!(Script::Gujarati),
    block!(Script::Oriya),
    block!(Script::Tamil),
    block!(Script::Telugu),
    block!(Script::Kannada),
    block!(Script::Malayalam),
];

/// The entry of the character whose UTF-8 form is the byte `0xE0` and
/// these two bytes, if it is a letter or sign of the nine scripts.
///
/// Every character of the nine blocks is three bytes long, and the first
/// is `0xE0`. The second byte runs from `0xA4` and names a half of a block,
/// 64 characters. The low six bits of the third byte are the place in that
/// half. Any other second byte gives a block that the table does not have.
#[inline(always)]
fn decoded(second: u8, third: u8) -> Option<&'static Entry> {
    let half = second.wrapping_sub(0xa4);
    let offset = (half & 1) << 6 | (third & 0x3f);
    TABLE
        .get(usize::from(half >> 1))?
        .get(usize::from(offset))?
        .as_ref()
}

/// The entry of the letter of `script` at `offset`.
fn at(script: Script, offset: u8) -> Option<&'static Entry> {
    TABLE
        .get(script as usize)?
        .get(usize::from(offset))?
        .as_ref()
}

/// The letter or sign of `script` at the start of `text`, and the text
/// after it. The text is read as bytes, which is quicker than to decode
/// each character. All the look ahead of the reader comes through here.
#[inline(always)]
fn front(script: Script, text: &[u8]) -> Option<(&'static Entry, &[u8])> {
    let [0xe0, second, third, rest @ ..] = text else {
        return None;
    };
    let entry = decoded(*second, *third)?;
    (entry.script == script).then_some((entry, rest))
}

/// How many characters the reader looks back from a consonant to see what
/// stands before it: a sign, a virama, a dot, a letter, and a joiner or two
/// between them. The limit keeps the work for one character constant.
const REACH: usize = 8;

/// What a step back in the text finds.
#[derive(Clone, Copy, Debug)]
enum Found {
    /// A letter or sign of the script.
    Letter(&'static Entry),
    /// The start of the text, or a character that is not of the script:
    /// the word starts here.
    Edge,
    /// Nothing: the end of the reach.
    Far,
}

/// Walks back from the end of a text, over the letters and signs of one
/// script. It passes over joiners, and goes no further than its reach.
#[derive(Clone, Copy, Debug)]
struct Back<'text> {
    /// The script of the word.
    script: Script,
    /// The text that is still before the walker.
    text: &'text [u8],
    /// How many characters it may still pass, joiners among them.
    reach: usize,
}

impl<'text> Back<'text> {
    /// A walker that starts at the end of `text` and passes `reach`
    /// characters at most.
    fn new(script: Script, text: &'text [u8], reach: usize) -> Self {
        Self {
            script,
            text,
            reach,
        }
    }

    /// Steps back to the next character that is not a joiner.
    #[inline]
    fn step(&mut self) -> Found {
        while let Some(reach) = self.reach.checked_sub(1) {
            self.reach = reach;
            match self.text {
                // The joiners U+200C and U+200D.
                [rest @ .., 0xe2, 0x80, 0x8c | 0x8d] => self.text = rest,
                [rest @ .., 0xe0, second, third] => {
                    self.text = rest;
                    return match decoded(*second, *third) {
                        Some(entry) if entry.script == self.script => Found::Letter(entry),
                        _ => Found::Edge,
                    };
                }
                _ => return Found::Edge,
            }
        }
        Found::Far
    }

    /// Steps back to the next letter or sign of the script, if that is
    /// what comes next.
    #[inline]
    fn next(&mut self) -> Option<&'static Entry> {
        match self.step() {
            Found::Letter(entry) => Some(entry),
            Found::Edge | Found::Far => None,
        }
    }
}

/// `text` without a joiner at its start: the zero width joiner and
/// non-joiner, which join or separate two letters without being one.
#[inline]
fn after_joiner(text: &[u8]) -> &[u8] {
    match text {
        [0xe2, 0x80, 0x8c | 0x8d, rest @ ..] => rest,
        _ => text,
    }
}

/// The consonant letter of `script` at the start of `text`, before its dot
/// is read, and the text after the letter.
#[inline]
fn bare_letter(script: Script, text: &[u8]) -> Option<(&'static Entry, &[u8])> {
    front(script, text).filter(|(entry, _)| entry.kind == Kind::Consonant)
}

/// Reads the consonant of `script` at the start of `text`, with its dot.
/// Returns the entry of the letter and the text after it.
fn letter(script: Script, text: &[u8]) -> Option<(&'static Entry, &[u8])> {
    let (entry, rest) = bare_letter(script, text)?;
    match front(script, rest) {
        Some((dot, after)) if dot.kind == Kind::Nukta => {
            Some((at(script, entry.dotted).unwrap_or(entry), after))
        }
        _ => Some((entry, rest)),
    }
}

/// What follows a consonant.
#[derive(Clone, Copy, Debug)]
enum Ahead<'text> {
    /// A virama. The text is what follows it.
    Virama(&'text [u8]),
    /// A vowel sign. The text is what follows it.
    Sign(&'static Entry, &'text [u8]),
    /// A nasal sign or a visarga, which need a vowel to follow.
    Mark,
    /// A vowel letter.
    Vowel,
    /// Another consonant. Where it follows at once, this is its letter and
    /// the text after the letter, so that it is not read a second time.
    /// After a joiner it is `None`: the reader sees that a consonant
    /// follows, and looks no further.
    Consonant(Option<(&'static Entry, &'text [u8])>),
    /// Another character of the script.
    Other,
    /// The end of the word.
    End,
}

/// What the letter or sign `entry` is to the consonant before it. `after`
/// is the text after `entry`, and `direct` says that no joiner stands
/// between the two.
#[inline(always)]
fn follows<'text>(entry: &'static Entry, after: &'text [u8], direct: bool) -> Ahead<'text> {
    match entry.kind {
        Kind::Virama => Ahead::Virama(after_joiner(after)),
        Kind::Sign => Ahead::Sign(entry, after),
        Kind::Nasal | Kind::Visarga => Ahead::Mark,
        Kind::Vowel => Ahead::Vowel,
        Kind::Consonant => Ahead::Consonant(direct.then_some((entry, after))),
        _ => Ahead::Other,
    }
}

/// What follows a consonant of `script`, where `rest` is the text after it.
#[inline]
fn ahead(script: Script, rest: &[u8]) -> Ahead<'_> {
    ahead_of(script, front(script, rest), rest)
}

/// What follows a consonant of `script`, where `rest` is the text after it
/// and `next` is the letter or sign that `rest` starts with, if it starts
/// with one. A joiner between the two is passed over.
///
/// This and the other small steps of the look ahead are marked to be
/// compiled into the place that calls them. The compiler does not do that
/// by itself, and a call for each letter costs more than the step.
#[inline(always)]
fn ahead_of<'text>(
    script: Script,
    next: Option<(&'static Entry, &'text [u8])>,
    rest: &'text [u8],
) -> Ahead<'text> {
    let (next, direct) = match (next, rest) {
        (Some(next), _) => (Some(next), true),
        (None, [0xe2, 0x80, 0x8c | 0x8d, text @ ..]) => (front(script, text), false),
        (None, _) => (None, false),
    };
    match next {
        Some((entry, after)) => follows(entry, after, direct),
        None => Ahead::End,
    }
}

/// A consonant with its dot, and what follows the two.
#[derive(Clone, Copy, Debug)]
struct Unit<'text> {
    /// The letter, which is another one under a dot.
    entry: &'static Entry,
    /// The text after the letter and its dot.
    rest: &'text [u8],
    /// What that text starts with.
    tail: Ahead<'text>,
}

/// Reads the dot of the consonant letter `first` and what follows the
/// two. `rest` is the text after the letter. The character after the
/// letter is looked up once, for both.
#[inline(always)]
fn unit<'text>(first: &'static Entry, rest: &'text [u8]) -> Unit<'text> {
    let script = first.script;
    let (mut entry, mut rest) = (first, rest);
    let mut next = front(script, rest);
    if let Some((dot, after)) = next {
        if dot.kind == Kind::Nukta {
            entry = at(script, first.dotted).unwrap_or(first);
            rest = after;
            next = front(script, rest);
        }
    }
    Unit {
        entry,
        rest,
        tail: ahead_of(script, next, rest),
    }
}

/// What stands before a consonant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Behind {
    /// Nothing of this script: the consonant starts a word.
    Start,
    /// A vowel, as a letter or a sign.
    Vowel(Quality),
    /// A vowel spoken through the nose: one with a chandrabindu, or a long
    /// one with an anusvara, which is how Hindi prints the chandrabindu.
    Nasalised(Quality),
    /// A consonant with no sign, which carries `a` if it is spoken.
    Bare,
    /// A consonant and a virama: the two consonants are spoken together.
    Joined(u8),
    /// A nasal sign.
    Nasal(u8),
    /// Another character of the script.
    Other,
}

/// What stands before a consonant of `script`, where `before` is the text
/// up to it.
fn behind(script: Script, before: &[u8]) -> Behind {
    let mut back = Back::new(script, before, REACH);
    let Some(last) = back.next() else {
        return Behind::Start;
    };
    match last.kind {
        Kind::Virama => {
            let (first, dot) = match back.next() {
                Some(dot) if dot.kind == Kind::Nukta => match back.next() {
                    Some(first) => (first, true),
                    None => return Behind::Other,
                },
                Some(first) => (first, false),
                None => return Behind::Other,
            };
            match first.kind {
                Kind::Consonant if dot => Behind::Joined(first.dotted),
                Kind::Consonant => Behind::Joined(first.offset),
                Kind::Chillu => Behind::Joined(chillu(first.offset)),
                _ => Behind::Other,
            }
        }
        Kind::Chillu => Behind::Joined(chillu(last.offset)),
        Kind::Consonant | Kind::Nukta => Behind::Bare,
        Kind::Sign | Kind::Vowel => Behind::Vowel(last.quality),
        Kind::Nasal => {
            let carrier = back.next();
            let long = match carrier {
                Some(vowel) => match vowel.kind {
                    Kind::Sign => !matches!(vowel.offset, SIGN_I | SIGN_U | 0x43),
                    Kind::Vowel => !matches!(vowel.offset, 0x05 | 0x07 | 0x09 | 0x0b),
                    _ => false,
                },
                None => false,
            };
            let nasalised = match (script, last.offset) {
                (Script::Gurmukhi, TIPPI) | (Script::Bengali, ANUSVARA) => false,
                (_, CANDRABINDU) => true,
                (Script::Devanagari | Script::Gujarati | Script::Gurmukhi, _) => long,
                _ => false,
            };
            match carrier {
                Some(vowel) if nasalised && long => Behind::Nasalised(vowel.quality),
                _ if nasalised => Behind::Nasalised(Quality::Other),
                _ => Behind::Nasal(last.offset),
            }
        }
        _ => Behind::Other,
    }
}

/// `text` without its last character, whatever that is.
fn without_character(text: &[u8]) -> &[u8] {
    let mut text = text;
    // The last byte of a character, and the bytes before it that continue
    // a character rather than start one.
    while let [rest @ .., last] = text {
        text = rest;
        if last & 0xc0 != 0x80 {
            break;
        }
    }
    text
}

/// `before` without the consonant at its end, and without the dot of that
/// consonant.
fn without_last(script: Script, before: &[u8]) -> &[u8] {
    let mut text = before;
    // A joiner, a dot, and the letter: three characters at most.
    for _ in 0..3 {
        if let [rest @ .., 0xe0, second, third] = text {
            text = rest;
            match decoded(*second, *third) {
                Some(entry) if entry.script == script && entry.kind == Kind::Consonant => break,
                _ => {}
            }
        } else {
            text = without_character(text);
        }
    }
    text
}

/// The consonant that a Malayalam chillu is the bare form of.
fn chillu(offset: u8) -> u8 {
    match offset {
        0x7a => NNA,
        0x7b => NA,
        0x7c => RA,
        0x7d => LA,
        0x7e => LLA,
        _ => KA,
    }
}

/// Whether the consonants joined by viramas at the end of `before` start
/// the word, so that no vowel has been spoken yet. It looks back a fixed
/// number of characters, and says no beyond that. The start of the text
/// starts a word as a character of another script does, so that a word is
/// read the same wherever it stands.
fn starts_word(script: Script, before: &[u8]) -> bool {
    let mut virama = true;
    let mut back = Back::new(script, before, REACH.saturating_mul(2));
    loop {
        let entry = match back.step() {
            Found::Letter(entry) => entry,
            Found::Edge => return virama,
            Found::Far => return false,
        };
        match (virama, entry.kind) {
            (true, Kind::Virama) => virama = false,
            (false, Kind::Nukta) => {}
            (false, Kind::Consonant) => virama = true,
            _ => return false,
        }
    }
}

/// What follows the sound of a consonant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Next {
    /// A vowel, written or not, or nothing.
    Vowel,
    /// A virama, and after it this consonant, if any.
    Virama(Option<u8>),
}

/// Where a consonant stands, for the letters that depend on it. Most
/// consonants are spelled without a look at their neighbours, so the site
/// finds out what stands before the consonant, and where the word ends,
/// only when a rule asks.
#[derive(Debug)]
struct Site<'text> {
    /// The script of the consonant.
    script: Script,
    /// The text before the consonant.
    before: &'text [u8],
    /// What stands before the consonant, once a rule has asked for it.
    seen: Cell<Option<Behind>>,
    /// What follows its sound.
    next: Next,
    /// The first vowel sign on the consonant, if it has one.
    sign: Option<u8>,
    /// The letters of its vowel. They are empty where the consonant has a
    /// virama, and where its unwritten vowel is silent.
    vowel: Word,
    /// The text after the consonant and its sign or virama. It is `None`
    /// for a consonant that is named and not read: the one after an addak.
    after: Option<&'text [u8]>,
    /// Whether another consonant follows with nothing between the two.
    inside: bool,
}

impl Site<'_> {
    /// What stands before the consonant. The text is read the first time
    /// a rule asks.
    #[inline]
    fn behind(&self) -> Behind {
        match self.seen.get() {
            Some(behind) => behind,
            None => {
                let behind = behind(self.script, self.before);
                self.seen.set(Some(behind));
                behind
            }
        }
    }

    /// The consonant before this one, where a virama joins the two.
    #[inline]
    fn joined(&self) -> Option<u8> {
        match self.behind() {
            Behind::Joined(first) => Some(first),
            _ => None,
        }
    }

    /// Whether the consonant stands after a vowel, written or not.
    #[inline]
    fn lenis(&self) -> bool {
        matches!(self.behind(), Behind::Vowel(_) | Behind::Bare)
    }

    /// Whether the word ends after the consonant and its signs.
    fn last(&self) -> bool {
        matches!(self.after, Some(after) if matches!(ahead(self.script, after), Ahead::End))
    }

    /// Whether the consonant has a virama, and the word ends after the
    /// next consonant, which has no sign.
    fn closing(&self) -> bool {
        let (Next::Virama(Some(_)), Some(after)) = (self.next, self.after) else {
            return false;
        };
        matches!(
            letter(self.script, after),
            Some((_, rest)) if matches!(ahead(self.script, rest), Ahead::End)
        )
    }
}

/// Whether the scripts of the south are meant: Tamil, Telugu, Kannada, and
/// Malayalam. They write every vowel that is spoken.
fn southern(script: Script) -> bool {
    matches!(
        script,
        Script::Tamil | Script::Telugu | Script::Kannada | Script::Malayalam
    )
}

/// The consonant with a breath after it for the one without: `kha` for
/// `ka`. Any other letter gives itself.
fn aspirate(offset: u8) -> u8 {
    match offset {
        KA => KHA,
        GA => GHA,
        CA => CHA,
        JA => JHA,
        TTA => TTHA,
        DDA => DDHA,
        TA => THA,
        DA => DHA,
        PA => PHA,
        BA => BHA,
        _ => offset,
    }
}

/// The Latin letters of the consonant of `entry`, without its vowel.
/// `site` is where it stands, which changes a few letters. `None` is a
/// place with no consonant in its script.
#[inline]
fn sound(usage: Usage, entry: &Entry, site: &Site) -> Option<Word> {
    let plain = entry.latin.get()?;
    let offset = entry.offset;
    // Sanskrit spelling doubles a consonant after `r`, and the doubled
    // letter is written once: `varddhan` is Vardhan.
    if let Next::Virama(Some(second)) = site.next {
        if (second == offset || second == aspirate(offset)) && site.joined() == Some(RA) {
            return Some(Word::EMPTY);
        }
    }
    // Most consonants have no rule of their own.
    Some(match entry.turn {
        Turn::Plain => plain,
        _ => turned(usage, entry, site, plain),
    })
}

/// The Latin letters of the consonant of `entry` by the rule that
/// [`turn`] names for it. `plain` is what it is where no neighbour changes
/// it, and `site` is where it stands.
#[inline(never)]
fn turned(usage: Usage, entry: &Entry, site: &Site, plain: Word) -> Word {
    use Script::{
        Bengali, Devanagari, Gujarati, Gurmukhi, Kannada, Malayalam, Oriya, Tamil, Telugu,
    };
    let Entry { script, offset, .. } = *entry;
    let Site { next, vowel, .. } = *site;
    let sanskrit = usage == Usage::Sanskrit;
    match entry.turn {
        Turn::Plain => plain,
        // Tamil has one letter for the sounds that the other scripts
        // write with four or five.
        Turn::TamilKa => match site.joined() {
            Some(NGA) => word!("g"),
            None if next == Next::Vowel && site.lenis() => tamil_ka(site),
            _ => plain,
        },
        Turn::TamilCa => match (site.joined(), next) {
            (Some(NYA), _) => word!("j"),
            (_, Next::Virama(Some(CA))) => Word::EMPTY,
            (Some(CA | TTA | RRA), _) | (_, Next::Virama(_)) => word!("ch"),
            _ => plain,
        },
        Turn::TamilTta => {
            // After a vowel, with a vowel or nothing after it.
            if site.joined() == Some(NNA) || (site.lenis() && next == Next::Vowel) {
                word!("d")
            } else {
                plain
            }
        }
        Turn::TamilTa => match (site.behind(), next) {
            (_, Next::Virama(Some(TA))) => Word::EMPTY,
            // `ndira`, with its `i` left out, is the `ndr` of Chandran.
            (Behind::Joined(NA), _) if site.sign == Some(SIGN_I) && vowel.is_empty() => word!("d"),
            (Behind::Start, _) => word!("t"),
            _ => plain,
        },
        Turn::TamilPa => match site.joined() {
            Some(MA | NNA | NNNA) => word!("b"),
            _ => plain,
        },
        Turn::Rra => match (script, site.joined(), next) {
            (_, _, Next::Virama(Some(RRA))) => word!("t"),
            (Tamil, Some(RRA), _) => word!("r"),
            (Tamil, Some(NNNA), _) => word!("dr"),
            (Malayalam, Some(RRA | NA), _) => word!("t"),
            _ => plain,
        },
        Turn::MalayalamCa => match next {
            Next::Virama(Some(CA)) => Word::EMPTY,
            _ => plain,
        },
        Turn::MalayalamTa => match next {
            Next::Virama(Some(TA)) => Word::EMPTY,
            _ => plain,
        },
        Turn::MalayalamTta => {
            if site.joined() == Some(NNA)
                || (site.lenis() && !matches!(next, Next::Virama(Some(_))))
            {
                word!("d")
            } else {
                plain
            }
        }
        Turn::MalayalamPa => match site.joined() {
            Some(MA) => word!("b"),
            _ => plain,
        },
        Turn::Nga => match next {
            Next::Virama(Some(NGA)) if script == Malayalam => Word::EMPTY,
            Next::Virama(Some(KA | KHA | GA | GHA)) => word!("n"),
            _ => plain,
        },
        Turn::Nya => match (script, next) {
            (Malayalam, Next::Virama(Some(NYA))) => Word::EMPTY,
            (_, Next::Virama(_)) => word!("n"),
            _ => match (script, site.joined()) {
                (Devanagari, Some(JA)) if usage == Usage::Marathi => word!("ny"),
                (Devanagari | Bengali | Gurmukhi | Oriya, Some(JA)) if !sanskrit => word!("y"),
                (_, Some(JA)) => word!("n"),
                _ => plain,
            },
        },
        Turn::Ja => match (next, script) {
            (Next::Virama(Some(NYA)), _) if sanskrit => word!("j"),
            (Next::Virama(Some(NYA)), Devanagari) if usage == Usage::Marathi => word!("d"),
            (Next::Virama(Some(NYA)), Kannada | Malayalam | Tamil) => word!("j"),
            (Next::Virama(Some(NYA)), _) => word!("g"),
            _ => plain,
        },
        Turn::Va => match (site.joined(), site.behind()) {
            // Rao is written `ravu` in Telugu and `rav` in Kannada.
            _ if script == Telugu && site.sign == Some(SIGN_U) && vowel.is_empty() => word!("o"),
            (_, Behind::Vowel(Quality::Open))
                if script == Kannada && next == Next::Virama(None) && site.last() =>
            {
                word!("o")
            }
            _ if sanskrit => word!("v"),
            // `rv` and `lv` keep the `v`: Parvati.
            (Some(RA | RRA | LA | LLA | VA), _) => word!("v"),
            // `w` after another consonant: Swami, Ishwar.
            (Some(_), _) => word!("w"),
            (None, Behind::Start) => word!("v"),
            // `ao` and `aon` at the end of a word: Rao, Unnao, gaon.
            (None, Behind::Vowel(Quality::Open))
                if vowel.is_empty() && matches!(script, Devanagari | Gujarati) && site.last() =>
            {
                word!("o")
            }
            (None, Behind::Nasalised(Quality::Open))
                if vowel.is_empty() && script == Devanagari && site.last() =>
            {
                word!("on")
            }
            // `w` before `a` inside a word: Tiwari, Pawar.
            (None, _) if matches!(script, Devanagari | Gurmukhi) && vowel == word!("a") => {
                word!("w")
            }
            _ => plain,
        },
        Turn::BengaliBa => match site.joined() {
            Some(MA | BA | RA | LA) | None => plain,
            Some(_) => word!("w"),
        },
        Turn::EasternYa => match site.joined() {
            Some(_) => word!("y"),
            None => plain,
        },
        // Telugu and Kannada names end in `-aiah`.
        Turn::SouthernYa => {
            if next == Next::Virama(Some(YA)) && site.lenis() && site.closing() {
                word!("i")
            } else if vowel == word!("ah") && site.joined() == Some(YA) {
                Word::EMPTY
            } else {
                plain
            }
        }
        Turn::SouthernTa => {
            if next == Next::Vowel && (site.lenis() || site.joined() == Some(RA)) {
                word!("th")
            } else {
                plain
            }
        }
        Turn::KannadaSha => match next {
            Next::Virama(Some(RA)) => word!("s"),
            _ => plain,
        },
        // The letter is `f` in the names of today: Faridabad, Fatehpur.
        Turn::NorthernPha if !sanskrit => word!("f"),
        Turn::NorthernPha | Turn::Aspirate => {
            if next == Next::Virama(Some(offset)) {
                match offset {
                    KHA => word!("k"),
                    GHA => word!("g"),
                    JHA => word!("j"),
                    TTHA | THA => word!("t"),
                    DDHA | DHA => word!("d"),
                    PHA => word!("p"),
                    _ => word!("b"),
                }
            } else {
                plain
            }
        }
    }
}

/// Reads the vowel sign `first` and the second part of the vowel after
/// it, where a vowel is written in two parts: the Tamil `o` is the sign of
/// `e` and the sign of `aa`. `rest` is the text after the first sign.
fn signs<'text>(script: Script, first: &Entry, rest: &'text [u8]) -> (Word, &'text [u8]) {
    let single = (first.latin.get().unwrap_or(Word::EMPTY), rest);
    if matches!(
        script,
        Script::Devanagari | Script::Gurmukhi | Script::Gujarati
    ) {
        return single;
    }
    let (second, after) = match front(script, rest) {
        Some((second, after)) if second.kind == Kind::Sign => (second.offset, after),
        _ => return single,
    };
    match (first.offset, second) {
        (SIGN_SHORT_E | SIGN_E, SIGN_AA) => (word!("o"), after),
        (SIGN_SHORT_E | SIGN_E, AU_LENGTH) => (word!("au"), after),
        (SIGN_SHORT_E | SIGN_E, AI_LENGTH) => (word!("ai"), after),
        // Kannada writes `o` as `e` and `uu`, and a long vowel with a
        // length mark.
        (SIGN_SHORT_E, SIGN_UU) if script == Script::Kannada => match front(script, after) {
            Some((length, after)) if length.offset == LENGTH => (word!("o"), after),
            _ => (word!("o"), after),
        },
        (_, LENGTH) if matches!(script, Script::Telugu | Script::Kannada) => (single.0, after),
        _ => single,
    }
}

/// How the unwritten vowel at the end of a word is treated in a script.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Ending {
    /// It is spoken: the scripts of the south, and Sanskrit.
    Spoken,
    /// It is silent, except after two consonants of which the second is
    /// `y r l v n m`: Hindi, Marathi, Gujarati, Punjabi.
    Western,
    /// It is silent, except after two consonants: Bengali and Odia.
    Eastern,
}

/// The treatment of the last unwritten vowel of a word.
fn ending(script: Script, usage: Usage) -> Ending {
    match script {
        _ if usage == Usage::Sanskrit => Ending::Spoken,
        Script::Devanagari | Script::Gurmukhi | Script::Gujarati => Ending::Western,
        Script::Bengali | Script::Oriya => Ending::Eastern,
        _ => Ending::Spoken,
    }
}

/// How the unwritten vowel is treated inside a word.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Inside {
    /// It is always spoken.
    Spoken,
    /// It is silent between a vowel and a consonant that has a spoken
    /// vowel, counted from the end of the word.
    Dropped,
    /// The same, but where a word ends in three consonants without signs,
    /// they are read as a word of their own, as in Gur-charan.
    DroppedByPairs,
}

/// The treatment of the unwritten vowel inside a word.
fn inside(script: Script, usage: Usage) -> Inside {
    match (script, usage) {
        (_, Usage::Sanskrit) => Inside::Spoken,
        (Script::Gurmukhi, _) => Inside::DroppedByPairs,
        (Script::Devanagari | Script::Gujarati | Script::Bengali, _) => Inside::Dropped,
        _ => Inside::Spoken,
    }
}

/// The longest run of consonants without signs that the reader follows to
/// decide whether a vowel inside a word is spoken.
const RUN: usize = 6;

/// Whether `follower` is `ga` and `ra` without signs at the end of a word:
/// with `na` before them, the ending `nagar` of town names. `follower` is
/// the consonant letter that comes next, with the text after it.
fn ends_in_gar(follower: Option<(&'static Entry, &[u8])>) -> bool {
    let Some((first, after)) = follower else {
        return false;
    };
    let ga = unit(first, after);
    let (GA, Ahead::Consonant(Some((second, after)))) = (ga.entry.offset, ga.tail) else {
        return false;
    };
    let ra = unit(second, after);
    ra.entry.offset == RA && matches!(ra.tail, Ahead::End)
}

/// Whether the unwritten vowel of the consonant at `offset` is silent,
/// where the consonant stands after a vowel and another consonant comes
/// next. `follower` is the letter of that consonant with the text after
/// it, or `None` where a joiner stands between the two.
///
/// The rule is the one of the Hindi grammars: the vowel is silent between
/// a vowel and a consonant that has a spoken vowel of its own. Whether
/// that next vowel is spoken is decided from the end of the word, so the
/// reader counts the consonants without signs up to the first one that
/// settles it. It reads each of them once.
fn silent_inside(
    mode: Inside,
    offset: u8,
    site: &Site,
    follower: Option<(&'static Entry, &[u8])>,
) -> bool {
    let script = site.script;
    // The ending `nagar` is read as a word of its own.
    if offset == NA && ends_in_gar(follower) {
        return false;
    }
    let mut silent = true;
    let mut seen = 0_u8;
    let mut follower = follower;
    for _ in 0..RUN {
        let Some((first, after)) = follower else {
            return false;
        };
        let unit = unit(first, after);
        match unit.tail {
            // This consonant has a spoken vowel.
            Ahead::Sign(..) | Ahead::Mark | Ahead::Vowel | Ahead::Other => return silent,
            Ahead::Virama(joined) => {
                let second = letter(script, joined).map(|(second, _)| second.offset);
                match (script, unit.entry.offset, second) {
                    // `pr` starts a syllable, and in Gurmukhi every pair with
                    // `r`, `v`, or `y` below the line does.
                    (Script::Gurmukhi, _, Some(RA | VA | YA)) | (_, PA, Some(RA)) => {
                        return silent;
                    }
                    // A `h` below the line marks a tone in Gurmukhi. The vowel
                    // of the pair is the one after it.
                    (Script::Gurmukhi, _, Some(HA)) => follower = bare_letter(script, joined),
                    // Any other pair closes the syllable before it.
                    _ => return !silent,
                }
            }
            // It ends the word, so its own vowel is silent.
            Ahead::End => {
                return match (mode, seen) {
                    (Inside::DroppedByPairs, 2..) => silent,
                    (Inside::DroppedByPairs, 1) => {
                        // The consonant starts the last three, unless the
                        // one before it cannot lose its vowel.
                        let free = site.behind() == Behind::Bare
                            && matches!(
                                behind(script, without_last(script, site.before)),
                                Behind::Vowel(_) | Behind::Bare | Behind::Nasalised(_)
                            );
                        !free
                    }
                    _ => !silent,
                };
            }
            Ahead::Consonant(next) => {
                if unit.entry.offset == NA && ends_in_gar(next) {
                    return silent;
                }
                silent = !silent;
                seen = seen.saturating_add(1);
                follower = next;
            }
        }
    }
    false
}

/// Whether the consonant of `entry` is spoken with the vowel `a`, where no
/// sign follows it. `site` is where it stands, and `tail` is what follows
/// it.
fn carries_vowel(usage: Usage, entry: &Entry, site: &Site, tail: Ahead) -> bool {
    let Entry { script, offset, .. } = *entry;
    let ending = ending(script, usage);
    if ending == Ending::Spoken {
        return true;
    }
    match tail {
        Ahead::End => match site.behind() {
            // A word of one consonant: `na`, `va`.
            Behind::Start => true,
            Behind::Joined(_) if starts_word(script, site.before) => true,
            Behind::Joined(first) => match ending {
                // The ending `ganj` of market towns has no vowel.
                Ending::Eastern => !(first == NYA && offset == JA),
                _ => matches!(offset, YA | YYA | RA | LA | VA | NA | NNA | MA | NYA),
            },
            Behind::Nasal(ANUSVARA) => ending == Ending::Eastern,
            // `priya`, `bharatiya`.
            Behind::Vowel(Quality::ShortI | Quality::High) => matches!(offset, YA | YYA),
            _ => false,
        },
        Ahead::Consonant(follower) => {
            let mode = inside(script, usage);
            if mode == Inside::Spoken {
                return true;
            }
            let free = match site.behind() {
                Behind::Vowel(_) | Behind::Bare | Behind::Nasalised(_) => true,
                // The `ngh` of Singh is one sound.
                Behind::Nasal(ANUSVARA) => script == Script::Devanagari && offset == HA,
                _ => false,
            };
            !(free && silent_inside(mode, offset, site, follower))
        }
        _ => true,
    }
}

/// Whether the vowel at the end of `before` is the first of its word:
/// the vowel is a letter that starts the word, or it stands on the
/// consonant that does.
fn first_syllable(script: Script, before: &[u8]) -> bool {
    let mut back = Back::new(script, before, REACH);
    let Some(mut entry) = back.next() else {
        return false;
    };
    if entry.kind == Kind::Sign {
        match back.next() {
            Some(carrier) => entry = carrier,
            None => return false,
        }
    }
    if entry.kind == Kind::Nukta {
        match back.next() {
            Some(carrier) => entry = carrier,
            None => return false,
        }
    }
    matches!(entry.kind, Kind::Consonant | Kind::Vowel) && back.next().is_none()
}

/// Whether the vowel sign at the end of `before` stands on a consonant
/// that does not start the word and is not the `r` of a pair like `pr`.
fn later_syllable(script: Script, before: &[u8]) -> bool {
    let mut back = Back::new(script, before, REACH);
    // The sign, and the consonant that carries it.
    let (Some(_), Some(mut carrier)) = (back.next(), back.next()) else {
        return false;
    };
    if carrier.kind == Kind::Nukta {
        match back.next() {
            Some(entry) => carrier = entry,
            None => return false,
        }
    }
    if carrier.kind != Kind::Consonant {
        return false;
    }
    match back.next() {
        Some(entry) => !(carrier.offset == RA && entry.kind == Kind::Virama),
        None => false,
    }
}

/// The letter of `ya` where it is not `y`, in the scripts of the north:
///
/// - `i` after the first vowel of a word, where that vowel is `a` and the
///   vowel of `ya` is silent before another consonant: Jaipur, Raipur.
/// - nothing between a short `i` and `a` or `o`: Bhatia, Patiala, radio.
///   The `y` stays where the `i` belongs to the first syllable of the word
///   or to `pr` and its like, as in Riya and Priya.
/// - nothing between `u` or `o` and `a` in Bengali: Barua, Noakhali.
fn glide(usage: Usage, entry: &Entry, site: &Site) -> Option<Word> {
    let Entry { script, offset, .. } = *entry;
    if !matches!(offset, YA | YYA) || southern(script) || usage == Usage::Sanskrit {
        return None;
    }
    let long = matches!(site.sign, Some(SIGN_AA | SIGN_O));
    match site.behind() {
        Behind::Bare | Behind::Vowel(Quality::Open)
            if site.inside && site.vowel.is_empty() && first_syllable(script, site.before) =>
        {
            Some(word!("i"))
        }
        Behind::Vowel(Quality::ShortI) if long && later_syllable(script, site.before) => {
            Some(Word::EMPTY)
        }
        Behind::Vowel(Quality::Round) if long && script == Script::Bengali => Some(Word::EMPTY),
        _ => None,
    }
}

/// Outcome of reading one consonant in [`consonant_step`].
struct Step<'text> {
    /// Latin letters of the consonant.
    sound: Word,
    /// Latin letters of the consonant's vowel.
    vowel: Word,
    /// Remaining UTF-8 bytes after the consonant and its signs.
    rest: &'text [u8],
    /// Known [`Behind`] state after this consonant, if directly determined.
    behind: Option<Behind>,
    /// Already-decoded following consonant entry and tail, when available.
    next: Option<(&'static Entry, &'text [u8])>,
}

/// Reads a consonant with what belongs to it: its dot, and a virama or a
/// vowel sign. `first` is the letter, `rest` is the text after it, and
/// `before` is the text before it. `forced` replaces the letters of the
/// consonant. Returns the letters of the consonant, those of its vowel,
/// and the text after them.
fn consonant<'text>(
    usage: Usage,
    before: &[u8],
    first: &'static Entry,
    rest: &'text [u8],
    forced: Option<Word>,
) -> Option<(Word, Word, &'text [u8])> {
    let step = consonant_step(usage, before, None, first, rest, forced)?;
    Some((step.sound, step.vowel, step.rest))
}

/// One consonant step shared by [`consonant`] and [`write_run`].
///
/// Accepts an already-known [`Behind`] state in `seen` (skipping the backward
/// scan when present) and also returns the [`Behind`] state after this
/// consonant plus any already-decoded following consonant entry.
fn consonant_step<'text>(
    usage: Usage,
    before: &[u8],
    seen: Option<Behind>,
    first: &'static Entry,
    rest: &'text [u8],
    forced: Option<Word>,
) -> Option<Step<'text>> {
    let script = first.script;
    let Unit { entry, rest, tail } = unit(first, rest);
    let mut site = Site {
        script,
        before,
        seen: Cell::new(seen),
        next: Next::Vowel,
        sign: None,
        vowel: Word::EMPTY,
        after: Some(rest),
        inside: matches!(tail, Ahead::Consonant(_)),
    };
    let (rest, next_behind, next_entry) = match tail {
        Ahead::Virama(after) => {
            site.next = Next::Virama(letter(script, after).map(|(second, _)| second.offset));
            site.after = Some(after);
            (after, Some(Behind::Joined(entry.offset)), None)
        }
        Ahead::Sign(sign, after) => {
            let (vowel, after_signs) = signs(script, sign, after);
            site.sign = Some(sign.offset);
            site.after = Some(after_signs);
            site.vowel =
                respelled_sign(usage, entry, sign.offset, &site, after_signs).unwrap_or(vowel);
            let next_behind =
                (after_signs.len() == after.len()).then_some(Behind::Vowel(sign.quality));
            (after_signs, next_behind, None)
        }
        _ => {
            site.vowel = match unwritten(usage, entry, &site, tail) {
                Some(vowel) => vowel,
                None if carries_vowel(usage, entry, &site, tail) => word!("a"),
                None => Word::EMPTY,
            };
            let next_entry = match tail {
                Ahead::Consonant(next) => next,
                _ => None,
            };
            (rest, Some(Behind::Bare), next_entry)
        }
    };
    let sound = match forced {
        Some(forced) => forced,
        None => match glide(usage, entry, &site) {
            Some(glide) => glide,
            None => sound(usage, entry, &site)?,
        },
    };
    Some(Step {
        sound,
        vowel: site.vowel,
        rest,
        behind: next_behind,
        next: next_entry,
    })
}

/// Whether `follower` is a `ha` of Gurmukhi that carries the short `i` and
/// no nasal sign. `follower` is the consonant letter that comes next, with
/// the text after it.
fn ha_with_i(follower: Option<(&'static Entry, &[u8])>) -> bool {
    let Some((first, after)) = follower else {
        return false;
    };
    let ha = unit(first, after);
    match (ha.entry.offset, ha.tail) {
        (HA, Ahead::Sign(sign, after)) if sign.offset == SIGN_I => {
            !matches!(ahead(Script::Gurmukhi, after), Ahead::Mark)
        }
        _ => false,
    }
}

/// The vowel of a consonant without a sign, where a rule of one script
/// decides it before the general rules do. `tail` is what follows the
/// consonant.
///
/// - Gurmukhi writes the vowel `e` before `h` as a short `i` on the `h`:
///   `mahita` is Mehta.
/// - The Punjabi ending `-inder` is written `-indar`.
/// - Telugu and Kannada names end in `-aiah`, written `-ayya`. The `ah` is
///   given here, and the `i` in [`sound`].
/// - Bengali writes `oy` at the end of a word as `ay`: Bijoy.
fn unwritten(usage: Usage, entry: &Entry, site: &Site, tail: Ahead) -> Option<Word> {
    if usage == Usage::Sanskrit {
        return None;
    }
    let Entry { script, offset, .. } = *entry;
    // The consonant that comes next, where it follows at once.
    let follower = match tail {
        Ahead::Consonant(follower) => follower,
        _ => None,
    };
    match script {
        Script::Gurmukhi if ha_with_i(follower) => Some(word!("e")),
        Script::Gurmukhi if offset == DA && site.behind() == Behind::Nasal(TIPPI) => {
            let (first, after) = follower?;
            let ra = unit(first, after);
            (ra.entry.offset == RA && matches!(ra.tail, Ahead::End | Ahead::Consonant(_)))
                .then_some(word!("e"))
        }
        Script::Telugu | Script::Kannada
            if offset == YA && site.last() && site.behind() == Behind::Joined(YA) =>
        {
            let before = without_last(script, site.before);
            matches!(
                behind(script, before),
                Behind::Bare | Behind::Vowel(Quality::Open)
            )
            .then_some(word!("ah"))
        }
        Script::Bengali if site.inside || site.behind() != Behind::Start => {
            let (first, after) = follower?;
            let yya = unit(first, after);
            (yya.entry.offset == YYA && matches!(yya.tail, Ahead::End)).then_some(word!("o"))
        }
        _ => None,
    }
}

/// The vowel of the consonant of `entry` with the sign `first`, where it
/// is not the usual letter of that sign. `after` is the text after the
/// sign.
///
/// - Gurmukhi: a short `i` before a bare `h` is `e`, as in Fateh, and a
///   short `i` on a `h` after a bare consonant is not spoken (see
///   [`unwritten`]).
/// - Tamil: the `i` in `ndira` and in `kirush` is not spoken, and the `u`
///   of `kirush` is `i`: Chandran, Krishnan.
fn respelled_sign(
    usage: Usage,
    entry: &Entry,
    first: u8,
    site: &Site,
    after: &[u8],
) -> Option<Word> {
    if usage == Usage::Sanskrit {
        return None;
    }
    let Entry { script, offset, .. } = *entry;
    let next = || letter(script, after);
    let bare = |rest| matches!(ahead(script, rest), Ahead::End | Ahead::Consonant(_));
    match (script, offset, first) {
        (Script::Gurmukhi, HA, SIGN_I)
            if site.behind() == Behind::Bare && !matches!(ahead(script, after), Ahead::Mark) =>
        {
            Some(Word::EMPTY)
        }
        (Script::Gurmukhi, _, SIGN_I) => match next() {
            Some((ha, rest)) if ha.offset == HA && bare(rest) => Some(word!("e")),
            _ => None,
        },
        (Script::Tamil, TA, SIGN_I) if site.behind() == Behind::Joined(NA) => match next() {
            Some((ra, _)) if ra.offset == RA => Some(Word::EMPTY),
            _ => None,
        },
        (Script::Telugu, VA, SIGN_U) if site.behind() == Behind::Vowel(Quality::Open) => {
            matches!(ahead(script, after), Ahead::End).then_some(Word::EMPTY)
        }
        (Script::Telugu | Script::Kannada, DDA, SIGN_I) if site.behind() == Behind::Joined(DDA) => {
            matches!(ahead(script, after), Ahead::End).then_some(word!("y"))
        }
        (Script::Tamil, KA, SIGN_I) => after.starts_with(KIRUSH.as_bytes()).then_some(Word::EMPTY),
        (Script::Tamil, RA, SIGN_U) => (site.before.ends_with(KI.as_bytes())
            && after.starts_with(SH.as_bytes()))
        .then_some(word!("i")),
        _ => None,
    }
}

/// The Tamil `ka` between two vowels, which is not doubled there.
///
/// It is `g`: Murugan, Arumugam, Nagarajan. Three word parts of Sanskrit
/// keep `k`, because they are words of their own at the end of a name:
/// Krishnan, Kumar, and Sekar. In three others the letter stands for `h`:
/// Maha and Mahe at the start of a word, and Mohan.
///
/// The Tamil part of `tests/data/measured-tamil.tsv` says how often this
/// is right.
fn tamil_ka(site: &Site) -> Word {
    let after = site.after.unwrap_or_default();
    let starts = |letters: &str| after.starts_with(letters.as_bytes());
    let ends = |letters: &str| site.before.ends_with(letters.as_bytes());
    match site.sign {
        Some(SIGN_I) if starts(KIRUSH) => word!("k"),
        Some(SIGN_U) if starts(MAR) || starts(MAAR) => word!("k"),
        None if ends(SE) && starts(RA_LETTER) => word!("k"),
        Some(SIGN_AA | SIGN_E) if site.before == MA_LETTER.as_bytes() => word!("h"),
        Some(SIGN_AA | SIGN_E) if ends(MA_LETTER) && !tamil_before(site.before) => word!("h"),
        None if ends(MO) && starts(NA_LETTER) => word!("h"),
        _ => word!("g"),
    }
}

/// Whether a Tamil letter or sign stands before the last character of
/// `before`.
fn tamil_before(before: &[u8]) -> bool {
    matches!(without_character(before), [.., 0xe0, 0xae | 0xaf, _])
}

/// The Tamil letter `ma`, which starts Maha.
const MA_LETTER: &str = "\u{bae}";
/// The Tamil letters `mar`, which follow `ku` in Kumaran.
const MAR: &str = "\u{bae}\u{bb0}";
/// The Tamil letters `maar`, which follow `ku` in Kumar.
const MAAR: &str = "\u{bae}\u{bbe}\u{bb0}";
/// The Tamil letters `se`, which stand before the `k` of Sekar.
const SE: &str = "\u{b9a}\u{bc7}";
/// The Tamil letter `ra`, which follows the `k` of Sekar.
const RA_LETTER: &str = "\u{bb0}";
/// The Tamil letters `mo`, which stand before the `h` of Mohan, with the
/// sign of `o` as one character.
const MO: &str = "\u{bae}\u{bcb}";
/// The Tamil letter `na` that ends a word, which follows the `h` of Mohan.
const NA_LETTER: &str = "\u{ba9}";
/// The Tamil letters `ru` and `sh` that follow `ki` in `kirush`, which is
/// how Tamil writes the start of Krishna.
const KIRUSH: &str = "\u{bb0}\u{bc1}\u{bb7}\u{bcd}";
/// The Tamil letters `ki`, the start of `kirush`.
const KI: &str = "\u{b95}\u{bbf}";
/// The Tamil letter `sh` with its virama, the end of `kirush`.
const SH: &str = "\u{bb7}\u{bcd}";

/// Reads the vowel letter of `entry`, where `before` is the text up to it
/// and `rest` the text after it. Three spellings take more than the
/// letter:
///
/// - Tamil puts an `i` before a word that starts with `ra`. It is not
///   written: `இராமன்` is Raman.
/// - Bengali writes the vowel of the English word "cat" as `a`, a virama,
///   `ya`, and the sign of the long `a`. It is `a`: `অ্যাডাম` is Adam.
/// - Bengali `gaon`, a village, is written `ga`, a chandrabindu, and the
///   letter `o`. The `n` of the chandrabindu is written after the `o`.
fn vowel_letter<'text>(
    usage: Usage,
    entry: &Entry,
    before: &[u8],
    rest: &'text [u8],
) -> Option<(Word, &'text [u8])> {
    let plain = (entry.latin.get()?, rest);
    if usage == Usage::Sanskrit {
        return Some(plain);
    }
    let script = entry.script;
    Some(match (script, entry.offset) {
        (Script::Tamil, 0x07)
            if rest.starts_with("\u{bb0}\u{bbe}".as_bytes())
                && behind(script, before) == Behind::Start =>
        {
            (Word::EMPTY, rest)
        }
        (Script::Bengali, 0x05 | 0x0f) => {
            match rest.strip_prefix("\u{9cd}\u{9af}\u{9be}".as_bytes()) {
                Some(after) => (word!("a"), after),
                None => plain,
            }
        }
        (Script::Bengali, 0x13)
            if before.ends_with("\u{981}".as_bytes())
                && matches!(ahead(script, rest), Ahead::End) =>
        {
            (word!("on"), rest)
        }
        _ => plain,
    })
}

/// The Latin letter of the nasal sign at `offset`. `before` is the text up
/// to it and `rest` the text after it.
fn nasal(script: Script, usage: Usage, offset: u8, before: &[u8], rest: &[u8]) -> Word {
    let next = letter(script, rest);
    let second = next.map(|(second, _)| second.offset);
    if usage == Usage::Sanskrit || southern(script) {
        return match second {
            _ if script == Script::Telugu && offset == CANDRABINDU => word!("n"),
            Some(KA | KHA | GA | GHA) => word!("n"),
            _ if script == Script::Malayalam => word!("m"),
            Some(CA..=JHA | TTA..=DDHA | TA..=DHA) => word!("n"),
            _ => word!("m"),
        };
    }
    let after = next.map(|(_, after)| after);
    match (script, offset, second) {
        // `gaon`: the nasal of the vowel is written after the `o`.
        (Script::Devanagari, _, Some(VA))
            if matches!(after, Some(after) if matches!(ahead(script, after), Ahead::End))
                && matches!(behind(script, before), Behind::Vowel(Quality::Open)) =>
        {
            Word::EMPTY
        }
        (Script::Bengali, CANDRABINDU, None) if matches!(rest.strip_prefix("\u{993}".as_bytes()), Some(after) if matches!(ahead(script, after), Ahead::End)) => {
            Word::EMPTY
        }
        // A chandrabindu makes the vowel nasal and is `n` everywhere.
        (_, CANDRABINDU, _) => word!("n"),
        (_, _, Some(KA | KHA | GA | GHA)) => word!("n"),
        (Script::Bengali, ANUSVARA, _) => word!("ng"),
        // The tippi doubles `m` and `n`, but not before two consonants.
        (Script::Gurmukhi, TIPPI, Some(MA | NA)) if matches!(after, Some(after) if matches!(ahead(script, after), Ahead::Virama(_))) => {
            Word::EMPTY
        }
        (_, _, Some(PA | PHA | BA | BHA | MA)) => word!("m"),
        (Script::Devanagari, ANUSVARA, Some(HA)) if usage != Usage::Marathi => word!("ng"),
        _ => word!("n"),
    }
}

/// The letter that the addak of Gurmukhi writes in front of `rest`: the
/// consonant that follows, if that is written with one letter. English
/// spelling does not double `kh` or `dh`: Sikh, Sidhu.
fn doubled(script: Script, usage: Usage, before: &[u8], rest: &[u8]) -> Option<Word> {
    let (entry, _) = letter(script, rest)?;
    // The consonant is spelled as one that stands alone.
    let site = Site {
        script,
        before,
        seen: Cell::new(Some(Behind::Other)),
        next: Next::Vowel,
        sign: None,
        vowel: Word::EMPTY,
        after: None,
        inside: false,
    };
    let sound = sound(usage, entry, &site)?;
    Some(match sound.len() {
        1 => sound,
        _ => Word::EMPTY,
    })
}

/// The letter `pa` after a Tamil aytham, with the text after the letter.
/// `rest` is the text after the aytham. The aytham turns `pa` into `fa`,
/// and stands for nothing before any other letter.
fn after_aytham(rest: &[u8]) -> Option<(&'static Entry, &[u8])> {
    let first = bare_letter(Script::Tamil, rest)?;
    match letter(Script::Tamil, rest) {
        Some((pa, _)) if pa.offset == PA => Some(first),
        _ => None,
    }
}

/// The answer of [`read`]: `sound` and `vowel` are the Latin letters of
/// the characters that were read, and `rest` is the text after them, a
/// tail of `text`.
#[inline]
fn spelled<'text>(
    text: &'text str,
    sound: Word,
    vowel: Word,
    rest: &[u8],
) -> Option<Spelled<'text>> {
    // The text is cut where a character ends, so this never fails.
    let rest = text.get(text.len().saturating_sub(rest.len())..)?;
    let mut spelling = sound.spelling();
    spelling.push_word(vowel);
    Some(Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    })
}

/// Reads the character at the start of `text` with the signs after it that
/// belong to the same syllable. `before` is the input up to `text`, and
/// `usage` says whose habits to follow.
///
/// Returns `None` for a character that is not a letter of the nine
/// scripts, and for a sign with no consonant to act on, which the tables
/// spell.
pub(super) fn read<'text>(before: &str, text: &'text str, usage: Usage) -> Option<Spelled<'text>> {
    let [0xe0, second, third, rest @ ..] = text.as_bytes() else {
        return None;
    };
    let entry = decoded(*second, *third)?;
    let script = entry.script;
    let before = before.as_bytes();
    let (sound, vowel, rest) = match entry.kind {
        Kind::Consonant | Kind::Aytham => {
            // The letter, the text after it, and the letters that replace
            // its own.
            let (first, rest, forced) = match entry.kind {
                Kind::Aytham => {
                    let (first, rest) = after_aytham(rest)?;
                    (first, rest, Some(word!("f")))
                }
                _ => (entry, rest, None),
            };
            consonant(usage, before, first, rest, forced)?
        }
        Kind::Vowel => {
            let (vowel, rest) = vowel_letter(usage, entry, before, rest)?;
            (vowel, Word::EMPTY, rest)
        }
        Kind::Nasal => (
            nasal(script, usage, entry.offset, before, rest),
            Word::EMPTY,
            rest,
        ),
        Kind::Doubler => (doubled(script, usage, before, rest)?, Word::EMPTY, rest),
        _ => return None,
    };
    spelled(text, sound, vowel, rest)
}

/// Copies `sound` and `vowel` straight into `out` starting at `*used`,
/// packing both into a single eight-byte store when they fit together.
fn write_words(out: &mut [u8], used: &mut usize, sound: Word, vowel: Word) {
    let (sb, sl) = sound.parts();
    let (vb, vl) = vowel.parts();
    let total = sl.wrapping_add(vl);
    if total == 0 {
        return;
    }
    let at = *used;
    if total <= 8 {
        let packed = sb | vb.wrapping_shl((sl as u32).wrapping_mul(8));
        if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<8>) {
            *dst = packed.to_le_bytes();
            *used = at.saturating_add(total);
            return;
        }
    }
    if sl > 0 {
        if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<8>) {
            *dst = sb.to_le_bytes();
            *used = at.saturating_add(sl);
        }
    }
    if vl > 0 {
        let at = *used;
        if let Some(dst) = out.get_mut(at..).and_then(<[u8]>::first_chunk_mut::<8>) {
            *dst = vb.to_le_bytes();
            *used = at.saturating_add(vl);
        }
    }
}

/// Reads consecutive Indic syllables at the start of `text` straight into
/// `out`, carrying the [`Behind`] context and already-decoded next consonant
/// across steps. `input` is the whole input string of which `text` is a tail.
///
/// Crosses a single ASCII byte (such as a space between words) when another
/// Indic character follows it. Returns the bytes written and the text after
/// the last character read, or `None` if nothing was consumed.
pub(super) fn write_run<'text>(
    input: &str,
    text: &'text str,
    out: &mut [u8],
) -> Option<(usize, &'text str)> {
    let input_bytes = input.as_bytes();
    let mut cur = text.as_bytes();
    let mut used = 0;
    let mut seen: Option<Behind> = None;
    let mut cached: Option<(&'static Entry, &'text [u8])> = None;
    let mut active_script: Option<Script> = None;

    while out.len().saturating_sub(used) >= 24 {
        let (entry, rest) = match cached.take() {
            Some(next) => next,
            None => match cur {
                [0xe0, second, third, rest @ ..] => {
                    let Some(entry) = decoded(*second, *third) else {
                        break;
                    };
                    if active_script.is_some_and(|script| script != entry.script) {
                        seen = Some(Behind::Start);
                    }
                    active_script = Some(entry.script);
                    (entry, rest)
                }
                [ascii, 0xe0, second, third, rest @ ..] if ascii.is_ascii() && used > 0 => {
                    let Some(entry) = decoded(*second, *third) else {
                        break;
                    };
                    if let Some(slot) = out.get_mut(used) {
                        *slot = *ascii;
                        used = used.wrapping_add(1);
                    } else {
                        break;
                    }
                    seen = Some(Behind::Start);
                    active_script = Some(entry.script);
                    cur = cur.get(1..).unwrap_or_default();
                    (entry, rest)
                }
                _ => break,
            },
        };
        let before_len = input_bytes.len().saturating_sub(cur.len());
        let before = input_bytes.get(..before_len).unwrap_or_default();
        match entry.kind {
            Kind::Consonant => {
                let Some(step) = consonant_step(Usage::Common, before, seen, entry, rest, None)
                else {
                    break;
                };
                write_words(out, &mut used, step.sound, step.vowel);
                cur = step.rest;
                seen = step.behind;
                cached = step.next;
            }
            Kind::Vowel => {
                let Some((vowel, after)) = vowel_letter(Usage::Common, entry, before, rest) else {
                    break;
                };
                write_words(out, &mut used, vowel, Word::EMPTY);
                seen = (after.len() == rest.len()).then_some(Behind::Vowel(entry.quality));
                cur = after;
            }
            Kind::Nasal => {
                let sound = nasal(entry.script, Usage::Common, entry.offset, before, rest);
                write_words(out, &mut used, sound, Word::EMPTY);
                seen = None;
                cur = rest;
            }
            Kind::Aytham => {
                let Some((first, after_first)) = after_aytham(rest) else {
                    break;
                };
                let Some(step) = consonant_step(
                    Usage::Common,
                    before,
                    seen,
                    first,
                    after_first,
                    Some(word!("f")),
                ) else {
                    break;
                };
                write_words(out, &mut used, step.sound, step.vowel);
                cur = step.rest;
                seen = step.behind;
                cached = step.next;
            }
            Kind::Doubler => {
                let Some(sound) = doubled(entry.script, Usage::Common, before, rest) else {
                    break;
                };
                write_words(out, &mut used, sound, Word::EMPTY);
                seen = Some(Behind::Other);
                cur = rest;
            }
            _ => break,
        }
    }
    if cur.len() == text.len() {
        return None;
    }
    let rest = text.get(text.len().saturating_sub(cur.len())..)?;
    Some((used, rest))
}
