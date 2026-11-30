//! Compares `text-transliterate` with other transliteration libraries.
//!
//! A timing run prints one tab-separated line per sample and library: the
//! sample, the library, MiB of input per second, and whether the output
//! equals the reference output.
//!
//! ```sh
//! cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
//! ```
//!
//! Environment variables change what a run does:
//!
//! | Variable | Effect |
//! | --- | --- |
//! | `SHORT=1` | time one phrase per call, not about 32 KiB of it |
//! | `ONLY=current,AnyAscii` | time only the named libraries |
//! | `SAMPLES=1` | also print each library's output for each phrase |
//! | `VERIFY=1` | time nothing; check every character against the v3 engine |
//! | `EXAMPLES=1` | time nothing; print the README's table of edge cases |
//!
//! The Cargo features `icu4c` and `glibc-iconv` add the two system
//! libraries. The README describes their setup. The feature `unsafe-speed`
//! measures this crate with its feature of that name.
//!
//! `current` is the crate in this repository. `baseline` and `packed-v1`
//! are two of its earlier revisions, pinned by commit in `Cargo.toml`.
//! `baseline` is the v3 engine, whose output is the reference.

use std::borrow::Cow;
use std::hint::black_box;
use std::sync::OnceLock;
use std::time::Instant;

// One function per library, all with the signature of `Convert`.

fn current(input: &str) -> Cow<'_, str> {
    current::transliterate(input)
}
fn baseline(input: &str) -> Cow<'_, str> {
    baseline::Transliterator::default().transliterate(input)
}
fn packed_v1(input: &str) -> Cow<'_, str> {
    packed_v1::Transliterator::default().transliterate(input)
}
fn anyascii(input: &str) -> Cow<'_, str> {
    Cow::Owned(any_ascii::any_ascii(input))
}
fn deunicode(input: &str) -> Cow<'_, str> {
    Cow::Owned(deunicode::deunicode(input))
}
fn unidecode(input: &str) -> Cow<'_, str> {
    Cow::Owned(unidecode::unidecode(input))
}
fn disarm(input: &str) -> Cow<'_, str> {
    disarm::api::transliterate(input)
}
fn current_german(input: &str) -> Cow<'_, str> {
    static ENGINE: OnceLock<current::Transliterator> = OnceLock::new();
    ENGINE
        .get_or_init(|| current::Transliterator::new("de-DE").unwrap())
        .transliterate(input)
}
fn packed_v1_german(input: &str) -> Cow<'_, str> {
    static ENGINE: OnceLock<packed_v1::Transliterator> = OnceLock::new();
    ENGINE
        .get_or_init(|| packed_v1::Transliterator::new("de-DE").unwrap())
        .transliterate(input)
}
/// ICU4X ships one transliterator per script and no `Any-Latin`, so each
/// sample runs the shortest chain that covers its scripts.
fn icu4x_steps(ids: &[&str]) -> Vec<icu_experimental::transliterate::Transliterator> {
    ids.iter()
        .map(|id| {
            let locale: icu_locale_core::Locale = id.parse().unwrap();
            icu_experimental::transliterate::Transliterator::try_new(&locale).unwrap()
        })
        .collect()
}
/// Defines a `Convert` function that runs the ICU4X transliterators `$id`
/// one after another. They are built once per thread.
macro_rules! icu4x {
    ($name:ident, $($id:literal),+) => {
        fn $name(input: &str) -> Cow<'_, str> {
            thread_local! {
                static STEPS: Vec<icu_experimental::transliterate::Transliterator> =
                    icu4x_steps(&[$($id),+]);
            }
            STEPS.with(|steps| {
                Cow::Owned(
                    steps
                        .iter()
                        .fold(input.to_owned(), |text, step| step.transliterate(text)),
                )
            })
        }
    };
}
icu4x!(icu4x_latin, "und-t-und-latn-d0-ascii");
icu4x!(
    icu4x_cyrillic,
    "und-Latn-t-und-cyrl",
    "und-t-und-latn-d0-ascii"
);
icu4x!(icu4x_han, "und-Latn-t-und-hans", "und-t-und-latn-d0-ascii");
icu4x!(
    icu4x_kana,
    "und-Latn-t-und-hira",
    "und-Latn-t-und-kana",
    "und-t-und-latn-d0-ascii"
);
icu4x!(
    icu4x_mixed,
    "und-Latn-t-und-cyrl",
    "und-Latn-t-und-hans",
    "und-Latn-t-und-hira",
    "und-Latn-t-und-arab",
    "und-t-und-latn-d0-ascii"
);
icu4x!(icu4x_german, "de-t-de-d0-ascii");
icu4x!(
    icu4x_all,
    "und-Latn-t-und-hira",
    "und-Latn-t-und-kana",
    "und-Latn-t-und-hans",
    "und-Latn-t-und-hang",
    "und-Latn-t-und-cyrl",
    "und-Latn-t-und-grek",
    "und-Latn-t-und-arab",
    "und-t-und-latn-d0-ascii"
);
/// Builds an ICU4C transliterator from an ICU transform id.
#[cfg(feature = "icu4c")]
fn icu4c_engine(id: &str) -> rust_icu_utrans::UTransliterator {
    let direction = rust_icu_sys::UTransDirection::UTRANS_FORWARD;
    rust_icu_utrans::UTransliterator::new(id, None, direction).unwrap()
}
#[cfg(feature = "icu4c")]
fn icu4c(input: &str) -> Cow<'_, str> {
    thread_local! {
        static ENGINE: rust_icu_utrans::UTransliterator = icu4c_engine("Any-Latin; Latin-ASCII");
    }
    ENGINE.with(|engine| Cow::Owned(engine.transliterate(input).unwrap()))
}
#[cfg(feature = "icu4c")]
fn icu4c_german(input: &str) -> Cow<'_, str> {
    thread_local! {
        static ENGINE: rust_icu_utrans::UTransliterator = icu4c_engine("de-ASCII");
    }
    ENGINE.with(|engine| Cow::Owned(engine.transliterate(input).unwrap()))
}
#[cfg(feature = "glibc-iconv")]
fn glibc(input: &str) -> Cow<'_, str> {
    Cow::Owned(glibc_iconv::transliterate(input))
}
#[cfg(feature = "glibc-iconv")]
fn glibc_german(input: &str) -> Cow<'_, str> {
    match glibc_iconv::transliterate_in(c"de_DE.UTF-8", input) {
        Some(output) => Cow::Owned(output),
        None => Cow::Borrowed("de_DE.UTF-8 is not installed"),
    }
}
/// What every library is wrapped as: text in, converted text out.
type Convert = for<'a> fn(&'a str) -> Cow<'a, str>;

