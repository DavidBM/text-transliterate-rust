#!/usr/bin/env python3
"""The Han characters read `lü` and `nü`, which the tables spell with `yu`.

AnyAscii writes the Mandarin reading of a Han character without its marks, so
`吕` (lǚ) and `卢` (lú) are both `Lu`, and `女` (nǚ) and `奴` (nú) are both `Nu`.
A Chinese passport tells them apart: it prints the letter `ü` as `YU`.

    GB/T 28039-2011, "The Chinese phonetic alphabet spelling rules for Chinese
    names", section 6.2: where technical handling needs it (a citizen's
    passport, documents for abroad), the capital letter Ü may be replaced by
    YU: `Lǚ Hépíng` is written `LYU HEPING`.
    http://www.moe.gov.cn/ewebeditor/uploadfile/2015/01/13/20150113091249368.pdf

    National Immigration Administration, announcement of 29 September 2021 on
    the rules for printing the letter Ü in exit-entry documents: "the letter Ü
    in LÜ and NÜ shall be converted to YU; the letter Ü in LÜE and NÜE shall be
    converted to U".
    https://en.nia.gov.cn/n147418/n147468/c157943/content.html

So `lü` is `Lyu` and `nü` is `Nyu`, and `lüe` and `nüe` stay `Lue` and `Nue`,
which is what the tables hold already. Pinyin has no syllable `lue` or `nue`
with a plain `u`, so nothing is confused there. `--yue` writes `Lyue` and
`Nyue` for them all the same, for a maintainer who decides against the rule.

How AnyAscii chose its reading (src/main/java/com/anyascii/build/Unihan.kt at
the tag 0.3.3): the first value of kMandarin. A character without kMandarin
takes the first of kCantonese, kHangul, kJapanese, kXHC1983, kHanyuPinyin,
kVietnamese, kJapaneseOn, kJapaneseKun, kZhuang, and after that the reading of
a variant (Unihan_Variants.txt). Marks are then removed and the first letter
made a capital.

This script takes the first value of kMandarin too. A character is respelled
only when that value, without its tone, is `lü` or `nü`, and the table spells
the character `Lu` or `Nu`. A `Lu` that came from Vietnamese or Korean (the
compatibility characters U+F94A to U+F951 are `Nu` from the Korean `누`) is not
touched.

`tools/generate.py` calls `respelled`. Run this file to see what is
respelled and what is left alone:

    python3 tools/pinyin_u.py [--yue]
"""

import sys
import unicodedata

import hanja

# Tone marks of pinyin: grave, acute, macron, caron. The diaeresis of `ü`
# (U+0308) is not one of them and stays.
TONE_MARKS = {"̀", "́", "̄", "̌"}

# Pinyin syllable without tone -> the table spelling it has today, the
# spelling by the passport rule, and the spelling `--yue` gives.
SYLLABLES = {
    "lü": ("Lu", "Lyu", "Lyu"),
    "nü": ("Nu", "Nyu", "Nyu"),
    "lüe": ("Lue", "Lue", "Lyue"),
    "nüe": ("Nue", "Nue", "Nyue"),
}


def is_ideograph(scalar):
    """The ranges of `is_ideograph` in the crate's src/han.rs."""
    code = ord(scalar)
    return (
        0x3400 <= code <= 0x4DBF
        or 0x4E00 <= code <= 0x9FFF
        or 0xF900 <= code <= 0xFAFF
        or 0x20000 <= code <= 0x2FA1F
        or 0x30000 <= code <= 0x323AF
    )


def without_tone(pinyin):
    """`lǚ` -> `lü`: the tone mark goes, the two dots stay."""
    decomposed = unicodedata.normalize("NFD", pinyin)
    kept = "".join(mark for mark in decomposed if mark not in TONE_MARKS)
    return unicodedata.normalize("NFC", kept)


def mandarin():
    """Character -> every value of its kMandarin field, in the file's order."""
    return {chr(point): value.split(" ") for point, value in hanja.field("kMandarin").items()}


def respellings(readings, spellings, yue):
    """(character, new spelling, reason) for every character to respell, and
    the characters that are read with `ü` and were left alone, with why."""
    rows, left = [], []
    for scalar in sorted(readings):
        if not is_ideograph(scalar):
            continue
        syllable = without_tone(readings[scalar][0])
        if syllable not in SYLLABLES:
            continue
        today, by_rule, with_yue = SYLLABLES[syllable]
        new = with_yue if yue else by_rule
        have = spellings.get(scalar)
        if have != today:
            left.append((scalar, syllable, have, "the table does not hold the Mandarin reading"))
        elif new == today:
            left.append((scalar, syllable, have, "the passport rule writes this syllable with a plain U"))
        else:
            rows.append((scalar, new, "pinyin " + syllable))
    return rows, left


def respelled(spellings):
    """{character: spelling} for `tools/generate.py`: the Han characters
    that the tables spell `Lu` and `Nu` and Mandarin reads `lü` and `nü`.
    `spellings` is AnyAscii's table."""
    rows, _ = respellings(mandarin(), spellings, False)
    return {scalar: new for scalar, new, _ in rows}


def main(arguments):
    """Prints what is respelled and what is left alone, and why."""
    import generate

    _, _, spellings = generate.compile_supplement()
    rows, left = respellings(mandarin(), spellings, "--yue" in arguments)
    counts = {}
    for _, new, _ in rows:
        counts[new] = counts.get(new, 0) + 1
    print(f"{len(rows)} characters respelled: {counts}")
    reasons = {}
    for scalar, syllable, have, why in left:
        reasons.setdefault((syllable, why), []).append(f"{scalar}={have}")
    for (syllable, why), characters in sorted(reasons.items()):
        shown = " ".join(characters[:12]) + (" ..." if len(characters) > 12 else "")
        print(f"left alone, {syllable}, {len(characters)}: {why}: {shown}")


if __name__ == "__main__":
    main(sys.argv[1:])
