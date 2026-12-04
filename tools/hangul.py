#!/usr/bin/env python3
"""Hangul syllables by the Revised Romanization of Korean.

The standard is 국어의 로마자 표기법, notice 2000-8 of the Ministry of
Culture and Tourism (7 July 2000), as amended by notice 2014-42 of the
Ministry of Culture, Sports and Tourism (5 December 2014). The National
Institute of Korean Language publishes it:

    Korean:  https://korean.go.kr/kornorms/regltn/regltnView.do?regltn_code=0004
    English: https://www.korean.go.kr/front_eng/roman/roman_01.do

A precomposed syllable, U+AC00 to U+D7A3, is an initial consonant, a vowel,
and a final consonant, which can be missing. `syllable` spells each part
from the three tables below and joins them, with a capital first.

Here each syllable is spelled on its own. Its final consonant is written as
it sounds at the end of a word, which is the standard's rule for personal
names (chapter 3, clause 4: "이름에서 일어나는 음운 변화는 표기에 반영하지
않는다", sound changes inside a name are not shown: 한복남 Han Boknam, 홍빛나
Hong Bitna). The tables hold these spellings, for a syllable that stands
alone. The sound changes between the syllables of a word are code:
`src/hangul.rs` reads a word as a whole.

`tools/generate.py` fills the tables with `syllable`. Run this file to see
which examples of the standard a syllable on its own does not reproduce:

    python3 tools/hangul.py
"""

import pathlib
import sys

FIRST = 0xAC00
LAST = 0xD7A3

# The 19 initial consonants, in the order of Unicode (U+1100 to U+1112).
#
# Source: chapter 2, clause 2 of the standard, which lists
#   ㄱ g,k  ㄲ kk  ㅋ k  ㄷ d,t  ㄸ tt  ㅌ t  ㅂ b,p  ㅃ pp  ㅍ p
#   ㅈ j  ㅉ jj  ㅊ ch  ㅅ s  ㅆ ss  ㅎ h  ㄴ n  ㅁ m  ㅇ ng  ㄹ r,l
# and its two notes, which choose between the pairs:
#   note 1: "‘ㄱ, ㄷ, ㅂ’은 모음 앞에서는 ‘g, d, b’로 ... 적는다"
#           (g, d, b before a vowel). An initial always stands before a vowel.
#   note 2: "‘ㄹ’은 모음 앞에서는 ‘r’로 ... 적는다" (r before a vowel).
# ㅇ has no sound as an initial (영동 Yeongdong): its `ng` is the final.
INITIALS = (
    ("ᄀ", "g"),    # note 1: 구미 Gumi
    ("ᄁ", "kk"),   # 벚꽃 beotkkot
    ("ᄂ", "n"),    # 남산 Namsan
    ("ᄃ", "d"),    # note 1: 독도 Dokdo
    ("ᄄ", "tt"),
    ("ᄅ", "r"),    # note 2: 구리 Guri
    ("ᄆ", "m"),    # 묵호 Mukho
    ("ᄇ", "b"),    # note 1: 부산 Busan
    ("ᄈ", "pp"),
    ("ᄉ", "s"),    # 세종 Sejong
    ("ᄊ", "ss"),
    ("ᄋ", ""),     # no sound: 영동 Yeongdong, 울산 Ulsan
    ("ᄌ", "j"),    # 제주 Jeju
    ("ᄍ", "jj"),
    ("ᄎ", "ch"),   # 충청 Chungcheong
    ("ᄏ", "k"),
    ("ᄐ", "t"),    # 퇴계로 Toegyero
    ("ᄑ", "p"),    # 팔당 Paldang
    ("ᄒ", "h"),    # 한밭 Hanbat
)

