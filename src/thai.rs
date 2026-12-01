//! Thai, by the Royal Thai General System of Transcription (RTGS).
//!
//! RTGS is the official way to write Thai in Latin letters. Thai passports
//! and road signs follow it. It writes what is said, not what is written:
//! no tone marks, no vowel length, and no silent letters.
//!
//! Sources:
//!
//! - Royal Institute of Thailand, "Principles of Romanization for Thai
//!   Script by Transcription Method" (1999), the English text of the
//!   announcement of the Office of the Prime Minister that the Royal
//!   Gazette published on 11 May 1999 (volume 116, part 37 ง):
//!   <http://www.arts.chula.ac.th/~ling/tts/principles_eng.pdf>. Thailand
//!   gave the same text to the United Nations as document
//!   E/CONF.94/INF.41 (2002). "Rule" in this file is a section of it.
//! - UNGEGN Working Group on Romanization Systems, "Report on the current
//!   status of United Nations romanization systems for geographical names:
//!   Thai", version 4.0 (2013): <https://www.eki.ee/wgrs/rom1_th.pdf>.
//!   "Table I" (consonants) and "table II" (vowels) are its tables.
//!
//! The tables of the crate spell one character at a time, in the order of
//! writing. That fails for Thai, which writes some vowels in front of
//! their consonant, leaves others out, and spells a consonant one way at
//! the start of a syllable and another way at its end. This module reads
//! one syllable at a time.
//!
//! What the standard says, and the letters decide:
//!
//! | Thai | Latin | Rule |
//! | --- | --- | --- |
//! | `เทพ` `แสง` `ไทย` `โชค` | `thep` `saeng` `thai` `chok` | a vowel written in front of its consonant is read after it |
//! | `เกรียง` `เพลง` | `kriang` `phleng` | also after two consonants that are said together |
//! | `เมือง` `เขา` `เกาะ` `บัว` | `mueang` `khao` `ko` `bua` | the signs around a consonant are one vowel (table II) |
//! | `นก` `รส` `กาบ` `พร` | `nok` `rot` `kap` `phon` | a consonant at the end of a syllable has its own spelling (table I) |
//! | `ขาว` `สาย` `เร็ว` `ลอย` | `khao` `sai` `reo` `loi` | `ว` and `ย` at the end of a syllable are `o` and `i` (table II) |
//! | `ประยุทธ์` `จันทร์` `ลักษณ์` | `prayut` `chan` `lak` | the mark `์` silences its consonant, and the consonants between it and the end of the syllable |
//! | `สรรหา` `ธรรม` | `sanha` `tham` | `รร` is `an`, and `a` before a final consonant (table II) |
//! | `สวน` `ควร` | `suan` `khuan` | `ว` between two consonants is `ua` (table II) |
//! | `หมู` `หลวง` `อยู่` | `mu` `luang` `yu` | `ห` before `ง ญ น ม ย ร ล ว`, and `อ` before `ย` in four words, are silent |
//! | `ทราย` `ศรี` `สร้าง` `จริง` | `sai` `si` `sang` `ching` | `ทร` is `s` (note A of table I), and `ร` is silent after `ศ ส ซ` |
//! | `ฤดู` `กฤษณ์` `ฤทธิ์` `ฤกษ์` | `ruedu` `krit` `rit` `roek` | `ฤ` is `rue`, `ri` after `ก ต ท ป ศ ส` and in `ฤทธิ์`, and `roe` in `ฤกษ์` (note A of table II) |
//! | `สะอาด` `สง่า` `บังอร` | `sa-at` `sa-nga` `bang-on` | a hyphen stands before a syllable that starts with a vowel, and between a vowel and `ng` (rule 3) |
//! | `บ่อยๆ` `อื่นๆ` | `boi boi` `uen-uen` | the mark `ๆ` repeats the syllable before it (rule 8.1) |
//! | `ฯลฯ` | `la` | the sign for "and so on" (rule 8.5) |
//!
//! What the letters do not say. Thai writes no spaces between words, and
//! marks neither the end of a syllable nor a vowel that is not written.
//! The standard says: "In order to transcribe Thai words correctly one
//! must know how to read and pronounce them." This module has no
//! dictionary, but for a short list of word parts (see below). It guesses
//! from a few letters ahead, by these rules:
//!
//! | Thai | Latin | Rule |
//! | --- | --- | --- |
//! | `คน` `สมชาย` | `khon` `somchai` | two consonants with no vowel sign are a syllable with `o` |
//! | `สบาย` `ขนม` `นคร` | `sabai` `khanom` `nakhon` | a consonant alone before a syllable is read with `a` ([`unwritten`]) |
//! | `อุดม` `ชุมพร` `ปทุมธานี` | `udom` `chumphon` `pathumthani` | a consonant after a vowel ends the syllable or starts the next ([`closes`]) |
//! | `เฉลิม` `เกษม` `แสวง` | `chaloem` `kasem` `sawaeng` | a first consonant is read alone, with `a`, and the vowel in front belongs to the second ([`onset`]) |
//! | `วิทยา` `รัตนา` `พิษณุ` | `witthaya` `rattana` `phitsanu` | a final of a Pali or Sanskrit word, before `ย ร ล ว น ม`, also starts the next syllable ([`doubles`]) |
//! | `มิตร` `สมุทร` `จักร` `เพชร` | `mit` `samut` `chak` `phet` | `ร` is silent after a final `ต`, and after `ท ช ก ค` that follow a short vowel ([`is_final_r`]) |
//! | `ชาติ` `ธาตุ` `ภูมิ` | `chat` `that` `phum` | `ิ` and `ุ` are silent on the last consonant of a few endings ([`is_silent_sign`]) |
//! | `วีรพล` `สุรชัย` | `wiraphon` `surachai` | `ร` after `i` and `u` is `ra` |
//! | `วรวุฒิ` `อรทัย` | `worawut` `orathai` | `วร อร สร นร มร ธร บร` at the start of a word are `wora`, `ora`, and so on ([`linking_r`]) |
//!
//! What only a word list can tell. The first part of a Pali or Sanskrit
//! compound is said with a vowel that joins it to the next part: `เพชร` is
//! `phet`, and `เพชรบุรี` is `phet-cha-buri`. No letter writes that vowel,
//! and Thai compounds of the same letters have none: `เพชรเกษม` is
//! `phet-kasem`. The module reads a short list of word parts as words:
//!
//! | Thai | Latin | Rule |
//! | --- | --- | --- |
//! | `ราชบุรี` `กาญจนบุรี` `กาฬสินธุ์` | `ratchaburi` `kanchanaburi` `kalasin` | a part of the list in [`rule`] is read with its joining vowel where a syllable follows it |
//! | `ธนพล` `ณัฐพล` `นพดล` `ศุภชัย` | `thanaphon` `natthaphon` `nopphadon` `supphachai` | the list holds the common first parts of given names |
//! | `เพชรบุรี` `ชัยภูมิ` `มหาสารคาม` `สระบุรี` | `phetchaburi` `chaiyaphum` `mahasarakham` `saraburi` | a part with two readings is on the list only before the words that decide: `ชัยนาท` is `chainat` |
//! | `เอกชัย` `กุลบุตร` | `ekkachai` `kunlabut` | some parts are read so at the start of a word only: `พลเอก` is `phon-ek`, and `สกุล` is `sakun` |
//! | `จระเข้` `พุทรา` `ศักราช` | `chorakhe` `phutsa` `sakkarat` | three whole words whose letters mislead the rules |
//! | `เทพมหานคร` `สกลนคร` `พนัสนิคม` | `thepmahanakhon` `sakonnakhon` `phanatnikhom` | `มหา` ("great"), `นคร` ("city"), and `นิคม` ("settlement") start a syllable wherever they stand ([`is_maha`], [`is_nakhon`], [`is_nikhom`]) |
//! | `ณ` | `na` | `ณ` on its own is the word "at" |
//!
//! Six more words are read by small rules because the standard gives them
//! as examples: `สามารถ`, `ปรารถนา`, `พรหม`, `จริง`, `บวร`, and `ก็`.
//!
//! What the module does not do:
//!
//! - It adds no space between words: `กรุงเทพ` is `krungthep`. It writes
//!   a hyphen where rule 3 asks for one, also where the standard would
//!   write a space: `ร้อยเอ็ด` is `roi-et`, and the province is `Roi Et`.
//! - It knows the unwritten `a` that joins the parts of a Pali or Sanskrit
//!   compound only for the parts of the list in [`rule`]. `ชนบท` is
//!   `chonbot`, not `Chonnabot`, `รัฐบาล` is `ratban`, not `ratthaban`,
//!   and `เพชรรัตน์` is `phetrat`, not `Phetcharat`. Most wrong readings
//!   are of this kind.
//! - It does not know which reading a word has when it has two. `สระ` is
//!   `sa` (`สระแก้ว`, `Sa Kaeo`) and `sara` in `สระบุรี` alone. `สาร` is
//!   `san`, also in `สารบัญ`, `saraban`. `ชัย` is `chai`, also in
//!   `ชัยพฤกษ์`, `Chaiyaphruek`.
//! - A part of the list is read with its vowel also in the few words that
//!   have none: `เอกวาดอร์`, Ecuador, is `ekkawado`.
//! - A part that is read as a word at the start of a word only (`เอก`,
//!   `กุล`) is left to the rules after a title that is written without a
//!   space: `นายเอกชัย` is `nai-ekchai`.
//! - It doubles a final across the end of a word: `เทพนิมิต` is
//!   `thepphanimit`, and the subdistrict is `Thep Nimit`. Only before
//!   `นิคม` it does not.
//! - Words with a silent letter that no rule above covers are read letter
//!   by letter: `ลักษมณ์` is `laksom`, and the standard gives `lak`.
//! - `ฑ` is always `th`, never `d`: `บัณฑิต` is `banthit`.
//! - `แสดง`, `sadaeng`, is read `saedong`: a first consonant is read alone
//!   only before `ง น ม ย ร ล ว`.
//! - `ทร` is `s` also where it is not: `โทรศัพท์`, `thorasap`, is read
//!   `sosap`, and `ภัทรินทร์` is read `phatsin`. `ภัทร`, a common start of
//!   given names, is not on the list: `ภัทรพล` is `phatphon`.
//! - `ๆ` repeats one syllable, not a whole word: `ไฟไหม้ๆ` is
//!   `faimai mai`. It is left to the tables after a syllable of eight
//!   letters or more.
//! - `ฯ` is left to the tables. A shortened name is not written in full.
//! - Numbers are not read as words. Thai digits are left to the tables,
//!   and so is Lao.

use super::Spelled;
use super::Spelling;
use crate::engine::context::Shape;
use core::cell::Cell;

/// The sign for the short vowel `a`, written above a consonant.
const MAI_HAN_AKAT: char = '\u{e31}';
/// The sign for the vowel `i`, written above a consonant.
const SARA_I: char = '\u{e34}';
/// The sign for the long vowel `i`.
const SARA_II: char = '\u{e35}';
/// The sign for the short vowel `ue`.
const SARA_UE: char = '\u{e36}';
/// The sign for the long vowel `ue`.
const SARA_UEE: char = '\u{e37}';
/// The sign for the vowel `u`, written below a consonant.
const SARA_U: char = '\u{e38}';
/// The sign for the long vowel `u`.
const SARA_UU: char = '\u{e39}';
/// The dot below a consonant that says it has no vowel, in Pali texts.
const PHINTHU: char = '\u{e3a}';
/// The mark that shortens a vowel. RTGS does not write vowel length, but
/// the mark tells which vowel is meant.
const MAITAIKHU: char = '\u{e47}';
/// The first of the four tone marks.
const MAI_EK: char = '\u{e48}';
/// The last of the four tone marks.
const MAI_CHATTAWA: char = '\u{e4b}';
/// The mark that silences the consonant it sits on.
const THANTHAKHAT: char = '\u{e4c}';
/// The small circle above a consonant. With `า` after it, it is `am`.
const NIKHAHIT: char = '\u{e4d}';
/// A mark of old texts for two consonants said together.
const YAMAKKAN: char = '\u{e4e}';

/// The first place of the Thai block, U+0E00, holds no character. The
/// module writes it where there is none: no vowel sign on a consonant, and
/// no Thai letter at a place in the text. No rule names it, so it matches
/// none.
const NONE: char = '\u{e00}';

/// The bit of [`Letter::marks`] for a tone mark.
const TONE: u8 = 1;
/// The bit for the mark that shortens a vowel.
const SHORT: u8 = 2;
/// The bit for the mark `์`, which silences the consonant.
const KILLED: u8 = 4;
/// The bit for the small circle of `ำ`.
const NASAL: u8 = 8;
/// All the bits of [`Letter::marks`].
const MARKS: u8 = TONE | SHORT | KILLED | NASAL;

/// One consonant with the marks that are written on it.
#[derive(Clone, Copy, Debug)]
struct Letter {
    consonant: char,
    /// The vowel sign above or below the consonant, or [`NONE`].
    sign: char,
    /// The other marks on it, one bit each: `TONE`, `SHORT`, `KILLED`,
    /// and `NASAL`.
    marks: u8,
}

impl Letter {
    /// The character `scalar` with nothing written on it.
    const fn of(scalar: char) -> Self {
        Self {
            consonant: scalar,
            sign: NONE,
            marks: 0,
        }
    }

    /// The vowel sign above or below the consonant, if any.
    fn sign(self) -> Option<char> {
        (self.sign != NONE).then_some(self.sign)
    }

    /// Whether it carries a tone mark. A tone mark sits on the consonant
    /// that starts a syllable, and mostly on words that are Thai by origin.
    fn tone(self) -> bool {
        self.marks & TONE != 0
    }

    /// Whether it carries the mark that shortens a vowel.
    fn short(self) -> bool {
        self.marks & SHORT != 0
    }

    /// Whether the mark `์` silences it.
    fn killed(self) -> bool {
        self.marks & KILLED != 0
    }

    /// Whether it carries the small circle of `ำ`.
    fn nasal(self) -> bool {
        self.marks & NASAL != 0
    }

    /// Whether nothing is written on the consonant.
    fn plain(self) -> bool {
        self.sign == NONE && self.marks == 0
    }
}

/// The first character of `text` and the text after it.
fn split(text: &str) -> Option<(char, &str)> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    Some((first, scalars.as_str()))
}

/// Whether `scalar` is a consonant letter. `ฤ` and `ฦ` stand in the row of
/// the consonants, but they are vowels with an `r` or an `l` in them.
const fn is_consonant(scalar: char) -> bool {
    matches!(scalar, 'ก'..='ร' | 'ล' | 'ว'..='ฮ')
}

/// Whether `scalar` is a vowel that is written in front of its consonant.
fn is_lead(scalar: char) -> bool {
    matches!(scalar, 'เ'..='ไ')
}

/// Whether `scalar` is a Thai letter or mark that this module reads.
const fn is_thai(scalar: char) -> bool {
    matches!(scalar, 'ก'..=PHINTHU | 'เ'..=YAMAKKAN)
}

/// What a character is to the [`Scan`], which puts a consonant and the
/// marks on it together. Each kind is one bit above the bits of
/// [`Letter::marks`], so that one byte of [`BLOCK`] holds the kind of a
/// character and the mark that it sets.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    /// Not a letter or mark that this module reads.
    Foreign = 0,
    /// A consonant.
    Consonant = 0x10,
    /// A vowel sign above or below a consonant.
    Sign = 0x20,
    /// Any other mark on a consonant.
    Mark = 0x40,
    /// Any other character that the module reads: a vowel that is written
    /// on the line, `ฤ`, `ฯ`, `ๆ`.
    Other = 0x80,
}

/// What a character is to the scan.
const fn kind(scalar: char) -> Kind {
    match scalar {
        MAI_HAN_AKAT | SARA_I..=SARA_UU => Kind::Sign,
        PHINTHU | MAITAIKHU..=YAMAKKAN => Kind::Mark,
        _ if is_consonant(scalar) => Kind::Consonant,
        _ if is_thai(scalar) => Kind::Other,
        _ => Kind::Foreign,
    }
}

/// The bit of [`Letter::marks`] that the mark `scalar` sets. `PHINTHU` and
/// `YAMAKKAN` say nothing about the reading and set none.
const fn mark(scalar: char) -> u8 {
    match scalar {
        MAI_EK..=MAI_CHATTAWA => TONE,
        MAITAIKHU => SHORT,
        THANTHAKHAT => KILLED,
        NIKHAHIT => NASAL,
        _ => 0,
    }
}

