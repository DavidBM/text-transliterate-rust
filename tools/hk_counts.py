#!/usr/bin/env python3
"""Counts how the Hong Kong government spells each Cantonese syllable.

There is no published table of the government's spelling. This script counts
it in lists that the government publishes in Chinese and in English, line by
line in the same order:

    honours   List of Recipients of Hong Kong Special Administrative Region
              Honours and Awards, Administration Wing
              https://www.admwing.gov.hk/opendata/honours/honour-list_en.json
              https://www.admwing.gov.hk/opendata/honours/honour-list_tc.json
    jp        Justices of the Peace List, official and non-official
              https://www.info.gov.hk/jp/source/opendata/opendata_Official_JPs_en.json
              (and _tc, and Non-official_JPs_en, _tc)
    dc        List of District Council Members, 2020-23 and 2024-27
              https://www.districtcouncils.gov.hk/datagovhk/psi/List_of_DC_members/
              List_of_DC_members_2020-23_en.csv (and _tc, and 2024-27)
    streets   Road Network (2nd Generation), Transport Department, the fields
              STREET_ENAME and STREET_CNAME of CENTERLINE.kmz
              https://static.data.gov.hk/td/road-network-v2/CENTERLINE.kmz

All are on https://data.gov.hk and were read on 1 December 2026.

A name is used when it has as many syllables in English as characters in
Chinese: `CHAN Tai-man` and `陳大文` give 陳 = Chan, 大 = Tai, 文 = Man. Each
person counts once. Each character is then looked up in Unihan's kCantonese,
and the spelling is counted under that syllable.

The output holds counts only, no names:

    tools/data/hk-spelling-counts.tsv   syllable, spelling, people, streets
    tests/data/measured-cantonese.tsv   the 100 most common family names and
                                        the 150 most common characters of
                                        given names, with their usual spelling

    python3 tools/hk_counts.py UNIHAN_READINGS DIRECTORY

DIRECTORY holds the files above under these names: honours/en.json,
honours/tc.json, jp/Official_JPs_en.json, jp/Official_JPs_tc.json,
jp/Non-official_JPs_en.json, jp/Non-official_JPs_tc.json, dc/2020-23-en.csv,
dc/2020-23-tc.csv, dc/2024-27-en.csv, dc/2024-27-tc.csv, and streets.tsv
(English name, tab, Chinese name, one street on a line).
"""

import collections
import csv
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HAN = "㐀-鿿\U00020000-\U0003ffff"

# Words after a Chinese name in the lists: `陳大文議員`.
TITLES = [
    "議員", "先生", "女士", "小姐", "博士", "教授", "醫生", "太平紳士", "法官", "大律師",
    "律師", "工程師", "測量師", "校長", "牧師", "神父", "修女", "法師", "大紫荊勳賢", "夫人",
    "太太", "爵士", "主教", "院士", "總警司", "警司", "督察", "機長", "修士", "司鐸",
    "居士", "道長", "建築師", "會計師", "資深大律師", "大法官", "首席法官", "裁判官",
]
# Words before an English name that are written in capitals in some lists.
NOT_A_NAME = {"MR", "MS", "MRS", "DR", "THE", "SIR", "PROF", "MISS"}

# The last word of a street name, in Chinese and in English.
STREET_ZH = [
    "交匯處", "迴旋處", "行車天橋", "天橋", "隧道", "公路", "大道", "街", "道", "路",
    "里", "巷", "徑", "坊", "圍", "台", "臺", "橋",
]
STREET_EN = {
    "STREET", "ROAD", "LANE", "PATH", "AVENUE", "INTERCHANGE", "ROUNDABOUT", "FLYOVER",
    "TUNNEL", "HIGHWAY", "BRIDGE", "SQUARE", "TERRACE", "DRIVE", "CIRCUIT", "CRESCENT",
    "CLOSE", "COURT", "PLACE", "WALK", "RISE", "ROW", "BYPASS",
}


def chinese_name(text):
    """The name at the start of `text`, without the title after it."""
    match = re.match(rf"^([{HAN}]+)", text.strip())
    if not match:
        return None
    name = match.group(1)
    again = True
    while again:
        again = False
        for title in sorted(TITLES, key=len, reverse=True):
            if name.endswith(title) and len(name) > len(title) + 1:
                name = name[: -len(title)]
                again = True
    return name


def english_name(text):
    """(family syllables, given syllables) of `CHAN Tai-man`, or None."""
    text = re.sub(r"\(.*?\)", "", text) + " "
    match = re.search(
        r"(?<![A-Za-z])((?:[A-Z][A-Z'’]+(?:-[A-Z]+)?\s+){1,3})([A-Z][a-z]+(?:-[a-z]+){0,2})(?![a-z])",
        text,
    )
    if not match:
        return None
    family = [part for word in match.group(1).split() for part in word.split("-")]
    family = [part.capitalize() for part in family if part not in NOT_A_NAME]
    given = [part.capitalize() for part in match.group(2).split("-")]
    return family, given