# The 21 vowels, in the order of Unicode (U+1161 to U+1175).
#
# Source: chapter 2, clause 1 of the standard:
#   ㅏ a  ㅓ eo  ㅗ o  ㅜ u  ㅡ eu  ㅣ i  ㅐ ae  ㅔ e  ㅚ oe  ㅟ wi
#   ㅑ ya  ㅕ yeo  ㅛ yo  ㅠ yu  ㅒ yae  ㅖ ye  ㅘ wa  ㅙ wae  ㅝ wo  ㅞ we  ㅢ ui
# Note 1: ㅢ is `ui` even where it sounds as ㅣ (광희문 Gwanghuimun).
# Note 2: a long vowel is not marked.
VOWELS = (
    ("ᅡ", "a"), ("ᅢ", "ae"), ("ᅣ", "ya"), ("ᅤ", "yae"), ("ᅥ", "eo"),
    ("ᅦ", "e"), ("ᅧ", "yeo"), ("ᅨ", "ye"), ("ᅩ", "o"), ("ᅪ", "wa"),
    ("ᅫ", "wae"), ("ᅬ", "oe"), ("ᅭ", "yo"), ("ᅮ", "u"), ("ᅯ", "wo"),
    ("ᅰ", "we"), ("ᅱ", "wi"), ("ᅲ", "yu"), ("ᅳ", "eu"), ("ᅴ", "ui"),
    ("ᅵ", "i"),
)

# The 28 finals, in the order of Unicode: none, then U+11A8 to U+11C2.
#
# The standard writes Korean as it is pronounced (chapter 1, clause 1: "국어의
# 표준 발음법에 따라 적는 것을 원칙으로 한다"), and at the end of a word
# writes ㄱ ㄷ ㅂ as k t p (chapter 2, clause 2, note 1) and ㄹ as l (note 2).
# Which of the seven sounds a written final has at the end of a word is the
# matter of the Standard Pronunciation (표준 발음법, part 2 of 표준어 규정,
# notice 2017-13 of the Ministry of Culture, Sports and Tourism,
# https://korean.go.kr/kornorms/regltn/regltnView.do?regltn_code=0002):
#   §8  only ㄱ ㄴ ㄷ ㄹ ㅁ ㅂ ㅇ are pronounced as finals
#   §9  ㄲ ㅋ are [ㄱ]; ㅅ ㅆ ㅈ ㅊ ㅌ are [ㄷ]; ㅍ is [ㅂ]
#   §10 ㄳ is [ㄱ]; ㄵ is [ㄴ]; ㄼ ㄽ ㄾ are [ㄹ]; ㅄ is [ㅂ]
#   §11 ㄺ ㄻ ㄿ are [ㄱ ㅁ ㅂ]
#   §12 ㅎ: in ㄶ ㅀ it is not pronounced. Alone it is [ㄷ], which the
#       commentary to §12 states and §18 lists (ㄷ: ㅅ ㅆ ㅈ ㅊ ㅌ ㅎ).
# §10 makes two exceptions that a table of finals cannot hold: the verb 밟-
# is [밥] before a consonant (밟다 [밥따]), and 넓- is [넙] in 넓죽하다 and
# 넓둥글다. Both are spelled here as every syllable with ㄼ: Bal, Neol.
FINALS = (
    ("", ""),
    ("ᆨ", "k"),    # note 1: 옥천 Okcheon
    ("ᆩ", "k"),    # §9: 닦다 [닥따]
    ("ᆪ", "k"),    # §10: 넋 [넉]
    ("ᆫ", "n"),    # 한밭 Hanbat
    ("ᆬ", "n"),    # §10: 앉다 [안따]
    ("ᆭ", "n"),    # §12: 않네 [안네]
    ("ᆮ", "t"),    # note 1: 월곶 [월곧] Wolgot
    ("ᆯ", "l"),    # note 2: 칠곡 Chilgok
    ("ᆰ", "k"),    # §11: 닭 [닥]
    ("ᆱ", "m"),    # §11: 삶 [삼]
    ("ᆲ", "l"),    # §10: 여덟 [여덜]
    ("ᆳ", "l"),    # §10: 외곬 [외골]
    ("ᆴ", "l"),    # §10: 핥다 [할따]
    ("ᆵ", "p"),    # §11: 읊다 [읍따]
    ("ᆶ", "l"),    # §12: 뚫네 [뚤네]
    ("ᆷ", "m"),    # 임실 Imsil
    ("ᆸ", "p"),    # note 1: 합덕 Hapdeok
    ("ᆹ", "p"),    # §10: 값 [갑]
    ("ᆺ", "t"),    # §9: 옷 [옫]; 샛별 saetbyeol
    ("ᆻ", "t"),    # §9: 있다 [읻따]
    ("ᆼ", "ng"),   # 영동 Yeongdong
    ("ᆽ", "t"),    # §9: 월곶 [월곧] Wolgot
    ("ᆾ", "t"),    # §9: 벚꽃 [벋꼳] beotkkot; 홍빛나 Hong Bitna
    ("ᆿ", "k"),    # §9: 키읔 [키윽]
    ("ᇀ", "t"),    # §9: 한밭 [한받] Hanbat
    ("ᇁ", "p"),    # §9: 앞 [압]
    ("ᇂ", "t"),    # §12 commentary and §18: 히읗 [히읃]
)

