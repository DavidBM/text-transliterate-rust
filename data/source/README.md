# Embedded table sources

| Files | Source | Terms and notices |
| --- | --- | --- |
| `glibc-2.43-locales.tar.gz` | 361 of the 370 locale source files in `localedata/locales` of the [GNU libc 2.43 release archive](https://ftp.gnu.org/gnu/glibc/glibc-2.43.tar.xz), each unmodified. The section below says which files are left out. The release archive SHA-256 is `d9c86c6b5dbddb43a3e08270c5844fc5177d19442cf5b8df4be7c07cd5fa3831`. | Every file in the archive states that the Free Software Foundation claims no copyright interest in its locale data, and that this does not affect the license of the GNU C Library as a whole. GNU libc's [LGPL text](LICENSE-GLIBC-LGPL-2.1) and [additional notices](GLIBC-NOTICES) are included. |
| `AnyAscii-table.tsv.gz` | [AnyAscii 0.3.3](https://github.com/anyascii/anyascii/tree/2c07da46be94346fecdc8f5a2c42fa7cf09fca00). The uncompressed TSV SHA-256 is `63d405125a149ed646b6f932be96414e2db4b9ff5c3cb1fac49f6386a6fb1fa9`. | [ISC](LICENSE-AnyAscii) |
| `Unicode-Scripts.txt.gz` | [Unicode 18.0.0 script property data](https://www.unicode.org/Public/18.0.0/ucd/Scripts.txt). The uncompressed file SHA-256 is `0071fd81b6aeae25f6e8bce8efec3066a6476a91b49bdb2f52dc76e817862a6a`. | [Unicode License V3](LICENSE-Unicode) |
| `Unicode-DerivedGeneralCategory.txt.gz` | [Unicode 18.0.0 general category data](https://www.unicode.org/Public/18.0.0/ucd/extracted/DerivedGeneralCategory.txt). The uncompressed file SHA-256 is `d6b151d2d40ee9b1876d26f417980f45ffae47b6055ccf7203cb31f07a030f94`. | [Unicode License V3](LICENSE-Unicode) |

Run `python3 tools/generate.py` from the repository root to regenerate the
`src/generated*` files and Cargo feature declarations from these snapshots.
Only development of the tables requires Python. Cargo uses the checked-in
generated files. No downloads, system locale data, or C compiler are needed.

The generator parses each glibc transliteration section, resolves inherited
rules, and stores a shared neutral table and deduplicated locale overrides. The
source archive retains the full order of every upstream replacement. Each
runtime row stores the first directly representable ASCII replacement or the
first candidate when it needs a further fold. The generator also compiles
ASCII overrides for canonically decomposed counterparts where the glibc rule
defines a decomposition as a candidate.

## Which source decides a spelling

- **AnyAscii** decides the neutral spelling of every character it maps.
- **glibc** decides it for the characters that AnyAscii does not map, and
  for the 39 characters in `KEEP_GLIBC` in `tools/generate.py`: currency
  signs, arrows, and negated signs. `tests/data/anyascii-differences.tsv`
  lists each one with both spellings and the reason.
- **glibc** also gives each locale the rules that are its own, which are the
  rules of the locale that differ from those of the glibc `C` locale.
  `tools/generate.py` lists where the crate departs from them, with the
  reason for each: `DROPPED_LOCALES` (Hungarian, Luxembourgish, Yiddish,
  Vietnamese, the Ethiopic locales, and Ukrainian, which is code),
  `CORRECTED_LOCALE_RULES` (two Serbian slips of case), and `MNS_5217_2012`
  (Mongolian).
- **The Unicode general category** tells capital from small letters, for the
  rule that fits a capital's replacement to the case of the word. Cherokee
  and the characters of the Common script are left out of that rule.

The Greek locales follow ELOT 743 and the Ukrainian ones the Ukrainian
standard of 2010. Both are code, in `src/greek.rs` and `src/ukrainian.rs`,
and not tables.

## The glibc files that are left out

The archive holds a locale file only if the file states that the Free
Software Foundation claims no copyright interest in its locale data. Nine
files of the release are left out:

| Files | Why | What they say about transliteration |
| --- | --- | --- |
| `C`, `bi_VU`, `gbm_IN`, `hif_FJ`, `sah_RU`, `sm_WS`, `to_TO` | They carry no such statement. | No rule. Each copies another locale or includes shared files. |
| `ab_GE` | Its header places it under the LGPL. | No rule. It copies `ka_GE`. |
| `cns11643_stroke` | It names a further license, for collation data. | Nothing. |

`UNVENDORED` in `tools/generate.py` records which locale each of them copies
and which shared files it includes, so their locale names still resolve.
The generated tables are the same with and without these files.
`python3 tools/generate.py --vendor-glibc <glibc source tree>` rebuilds the
archive, and fails if a file without the statement is not listed there or
no longer matches its entry.

The statement speaks of the Foundation's own interest in the locale data.
Whether that settles the terms for your use is a question for your own
legal review. The text of the LGPL and the other notices of the GNU C
Library are kept beside the archive for that purpose.

The generated scalar tables have a direct-index page for U+0080–U+017F plus
sorted records for the remaining Unicode scalars. Record offsets refer to a
deduplicated UTF-8 output pool. Sequence rules are sorted by their first
character, then longest match first. AnyAscii rows are grouped using Unicode
Script properties so Cargo can omit unselected script data.
