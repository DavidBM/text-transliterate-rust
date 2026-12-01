#!/usr/bin/env python3
"""Checks the family names of src/chinese_names.rs against the tables.

A Han character has one reading in the tables, the one it has in most words.
Some family names are read another way: `曾` is `céng` in `曾经` and `Zēng` as
a name. This script finds every such name in three lists of common family
names, and checks that each is either in `READ` below (the reading that
`family_name` returns) or in `KEPT` (the table reading stays, with the reason).

    python3 tools/family_names.py UNIHAN_VARIANTS [--rust] [--tsv]

It reads tools/data/family-name-lists.tsv, tests/data/anyascii.tsv and
tests/data/respelled-han.tsv, and fails if a name of the lists is not decided,
if a decided reading is the table reading, or if src/chinese_names.rs does not
hold exactly the decided names. `--rust` prints the match arms, and `--tsv`
prints the lines of tests/data/chinese-family-names.tsv.

The dictionaries behind each reading:

    X  新华字典 (Xinhua Zidian) as 汉典 gives it under 基本解释,
       https://www.zdic.net/hans/<character>, read 1 December 2026.
    M  教育部《重編國語辭典修訂本》 (Revised Mandarin Chinese Dictionary, Ministry
       of Education, Taipei), through https://www.moedict.tw/<word>.
    U  Unihan 18.0.0, field kXHC1983: the reading has an entry in 现代汉语词典
       (Xiandai Hanyu Cidian, 1983). The field does not say which sense.
"""

import itertools
import os
import re
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)

# Family name (every written form) -> reading as a name, syllable by
# syllable, and the dictionary note it rests on.
READ = {
    ("曾",): ("Zeng", "X zēng: 姓. M zēng: 姓, 如春秋時魯國有曾參"),
    ("单", "單"): ("Shan", "X shàn: 姓. M shàn: 姓, 如明代有單安仁"),
    ("区", "區"): ("Ou", "X ōu: 姓. M ōu: 姓, 如漢代有區博"),
    ("仇",): ("Qiu", "X qiú: 姓. M qiú: 姓, 如漢代有仇景"),
    ("解",): ("Xie", "X xiè: 姓. M xiè: 姓, 如春秋時晉國有解狐"),
    ("查",): ("Zha", "X zhā: 姓. M zhā: 姓, 如五代時南唐有查文徽"),
    ("朴",): ("Piao", "X piáo: 姓. M piáo: 姓 (M also has pú: 姓, the reading in Taiwan)"),
    ("缪", "繆"): ("Miao", "X miào: 姓. M miào: 姓, 如元代有繆主一"),
    ("翟",): ("Zhai", "X zhái: 姓. M zhái: 姓, 如明代有翟良"),
    ("薄",): ("Bo", "X bó: 姓. M bó: 姓, 如明代有薄珏"),
    ("都",): ("Du", "X dū: 姓. M dū: 姓, 如漢代有都稽"),
    ("卜",): ("Bu", "X bǔ: 姓. M bǔ: 姓, 如春秋時衛國有卜商"),
    ("乜",): ("Nie", "X niè: 姓. M niè: 姓, 如明代有蒙古酋長乜先"),
    ("盖", "蓋"): ("Ge", "X gě: 姓. M gě: 姓, 如漢代有蓋寬饒"),
    ("乐", "樂"): ("Yue", "X yuè: 姓. M yuè: 姓, 如戰國時燕國有樂毅"),
    ("覃",): ("Qin", "X qín: 姓 (and tán: 姓). M qín: 姓, 如明代有覃應充"),
    ("賁",): ("Ben", "M bēn: 姓, 如春秋時魯國有賁浦. The simplified 贲 is Ben in the tables"),
    ("万俟", "萬俟"): ("Mo Qi", "X 万 mò: 〔万俟〕复姓. M 万俟 mò qí: 複姓"),
    ("尉迟", "尉遲"): ("Yu Chi", "X 尉 yù: 〔尉迟〕复姓. M 尉遲 yù chí: 複姓, 如唐代的尉遲恭"),
    ("澹台", "澹臺"): ("Tan Tai", "X 澹 tán: 〔澹台〕复姓. M 澹臺 tán tái: 複姓"),
    ("拓跋",): ("Tuo Ba", "M 拓跋 tuò bá: 北魏的姓. U 拓 tuò"),
    ("单于", "單于"): ("Chan Yu", "X 单 chán: 〔单于〕. M 單于 chán yú"),
    ("乐正", "樂正"): ("Yue Zheng", "X 乐 yuè: 乐正. M 樂正 yuè zhèng: 複姓, 如戰國時有樂正克"),
}

# A second reading that some families of the name use: the name API can offer
# it as a variant. Name -> reading, note.
OTHER = {
    ("乐", "樂"): ("Le", "现代汉语词典 has the name under lè too; 乐 (Lè) and 乐 (Yuè) are two names"),
    ("覃",): ("Tan", "X tán: 姓"),
    ("盖", "蓋"): ("Gai", "the reading many families use today"),
    ("隗",): ("Kui", "X kuí: 姓 (and wěi: 姓)"),
    ("钭", "鈄"): ("Tou", "U tǒu, the reading of 现代汉语词典; X has dǒu: 姓"),
    ("賁",): ("Bi", "X bì: 姓"),
    ("朴",): ("Pu", "M pú: 姓, the reading in Taiwan"),
}

