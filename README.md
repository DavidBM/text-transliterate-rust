# text-transliterate

![The glyphs ß, ä, Ж, and 東 flow into ASCII letterforms.](docs/assets/transliteration-hero.webp)

**Unicode to ASCII, with locale rules that preserve spellings like `Grüße → Gruesse`.** Convert text in one synchronous call. The tables ship with the crate, so the same build uses the same rules on every platform. Runs in safe Rust with zero runtime dependencies and supports `no_std` with `alloc`.

The output is [stable](#stability): a spelling changes only in a major release, and the [changelog](CHANGELOG.md) lists every one that does.

## Quick start

```rust
use text_transliterate::transliterate;

assert_eq!(transliterate("Straße, Привет, 你好"), "Strasse, Privet, NiHao");
```

`transliterate` uses the neutral profile and returns `Cow<str>`. ASCII passes through as a borrowed slice, with zero output allocation. Choose a locale when spelling conventions matter.

```rust
use text_transliterate::Transliterator;

let german = Transliterator::new("de-DE").unwrap();
assert_eq!(german.transliterate("Grüße aus Köln"), "Gruesse aus Koeln");
assert_eq!(german.transliterate("a\u{0308}"), "ae");
```

The German rules handle both `ä` and the decomposed sequence `a` plus a combining diaeresis. The neutral profile maps both to `a`. Reuse a `Transliterator` to resolve the locale once.

Names keep their capitals. A capital that becomes several letters takes the case of the word around it, and a fraction stays apart from the number before it:

```rust
assert_eq!(transliterate("Жуков, ЖУКОВ"), "Zhukov, ZHUKOV");
assert_eq!(transliterate("Þórður Æsir"), "Thordur Aesir");
assert_eq!(german.transliterate("Äpfel, ÄPFEL"), "Aepfel, AEPFEL");
assert_eq!(transliterate("12½ Main St"), "12 1/2 Main St");
```

Greek and Ukrainian follow the standards that their passports use, ELOT 743 and the Ukrainian standard of 2010:

```rust
let greek = Transliterator::new("el-GR").unwrap();
assert_eq!(greek.transliterate("Ευάγγελος Παπαδόπουλος"), "Evangelos Papadopoulos");
assert_eq!(greek.transliterate("Μπάμπης, ΘΕΟΔΩΡΟΣ"), "Bampis, THEODOROS");

let ukrainian = Transliterator::new("uk-UA").unwrap();
assert_eq!(ukrainian.transliterate("Володимир Зеленський"), "Volodymyr Zelenskyi");
assert_eq!(ukrainian.transliterate("Юрій Гаєвич, Знам'янка"), "Yurii Haievych, Znamianka");
```

The [API documentation](https://docs.rs/text-transliterate) has an example for every function, the list of Cargo features, and the order in which rules apply to a character.

## Choose how to convert

### Reject unmapped input

```rust
use text_transliterate::try_transliterate;

let error = try_transliterate("Straße\u{10FFFF}").unwrap_err();
assert_eq!(error.character, '\u{10FFFF}');
assert_eq!(error.byte_offset, "Straße".len());
```

Strict conversion reports the first unmapped Unicode scalar and its UTF-8 byte offset in the original input. Known deletion rules still succeed. Regular conversion uses `?` for unmapped scalars by default. Set `with_unmapped(Unmapped::Drop)` to skip them.

### Write into a buffer or sink

```rust
use text_transliterate::Transliterator;

let mut output = String::from("City = ");
let german = Transliterator::new("de-DE").unwrap();
german.write_transliteration("Köln", &mut output).unwrap();
assert_eq!(output, "City = Koeln");
```

`write_transliteration` appends to any `core::fmt::Write` sink, including fixed-capacity buffers, without building an intermediate string. Sink errors propagate and any output already accepted stays in the sink. Use `transliterate_into` when you have a reusable `String`.

### Override spellings with your own rules

```rust
use text_transliterate::Transliterator;

let rules = [("ACME™", "Acme"), ("™", ""), ("ä", "ae")];
let custom = Transliterator::default().with_rules(&rules).unwrap();
assert_eq!(custom.transliterate("ACME™ in Växjö™"), "Acme in Vaexjo");
```

Rules are borrowed from the caller. At each input position, custom rules run before bundled rules, the longest match wins, and the first rule breaks ties. Replacements must be ASCII and can be empty to delete a match. Each replacement is emitted once. The configured converter supports owned-or-borrowed, strict, and sink output.

## Names as a passport's machine-readable zone has them

`Icao9303` writes a name the way [ICAO Doc 9303](https://www.icao.int/publications/doc-series/doc-9303) puts it in the machine-readable zone (MRZ) of a passport or an identity card: the letters `A` to `Z`, `<` between the parts of a name, and `<<` between the family name and the given names. It is a separate converter, and it does not change what `transliterate` returns.

```rust
use text_transliterate::icao9303::{Alternative, Icao9303, Practice, Strictness};

let mrz = Icao9303::default();
assert_eq!(mrz.name("Eriksson", "Anna Maria").unwrap(), "ERIKSSON<<ANNA<MARIA");
assert_eq!(mrz.name("D’Artagnan", "Marie-Élise").unwrap(), "DARTAGNAN<<MARIE<ELISE");

// The standard has spellings of their own for Belarusian, Bulgarian,
// Macedonian, Serbian, and Ukrainian.
let ukrainian = Icao9303::new("uk").unwrap();
assert_eq!(ukrainian.name("Яременко", "Юлія").unwrap(), "YAREMENKO<<YULIIA");

// A character that the tables do not have is an error, never a `?`.
assert!(mrz.name("Ito", "博文").is_err());
```

**Use it to compare** a name that a person typed, or that a register holds, with the name read from an MRZ. It has three settings:

| Setting | Decides | Default |
| --- | --- | --- |
| `with_alternative` | which spelling to write for `Ä`, `Å`, `Ñ`, `Ö`, and `Ü`, which the standard gives more than one | the first that the table lists: `AE`, `AA`, `N`, `OE`, `UE` |
| `with_practice` | the tables as the standard prints them, or the rule of the issuing State where it differs | the tables |
| `with_strictness` | whether a letter that the tables do not have is an error or is converted | an error |

### Every spelling that a document can hold

The standard leaves the choice among the spellings of `Ä`, `Å`, `Ñ`, `Ö`, and `Ü` to the issuing State. `with_alternative` chooses one, and `name_variants` returns them all:

```rust
let escaped = mrz.with_alternative(Alternative::Escaped);
assert_eq!(escaped.name("CAÑON", "Térèsa").unwrap(), "CANXXON<<TERESA");

assert_eq!(
    mrz.name_variants("Müller", "Jörg").unwrap(),
    [
        "MUELLER<<JOERG", "MUELLER<<JORG", "MULLER<<JOERG",
        "MULLER<<JORG", "MUXXLLER<<JOERG", "MUXXLLER<<JORG",
    ]
);
```

A name can have at most 1024 combinations (`Icao9303::MAX_VARIANTS`). One with more is an error, checked before anything is built.

### Strict or lenient

The tables of the standard hold the letters of the European languages written in Latin and Cyrillic. Vietnamese `ễ`, Kazakh `ұ`, and all of Greek, Arabic, and Chinese are outside them. A converter is strict by default and returns an error for such a letter. A lenient one writes the spelling that `Transliterator` gives the letter, in capitals, and leaves out whatever is not a letter:

```rust
let lenient = mrz.with_strictness(Strictness::Lenient);
assert!(mrz.name("Nguyễn", "Văn An").is_err());
assert_eq!(lenient.name("Nguyễn", "Văn An").unwrap(), "NGUYEN<<VAN<AN");
assert_eq!(lenient.name("Smith", "John 3rd").unwrap(), "SMITH<<JOHN<RD");

// The locale decides the spelling. Greek follows ELOT 743.
let greek = Icao9303::new("el").unwrap().with_strictness(Strictness::Lenient);
assert_eq!(greek.name("Παπαδόπουλος", "Ευάγγελος").unwrap(), "PAPADOPOULOS<<EVANGELOS");
```

| In the name | Strict | Lenient |
| --- | --- | --- |
| A letter of the two tables | its spelling | its spelling |
| Any other letter | an error that names it | this crate's ordinary spelling, in capitals |
| A letter that the build has no spelling for | an error that names it | an error that names it |
| A digit, a symbol, an emoji | an error that names it | nothing |
| `<` | an error | a separator, as in an MRZ |

- **A lenient converter never drops a letter in silence.** Some thousands of rare ideographs and historic letters have no spelling in this crate, and a build without a script's Cargo feature has none for that script. Such a letter is an error.
- **A lenient converter needs the rules of its locale.** `Icao9303::new("el")` works in a build without the `el` feature, because the tables of the standard need no feature. That converter does not spell Greek by other rules, since a Cargo feature never changes a spelling: every letter outside the tables is an error for it.
- **What it writes for a letter outside the tables is not a rule of the standard.** A document can spell that letter otherwise.

### The tables or the State's own rule

The tables are recommendations, and a State can write the names in its documents by a rule of its own. A converter writes what the tables print. `with_practice(Practice::National)` writes the State's rule where the crate has one that differs: Bulgaria's table, Serbian `Г`, and Ukrainian `зг`.

```rust
let table = Icao9303::new("bg").unwrap();
let bulgarian = table.with_practice(Practice::National);
assert_eq!(table.name("Димитров", "Димитър").unwrap(), "DIMITROV<<DIMITIER");
assert_eq!(bulgarian.name("Димитров", "Димитър").unwrap(), "DIMITROV<<DIMITAR");
assert_eq!(bulgarian.name("Христова", "Мария").unwrap(), "HRISTOVA<<MARIA");

// Every edition of the standard prints `H` for Serbian `Г`. Serbia writes `G`.
let serbian = Icao9303::new("sr").unwrap();
assert_eq!(serbian.identifier("Гордана").unwrap(), "HORDANA");
assert_eq!(serbian.with_practice(Practice::National).identifier("Гордана").unwrap(), "GORDANA");
```

Each State's rule was read in its legal text:

| State | Its rule | Against the tables |
| --- | --- | --- |
| Ukraine | Resolution 55 of 2010 of the Cabinet of Ministers | The same, but for `зг`: `ZGH`, where the rows of the table give `ZH`. `Practice::National` writes it. |
| Russia | Order 02 of 2025 of the Ministry of Foreign Affairs | The same; it has no row for `Ь` |
| North Macedonia | The law on travel documents names Doc 9303; the orthography of 2017, section 353, gives the letters | The same |
| Serbia | The Law on Travel Documents, article 26: the name is entered in Serbian Latin script. No letter table. | The same, but for `Г`: `G`, where the table prints `H`. `Practice::National` writes it. |
| Belarus | Resolution 251 of 2024 of the Ministry of Internal Affairs | The same, unless the applicant asks for the instruction of 2008, which is not implemented |
| Bulgaria | Annex 1 to the Regulation on the issuing of Bulgarian identity documents (decree 13 of 2010) | Different for `Й Х Ъ Ю Я`; `Practice::National` writes it |
| Kazakhstan | No letter table is published | Unknown; the Kazakh letters are outside the tables |

### How a name is read

The rules are section 4.6 and the tables A (Latin) and B (Cyrillic) of section 6 of Part 3, eighth edition (2021, amended 2022 and 2024). The tables are in every build, whatever the Cargo features.

| In the name | In the output |
| --- | --- |
| A letter of the tables, small or capital, composed or as a letter and a combining mark | its spelling in capitals |
| A space, a dash, or a comma between two parts, or several together | one `<` |
| An apostrophe, and the other punctuation that the documentation lists | nothing: `O'Connor` is `OCONNOR` |
| Anything else | an error, unless the converter is lenient |

- **The separators** are every space and dash of Unicode, the controls that break a line, the minus sign, the commas of Latin, Arabic, and East Asian text, and the Japanese middle dot `・`.
- **A name in one field with a comma**, such as `ERIKSSON, ANNA MARIA`, is yours to split: pass the two halves to `name`. A comma inside an identifier is a separator like any other.
- **Ukrainian `Є Ї Й Ю Я`** are `YE YI Y YU YA` as the first letter of a part of a name, and `IE I I IU IA` elsewhere. An apostrophe does not start a part: `Мар'яна` is `MARIANA`, whichever apostrophe was typed.

### Know what it is not

- **It is the spelling of the MRZ, not the Latin name printed on the document.** The printed name can keep its accents, and the two can differ.
- **A document can differ from both the tables and the State's rule.** Bulgaria and Belarus let a citizen ask for another spelling, and Belarus has a second instruction, of 2008, that this crate does not implement.
- **An older document can predate the rule.** The Ukrainian spellings for the first letter are in the eighth edition, of 2021, and not in the seventh, of 2015.
- **A name is not cut or padded to the length of an MRZ line**, and the Arabic table of the standard is not implemented. A lenient converter gives Arabic letters this crate's ordinary spelling, which is not the one of that table.
- **Titles and suffixes are yours to leave out.** The standard keeps `Dr.` and `Jr.` out of the MRZ unless the State counts them as part of the name.

### Where the printed tables have gaps

Where a table prints a spelling, the crate writes it. Where a row is missing, or sits at a code point that the earlier editions show to be wrong, the crate fills it and says so. Each case is listed with its reason in the documentation of `Icao9303` and in [`src/icao.rs`](src/icao.rs), and [`tests/data/icao-9303.tsv`](tests/data/icao-9303.tsv) holds every row as the standard prints it next to what the crate writes:

| Letter | The standard prints | This crate writes |
| --- | --- | --- |
| `Ь`, the soft sign | no row | nothing, and `Y` for Bulgarian |
| `Ѓ` U+0403 | no row; its rule is printed at `Ғ` U+0492 | `G`, and `GJ` for Macedonian |
| `Ћ` U+040B | no row; its rule is printed at `Һ` U+04BA | `C` |
| `Һ` U+04BA | `C`, the rule of `Ћ` | an error, and `H` in a lenient conversion. Kazakhstan publishes no table. |
| `Ș` U+0218, `Ț` U+021A | no row; `Ş` and `Ţ` have one | `S`, `T` |

## How it compares

The most downloaded Rust crates for this job are [deunicode](https://crates.io/crates/deunicode), [unidecode](https://crates.io/crates/unidecode), and [AnyAscii](https://crates.io/crates/any_ascii). The standards outside Rust are ICU and glibc `iconv`. ICU appears twice: ICU4X is the Rust implementation, whose transliterator is still experimental, and ICU4C is the C++ library, used here through [`rust_icu`](https://crates.io/crates/rust_icu_utrans).

| | text-transliterate | AnyAscii | deunicode | unidecode | glibc iconv | ICU4C | ICU4X |
| --- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| Locale spellings such as `ü → ue` | ✓ | – | – | – | ✓, chosen with `setlocale` | ✓ | ✓ |
| Cyrillic, Han, kana, and Arabic | ✓ | ✓ | ✓ | ✓ | in a few locales | ✓ | ✓, one script per pass |
| Rules that match several characters | ✓ | – | – | – | ✓ | ✓ | ✓ |
| Emoji names | ✓ | ✓ | ✓ | – | – | – | – |
| Output is always ASCII | ✓ | ✓ | ✓ | ✓ | ✓ | – | – |
| Reports the unmapped character | ✓ | – | ✓ | – | – | – | – |
| Your own rules | ✓ | – | – | – | – | ✓ | ✓ |
| Borrows input that is already ASCII | ✓ | – | ✓ | – | – | – | – |
| Writes to a sink without allocating | ✓ | per character | ✓ | per character | ✓ | – | – |
| `no_std` | ✓ | ✓ | ✓ | – | – | – | ✓ |
| No `unsafe` code | ✓ | – | – | ✓ | – | – | – |
| No panics, checked in CI | ✓ | – | – | – | – | – | – |
| Tables selectable at build time | ✓ | – | – | – | – | – | ✓ |
| Same output on every host | ✓ | ✓ | ✓ | ✓ | varies with the glibc version and installed locales | varies with the ICU version | ✓ |
| Dependencies | none | none | none | none | glibc and its locale files | system ICU, 39 MB | 47 crates |

Compared versions: deunicode 1.6.2, unidecode 0.3.0, AnyAscii 0.3.3, ICU4X `icu_experimental` 0.7.0, ICU4C 78.3 with `rust_icu` 5.8.0, and glibc 2.43. ICU leaves a character it has no rule for in the output, so ASCII-only output needs an extra removal rule. glibc `iconv` in the `C.UTF-8` locale turns most non-Latin scripts into `?`.

### The same input in each library

Each library's own output for a few edge cases. Every row comes from the benchmark harness.

| Case | Input | text-transliterate | AnyAscii | deunicode | unidecode | glibc iconv | ICU4C | ICU4X |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Umlauts and `ß` | `Äpfel, Grüße` | `Apfel, Grusse` | `Apfel, Grusse` | `Apfel, Grusse` | `Apfel, Grusse` | `Apfel, Grusse` | `Apfel, Grusse` | `Apfel, Grusse` |
| The same with German rules | `Äpfel, Grüße` | `Aepfel, Gruesse` | – | – | – | `AEpfel, Gruesse` | `Aepfel, Gruesse` | `Aepfel, Gruesse` |
| German rules, decomposed umlaut | `Ma\u{308}dchen` | `Maedchen` | – | – | – | `Madchen` | `Maedchen` | `Maedchen` |
| Letters without a decomposition | `Æther in Łódź` | `Aether in Lodz` | `Aether in Lodz` | `AEther in Lodz` | `AEther in Lodz` | `AEther in Lodz` | `AEther in Lodz` | `AEther in Lodz` |
| Capitals | `ÆTHER, ЖУКОВ` | `AETHER, ZHUKOV` | `AeTHER, ZhUKOV` | `AETHER, ZhUKOV` | `AETHER, ZhUKOV` | `AETHER, ?????` | `AETHER, ZUKOV` | `AETHER, ZUKOV` |
| Cyrillic | `русский` | `russkiy` | `russkiy` | `russkii` | `russkii` | `???????` | `russkij` | `russkij` |
| Han | `北京` | `BeiJing` | `BeiJing` | `Bei Jing` | `Bei Jing␣` | `??` | `bei jing` | `bei jing` |
| Kana | `こんにちは` | `konnichiha` | `konnichiha` | `konnitiha` | `konnitiha` | `?????` | `kon'nichiha` | `kon'nichiha` |
| Hangul | `한글` | `HanGeul` | `HanGeul` | `hangeul` | `hangeul` | `??` | `hangeul` | `hangeul` |
| Arabic | `مرحبا` | `mrhb` | `mrhb` | `mrHb` | `mrHb` | `?????` | `mrhba` | `mrhba` |
| Symbols | `½ € ™ …` | `1/2 EUR TM ...` | `1/2 EUR TM ...` | `1/2 EUR tm ...` | `1/2 EUR tm ...` | ` 1/2  EUR (TM) ...` | ` 1/2 € ™ ...` | ` 1/2 € ™ ...` |
| A fraction after a digit | `12½ Main St` | `12 1/2 Main St` | `121/2 Main St` | `121/2 Main St` | `121/2 Main St` | `12 1/2  Main St` | `12 1/2 Main St` | `12 1/2 Main St` |
| Emoji | `🚀` | `:rocket:` | `:rocket:` | `rocket` | *empty* | `?` | `🚀` | `🚀` |
| A character with no mapping | `a\u{10ffff}b` | `a?b` | `ab` | `a[?]b` | `ab` | `a?b` | `a\u{10ffff}b` | `a\u{10ffff}b` |

`␣` marks a trailing space, and `–` means the library has no German rules. Four differences are easy to miss:

- **Capitals.** A capital that becomes several letters has to match the word. AnyAscii writes `AeTHER`, and it, deunicode, and unidecode write `ZhUKOV`. With German rules, glibc writes `AEpfel`.
- **Fractions.** `12½` reads as `121/2` in AnyAscii, deunicode, and unidecode.
- **Decomposed input.** `a` followed by a combining diaeresis is the same letter as `ä`. glibc's German rules miss it.
- **Unmapped input.** AnyAscii and unidecode drop the character silently. ICU passes it through, so the result is no longer ASCII.

```sh
EXAMPLES=1 cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
```

That prints the columns for the Rust crates. The glibc and ICU4C columns need the harness features described under [Throughput](#throughput), and glibc's German rows need the `de_DE.UTF-8` locale.

## Throughput

The neutral `transliterate` function was the fastest library on every sample. Against the next fastest it delivered **1.5–2.8×** the bulk throughput and **1.6–2.6×** on short phrases. Against AnyAscii, whose output it matches byte for byte on the five script samples, that is 1.9–2.9× and 1.6–2.8×. Values are decimal MB/s of UTF-8 input.

![Bulk transliteration throughput of seven libraries on approximately 32 KiB inputs. Exact values are in the table below.](docs/assets/throughput-bulk.svg)

![Short-phrase transliteration throughput of seven libraries on the same samples. Exact values are in the table below.](docs/assets/throughput-short.svg)

| Sample | text-transliterate | AnyAscii | deunicode | unidecode | glibc iconv | ICU4C | ICU4X |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bulk English prose | 5,805 | 2,150 | 325 | 378 | 640 | 6.7 | 0.15 |
| Bulk Latin | 2,150 | 1,160 | 348 | 412 | 222 | 2.4 | 0.17 |
| Bulk Cyrillic | 1,596 | 548 | 537 | 627 | 81 | 6.7 | 0.23 |
| Bulk Han | 1,474 | 595 | 787 | 969 | 104 | 0.23 | 0.02 |
| Bulk Kana | 1,895 | 783 | 849 | 927 | 106 | 2.1 | 0.14 |
| Bulk Mixed | 1,772 | 639 | 485 | 536 | 118 | 0.79 | 0.02 |
| Short English prose | 3,746 | 1,567 | 527 | 318 | 583 | 6.8 | 0.15 |
| Short Latin | 1,322 | 836 | 326 | 315 | 193 | 3.5 | 0.17 |
| Short Cyrillic | 1,168 | 446 | 469 | 434 | 76 | 7.3 | 0.23 |
| Short Han | 1,147 | 409 | 543 | 470 | 99 | 0.18 | 0.02 |
| Short Kana | 1,299 | 563 | 733 | 542 | 98 | 2.3 | 0.14 |
| Short Mixed | 1,227 | 481 | 426 | 377 | 110 | 0.93 | 0.02 |

English prose is plain text with typographic quotes and dashes, so nearly all of it is ASCII. A run of ASCII that goes on for long enough is copied to the output in one piece, which puts that row far ahead of the others. The charts show the five script samples.

<details>
<summary>Benchmark method and reproduction commands</summary>

Release builds on one logical CPU of an AMD Ryzen 9 8945HS running Linux, using Rust 1.100.1. Each value is the median of nine runs: three builds, with functions aligned to 16, 32, and 64 bytes, and three runs of each. Every run takes seven interleaved timing samples. The bulk run repeats each phrase to approximately 32 KiB. The short run measures one phrase per call. The harness also measures ASCII and German locale cases and flags any output differences.

One build is a poor estimate, which is why there are three. The conversion loop is small, and its speed depends on where the compiler places it in memory. The same source at another alignment changed single results by up to 20%. Release 4.0.2 published the figures of one build, so they do not compare with these. The medians still carry that effect. Two measurements of this release, a few commits apart and with the conversion loop unchanged, differed by up to 20% in single figures, for the other libraries too. Read a difference of less than about 20% as noise.

The libraries do not agree on spellings. All seven give the same Latin output, and only AnyAscii matches on the other four script samples. For `你好`, the results are `NiHao`, `Ni Hao`, `ni hao`, and `??`. The two standards need some setup:

- **ICU4C** uses one `Any-Latin; Latin-ASCII` transliterator. `rust_icu` converts the text to UTF-16 and back on each call.
- **ICU4X** has no `Any-Latin`, so each sample chains the transliterators for its own scripts and ends with `Latin-ASCII`.
- **glibc iconv** converts to `ASCII//TRANSLIT` in the `C.UTF-8` locale.

```sh
cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
SHORT=1 cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
```

Those commands make one build. `benchmarks/measure.sh` makes the three builds, runs each three times, and writes the medians into this section and the charts.

The default build compares the Rust crates. The two system libraries are Cargo features of the harness. `glibc-iconv` needs Linux with glibc. `icu4c` needs the ICU shared libraries and their major version.

```sh
RUST_ICU_MAJOR_VERSION_NUMBER=78 cargo run --release --locked \
  --manifest-path benchmarks/compare/Cargo.toml --features icu4c,glibc-iconv
```

`ONLY=current,AnyAscii` limits a timing run to the named libraries. A timing run also checks that this crate's output for each neutral sample equals AnyAscii's.

</details>

## Choose your tables

The default build includes all locale profiles and supplementary scripts. With default features off, the table that all locales share remains available, which covers Latin text. Enable the language and script data you need.

```toml
[dependencies]
text-transliterate = { version = "6", default-features = false, features = ["de", "ru"] }
```

`de` enables German spellings, `ru` enables Cyrillic romanization, `el` and `uk` enable the Greek and Ukrainian passport spellings, and `ja` enables Japanese glibc rules plus the kana and Han tables. When a locale needs an omitted override, the error names the required Cargo feature. Locale identifiers include `de-CH`, `de_DE.UTF-8`, and `sr_RS@latin`.

You can also select scripts directly with `script-latin`, `script-cyrillic`, `script-greek`, `script-arabic`, `script-hebrew`, `script-han`, `script-kana`, `script-hangul`, `script-indic`, `script-southeast-asian`, `script-ethiopic`, `script-armenian`, `script-georgian`, `script-symbols`, and `script-other`. `all-scripts` enables every supplementary table.

The crate requires `alloc` support. The sink conversion itself performs no heap allocations. CI checks both full and minimal builds on bare-metal ARM.

## No panics

Conversion never panics, whatever the text, locale name, or custom rules. Every table lookup and string split returns an `Option`, and a miss reads as an unmapped character. The crate forbids `unsafe` code, and Clippy rejects indexing, slicing, unwrapping, panicking macros, and unchecked arithmetic in the crate.

CI also checks the compiled code. The [`proofs/no-panic`](proofs/no-panic/src/main.rs) crate marks the entry points, `Icao9303::write_name` among them, with [`#[no_panic]`](https://docs.rs/no-panic), which fails the link when the optimizer cannot rule out a panic. The inputs arrive at run time, so a build that links covers every input. It runs for each feature set in the test matrix.

```sh
cargo build --release --manifest-path proofs/no-panic/Cargo.toml
```

Two failures lie outside the crate. A function that returns or grows a `String` can fail to allocate, and your own `fmt::Write` sink can panic.

## Where the spellings come from

**The neutral profile follows [AnyAscii](https://github.com/anyascii/anyascii) 0.3.3**, character by character. That gives **`Привет → Privet`**, **`你好 → NiHao`**, and **`かな → kana`**. A test compares every Unicode character with the `any_ascii` crate, and only the characters listed in [`tests/data/anyascii-differences.tsv`](tests/data/anyascii-differences.tsv) may differ. There are 39, which keep the spelling of GNU libc:

| Characters | This crate | AnyAscii | Why |
| --- | --- | --- | --- |
| 15 currency signs | `¥ → JPY`, `₽ → RUB` | `Y`, `Rb` | A letter reads as an initial. |
| 6 arrows | `→` is `->` | `>` | AnyAscii drops the shaft. |
| 18 negated signs | `≠` is `!=` | `=` | AnyAscii drops the negation. |

**Two rules look at the neighbours**, which a table of single characters cannot do:

- **Capitals.** A capital that becomes several letters is written in capitals among capitals: `ЖУКОВ → ZHUKOV` and `ÆSIR → AESIR`, where AnyAscii writes `ZhUKOV` and `AeSIR`. `Ĳ` stays `IJ`, as Dutch writes it.
- **Fractions.** A fraction gets a space after a digit: `12½ → 12 1/2`, where AnyAscii writes `121/2`.

**A locale adds the rules that GNU libc 2.43 gives to that locale alone**, such as German `ä → ae` and Croatian `đ → dj`. These include rules for several characters at once.

**Where glibc is wrong for a language, the crate departs from it.** `tools/generate.py` lists each case with its reason:

| Language | glibc | This crate |
| --- | --- | --- |
| Ukrainian | `Щ → Sch`; `Є Ї Й Ю Я` spelled as at the start of a word everywhere | the standard of 2010, below |
| Mongolian | `Сүхбаатар → Suehbaatar`, `цэцэг → CeCeg` | the standard MNS 5217:2012: `Sukhbaatar`, `tsetseg` |
| Serbian | `Ч → c`, `Џ → dz` for capitals; rules for `sr_RS` only | `C`, `Dz`; the same rules for every Serbian locale |
| Hungarian, Luxembourgish | accents drawn in ASCII: `ő → o"`, `è` to an `e` and a backtick | the neutral spelling: `Kőrösi → Korosi` |
| Amharic, Tigrinya, and other Ethiopic locales | a typing code: `ሥላሴ` to a backtick and `slasE` | the neutral spelling: `slase` |
| Yiddish, Vietnamese | `װ → ww`, `₫ → dd` | the neutral spelling: `v`, `Dong` |

**The Ukrainian locales follow the Ukrainian standard of 2010**, resolution 55 of the Cabinet of Ministers. `є ї й ю я` are `ye yi y yu ya` at the start of a word and `ie i i iu ia` elsewhere, `зг` is `zgh`, and the soft sign and the apostrophe are not written. The tests hold all 76 examples of the resolution and 19 from other official lists.

**The Greek locales follow ELOT 743** (ISO 843 type 2), which GNU libc does not have. Some pairs of letters are read together: `ου → ou`, `γγ → ng`, `μπ → b` at the start and end of a word, and `αυ → av` or `af` by the letter that follows. Accents and diaereses decide how a pair is read, and are then left out, as the Hellenic Passport Centre's converter does. The tests hold the output of that converter for 51 names and words.

[`tests/data/names.tsv`](tests/data/names.tsv) holds 235 real names and addresses in more than 50 languages, each with this crate's output and AnyAscii's.

Readings can depend on context, and distinct inputs can have identical output. The neutral profile reads Han characters in Mandarin, also in Japanese text.

## Stability

Converted text is stored and searched, so a new spelling for an old input breaks things.

- **A spelling changes only in a major release.** The [changelog](CHANGELOG.md) lists every change of output, release by release.
- **A minor release** can map characters that had no mapping. A patch release changes no output.
- **The output is the same on every host and Rust version.** Cargo features decide which characters a build maps, and never how one is spelled.

CI holds a digest of the output for every Unicode character, in the neutral profile and in each locale table, and fails when one moves. The crate builds on Rust 1.81 and later, and CI checks that Rust 1.81 gives the same digest.

Each release is published from the commit that its tag `vX.Y.Z` names, with a clean checkout, so the crate on crates.io records that commit.

## License

The code is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option. The crate also embeds data, so its license expression is `(MIT OR Apache-2.0) AND ISC AND Unicode-3.0`:

- **AnyAscii**: ISC.
- **Unicode data files**: Unicode-3.0.
- **GNU libc locale files**: each bundled file states that the Free Software Foundation claims no copyright interest in its locale data. Nine locale files of the glibc release do not say so and are left out. They hold no transliteration rules.

[Table sources and licenses](data/source/README.md) has the details, the upstream notices, and the regeneration instructions.

## Development

| Path | Contents |
| --- | --- |
| `src/lib.rs` | The crate documentation and the lints that forbid panicking code |
| `src/engine.rs` | The conversion loop, the output sinks, and the public types |
| `src/context.rs` | The rules that look at neighbouring characters: capitals, fractions, and the start of a word |
| `src/greek.rs` | ELOT 743 for the Greek locales |
| `src/ukrainian.rs` | The Ukrainian standard of 2010 for the Ukrainian locales |
| `src/icao.rs` | `Icao9303`: names by ICAO Doc 9303, with the reason for each departure from its printed tables |
| `src/packed.rs` | The fast loop for the neutral profile when every script is built in |
| `src/error.rs` | The error types |
| `src/generated*` | The tables. `tools/generate.py` writes them, so do not edit them |
| `tests/data` | The names corpus, the list of differences from AnyAscii, the output digests, and the tables of ICAO Doc 9303 |
| `proofs/no-panic` | The link-time proof that conversion cannot panic |
| `benchmarks/compare` | The comparison with other libraries. `benchmarks/measure.sh` produces the figures above. |
| `AGENTS.md` | The working rules of the repository |

`tools/check.sh` runs every check that CI runs, on several feature sets. Among them:

```sh
cargo test --all-features
cargo clippy --lib --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo build --release --locked --manifest-path proofs/no-panic/Cargo.toml
cargo +1.81 check --lib --all-features
cargo deny check licenses
python3 tools/generate.py && git diff --exit-code -- Cargo.toml src tests/data
```

A change of output fails `tests/snapshot.rs`. If the change is intended, list it in `CHANGELOG.md` and record the new digests:

```sh
UPDATE_SNAPSHOT=1 cargo test --test snapshot
```

[`AGENTS.md`](AGENTS.md) has the working rules of the repository for coding agents and people alike, and `.claude/skills/release` has the release procedure.

## Upgrading to 6.0

Version 6.0 changes output. The API is the same, apart from one Cargo feature that is removed. The [changelog](CHANGELOG.md) has the full list. In short:

- **The neutral profile takes AnyAscii's spelling** where GNU libc's differed, for 680 characters: `μ → m`, `Þ → Th`, `ŋ → ng`, `😀 → :grinning:`, and vowel marks keep their letter.
- **Capitals match the word**: `ЖУКОВ → ZHUKOV`, `Äpfel → Aepfel` in German.
- **Fractions carry no spaces of their own**: `½ → 1/2`, and `12½ → 12 1/2`.
- **The Greek locales follow ELOT 743**, and need the `el` feature, which the default build includes.
- **Ukrainian and Mongolian follow their national standards**, and Serbian capitals are fixed.
- **Hungarian, Luxembourgish, Yiddish, Vietnamese, and the Ethiopic locales give plain letters**: `Kőrösi → Korosi`, which was `Ko"ro:si`.
- **The `unsafe-speed` feature is gone.** Remove it from your `Cargo.toml` if you had turned it on.

Text that was converted with an earlier version and stored has to be converted again to match.

## Upgrading to 5.0

Version 5.0 removes the `TextTransliterate` type, the 2.x interface that the 3.x and 4.x releases kept for old code. No other public item changed, and no output changed. Build a `Transliterator` for the locale once, then convert with it:

```rust
use text_transliterate::Transliterator;

// Before: TextTransliterate::new().transliterate("Grüße", "de_DE")?
let german = Transliterator::new("de_DE")?;
let output = german.transliterate("Grüße").into_owned();
assert_eq!(output, "Gruesse");
```

`transliterate` returns a `Cow<str>` that borrows the input when nothing changes; `into_owned()` gives the `String` that `TextTransliterate` returned.

If you come from 2.x, the off-thread API and its Cargo feature are also gone. Errors describe locale selection, and supplementary script data can produce different output from a host’s glibc.
