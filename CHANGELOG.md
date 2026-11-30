# Changelog

This file lists every change that a user of the crate can observe. Each
release has an **Output** section, because converted text is stored and
searched, and a different spelling for the same input breaks both.

## Stability

- **Output is part of the API.** A release that changes the output for any
  input that converted before is a major release.
- **A minor release** can add API, and it can map characters that had no
  mapping. Both are listed.
- **A patch release** changes no output and no API.
- **The output does not depend on the Rust version, the host, or the
  locale of the process.** Cargo features decide which tables a build has,
  and so which characters it maps. They never change a spelling.

CI enforces the first rule. `tests/snapshot.rs` holds a digest of the output
for every Unicode character, in the neutral profile and in each locale
table, and fails when one moves.

Releases are meant to be rare. Each is published from the commit that its
tag `vX.Y.Z` names.

## 6.1.0 (2026-11-30)

### Output

No change. Every character converts as in 6.0.0, in every profile, and the
digests of `tests/snapshot.rs` are the same.

The output of the new `Icao9303` is part of the API from this release on.
`tests/data/icao-digests.tsv` holds a digest of it for every Unicode
character in every combination of its settings.

### Added

- **`Icao9303` writes a name as ICAO Doc 9303 puts it in the
  machine-readable zone (MRZ) of a passport**: `A` to `Z`, `<` between the
  parts of a name, and `<<` between the primary and the secondary
  identifier. It follows Part 3 of the standard, eighth edition (2021,
  amended 2022 and 2024): section 4.6, and the tables A (Latin) and B
  (Cyrillic) of section 6. The type and its settings are in the new module
  `text_transliterate::icao9303`. `Icao9303` and `Icao9303Error` are at the
  root of the crate too.

  | Method | Result |
  | --- | --- |
  | `Icao9303::default()`, `Icao9303::new("uk")` | the tables, or the tables with the spellings of Belarusian, Bulgarian, Macedonian, Serbian, or Ukrainian |
  | `identifier("Marie-Élise")` | `MARIE<ELISE` |
  | `name("Eriksson", "Anna Maria")` | `ERIKSSON<<ANNA<MARIA` |
  | `write_name(primary, secondary, &mut sink)` | the same, written to a `core::fmt::Write` without allocating |
  | `name_variants("Müller", "Jörg")` | every spelling that the standard allows, from at most `Icao9303::MAX_VARIANTS` (1024) combinations |
  | `with_alternative(Alternative::Escaped)` | one of the spellings that table A offers for `Ä`, `Å`, `Ñ`, `Ö`, `Ü`: `CAÑON` is `CANXXON` |
  | `with_practice(Practice::National)` | the rule of the issuing State where it differs from what the tables print: Bulgaria's table (`Димитър` is `DIMITAR`, and `DIMITIER` by the tables), Serbian `Г` as `G`, and Ukrainian `зг` as `ZGH` |
  | `with_strictness(Strictness::Lenient)` | a letter that the tables do not have gets this crate's ordinary spelling, and what is not a letter is left out: `Nguyễn` is `NGUYEN` |

  - **Strict by default.** A character that the two tables do not have is
    an error (`UnmappedCharacter`, or `Icao9303Error` with the identifier
    it is in). Nothing becomes `?`.
  - **Lenient never drops a letter in silence.** A letter that the build
    has no spelling for is an error in a lenient conversion too.
  - **No Cargo feature is needed** for the tables of the standard. A
    lenient converter uses the rules of its locale, and reports every
    letter outside the tables as an error in a build without them.
  - **What it is not.** It gives the spelling of the MRZ, not the Latin
    name printed on a document, and a document issued before these tables
    can differ from them. It does not cut or pad a name to the length of
    an MRZ line, and it does not have the Arabic table of the standard.

- **Where the printed tables have gaps or misprints, the crate says what
  it writes.** The documentation of `Icao9303` gives the reason for each:
  the soft sign `Ь` has no row and is not written (`Y` for Bulgarian); `Ѓ`
  and `Ћ` have no row and get the rules that are printed at `Ғ` and `Һ`;
  `Һ` itself is an error; and the Romanian `Ș` and `Ț` are `S` and `T`.
  Where the table prints a spelling, the crate writes it. The rules of
  Ukraine, Russia, North Macedonia, Serbia, Belarus, and Bulgaria were read
  in their legal texts, and the documentation names each.
  `tests/data/icao-9303.tsv` holds every row as printed, next to what the
  crate writes.

## 6.0.0 (2026-11-30)