assert len(INITIALS) == 19 and len(VOWELS) == 21 and len(FINALS) == 28

# The 28 finals before a vowel, in the order of FINALS (표준 발음법 §13, §14, §12.4).
# Kept identical to `LINKED` in `src/hangul.rs`, and tested against `hangul::written`.
LINKED = (
    "", "g", "kk", "ks", "n", "nj", "n", "d", "r", "lg", "lm", "lb", "ls", "lt",
    "lp", "r", "m", "b", "ps", "s", "ss", "ng", "j", "ch", "k", "t", "p", "",
)
assert len(LINKED) == 28

INITIAL_G = 0
INITIAL_N = 2
INITIAL_D = 3
INITIAL_R = 5
INITIAL_M = 6
INITIAL_S = 9
INITIAL_NONE = 11
INITIAL_J = 12
INITIAL_H = 18

FINAL_NJ = 5
FINAL_NH = 6
FINAL_D = 7
FINAL_LT = 13
FINAL_LH = 15
FINAL_J = 22
FINAL_T = 25
FINAL_H = 27


def _breathed(last):
    return last in (FINAL_H, FINAL_NH, FINAL_LH)


def _coda(last, next_initial, palatal):
    """The final of a syllable before `next_initial` (and `palatal` vowel `ㅣ`/`ㅕ`)."""
    plain = FINALS[last][1]
    if last == 0:
        return ""
    if next_initial == INITIAL_NONE:
        if last == FINAL_D and palatal:
            return "j"
        if last == FINAL_T and palatal:
            return "ch"
        if last == FINAL_LT and palatal:
            return "lch"
        return LINKED[last]
    if next_initial == INITIAL_H:
        if last == FINAL_D and palatal:
            return ""
        if last == FINAL_J:
            return ""
        if last == FINAL_NJ:
            return "n"
        return plain
    if next_initial in (INITIAL_G, INITIAL_D, INITIAL_J, INITIAL_S) and _breathed(last):
        if last == FINAL_NH:
            return "n"
        if last == FINAL_LH:
            return "l"
        return ""
    if next_initial in (INITIAL_N, INITIAL_M, INITIAL_R):
        if plain == "k":
            return "ng"
        if plain == "t":
            return "n"
        if plain == "p":
            return "m"
        if plain == "n" and next_initial == INITIAL_R:
            return "l"
        return plain
    return plain


def _onset(initial, palatal, prev_last):
    """The initial of a syllable after a syllable ending in `prev_last`."""
    plain = INITIALS[initial][1]
    if prev_last == 0:
        return plain
    prev_closing = FINALS[prev_last][1]
    if initial == INITIAL_R:
        return "l" if prev_closing in ("l", "n") else "n"
    if initial == INITIAL_N and prev_closing == "l":
        return "l"
    if initial == INITIAL_G and _breathed(prev_last):
        return "k"
    if initial == INITIAL_D and _breathed(prev_last):
        return "t"
    if initial == INITIAL_J and _breathed(prev_last):
        return "ch"
    if initial == INITIAL_H:
        if prev_last == FINAL_D and palatal:
            return "ch"
        if prev_last in (FINAL_J, FINAL_NJ):
            return "ch"
        return plain
    return plain