/// The entry of [`BLOCK`] for the character at `offset` of the Thai block.
/// The low byte holds its kind and, for a mark, the bit of
/// [`Letter::marks`] that it sets. The high byte holds `offset`. The entry
/// is zero for a character that the module does not read.
const fn class(offset: u16) -> u16 {
    match char::from_u32(0xe00 | offset as u32) {
        Some(scalar) if is_thai(scalar) => {
            offset << 8 | (kind(scalar) as u16 | mark(scalar) as u16)
        }
        _ => 0,
    }
}

/// A table with one entry for each of the 128 places of the Thai block,
/// in their order, where `$entry` gives the entry of a place. The places
/// are written out because the lints of the crate forbid `table[place]`,
/// also where it is computed at compile time, and a `const fn` of Rust
/// 1.81 has no other way to fill an array in a loop.
macro_rules! block {
    ($entry:ident; $($offset:literal)*) => { [$($entry($offset)),*] };
    ($entry:ident) => {
        block!($entry;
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

/// One entry for each character of the Thai block, U+0E00 to U+0E7F.
///
/// A syllable looks at each of its characters several times, and at those
/// of the next syllable. To ask what a character is by a list of patterns
/// each time is slow. So the compiler works [`kind`] and [`mark`] out once
/// for every character, and the scan looks the answer up here. The two
/// functions stay the one place where the characters are described.
static BLOCK: [u16; 128] = block!(class);

/// The entry of [`BLOCK`] for the character that starts at `offset` in
/// `bytes`, the bytes of a text. It is zero for a character that the
/// module does not read and at the end of the text.
///
/// Every character of the Thai block is three bytes long. The first is
/// `0xE0`, the second is `0xB8` for the first half of the block and `0xB9`
/// for the second, and the low six bits of the third are the place in that
/// half. To read the bytes is quicker than to decode the character.
#[inline]
fn class_at(bytes: &[u8], offset: usize) -> u16 {
    let Some(&[first, half, low]) = bytes.get(offset..offset.wrapping_add(WIDTH)) else {
        return 0;
    };
    // The first two bytes at once: `0xE0`, and `0xB8` or `0xB9`.
    if u16::from_le_bytes([first, half]) & 0xfeff != 0xb8e0 {
        return 0;
    }
    let place = (half & 1) << 6 | (low & 0x3f);
    BLOCK.get(usize::from(place)).copied().unwrap_or(0)
}

/// The character at `place` of the Thai block. Place zero gives [`NONE`].
#[inline]
fn scalar(place: u8) -> char {
    char::from_u32(0xe00 | u32::from(place)).unwrap_or(NONE)
}

/// How many bytes a character of the Thai block takes.
const WIDTH: usize = 3;

/// A place in the text of a [`Scan`]: the number of a [`Unit`], from zero.
type Place = usize;

/// The place after `place`.
fn step(place: Place) -> Place {
    place.saturating_add(1)
}

/// The flag of a [`Unit`] that is a consonant.
const CONSONANT: u8 = 0x10;
/// The flag of a [`Unit`] that is one character: nothing follows the
/// consonant that belongs to it, not even a mark that says nothing.
const BARE: u8 = 0x20;
/// The flag of a [`Unit`] that was read from the text. An empty slot of
/// a [`Scan`] does not have it.
const READ: u8 = 0x80;

/// One step of the text, as the rules walk it: a consonant with the marks
/// on it, or one other character.
///
/// A unit is one number, so that the scan keeps it and hands it out in one
/// move. Its bits, from the lowest:
///
/// | Bits | Contents |
/// | --- | --- |
/// | 0 to 7 | The place in the Thai block of the consonant, or of the other character. Zero for a character that the module does not read, and for the end of the text |
/// | 8 to 15 | The place of the vowel sign on the consonant, or zero |
/// | 16 to 23 | The marks on the consonant, as [`Letter::marks`] holds them, and the flags `CONSONANT`, `BARE`, and `READ` |
/// | 32 to 47 | Where the unit ends: the offset in bytes from the start of the text. One call looks a few dozen characters ahead at most, so sixteen bits hold it |
#[derive(Clone, Copy, Debug)]
struct Unit(u64);

impl Unit {
    /// An empty slot of a scan.
    const UNREAD: Self = Self(0);

    /// Reads the unit that starts at `offset` in `bytes`, and moves
    /// `offset` to its end. `ahead` is the entry of [`BLOCK`] for the
    /// character at `offset`: to find the end of a unit is to look at the
    /// character after it, so each character is looked up once.
    ///
    /// A character that the module does not read takes no text: the unit
    /// is the end, and so is every unit after it.
    #[inline]
    fn read(bytes: &[u8], offset: &mut usize, ahead: &mut u16) -> Self {
        let first = *ahead;
        let mut end = *offset;
        let mut next = first;
        let mut flags = READ;
        let mut sign = 0;
        if first != 0 {
            end = end.wrapping_add(WIDTH);
            next = class_at(bytes, end);
            if first & Kind::Consonant as u16 != 0 {
                flags |= CONSONANT;
                // A consonant carries a vowel sign, a tone mark, and one
                // more mark at most. The bound keeps a unit from taking a
                // long row of marks.
                for _ in 0..4 {
                    if next & Kind::Sign as u16 != 0 && sign == 0 {
                        sign = next >> 8;
                    } else if next & Kind::Mark as u16 != 0 {
                        flags |= next as u8 & MARKS;
                    } else {
                        break;
                    }
                    end = end.wrapping_add(WIDTH);
                    next = class_at(bytes, end);
                }
            }
            if end == offset.wrapping_add(WIDTH) {
                flags |= BARE;
            }
        }
        *offset = end;
        *ahead = next;
        Self(
            u64::from(first >> 8)
                | u64::from(sign) << 8
                | u64::from(flags) << 16
                | u64::from(u16::try_from(end).unwrap_or(u16::MAX)) << 32,
        )
    }

    /// The place in the Thai block of the consonant, or of the other
    /// character. Zero for the end of the text.
    #[inline]
    fn place(self) -> u8 {
        self.0 as u8
    }

    /// The flags of the unit, with the marks on the consonant.
    #[inline]
    fn flags(self) -> u8 {
        (self.0 >> 16) as u8
    }

    /// The consonant, whatever is written on it, or the other character.
    /// It is [`NONE`] for a character that the module does not read and
    /// for the end of the text.
    #[inline]
    fn scalar(self) -> char {
        scalar(self.place())
    }

    /// The consonant with its marks. For another character, that
    /// character with nothing on it.
    #[inline]
    fn letter(self) -> Letter {
        Letter {
            consonant: self.scalar(),
            sign: scalar((self.0 >> 8) as u8),
            marks: self.flags() & MARKS,
        }
    }

    /// Whether the unit is a consonant.
    #[inline]
    fn is_consonant(self) -> bool {
        self.flags() & CONSONANT != 0
    }

    /// Whether the unit is one character.
    #[inline]
    fn bare(self) -> bool {
        self.flags() & BARE != 0
    }

    /// Where the unit ends: the offset in bytes from the start of the
    /// text.
    #[inline]
    fn end(self) -> usize {
        usize::from((self.0 >> 32) as u16)
    }

    /// Whether the text ends here, or goes on with a character that the
    /// module does not read.
    #[inline]
    fn ends(self) -> bool {
        self.place() == 0
    }
}

/// How many units a [`Scan`] keeps. In the names that the module was
/// measured on, one call in a thousand looks further ahead than eight
/// units, and one in twenty thousand further than twelve. Units beyond
/// these are read again each time a rule asks for one, which gives the
/// same answer more slowly.
const ROOM: usize = 12;

/// The text of one call, cut into units as far as the rules have looked.
///
/// The rules for one syllable ask many times what the next few consonants
/// are and what is written on them. The scan reads each unit from the text
/// once, when a rule first asks for it, and keeps it. A rule names a unit
/// by its [`Place`] and gets it with one load.
struct Scan<'text> {
    text: &'text str,
    /// The units that were read, in the order of the text, and empty
    /// slots after them.
    units: [Cell<Unit>; ROOM],
    /// How many units were read into `units`.
    count: Cell<usize>,
    /// Where the next unit starts: the offset in bytes from the start of
    /// the text.
    offset: Cell<usize>,
    /// The entry of [`BLOCK`] for the character at `offset`.
    ahead: Cell<u16>,
}

impl<'text> Scan<'text> {
    /// A scan of `text`, with nothing read yet.
    fn new(text: &'text str) -> Self {
        Self {
            text,
            units: [const { Cell::new(Unit::UNREAD) }; ROOM],
            count: Cell::new(0),
            offset: Cell::new(0),
            ahead: Cell::new(class_at(text.as_bytes(), 0)),
        }
    }

    /// The unit at `at`. After the end of the Thai text, every unit is
    /// that end.
    #[inline]
    fn unit(&self, at: Place) -> Unit {
        if let Some(slot) = self.units.get(at) {
            let unit = slot.get();
            if unit.flags() & READ != 0 {
                return unit;
            }
        }
        self.read_to(at)
    }

    /// Reads on in the text until the unit at `at`, and returns it.
    #[inline(never)]
    fn read_to(&self, at: Place) -> Unit {
        let bytes = self.text.as_bytes();
        let mut place = self.count.get();
        let mut offset = self.offset.get();
        let mut ahead = self.ahead.get();
        loop {
            let unit = Unit::read(bytes, &mut offset, &mut ahead);
            // A unit that the scan has no room for is not kept, and the
            // scan stays where it is. The next rule that asks for the
            // unit reads on from there again.
            if let Some(slot) = self.units.get(place) {
                slot.set(unit);
                self.count.set(step(place));
                self.offset.set(offset);
                self.ahead.set(ahead);
            }
            if place >= at {
                return unit;
            }
            place = step(place);
        }
    }

    /// The character at `at`: a consonant, whatever is written on it, or a
    /// vowel or a mark that stands on its own. It is [`NONE`] where the
    /// text ends or goes on with a character that the module does not
    /// read.
    #[inline]
    fn scalar(&self, at: Place) -> char {
        self.unit(at).scalar()
    }

    /// The consonant at `at` with the marks on it, and the place after it.
    #[inline]
    fn letter(&self, at: Place) -> Option<(Letter, Place)> {
        let unit = self.unit(at);
        unit.is_consonant().then(|| (unit.letter(), step(at)))
    }

    /// Whether the text at `at` is the characters `first` and `second`,
    /// one right after the other.
    #[inline]
    fn starts_with(&self, at: Place, first: char, second: char) -> bool {
        let unit = self.unit(at);
        unit.scalar() == first && unit.bare() && self.scalar(step(at)) == second
    }

    /// Where the unit at `at` starts: the offset in bytes from the start
    /// of the text. `at` is a place that a rule has reached, which is never
    /// past the end of the Thai text.
    fn offset(&self, at: Place) -> usize {
        at.checked_sub(1).map_or(0, |last| self.unit(last).end())
    }

    /// The text from the unit at `at` on.
    fn text(&self, at: Place) -> &'text str {
        self.text.get(self.offset(at)..).unwrap_or_default()
    }

    /// The character that follows the first character of the unit at
    /// `at`: a mark on it, or the first character of the next unit.
    #[inline]
    fn second(&self, at: Place) -> char {
        let offset = self.offset(at).saturating_add(WIDTH);
        scalar((class_at(self.text.as_bytes(), offset) >> 8) as u8)
    }

    /// The text of the units from `from` up to `to`.
    fn between(&self, from: Place, to: Place) -> &'text str {
        self.text
            .get(self.offset(from)..self.offset(to))
            .unwrap_or_default()
    }

    /// The place where `rest` starts, which is the end of the text of the
    /// scan. `None` where it starts inside a unit, with a mark that
    /// belongs to the consonant in front of it.
    fn place(&self, rest: &str) -> Option<Place> {
        let offset = self.text.len().checked_sub(rest.len())?;
        let mut at = 0;
        loop {
            let start = self.offset(at);
            if start >= offset {
                return (start == offset).then_some(at);
            }
            if self.unit(at).ends() {
                return None;
            }
            at = step(at);
        }
    }
}

/// The spelling of a consonant at the start of a syllable, by table I of
/// the standard. `อ` carries a vowel and has no sound of its own.
fn initial(consonant: char) -> &'static str {
    match consonant {
        'ก' => "k",
        'ข' | 'ฃ' | 'ค' | 'ฅ' | 'ฆ' => "kh",
        'ง' => "ng",
        'จ' | 'ฉ' | 'ช' | 'ฌ' => "ch",
        'ซ' | 'ศ' | 'ษ' | 'ส' => "s",
        'ญ' | 'ย' => "y",
        'ฎ' | 'ด' => "d",
        'ฏ' | 'ต' => "t",
        'ฐ' | 'ฑ' | 'ฒ' | 'ถ' | 'ท' | 'ธ' => "th",
        'ณ' | 'น' => "n",
        'บ' => "b",
        'ป' => "p",
        'ผ' | 'พ' | 'ภ' => "ph",
        'ฝ' | 'ฟ' => "f",
        'ม' => "m",
        'ร' => "r",
        'ล' | 'ฬ' => "l",
        'ว' => "w",
        'ห' | 'ฮ' => "h",
        _ => "",
    }
}

/// The spelling of a consonant at the end of a syllable, by table I of the
/// standard. `ย` and `ว` end a syllable as the vowels `i` and `o`, which
/// [`Vowel::closing`] decides. Nothing is returned for them here, nor for
/// `ห อ ฮ`, which never end a syllable.
fn terminal(consonant: char) -> &'static str {
    match consonant {
        'ก' | 'ข' | 'ฃ' | 'ค' | 'ฅ' | 'ฆ' => "k",
        'ง' => "ng",
        'จ' | 'ฉ' | 'ช' | 'ฌ' | 'ซ' | 'ฎ' | 'ฏ' | 'ฐ' | 'ฑ' | 'ฒ' | 'ด' | 'ต' | 'ถ' | 'ท' | 'ธ'
        | 'ศ' | 'ษ' | 'ส' => "t",
        'ญ' | 'ณ' | 'น' | 'ร' | 'ล' | 'ฬ' => "n",
        'บ' | 'ป' | 'ผ' | 'ฝ' | 'พ' | 'ฟ' | 'ภ' => "p",
        'ม' => "m",
        _ => "",
    }
}

/// Whether `consonant` is a nasal, a liquid, or a glide. These follow
/// another consonant at the start of a syllable more easily than a stop
/// does, and they end a syllable more often.
fn is_sonorant(consonant: char) -> bool {
    matches!(
        consonant,
        'ง' | 'ญ' | 'ณ' | 'น' | 'ม' | 'ย' | 'ร' | 'ล' | 'ว' | 'ฬ'
    )
}

/// Whether `consonant` is `ศ ษ ส`. All three are `s` at the start of a
/// syllable and `t` at its end.
fn is_sibilant(consonant: char) -> bool {
    matches!(consonant, 'ศ' | 'ษ' | 'ส')
}

/// Whether `consonant` often ends a syllable: the eight final sounds of
/// Thai words as Thai words write them, and `ร ล ณ ญ` of loan words.
fn is_common_final(consonant: char) -> bool {
    matches!(
        consonant,
        'ก' | 'ง' | 'ด' | 'น' | 'บ' | 'ม' | 'ร' | 'ล' | 'ณ' | 'ญ'
    )
}

/// The spelling of two consonants that are said together at the start of a
/// syllable. The standard has no rule for them: each is spelled as an
/// initial. The first eleven are the clusters of Thai words. `บร บล ฟร ฟล`
/// come with loan words, such as `เบรก` and `ฟรี`. `ทร` is `s` when so
/// pronounced, by note A of table I, which [`onset`] decides.
#[inline]
fn cluster(first: char, second: char) -> Option<&'static str> {
    // Most pairs of consonants fail on the second, which is one test.
    if !matches!(second, 'ร' | 'ล' | 'ว') {
        return None;
    }
    cluster_with(first, second)
}

/// The spelling of the two consonants of [`cluster`], of which the second
/// is `ร`, `ล`, or `ว`.
fn cluster_with(first: char, second: char) -> Option<&'static str> {
    Some(match (first, second) {
        ('ก', 'ร') => "kr",
        ('ก', 'ล') => "kl",
        ('ก', 'ว') => "kw",
        ('ข' | 'ค', 'ร') => "khr",
        ('ข' | 'ค', 'ล') => "khl",
        ('ข' | 'ค', 'ว') => "khw",
        ('ต', 'ร') => "tr",
        ('ป', 'ร') => "pr",
        ('ป', 'ล') => "pl",
        ('พ', 'ร') => "phr",
        ('พ' | 'ผ', 'ล') => "phl",
        ('บ', 'ร') => "br",
        ('บ', 'ล') => "bl",
        ('ฟ', 'ร') => "fr",
        ('ฟ', 'ล') => "fl",
        ('ท', 'ร') => "thr",
        _ => return None,
    })
}