### Output

**AnyAscii's spelling wins over glibc's.** Where both sources spell a
character in ASCII and disagree, the neutral profile now takes AnyAscii's
spelling. That changes 680 characters. Locale profiles keep the rules that
glibc gives to that locale alone, such as German `ä` to `ae`.

| Characters | Count | Before | Now |
| --- | ---: | --- | --- |
| Greek small letter mu | 1 | `μ` to `u` | `μ` to `m`. The micro sign `µ` stays `u`. |
| Vowel signs and other marks of Newa, Dogra, Kawi, and 16 more scripts | 241 | deleted | their letter, as in Newa `nal`, which was `nl` |
| Arabic vowel marks and Hebrew points | 59 | deleted | their letter: `مُحَمَّد` is `muhamad`, which was `mhmd` |
| Combining Latin letters and similar marks | 102 | deleted | their letter |
| Latin letters | 15 | `Æ` `AE`, `Þ` `TH`, `Œ` `OE`, `ẞ` `SS`, `Ŋ` `N`, `ŋ` `n`, `Ƣ` `OI` | `Ae`, `Th`, `Oe`, `Ss`, `Ng`, `ng`, `Gh`, and capitals among capitals (below) |
| Small capitals | 30 | `ɢ` to `G` | `g` |
| Fractions | 20 | `½` to ` 1/2 `, with a space on each side | `1/2`, with one space after a digit (below) |
| Emoji faces and hearts | 71 | `😀` to `:-D`, `❤` to `<3` | their names: `:grinning:`, `:heart:` |
| Circled and squared letters and numbers | 107 | `①` to `(1)`, `Ⓐ` to `(A)` | `1`, `A` |
| Squared units | 12 | `㎡` to `m^2` | `m2` |
| Brackets and quotation marks | 14 | `⟦` to `[\|`, `„` to `,,`, `‚` to `,` | `[`, `"`, `'` |
| Other punctuation | 8 | `—` `--`, `·` `.`, `×` `x`, `•` `o`, `™` `(TM)`, soft hyphen `-` | `-`, `-`, `*`, `*`, `TM`, nothing |

39 characters keep glibc's spelling, for the reasons given in
[`tests/data/anyascii-differences.tsv`](tests/data/anyascii-differences.tsv):
currency signs (`¥` is `JPY`, where AnyAscii writes `Y`), arrows (`→` is
`->`, not `>`), and negated signs (`≠` is `!=`, not `=`).

**A capital that becomes several letters takes the case of its
neighbours.** This applies to every profile.

| Input | Before | Now |
| --- | --- | --- |
| `Æsir`, `ÆSIR` | `AEsir`, `AESIR` | `Aesir`, `AESIR` |
| `Þórður` | `THordur` | `Thordur` |
| `Жуков`, `ЖУКОВ` | `Zhukov`, `ZhUKOV` | `Zhukov`, `ZHUKOV` |
| `ΘΕΟΔΩΡΟΣ` | `ThEODOROS` | `THEODOROS` |
| `Äpfel`, `ÄPFEL` in `de` | `AEpfel`, `AEPFEL` | `Aepfel`, `AEPFEL` |
| `Århus` in `da` | `AArhus` | `Aarhus` |

`Ĳ` stays `IJ`, as Dutch writes it. Cherokee and the mathematical alphabets
are left alone.

**A fraction no longer carries spaces of its own.** It gets one space when
it follows a digit, so that the two numbers stay apart.

| Input | Before | Now |
| --- | --- | --- |
| `12½ Main St` | `12 1/2  Main St` | `12 1/2 Main St` |
| `½ cup` | ` 1/2  cup` | `1/2 cup` |

**The Greek locales follow ELOT 743**, the standard of Greek passports.
`el`, `el_GR`, and `el_CY` had no rules of their own and gave the neutral
output.

| Input | Before | Now, in `el` |
| --- | --- | --- |
| `Ευάγγελος` | `Eyaggelos` | `Evangelos` |
| `Παπαδόπουλος` | `Papadopoylos` | `Papadopoulos` |
| `Μπάμπης` | `Mpampis` | `Bampis` |
| `Ελευθέριος` | `Eleytherios` | `Eleftherios` |

**The Ukrainian locales follow the Ukrainian standard of 2010**
(resolution 55 of the Cabinet of Ministers), which Ukrainian passports use.
GNU libc's rules differed from it.

