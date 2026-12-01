#!/usr/bin/env python3
"""The Korean readings of Han characters (hanja), as a compact table.

Source: the field kHangul of the Unicode Han database (Unihan), version
18.0.0, file `Unihan_Readings.txt` (in `data/source/Unicode-Unihan-extract.txt.gz`). Unicode Standard Annex 38 documents it
(https://www.unicode.org/reports/tr38/#kHangul):

    Syntax: [ᄀ-ᄒ][ᅡ-ᅵ][ᆨ-ᇂ]?:[01ENX]{1,3}
    "The modern Korean pronunciation(s) for this ideograph in Hangul, with
    its source(s) following a colon. A value of 0 corresponds to KS X 1001,
    a value of 1 corresponds to KS X 1002, a value of E corresponds to
    한문 교육용 기초 한자 (漢文敎育用基礎漢字), and a value of N corresponds
    to 인명용 한자 (人名用漢字). A value of X indicates that a K-source was
    formerly at that code point but was later removed."

So the letters after the colon say where a reading comes from:

    0  KS X 1001, the Korean character set of 1987 (4,888 hanja)
    1  KS X 1002, its supplement
    E  the 1,800 hanja taught in schools, with the reading that is taught
    N  the hanja allowed in personal names, with the reading that the
       Supreme Court's list gives
    X  a character that a Korean standard once held

An example: `U+91D1 kHangul 금:0E 김:0N`.

# The reading that the table holds

One character, one reading: the one a word has in the middle (본음). The
Rust code applies the initial sound rule to it at the start of a word, so
the table holds 李 as 리 and 女 as 녀, not 이 and 여.

1. A reading that is only the initial sound rule applied to another reading
   of the same character is left out: 李 `리:0E 이:0` keeps 리. Such pairs
   exist because KS X 1001 encodes 李 twice, once for each sound.
2. Of the readings left, take the one with the best sources: taught in
   schools (E), else allowed in names (N), else in KS X 1001 (0), else in
   KS X 1002 (1). 金 `금:0E 김:0N` is 금, 樂 `락:0E 악:0N 요:0N` is 락.
3. Two readings with the same sources: the first one listed, which is the
   first in Hangul order. 45 characters are decided this way, and three of
   them are corrected in `OVERRIDES`.
4. `OVERRIDES` below corrects the rule where it picks a reading that is
   not the usual one. Each entry carries its reason.

A compatibility ideograph (U+F900 to U+FAFF) keeps its own kHangul reading:
KS X 1001 encodes U+F9E1 as "李 read 이". One without kHangul takes the
reading of the unified ideograph it stands for (kCompatibilityVariant in
`Unihan_IRGSources.txt`), so that text gives the same output before and
after Unicode normalization.

# The table

    offset  size  contents
    0       2     the letters "HJ"
    2       1     the version of the format, 1
    3       1     zero
    4       2     P, the number of pages
    6       2     S, the number of single entries
    8       2     R, the number of readings
    10      4·P   the pages: the page (code point / 256) and the index of
                  its first reading, two bytes each
    ..      32·P  one bitmap of 256 bits per page: bit n of byte m is set
                  when code point page·256 + 8·m + n has a reading
    ..      3·S   the single entries: code points in three bytes, sorted
    ..      2·R   the readings: first those of the pages, in the order of
                  the code points, then those of the single entries

Numbers are little-endian. A reading is the index of a Hangul syllable,
counted from U+AC00: 0 to 11,171, which fits in 14 bits. The two top bits
of its two bytes are zero.

A page with 8 or more characters gets a bitmap (36 bytes with its entry
in the list of pages). The characters of a page with fewer are single
entries (3 bytes each), which is smaller for the thinly filled pages of
Extension A and of plane 2.

`tools/generate.py` writes the table to `src/generated/hanja_ko.readings`.
Run this file to check the table against its source:

    python3 tools/hanja.py
"""

import gzip
import pathlib
import struct
import sys
import unicodedata

# The fields of the Unicode Han database that the crate uses, as one file.
# `data/source/README.md` says how it is made.
EXTRACT = pathlib.Path(__file__).resolve().parents[1] / "data" / "source" / "Unicode-Unihan-extract.txt.gz"

SYLLABLE_FIRST = 0xAC00
SYLLABLE_COUNT = 11172