/// Prints the README table of edge cases: one row per input, one column per
/// library. The German row uses each library's German rules where it has any.
fn examples() {
    let libraries: &[(&str, Convert, Option<Convert>)] = &[
        ("text-transliterate", current, Some(current_german)),
        ("AnyAscii", anyascii, None),
        ("deunicode", deunicode, None),
        ("unidecode", unidecode, None),
        #[cfg(feature = "glibc-iconv")]
        ("glibc iconv", glibc, Some(glibc_german)),
        #[cfg(feature = "icu4c")]
        ("ICU4C", icu4c, Some(icu4c_german)),
        ("ICU4X", icu4x_all, Some(icu4x_german)),
    ];
    let rows = [
        ("Umlauts and `ß`", "Äpfel, Grüße", false),
        ("The same with German rules", "Äpfel, Grüße", true),
        ("German rules, decomposed umlaut", "Ma\u{308}dchen", true),
        ("Letters without a decomposition", "Æther in Łódź", false),
        ("Cyrillic", "русский", false),
        ("Han", "北京", false),
        ("Kana", "こんにちは", false),
        ("Hangul", "한글", false),
        ("Arabic", "مرحبا", false),
        ("Symbols", "½ € ™ …", false),
        ("Emoji", "🚀", false),
        ("A character with no mapping", "a\u{10ffff}b", false),
    ];
    // Markdown cannot show an escape or a trailing space as they are.
    let show = |text: &str| {
        let mut cell = String::new();
        for scalar in text.chars() {
            match scalar {
                '\u{308}' | '\u{10ffff}' => cell.extend(scalar.escape_unicode()),
                _ => cell.push(scalar),
            }
        }
        match cell.strip_suffix(' ') {
            _ if cell.is_empty() => String::from("*empty*"),
            Some(trimmed) => format!("`{trimmed}␣`"),
            None => format!("`{cell}`"),
        }
    };
    let names: Vec<_> = libraries.iter().map(|library| library.0).collect();
    println!("| Case | Input | {} |", names.join(" | "));
    println!("| --- | --- |{}", " --- |".repeat(libraries.len()));
    for (case, input, german) in rows {
        let cells: Vec<_> = libraries
            .iter()
            .map(|&(_, neutral, localized)| match (german, localized) {
                (false, _) => show(&neutral(input)),
                (true, Some(localized)) => show(&localized(input)),
                (true, None) => String::from("–"),
            })
            .collect();
        println!("| {case} | {} | {} |", show(input), cells.join(" | "));
    }
}