/// Whether `first` is a silent letter in front of `second`: `ห` before a
/// nasal, a liquid, or a glide (`หมู` is `mu`). The silent letter changes
/// the tone, which RTGS does not write.
fn is_silent_lead(first: char, second: char) -> bool {
    first == 'ห' && matches!(second, 'ง' | 'ญ' | 'น' | 'ม' | 'ย' | 'ร' | 'ล' | 'ว')
}

/// Whether `first` and `second` are the two halves of a doubled consonant
/// of Pali or Sanskrit: two stops made at the same place, as `ตต` and
/// `ทธ`, or a nasal and such a stop, as `ญจ` and `นท`. The first half
/// always ends a syllable, and the second half starts the next one.
fn is_conjunct(first: char, second: char) -> bool {
    let place = |consonant| match consonant {
        'ก' | 'ข' | 'ค' | 'ฆ' => 1,
        'จ' | 'ฉ' | 'ช' | 'ฌ' => 2,
        'ฏ' | 'ฐ' | 'ฑ' | 'ฒ' => 3,
        'ต' | 'ถ' | 'ท' | 'ธ' => 4,
        'ป' | 'ผ' | 'พ' | 'ภ' | 'บ' => 5,
        _ => 0,
    };
    let nasal = match first {
        'ง' => 1,
        'ญ' => 2,
        'ณ' => 3,
        'น' => 4,
        'ม' => 5,
        _ => 0,
    };
    // `กก` and `บบ` are a syllable of a Thai word: `kok`.
    let thai = first == second && matches!(first, 'ก' | 'บ');
    let stops = place(first) != 0 && place(first) == place(second) && !thai;
    let nasal_and_stop = nasal != 0 && nasal == place(second);
    stops || nasal_and_stop || (first == 'ษ' && second == 'ฐ')
}

/// What stands at a place, seen from the syllable before it.
#[derive(Clone, Copy, Debug)]
enum Ahead {
    /// No Thai letter: the word ends.
    End,
    /// A vowel that is written in front of its consonant, or `ฤ`. A new
    /// syllable starts here for certain.
    Start,
    /// A consonant with its marks, and the place after it.
    Letter(Letter, Place),
}

/// Looks at the unit at `at`.
#[inline]
fn ahead(scan: &Scan<'_>, at: Place) -> Ahead {
    let unit = scan.unit(at);
    let scalar = unit.scalar();
    if unit.is_consonant() {
        Ahead::Letter(unit.letter(), step(at))
    } else if is_lead(scalar) || matches!(scalar, 'ฤ' | 'ฦ') {
        Ahead::Start
    } else {
        Ahead::End
    }
}

/// Whether the text at `at` is `รร`, the two letters that stand for the
/// vowel `a` or for `an`. Nothing is written on the first, and the second
/// must carry no vowel of its own: `นครราชสีมา` has two `ร` that are plain
/// consonants.
#[inline]
fn is_double_r(scan: &Scan<'_>, at: Place) -> bool {
    let first = scan.unit(at);
    if first.scalar() != 'ร' || !first.bare() {
        return false;
    }
    match scan.letter(step(at)) {
        Some((second, after)) => {
            second.consonant == 'ร' && second.plain() && !starts_with_vowel(scan, after)
        }
        None => false,
    }
}

/// Whether one of the vowels that are written as a character of their own
/// after the consonant stands at `at`: `ะ า ำ`.
#[inline]
fn starts_with_vowel(scan: &Scan<'_>, at: Place) -> bool {
    matches!(scan.scalar(at), 'ะ' | 'า' | 'ำ')
}

/// Whether `อ` stands at `at` in its role as the vowel `o`, as in `นอน`.
/// That is an `อ` with nothing written on it and no vowel after it.
/// Before a second `อ` it is a consonant, and the second is its vowel:
/// `นกออก` is `nok-ok`. Returns the place after the `อ`.
#[inline]
fn is_vowel_o(scan: &Scan<'_>, at: Place) -> Option<Place> {
    let (letter, rest) = scan.letter(at)?;
    if letter.consonant != 'อ' || !letter.plain() || starts_with_vowel(scan, rest) {
        return None;
    }
    let bearer = matches!(scan.letter(rest), Some((next, after))
        if next.consonant == 'อ' && next.plain() && !starts_with_vowel(scan, after));
    (!bearer).then_some(rest)
}

/// Whether a consonant is written with a vowel of its own, so that it
/// starts a syllable for certain. `rest` is the place after the consonant.
#[inline]
fn is_vocal(scan: &Scan<'_>, letter: Letter, rest: Place) -> bool {
    if letter.sign != NONE || letter.marks & (TONE | SHORT | NASAL) != 0 {
        return true;
    }
    // Each vowel that follows a consonant starts with a character of its
    // own, so one look at the next unit tells whether to ask further.
    match scan.scalar(rest) {
        'ะ' | 'า' | 'ำ' => true,
        'อ' | 'ร' | 'ฤ' => is_vowel_in_letters(scan, letter.consonant, rest),
        _ => false,
    }
}

/// Whether a vowel that is written with a letter stands at `rest` and
/// belongs to `consonant`, which stands in front of it: `อ`, `รร`, or `ฤ`.
fn is_vowel_in_letters(scan: &Scan<'_>, consonant: char, rest: Place) -> bool {
    is_vowel_o(scan, rest).is_some()
        || is_double_r(scan, rest)
        || takes_vowel_letter(scan, consonant, rest)
}

/// Whether the vowel `ฤ` at `rest` belongs to `consonant`, which stands
/// in front of it, as in `พฤกษ์`, `phruek`, and `หฤทัย`, `haruethai`. It
/// does after the consonants that Sanskrit words write it with. The word
/// `ฤทธิ์` starts with it and follows the end of a syllable: `สมฤทธิ์` is
/// `som-rit`.
fn takes_vowel_letter(scan: &Scan<'_>, consonant: char, rest: Place) -> bool {
    if scan.scalar(rest) != 'ฤ' {
        return false;
    }
    let rit = matches!(scan.letter(step(rest)), Some((next, beyond))
        if next.consonant == 'ท' && next.plain() && scan.scalar(beyond) == 'ธ');
    !rit && matches!(
        consonant,
        'ก' | 'ค' | 'ต' | 'ท' | 'น' | 'ป' | 'พ' | 'ศ' | 'ส' | 'ห'
    )
}

/// Whether a consonant starts a syllable for certain: it has a written
/// vowel, on its own or as the first of two consonants that are said
/// together, or it starts one of the few shapes without a vowel sign that
/// are sure. `rest` is the place after the consonant.
fn heads(scan: &Scan<'_>, letter: Letter, rest: Place) -> bool {
    if letter.killed() {
        return false;
    }
    let one = letter.consonant;
    if !letter.plain()
        || is_vocal(scan, letter, rest)
        || (one == 'ม' && is_maha(scan, letter, rest))
        || (one == 'น' && is_nakhon(scan, letter, rest))
    {
        return true;
    }
    match scan.letter(rest) {
        Some((second, _)) if second.killed() => false,
        Some((second, after)) => {
            let two = second.consonant;
            // `รร` follows one consonant, never two that are said together.
            let vocal =
                || (!second.plain() || is_vocal(scan, second, after)) && !is_double_r(scan, after);
            let ua = || second.plain() && is_plain_ua(scan, after);
            let closed = || {
                second.plain()
                    && two != 'ว'
                    && (is_plain_closed(scan, after) || scan.starts_with(after, 'ห', 'ม'))
            };
            // `หลง`: a `ห` before these letters is silent, and starts a
            // syllable whatever follows.
            is_silent_lead(one, two)
                || (cluster(one, two).is_some() && (vocal() || ua() || closed()))
                || is_silent_r(scan, one, second, after, false)
                || (matches!(one, 'ศ' | 'ส') && two == 'ร' && ua())
                || (two == 'ว' && is_plain_ua(scan, rest))
        }
        None => false,
    }
}

/// Whether `first` is the `ม` of `มหา` or `มโห`, the Sanskrit word for
/// "great" that starts many names: `maha`. This `ม` is read alone, with
/// `a`, also after a syllable that it could end: `เทพมหานคร` is
/// `thep-maha-nakhon`. `rest` is the place after it.
fn is_maha(scan: &Scan<'_>, first: Letter, rest: Place) -> bool {
    if first.consonant != 'ม' || !first.plain() {
        return false;
    }
    let lead = (scan.scalar(rest) == 'โ').then_some(step(rest));
    match scan.letter(lead.unwrap_or(rest)) {
        Some((second, after)) => {
            second.consonant == 'ห'
                && second.plain()
                && (lead.is_some() || scan.scalar(after) == 'า')
        }
        None => false,
    }
}

/// Whether `first` is the `น` of `นคร`, "city", which is `nakhon` and
/// stands in many names of places. It starts a syllable also after a
/// consonant that it could follow in one: `สกลนคร` is `sakon-nakhon`.
/// `rest` is the place after it. `นครบ` could be `น` and `ครบ`.
fn is_nakhon(scan: &Scan<'_>, first: Letter, rest: Place) -> bool {
    if first.consonant != 'น' || !first.plain() || !scan.starts_with(rest, 'ค', 'ร') {
        return false;
    }
    // A mark or a vowel after the `ร` makes another word of the letters.
    let r = step(rest);
    let after = step(r);
    let next = scan.scalar(after);
    let written = !scan.unit(r).bare() || (!is_consonant(next) && !is_lead(next) && is_thai(next));
    !written && !is_double_r(scan, r) && !is_plain_closed(scan, after)
}

/// Whether `first` is the `นิ` of `นิคม`, "settlement", a word of many
/// names of places. A final in front of it is not said twice: `พนัสนิคม`
/// is `phanat-nikhom`. `rest` is the place after it.
fn is_nikhom(scan: &Scan<'_>, first: Letter, rest: Place) -> bool {
    first.consonant == 'น' && first.sign() == Some(SARA_I) && scan.starts_with(rest, 'ค', 'ม')
}

/// Whether a `ว` stands at `at` that is `ua` for certain: a bare consonant
/// follows it, and then the end of the word or a consonant with a written
/// vowel. `ขุนยวม` is `khun-yuam`. This is the part of [`medial_ua`] that
/// needs no long look ahead.
fn is_plain_ua(scan: &Scan<'_>, at: Place) -> bool {
    let Some((glide, rest)) = scan.letter(at) else {
        return false;
    };
    if glide.consonant != 'ว' || !glide.plain() {
        return false;
    }
    match scan.letter(rest) {
        Some((last, after)) => {
            closes_ua(last.consonant)
                && last.plain()
                && !is_vocal(scan, last, after)
                && match ahead(scan, after) {
                    // `วงศ์` is `wong`.
                    Ahead::Letter(next, beyond) => {
                        !next.killed() && (!next.plain() || is_vocal(scan, next, beyond))
                    }
                    _ => true,
                }
        }
        None => false,
    }
}

/// Whether the final consonant of a syllable that two consonants said
/// together have started stands at `at`, for certain: one of `ก ง ด น บ ม`
/// and then the end of the word or a consonant with a written vowel.
/// `ลมกรด` is `lom-krot`. This is the part of [`closes_cluster`] that needs
/// no long look ahead.
fn is_plain_closed(scan: &Scan<'_>, at: Place) -> bool {
    match scan.letter(at) {
        Some((last, after)) => {
            is_plain_final(last.consonant)
                && last.plain()
                && !is_vocal(scan, last, after)
                && match ahead(scan, after) {
                    Ahead::Letter(next, beyond) => !next.plain() || is_vocal(scan, next, beyond),
                    _ => true,
                }
        }
        None => false,
    }
}

/// Whether `consonant` ends a syllable with the vowel `ua` that is written
/// `ว`: `สวน` `ดวง` `บวช`. These are the finals of the Thai words with
/// that vowel. Before another consonant, `ว` starts a syllable: `นวพล`.
fn closes_ua(consonant: char) -> bool {
    matches!(
        consonant,
        'ก' | 'ง' | 'จ' | 'ช' | 'ด' | 'น' | 'บ' | 'ม' | 'ย' | 'ร' | 'ล' | 'ญ'
    )
}

/// How a row of consonants without vowel signs ends.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Stop {
    /// The word ends, a silenced consonant follows, or a vowel that is
    /// written in front of the next syllable.
    Edge,
    /// A consonant that starts a syllable for certain follows.
    Head,
}

/// The longest row of bare consonants that [`row`] counts. A longer row is
/// not a word, and the bound keeps the look ahead short.
const ROW_LIMIT: u8 = 7;

/// Counts the consonants from `at` on that carry nothing and are followed
/// by no vowel, and says how the row ends. A consonant in front of a
/// silenced `ร`, as in `ศาสตร์`, is silent with it and ends the row,
/// unless it is the first of the row.
fn row(scan: &Scan<'_>, at: Place) -> (u8, Stop) {
    row_after(scan, 0, at)
}

/// Counts as [`row`] does, for a row whose first `count` consonants stand
/// in front of `at`.
fn row_after(scan: &Scan<'_>, count: u8, at: Place) -> (u8, Stop) {
    let mut count = count;
    let mut at = at;
    while count < ROW_LIMIT {
        let Ahead::Letter(letter, rest) = ahead(scan, at) else {
            return (count, Stop::Edge);
        };
        if letter.killed() {
            return (count, Stop::Edge);
        }
        if heads(scan, letter, rest) {
            return (count, Stop::Head);
        }
        let silent_r =
            matches!(scan.letter(rest), Some((next, _)) if next.consonant == 'ร' && next.killed());
        if count > 0 && silent_r {
            return (count, Stop::Edge);
        }
        count = count.saturating_add(1);
        at = rest;
    }
    (count, Stop::Head)
}

/// The place after a silenced consonant at `at`, if there is one. A vowel
/// sign on it is silent too: `สิทธิ์` is `sit`.
#[inline]
fn silent_one(scan: &Scan<'_>, at: Place) -> Option<Place> {
    let (letter, rest) = scan.letter(at)?;
    letter.killed().then_some(rest)
}

/// The place after two silent consonants at `at`: the second carries the
/// mark `์`, and the first belongs to it, as in `จันทร์` and `ลักษณ์`. The
/// first may carry `ิ` or `ุ`, as in `กษัตริย์`.
fn silent_pair(scan: &Scan<'_>, at: Place) -> Option<Place> {
    let (first, rest) = scan.letter(at)?;
    let quiet = first.plain()
        || (matches!(first.sign(), Some(SARA_I | SARA_U)) && !first.tone() && !first.killed());
    if !quiet {
        return None;
    }
    silent_one(scan, rest)
}

/// Skips the silent consonants that follow the end of a syllable: those
/// that the mark `์` silences, and `ตร` without the mark, as in `พักตร`.
/// No Thai word ends in `ตร` that is said.
fn skip_silent(scan: &Scan<'_>, at: Place) -> Place {
    let marked = silent_one(scan, at).or_else(|| silent_pair(scan, at));
    let unmarked = || {
        let (t, rest) = scan.letter(at)?;
        let (r, after) = scan.letter(rest)?;
        let silent = t.consonant == 'ต'
            && t.plain()
            && r.consonant == 'ร'
            && r.plain()
            && !is_vocal(scan, r, after)
            && !matches!(row(scan, after), (1, _));
        silent.then_some(after)
    };
    marked.or_else(unmarked).unwrap_or(at)
}

/// Whether a final consonant may be followed by a glide of the vowel.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Glide {
    /// The letter does not end a syllable with this vowel.
    No,
    /// It does, at the end of a word and under a tone mark. Elsewhere the
    /// letter more often starts the next syllable: `เทวดา` is `thewada`.
    Edge,
    /// It does, wherever a final consonant could stand.
    Any,
}

/// How a vowel takes a final consonant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Close {
    /// The syllable ends with the vowel: `ไ` and `ำ`.
    Never,
    /// A consonant may follow in the syllable.
    May,
    /// The vowel is written this way only before a final consonant: `ั`.
    Must,
}