def people(directory):
    """(Chinese name, family syllables, given syllables), each person once."""
    seen, found = set(), []

    def add(chinese, english):
        name = chinese_name(chinese) if chinese else None
        parts = english_name(english) if english else None
        if not name or not parts:
            return
        key = (name, tuple(parts[0]), tuple(parts[1]))
        if key not in seen:
            seen.add(key)
            found.append((name, parts[0], parts[1]))

    def load(path):
        with open(os.path.join(directory, path), encoding="utf-8-sig") as file:
            return json.load(file)

    english, chinese = load("honours/en.json"), load("honours/tc.json")
    assert len(english) == len(chinese)
    for one, other in zip(english, chinese):
        add(other["name_tc"], one["name_en"])
    for part in ("Official_JPs", "Non-official_JPs"):
        english, chinese = load(f"jp/{part}_en.json"), load(f"jp/{part}_tc.json")
        assert len(english) == len(chinese)
        for one, other in zip(english, chinese):
            add(other["cname"], one["ename"])
    for term in ("2020-23", "2024-27"):
        rows = []
        for language in ("en", "tc"):
            path = os.path.join(directory, f"dc/{term}-{language}.csv")
            with open(path, encoding="utf-8-sig", errors="replace") as file:
                rows.append(list(csv.reader(file)))
        assert len(rows[0]) == len(rows[1])
        for one, other in zip(rows[0][1:], rows[1][1:]):
            if len(one) > 1 and len(other) > 1:
                add(other[1], one[1])
    return found


def streets(directory):
    """(character, spelling) for every street whose name is spelled out."""
    pairs = []
    with open(os.path.join(directory, "streets.tsv"), encoding="utf-8") as lines:
        for line in lines:
            if line.count("\t") != 1:
                continue
            english, chinese = line.rstrip("\r\n").split("\t")
            if not re.fullmatch(rf"[{HAN}]+", chinese) or not re.fullmatch(r"[A-Z' ]+", english):
                continue
            words = english.split()
            kind = next((k for k in STREET_ZH if chinese.endswith(k) and len(chinese) > len(k)), None)
            if kind is None or not words or words[-1] not in STREET_EN:
                continue
            name, words = chinese[: -len(kind)], words[:-1]
            if len(words) == len(name) and len(name) >= 2:
                pairs.extend((scalar, word.capitalize()) for scalar, word in zip(name, words))
    return pairs


def cantonese(path):
    """Character -> Jyutping syllable without its tone."""
    readings = {}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#") or not line.strip():
                continue
            code, field, value = line.rstrip("\n").split("\t")
            if field == "kCantonese":
                readings[chr(int(code[2:], 16))] = re.sub(r"\d", "", value.split(" ")[0])
    return readings


def main(arguments):
    if len(arguments) != 2:
        sys.exit(__doc__)
    readings = cantonese(arguments[0])
    directory = arguments[1]
    in_people = collections.defaultdict(collections.Counter)
    family = collections.defaultdict(collections.Counter)
    given = collections.defaultdict(collections.Counter)
    used = skipped = 0
    for name, family_part, given_part in people(directory):
        syllables = family_part + given_part
        if len(name) != len(syllables):
            skipped += 1
            continue
        used += 1
        family["".join(name[: len(family_part)])]["".join(family_part)] += 1
        for index, (scalar, spelling) in enumerate(zip(name, syllables)):
            if scalar in readings:
                in_people[readings[scalar]][spelling] += 1
            if index >= len(family_part):
                given[scalar][spelling] += 1
    # A street name is counted by its characters, each once: `Hung Hom Road`
    # and `Hung Hom Bypass` are one witness that 磡 is spelled `Hom`.
    in_streets = collections.defaultdict(collections.Counter)
    for scalar, spelling in sorted(set(streets(directory))):
        if scalar in readings:
            in_streets[readings[scalar]][spelling] += 1

    with open(os.path.join(ROOT, "tools/data/hk-spelling-counts.tsv"), "w", encoding="utf-8", newline="\n") as out:
        out.write("# How often each spelling stands for a Cantonese syllable in the names that the\n")
        out.write("# Hong Kong government publishes. Written by tools/hk_counts.py, which names the\n")
        out.write(f"# lists. {used} people (each once) and {sum(sum(c.values()) for c in in_streets.values())} characters of street names (each\n")
        out.write("# character once for a spelling). A spelling seen once is left out. Columns:\n")
        out.write("# Jyutping syllable, spelling, people with it, characters of street names with it.\n")
        for syllable in sorted(set(in_people) | set(in_streets)):
            spellings = set(in_people[syllable]) | set(in_streets[syllable])
            rows = [(in_people[syllable][s], in_streets[syllable][s], s) for s in spellings]
            for persons, roads, spelling in sorted(rows, key=lambda row: (-row[0] - row[1], row[2])):
                if persons + roads >= 2:
                    out.write(f"{syllable}\t{spelling}\t{persons}\t{roads}\n")

    with open(os.path.join(ROOT, "tests/data/measured-cantonese.tsv"), "w", encoding="utf-8", newline="\n") as out:
        out.write("# The usual spelling of names in lists of the Hong Kong government: the 100 most\n")
        out.write("# common family names and the 150 most common characters of given names among\n")
        out.write(f"# {used} people, each counted once. Sources: the honours list, the list of\n")
        out.write("# Justices of the Peace and the lists of District Council members, all on\n")
        out.write("# https://data.gov.hk, read 1 December 2026. tools/hk_counts.py names each file.\n")
        out.write("# Written by that script. Columns: kind, characters, usual spelling, how many\n")
        out.write("# people have that spelling, how many people have the characters, the other\n")
        out.write("# spellings with at least a twentieth of the people (spelling:count).\n")
        for kind, counts, limit in (("family", family, 100), ("given", given, 150)):
            ranked = sorted(counts.items(), key=lambda item: (-sum(item[1].values()), item[0]))
            for name, spellings in ranked[:limit]:
                total = sum(spellings.values())
                (usual, count), others = spellings.most_common(1)[0], spellings.most_common()[1:]
                shown = " ".join(f"{s}:{n}" for s, n in others if n * 20 >= total)
                out.write(f"{kind}\t{name}\t{usual}\t{count}\t{total}\t{shown}\n")
    print(f"{used} people used, {skipped} skipped (syllables and characters differ in number)")


if __name__ == "__main__":
    main(sys.argv[1:])