# Indexes of the initials ㄴ, ㄹ, and ㅇ, and of the vowels, in the order
# of Unicode.
NIEUN, RIEUL, IEUNG = 2, 5, 11
A, AE, YA, YEO, YE, O, OE, YO, U, YU, EU, I = 0, 1, 2, 6, 7, 8, 11, 12, 13, 17, 18, 20

# Readings that the rule of the module comment gets wrong.
OVERRIDES = {
    # kHangul has `거:0E 차:0N`. Both readings are taught in schools (수레
    # 거, 수레 차), and 차 is the one of nearly every word (自動車 자동차,
    # 汽車 기차) and of the family name 차 (車, 195,000 people in 2015).
    "車": "차",
    # The next three are among the 45 characters that step 3 decides by the
    # order of the file. In each, the other reading is the usual one, and it
    # is the one that the older Unihan field kKorean lists first.
    # `비:0N 필:0N`. In names it is 필 (金鍾泌 김종필). 비 is the reading of
    # 分泌 (분비).
    "泌": "필",
    # `골:0N 활:0N`. 활 is the reading of nearly every word (滑走路 활주로,
    # 圓滑 원활). 골 is that of 滑稽 (골계) alone.
    "滑": "활",
    # `열:0N 인:0N`. 인 is the reading of the throat (咽喉 인후). 열 is that
    # of 嗚咽 (오열) alone.
    "咽": "인",
}

FORMAT_VERSION = 1
# A page with fewer characters than this is stored as single entries.
PAGE_MINIMUM = 8


def parts(syllable):
    """The indexes of the initial, the vowel, and the final of a syllable."""
    index = ord(syllable) - SYLLABLE_FIRST
    if not 0 <= index < SYLLABLE_COUNT:
        raise ValueError(f"{syllable!r} is not a Hangul syllable")
    return index // 588, index // 28 % 21, index % 28


def compose(initial, vowel, final):
    """The syllable of three indexes."""
    return chr(SYLLABLE_FIRST + (initial * 21 + vowel) * 28 + final)


def initial_sound(syllable):
    """The initial sound rule (두음법칙) of the Korean orthography, 한글
    맞춤법 (notice 2017-12 of the Ministry of Culture, Sports and Tourism)
    §10 to §12: what a Sino-Korean syllable becomes at the start of a word.
    The Rust function `initial_sound` is the same rule.

        §10  녀 뇨 뉴 니          become  여 요 유 이
        §11  랴 려 례 료 류 리    become  야 여 예 요 유 이
        §12  라 래 로 뢰 루 르    become  나 내 노 뇌 누 느
    """
    initial, vowel, final = parts(syllable)
    if initial == NIEUN and vowel in (YEO, YO, YU, I):
        return compose(IEUNG, vowel, final)
    if initial == RIEUL and vowel in (YA, YEO, YE, YO, YU, I):
        return compose(IEUNG, vowel, final)
    if initial == RIEUL and vowel in (A, AE, O, OE, U, EU):
        return compose(NIEUN, vowel, final)
    return syllable


def field(name, path=EXTRACT):
    """The values of one field of the Unicode Han database, by code point."""
    values = {}
    with gzip.open(path, "rt", encoding="utf-8") as stream:
        for line in stream:
            columns = line.rstrip("\n").split("\t")
            if len(columns) == 3 and columns[1] == name:
                values[int(columns[0][2:], 16)] = columns[2]
    return values


def listed(value):
    """The readings of one kHangul value with their sources, in the order
    of the file: `금:0E 김:0N` is [("금", "0E"), ("김", "0N")]."""
    readings = []
    for item in value.split():
        reading, _, sources = item.partition(":")
        # The file holds a syllable as one character. The syntax in the
        # annex is written with the three letters, so compose to be sure.
        reading = unicodedata.normalize("NFC", reading)
        if len(reading) != 1 or not sources or set(sources) - set("01ENX"):
            raise ValueError(f"not a kHangul value: {value!r}")
        parts(reading)
        readings.append((reading, sources))
    return readings


def rank(sources):
    """How good the sources of a reading are: schools, names, KS X 1001,
    KS X 1002."""
    return ("E" in sources, "N" in sources, "0" in sources, "1" in sources)


def choose(readings):
    """The one reading of a character that the table holds. See the module
    comment for the rule."""
    names = [reading for reading, _ in readings]
    kept = [
        (reading, sources)
        for reading, sources in readings
        if not any(other != reading and initial_sound(other) == reading for other in names)
    ]
    best = max(rank(sources) for _, sources in kept)
    return next(reading for reading, sources in kept if rank(sources) == best)