/// Times `iterations` conversions of `input` and returns the seconds taken.
fn run(convert: Convert, input: &str, iterations: usize) -> f64 {
    let start = Instant::now();
    for _ in 0..iterations {
        black_box(convert(black_box(input)));
    }
    start.elapsed().as_secs_f64()
}
/// Checks that the current engine and the v3 engine agree on every Unicode
/// character, in each locale with rules of its own, through all three
/// output paths: the returned value, an appended `String`, and a sink.
///
/// Each character is followed by `|`, so that a difference cannot hide
/// behind its neighbour.
fn verify_all_scalars() {
    let locales = [
        "C",
        "aa_ER",
        "az_AZ",
        "be_BY@latin",
        "da_DK",
        "de_AT",
        "hr_HR",
        "hu_HU",
        "ja_JP",
        "ko_KR",
        "lb_LU",
        "mn_MN",
        "pa_PK",
        "scn_IT",
        "sr_RS",
        "tk_TM",
        "uk_UA",
        "uz_UZ",
        "uz_UZ@cyrillic",
        "vi_VN",
        "yi_US",
    ];
    for locale in locales {
        let previous = baseline::Transliterator::new(locale).unwrap();
        let next = current::Transliterator::new(locale).unwrap();
        for start in (0..=0x10ffff).step_by(4096) {
            let mut text = String::new();
            for scalar in (start..start + 4096).filter_map(char::from_u32) {
                text.push(scalar);
                text.push('|');
            }
            let expected = previous.transliterate(&text);
            let actual = next.transliterate(&text);
            assert!(actual == expected, "{locale}: U+{start:04X} block differs");
            let mut into = String::from("prefix:");
            next.transliterate_into(&text, &mut into);
            assert!(
                into[7..] == *expected,
                "{locale}: U+{start:04X} append block differs"
            );
            let mut written = String::from("prefix:");
            next.write_transliteration(&text, &mut written).unwrap();
            assert_eq!(
                written, into,
                "{locale}: U+{start:04X} writer block differs"
            );
        }
        println!("{locale}: exact scalar parity");
    }
}

