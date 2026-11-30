# text-transliterate

![The glyphs ß, ä, Ж, and 東 flow into ASCII letterforms.](docs/assets/transliteration-hero.webp)

**Unicode to ASCII, with locale rules that preserve spellings like `Grüße → Gruesse`.** Convert text in one synchronous call. The tables ship with the crate, so the same build uses the same rules on every platform. Runs in safe Rust with zero runtime dependencies and supports `no_std` with `alloc`. An opt-in [speed mode](#speed-mode) trades the safe-Rust guarantee for faster output.

## Quick start

```rust
use text_transliterate::transliterate;

assert_eq!(transliterate("Straße · Привет · 你好"), "Strasse . Privet . NiHao");
```

`transliterate` uses the neutral profile and returns `Cow<str>`. ASCII passes through as a borrowed slice, with zero output allocation. Choose a locale when spelling conventions matter.

```rust
use text_transliterate::Transliterator;

let german = Transliterator::new("de-DE").unwrap();
assert_eq!(german.transliterate("Grüße aus Köln"), "Gruesse aus Koeln");
assert_eq!(german.transliterate("a\u{0308}"), "ae");
```

The German rules handle both `ä` and the decomposed sequence `a` plus a combining diaeresis. The neutral profile maps both to `a`. Reuse a `Transliterator` to resolve the locale once.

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
| No `unsafe` code | ✓, unless you opt in | – | – | ✓ | – | – | – |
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
| The same with German rules | `Äpfel, Grüße` | `AEpfel, Gruesse` | – | – | – | `AEpfel, Gruesse` | `Aepfel, Gruesse` | `Aepfel, Gruesse` |
| German rules, decomposed umlaut | `Ma\u{308}dchen` | `Maedchen` | – | – | – | `Madchen` | `Maedchen` | `Maedchen` |
| Letters without a decomposition | `Æther in Łódź` | `AEther in Lodz` | `Aether in Lodz` | `AEther in Lodz` | `AEther in Lodz` | `AEther in Lodz` | `AEther in Lodz` | `AEther in Lodz` |
| Cyrillic | `русский` | `russkiy` | `russkiy` | `russkii` | `russkii` | `???????` | `russkij` | `russkij` |
| Han | `北京` | `BeiJing` | `BeiJing` | `Bei Jing` | `Bei Jing␣` | `??` | `bei jing` | `bei jing` |
| Kana | `こんにちは` | `konnichiha` | `konnichiha` | `konnitiha` | `konnitiha` | `?????` | `kon'nichiha` | `kon'nichiha` |
| Hangul | `한글` | `HanGeul` | `HanGeul` | `hangeul` | `hangeul` | `??` | `hangeul` | `hangeul` |
| Arabic | `مرحبا` | `mrhb` | `mrhb` | `mrHb` | `mrHb` | `?????` | `mrhba` | `mrhba` |
| Symbols | `½ € ™ …` | ` 1/2  EUR (TM) ...` | `1/2 EUR TM ...` | `1/2 EUR tm ...` | `1/2 EUR tm ...` | ` 1/2  EUR (TM) ...` | ` 1/2 € ™ ...` | ` 1/2 € ™ ...` |
| Emoji | `🚀` | `:rocket:` | `:rocket:` | `rocket` | *empty* | `?` | `🚀` | `🚀` |
| A character with no mapping | `a\u{10ffff}b` | `a?b` | `ab` | `a[?]b` | `ab` | `a?b` | `a\u{10ffff}b` | `a\u{10ffff}b` |

`␣` marks a trailing space, and `–` means the library has no German rules. Three differences are easy to miss:

- **Capitals.** With German rules, glibc and this crate write `AEpfel`, and ICU writes `Aepfel`.
- **Decomposed input.** `a` followed by a combining diaeresis is the same letter as `ä`. glibc's German rules miss it.
- **Unmapped input.** AnyAscii and unidecode drop the character silently. ICU passes it through, so the result is no longer ASCII.

```sh
EXAMPLES=1 cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
```

That prints the columns for the Rust crates. The glibc and ICU4C columns need the harness features described under [Throughput](#throughput), and glibc's German rows need the `de_DE.UTF-8` locale.

## Throughput

The neutral `transliterate` function was the fastest library on every sample. Against the next fastest it delivered **1.3–2.9×** the bulk throughput and **1.8–2.7×** on short phrases. Against AnyAscii, whose output it matches byte for byte on the five script samples, that is 2.0–2.5× and 1.8–2.8×. Values are decimal MB/s of UTF-8 input.

![Bulk transliteration throughput of seven libraries on approximately 32 KiB inputs. Exact values are in the table below.](docs/assets/throughput-bulk.svg)

![Short-phrase transliteration throughput of seven libraries on the same samples. Exact values are in the table below.](docs/assets/throughput-short.svg)

| Sample | text-transliterate | AnyAscii | deunicode | unidecode | glibc iconv | ICU4C | ICU4X |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bulk English prose | 6,092 | 2,117 | 301 | 400 | 629 | 6.5 | 0.14 |
| Bulk Latin | 2,205 | 1,130 | 338 | 424 | 220 | 2.3 | 0.16 |
| Bulk Cyrillic | 1,221 | 513 | 516 | 646 | 80 | 6.6 | 0.22 |
| Bulk Han | 1,326 | 570 | 733 | 1,015 | 103 | 0.22 | 0.02 |
| Bulk Kana | 1,867 | 737 | 802 | 1,067 | 105 | 2.1 | 0.14 |
| Bulk Mixed | 1,495 | 622 | 453 | 554 | 116 | 0.75 | 0.02 |
| Short English prose | 3,950 | 1,568 | 508 | 325 | 575 | 6.7 | 0.14 |
| Short Latin | 1,430 | 795 | 317 | 301 | 190 | 3.4 | 0.17 |
| Short Cyrillic | 1,090 | 412 | 469 | 428 | 76 | 7.2 | 0.23 |
| Short Han | 1,069 | 389 | 465 | 453 | 97 | 0.17 | 0.02 |
| Short Kana | 1,405 | 535 | 718 | 551 | 97 | 2.3 | 0.14 |
| Short Mixed | 1,210 | 451 | 410 | 360 | 109 | 0.90 | 0.02 |

English prose is plain text with typographic quotes and dashes, so nearly all of it is ASCII. A run of ASCII that goes on for long enough is copied to the output in one piece, which puts that row far ahead of the others. The charts show the five script samples.

<details>
<summary>Benchmark method and reproduction commands</summary>

Release builds on one logical CPU of an AMD Ryzen 9 8945HS running Linux, using Rust 1.100.1. Each value is the median of nine runs: three builds, with functions aligned to 16, 32, and 64 bytes, and three runs of each. Every run takes seven interleaved timing samples. The bulk run repeats each phrase to approximately 32 KiB. The short run measures one phrase per call. The harness also measures ASCII and German locale cases and flags any output differences.

One build is a poor estimate, which is why there are three. The conversion loop is small, and its speed depends on where the compiler places it in memory. The same source at another alignment changed single results by up to 20%. Release 4.0.2 published the figures of one build, so they do not compare with these. Even between these medians, read a difference of less than about 10% as noise.

The libraries do not agree on spellings. All seven give the same Latin output, and only AnyAscii matches on the other four script samples. For `你好`, the results are `NiHao`, `Ni Hao`, `ni hao`, and `??`. The two standards need some setup:

- **ICU4C** uses one `Any-Latin; Latin-ASCII` transliterator. `rust_icu` converts the text to UTF-16 and back on each call.
- **ICU4X** has no `Any-Latin`, so each sample chains the transliterators for its own scripts and ends with `Latin-ASCII`.
- **glibc iconv** converts to `ASCII//TRANSLIT` in the `C.UTF-8` locale.

```sh
cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
SHORT=1 cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
VERIFY=1 cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
```

Those commands make one build. For the other two alignments, set `RUSTFLAGS="-C llvm-args=-align-all-functions=5"`, or `6`, and a separate `CARGO_TARGET_DIR`.

The default build compares the Rust crates. The two system libraries are Cargo features of the harness. `glibc-iconv` needs Linux with glibc. `icu4c` needs the ICU shared libraries and their major version. The harness feature `unsafe-speed` measures the [speed mode](#speed-mode).

```sh
RUST_ICU_MAJOR_VERSION_NUMBER=78 cargo run --release --locked \
  --manifest-path benchmarks/compare/Cargo.toml --features icu4c,glibc-iconv
```

Verification compares every Unicode scalar against the original v3 engine in all distinct locale profiles, through the return-value, append, and sink APIs. `ONLY=current,AnyAscii` limits a timing run to the named libraries.

</details>

## Speed mode

```toml
[dependencies]
text-transliterate = { version = "5", features = ["unsafe-speed"] }
```

The crate contains no `unsafe` code unless you turn on `unsafe-speed`. With it, the conversion writes straight into the spare capacity of the output `String`. The safe build fills a small array first, checks that it is UTF-8, and copies it over. The output is the same either way.

| Sample | Safe | `unsafe-speed` | Change |
| --- | ---: | ---: | ---: |
| Bulk English prose | 6,092 | 5,998 | -2% |
| Bulk Latin | 2,205 | 2,365 | +7% |
| Bulk Cyrillic | 1,221 | 1,465 | +20% |
| Bulk Han | 1,326 | 1,556 | +17% |
| Bulk Kana | 1,867 | 1,955 | +5% |
| Bulk Mixed | 1,495 | 1,772 | +19% |
| Short English prose | 3,950 | 4,637 | +17% |
| Short Latin | 1,430 | 1,616 | +13% |
| Short Cyrillic | 1,090 | 1,212 | +11% |
| Short Han | 1,069 | 1,281 | +20% |
| Short Kana | 1,405 | 1,495 | +6% |
| Short Mixed | 1,210 | 1,360 | +12% |

The feature applies to `transliterate`, `try_transliterate`, and `transliterate_into` with the neutral profile, in builds with `all-scripts` (part of the default features). Locale profiles, custom rules, and `write_transliteration` run the safe code in both builds. Bulk English prose does not change, because the safe build already copies long ASCII runs in one piece.

These checks keep the `unsafe` code correct:

- **One file.** All of it is in [`src/unchecked.rs`](src/unchecked.rs), which states why each block is sound. The rest of the crate still denies `unsafe`.
- **It can only store ASCII.** The buffer clears the high bit of every byte it stores, so no table content and no caller can put invalid UTF-8 into the `String`.
- **Miri.** CI runs the tests with the feature under [Miri](https://github.com/rust-lang/miri), which reports a store outside the allocation, a stale pointer, or uninitialized output.
- **Same output.** A test compares the fast loop with the general loop on generated text, through every output path. The parity check covers every Unicode character with the feature on.

Cargo features are shared across a build. If any crate in your dependency tree enables `unsafe-speed`, every user of this crate in that build gets it.

## Choose your tables

The default build includes all locale profiles and supplementary scripts. With default features off, the shared glibc table remains available. Enable the language and script data you need.

```toml
[dependencies]
text-transliterate = { version = "5", default-features = false, features = ["de", "ru"] }
```

`de` enables German spellings, `ru` enables Cyrillic romanization, and `ja` enables Japanese glibc rules plus the kana and Han tables. When a locale needs an omitted override, the error names the required Cargo feature. Locale identifiers include `de-CH`, `de_DE.UTF-8`, and `sr_RS@latin`.

You can also select scripts directly with `script-latin`, `script-cyrillic`, `script-greek`, `script-arabic`, `script-hebrew`, `script-han`, `script-kana`, `script-hangul`, `script-indic`, `script-southeast-asian`, `script-ethiopic`, `script-armenian`, `script-georgian`, `script-symbols`, and `script-other`. `all-scripts` enables every supplementary table.

The crate requires `alloc` support. The sink conversion itself performs no heap allocations. CI checks both full and minimal builds on bare-metal ARM.

## No panics

Conversion never panics, whatever the text, locale name, or custom rules. Every table lookup and string split returns an `Option`, and a miss reads as an unmapped character. The default build forbids `unsafe` code, and Clippy rejects indexing, slicing, unwrapping, panicking macros, and unchecked arithmetic in the crate.

CI also checks the compiled code. The [`proofs/no-panic`](proofs/no-panic/src/main.rs) crate marks the entry points with [`#[no_panic]`](https://docs.rs/no-panic), which fails the link when the optimizer cannot rule out a panic. The inputs arrive at run time, so a build that links covers every input. It runs for each feature set in the test matrix.

```sh
cargo build --release --manifest-path proofs/no-panic/Cargo.toml
```

Two failures lie outside the crate. A function that returns or grows a `String` can fail to allocate, and your own `fmt::Write` sink can panic.

## Coverage and table sources

The bundled GNU libc 2.43 data includes ordered alternatives, deletion rules, and multi-character sequences such as Ukrainian `зг → zgh`. The generator resolves locale inheritance and prefers the first direct ASCII replacement. It can also fold some non-ASCII replacements using the enabled tables.

Supplementary AnyAscii mappings cover scripts with gaps in the glibc rules. They provide per-character approximations, including **`Привет → Privet`**, **`你好 → NiHao`**, and **`かな → kana`**. ASCII output is suitable for tasks such as search indexing, slug generation, and legacy exports. Readings can depend on context, and distinct inputs can have identical output.

The Rust source is available under MIT or Apache-2.0. The pinned data, upstream notices, and regeneration instructions are documented separately. [Table sources and licenses](data/source/README.md)

## Development

| Path | Contents |
| --- | --- |
| `src/lib.rs` | The crate documentation and the lints that forbid panicking code |
| `src/engine.rs` | The conversion loop, the output sinks, and the public types |
| `src/packed.rs` | The fast loop for the neutral profile when every script is built in |
| `src/unchecked.rs` | The only `unsafe` code, compiled with the `unsafe-speed` feature |
| `src/error.rs` | The error types |
| `src/generated*` | The tables. `tools/generate.py` writes them, so do not edit them |
| `proofs/no-panic` | The link-time proof that conversion cannot panic |
| `benchmarks/compare` | The comparison with other libraries and the all-character parity check |

CI runs these checks, on several feature sets:

```sh
cargo test --all-features
cargo clippy --lib --all-features -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
cargo build --release --locked --manifest-path proofs/no-panic/Cargo.toml
cargo +nightly miri test --features unsafe-speed --lib --tests
python3 tools/generate.py && git diff --exit-code -- Cargo.toml src
```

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