def hanja_readings():
    """The reading of every Han character that has one: code point to
    Hangul syllable."""
    hangul = field("kHangul")
    table = {code_point: choose(listed(value)) for code_point, value in hangul.items()}
    for character, reading in OVERRIDES.items():
        if reading not in [r for r, _ in listed(hangul[ord(character)])]:
            raise ValueError(f"{character}: {reading} is not one of its readings")
        table[ord(character)] = reading
    # A compatibility ideograph without a reading of its own.
    for code_point, value in field("kCompatibilityVariant").items():
        unified = int(value.split()[0][2:], 16)
        if code_point not in table and unified in table:
            table[code_point] = table[unified]
    return table


def hanja_table():
    """The table that `src/hanja.rs` reads, built from the Unicode Han
    database. The module comment describes the format."""
    table = hanja_readings()
    by_page = {}
    for code_point in sorted(table):
        by_page.setdefault(code_point >> 8, []).append(code_point)
    pages = [(page, members) for page, members in sorted(by_page.items()) if len(members) >= PAGE_MINIMUM]
    singles = [c for page, members in sorted(by_page.items()) if len(members) < PAGE_MINIMUM for c in members]

    directory, bitmaps, readings = b"", b"", []
    for page, members in pages:
        directory += struct.pack("<HH", page, len(readings))
        bitmap = bytearray(32)
        for code_point in members:
            low = code_point & 0xFF
            bitmap[low >> 3] |= 1 << (low & 7)
        bitmaps += bytes(bitmap)
        readings += [table[c] for c in members]
    readings += [table[c] for c in singles]
    entries = b"".join(struct.pack("<I", c)[:3] for c in singles)
    indexes = [ord(reading) - SYLLABLE_FIRST for reading in readings]
    assert all(0 <= index < SYLLABLE_COUNT for index in indexes)
    assert len(pages) < 1 << 16 and len(singles) < 1 << 16 and len(readings) < 1 << 16
    header = b"HJ" + struct.pack("<BBHHH", FORMAT_VERSION, 0, len(pages), len(singles), len(readings))
    return header + directory + bitmaps + entries + struct.pack(f"<{len(indexes)}H", *indexes)


def lookup(table, code_point):
    """Reads one reading from the built table, as the Rust code does. It is
    here to check the table against its source."""
    if table[:2] != b"HJ" or table[2] != FORMAT_VERSION:
        return None
    page_count, single_count, reading_count = struct.unpack_from("<HHH", table, 4)
    bitmaps = 10 + 4 * page_count
    entries = bitmaps + 32 * page_count
    readings = entries + 3 * single_count
    if len(table) != readings + 2 * reading_count:
        return None
    index = None
    for number in range(page_count):
        page, first = struct.unpack_from("<HH", table, 10 + 4 * number)
        if page == code_point >> 8:
            bitmap = table[bitmaps + 32 * number : bitmaps + 32 * number + 32]
            low = code_point & 0xFF
            if bitmap[low >> 3] >> (low & 7) & 1:
                before = sum(bin(byte).count("1") for byte in bitmap[: low >> 3])
                before += bin(bitmap[low >> 3] & ((1 << (low & 7)) - 1)).count("1")
                index = first + before
    for number in range(single_count):
        entry = int.from_bytes(table[entries + 3 * number : entries + 3 * number + 3], "little")
        if entry == code_point:
            index = reading_count - single_count + number
    if index is None or index >= reading_count:
        return None
    (reading,) = struct.unpack_from("<H", table, readings + 2 * index)
    return chr(SYLLABLE_FIRST + reading) if reading < SYLLABLE_COUNT else None


def main():
    """Checks the table against its source and prints its size.
    `tools/generate.py` writes the table."""
    readings = hanja_readings()
    table = hanja_table()
    # Every character with a reading, its neighbours, and one code point
    # of every page of Unicode.
    checked = set(readings) | {c + 1 for c in readings} | {c - 1 for c in readings}
    checked |= set(range(0, 0x110000, 251))
    for code_point in sorted(checked):
        assert lookup(table, code_point) == readings.get(code_point), hex(code_point)
    page_count, single_count, reading_count = struct.unpack_from("<HHH", table, 4)
    print(f"{len(readings)} characters, {page_count} pages, {single_count} single entries, {len(table)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main())