/// One vowel of table II of the standard, with what the module needs to
/// know to find the end of its syllable.
#[derive(Clone, Copy, Debug)]
struct Vowel {
    /// The Latin letters.
    latin: &'static str,
    close: Close,
    /// Whether `ย` after the vowel is its glide `i`: `าย` is `ai`.
    y: Glide,
    /// Whether `ว` after the vowel is its glide `o`: `าว` is `ao`.
    w: Glide,
    /// Whether the vowel is short, or is `ฤ` or `รร`. After such a vowel a
    /// stop of a Pali or Sanskrit word can end the syllable and start the
    /// next one.
    short: bool,
    /// Whether the vowel is one of the signs `ิ ี ึ ื ุ ู`. A plain `ร`
    /// after them starts a syllable: `วีรพล` is `wiraphon`.
    high: bool,
    /// Whether the vowel is `า`.
    long_a: bool,
    /// Whether the vowel is `เ-ีย`.
    ia: bool,
    /// Whether the vowel is `รร`, which is `an` when no consonant follows.
    double_r: bool,
}

impl Vowel {
    /// A vowel with the given letters that takes a final consonant in the
    /// given way, and no glide.
    const fn new(latin: &'static str, close: Close) -> Self {
        Self {
            latin,
            close,
            y: Glide::No,
            w: Glide::No,
            short: false,
            high: false,
            long_a: false,
            ia: false,
            double_r: false,
        }
    }

    /// A vowel that ends its syllable.
    const fn open(latin: &'static str) -> Self {
        Self::new(latin, Close::Never)
    }

    /// The vowel with `ย` as a glide.
    const fn with_y(mut self, glide: Glide) -> Self {
        self.y = glide;
        self
    }

    /// The vowel with `ว` as a glide.
    const fn with_w(mut self, glide: Glide) -> Self {
        self.w = glide;
        self
    }

    /// Whether the vowel is the `o` that is not written.
    fn short_o(self) -> bool {
        self.latin == "o" && self.close == Close::Must && self.short
    }

    /// The vowel, marked as short.
    const fn short(mut self) -> Self {
        self.short = true;
        self
    }

    /// The vowel, marked as one of the signs for `i`, `ue`, and `u`.
    const fn high(mut self) -> Self {
        self.high = true;
        self
    }

    /// The letters that `consonant` adds when it ends a syllable with this
    /// vowel, and nothing if it cannot. `edge` says that the consonant is
    /// the last letter of a word or that the syllable has a tone mark.
    fn closing(self, consonant: char, edge: bool) -> &'static str {
        let glide = |glide, latin| match glide {
            Glide::Any => latin,
            Glide::Edge if edge => latin,
            _ => "",
        };
        match consonant {
            'ย' => glide(self.y, "i"),
            'ว' => glide(self.w, "o"),
            _ => terminal(consonant),
        }
    }
}

/// The start of a syllable.
#[derive(Clone, Copy, Debug)]
struct Onset {
    /// A first consonant that is read on its own, with `a`, in front of
    /// the consonant that carries the vowel: the `ฉ` of `เฉลิม`, `chaloem`.
    alone: Option<char>,
    /// The Latin letters of the consonants that start the syllable.
    latin: &'static str,
    /// The consonant that carries the vowel signs and the tone mark: the
    /// last consonant of the onset.
    carrier: Letter,
    /// The place after the onset.
    rest: Place,
    /// Whether the onset is two consonants, so that an unwritten vowel
    /// after them is `o` before a final consonant: `กรม`, `หมด`.
    pair: bool,
}

/// What the consonants at the start of a syllable are.
#[derive(Clone, Copy, Debug)]
enum Start {
    /// The onset of a syllable.
    Onset(Onset),
    /// A consonant that is read on its own, with `a`: the `ส` of `สบาย`.
    /// The next call reads the syllable after it, which starts at the
    /// place given.
    Alone(char, Place),
}

impl Onset {
    /// Writes the Latin letters of the onset.
    fn write(self, latin: &mut Spelling) {
        if let Some(consonant) = self.alone {
            alone(latin, consonant);
        }
        latin.push(self.latin);
    }
}

/// Writes the Latin letters of a consonant that is read on its own, with
/// the unwritten vowel `a`. `บ` alone is `bo` in the examples of the
/// standard: `บริษัท` is `borisat`, and `บวร` is `bowon`.
fn alone(latin: &mut Spelling, consonant: char) {
    latin.push(initial(consonant));
    latin.push(if consonant == 'บ' { "o" } else { "a" });
}

/// Whether `ร` after `first` is silent at the start of a syllable. It is
/// after `ศ ส ซ` in words that are Thai by custom: with a tone mark
/// (`สร้าง`, `เศร้า`), in `ศรี`, in `สระ`, and when a vowel is written in
/// front (`เสริม`, `เศรษฐ`). The standard gives `จริง`, `ching`.
///
/// `second` is the letter `ร` with its marks, `rest` is the place after
/// it, and `lead` says that a vowel is written in front.
#[inline]
fn is_silent_r(scan: &Scan<'_>, first: char, second: Letter, rest: Place, lead: bool) -> bool {
    if second.consonant != 'ร' || second.killed() || !matches!(first, 'ศ' | 'ส' | 'ซ' | 'จ')
    {
        return false;
    }
    match first {
        'ศ' | 'ส' | 'ซ' => {
            lead || second.tone()
                || (first == 'ศ' && second.sign() == Some(SARA_II))
                || (first == 'ส' && second.plain() && scan.scalar(rest) == 'ะ')
        }
        'จ' => {
            second.sign() == Some(SARA_I)
                && matches!(scan.letter(rest), Some((third, _)) if third.consonant == 'ง' && third.plain())
        }
        _ => false,
    }
}

/// Whether a first consonant can be read on its own, with `a`, in front
/// of a syllable whose vowel is written before both: `เฉลิม` is
/// `chaloem`, `แสวง` is `sawaeng`. These are the consonants of the high
/// class and a few others that Thai words use this way.
fn is_prefix(consonant: char) -> bool {
    matches!(
        consonant,
        'ข' | 'ฉ' | 'ถ' | 'ผ' | 'ฝ' | 'ศ' | 'ษ' | 'ส' | 'จ' | 'ต' | 'ช' | 'ท' | 'พ'
    )
}

/// The Latin letters for `ทร` at the start of a syllable. Note A of table
/// I: "Combination ทร is romanized s if so pronounced". It is `s` in Thai
/// words (`ทราย`, `ทรง`, `ทรัพย์`), and `thr` in the ending `ทรา` of
/// Sanskrit words (`จันทรา`, `อินทรา`). `second` is the `ร`, and `rest` is
/// the place after it.
fn thr(scan: &Scan<'_>, second: Letter, rest: Place) -> &'static str {
    let open_a = second.plain()
        && scan.scalar(rest) == 'า'
        && !matches!(ahead(scan, step(rest)), Ahead::Letter(next, beyond)
            if next.plain() && !heads(scan, next, beyond));
    if open_a {
        "thr"
    } else {
        "s"
    }
}

/// Whether `consonant` ends a syllable in Thai words. The clusters of
/// [`cluster`] take an unwritten `o` only before one of these: `กรม`,
/// `ตรง`. Before another consonant, `พร` is `phon`: `พรสวรรค์`.
fn is_plain_final(consonant: char) -> bool {
    matches!(consonant, 'ก' | 'ง' | 'ด' | 'น' | 'บ' | 'ม')
}

/// Reads the consonants that start a syllable. `lead` is the vowel written
/// in front of them, if any, and the first consonant stands at `at`.
fn onset(scan: &Scan<'_>, lead: Option<char>, at: Place) -> Option<Start> {
    let (first, rest) = scan.letter(at)?;
    let single = Start::Onset(Onset {
        alone: None,
        latin: initial(first.consonant),
        carrier: first,
        rest,
        pair: false,
    });
    if !first.plain() || starts_with_vowel(scan, rest) {
        return Some(single);
    }
    if lead.is_none() && is_double_r(scan, rest) {
        return Some(single);
    }
    let Some((second, after)) = scan.letter(rest) else {
        return Some(single);
    };
    if second.killed() {
        return Some(single);
    }
    let pair = |latin: &'static str| {
        Some(Start::Onset(Onset {
            alone: None,
            latin,
            carrier: second,
            rest: after,
            pair: true,
        }))
    };
    let (one, two) = (first.consonant, second.consonant);
    let Some(lead) = lead else {
        // No vowel is written in front.
        if second.plain() && !is_vocal(scan, second, after) {
            // Nor on the second consonant.
            let ua = medial_ua(scan, after).is_some();
            if one == 'ห'
                && matches!(two, 'ญ' | 'น' | 'ม' | 'ย' | 'ร' | 'ล')
                && !is_nakhon(scan, second, after)
            {
                // `หมด` is `mot`. A `ห` before the last consonant of a
                // word starts the syllable itself: `หน` would be `hon`.
                if ua || matches!(row(scan, after), (1.., _)) {
                    return pair(initial(two));
                }
            }
            if matches!(one, 'ศ' | 'ส') && two == 'ร' && ua {
                // `สรวง` is `suang`.
                return pair("s");
            }
            if let Some(latin) = cluster(one, two).filter(|_| two != 'ว') {
                let latin = if one == 'ท' { "s" } else { latin };
                // `กรวด` is `kruat`, `กรม` is `krom`, `พรหม` is `phrom`.
                // `ทรง` is `song` before any syllable.
                let song = one == 'ท'
                    && matches!(scan.letter(after), Some((third, beyond))
                        if third.consonant == 'ง' && third.plain() && !is_vocal(scan, third, beyond));
                if ua || song || closes_cluster(scan, after) {
                    return pair(latin);
                }
            }
            return Some(single);
        }
        if one == 'อ' && two == 'ย' {
            // `อย่า อยู่ อย่าง อยาก`, the four words with a silent `อ`.
            let yak = second.plain()
                && scan.scalar(after) == 'า'
                && matches!(scan.letter(step(after)), Some((last, _))
                    if last.consonant == 'ก' && last.plain());
            if second.tone() || yak {
                return pair("y");
            }
        }
        if is_silent_lead(one, two) {
            return pair(initial(two));
        }
        if is_silent_r(scan, one, second, after, false) {
            return pair(initial(one));
        }
        if let Some(latin) = cluster(one, two) {
            // `บริษัท` is `bo-ri-sat`, and `กวรรณ` is not a syllable. Nor
            // is a consonant in front of a word part of the list:
            // `พิงคราชนิเวศน์` is `phing-kha-ratcha-niwet`.
            let bori = one == 'บ' && second.sign() == Some(SARA_I);
            let apart = || stands_apart(scan, at, rest);
            if !bori && !is_double_r(scan, after) && !apart() {
                return pair(if one == 'ท' {
                    thr(scan, second, after)
                } else {
                    latin
                });
            }
        }
        return Some(Start::Alone(one, rest));
    };
    // A vowel is written in front. The signs on the second consonant say
    // whether the vowel belongs to both consonants or to the first alone.
    let fits = match (lead, second.sign()) {
        (_, None) => true,
        ('เ', Some(SARA_I | SARA_UEE)) => true,
        ('เ', Some(SARA_II)) => {
            matches!(scan.letter(after), Some((glide, _)) if glide.consonant == 'ย' && !glide.killed())
        }
        _ => false,
    };
    if !fits || second.nasal() {
        return Some(single);
    }
    let marked = !second.plain();
    let silent_r = is_silent_r(scan, one, second, after, true);
    let together = cluster(one, two).is_some() || is_silent_lead(one, two) || silent_r;
    // What follows the second consonant: `-าะ`, `-า`, or neither.
    let (a, a_then_a) = match scan.scalar(after) {
        'า' => (true, scan.scalar(step(after)) == 'ะ'),
        'ำ' => (true, false),
        _ => (false, false),
    };
    if a && !a_then_a && !((together || (second.tone() && is_prefix(one))) && lead == 'เ') {
        // `เวลา` is `wela`. Only a true pair shares `เ-า`: `เขลา`.
        return Some(single);
    }
    if is_silent_lead(one, two) {
        // `แหน` is `nae`. But `แหง` is `haeng`, and `เหย` is `hoei`.
        let last = !marked
            && !a
            && matches!(two, 'ง' | 'ย')
            && !matches!(lead, 'ใ' | 'ไ')
            && !matches!(ahead(scan, after), Ahead::Letter(..))
            && scan.scalar(after) != 'ะ';
        return if last {
            Some(single)
        } else {
            pair(initial(two))
        };
    }
    if silent_r {
        return pair(initial(one));
    }
    if let Some(latin) = cluster(one, two) {
        // `เทวดา` and `เกวลิน`: a plain `ว` before a syllable is one too.
        let glide_alone = two == 'ว'
            && lead == 'เ'
            && !marked
            && matches!(ahead(scan, after), Ahead::Letter(next, beyond) if heads(scan, next, beyond));
        return if glide_alone {
            Some(single)
        } else {
            pair(if one == 'ท' { "s" } else { latin })
        };
    }
    // The first consonant on its own, with `a`: `เฉลิม` is `chaloem`.
    let shares = if marked {
        // `เ-็` cannot be written on one consonant alone: `เลม็ด`.
        is_prefix(one) || (one == 'ก' && two == 'ษ') || second.short()
    } else if matches!(lead, 'ใ' | 'ไ') {
        // `ไสว` is `sawai`. But `ไทย` and `ไสย` end in a silent `ย`.
        is_prefix(one)
            && is_sonorant(two)
            && two != 'ย'
            && !matches!(ahead(scan, after), Ahead::Letter(..))
    } else if a_then_a {
        // `เฉพาะ` is `chapho`.
        lead == 'เ' && is_prefix(one)
    } else if lead == 'เ' && is_vowel_o(scan, after).is_some() {
        // `เสมอ` is `samoe`. But `เทพอ-` is `thep` and a vowel.
        is_prefix(one) && is_sonorant(two)
    } else if lead == 'เ' && two != 'ย' && is_final_glide(scan, after) {
        // `เฉลย` is `chaloei`.
        is_prefix(one) && is_sonorant(two)
    } else {
        // `เขมร` is `khamen`, `เกษม` is `kasem`, and `เอนก` is `anek`: the
        // third consonant ends the syllable.
        let leads = (is_prefix(one) && one != 'พ' || one == 'อ') && is_sonorant(two);
        let third = match scan.letter(after) {
            Some((third, beyond)) if third.consonant == 'ต' && third.plain() => {
                matches!(row(scan, after), (1, _))
                    || matches!(scan.letter(beyond), Some((last, _))
                        if last.consonant == 'ร' && last.plain())
            }
            Some((third, beyond)) => {
                // `เชนทร์` is `chen`: the third consonant is silent. And
                // `แสงมณี` is `saeng-mani`: before another syllable the
                // third consonant must be `ก ง ด`, as in `แสวงหา`.
                let inside = one == 'ก' || matches!(third.consonant, 'ก' | 'ง' | 'ด');
                let last = match row(scan, after) {
                    (1, Stop::Edge) => true,
                    (1, Stop::Head) => inside,
                    _ => false,
                };
                last && silent_one(scan, beyond).is_none()
            }
            None => false,
        };
        (leads || (one == 'ก' && two == 'ษ')) && third
    };
    if shares {
        return Some(Start::Onset(Onset {
            alone: Some(one),
            latin: initial(two),
            carrier: second,
            rest: after,
            pair: false,
        }));
    }
    Some(single)
}

/// Whether a plain `ย` stands at `at` that no later syllable needs: the
/// end of `เ-ย`, which is `oei`.
fn is_final_glide(scan: &Scan<'_>, at: Place) -> bool {
    matches!(scan.letter(at), Some((glide, after))
        if glide.consonant == 'ย' && glide.plain() && !is_vocal(scan, glide, after))
}

/// Whether the consonant at `at` ends a syllable that two consonants said
/// together have started, as the `ม` of `กรม`. It does when it is the last
/// bare consonant of its row and ends syllables in Thai words. Before a
/// syllable with a written vowel it must be one of `ก ง ด บ ม`: `พรนภา` is
/// `phon-na-pha`. `พรหม` has a silent `ห`, and the standard names that
/// word.
fn closes_cluster(scan: &Scan<'_>, at: Place) -> bool {
    let Some((last, rest)) = scan.letter(at) else {
        return false;
    };
    if last.consonant == 'ห' && last.plain() {
        return matches!(scan.letter(rest), Some((m, after))
            if m.consonant == 'ม' && m.plain() && !is_vocal(scan, m, after));
    }
    match row(scan, at) {
        (1, Stop::Edge) => is_plain_final(last.consonant),
        (1, Stop::Head) => is_plain_final(last.consonant) && last.consonant != 'น',
        _ => false,
    }
}