| Input | Before | Now, in `uk` |
| --- | --- | --- |
| `Зеленський` | ``Zelens`kyy`` | `Zelenskyi` |
| `Щербак` | `SCHerbak` | `Shcherbak` |
| `Гаєвич` | `Hayevych` | `Haievych` |
| `Знам'янка` | `Znam'yanka` | `Znamianka` |

**Mongolian follows the standard MNS 5217:2012.** `ө` and `ү`, which the
standard writes `ö` and `ü`, become `o` and `u`.

| Input | Before | Now, in `mn` |
| --- | --- | --- |
| `Сүхбаатар` | `Suehbaatar` | `Sukhbaatar` |
| `цэцэг` | `CeCeg` | `tsetseg` |

**Rules of GNU libc that no reader of the language would write are left
out.** The letters get the neutral spelling.

| Locale | Input | Before | Now |
| --- | --- | --- | --- |
| `hu` | `Kőrösi Sándor` | `Ko"ro:si Sa'ndor` | `Korosi Sandor` |
| `lb` | `Lëtzebuerg, Käerjeng` | `LeEtzebuerg, KaEerjeng` | `Letzebuerg, Kaerjeng` |
| `am`, `ti`, and nine more Ethiopic locales | `ኃይለ ሥላሴ` | `` `hayle `slasE `` | `hayle slase` |
| `yi` | `װײ` | `wwjj` | `vey` |
| `vi` | `100₫` | `100dd` | `100Dong` |

Hungarian, Luxembourgish, Yiddish, Vietnamese, and the Ethiopic locales have
no rules of their own left, and give the neutral output.

**Serbian.** `Ч` and `Џ` came out as small letters: `Чачак` was `cacak` and
is `Cacak`. The rules of `sr_RS` now apply to `sr`, `sr_ME`, and
`sr_RS@latin` too, which gave the neutral output: `Самарџић` was
`Samardzhic` there and is `Samardzic`.

### Removed

- The `unsafe-speed` feature, which 5.0.0 added. Measured over three builds
  it gained 2–23% on short strings and nothing on long ones, which did not
  justify `unsafe` code. The crate forbids `unsafe` again, without a
  condition.

### Changed

- `Transliterator::new` returns `LocaleFeatureDisabled("el")` for a Greek
  locale when the `el` feature is off. It used to return the neutral
  profile. The default features include `el`.
- `Transliterator::new` returns `LocaleFeatureDisabled("uk")` for a
  Ukrainian locale when the `uk` feature is off, as it did before.
- The locales that lost their rules no longer need a Cargo feature: `hu`,
  `lb`, `yi`, `vi`, and the Ethiopic ones.
- The crate declares `rust-version = "1.81"`.
- The manifest states its license as an SPDX expression,
  `(MIT OR Apache-2.0) AND ISC AND Unicode-3.0`, in place of a license
  file. `LICENSE` is now `LICENSE-MIT` and holds the MIT text alone.
- The bundled glibc archive leaves out nine locale files that do not state
  that their data is free of a copyright claim. None of them holds a
  transliteration rule, and the generated tables are unchanged by it.

### Added

- Tests against the `any_ascii` crate: every character, and 235 real names
  and addresses in more than 50 languages (`tests/data/names.tsv`).
- The output digest described under Stability.
- This changelog, `AGENTS.md` with the working rules of the repository, and
  `tools/check.sh`, which runs every check that CI runs.

## 5.0.0 (2026-11-30)

### Output

No change. Every character converts as in 4.0.2, in every profile.

### Removed

- `TextTransliterate`, the interface of the 2.x releases.
  `Transliterator::new(locale)?.transliterate(text)` replaces it.

### Added

- The `unsafe-speed` feature, off by default. It writes output straight
  into the spare capacity of the `String`. Without it the crate still
  forbids `unsafe` code.
- Documentation and a tested example for every public item.

### Changed

- A long run of ASCII is copied to the output in one piece, also when
  custom rules are set.
- Locale rules that can never apply are no longer embedded, which removes
  276 KB of Japanese and Korean data.

## 4.0.2 (2026-11-29)

### Output

No change.

### Changed

- The benchmark harness and the README compare against deunicode,
  unidecode, AnyAscii, ICU4X, ICU4C, and glibc `iconv`.

## 4.0.1 (2026-11-28)

### Output

No change.

### Changed

- Conversion cannot panic, and CI proves it at link time.
- Short-phrase throughput is restored.

## 4.0.0 (2026-11-26)

A new engine with embedded tables. It needs no system locale data, no C
compiler, and no thread. Earlier releases called glibc `iconv`.
