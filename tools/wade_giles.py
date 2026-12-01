#!/usr/bin/env python3
"""Writes the table of src/wade_giles.rs: pinyin syllable -> Wade-Giles.

The table is built from the rules of Wade-Giles below, not copied from a
list, and then compared with a published list: all 409 rows of the comparison
table of Taiwan's Bureau of Consular Affairs (tests/data/wade-giles-boca.tsv).
The two agree on every row.

    python3 tools/wade_giles.py            check src/wade_giles.rs
    python3 tools/wade_giles.py --write    rewrite the table in src/wade_giles.rs
    python3 tools/wade_giles.py --merged   print the syllables that share a spelling
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# Wade-Giles for each pinyin consonant at the start of a syllable. The
# apostrophe marks a puff of breath: `p'` is pinyin `p`, and `p` is pinyin `b`.
INITIALS = {
    "b": "p", "p": "p'", "m": "m", "f": "f",
    "d": "t", "t": "t'", "n": "n", "l": "l",
    "g": "k", "k": "k'", "h": "h",
    "j": "ch", "q": "ch'", "x": "hs",
    "zh": "ch", "ch": "ch'", "sh": "sh", "r": "j",
    "z": "ts", "c": "ts'", "s": "s",
}

# Syllables without a consonant, which pinyin writes with `y` or `w`.
WHOLE = {
    "yi": "i", "ye": "yeh", "you": "yu", "yan": "yen", "yong": "yung",
    "yu": "yü", "yue": "yüeh", "yuan": "yüan", "yun": "yün",
    "er": "erh", "e": "o",
}

# The rest of the syllable, where Wade-Giles differs from pinyin.
FINALS = {"ie": "ieh", "ian": "ien", "iong": "iung", "ong": "ung", "üe": "üeh"}

# Where the Bureau's table allows two spellings, the one `wade_giles`
# returns. See the module comment of src/wade_giles.rs.
CHOSEN = {"yi": "Yi"}
# The other of the two, which `other_spelling` returns.
OTHER = {"ge": "Ke", "ke": "Ke", "he": "He", "yi": "I", "e": "E"}

# Syllables that the Bureau's table lacks and that the first kMandarin reading
# of some character in Unihan 18.0.0 has. The same rules spell them. Left out:
# `m`, `n`, `ng` (sounds, not syllables), `tunwa` and `wong` (not Mandarin).
EXTRA = ["biang", "bong", "cei", "den", "dia", "din", "fiao", "kei", "nun", "rua"]


def classic(pinyin):
    """A pinyin syllable (small letters, `ü` written) in Wade-Giles as Wade and
    Giles wrote it, apart from the marks on `ê` and `ŭ`."""
    if pinyin in WHOLE:
        return WHOLE[pinyin]
    match = re.match(r"^(zh|ch|sh|[bpmfdtnlgkhjqxrzcs]?)(.*)$", pinyin)
    initial, final = match.group(1), match.group(2)
    if initial == "":
        return pinyin
    # After `j q x` pinyin writes `ü` as `u`.
    if initial in "jqx" and final.startswith("u"):
        final = "ü" + final[1:]
    # The vowel of `zhi chi shi ri` is `ih`, and of `zi ci si` is `ŭ`.
    if final == "i" and initial in ("zh", "ch", "sh", "r"):
        return INITIALS[initial] + "ih"
    if final == "i" and initial in ("z", "c", "s"):
        return {"z": "tzu", "c": "tz'u", "s": "ssu"}[initial]
    if final == "e" and initial in ("g", "k", "h"):
        final = "o"
    elif final == "uo" and initial not in ("g", "k", "h", "sh"):
        final = "o"
    elif final == "ui" and initial in ("g", "k"):
        final = "uei"
    else:
        final = FINALS.get(final, final)
    return INITIALS[initial] + final


def passport(pinyin):
    """Wade-Giles as a passport prints it: no apostrophe, no dots on `u`."""
    if pinyin in CHOSEN:
        return CHOSEN[pinyin]
    return classic(pinyin).replace("'", "").replace("ü", "u").capitalize()


def table_style(pinyin):
    """The syllable as the crate's tables spell it: `lü` is `Lyu`."""
    special = {"lü": "Lyu", "nü": "Nyu", "lüe": "Lue", "nüe": "Nue", "lüan": "Luan"}
    return special.get(pinyin, pinyin.replace("ü", "u").capitalize())


def bureau():
    """(zhuyin, [Wade-Giles spellings], pinyin with ü) for each row."""
    rows = []
    with open(os.path.join(ROOT, "tests/data/wade-giles-boca.tsv"), encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#") or not line.strip():
                continue
            zhuyin, wade, _, _, hanyu = line.rstrip("\n").split("\t")
            pinyin = hanyu.lower()
            # The Bureau prints `LU` for both ㄌㄨ and ㄌㄩ. The Zhuyin tells.
            if "ㄩ" in zhuyin and pinyin[0] in "ln":
                pinyin = pinyin.replace("u", "ü", 1)
            rows.append((zhuyin, wade.split("/"), pinyin))
    return rows


def main(arguments):
    rows = bureau()
    errors = []
    arms = {}
    for zhuyin, spellings, pinyin in rows:
        mine = passport(pinyin)
        if mine.upper() not in spellings:
            errors.append(f"{zhuyin} {pinyin}: the rules give {mine}, the Bureau {spellings}")
        if len(spellings) > 1:
            other = [s for s in spellings if s != mine.upper()]
            if [OTHER.get(pinyin, "").upper()] != other:
                errors.append(f"{zhuyin} {pinyin}: the other spelling is {other}")
        key = table_style(pinyin)
        if arms.setdefault(key, mine) != mine:
            errors.append(f"{key} has two spellings: {arms[key]} and {mine}")
    for pinyin in EXTRA:
        arms[table_style(pinyin)] = passport(pinyin)
    # The spelling a maintainer may choose for `lüe` and `nüe`.
    arms["Lyue"] = passport("lüe")
    arms["Nyue"] = passport("nüe")

    lines = [f'        "{key}" => "{value}",' for key, value in sorted(arms.items())]
    block = "\n".join(lines)
    path = os.path.join(ROOT, "src/wade_giles.rs")
    source = open(path, encoding="utf-8").read()
    begin, end = "        // BEGIN TABLE (tools/wade_giles.py)\n", "        // END TABLE\n"
    head, rest = source.split(begin)
    _, tail = rest.split(end)
    wanted = head + begin + block + "\n" + end + tail
    if "--write" in arguments:
        open(path, "w", encoding="utf-8", newline="\n").write(wanted)
    elif wanted != source:
        errors.append("src/wade_giles.rs does not hold the table: run with --write")
    if "--merged" in arguments:
        groups = {}
        for key, value in sorted(arms.items()):
            groups.setdefault(value, []).append(key)
        merged = {value: keys for value, keys in groups.items() if len(keys) > 1}
        for value, keys in sorted(merged.items()):
            print(f"{value}\t{' '.join(keys)}")
        print(f"{len(merged)} spellings stand for {sum(map(len, merged.values()))} syllables", file=sys.stderr)
    print(f"{len(rows)} rows of the Bureau's table, {len(arms)} syllables in the table", file=sys.stderr)
    if errors:
        sys.exit("\n".join(errors))


if __name__ == "__main__":
    main(sys.argv[1:])