def _pack(letters, limit):
    """Packs up to `limit` ASCII bytes little-endian into an integer."""
    encoded = letters.encode("ascii")
    if len(encoded) > limit:
        raise ValueError(f"{letters!r} exceeds {limit} bytes")
    return sum(byte << (8 * index) for index, byte in enumerate(encoded))


def emit_tables(path):
    """Writes `src/generated_hangul.rs`: the packed junction, vowel, and final
    tables used by `hangul::write_run`."""
    junctions = []
    for last in range(28):
        for initial in range(19):
            for palatal in (False, True):
                letters = _coda(last, initial, palatal) + _onset(initial, palatal, last)
                junctions.append(_pack(letters, 4) | (len(letters) << 56))
    vowels = [
        _pack(spelling, 3) | (len(spelling) << 24)
        for _, spelling in VOWELS
    ]
    finals = [
        _pack(spelling, 2) | (len(spelling) << 24)
        for _, spelling in FINALS
    ]
    lines = [
        "// Generated by tools/hangul.py. Do not edit.",
        "// Run `python3 tools/generate.py` to rebuild.",
        "",
        "/// Packed coda + onset letters between two Hangul syllables, indexed by",
        "/// `previous_final * 38 + initial * 2 + palatal`, where `palatal` is 1",
        "/// when the next vowel is `ㅣ` or `ㅕ`. The letters sit in the lowest",
        "/// bytes (at most four), and the count sits in the highest byte.",
        "pub(super) static JUNCTIONS: [u64; 1064] = [",
    ]
    for index in range(0, len(junctions), 8):
        row = ", ".join(f"0x{value:016x}" for value in junctions[index:index + 8])
        lines.append(f"    {row},")
    lines.extend([
        "];",
        "",
        "/// Packed vowel spellings in Unicode order, with the byte count in the",
        "/// highest byte.",
        "pub(super) static VOWEL_WORDS: [u32; 21] = [",
    ])
    for index in range(0, len(vowels), 8):
        row = ", ".join(f"0x{value:08x}" for value in vowels[index:index + 8])
        lines.append(f"    {row},")
    lines.extend([
        "];",
        "",
        "/// Packed word-final spellings in Unicode order, with the byte count in",
        "/// the highest byte.",
        "pub(super) static FINAL_WORDS: [u32; 28] = [",
    ])
    for index in range(0, len(finals), 8):
        row = ", ".join(f"0x{value:08x}" for value in finals[index:index + 8])
        lines.append(f"    {row},")
    lines.append("];")
    pathlib.Path(path).write_text("\n".join(lines) + "\n", encoding="utf-8")


def parts(code_point):
    """The indexes of the initial, the vowel, and the final of a precomposed
    syllable, as the Unicode Standard composes it (section 3.12)."""
    if not FIRST <= code_point <= LAST:
        raise ValueError(f"U+{code_point:04X} is not a precomposed Hangul syllable")
    index = code_point - FIRST
    return index // 588, index // 28 % 21, index % 28


def syllable(code_point):
    """The spelling of one precomposed Hangul syllable, with a capital:
    `syllable(ord("박")) == "Bak"`."""
    initial, vowel, final = parts(code_point)
    spelling = INITIALS[initial][1] + VOWELS[vowel][1] + FINALS[final][1]
    return spelling[0].upper() + spelling[1:]


def romanize(text):
    """Spells every precomposed syllable of `text` and copies the rest."""
    return "".join(
        syllable(ord(c)) if FIRST <= ord(c) <= LAST else c for c in text
    )


