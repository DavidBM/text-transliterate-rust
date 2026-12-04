# Working in this repository

`text-transliterate` converts Unicode text to ASCII. People store its output
and search by it, so the crate makes a few promises that every change has to
keep. This file says what they are, how the repository checks them, and how
to make the common kinds of change. It is written for coding agents and
reads the same for people.

## The promises

| Promise | What keeps it |
| --- | --- |
| **The output does not change** for an input that converted before, except in a major release. | `tests/snapshot.rs` holds a digest of the output for every Unicode character in every profile. |
| **The neutral profile spells a character as AnyAscii 0.3.3 does**, unless that is wrong for every language that writes the character. Each difference is listed with its reason. | `tests/anyascii.rs` compares every character with the `any_ascii` crate. `tests/data/anyascii-differences.tsv` is the list. |
| **A locale writes what a reader of its language expects**: the country's standard where there is one, and common practice otherwise. | `tests/data/reading-*.tsv` hold the examples of each standard, and `tests/reading.rs` checks every line. |
| **Conversion never panics.** | Clippy lints in `src/lib.rs` forbid indexing, slicing, unwrapping, and unchecked arithmetic. `proofs/no-panic` fails to link if a panic is reachable. |
| **No `unsafe` code.** | `#![forbid(unsafe_code)]`. |
| **No dependencies**, and `no_std` with `alloc`. | CI builds for a bare-metal target. `any_ascii` is a dev-dependency only. |
| **The same output on every host and Rust version.** | Case and tables come from the crate's own data, never from `std` or the system. CI runs the digest on the oldest supported Rust. |

If a change would break one of these, stop and ask the maintainer. Do not
loosen a test or a lint to get a change through.

## Where things are

| Path | Contents |
| --- | --- |
| `src/engine.rs` | The conversion loop, the output sinks, the public types |
| `src/packed.rs` | The fast loops with every script built in: one for the neutral profile, one for a locale |
| `src/context.rs` | The rules that look at neighbouring characters: capitals and fractions. Also the sets of letters, marks, and separators |
| `src/greek.rs`, `src/ukrainian.rs` | The national standards that are code: ELOT 743 and the Ukrainian standard of 2010. The pairs of Greek letters are read in every profile, as a module of `src/reading.rs` |
| `src/reading.rs` | Scripts whose characters are spelled by their neighbours. It says how to add one. Its modules: `kana.rs`, `hangul.rs`, `arabic.rs`, `hebrew.rs`, `indic.rs`, `thai.rs`, `armenian.rs`, and for single locales `hanja.rs` (Korean), `cantonese.rs` (Hong Kong), `bulgarian.rs`, `han.rs` |
| `src/name.rs` | `NameTransliterator`: names of people. Its data: `chinese_names.rs`, `wade_giles.rs`, `generated_korean_names.rs`, `generated_name_spellings.rs` |
| `tests/data/*-name-spellings.tsv` | How people spell their names: Korean family names from passports, and Arabic, Persian, and Hebrew names from the titles of Wikipedia. The tables of the name API are made from these counts |
| `tests/data/reading-*.tsv`, `tests/reading.rs` | Inputs of each script with their output, and what each line shows |
| `tests/data/names-people.tsv`, `tests/name.rs` | Names with every spelling that `NameTransliterator` gives |
| `tests/data/measured-*.tsv`, `tests/measured.rs` | Real names with their official spelling, and how many the crate gets right. A change of a rule shows here what it does to real names |
| `tools/hangul.py`, `hanja.py`, `cantonese.py`, `pinyin_u.py`, `korean_names.py`, `name_spellings.py` | Parts of the generator: each builds one table from `data/source/` or `tests/data/` and says how it chooses |
| `tools/wade_giles.py`, `family_names.py`, `hk_counts.py`, `wikipedia_names.py` | Checks and one-time counts behind hand-written tables and samples. Each says how to run it |
| `src/icao.rs` | `Icao9303`: names by ICAO Doc 9303. Its tables are written by hand, with the reason for each departure from the printed standard |
| `tests/data/icao-9303.tsv` | Every row of the two ICAO tables, as printed and as the crate writes it. `tests/icao.rs` checks each one |
| `tests/icao_modes.rs`, `tests/data/icao-digests.tsv` | Every combination of the settings of `Icao9303`, its invariants, and a digest of its output. `UPDATE_SNAPSHOT=1 cargo test --all-features --test icao_modes` records new digests |
| `src/generated*`, `tests/data/anyascii-differences.tsv` | Written by `tools/generate.py`. Never edit them by hand. |
| `tools/generate.py` | Builds the tables from `data/source/`. All decisions about spellings live here. |
| `tests/data/names.tsv` | Real names and addresses with their expected output |
| `tests/data/output-digests.tsv` | The digests of `tests/snapshot.rs` |
| `proofs/no-panic` | The link-time proof |
| `benchmarks/` | The comparison with other libraries, and the README's figures |
| `CHANGELOG.md` | Every change a user can observe, with an Output section per release |

