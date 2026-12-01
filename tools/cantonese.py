#!/usr/bin/env python3
"""Builds src/generated/cantonese.bin: Han characters as the Hong Kong
government spells their Cantonese reading. `tools/generate.py` writes it.

    python3 tools/cantonese.py [--list]

The reading of a character is Unihan's kCantonese, which holds one Jyutping
syllable for a character, "the most customary" one (Unicode Standard Annex
38). The tone is dropped. A character without the field takes the reading of
its traditional form, where Unihan_Variants.txt names one that has a reading,
and a compatibility ideograph the reading of the character it copies.

The spelling of a syllable is chosen by `spell` below from two things:

1. The spellings the government uses for each sound. They are listed in the
   appendix of Kataoka Shin, “香港政府粵語拼音”：一個亂中有序的系統, Newsletter of
   Chinese Language 93(1), 2014, The Chinese University of Hong Kong
   (https://www.cuhk.edu.hk/ics/clrc/crcl_93_1/kataoka.pdf), column "CCC
   (港拼) 1971": the government's Three Way Chinese Commercial/Telegraphic Code
   Book. `INITIALS` and `FINALS` hold them, with the spellings that the counts
   show beside them (`ee`, `ow`, `oon`).
2. How often each spelling stands for the syllable in names that the
   government publishes (tools/data/hk-spelling-counts.tsv, written by
   tools/hk_counts.py). The most frequent one wins, counted in names of people
   first. The others are kept as alternatives.

`--list` prints every syllable with its spelling and its alternatives.

The table (all numbers little-endian):

    0   4 bytes   "YUE1"
    4   u32       length of the whole table
    8   u16       number of spellings, S
    10  u16       number of blocks, B
    12  u32       where the offsets of the spellings start
    16  u32       where the text of the spellings starts
    20  B blocks of 16 bytes: u32 first code point, u32 number of entries,
        u32 where the block's data starts, u32 kind
          kind 0  a run of characters: one index of 10 bits for each, packed
                  from the low bit of the first byte
          kind 1  single characters, sorted: u16 distance from the first code
                  point, u16 index
    ..  the data of the blocks
    ..  S + 1 offsets (u16) into the text; spelling i is text[o[i-1]..o[i]]
    ..  the text: for each spelling the usual one, then a comma and an
        alternative for each alternative. ASCII letters and commas only.

Index 0 means that the character has no reading.
"""

import os
import re
import struct
import sys
import unicodedata

import hanja

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Jyutping initial -> the government's spellings, the usual one first.
# The government does not mark the puff of breath: `b` and `p` are both `p`.
INITIALS = {
    "b": ["p", "b"], "p": ["p"], "m": ["m"], "f": ["f"],
    "d": ["t", "d"], "t": ["t"], "n": ["n"], "l": ["l"],
    "g": ["k", "g"], "k": ["k"], "ng": ["ng"], "h": ["h"],
    "gw": ["kw"], "kw": ["kw"], "w": ["w"],
    "z": ["ch", "ts"], "c": ["ch", "ts"], "s": ["s", "sh"],
    "j": ["y"], "": [""],
}

# Jyutping final -> the government's spellings. The first is used for a
# syllable that the counts do not decide.
FINALS = {
    "aa": ["a", "ah", "ar"], "aai": ["ai"], "aau": ["au", "ow"], "aam": ["am"],
    "aan": ["an"], "aang": ["ang"], "aap": ["ap"], "aat": ["at"], "aak": ["ak", "ark"],
    "ai": ["ai"], "au": ["au", "ow", "ou"], "am": ["am", "um", "om"], "an": ["an", "un"],
    "ang": ["ang"], "ap": ["ap", "op", "up"], "at": ["at", "ut"], "ak": ["ak", "uk"],
    "e": ["e", "eh"], "ei": ["ei", "ee", "i", "ay"], "eng": ["eng"],
    "ek": ["ek", "ik", "eck"], "en": ["en"], "et": ["et"], "eu": ["eu"],
    "eoi": ["ui"], "eon": ["un", "uen"], "eot": ["ut"],
    "i": ["i", "ee"], "iu": ["iu", "ew"], "im": ["im"], "in": ["in"],
    "ing": ["ing"], "ip": ["ip"], "it": ["it"], "ik": ["ik", "ick", "ek"],
    "o": ["o", "or", "aw", "oh"], "oi": ["oi", "oy"], "ou": ["o", "oo", "ou"],
    "on": ["on"], "ong": ["ong"], "ot": ["ot"], "ok": ["ok", "ock"],
    "oe": ["oeh", "eur"], "oeng": ["eung", "eong", "oung"], "oek": ["euk"],
    "u": ["u", "oo"], "ui": ["ui", "ooi"], "un": ["oon", "un"], "ut": ["ut", "oot"],
    "ung": ["ung", "ong"], "uk": ["uk", "ook"],
    "yu": ["u", "ue"], "yun": ["uen", "un"], "yut": ["uet"],
    "m": ["m"], "ng": ["ng"],
}