# Every example of the standard, with its clause. The third field says
# whether the syllable-by-syllable rule covers the example:
#   "yes"    the standard's spelling is the syllables one by one
#   "change" the standard shows a sound change between two syllables, or
#            links a final consonant to the vowel after it
#   "hyphen" the standard writes a hyphen, which this crate leaves out
#   "letter" clause 8: the reversible letter-by-letter spelling, which is a
#            different system
# The comparison ignores case, spaces, and hyphens, because capitals and
# word division are not the matter of this table.
STANDARD_EXAMPLES = (
    ("광희문", "Gwanghuimun", "yes", "2.1 note 1"),
    ("구미", "Gumi", "yes", "2.2 note 1"),
    ("영동", "Yeongdong", "yes", "2.2 note 1"),
    ("백암", "Baegam", "change", "2.2 note 1"),
    ("옥천", "Okcheon", "yes", "2.2 note 1"),
    ("합덕", "Hapdeok", "yes", "2.2 note 1"),
    ("호법", "Hobeop", "yes", "2.2 note 1"),
    ("월곶", "Wolgot", "yes", "2.2 note 1"),
    ("벚꽃", "beotkkot", "yes", "2.2 note 1"),
    ("한밭", "Hanbat", "yes", "2.2 note 1"),
    ("구리", "Guri", "yes", "2.2 note 2"),
    ("설악", "Seorak", "change", "2.2 note 2"),
    ("칠곡", "Chilgok", "yes", "2.2 note 2"),
    ("임실", "Imsil", "yes", "2.2 note 2"),
    ("울릉", "Ulleung", "change", "2.2 note 2"),
    ("대관령", "Daegwallyeong", "change", "2.2 note 2"),
    ("백마", "Baengma", "change", "3.1.1"),
    ("신문로", "Sinmunno", "change", "3.1.1"),
    ("종로", "Jongno", "change", "3.1.1"),
    ("왕십리", "Wangsimni", "change", "3.1.1"),
    ("별내", "Byeollae", "change", "3.1.1"),
    ("신라", "Silla", "change", "3.1.1"),
    ("학여울", "Hangnyeoul", "change", "3.1.2"),
    ("알약", "allyak", "change", "3.1.2"),
    ("해돋이", "haedoji", "change", "3.1.3"),
    ("같이", "gachi", "change", "3.1.3"),
    ("굳히다", "guchida", "change", "3.1.3"),
    ("좋고", "joko", "change", "3.1.4"),
    ("놓다", "nota", "change", "3.1.4"),
    ("잡혀", "japyeo", "change", "3.1.4"),
    ("낳지", "nachi", "change", "3.1.4"),
    ("묵호", "Mukho", "yes", "3.1.4"),
    ("집현전", "Jiphyeonjeon", "yes", "3.1.4"),
    ("압구정", "Apgujeong", "yes", "3.1 note"),
    ("낙동강", "Nakdonggang", "yes", "3.1 note"),
    ("죽변", "Jukbyeon", "yes", "3.1 note"),
    ("낙성대", "Nakseongdae", "yes", "3.1 note"),
    ("합정", "Hapjeong", "yes", "3.1 note"),
    ("팔당", "Paldang", "yes", "3.1 note"),
    ("샛별", "saetbyeol", "yes", "3.1 note"),
    ("울산", "Ulsan", "yes", "3.1 note"),
    ("중앙", "Jung-ang", "hyphen", "3.2"),
    ("반구대", "Ban-gudae", "hyphen", "3.2"),
    ("세운", "Se-un", "hyphen", "3.2"),
    ("해운대", "Hae-undae", "hyphen", "3.2"),
    ("부산", "Busan", "yes", "3.3"),
    ("세종", "Sejong", "yes", "3.3"),
    ("민용하", "Min Yongha", "yes", "3.4"),
    ("송나리", "Song Nari", "yes", "3.4"),
    ("한복남", "Han Boknam", "yes", "3.4.1"),
    ("홍빛나", "Hong Bitna", "yes", "3.4.1"),
    ("충청북도", "Chungcheongbuk-do", "hyphen", "3.5"),
    ("제주도", "Jeju-do", "hyphen", "3.5"),
    ("의정부시", "Uijeongbu-si", "hyphen", "3.5"),
    ("양주군", "Yangju-gun", "hyphen", "3.5"),
    ("도봉구", "Dobong-gu", "hyphen", "3.5"),
    ("신창읍", "Sinchang-eup", "hyphen", "3.5"),
    ("삼죽면", "Samjuk-myeon", "hyphen", "3.5"),
    ("인왕리", "Inwang-ri", "hyphen", "3.5"),
    ("당산동", "Dangsan-dong", "hyphen", "3.5"),
    ("봉천", "Bongcheon", "yes", "3.5"),
    ("종로", "Jongno", "change", "3.5"),
    ("퇴계로", "Toegyero", "yes", "3.5"),
    ("청주", "Cheongju", "yes", "3.5 note"),
    ("함평", "Hampyeong", "yes", "3.5 note"),
    ("순창", "Sunchang", "yes", "3.5 note"),
    ("남산", "Namsan", "yes", "3.6"),
    ("속리산", "Songnisan", "change", "3.6"),
    ("금강", "Geumgang", "yes", "3.6"),
    ("독도", "Dokdo", "yes", "3.6"),
    ("경복궁", "Gyeongbokgung", "yes", "3.6"),
    ("무량수전", "Muryangsujeon", "yes", "3.6"),
    ("연화교", "Yeonhwagyo", "yes", "3.6"),
    ("극락전", "Geungnakjeon", "change", "3.6"),
    ("안압지", "Anapji", "yes", "3.6"),
    ("남한산성", "Namhansanseong", "yes", "3.6"),
    ("화랑대", "Hwarangdae", "yes", "3.6"),
    ("불국사", "Bulguksa", "yes", "3.6"),
    ("현충사", "Hyeonchungsa", "yes", "3.6"),
    ("독립문", "Dongnimmun", "change", "3.6"),
    ("오죽헌", "Ojukheon", "yes", "3.6"),
    ("촉석루", "Chokseongnu", "change", "3.6"),
    ("종묘", "Jongmyo", "yes", "3.6"),
    ("다보탑", "Dabotap", "yes", "3.6"),
    ("집", "jib", "letter", "3.8"),
    ("짚", "jip", "letter", "3.8"),
    ("밖", "bakk", "letter", "3.8"),
    ("값", "gabs", "letter", "3.8"),
    ("붓꽃", "buskkoch", "letter", "3.8"),
    ("먹는", "meogneun", "letter", "3.8"),
    ("독립", "doglib", "letter", "3.8"),
    ("문리", "munli", "letter", "3.8"),
    ("물엿", "mul-yeos", "letter", "3.8"),
    ("굳이", "gud-i", "letter", "3.8"),
    ("좋다", "johda", "letter", "3.8"),
    ("가곡", "gagog", "letter", "3.8"),
    ("조랑말", "jolangmal", "letter", "3.8"),
    ("없었습니다", "eobs-eoss-seubnida", "letter", "3.8"),
)