## Run the checks

```sh
tools/check.sh
```

It runs everything CI runs and prints one line per check. Run it before you
say a change is done, and report its lines, including any that failed or
could not run.

## Changing a spelling

Any change to what some input converts to is a change of output. It needs
all of these, in one commit:

1. **Change the generator**, not the generated files. The lists at the top
   of `tools/generate.py` (`KEEP_GLIBC`, `RESPELLED`, `LOCALE_RULES`,
   `STANDARDS`, `DROPPED_LOCALES`, `CORRECTED_LOCALE_RULES`, `FIXED_CASE`)
   each carry the reason for every entry. Add yours with its reason. Then
   run `python3 tools/generate.py`. A rule that looks at neighbouring
   characters is code: a module of `src/reading.rs`.
2. **Add the case to `tests/data/names.tsv`**, to the `reading-*.tsv` file
   of its script, or to a test, so the reason for the change is on record
   as an example.
3. **List it in `CHANGELOG.md`** under `## Unreleased`, in the Output
   section, with the spelling before and after.
4. **Record the new digests**: `UPDATE_SNAPSHOT=1 cargo test --test snapshot`,
   and `UPDATE_SNAPSHOT=1 cargo test --all-features --test icao_modes` if
   the change reaches a lenient `Icao9303`.
   To see exactly which characters moved, run
   `DUMP_OUTPUT=<directory> cargo test --test snapshot` on the old and the
   new checkout and compare the files.

The next release is then a major one. Say so to the maintainer.

The maintainer's rule for a spelling: write what is natural and correct
for the language. Where a strict standard applies, as in `Icao9303`, follow
the standard. Where none does, write what people of that country expect.

For the neutral profile that means AnyAscii's spelling, unless it is wrong
for every language that writes the character. Then correct it, with the
reason in `RESPELLED`. A spelling that is right for one language and not
for another belongs in a locale. Between glibc and AnyAscii, AnyAscii
wins.

A rule has to be right for the great majority of real names, and the same
on every run. Where no rule can decide, such as the vowels that Arabic does
not write, do the simple thing and say so in the module. Measure a rule on
real names before you add it, and keep the sample in `tests/data`.

A locale has to read right to someone who writes the language. A rule from
glibc that does not is a bug here too: check it against the language's own
standard, cite the source in the generator or the module, and test the
standard's published examples, as `tests/greek.rs` and `tests/ukrainian.rs`
do.

## Changing the conversion code

- The lints reject anything that can panic. Use `get`, `checked_*`, and
  `split_at_checked`, and treat a miss as an unmapped character.
- Arithmetic that the standard library checks in debug builds counts too.
  `Iterator::count` and `sum` failed the proof once. Run `tools/check.sh`
  to find out.
- The fast loops and the general loop must give the same output.
  `src/packed_tests.rs` compares them on generated text, for the neutral
  profile and for every locale. The loop of a locale asks the locale only
  about the characters that `coded_leads`, `asks`, and `reads_differently`
  in `src/packed.rs` name, and writes the rest as the neutral profile does.
  A standard that starts to read another letter must be named there. A set
  that names too much costs time. One that names too little changes the
  output. A replacement that
  depends on its neighbours must be decided by the same test in the
  generator (`context_sensitive`) and in `src/context.rs` (`kind`).
- A character that is read in code (`src/reading.rs`) costs twenty to forty
  times a table lookup. The lists `PLAIN`, `JOINERS`, and `PLAIN_JOINERS`
  in the generator — together with the byte-5 pair-group masks — let the fast
  loop skip the module where the table's spelling is certain (covering kana,
  Greek, Arabic, and unpointed Hebrew). Hangul, Indic, and Arabic also have
  streaming `write_run` entry points (`src/generated_hangul.rs` holds the
  generated Hangul junction tables).
  Read "Speed" in `src/reading.rs` before you add to them.
- Every public item has documentation and a tested example. Internal
  functions say what they do and why.

## Measuring speed

A single build is not evidence. The same source placed differently in memory
moves a result by up to 20%, in either direction.

- Compare old and new code as the median of builds at three function
  alignments, `RUSTFLAGS="-C llvm-args=-align-all-functions=4"`, `5`, and
  `6`, each in its own `CARGO_TARGET_DIR`, on one pinned CPU.
- A difference under about 20% between such medians is still noise. Two
  runs of `benchmarks/measure.sh` on the same conversion loop differed by
  that much in single figures.
- Do not add `#[inline]` or `#[cold]` to win one measurement.
- `benchmarks/measure.sh` produces the README's table and charts this way.
  Run it again when the conversion loop or the tables change, and never
  edit those figures by hand.

## Commits and releases

Commit, push, and publish only when the maintainer asks for it. The release
procedure is the `release` skill in `.claude/skills/release/SKILL.md`. Read
it before you touch a version number.

Users pin exact versions and re-convert stored data when the output changes,
so releases should be rare. Collect changes under `## Unreleased` and do not
suggest a release for each one.