# Spellings of a whole syllable that are not an initial and a final. The old
# vowel of `zi ci si` was written `z`: `Tsz Wan Shan`, and `Sze` in names.
WHOLE = {
    "zi": ["Tsz", "Tze"], "ci": ["Tsz"], "si": ["Sze", "Sz"], "sei": ["Sze"],
}

# The fewest names of people that decide a spelling, and the fewest names of
# people and streets together when people are too few.
ENOUGH_PEOPLE = 5
ENOUGH_NAMES = 3


def parts(syllable):
    """A Jyutping syllable as its initial and its final."""
    if syllable in ("m", "ng"):
        return "", syllable
    for initial in sorted(INITIALS, key=len, reverse=True):
        if initial and syllable.startswith(initial) and syllable[len(initial) :] in FINALS:
            return initial, syllable[len(initial) :]
    return "", syllable


def spellings_of(syllable):
    """Every spelling the government's habits allow for a syllable, the
    one built from the first initial and the first final at the head."""
    initial, final = parts(syllable)
    if final not in FINALS:
        raise ValueError(f"unknown final in {syllable}")
    initials = list(INITIALS[initial])
    if initial == "g" and final in ("u", "un", "ui", "ut"):
        # `Kwu Tung` and `Kwun Tong`: a `w` before the long `u`.
        initials.append("kw")
    if initial == "j" and final.startswith("i"):
        # `Ip` beside `Yip`.
        initials.append("")
    built = [(first + last).capitalize() for first in initials for last in FINALS[final]]
    return list(dict.fromkeys(built + WHOLE.get(syllable, [])))


def load_counts():
    """Syllable -> spelling -> (count in people's names, count in streets)."""
    counts = {}
    path = os.path.join(ROOT, "tools/data/hk-spelling-counts.tsv")
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#") or not line.strip():
                continue
            syllable, spelling, persons, roads = line.rstrip("\n").split("\t")
            counts.setdefault(syllable, {})[spelling] = (int(persons), int(roads))
    return counts


def spell(syllable, counts):
    """(usual spelling, alternatives) of a syllable.

    Only spellings that `spellings_of` allows are counted, so that a name in
    another language (`Chen` for 陳) or another reading (`Au` for 區, read
    `keoi` in other words) decides nothing.
    """
    allowed = spellings_of(syllable)
    seen = counts.get(syllable, {})
    people = {s: seen.get(s, (0, 0))[0] for s in allowed}
    both = {s: sum(seen.get(s, (0, 0))) for s in allowed}
    if sum(people.values()) >= ENOUGH_PEOPLE:
        score = people
    elif sum(both.values()) >= ENOUGH_NAMES:
        score = both
    else:
        score = {s: 0 for s in allowed}
    # The most frequent, and the spelling built by rule among equals.
    usual = max(allowed, key=lambda s: (score[s], -allowed.index(s)))
    total = sum(both.values())
    others = [s for s in allowed if s != usual and both[s] >= 3 and both[s] * 20 >= total]
    others.sort(key=lambda s: (-both[s], allowed.index(s)))
    return usual, others[:4]


def readings():
    """Character -> Jyutping syllable without tone."""
    syllables = {
        chr(point): re.sub(r"\d", "", value.split(" ")[0])
        for point, value in hanja.field("kCantonese").items()
    }
    borrowed = {}
    for point, value in hanja.field("kTraditionalVariant").items():
        scalar = chr(point)
        if scalar in syllables:
            continue
        found = {
            syllables[form]
            for form in (chr(int(v.split("<")[0][2:], 16)) for v in value.split(" "))
            if form in syllables
        }
        # Two traditional forms with two readings: no rule can choose.
        if len(found) == 1:
            borrowed[scalar] = found.pop()
    syllables.update(borrowed)
    # A compatibility ideograph is a second code point for a character, and
    # is read as that character: U+F9E1 is 李. Its canonical decomposition
    # names the character, and never changes.
    copies = {}
    for code in list(range(0xF900, 0xFB00)) + list(range(0x2F800, 0x2FA20)):
        scalar = chr(code)
        original = unicodedata.normalize("NFD", scalar)
        if scalar not in syllables and original != scalar and original in syllables:
            copies[scalar] = syllables[original]
    syllables.update(copies)
    return syllables, len(borrowed), len(copies)