/// The vowel `e`, written in front of the consonant.
const E: Vowel = Vowel::new("e", Close::May).with_w(Glide::Edge).short();
/// The vowel `ae`, written in front of the consonant.
const AE: Vowel = Vowel::new("ae", Close::May).with_w(Glide::Any);
/// The vowel `o`, written in front of the consonant.
const O: Vowel = Vowel::new("o", Close::May).with_y(Glide::Any).short();
/// The vowel `o` that is written with the letter `อ` after the consonant.
const O_AFTER: Vowel = Vowel::new("o", Close::May).with_y(Glide::Any);
/// The vowel `o` that is not written at all, between two consonants.
const O_UNWRITTEN: Vowel = Vowel::new("o", Close::Must).short();
/// The vowel `a` of the sign above the consonant, which needs a final.
const A_SHORT: Vowel = Vowel::new("a", Close::Must).short();
/// The vowel `a` of the letter `า`.
const A_LONG: Vowel = Vowel {
    long_a: true,
    ..Vowel::new("a", Close::May)
        .with_y(Glide::Any)
        .with_w(Glide::Any)
};
/// The vowel `a` of `รร`.
const A_DOUBLE_R: Vowel = Vowel {
    double_r: true,
    ..Vowel::new("a", Close::May).short()
};
/// The vowel `ia`, written around the consonant.
const IA: Vowel = Vowel {
    ia: true,
    ..Vowel::new("ia", Close::May).with_w(Glide::Any)
};
/// The vowel `ua` that is written with `ว` between two consonants.
const UA_MEDIAL: Vowel = Vowel::new("ua", Close::Must).with_y(Glide::Any);

/// The place after the vowel `ะ` at `at`, if it stands there.
fn sara_a(scan: &Scan<'_>, at: Place) -> Option<Place> {
    (scan.scalar(at) == 'ะ').then_some(step(at))
}

/// Reads the vowel of a syllable. `lead` is the vowel written in front,
/// `carrier` is the consonant that the signs sit on, and `at` is the place
/// after it. Returns the vowel and the place after its characters, or
/// `None` where no vowel is written.
///
/// The place after `รร` is two units on. Where a mark that says nothing is
/// written on the second `ร`, the vowel ends in front of that mark, inside
/// the unit: [`syllable`] sees to it.
fn vowel(
    scan: &Scan<'_>,
    lead: Option<char>,
    carrier: Letter,
    at: Place,
) -> Option<(Vowel, Place)> {
    let next = scan.scalar(at);
    let after_next = step(at);
    // A plain `ย` or `ว` that belongs to the vowel. It may carry `ะ`,
    // which shortens the vowel: `-ัวะ`.
    let glide = |scalar| match scan.letter(at) {
        Some((glide, after)) if glide.consonant == scalar && glide.plain() => {
            (sara_a(scan, after).is_some() || !is_vocal(scan, glide, after)).then_some(after)
        }
        _ => None,
    };
    // The letter `อ` that belongs to the vowel, also before `ะ`.
    let vowel_o = || match scan.letter(at) {
        Some((o, after)) if o.consonant == 'อ' && o.plain() && sara_a(scan, after).is_some() => {
            Some(after)
        }
        _ => is_vowel_o(scan, at),
    };
    // The `อ` of `-ือ`, which is part of the vowel whatever follows.
    let written_o = || match scan.letter(at) {
        Some((o, after)) if o.consonant == 'อ' && o.plain() => Some(after),
        _ => None,
    };
    Some(match (lead, carrier.sign()) {
        (Some('เ'), Some(SARA_II)) => match glide('ย') {
            // `เ-ีย` and `เ-ียะ`.
            Some(after) => match sara_a(scan, after) {
                Some(after) => (Vowel::open("ia"), after),
                None => (IA, after),
            },
            None => (E, at),
        },
        (Some('เ'), Some(SARA_UEE)) => match written_o() {
            // `เ-ือ` and `เ-ือะ`.
            Some(after) => match sara_a(scan, after) {
                Some(after) => (Vowel::open("uea"), after),
                None => (Vowel::new("uea", Close::May).with_y(Glide::Any), after),
            },
            None => (E, at),
        },
        // `เ-ิ` before a final consonant.
        (Some('เ'), Some(SARA_I)) => (Vowel::new("oe", Close::Must), at),
        (Some('เ'), _) => match next {
            'า' => match sara_a(scan, after_next) {
                // `เ-าะ` is `o`, and `เ-า` is `ao`.
                Some(after) => (Vowel::open("o"), after),
                None => (Vowel::open("ao"), after_next),
            },
            'ะ' => (Vowel::open("e"), after_next),
            _ => {
                if let Some(after) = vowel_o() {
                    // `เ-อ` and `เ-อะ`.
                    match sara_a(scan, after) {
                        Some(after) => (Vowel::open("oe"), after),
                        None => (Vowel::new("oe", Close::May), after),
                    }
                } else if carrier.short() {
                    // `เ-็` before a final consonant, and `เ-็ว`.
                    (
                        Vowel {
                            close: Close::Must,
                            w: Glide::Any,
                            ..E
                        },
                        at,
                    )
                } else if let Some(after) =
                    glide('ย').filter(|after| sara_a(scan, *after).is_none())
                {
                    // `เ-ย`.
                    (Vowel::open("oei"), after)
                } else {
                    (E, at)
                }
            }
        },
        (Some('แ'), _) => match next {
            'ะ' => (Vowel::open("ae"), after_next),
            _ => (AE, at),
        },
        (Some('โ'), _) => match next {
            'ะ' => (Vowel::open("o"), after_next),
            _ => (O, at),
        },
        (Some(_), _) => match glide('ย') {
            // `ไ-ย`, as in `ไทย`.
            Some(after) if lead == Some('ไ') => (Vowel::open("ai"), after),
            _ => (Vowel::open("ai"), at),
        },
        (None, Some(MAI_HAN_AKAT)) => {
            if let Some(after) = glide('ว') {
                // `-ัว` and `-ัวะ`.
                (Vowel::open("ua"), sara_a(scan, after).unwrap_or(after))
            } else if let Some(after) = glide('ย') {
                (Vowel::open("ai"), after)
            } else {
                (A_SHORT, at)
            }
        }
        (None, Some(SARA_I)) => (
            Vowel::new("i", Close::May)
                .with_w(Glide::Edge)
                .short()
                .high(),
            at,
        ),
        (None, Some(SARA_II)) => (Vowel::new("i", Close::May).high(), at),
        (None, Some(SARA_UE)) => (Vowel::new("ue", Close::May).short().high(), at),
        (None, Some(SARA_UEE)) => match written_o() {
            // `-ือ` ends its syllable.
            Some(after) => (Vowel::open("ue"), after),
            None => (Vowel::new("ue", Close::May).high(), at),
        },
        (None, Some(SARA_U)) => (
            Vowel::new("u", Close::May)
                .with_y(Glide::Any)
                .short()
                .high(),
            at,
        ),
        (None, Some(_)) => (Vowel::new("u", Close::May).high(), at),
        (None, None) => match next {
            'ะ' => (Vowel::open("a"), after_next),
            'า' if carrier.nasal() => (Vowel::open("am"), after_next),
            'า' => (A_LONG, after_next),
            'ำ' => (Vowel::open("am"), after_next),
            _ if carrier.nasal() => (Vowel::open("am"), at),
            _ => {
                if let Some(after) = is_vowel_o(scan, at) {
                    // `-อ`, and `-็อ` before a final consonant.
                    let close = if carrier.short() {
                        Close::Must
                    } else {
                        Close::May
                    };
                    (Vowel { close, ..O_AFTER }, after)
                } else if carrier.short() {
                    // The word `ก็`, which the standard writes `ko`.
                    (Vowel::open("o"), at)
                } else if is_double_r(scan, at) {
                    (A_DOUBLE_R, step(step(at)))
                } else {
                    (
                        UA_MEDIAL,
                        medial_ua(scan, at).filter(|_| !is_bowon(scan, carrier, at))?,
                    )
                }
            }
        },
    })
}

/// Whether the text at `at`, after the consonant `carrier`, makes the word
/// `บวร`, which the standard writes `bowon`. `ควร` is `khuan`.
fn is_bowon(scan: &Scan<'_>, carrier: Letter, at: Place) -> bool {
    carrier.consonant == 'บ' && scan.starts_with(at, 'ว', 'ร')
}

/// The place after a `ว` at `at` that stands for the vowel `ua`, as in
/// `สวน`, `suan`. It does when a bare consonant follows that can end the
/// syllable and that the next syllable does not need: `นวพล` is
/// `nawaphon`.
fn medial_ua(scan: &Scan<'_>, at: Place) -> Option<Place> {
    let (glide, rest) = scan.letter(at)?;
    if glide.consonant != 'ว' || !glide.plain() {
        return None;
    }
    let (last, after) = scan.letter(rest)?;
    if !closes_ua(last.consonant)
        || !last.plain()
        || heads(scan, last, after)
        || silent_one(scan, after).is_some()
    {
        // `วงศ์` is `wong`: no word with `ua` has a silent letter.
        return None;
    }
    let (count, stop) = row(scan, rest);
    let second = scan.letter(after).map(|(second, _)| second.consonant);
    let needed =
        count >= 2 && !unwritten(scan, rest, count, stop) && second.is_some_and(is_common_final);
    (!needed).then_some(rest)
}

/// Whether `consonant` ends a syllable only in words from Pali and
/// Sanskrit. Thai words write their final sounds with `ก ด บ` and the
/// nasals. A final of the other kind often starts the next syllable as
/// well, with `a`: `วิทยา` is `wit-tha-ya`, `witthaya`.
fn is_learned_final(consonant: char) -> bool {
    matches!(
        consonant,
        'จ' | 'ช'
            | 'ซ'
            | 'ฎ'
            | 'ฏ'
            | 'ฐ'
            | 'ฑ'
            | 'ฒ'
            | 'ต'
            | 'ถ'
            | 'ท'
            | 'ธ'
            | 'ศ'
            | 'ษ'
            | 'ส'
            | 'พ'
            | 'ภ'
    )
}

/// Whether the final consonant `last` also starts the next syllable, so
/// that it is written twice: `รัตนา` is `rattana`, and the standard names
/// that word. `next` is the consonant after it.
///
/// It does after a short vowel when it is a final of Pali and Sanskrit
/// words and the next consonant is one of `ย ร ล ว น ม ณ`, without a tone
/// mark. `ศ ษ ส` also do before `ฎ`, and `ษ` before `ด`: `เจษฎา` is
/// `chetsada`. But `สวัสดี` is `sawatdi`. The caller leaves out a final
/// before the word `นิคม` ([`is_nikhom`]).
fn doubles(vowel: Vowel, last: char, next: Letter) -> bool {
    if next.tone() || next.killed() {
        return false;
    }
    let before = match next.consonant {
        // `สวรรค์` and `ตลาด` are Thai words: `sa-wan`, `ta-lat`.
        'ว' if last == 'ส' => false,
        'ล' if last == 'ต' => false,
        'ย' | 'ร' | 'ล' | 'ว' | 'น' | 'ม' | 'ณ' => true,
        'ฎ' => is_sibilant(last),
        'ด' => last == 'ษ',
        _ => false,
    };
    before && (vowel.short || vowel.close == Close::Must) && is_learned_final(last)
}

/// Whether a plain `ร` after the final consonant `last` is silent, as in
/// `มิตร`, `mit`. It is after `ต`, after `ท ช` that follow a short vowel
/// or `เ` (`สมุทร`, `เพชร`), and after `ก ค` that follow the sign for
/// short `a` (`จักร`, `สมัคร`). Elsewhere the same letters start a
/// syllable: `สาคร` is `sakhon`, and `สุกร` is `sukon`.
///
/// `after` is the place after the `ร`. A consonant there that ends a
/// syllable of a Thai word would make `ตรง`, `trong`, of the two.
fn is_final_r(scan: &Scan<'_>, vowel: Vowel, last: char, after: Place) -> bool {
    let letters = match last {
        'ต' => true,
        'ท' | 'ช' => vowel.short || vowel.close == Close::Must,
        'ก' | 'ค' => vowel.close == Close::Must && !vowel.short_o(),
        _ => false,
    };
    letters && !is_plain_closed(scan, after)
}

/// Whether the sign on the consonant `last` is silent, so that the
/// consonant ends the syllable. The standard gives `ธาตุ`, `that`, "(`ุ` is
/// silent)". So it is in `ชาติ`, `ญาติ`, and the ending `-ัติ`, and at
/// the end of a word only (`edge`) in `เ-ตุ`, `-ุฒิ`, `-ูมิ`, and `-รรดิ`.
fn is_silent_sign(
    lead: Option<char>,
    carrier: Letter,
    vowel: Vowel,
    last: Letter,
    edge: bool,
) -> bool {
    let long_a = vowel.long_a;
    match (last.consonant, last.sign()) {
        // `-พรรดิ` is `phat`.
        ('ด', Some(SARA_I)) => vowel.double_r && edge,
        ('ต', Some(SARA_I)) => {
            (long_a && matches!(carrier.consonant, 'ช' | 'ญ'))
                || carrier.sign() == Some(MAI_HAN_AKAT)
        }
        ('ต', Some(SARA_U)) => {
            (long_a && carrier.consonant == 'ธ') || (lead == Some('เ') && edge)
        }
        ('ฒ', Some(SARA_I)) => carrier.sign() == Some(SARA_U) && edge,
        ('ม', Some(SARA_I)) => carrier.sign() == Some(SARA_UU) && edge,
        _ => false,
    }
}

/// Whether the consonant `first` starts a syllable with the consonant
/// after it, so that it cannot be read alone. `rest` is the place after
/// it.
fn together_ahead(scan: &Scan<'_>, first: Letter, rest: Place) -> bool {
    is_vocal(scan, first, rest) || heads(scan, first, rest)
}

/// How a syllable ends.
#[derive(Clone, Copy, Debug)]
struct Ending {
    /// The Latin letters of the final consonant. Empty where the syllable
    /// ends with its vowel.
    latin: &'static str,
    /// A final consonant that is said again with `a`, as a syllable of its
    /// own: the `ต` of `รัตนบุรี`, `rat-ta-na-buri`.
    again: Option<char>,
    /// Where the syllable ends.
    rest: Place,
}