# Names of the lists whose list reading is not the table reading, and which
# keep the table reading. Name -> reason.
KEPT = {
    "隗": "Kuí in the list, and the dictionaries have Wěi too (X both, M only wěi): the table's Wei stays",
    "鈄": "Tǒu in the list and in kXHC1983, and X has dǒu: 姓, which is the table's Dou",
    "钭": "as 鈄",
    "能": "Nài in the list; neither X nor M has the name under nài",
    "子車": "Zǐjū in the list; neither X nor M has the name, and 车 jū is the chess piece only",
    "子车": "as 子車",
    "閭丘": "Lüqiu is the table reading, LyuQiu, once ü is YU",
    "闾丘": "as 閭丘",
}

# Forms that Unihan_Variants.txt gives and that no family writes: the other
# character is another word.
NOT_A_FORM = {"蔔", "乾", "段乾", "樸", "單於", "单於", "𰰡"}

TONE_MARKS = {"̀", "́", "̄", "̌"}


def table_style(pinyin):
    """`Lǚ` -> `Lyu`, `Zēng` -> `Zeng`: a syllable as the tables spell it."""
    decomposed = unicodedata.normalize("NFD", pinyin.lower())
    plain = unicodedata.normalize("NFC", "".join(m for m in decomposed if m not in TONE_MARKS))
    plain = {"lü": "lyu", "nü": "nyu"}.get(plain, plain.replace("ü", "u"))
    return plain.capitalize()


def load_tables():
    """The tables of the crate: AnyAscii's, with the respellings."""
    import generate

    tables, _, _ = generate.compile_supplement()
    return {source: value for table in tables.values() for source, value in table.items()}


def load_variants(path):
    """Character -> its simplified and traditional forms."""
    forms = {}
    with open(path, encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#") or not line.strip():
                continue
            code, field, value = line.rstrip("\n").split("\t")
            if field in ("kSimplifiedVariant", "kTraditionalVariant"):
                scalar = chr(int(code[2:], 16))
                for other in value.split(" "):
                    forms.setdefault(scalar, []).append(chr(int(other.split("<")[0][2:], 16)))
    return forms


def load_lists():
    """Family name -> the readings the lists give, in the tables' style."""
    names = {}
    with open(os.path.join(HERE, "data/family-name-lists.tsv"), encoding="utf-8") as lines:
        for line in lines:
            if line.startswith("#") or not line.strip():
                continue
            _, name, reading = line.rstrip("\n").split("\t")
            for choice in reading.split("/"):
                # A double name is one word in the lists, `Ouyang`, and is
                # compared as one word.
                syllables = choice.split()
                names.setdefault(name, set()).add("".join(table_style(s) for s in syllables))
    return names


def main(arguments):
    flags = {argument for argument in arguments if argument.startswith("--")}
    paths = [argument for argument in arguments if not argument.startswith("--")]
    if len(paths) != 1:
        sys.exit(__doc__)
    tables = load_tables()
    variants = load_variants(paths[0])
    lists = load_lists()

    def table(name):
        return "".join(tables.get(scalar, "?") for scalar in name)

    decided = {form: reading for forms, (reading, _) in READ.items() for form in forms}
    errors = []
    checked = 0
    for name in sorted(lists):
        options = [list(dict.fromkeys([scalar] + variants.get(scalar, []))) for scalar in name]
        for form in ("".join(choice) for choice in itertools.product(*options)):
            checked += 1
            if table(form).lower() in {reading.lower() for reading in lists[name]}:
                continue
            if form in decided or form in KEPT or form in NOT_A_FORM:
                continue
            errors.append(f"{form} (of {name}): the table has {table(form)}, the lists {lists[name]}")
    for form, reading in decided.items():
        if table(form) == reading.replace(" ", ""):
            errors.append(f"{form}: {reading} is the table reading")
    source = open(os.path.join(ROOT, "src/chinese_names.rs"), encoding="utf-8").read()
    in_source = set(re.findall(r"=> \"([A-Za-z]+)\",\s+// (\S+)", source))
    wanted = {(reading.replace(" ", ""), form) for form, reading in decided.items()}
    wanted |= {(reading, form) for forms, (reading, _) in OTHER.items() for form in forms}
    for missing in sorted(wanted - in_source):
        errors.append(f"src/chinese_names.rs lacks {missing}")
    for extra in sorted(in_source - wanted):
        errors.append(f"src/chinese_names.rs has {extra}, which is not decided here")
    if "--rust" in flags:
        for forms, (reading, _) in READ.items():
            for form in forms:
                pattern = ", ".join(f"'{scalar}'" for scalar in form)
                print(f"        ({pattern}) => \"{reading.replace(' ', '')}\", // {form}")
    if "--tsv" in flags:
        for forms, (reading, note) in READ.items():
            for form in forms:
                print(f"{form}\t{reading.replace(' ', '')}\t{table(form)}\t{note}")
    print(
        f"{len(lists)} names of the lists, {checked} forms checked, "
        f"{len(decided)} forms read as a name, {len(KEPT)} kept",
        file=sys.stderr,
    )
    if errors:
        sys.exit("\n".join(errors))


if __name__ == "__main__":
    main(sys.argv[1:])