# The runs of characters that get an index each, and the first code points
# of the areas whose characters are listed singly.
RUNS = [(0x3400, 0x4DBF), (0x4E00, 0x9FFF)]
SINGLES = [0xF900, 0x20000, 0x30000]


def build(syllables, counts):
    """The table as bytes, and the spelling of every syllable."""
    spelled = {syllable: spell(syllable, counts) for syllable in sorted(set(syllables.values()))}
    entries = sorted({(usual, tuple(others)) for usual, others in spelled.values()})
    index_of = {entry: number + 1 for number, entry in enumerate(entries)}
    assert len(entries) < 1024, "an index has 10 bits"
    index = {
        scalar: index_of[(spelled[syllable][0], tuple(spelled[syllable][1]))]
        for scalar, syllable in syllables.items()
    }

    blocks = []
    covered = set()
    for first, last in RUNS:
        bits = 0
        for position, code in enumerate(range(first, last + 1)):
            bits |= index.get(chr(code), 0) << (10 * position)
            covered.add(chr(code))
        count = last - first + 1
        blocks.append((first, count, 0, bits.to_bytes((count * 10 + 7) // 8 + 1, "little")))
    for number, first in enumerate(SINGLES):
        limit = SINGLES[number + 1] if number + 1 < len(SINGLES) else 0x110000
        limit = min(limit, first + 0x10000)
        inside = sorted(ord(s) for s in index if first <= ord(s) < limit and s not in covered)
        covered.update(chr(code) for code in inside)
        data = b"".join(struct.pack("<HH", code - first, index[chr(code)]) for code in inside)
        blocks.append((first, len(inside), 1, data))
    assert covered >= set(index), "a character is outside every block"

    text = b""
    offsets = [0]
    for usual, others in entries:
        text += ",".join((usual,) + others).encode("ascii")
        offsets.append(len(text))
    header = 20 + 16 * len(blocks)
    position = header
    directory = b""
    body = b""
    for first, count, kind, data in blocks:
        directory += struct.pack("<IIII", first, count, position, kind)
        body += data
        position += len(data)
    offsets_at = position
    text_at = offsets_at + 2 * len(offsets)
    length = text_at + len(text)
    table = (
        b"YUE1"
        + struct.pack("<IHHII", length, len(entries), len(blocks), offsets_at, text_at)
        + directory
        + body
        + b"".join(struct.pack("<H", offset) for offset in offsets)
        + text
    )
    assert len(table) == length
    return table, spelled, blocks


def table_and_digest():
    """For `tools/generate.py`: the table as bytes, and the text of
    tests/data/cantonese-digest.tsv, which a test compares with what the
    Rust code reads back from the table."""
    syllables, _, _ = readings()
    table, spelled, _ = build(syllables, load_counts())
    # The number of characters, and an FNV-1a hash of `character, tab, usual
    # spelling, tab, alternatives with commas, newline` for each, in code
    # point order.
    digest = 0xCBF29CE484222325
    for scalar in sorted(syllables):
        usual, others = spelled[syllables[scalar]]
        for byte in f"{scalar}\t{usual}\t{','.join(others)}\n".encode("utf-8"):
            digest = ((digest ^ byte) * 0x100000001B3) % 2**64
    text = (
        "# Written by tools/generate.py (tools/cantonese.py). A test reads every character\n"
        "# back from src/generated/cantonese.bin and compares.\n"
        f"characters\t{len(syllables)}\nbytes\t{len(table)}\nfnv1a64\t{digest:016x}\n"
    )
    return table, text


def main(arguments):
    """Prints the size of the table, and with `--list` every syllable with
    its spelling and its alternatives."""
    syllables, borrowed, copies = readings()
    table, spelled, blocks = build(syllables, load_counts())
    if "--list" in arguments:
        for syllable, (usual, others) in sorted(spelled.items()):
            print(f"{syllable}\t{usual}\t{' '.join(others)}")
    sizes = ", ".join(f"U+{first:04X} {len(data)}" for first, _, _, data in blocks)
    print(
        f"{len(table)} bytes: {len(syllables)} characters ({borrowed} read as their traditional "
        f"form, {copies} as the character they copy), {len(spelled)} syllables, "
        f"{len({usual for usual, _ in spelled.values()})} usual spellings. Blocks: {sizes}",
        file=sys.stderr,
    )


if __name__ == "__main__":
    main(sys.argv[1:])