/// Decides whether the consonant after a vowel ends the syllable. `lead`
/// and `carrier` are the vowel written in front and the consonant that
/// carries the signs, `vowel` is the vowel, and `at` is the place after
/// it.
///
/// Thai does not mark the end of a syllable, so this is a guess from the
/// letters ahead. The first rule that applies decides:
///
/// 1. A consonant with a vowel of its own starts the next syllable. So
///    does one that starts a syllable for certain ([`heads`]), and one
///    that hardly ever ends a syllable (`ผ ฝ ฉ ภ ซ ฌ ห อ ฮ`).
/// 2. A consonant before the end of the word, or before a vowel written
///    in front of the next syllable, ends this one.
/// 3. After a vowel that needs a final consonant, the next consonant is it.
/// 4. A consonant before one that starts a syllable for certain ends this
///    one: `ปทุมธานี` is `pathum-thani`. A final of Pali and Sanskrit words can
///    start the next syllable as well ([`doubles`]). After a long vowel it
///    only starts the next one: `นาทวี` is `na-tha-wi`.
/// 5. The first half of a doubled consonant of Pali ends the syllable
///    ([`is_conjunct`]): `กาญจนา` is `kan-cha-na`.
/// 6. `ง` ends the syllable: `เมืองนคร` is `mueang-nakhon`.
/// 7. Before a row of bare consonants, a consonant ends the syllable if
///    that leaves an even number of them, to be read two by two: `ชุมพร`
///    is `chum-phon`, and `อุดม` is `u-dom`.
///
/// Silent letters after the final consonant are read with it.
fn closes(scan: &Scan<'_>, lead: Option<char>, carrier: Letter, vowel: Vowel, at: Place) -> Ending {
    // A silenced consonant right after the vowel: `เสาร์`, `โพธิ์`.
    let (at, silenced) = match silent_one(scan, at) {
        Some(rest) => (rest, true),
        None => (at, false),
    };
    let ending = |latin, rest| Ending {
        latin,
        again: None,
        rest,
    };
    let open = ending("", at);
    if vowel.close == Close::Never {
        return open;
    }
    let Some((last, rest)) = scan.letter(at) else {
        return open;
    };
    let silent_h = last.consonant == 'ห' && last.plain();
    let (last, rest) = match scan.letter(rest) {
        // `พราหมณ์` is `phram`: the `ห` is silent, as in `พรหม`.
        Some((after_h, beyond))
            if silent_h
                && after_h.consonant == 'ม'
                && after_h.plain()
                && silent_one(scan, beyond).is_some() =>
        {
            (after_h, beyond)
        }
        _ => (last, rest),
    };
    if last.killed() || last.tone() || last.short() || last.nasal() {
        return open;
    }
    let next = ahead(scan, rest);
    let edge = !matches!(next, Ahead::Letter(..));
    let one = last.consonant;
    let must = vowel.close == Close::Must;
    let latin = vowel.closing(one, edge || carrier.tone() || carrier.short());
    if silenced {
        // A final can follow a silenced consonant in a loan word: the
        // standard gives `เสิร์ฟ`, `soep`. Only the last letter of a word.
        let free = last.plain() && !latin.is_empty() && !heads(scan, last, rest);
        let last_letter = match next {
            Ahead::Letter(second, after) => {
                (!second.plain() || is_vocal(scan, second, after))
                    && !(is_prefix(one) && is_sonorant(second.consonant))
            }
            _ => !is_thai_ahead(scan, rest) || matches!(next, Ahead::Start),
        };
        return if free && last_letter {
            ending(latin, rest)
        } else {
            open
        };
    }
    if last.sign().is_some() {
        if is_silent_sign(lead, carrier, vowel, last, edge) {
            return ending(latin, rest);
        }
        // `จัตุรัส` is `chatturat`, and `วุฒิชัย` is `wutthichai`.
        let twice = (must && carrier.sign() == Some(MAI_HAN_AKAT))
            || (one == 'ฒ' && last.sign() == Some(SARA_I) && carrier.sign() == Some(SARA_U));
        return if twice && !latin.is_empty() {
            ending(latin, at)
        } else {
            open
        };
    }
    if latin.is_empty() || (one == 'ม' && is_maha(scan, last, rest)) {
        return open;
    }
    if is_vocal(scan, last, rest) {
        // After a vowel that needs a final consonant, `อ` is no vowel: the
        // standard gives `บังอร`, `bang-on`.
        let consonant_o = must && !starts_with_vowel(scan, rest) && !is_double_r(scan, rest);
        // `ธรรมะ` is `thamma`.
        let dharma = vowel.double_r && one == 'ม';
        // `เทพอภิวัฒน์` is `thep-aphiwat`: an `อ` before a consonant with
        // the sign for `i` or `u` is the `a` that starts many Sanskrit
        // words (`อภิ-`, `อนุ-`, `อดิ-`), not
        // the vowel of the consonant before it. After `ง` it starts a
        // syllable before any vowel: `ทุ่งอรุณ` is `thung-arun`.
        let prefix_a = match is_vowel_o(scan, rest) {
            Some(after_o) => match scan.letter(after_o) {
                Some((next, beyond)) => {
                    matches!(next.sign(), Some(SARA_I | SARA_U))
                        || (one == 'ง' && (!next.plain() || starts_with_vowel(scan, beyond)))
                }
                None => one == 'ง' && matches!(ahead(scan, after_o), Ahead::Start),
            },
            None => false,
        };
        // `วุฒากาศ` is `wutthakat`, as `วุฒิ` is `wutthi`.
        let wuttha = one == 'ฒ' && carrier.sign() == Some(SARA_U);
        return if consonant_o || prefix_a {
            ending(latin, rest)
        } else if dharma || wuttha {
            ending(latin, at)
        } else {
            open
        };
    }
    // `วีรพล` is `wi-ra-phon`: a `ร` after the signs for `i` and `u` is
    // read alone, with `a`.
    let ra = Ending {
        latin: "",
        again: Some(one),
        rest,
    };
    let (second, after) = match next {
        Ahead::End => return ending(latin, rest),
        Ahead::Start => {
            // `ธีรเดช` is `thi-ra-det`.
            let lead_follows = is_lead(scan.scalar(rest));
            return if one == 'ร' && vowel.high && lead_follows {
                ra
            } else {
                ending(latin, rest)
            };
        }
        Ahead::Letter(second, after) => (second, after),
    };
    if second.killed() {
        return ending(latin, after);
    }
    if one == 'ร' && vowel.high {
        // But `บูรณ์` is `bun`.
        return if together_ahead(scan, last, rest) {
            open
        } else {
            ra
        };
    }
    let two = second.consonant;
    let vocal = !second.plain() || is_vocal(scan, second, after);
    if one == 'ร' && (vowel.long_a || vowel.ia) && matches!(two, 'ถ' | 'ต') && !second.tone()
    {
        // The standard names `สามารถ`, `samat`, and `ปรารถนา`,
        // `pratthana`: "`ร` is silent". So it is in `เกียรติ`, `kiat`.
        if second.sign() == Some(SARA_I) {
            let end = !matches!(ahead(scan, after), Ahead::Letter(..));
            return ending("t", if end { after } else { rest });
        }
        if !vocal {
            let twice = matches!(ahead(scan, after), Ahead::Letter(third, beyond)
                if doubles(A_SHORT, two, third) && (!third.plain() || is_vocal(scan, third, beyond)));
            return ending(
                "t",
                if twice {
                    rest
                } else {
                    skip_silent(scan, after)
                },
            );
        }
    }
    if matches!(second.sign(), Some(SARA_I | SARA_U)) {
        if let Some(end) = silent_pair(scan, rest) {
            // `กษัตริย์` is `kasat`.
            return ending(latin, end);
        }
    }
    let together = cluster(one, two).is_some() || is_silent_lead(one, two);
    // A word part of the list starts a syllable wherever it stands:
    // `แยกราชเทวี` is `yaek-ratcha-thewi`, not `yae-krat-thewi`.
    let apart = together && stands_apart(scan, at, rest);
    if together && vocal && !apart {
        // The consonant starts the next syllable with the one after it:
        // `ชาตรี` is `chatri`. After a short vowel it also ends this one:
        // the standard gives `จิตรา`, `chittra`, and `จักรี`, `chakkri`.
        let twice = !second.tone()
            && two == 'ร'
            && ((must && cluster(one, two).is_some() && one != 'พ')
                || (vowel.short && vowel.high && matches!(one, 'ต' | 'ท')));
        return match (twice, must) {
            (true, _) => ending(latin, at),
            (false, true) => ending(latin, rest),
            (false, false) => open,
        };
    }
    let poor = matches!(one, 'ฉ' | 'ผ' | 'ฝ' | 'ภ' | 'ซ' | 'ฌ');
    if !must && (poor || (!apart && heads(scan, last, rest))) {
        // `นาสวน`: the consonant starts a syllable for certain. And
        // `ช่อผกา`: these letters hardly ever end one.
        return open;
    }
    if vocal || heads(scan, second, after) {
        // Rule 4.
        if !vocal {
            return ending(latin, rest);
        }
        if !second.tone() && doubles(vowel, one, second) && !is_nikhom(scan, second, after) {
            return ending(latin, at);
        }
        // `นาขมิ้น` is `na-kha-min`: a consonant of the high class before
        // `ง น ม ย ร ล ว` is read alone, with `a`. So is another final of
        // Pali and Sanskrit words after a long vowel.
        let high = matches!(one, 'ข' | 'ฉ' | 'ถ' | 'ผ' | 'ฝ' | 'ศ' | 'ษ' | 'ส');
        let learned = !second.tone() && !vowel.short && is_learned_final(one);
        let prefix = !must && is_sonorant(two) && (high || learned);
        return if prefix { open } else { ending(latin, rest) };
    }
    // A bare consonant follows.
    if two == 'ร' && !is_double_r(scan, rest) && is_final_r(scan, vowel, one, after) {
        return ending(latin, skip_silent(scan, after));
    }
    let conjunct = is_conjunct(one, two);
    if conjunct && terminal(two) == latin && !is_thai_ahead(scan, after) {
        // `พุทธ` is `phut`: the second half is not said at the end.
        return ending(latin, after);
    }
    if must {
        // `รัตนบุรี` is `rat-ta-na-buri`.
        let twice = is_learned_final(one)
            && matches!(two, 'น' | 'ณ' | 'ม' | 'ย' | 'ว')
            && !conjunct
            && matches!(ahead(scan, after), Ahead::Start | Ahead::Letter(..))
            && matches!(row(scan, rest), (1, _))
            && !matches!(ahead(scan, after), Ahead::Letter(third, _) if third.killed());
        return if twice {
            Ending {
                latin,
                again: Some(one),
                rest,
            }
        } else {
            ending(latin, skip_silent(scan, rest))
        };
    }
    if conjunct || one == 'ง' {
        return ending(latin, skip_silent(scan, rest));
    }
    if matches!(two, 'ต' | 'ท') && silent_pair(scan, rest).is_some() {
        // `ศาสตร์` is `sat`. But `อาภรณ์` is `a-phon`.
        return ending(latin, skip_silent(scan, rest));
    }
    if cluster(one, two).is_some() && two != 'ว' && closes_cluster(scan, after) {
        return open;
    }
    let (count, stop) = row(scan, at);
    let third = match ahead(scan, after) {
        Ahead::Letter(third, _) => Some(third.consonant),
        _ => None,
    };
    if count == 2 && stop == Stop::Head {
        // `ปากพนัง` is `pak-pha-nang`, and `ลานสกา` is `lan-sa-ka`: the
        // second consonant is read alone, with `a`. `ศ ษ ส` and the
        // letters that never or hardly ever end a syllable are before
        // any consonant, and the others before `ง น ม ย ร ล ว ห`.
        let alone = is_sibilant(two)
            || terminal(two).is_empty()
            || matches!(two, 'ป' | 'ผ' | 'ฝ' | 'ฉ' | 'ข')
            || (is_prefix(two) && third.is_some_and(|third| is_sonorant(third) || third == 'ห'));
        if alone {
            return ending(latin, rest);
        }
    }
    if count >= 3 && !vowel.short && is_learned_final(one) && is_sonorant(two) {
        // `ศรีพนม` is `si-pha-nom`.
        return open;
    }
    if count >= 3 && matches!(one, 'น' | 'ณ' | 'ม') && !carrier.tone() {
        // `ศรีนคร` is `si-na-khon`, and `ศรีณรงค์` is `si-na-rong`.
        if two == 'ร' || third == Some('ร') {
            return open;
        }
    }
    // `หาดทนง` is `hat-tha-nong`: `ด` ends syllables, and `ท` hardly does.
    let surely = count >= 4 && is_plain_final(one) && !is_common_final(two);
    if count % 2 == 1 || surely {
        ending(latin, skip_silent(scan, rest))
    } else {
        open
    }
}

/// Decides how a consonant with no written vowel is read: alone with `a`
/// (`true`), or with the next consonant as its final, with `o` (`false`).
/// The consonant stands at `at`, and its row of bare consonants has
/// `count` letters and ends with `stop`.
///
/// The standard has the two readings in its table: `-` (no sign) is `o`
/// with a final consonant, and `a` otherwise. It cannot say which applies,
/// because that is a matter of knowing the word. The choices here:
///
/// - One consonant is read with `a`: `สบาย` is `sa-bai`.
/// - Two are one syllable: `คน` is `khon`, `สมชาย` is `som-chai`. But a
///   second consonant that hardly ever ends a syllable, such as `ข`, is
///   read with the syllable after it.
/// - Three at the end of a word are `a` and a syllable: `นคร` is
///   `na-khon`, `กมล` is `ka-mon`.
/// - In a longer row, a consonant that often ends a syllable (`ร ล น ม ง`)
///   is taken as the end of one: `น-คร-ป-ฐม`, `สม-พร`, `พง-ศ-กร`.
///   Where that does not decide, an odd row starts with `a` and an even
///   row is read two by two.
fn unwritten(scan: &Scan<'_>, at: Place, count: u8, stop: Stop) -> bool {
    // The first three consonants of the row. A row of two has no third,
    // and none is asked for.
    let consonant = |place| scan.letter(place).map(|(letter, _)| letter.consonant);
    match count {
        0 | 1 => return true,
        2 => {
            let poor = matches!(
                consonant(step(at)),
                Some('ข' | 'ฃ' | 'ฉ' | 'ผ' | 'ฝ' | 'ซ' | 'ฌ' | 'ห' | 'อ' | 'ฮ')
            );
            return poor && stop == Stop::Head;
        }
        3 if stop == Stop::Edge => return true,
        _ => {}
    }
    let (first, second, third) = (
        consonant(at),
        consonant(step(at)),
        consonant(step(step(at))),
    );
    let sonorant = |consonant: Option<char>| consonant.is_some_and(is_sonorant);
    // `สลก` is `sa-lok`: `ล` follows these letters at the start of a syllable.
    let led = second == Some('ล') && matches!(first, Some('ส' | 'ศ' | 'ถ' | 'ฉ' | 'ต' | 'จ' | 'ช'));
    match (sonorant(second), sonorant(third)) {
        // `ถนน` is `tha-non`.
        _ if second == third => true,
        // `กร` is `kon`, and `กล` is `kon`.
        _ if matches!(second, Some('ร' | 'ล' | 'ฬ')) && !led => false,
        (false, true) => true,
        // `กนกวรรณ` is `ka-nok-wan`: `ก ด บ` end syllables of Thai words.
        (true, false) => count % 2 == 1 && matches!(third, Some('ก' | 'ด' | 'บ')),
        _ => count % 2 == 1,
    }
}