fn main() {
    if std::env::var_os("VERIFY").is_some() {
        verify_all_scalars();
        return;
    }
    if std::env::var_os("EXAMPLES").is_some() {
        examples();
        return;
    }
    let short = std::env::var_os("SHORT").is_some();
    let corpora: [(&str, &str, Convert); 7] = [
        (
            "ascii",
            "All that glitters is not gold. A quick trip to the city. ",
            icu4x_latin,
        ),
        // Prose with typographic punctuation: long runs of ASCII.
        (
            "english",
            "It was the best of times, it was the worst of times, it was the age of wisdom, it was the age of foolishness — it was the epoch of belief, it was the epoch of incredulity. ‘We had everything before us, we had nothing before us,’ in short. ",
            icu4x_latin,
        ),
        (
            "latin",
            "Déjà vu à Montréal. São Paulo, Zürich, Straße. À bientôt! ",
            icu4x_latin,
        ),
        (
            "cyrillic",
            "Привет мир. Москва. Это русский текст. ",
            icu4x_cyrillic,
        ),
        (
            "han",
            "你好世界北京上海今天明天你好世界北京上海今天明天",
            icu4x_han,
        ),
        (
            "kana",
            "かなひらがなカタカナ こんにちはさようなら。",
            icu4x_kana,
        ),
        (
            "mixed",
            "Déjà vu à Montréal, Привет, 你好世界, かな, مرحبا. ",
            icu4x_mixed,
        ),
    ];
    for (name, sample, icu4x) in corpora {
        let methods: &[(&str, Convert)] = &[
            ("current", current),
            ("baseline", baseline),
            ("packed-v1", packed_v1),
            ("AnyAscii", anyascii),
            ("deunicode", deunicode),
            ("Unidecode", unidecode),
            ("disarm", disarm),
            ("ICU4X", icu4x),
            #[cfg(feature = "icu4c")]
            ("ICU4C", icu4c),
            // glibc picks its rules from the process locale; this is C.UTF-8.
            #[cfg(feature = "glibc-iconv")]
            ("glibc", glibc),
        ];
        compare(name, sample, short, baseline, methods);
    }
    compare(
        "german",
        "Grüße aus Köln. Die Straße endet in einer Sackgasse. Ma\u{0308}dchen und Äpfel. ",
        short,
        packed_v1_german,
        &[
            ("current", current_german),
            ("packed-v1", packed_v1_german),
            ("ICU4X", icu4x_german),
            #[cfg(feature = "icu4c")]
            ("ICU4C", icu4c_german),
        ],
    );
}

/// Times every library in `methods` on one sample and prints a line each.
///
/// The first method must produce the output of `expected`. The others are
/// only reported as equal or different, because libraries disagree on
/// spellings.
///
/// Each library gets an iteration count that fills about 16 ms, and seven
/// timing samples. The samples are interleaved across the libraries, in a
/// rotating order, so that a burst of noise does not land on one of them.
/// The reported speed is the median sample.
fn compare(name: &str, sample: &str, short: bool, expected: Convert, methods: &[(&str, Convert)]) {
    // `ONLY=current,AnyAscii` times just those libraries.
    let only = std::env::var("ONLY").ok();
    let methods: Vec<(&str, Convert)> = methods
        .iter()
        .copied()
        .filter(|(library, _)| {
            only.as_deref()
                .is_none_or(|names| names.split(',').any(|listed| listed == *library))
        })
        .collect();
    let methods = methods.as_slice();
    let input = sample.repeat(if short { 1 } else { 32768 / sample.len() });
    let expected = expected(&input);
    assert_eq!(methods[0].1(&input), expected, "{name}");
    if std::env::var_os("SAMPLES").is_some() {
        eprintln!("{name}: {sample:?}");
        for (library, convert) in methods {
            eprintln!("  {library}: {:?}", convert(sample));
        }
    }
    let sizes: Vec<_> = methods
        .iter()
        .map(|&(_, f)| {
            // A library that needs a whole sample period for one call runs once per sample.
            if run(f, &input, 1) > 0.016 {
                return 1;
            }
            ((0.016 / run(f, &input, 25) * 25.0) as usize).clamp(25, 50_000)
        })
        .collect();
    let mut times: Vec<_> = methods.iter().map(|_| Vec::with_capacity(7)).collect();
    for sample_index in 0..7 {
        for turn in 0..methods.len() {
            let i = (turn + sample_index) % methods.len();
            times[i].push(run(methods[i].1, &input, sizes[i]));
        }
    }
    for (i, &(library, convert)) in methods.iter().enumerate() {
        times[i].sort_by(f64::total_cmp);
        println!(
            "{name}\t{library}\t{:.2}\t{}",
            input.len() as f64 * sizes[i] as f64 / times[i][3] / 1048576.0,
            convert(&input) == expected
        );
    }
}