def plain(text):
    """Small letters only: capitals, spaces, and hyphens are left out."""
    return "".join(c for c in text.lower() if c.isalpha())


def check_examples():
    """Checks `syllable` against every example of the standard. Returns the
    lines of a report: the examples it does not reproduce, by kind."""
    report = []
    counts = {}
    for hangul, expected, kind, clause in STANDARD_EXAMPLES:
        got = romanize(hangul)
        same = plain(got) == plain(expected)
        counts.setdefault(kind, [0, 0])
        counts[kind][0] += 1
        counts[kind][1] += same
        if kind in ("yes", "hyphen") and not same:
            raise AssertionError(f"{hangul}: {got}, the standard has {expected} ({clause})")
        if kind == "change" and same:
            raise AssertionError(f"{hangul}: marked as a sound change, yet {got} matches")
        if not same:
            report.append(f"{kind}\t{clause}\t{hangul}\t{expected}\t{got}")
    for kind, (total, same) in sorted(counts.items()):
        report.append(f"# {kind}: {same} of {total} reproduced")
    return report


def main():
    """Prints the examples of the standard that `syllable` does not
    reproduce, by kind. `tools/generate.py` fills the tables with
    `syllable`, and fails if an example that it should reproduce differs."""
    for line in check_examples():
        print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