/// The Latin letters for `ฤ`, by note A of table II: "Also romanized ri
/// and roe, according to pronunciation". It is `ri` after `ก ต ท ป ศ ส`,
/// as schools teach, and in `ฤทธิ์`. It is `roe` in `ฤกษ์` alone. Both
/// words are examples of the standard. `before` is the consonant in front
/// of it, and `at` is the place after it.
fn vowel_letter(scan: &Scan<'_>, before: Option<char>, at: Place) -> &'static str {
    let next = scan.letter(at).map(|(next, rest)| {
        (
            next.consonant,
            scan.letter(rest).map(|(third, _)| third.consonant),
        )
    });
    match (before, next) {
        (None, Some(('ท', Some('ธ')))) | (Some('ก' | 'ต' | 'ท' | 'ป' | 'ศ' | 'ส'), _) => {
            "ri"
        }
        (None, Some(('ก', Some('ษ')))) => "roe",
        _ => "rue",
    }
}

/// The vowel `ฤ` as the module treats it: short, so that `กฤษณา` is
/// `kritsana`.
fn vowel_of_letter(latin: &'static str) -> Vowel {
    Vowel::new(latin, Close::May).short()
}

/// Whether a Thai letter or mark stands at `at`.
fn is_thai_ahead(scan: &Scan<'_>, at: Place) -> bool {
    !scan.unit(at).ends()
}

/// The place after a vowel that is written in front at `at`, or `at`
/// itself.
#[inline]
fn after_lead(scan: &Scan<'_>, at: Place) -> Place {
    if is_lead(scan.scalar(at)) {
        step(at)
    } else {
        at
    }
}

/// Whether the syllable at `at` begins with a vowel sound: `อ` carries
/// one, behind the vowel written in front if there is one. The four words
/// with a silent `อ` begin with `y`.
fn starts_with_vowel_sound(scan: &Scan<'_>, at: Place) -> bool {
    let at = after_lead(scan, at);
    match scan.letter(at) {
        Some((first, rest)) if first.consonant == 'อ' && !first.killed() => {
            let silent = matches!(onset(scan, None, at), Some(Start::Onset(onset))
                if onset.alone.is_none() && onset.latin == "y");
            !silent && (is_thai_ahead(scan, rest) || !first.plain())
        }
        _ => false,
    }
}

/// Whether the syllable at `at` begins with `ng`.
fn starts_with_ng(scan: &Scan<'_>, at: Place) -> bool {
    matches!(scan.letter(after_lead(scan, at)), Some((first, rest))
        if first.consonant == 'ง' && !first.killed() && (is_thai_ahead(scan, rest) || !first.plain()))
}

/// The most Latin letters that one call writes: what a [`Spelling`] holds.
/// A syllable is repeated for the mark `ๆ` only where both copies fit.
/// The longest syllable has eight letters (`khrueang`), and the longest
/// part of the word list ten.
const LIMIT: usize = Spelling::CAPACITY;

/// The place after a `ร` that is read `ra` after the first consonant of a
/// word, which is then read with `o`: `วรวุฒิ` is `wo-ra-wut`, and
/// `บรบือ` is `bo-ra-bue`. These are the Sanskrit beginnings `วร- อร- สร-
/// นร- มร- ธร- บร-` of names. After other consonants `ร` ends the
/// syllable: the standard gives `พร`, `phon`.
///
/// The `ร` stands at `at`. Another syllable must follow, and not one that
/// starts with a vowel: `อรอุมา` is `on-uma`.
fn linking_r(scan: &Scan<'_>, first: char, at: Place) -> Option<Place> {
    if !matches!(first, 'ว' | 'อ' | 'ส' | 'น' | 'ม' | 'ธ' | 'บ') || is_double_r(scan, at)
    {
        return None;
    }
    let (r, rest) = scan.letter(at)?;
    if r.consonant != 'ร' || !r.plain() || is_vocal(scan, r, rest) {
        return None;
    }
    match ahead(scan, rest) {
        Ahead::Letter(next, _) => (!next.killed() && next.consonant != 'อ').then_some(rest),
        Ahead::Start => Some(rest),
        Ahead::End => None,
    }
}

/// Whether a syllable follows a word part, so that the part is read with
/// the vowel that joins it to the next part. `rest` is the place after
/// the part.
///
/// A vowel or a mark at `rest` belongs to the last consonant of the part,
/// and the rules read it: `ธนา` is `tha-na`, and `กาญจน์` is `kan`. A
/// single consonant, or one in front of a silenced consonant, is no
/// syllable either: it ends the word, as in `พงษ์`.
fn joins(scan: &Scan<'_>, rest: Place) -> bool {
    match ahead(scan, rest) {
        Ahead::Start => true,
        Ahead::Letter(next, beyond) => {
            !next.killed()
                && (!next.plain()
                    || starts_with_vowel(scan, beyond)
                    || match ahead(scan, beyond) {
                        Ahead::Start => true,
                        Ahead::Letter(third, _) => !third.killed(),
                        Ahead::End => false,
                    })
        }
        Ahead::End => false,
    }
}

/// Whether `text` starts with one of `letters`.
fn starts_with_any(text: &str, letters: &[char]) -> bool {
    matches!(split(text), Some((first, _)) if letters.contains(&first))
}

/// Whether `text` starts with `จ ช ฌ ญ`. A final `ช` or `ญ` in front of
/// one of them is the first half of a doubled consonant, which ends its
/// syllable and takes no vowel: `ธัญชนก` is `than-cha-nok`.
fn starts_with_palatal(text: &str) -> bool {
    starts_with_any(text, &['จ', 'ช', 'ฌ', 'ญ'])
}

/// Whether a word part of the list starts at `rest`, the place after the
/// consonant at `at`. Such a part starts a syllable wherever it stands, so
/// the consonant in front of it is not said together with its first
/// letter: `แยกราชเทวี` is `yaek-ratcha-thewi`, not `yae-krat-thewi`.
///
/// Only `ร` and `ว` follow another consonant at the start of a syllable
/// and start a part, and no such part has a vowel sign other than `ั`
/// and `า` on its first letter. The test for these comes first, because
/// most syllables with two consonants fail it.
fn stands_apart(scan: &Scan<'_>, at: Place, rest: Place) -> bool {
    matches!(scan.scalar(rest), 'ร' | 'ว')
        && matches!(scan.second(rest), 'า' | 'ร' | MAI_HAN_AKAT)
        && part(scan.between(at, rest), scan, rest).is_some()
}

/// What a line of the list in [`rule`] reads from: the text at the start
/// of a part.
struct Words<'scan, 'text> {
    /// The input up to the part.
    before: &'scan str,
    scan: &'scan Scan<'text>,
    /// The place of the first character of the part.
    at: Place,
    /// The text after the first character of the part.
    tail: &'text str,
}

/// The Latin letters of a part, and the text after it.
type Found<'text> = Option<(&'static str, &'text str)>;

impl<'text> Words<'_, 'text> {
    /// A part: the letters after its first, and its reading. A syllable
    /// must follow ([`joins`]).
    fn entry(&self, letters: &str, latin: &'static str) -> Found<'text> {
        let scan = self.scan;
        self.tail
            .strip_prefix(letters)
            .filter(|rest| scan.place(rest).is_some_and(|place| joins(scan, place)))
            .map(|rest| (latin, rest))
    }

    /// A whole word, read this way whatever word follows.
    ///
    /// A mark or a vowel sign after it stands on its last consonant, and
    /// then the letters are another word, which the rules read: with a
    /// silenced `ช`, `ศักราช์` is not `ศักราช`. Only a tone mark typed by
    /// mistake is passed over, since it is not written in Latin letters.
    fn word(&self, letters: &str, latin: &'static str) -> Found<'text> {
        let rest = self.tail.strip_prefix(letters)?;
        let rest = rest.trim_start_matches(|scalar| mark(scalar) == TONE);
        self.scan.place(rest).map(|_| (latin, rest))
    }

    /// Whether the part starts a word. After a title or a rank, which Thai
    /// writes without a space, a part is left to the rules: `พลเอก`,
    /// "general", is `phon-ek`.
    fn first_of_word(&self) -> bool {
        !self.before.chars().next_back().is_some_and(is_thai)
    }
}

/// Makes the list of word parts from its lines. A line names the first
/// two characters of its parts and reads them from `$words`.
///
/// Two functions come of it. `rule` reads a part by the line for its
/// first two characters. `opens` says whether there is a line for two
/// characters, and the compiler asks it about every pair to fill
/// [`OPENINGS`]. So the list is written in one place only, and the table
/// cannot differ from it.
macro_rules! list {
    ($(#[$about:meta])* $words:ident; $(($first:pat, $second:pat) => $line:expr,)*) => {
        /// Whether the list of [`rule`] has a line for parts that start
        /// with the characters `first` and `second`.
        const fn opens(first: char, second: char) -> bool {
            matches!((first, second), $(($first, $second))|*)
        }

        $(#[$about])*
        fn rule<'text>($words: &Words<'_, 'text>, first: char, second: char) -> Found<'text> {
            match (first, second) {
                $(($first, $second) => $line,)*
                _ => None,
            }
        }
    };
}

list! {
    /// The list of word parts: reads the part at the start of the text of
    /// `words`, which starts with the characters `first` and `second`, if
    /// the list has it.
    ///
    /// Most of these parts come from Pali and Sanskrit, where the first
    /// part of a compound ends in a vowel: `เพชร` alone is `phet`, and
    /// `เพชรบุรี` is `phet-cha-buri`. Thai compounds have no such vowel
    /// (`เพชรเกษม` is `phet-kasem`), and the letters are the same. So the
    /// list is short, and each part is on it because its reading is the
    /// same in nearly every word, or with a condition that makes it so.
    ///
    /// The first two characters decide which one or two parts are
    /// compared with the text. Unless a line says otherwise, a part is
    /// read this way only where a syllable follows it ([`Words::entry`]).
    /// The words in the comments show the reading. Those after "also" are
    /// not among the names of places that the list was measured on.
    words;
    // `กาญจน`, "gold" (Pali kañcana): `กาญจนบุรี` Kanchanaburi,
    // `กาญจนดิษฐ์` Kanchanadit, also `กาญจนวนิช` Kanchanawanit.
    //
    // `กาฬ`, "black" (Pali kāḷa): `กาฬสินธุ์` Kalasin, also `กาฬโรค`
    // kalarok and `กาฬพฤกษ์` kalaphruek. At the end of a word it is
    // `kan`: `บึงกาฬ` Bueng Kan.
    ('ก', 'า') => {
        words
            .entry("าญจน", "kanchana")
            .or_else(|| words.entry("าฬ", "kala"))
    },
    // `กันทร`, "cave" (Pali kandara): `กันทรลักษ์` Kantharalak,
    // `กันทรารมย์` Kanthararom, `กันทรวิชัย` Kantharawichai, also
    // `กันทรากร` kantharakon. The `ร` is left to the rules. At the
    // end of a word the part is `kanthon`.
    //
    // `กัลป` and `กัลย` (Sanskrit kalpa and kalya): `วัดกัลยาณ์` Wat
    // Kanlaya, also `กัลยาณี` Kanlayani and `กัลปพฤกษ์` kanlapaphruek.
    ('ก', MAI_HAN_AKAT) => {
        let syllable = |rest: &str| {
            rest.strip_prefix('ร')
                .is_some_and(|after| after.starts_with(is_thai))
        };
        words
            .word("ันท", "kantha")
            .filter(|(_, rest)| syllable(rest))
            .or_else(|| {
                words
                    .entry("ัล", "kanla")
                    .filter(|(_, rest)| starts_with_any(rest, &['ป', 'ย']))
            })
    },
    // `กุล`, "family" (Pali kula), at the start of a word: also
    // `กุลบุตร` kunlabut, `กุลธิดา` kunlathida, `กุลวุฒิ` Kunlawut. At
    // the end of a family name it is `kun`. `กุลละ` writes the vowel.
    ('ก', SARA_U) => {
        words
            .entry("ุล", "kunla")
            .filter(|(_, rest)| !rest.starts_with('ล') && words.first_of_word())
    },
    // `กรรม`, "deed" (Sanskrit karma). The standard gives
    // `คณะกรรมการ` khanakammakan. Also `กรรมกร` kammakon.
    ('ก', 'ร') => words.entry("รรม", "kamma"),
    // `กมล`, "lotus" (Pali kamala): the `ก` is read alone. `กมลาไสย`
    // Kamalasai, `กมลา` Kamala, also `กมเลศ` Kamalet.
    ('ก', 'ม') => {
        let tail = words.tail;
        (tail.starts_with("มล") || tail.starts_with("มเล")).then_some(("ka", tail))
    },
    // `คช`, "elephant" (Pali gaja): `คชสิทธิ์` Khotchasit, also `คชสาร`
    // khotchasan and `คชเสนี` Khotchaseni.
    ('ค', 'ช') => words.entry("ช", "khotcha"),
    // `จระเข้`, "crocodile", and its old spelling `จรเข้`: `จรเข้บัว`
    // Chorakhe Bua, `หนองจรเข้` Nong Chorakhe, also `น้ำตาจระเข้`
    // namtachorakhe.
    ('จ', 'ร') => {
        words
            .word("รเข้", "chorakhe")
            .or_else(|| words.word("ระเข้", "chorakhe"))
    },
    // `จุล`, "small" (Pali culla): also `จุลจักรพงษ์`
    // Chunlachakkraphong, a name that the standard cites, `จุลภาค`
    // chunlaphak, and `จุลสาร` chunlasan. `จุลละ` writes the vowel.
    ('จ', SARA_U) => {
        words
            .entry("ุล", "chunla")
            .filter(|(_, rest)| !rest.starts_with('ล'))
    },
    // `จักร`, "wheel" (Sanskrit cakra), before `พ ภ ย ร ว`: `จักรวรรดิ`
    // Chakkrawat, also `จักรพรรดิ` chakkraphat, `จักรยาน` chakkrayan,
    // `จักรภพ` Chakkraphop. Before other letters it is `chak`:
    // `จักรสีห์` Chaksi, `จักรเย็บผ้า`. So it is in `อาณาจักร`,
    // "kingdom", before the name of a country.
    ('จ', MAI_HAN_AKAT) => {
        words.entry("ักร", "chakkra").filter(|(_, rest)| {
            starts_with_any(rest, &['พ', 'ภ', 'ย', 'ร', 'ว']) && !words.before.ends_with("ณา")
        })
    },
    // `ชัย`, "victory" (Pali jaya), before `ภูมิ` only: `ชัยภูมิ`
    // Chaiyaphum, the province and the word for a good site. Before
    // other words it is `chai` far more often: `ชัยนาท` Chai Nat.
    ('ช', MAI_HAN_AKAT) => {
        words
            .entry("ัย", "chaiya")
            .filter(|(_, rest)| rest.starts_with("ภูมิ"))
    },
    // `ชิน`, "victor" (Pali jina), at the start of a word and before
    // a consonant: also `ชินวัตร` Chinnawat, the family name of three
    // prime ministers, `ชินราช` Chinnarat, `ชินบัญชร` Chinnabanchon.
    ('ช', SARA_I) => {
        words.entry("ิน", "chinna").filter(|(_, rest)| {
            rest.starts_with(is_consonant)
                && !starts_with_palatal(rest)
                && words.first_of_word()
        })
    },
    // `ณัฐ`, "wise man", the start of many given names: also `ณัฐพล`
    // Natthaphon, `ณัฐธิดา` Natthathida. Not before `จ ช ฌ`, nor
    // before the second `ฐ` of `ณัฐฐา`: `ณัฐชา` is Natcha.
    ('ณ', MAI_HAN_AKAT) => {
        words
            .entry("ัฐ", "nattha")
            .filter(|(_, rest)| !starts_with_any(rest, &['จ', 'ช', 'ฌ', 'ฐ']))
    },
    // `ณิช` and `นิช`, as in `วณิช` and `พานิช`, "merchant, trade"
    // (Pali vāṇija): also `พานิชภักดิ์` Phanitchaphak, `นิชคุณ`
    // Nitchakhun, `ณิชกานต์` Nitchakan. At the end of a family name
    // it is `nit`.
    ('ณ' | 'น', SARA_I) => {
        words
            .entry("ิช", "nitcha")
            .filter(|(_, rest)| !starts_with_palatal(rest))
    },
    // `ทศ`, "ten" (Pali dasa): also `ทศกัณฐ์` Thotsakan, `ทศพล`
    // Thotsaphon, `ทศชาติ` thotsachat.
    ('ท', 'ศ') => words.entry("ศ", "thotsa"),
    // `ธน`, "wealth" (Pali dhana), the start of many given names:
    // `หนองกุงธนสาร` Nong Kung Thanasan, also `ธนพล` Thanaphon,
    // `ธนบัตร` thanabat, `ธนกฤต` Thanakrit. The one exception is
    // `ธนบุรี` Thon Buri. `ธนญชัย` is `tha-non-chai`.
    ('ธ', 'น') => {
        words
            .entry("น", "thana")
            .filter(|(_, rest)| !rest.starts_with("บุรี") && !rest.starts_with('ญ'))
    },
    // `ธัญ`, "grain" and "blessed" (Pali dhañña): `ธัญบุรี` Thanyaburi,
    // also `ธัญพืช` thanyaphuet, `ธัญลักษณ์` Thanyalak.
    ('ธ', MAI_HAN_AKAT) => {
        words
            .entry("ัญ", "thanya")
            .filter(|(_, rest)| !starts_with_palatal(rest))
    },
    // `ธรรม`, "dharma" (Sanskrit dharma): also `ธรรมศาสตร์` Thammasat,
    // `ธรรมชาติ` thammachat, `ธรรมนูญ` thammanun. But `ธรรมเนียม`,
    // "custom", is `tham-niam`.
    ('ธ', 'ร') => {
        words
            .entry("รรม", "thamma")
            .filter(|(_, rest)| !rest.starts_with("เนียม"))
    },
    // `นพ`, "nine" (Pali nava): `นพรัตน์` Noppharat, `กำเนิดนพคุณ`
    // Kamnoet Nopphakhun, also `นพดล` Nopphadon, `นพเคราะห์`
    // nopphakhro.
    ('น', 'พ') => words.entry("พ", "noppha"),
    // `นภ`, "sky" (Pali nabha): also `นภดล` Nopphadon, `นภศูล`
    // nopphasun.
    ('น', 'ภ') => words.entry("ภ", "noppha"),
    // `พุทรา`, the jujube tree: `บางพุทรา` Bang Phutsa, `ดอนพุทรา` Don
    // Phutsa, also `พุทราจีน` phutsachin.
    ('พ', SARA_U) => words.word("ุทรา", "phutsa"),
    // `พัชร`, another spelling of `วัชร`: also `พัชรพล` Phatcharaphon.
    ('พ', MAI_HAN_AKAT) => words.entry("ัชร", "phatchara"),
    // `ราช`, "royal" (Pali rāja): `ราชบุรี` Ratchaburi, `นครราชสีมา`
    // Nakhon Ratchasima, also `ราชการ` ratchakan.
    ('ร', 'า') => words.entry("าช", "ratcha"),
    // `รัช`, "reign" (Pali rajja): `รัชดาภิเษก` Ratchadaphisek, also
    // `รัชกาล` ratchakan, `รัชทายาท` ratchathayat.
    ('ร', MAI_HAN_AKAT) => {
        words
            .entry("ัช", "ratcha")
            .filter(|(_, rest)| !starts_with_palatal(rest))
    },
    // `วัชร`, "diamond, thunderbolt" (Sanskrit vajra): also `วัชรพล`
    // Watcharaphon, `วัชรตระกูล` Watcharatrakun.
    ('ว', MAI_HAN_AKAT) => words.entry("ัชร", "watchara"),
    // `วร`, "excellent" (Pali vara), after a vowel sign or a silenced
    // letter inside a word: `ขาณุวรลักษบุรี` Khanu Woralaksaburi, also
    // `ศรีวรขาน` Siworakhan. At the start of a word [`linking_r`]
    // reads it. `ถาวร` is `thawon`.
    ('ว', 'ร') => {
        words.entry("ร", "wora").filter(|_| {
            !is_double_r(words.scan, step(words.at))
                && matches!(
                    words.before.chars().next_back(),
                    Some(SARA_I | SARA_II | SARA_U | SARA_UU | THANTHAKHAT | 'ะ')
                )
        })
    },
    // `ศุภ`, "good, fair" (Sanskrit śubha): also `ศุภชัย` Supphachai,
    // `ศุภลักษณ์` Supphalak, `ศุภอักษร` suppha-akson.
    ('ศ', SARA_U) => words.entry("ุภ", "suppha"),
    // `ศิลป`, "art" (Sanskrit śilpa): `ประจักษ์ศิลปาคม`
    // Prachaksinlapakhom, also `ศิลปากร` Sinlapakon, `ศิลปะ` sinlapa.
    // The `ป` is left to the rules. `ศิลป์` is `sin`.
    ('ศ', SARA_I) => {
        words
            .entry("ิล", "sinla")
            .filter(|(_, rest)| rest.starts_with('ป'))
    },
    // `ศักราช`, "era". The standard gives `พุทธศักราช` phutthasakkarat.
    // Also `จุลศักราช` chunlasakkarat.
    ('ศ', MAI_HAN_AKAT) => words.word("ักราช", "sakkarat"),
    // `สุวรรณ`, "gold" (Pali suvaṇṇa): `สุวรรณภูมิ` Suwannaphum,
    // `สุวรรณคูหา` Suwannakhuha, also `สุวรรณหงส์` Suwannahong. At the
    // end of a word it is `suwan`.
    ('ส', SARA_U) => words.entry("ุวรรณ", "suwanna"),
    // `สห`, "together" (Pali saha): `สหกรณ์นิคม` Sahakon Nikhom, also
    // `สหรัฐ` saharat, `สหราชอาณาจักร`, `สหภาพ` sahaphap. The rules
    // take its `ห` for a silent one before `ร`.
    ('ส', 'ห') => words.entry("ห", "saha"),
    // `สารคาม`: `มหาสารคาม` Maha Sarakham, `พนมสารคาม` Phanom
    // Sarakham. Before other words `สาร` is `san` more often than
    // `sara`: `สารเคมี` sankhemi, but `สารบัญ` saraban.
    ('ส', 'า') => {
        words
            .entry("าร", "sara")
            .filter(|(_, rest)| rest.starts_with("คาม"))
    },
    // `สระบุรี` Saraburi, the province. `สระ` is `sa` elsewhere:
    // `สระแก้ว` Sa Kaeo.
    ('ส', 'ร') => {
        words
            .entry("ระ", "sara")
            .filter(|(_, rest)| rest.starts_with("บุรี"))
    },
    // `อรัญ`, "forest" (Pali arañña): `อรัญประเทศ` Aranyaprathet,
    // `อรัญคามวารี` Aranyakham Wari, also `อรัญวาสี` aranyawasi.
    ('อ', 'ร') => {
        words
            .entry("รัญ", "aranya")
            .filter(|(_, rest)| !starts_with_palatal(rest))
    },
    // `อุตร`, "north" (Pali uttara): `อุตรดิตถ์` Uttaradit, also
    // `อุตรกุรุ` Uttarakuru, `อุตรทิศ` uttarathit.
    ('อ', SARA_U) => words.entry("ุตร", "uttara"),
    // `องค`, "limb, body" (Pali aṅga): `องครักษ์` Ongkharak, also
    // `องคมนตรี` ongkhamontri. `องค์` is `ong`.
    ('อ', 'ง') => words.entry("งค", "ongkha"),
    // `เพชร`, "diamond" (Sanskrit vajra), before `บุ` and `บู` only:
    // `เพชรบุรี` Phetchaburi and `เพชรบูรณ์` Phetchabun, the provinces
    // and what is named after them. Elsewhere it is `phet` more often
    // than not: `เพชรเกษม` Phet Kasem.
    ('เ', 'พ') => {
        words
            .entry("พชร", "phetcha")
            .filter(|(_, rest)| rest.starts_with("บุ") || rest.starts_with("บู"))
    },
    // `เอก`, "one, single" (Pali eka), at the start of a word:
    // `เอกราช` Ekkarat, also `เอกชัย` Ekkachai, `เอกสาร` ekkasan,
    // `เอกมัย` Ekkamai. Not before `อ`: `เอกอัครราชทูต`.
    ('เ', 'อ') => {
        words
            .entry("อก", "ekka")
            .filter(|(_, rest)| !rest.starts_with('อ') && words.first_of_word())
    },
    // `เทศ`, "land" (Sanskrit deśa), before `บาล`, `กาล`, and `มนตรี`
    // only: also `เทศบาล` thetsaban, "municipality", `เทศกาล`
    // thetsakan, `เทศมนตรี` thetsamontri. `ประเทศ` before the name of
    // a country is `prathet`.
    ('เ', 'ท') => {
        words.entry("ทศ", "thetsa").filter(|(_, rest)| {
            rest.starts_with("บาล") || rest.starts_with("กาล") || rest.starts_with("มนตรี")
        })
    },
    // `ไชยภูมิ`, the old spelling of `ชัยภูมิ`: `ไชยภูมิ` Chaiyaphum.
    ('ไ', 'ช') => {
        words
            .entry("ชย", "chaiya")
            .filter(|(_, rest)| rest.starts_with("ภูมิ"))
    },
}

/// The characters that can follow the character at `first` of the Thai
/// block at the start of a part of the list: bit `n` stands for the
/// character at place `n` of the block.
const fn openings(first: u32) -> u128 {
    let Some(first) = char::from_u32(0xe00 | first) else {
        return 0;
    };
    let mut seconds = 0;
    let mut place = 0;
    while place < 128 {
        if let Some(second) = char::from_u32(0xe00 | place) {
            if opens(first, second) {
                seconds |= 1u128.wrapping_shl(place);
            }
        }
        place = place.saturating_add(1);
    }
    seconds
}

/// For each character of the Thai block, the characters that can follow
/// it at the start of a part of the list, as [`openings`] gives them.
///
/// Nearly every syllable starts no part. With this table, to find that
/// out takes one look for most syllables and two for the others, and the
/// list itself is asked only where a part can start.
static OPENINGS: [u128; 128] = block!(openings);

/// Reads a word part at `at` as a word: with the vowel that joins it to
/// the part after it, which the letters do not write. Returns its Latin
/// letters and where it ends. `before` is the input up to `at`.
///
/// It is compiled into its callers, so that a syllable that starts no part
/// is past the table before any call is made.
#[inline(always)]
fn part(before: &str, scan: &Scan<'_>, at: Place) -> Option<(&'static str, Place)> {
    let first = scan.unit(at).place();
    let seconds = OPENINGS.get(usize::from(first)).copied().unwrap_or(0);
    if seconds == 0 {
        return None;
    }
    let second = scan.second(at);
    if seconds.wrapping_shr(second as u32 & 0x7f) & 1 == 0 {
        return None;
    }
    listed(before, scan, at, second)
}

/// Reads the word part at `at` by its line of the list. `second` is the
/// second character of the part.
fn listed(before: &str, scan: &Scan<'_>, at: Place, second: char) -> Option<(&'static str, Place)> {
    let words = Words {
        before,
        scan,
        at,
        tail: scan.text(at).get(WIDTH..).unwrap_or_default(),
    };
    let (latin, rest) = rule(&words, scan.scalar(at), second)?;
    Some((latin, scan.place(rest)?))
}

/// How one syllable ends. Its Latin letters are in the [`Spelling`] of
/// the call.
#[derive(Clone, Copy, Debug)]
struct Syllable {
    /// Whether the syllable ends with a vowel.
    open: bool,
    /// Where the syllable ends.
    rest: Place,
}

/// Writes the end of a syllable after its onset and vowel.
fn finish(latin: &mut Spelling, vowel: Vowel, ending: Ending) -> Syllable {
    latin.push(ending.latin);
    let mut open = ending.latin.is_empty();
    if open && vowel.double_r {
        latin.push("n");
        open = false;
    }
    if let Some(consonant) = ending.again {
        latin.push(initial(consonant));
        latin.push("a");
        open = true;
    }
    Syllable {
        open,
        rest: ending.rest,
    }
}

/// Reads one syllable at the start of the text of `scan`: the vowel that
/// is written in front, the consonants, the vowel signs, and the final
/// consonant with any silent letters after it. `before` is the input up to
/// that text. The Latin letters are written to `latin`, which is empty.
///
/// `None` leaves the first character to the tables.
fn syllable(before: &str, scan: &Scan<'_>, latin: &mut Spelling) -> Option<Syllable> {
    // A word part of the list, with the vowel that joins it to the next.
    if let Some((letters, rest)) = part(before, scan, 0) {
        latin.push(letters);
        return Some(Syllable { open: true, rest });
    }
    let first = scan.scalar(0);
    let after_first = step(0);
    if matches!(first, 'ฤ' | 'ฦ') {
        // `ฤ` and `ฦ` start a syllable on their own: `ฤดู` is `ruedu`.
        let sound = if first == 'ฤ' {
            vowel_letter(scan, None, after_first)
        } else {
            "lue"
        };
        let rest = if scan.scalar(after_first) == 'ๅ' {
            step(after_first)
        } else {
            after_first
        };
        let vowel = vowel_of_letter(sound);
        latin.push(sound);
        return Some(finish(latin, vowel, closes(scan, None, PLAIN, vowel, rest)));
    }
    let (lead, body) = if is_lead(first) {
        // Two `เ` are a common way to type `แ`.
        if first == 'เ' && scan.scalar(after_first) == 'เ' {
            (Some('แ'), step(after_first))
        } else {
            (Some(first), after_first)
        }
    } else {
        (None, 0)
    };
    let onset = match onset(scan, lead, body)? {
        Start::Onset(onset) => onset,
        Start::Alone(consonant, rest) => {
            alone(latin, consonant);
            return Some(Syllable { open: true, rest });
        }
    };
    let carrier = onset.carrier;
    if carrier.killed() {
        // A silenced consonant with nothing in front of it is not written.
        return Some(Syllable {
            open: false,
            rest: onset.rest,
        });
    }
    if lead.is_none()
        && carrier.plain()
        && !onset.pair
        && takes_vowel_letter(scan, carrier.consonant, onset.rest)
    {
        // `กฤษณ์` is `krit`, `พฤกษ์` is `phruek`, `นฤมล` is `naruemon`.
        let after = step(onset.rest);
        let consonant = carrier.consonant;
        let sound = vowel_letter(scan, Some(consonant), after);
        onset.write(latin);
        if !matches!(consonant, 'ก' | 'ต' | 'ท' | 'ป' | 'พ') {
            latin.push("a");
        }
        latin.push(sound);
        let vowel = vowel_of_letter(sound);
        return Some(finish(
            latin,
            vowel,
            closes(scan, None, PLAIN, vowel, after),
        ));
    }
    if let Some((vowel, after)) = vowel(scan, lead, carrier, onset.rest) {
        onset.write(latin);
        latin.push(vowel.latin);
        if vowel.double_r {
            let second = step(onset.rest);
            if !scan.unit(second).bare() {
                // A mark that says nothing is written on the second `ร`.
                // The syllable ends after the mark.
                let ending = Ending {
                    latin: "",
                    again: None,
                    rest: step(second),
                };
                return Some(finish(latin, vowel, ending));
            }
        }
        return Some(finish(
            latin,
            vowel,
            closes(scan, lead, carrier, vowel, after),
        ));
    }
    // No vowel is written. The consonant on its own, with `a`:
    let open = |latin: &mut Spelling, rest| {
        alone(latin, carrier.consonant);
        Syllable { open: true, rest }
    };
    if !onset.pair && !carrier.tone() {
        let first_of_word = !before.chars().next_back().is_some_and(is_thai);
        if !is_thai_ahead(scan, onset.rest) && first_of_word {
            // A letter on its own, as in a list or a short form, is left
            // to the tables. `ณ` on its own is a word, `na`, and stands in
            // family names: `ณ อยุธยา` is `Na Ayutthaya`.
            return (carrier.consonant == 'ณ').then(|| open(latin, onset.rest));
        }
        let (count, stop) = row_after(scan, 1, onset.rest);
        if first_of_word && !(count == 3 && stop == Stop::Edge) {
            if let Some(rest) = linking_r(scan, carrier.consonant, onset.rest) {
                onset.write(latin);
                latin.push("ora");
                return Some(Syllable { open: true, rest });
            }
        }
        if unwritten(scan, body, count, stop) {
            return Some(open(latin, onset.rest));
        }
    }
    let rest = match scan.letter(onset.rest) {
        // The silent `ห` of `พรหม`.
        Some((silent, rest)) if onset.pair && silent.consonant == 'ห' && silent.plain() => rest,
        _ => onset.rest,
    };
    let ending = closes(scan, None, carrier, O_UNWRITTEN, rest);
    if ending.latin.is_empty() && !onset.pair {
        return Some(open(latin, ending.rest));
    }
    onset.write(latin);
    latin.push("o");
    Some(finish(latin, O_UNWRITTEN, ending))
}

/// A consonant with nothing written on it, for a vowel that has none.
const PLAIN: Letter = Letter::of('อ');

/// Writes the letters of `latin` a second time, for the mark `ๆ`. Rule 8.1
/// of the standard: a word before the mark is written twice. `scan` holds
/// the syllable that the letters spell.
fn repeat(scan: &Scan<'_>, latin: &mut Spelling) {
    let letters = *latin;
    latin.push(if starts_with_vowel_sound(scan, 0) {
        "-"
    } else {
        " "
    });
    latin.append(&letters);
}

/// Writes the hyphen that rule 3 of the standard sets after a syllable:
/// before a syllable that starts with a vowel, and between a vowel and
/// `ng`. `at` is the place after the syllable, and `open` says that the
/// syllable ends with a vowel.
#[inline]
fn hyphen(scan: &Scan<'_>, at: Place, open: bool, latin: &mut Spelling) {
    // Both rules ask about the first consonant of the next syllable, so
    // one look at it tells which rule to ask. Most often it is neither.
    let hyphen = match scan.scalar(after_lead(scan, at)) {
        'อ' => starts_with_vowel_sound(scan, at),
        'ง' => open && starts_with_ng(scan, at),
        _ => false,
    };
    if hyphen && latin.len() < LIMIT {
        latin.push("-");
    }
}

/// Reads the syllable at the start of `text`, or the sign for "and so on".
/// `before` is the input up to `text`.
///
/// One call reads one syllable. It looks ahead past the syllable as far
/// as the next syllable that is certain: at most a row of seven
/// consonants without vowel signs ([`ROW_LIMIT`]) and a few letters more.
/// It looks back two characters at most. It also writes the hyphen that the standard
/// sets after the syllable, and reads the repetition mark `ๆ` after it.
///
/// Returns `None` for a character that the tables spell: a consonant or a
/// vowel on its own, a mark with no consonant, `ฯ`, and `ๆ` with nothing
/// to repeat.
pub(super) fn read<'text>(before: &str, text: &'text str) -> Option<Spelled<'text>> {
    let spelled = |spelling, rest| Spelled {
        spelling,
        shape: Shape::Plain,
        rest,
    };
    let scan = Scan::new(text);
    let mut latin = Spelling::new();
    if scan.scalar(0) == 'ฯ' {
        if let Some(rest) = text.strip_prefix("ฯลฯ") {
            // Rule 8.5 of the standard: the sign is read `la`.
            latin.push("la");
            return Some(spelled(latin, rest));
        }
    }
    let syllable = syllable(before, &scan, &mut latin)?;
    let place = syllable.rest;
    if latin.is_empty() {
        // A silenced consonant: nothing to repeat, and no hyphen.
        return Some(spelled(latin, scan.text(place)));
    }
    let mut at = place;
    if latin.len().saturating_mul(2) < LIMIT {
        if scan.scalar(place) == 'ๆ' {
            repeat(&scan, &mut latin);
            at = step(place);
        } else if scan.unit(place).ends() {
            // One space may stand before the mark. The text after a space
            // is not part of the scan, so it gets a scan of its own.
            if let Some(after) = scan.text(place).strip_prefix(" ๆ") {
                repeat(&scan, &mut latin);
                hyphen(&Scan::new(after), 0, syllable.open, &mut latin);
                return Some(spelled(latin, after));
            }
        }
    }
    hyphen(&scan, at, syllable.open, &mut latin);
    Some(spelled(latin, scan.text(at)))
}
