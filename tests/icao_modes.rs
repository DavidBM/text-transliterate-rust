//! The settings of `Icao9303` together, and what holds in all of them.
//!
//! `tests/icao.rs` checks the tables of the standard row by row, and each
//! setting mostly on its own. This file tries the settings in every
//! combination: six languages, two practices, two strictnesses, and three
//! alternatives make 72 modes. The modes convert every Unicode character
//! and nearly two thousand names, and the tests check what the documentation
//! promises for all of them: which characters an output can hold, that the
//! methods agree with each other, and that a setting changes nothing but
//! what it is for. `scan_block` says how the work on the characters is kept
//! to a few seconds.
//!
//! # The digests
//!
//! `data/icao-digests.tsv` holds one digest for each mode, of the output for
//! every character on its own and next to a few letters. A test fails when
//! one of them moves, so no spelling changes unnoticed. An intended change
//! needs two steps: list it in `CHANGELOG.md`, then run
//!
//! ```sh
//! UPDATE_SNAPSHOT=1 cargo test --test icao_modes
//! ```
//!
//! with the default features. A strict conversion has the same output in
//! every build, and every build compares its digests. A lenient one spells
//! the letters outside the tables with the script and locale tables of the
//! build, so only a build that has all of them records and compares the
//! lenient digests.
//!
//! To see which characters changed, write the full output of two checkouts
//! with `DUMP_OUTPUT=<directory> cargo test --test icao_modes`, and compare
//! the files, which are named `icao-<mode>.txt`. A line holds a code point
//! and what the mode writes for the character: on its own, and in each of
//! `PLACES` where the tables reach its block. `!4` is an error at byte 4.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use text_transliterate::icao9303::{Alternative, Icao9303, Icao9303Error, Practice, Strictness};
use text_transliterate::{Transliterator, Unmapped, UnmappedCharacter};

const DIGESTS: &str = "tests/data/icao-digests.tsv";

/// Whether the build has every script and locale table, so that a lenient
/// conversion spells the letters outside the tables as the recorded digests
/// have them.
const EVERY_TABLE: bool = cfg!(all(feature = "all-scripts", feature = "all-locales"));

/// `C` is the neutral converter, `Icao9303::default()`. The others are the
/// languages that table B has exceptions for.
const LANGUAGES: [&str; 6] = ["C", "be", "bg", "mk", "sr", "uk"];
const PRACTICES: [Practice; 2] = [Practice::Standard, Practice::National];
const STRICTNESSES: [Strictness; 2] = [Strictness::Strict, Strictness::Lenient];
const ALTERNATIVES: [Alternative; 3] =
    [Alternative::First, Alternative::Plain, Alternative::Escaped];

/// What a conversion of one identifier returns.
type Outcome = Result<String, UnmappedCharacter>;

/// One combination of the settings, and its converter.
#[derive(Clone, Copy)]
struct Mode {
    language: &'static str,
    practice: Practice,
    strictness: Strictness,
    alternative: Alternative,
    mrz: Icao9303,
    /// The converter of the locale, with which a lenient conversion spells
    /// the letters outside the tables. `None` in a build without the Cargo
    /// feature of the locale's rules.
    ordinary: Option<Transliterator>,
}

impl Mode {
    /// `language` is `C` for the default converter, or a locale name.
    fn new(
        language: &'static str,
        practice: Practice,
        strictness: Strictness,
        alternative: Alternative,
    ) -> Self {
        let neutral = Icao9303::default();
        let base = match language {
            "C" => neutral,
            name => Icao9303::new(name).unwrap_or_else(|error| panic!("{name}: {error}")),
        };
        let ordinary = Transliterator::new(language).ok();
        Self {
            language,
            practice,
            strictness,
            alternative,
            ordinary: ordinary.map(|ordinary| ordinary.with_unmapped(Unmapped::Drop)),
            mrz: base
                .with_practice(practice)
                .with_strictness(strictness)
                .with_alternative(alternative),
        }
    }

    /// The twelve modes of a language, ordered by practice, then by
    /// strictness, then by alternative. [`check_relations`] finds the modes
    /// that differ in one setting by their place in this order.
    fn of(language: &'static str) -> Vec<Self> {
        let mut modes = Vec::new();
        for practice in PRACTICES {
            for strictness in STRICTNESSES {
                for alternative in ALTERNATIVES {
                    modes.push(Self::new(language, practice, strictness, alternative));
                }
            }
        }
        modes
    }

    /// All 72 modes.
    fn all() -> Vec<Self> {
        LANGUAGES.into_iter().flat_map(Self::of).collect()
    }

    fn is_lenient(&self) -> bool {
        self.strictness == Strictness::Lenient
    }
}

/// The name of a mode in the digest file: `uk/national/lenient/escaped`.
impl fmt::Display for Mode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let settings = format!(
            "{:?}/{:?}/{:?}",
            self.practice, self.strictness, self.alternative
        );
        write!(formatter, "{}/{}", self.language, settings.to_lowercase())
    }
}

/// What a scan found wrong. It keeps the first few descriptions, so that a
/// rule broken for every character does not print a million lines.
#[derive(Default)]
struct Faults {
    count: usize,
    first: Vec<String>,
}

impl Faults {
    /// Records a fault when `holds` is false.
    fn check(&mut self, holds: bool, describe: impl FnOnce() -> String) {
        if !holds {
            self.count += 1;
            if self.first.len() < 12 {
                self.first.push(describe());
            }
        }
    }

    fn merge(&mut self, other: Self) {
        self.count += other.count;
        let room = 12usize.saturating_sub(self.first.len());
        self.first.extend(other.first.into_iter().take(room));
    }

    /// Fails the test when there is a fault.
    fn assert_none(&self) {
        assert!(
            self.count == 0,
            "{} faults, of which the first are:\n{}",
            self.count,
            self.first.join("\n")
        );
    }
}

/// Runs `work` for each of `tasks`, on as many threads as the machine has
/// processors, and returns the results in the order of the tasks. The scans
/// are slow in a debug build.
fn in_parallel<T: Sync, R: Send>(tasks: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let mut results: Vec<(usize, R)> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let index = next.fetch_add(1, Ordering::Relaxed);
                        let Some(task) = tasks.get(index) else {
                            break done;
                        };
                        done.push((index, work(task)));
                    }
                })
            })
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().unwrap())
            .collect()
    });
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}

/// Runs `check` for each language, with the twelve modes of the language in
/// the order of [`Mode::of`].
fn in_every_language(check: impl Fn(&[Mode], &mut Faults) + Sync) -> Faults {
    let mut all = Faults::default();
    let found = in_parallel(&LANGUAGES, |language| {
        let mut faults = Faults::default();
        check(&Mode::of(language), &mut faults);
        faults
    });
    found.into_iter().for_each(|faults| all.merge(faults));
    all
}

/// The first code point of each block of 4096. The scans convert the
/// characters of a block together, as `tests/snapshot.rs` does.
fn blocks() -> Vec<u32> {
    (0..=0x10ffff).step_by(BLOCK as usize).collect()
}

const BLOCK: u32 = 4096;

/// Runs `check` for every Unicode character.
fn for_every_character(check: impl Fn(char, &str, &mut Faults) + Sync) -> Faults {
    let mut all = Faults::default();
    let found = in_parallel(&blocks(), |start| {
        let mut faults = Faults::default();
        for scalar in (*start..start + BLOCK).filter_map(char::from_u32) {
            check(scalar, scalar.encode_utf8(&mut [0; 4]), &mut faults);
        }
        faults
    });
    found.into_iter().for_each(|faults| all.merge(faults));
    all
}

/// Tells what is wrong with an output, if anything. An output holds `A` to
/// `Z` and `<`, has no filler at either end and never three in a row, and
/// has `<<` once at most in a whole name and never in one identifier.
///
/// The scans call this for every output, so it reads the bytes once and
/// does not search.
fn output_fault(output: &str, whole_name: bool) -> Option<&'static str> {
    // The fillers in a row up to the current byte, and the pairs of them.
    let (mut fillers, mut breaks) = (0, 0);
    for byte in output.bytes() {
        match byte {
            b'A'..=b'Z' => fillers = 0,
            b'<' if fillers == 2 => return Some("three fillers in a row"),
            b'<' => {
                fillers += 1;
                breaks += usize::from(fillers == 2);
            }
            _ => return Some("a character other than A to Z and <"),
        }
    }
    if output.starts_with('<') || fillers > 0 {
        return Some("a filler at an end");
    }
    if breaks > usize::from(whole_name) {
        return Some("more identifier breaks than the output can have");
    }
    None
}

/// Whether an error names a character of `text` and the place where it
/// starts.
fn points_at(unmapped: &UnmappedCharacter, text: &str) -> bool {
    text.get(unmapped.byte_offset..)
        .is_some_and(|rest| rest.starts_with(unmapped.character))
}

/// The number of spellings of each letter of `text` that table A gives more
/// than one for: 2 for `Ä`, `Å`, `Ñ`, and `Ö`, and 3 for `Ü`, in either
/// case, composed or as a letter and its combining mark.
fn choices(text: &str) -> Vec<usize> {
    let mut found = Vec::new();
    let mut scalars = text.chars().peekable();
    while let Some(scalar) = scalars.next() {
        let letter = match (scalar.to_ascii_uppercase(), scalars.peek()) {
            ('A', Some('\u{308}')) => 'Ä',
            ('A', Some('\u{30A}')) => 'Å',
            ('N', Some('\u{303}')) => 'Ñ',
            ('O', Some('\u{308}')) => 'Ö',
            ('U', Some('\u{308}')) => 'Ü',
            _ => scalar,
        };
        match letter {
            'Ä' | 'ä' | 'Å' | 'å' | 'Ñ' | 'ñ' | 'Ö' | 'ö' => found.push(2),
            'Ü' | 'ü' => found.push(3),
            _ => {}
        }
    }
    found
}

/// The number of spellings of a name before two that are the same count as
/// one: the product of [`choices`].
fn spellings(primary: &str, secondary: &str) -> usize {
    choices(primary)
        .into_iter()
        .chain(choices(secondary))
        .fold(1, usize::saturating_mul)
}

/// Whether `Practice::National` can write `text` otherwise than
/// `Practice::Standard` does, in `language`. It errs on the side of yes:
/// the tests conclude something only from a no.
///
/// Bulgarian differs in `Й Х Ъ Ю Я`, where U+0306 can make a `Й` of an
/// `И`. Serbian differs in `Г`. Ukrainian differs in `зг`.
fn practice_can_matter(language: &str, text: &str) -> bool {
    match language {
        "bg" => text
            .chars()
            .any(|scalar| "ЙйХхЪъЮюЯя\u{306}".contains(scalar)),
        "sr" => text.chars().any(|scalar| matches!(scalar, 'Г' | 'г')),
        "uk" => text
            .chars()
            .zip(text.chars().skip(1))
            .any(|pair| matches!(pair, ('З' | 'з', 'Г' | 'г'))),
        _ => false,
    }
}

/// Checks the outcomes of one input in the twelve modes of a language
/// against each other. `outcomes` is in the order of [`Mode::of`], so the
/// mode that differs in one setting stands three or six places before.
///
/// - A lenient conversion writes what the strict one does when that
///   succeeds. [`check_lenient_error`] is for the errors that it has.
/// - The alternative changes the output of a name that has one of the five
///   letters (`choice`), and of no other. It never changes an error.
/// - The practice changes nothing unless [`practice_can_matter`]
///   (`national`).
fn check_relations<E: PartialEq + fmt::Debug>(
    modes: &[Mode],
    outcomes: &[Result<String, E>],
    choice: bool,
    national: bool,
    faults: &mut Faults,
    describe: impl Fn() -> String,
) {
    for (index, (mode, outcome)) in modes.iter().zip(outcomes).enumerate() {
        let first = &outcomes[index - index % 3];
        if choice {
            faults.check(outcome.as_ref().err() == first.as_ref().err(), || {
                format!("{mode} {}: the alternative changes the error", describe())
            });
        } else {
            faults.check(outcome == first, || {
                format!(
                    "{mode} {}: {outcome:?}, and {first:?} for the first alternative",
                    describe()
                )
            });
        }
        if choice && index % 3 == 2 && first.is_ok() {
            let (plain, escaped) = (&outcomes[index - 1], outcome);
            faults.check(first != plain || first != escaped, || {
                format!("{mode} {}: the alternative changes nothing", describe())
            });
        }
        if mode.is_lenient() {
            let strict = &outcomes[index - 3];
            faults.check(strict.is_err() || outcome == strict, || {
                format!(
                    "{mode} {}: {outcome:?}, and {strict:?} when strict",
                    describe()
                )
            });
        }
        if mode.practice == Practice::National && !national {
            let standard = &outcomes[index - 6];
            faults.check(outcome == standard, || {
                format!(
                    "{mode} {}: {outcome:?}, and {standard:?} by the tables",
                    describe()
                )
            });
        }
    }
}

/// Whether a conversion of `text` wrote nothing because the first character
/// has no rule: an error at that character when strict, and the empty
/// output when lenient. Most of the code space is like that.
fn is_unwritten(mode: &Mode, text: &str, outcome: &Outcome) -> bool {
    match outcome {
        Ok(output) => mode.is_lenient() && output.is_empty(),
        Err(unmapped) => {
            !mode.is_lenient() && unmapped.byte_offset == 0 && text.starts_with(unmapped.character)
        }
    }
}

/// Checks the error of a lenient conversion of `text`, next to the outcome
/// of the `strict` one. A lenient conversion fails only at a letter outside
/// the tables that the build cannot spell: the converter of the locale has
/// no spelling for it, or the build has no rules for the locale at all. The
/// letter is then an error on its own too, and the strict conversion fails
/// at it or in front of it.
fn check_lenient_error(
    mode: &Mode,
    text: &str,
    strict: &Outcome,
    error: &UnmappedCharacter,
    faults: &mut Faults,
) {
    let letter = error.character.to_string();
    let spelled = mode
        .ordinary
        .is_some_and(|ordinary| ordinary.try_transliterate(&letter).is_ok());
    let alone = text == letter || mode.mrz.identifier(&letter) == Err(unmapped(error.character, 0));
    let earlier = matches!(strict, Err(first) if first.byte_offset <= error.byte_offset);
    faults.check(!spelled && alone && earlier, || {
        format!(
            "{mode} {text:?}: {error:?}, where the letter is spelled ({spelled}), is no error on \
             its own ({}), or the strict conversion gives {strict:?}",
            !alone
        )
    });
}

/// Converts `text` as one identifier in each of `modes`, the twelve of a
/// language, and checks the outcomes: each one by itself, and against the
/// others with [`check_relations`].
fn convert_in_every_mode(modes: &[Mode], text: &str, faults: &mut Faults) -> Vec<Outcome> {
    let outcomes: Vec<Outcome> = modes.iter().map(|mode| mode.mrz.identifier(text)).collect();
    // Nothing is left to check when no mode wrote anything: each error
    // points at its character, the lenient modes have no error, and the
    // modes of a strictness agree.
    let mut pairs = modes.iter().zip(&outcomes);
    if pairs.all(|(mode, outcome)| is_unwritten(mode, text, outcome)) {
        return outcomes;
    }
    for (index, (mode, outcome)) in modes.iter().zip(&outcomes).enumerate() {
        let fault = match outcome {
            Ok(output) => output_fault(output, false),
            Err(unmapped) if points_at(unmapped, text) => None,
            Err(_) => Some("an error that does not point at its character"),
        };
        faults.check(fault.is_none(), || {
            let fault = fault.unwrap_or_default();
            format!("{mode} {text:?}: {outcome:?} has {fault}")
        });
        // The strict mode with the same settings stands three places before.
        if let (true, Err(error)) = (mode.is_lenient(), outcome) {
            check_lenient_error(mode, text, &outcomes[index - 3], error, faults);
        }
    }
    let language = modes[0].language;
    check_relations(
        modes,
        &outcomes,
        !choices(text).is_empty(),
        practice_can_matter(language, text),
        faults,
        || format!("{text:?}"),
    );
    outcomes
}

/// What stands in the sink before `write_name` is called. It must still
/// stand there afterwards.
const KEPT: &str = "P<UTO";

/// Checks that `write_name` writes what `name` returns, and nothing when
/// `name` is an error.
fn check_written(
    mode: &Mode,
    primary: &str,
    secondary: &str,
    name: &Result<String, Icao9303Error>,
    faults: &mut Faults,
) {
    let mut sink = String::from(KEPT);
    let written = mode.mrz.write_name(primary, secondary, &mut sink);
    let expected = match name {
        Ok(output) => (Ok(()), format!("{KEPT}{output}")),
        Err(error) => (Err(*error), KEPT.to_string()),
    };
    faults.check((written, &sink) == (expected.0, &expected.1), || {
        format!(
            "{mode} write_name({primary:?}, {secondary:?}): {written:?} wrote {sink:?}, and \
             name gives {name:?}"
        )
    });
}

/// Checks `name_variants` against what `name` returns for the same name.
///
/// The variants are in ascending order without a duplicate, hold the name of
/// each alternative, and are as many as [`spellings`] at most. A name
/// without one of the five letters has one variant. A name that `name`
/// rejects has the same error, and any other name with more spellings than
/// `MAX_VARIANTS` is an error.
fn check_variants(
    mode: &Mode,
    primary: &str,
    secondary: &str,
    name: &Result<String, Icao9303Error>,
    faults: &mut Faults,
) {
    let variants = mode.mrz.name_variants(primary, secondary);
    let product = spellings(primary, secondary);
    let fault = match (name, &variants) {
        (Ok(_), Ok(_)) if product > Icao9303::MAX_VARIANTS => Some("more variants than the bound"),
        (Ok(_), Ok(variants)) if !variants.windows(2).all(|pair| pair[0] < pair[1]) => {
            Some("variants out of order")
        }
        (Ok(_), Ok(variants)) if variants.len() > product => Some("more variants than spellings"),
        (Ok(name), Ok(variants)) if product == 1 && variants != &[name.as_str()] => {
            Some("variants of a name that has one spelling")
        }
        (Ok(_), Ok(variants)) => variants
            .iter()
            .find_map(|variant| output_fault(variant, true))
            .or_else(|| {
                // The setting that picks one spelling picks one of these.
                let missing = ALTERNATIVES.iter().any(|alternative| {
                    let chosen = mode.mrz.with_alternative(*alternative);
                    let name = chosen.name(primary, secondary).unwrap_or_default();
                    !variants.contains(&name)
                });
                missing.then_some("no variant for the name of an alternative")
            }),
        (Ok(_), Err(Icao9303Error::TooManyVariants)) if product > Icao9303::MAX_VARIANTS => None,
        // The error of `name`, also for a name with too many spellings.
        (Err(error), Err(other)) if other == error => None,
        _ => Some("another result than name has"),
    };
    faults.check(fault.is_none(), || {
        let fault = fault.unwrap_or_default();
        format!(
            "{mode} name_variants({primary:?}, {secondary:?}): {variants:?} has {fault}, and \
             name gives {name:?}"
        )
    });
}

/// Checks that `name`, `write_name`, and `name_variants` agree with
/// `outcome`, which `identifier` returned for `text`, when `text` is either
/// identifier of a name and the other one is empty.
fn check_identifier(mode: &Mode, text: &str, outcome: &Outcome, faults: &mut Faults) {
    let as_primary = outcome.clone().map_err(Icao9303Error::Primary);
    let as_secondary = outcome.clone().map_err(Icao9303Error::Secondary);
    let (primary, secondary) = (mode.mrz.name(text, ""), mode.mrz.name("", text));
    faults.check(primary == as_primary && secondary == as_secondary, || {
        format!(
            "{mode} {text:?}: identifier gives {outcome:?}, and name {primary:?} and {secondary:?}"
        )
    });
    check_written(mode, text, "", &as_primary, faults);
    check_variants(mode, text, "", &as_primary, faults);
}

/// Converts a whole name with every method, checks that they agree, and
/// returns what `name` does.
///
/// `name` is the two identifiers with `<<` between them when both are
/// written, and its error is the one of the first identifier that has one,
/// with the place in that identifier.
fn check_name(
    mode: &Mode,
    primary: &str,
    secondary: &str,
    faults: &mut Faults,
) -> Result<String, Icao9303Error> {
    let name = mode.mrz.name(primary, secondary);
    let identifiers = [primary, secondary].map(|text| {
        let outcome = mode.mrz.identifier(text);
        if let (true, Err(error)) = (mode.is_lenient(), &outcome) {
            let strict = mode
                .mrz
                .with_strictness(Strictness::Strict)
                .identifier(text);
            check_lenient_error(mode, text, &strict, error, faults);
        }
        outcome
    });
    let [first, second] = identifiers;
    let expected = match (first, second) {
        (Err(unmapped), _) => Err(Icao9303Error::Primary(unmapped)),
        (Ok(_), Err(unmapped)) => Err(Icao9303Error::Secondary(unmapped)),
        (Ok(first), Ok(second)) if first.is_empty() || second.is_empty() => Ok(first + &second),
        (Ok(first), Ok(second)) => Ok(format!("{first}<<{second}")),
    };
    faults.check(name == expected, || {
        format!(
            "{mode} name({primary:?}, {secondary:?}): {name:?}, and the identifiers give \
             {expected:?}"
        )
    });
    let fault = match &name {
        Ok(output) => output_fault(output, true),
        Err(Icao9303Error::Primary(unmapped)) if points_at(unmapped, primary) => None,
        Err(Icao9303Error::Secondary(unmapped)) if points_at(unmapped, secondary) => None,
        Err(_) => Some("an error that does not point at its character"),
    };
    faults.check(fault.is_none(), || {
        format!(
            "{mode} name({primary:?}, {secondary:?}): {name:?} has {}",
            fault.unwrap_or_default()
        )
    });
    check_written(mode, primary, secondary, &name, faults);
    check_variants(mode, primary, secondary, &name, faults);
    name
}

/// The capitals of the ASCII letters of `text`.
fn capitals(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_uppercase())
        .collect()
}

/// A letter of `data/icao-9303.tsv`, which holds the rows of both tables.
struct Letter {
    capital: char,
    /// The capital as a base letter and a combining mark.
    decomposed: Option<String>,
}

impl Letter {
    /// The letter in each form that a name can hold it in: the capital, the
    /// small letter, the capitals of the small letter (`SS` for `ß`), and
    /// the decomposed letter in both cases.
    fn forms(&self) -> Vec<String> {
        let small: String = self.capital.to_lowercase().collect();
        let mut forms = vec![self.capital.to_string(), small.to_uppercase(), small];
        if let Some(decomposed) = &self.decomposed {
            forms.push(decomposed.clone());
            forms.push(decomposed.to_lowercase());
        }
        forms
    }
}

fn table_letters() -> Vec<Letter> {
    include_str!("data/icao-9303.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            let scalar = |code: &str| char::from_u32(u32::from_str_radix(code, 16).unwrap());
            let decomposed: String = columns[4].split_whitespace().filter_map(scalar).collect();
            Letter {
                capital: scalar(columns[1]).unwrap(),
                decomposed: (!decomposed.is_empty()).then_some(decomposed),
            }
        })
        .collect()
}

/// `text` with each letter of the tables as a base letter and a combining
/// mark, where Unicode decomposes it so.
fn decomposed(text: &str) -> String {
    static PARTS: OnceLock<BTreeMap<char, String>> = OnceLock::new();
    let parts = PARTS.get_or_init(|| {
        let mut parts = BTreeMap::new();
        for letter in table_letters() {
            let Some(decomposed) = letter.decomposed else {
                continue;
            };
            let mut small = letter.capital.to_lowercase();
            if let (Some(small), None) = (small.next(), small.next()) {
                parts.insert(small, decomposed.to_lowercase());
            }
            parts.insert(letter.capital, decomposed);
        }
        parts
    });
    let mut output = String::new();
    for scalar in text.chars() {
        match parts.get(&scalar) {
            Some(decomposed) => output.push_str(decomposed),
            None => output.push(scalar),
        }
    }
    output
}

/// The characters that end a part of a name, in both strictnesses: every
/// space and dash of Unicode (the general categories Zs, Zl, Zp, and Pd),
/// the controls that break a line, the minus sign, the commas, and the
/// middle dot of katakana.
fn separators() -> Vec<char> {
    #[rustfmt::skip]
    let spans = [
        // Tab to carriage return, space, comma and hyphen, next line.
        (0x09, 0x0D), (0x20, 0x20), (0x2C, 0x2D), (0x85, 0x85), (0xA0, 0xA0),
        // The Armenian hyphen, the maqaf, and the Arabic comma.
        (0x58A, 0x58A), (0x5BE, 0x5BE), (0x60C, 0x60C),
        (0x1400, 0x1400), (0x1680, 0x1680), (0x1806, 0x1806),
        // The spaces and dashes of typography, and the minus sign.
        (0x2000, 0x200A), (0x2010, 0x2015), (0x2028, 0x2029), (0x202F, 0x202F),
        (0x205F, 0x205F), (0x2212, 0x2212),
        (0x2E17, 0x2E17), (0x2E1A, 0x2E1A), (0x2E3A, 0x2E3B), (0x2E40, 0x2E40), (0x2E5D, 0x2E5D),
        // The ideographic space and comma, the wave dashes, and the double
        // hyphen and the middle dot of katakana.
        (0x3000, 0x3001), (0x301C, 0x301C), (0x3030, 0x3030), (0x30A0, 0x30A0), (0x30FB, 0x30FB),
        // The small and the full-width forms.
        (0xFE31, 0xFE32), (0xFE50, 0xFE51), (0xFE58, 0xFE58), (0xFE63, 0xFE63),
        (0xFF0C, 0xFF0D), (0xFF64, 0xFF65),
        (0x10D6E, 0x10D6E), (0x10EAD, 0x10EAD),
    ];
    let separators: Vec<char> = spans
        .into_iter()
        .flat_map(|(first, last)| (first..=last).filter_map(char::from_u32))
        .collect();
    assert_eq!(separators.len(), 62);
    separators
}

/// The punctuation that is left out of a name: the seven apostrophes, and
/// the other punctuation that the documentation lists.
const OMITTED: &str = "'`\u{B4}\u{2BB}\u{2BC}\u{2018}\u{2019}\
    !\"#%&()*./:;?@[\\]_{}\
    \u{A1}\u{AB}\u{B7}\u{BB}\u{BF}\u{201A}\u{201C}\u{201D}\u{201E}\u{2026}\u{2039}\u{203A}";

/// Characters that are neither letters nor marks and have no rule. A strict
/// conversion rejects each, and a lenient one leaves it out. They are
/// controls, symbols, and digits; invisible and bidirectional formatting
/// characters; noncharacters and private-use characters; an emoji; and
/// characters that look like a separator or an apostrophe and are not on
/// the lists: the Mongolian vowel separator, the zero-width space, the
/// hyphenation point, the full-width apostrophe, and the prime.
const WITHOUT_A_RULE: &str = "\0\u{1}\u{1B}\u{7F}>+=$|~^09\
    \u{AD}\u{200B}\u{200C}\u{200D}\u{200E}\u{200F}\u{2060}\u{FEFF}\
    \u{202A}\u{202B}\u{202C}\u{202D}\u{202E}\u{2066}\u{2067}\u{2068}\u{2069}\
    \u{FFFD}\u{FDD0}\u{FFFE}\u{FFFF}\u{1FFFF}\u{10FFFF}\u{E000}\u{F8FF}\u{F0000}\u{100000}\
    \u{1F600}\u{180E}\u{2027}\u{FF07}\u{2032}";

/// A letter that no table of this crate spells, in any build: a Han
/// ideograph that AnyAscii does not have. A lenient conversion fails at it.
const UNSPELLED: char = '\u{9FB3}';

/// Characters that can stand between two letters of a name: every kind of
/// separator, apostrophe, and punctuation that has a rule, and characters
/// that have none.
const BETWEEN: [char; 44] = [
    // Separators.
    ' ', '\t', '\n', '\u{A0}', '\u{3000}', '-', '\u{2010}', '\u{2013}', '\u{2212}', ',',
    // The apostrophes.
    '\'', '`', '\u{B4}', '\u{2BB}', '\u{2BC}', '\u{2018}', '\u{2019}',
    // Other punctuation.
    '.', '"', '(', '/', '_', '\u{AB}', '\u{B7}', '\u{2026}',
    // Without a rule: a digit, symbols, controls, invisible characters, a
    // noncharacter, and a private-use character.
    '1', '<', '+', '\0', '\u{85}', '\u{AD}', '\u{200D}', '\u{200E}', '\u{202E}', '\u{2028}',
    '\u{FFFF}', '\u{E000}',
    // A combining mark, the soft sign, and letters: of the tables, outside
    // them, and of a script without capitals.
    '\u{301}', 'ь', 'x', 'н', 'ұ', '王', 'ა',
];

/// Names, and strings that are no names. [`names`] pairs them up.
fn corpus() -> Vec<String> {
    #[rustfmt::skip]
    let mut corpus: Vec<String> = [
        // Latin letters of table A.
        "Eriksson", "Anna Maria", "Müller-Lüdenscheidt", "Jürgen Äneas", "Peña Güell", "Íñigo",
        "Åkesson", "Björn Östen", "D’Artagnan", "Marie-Élise", "O'Connor Jr.", "van der Berg",
        "Łukasz Żółkiewski", "Jiří Dvořák", "Þórður Æsa Guðrún", "Søren Kierkegård",
        "Œuvre Noël", "Ĳsbrand", "İbrahim Çağlayan", "IŞIK ışık", "Weiß WEIẞ", "Ștefan Țiriac",
        "Ştefan Ţiriac", "Smith (Jones)", "St. John", "J.R.R. Tolkien", "Col·lectiu",
        "Ľubomír Šťastný", "Đorđe Ćirić", "Ŝanĝo Ĉiuĵaŭde", "Ħaż-Żebbuġ", "ANNA, MARIA",
        "smith",
        // Decomposed letters.
        "Mu\u{308}ller", "Begon\u{303}a Nu\u{301}n\u{303}ez",
        "A\u{30a}sa Sjo\u{308}stro\u{308}m", "I\u{307}brahim C\u{327}ag\u{306}layan",
        "И\u{306}осип", "і\u{308}жак", "Г\u{301}орг\u{301}и", "Быкау\u{306}", "Фе\u{308}дор",
        // Cyrillic letters of table B, by language.
        "Ганна Сяргееўна", "Алёна Кавалёва", "Васіль Быкаў", "Міхась Жыткевіч",
        "Дар'я Шчасная", "Ёрш", "Георги Иванов", "Щерев", "Цветелина Чавдарова", "Димитър",
        "Мария", "МАРИЯ", "Юлия Юлиянова", "Илия Илиев", "Йордан Янев", "Христо Ботев",
        "Жельо Кьосев", "София", "Мария-Луиза", "Иянов", "Майя", "Ѓорѓи Ќосев", "Џамбазов",
        "Христијан Цветковски", "Љубица Жаклина Шаќири", "Ѕвонко Чавдар", "Милош Ђорђевић",
        "Гордана Живковић", "Љиљана Његош", "Џајић Хаџић Цветковић", "Чедомир Шабан",
        "Београд", "Згурський", "Розгон ЗГОРАНИ", "Наталія Згурська", "Яременко", "Юлія",
        "Їжакевич Йосип", "Мар'яна", "Мар’яна", "Марʼяна", "Мар`яна", "Дем'ян Лук'яненко",
        "В'ячеслав", "Єнакієве", "Гаєвич", "Нечуй-Левицький", "Олена-Яна Євгенія", "Ґалаґан",
        "Запоріжжя", "Подъячев", "Фёдор Щукин", "Юлия Цой", "Наталья Хрущёва",
        "Эльвира Крылова", "Игорь Татьяна", "Иван «Ваня»",
        // Letters that the tables do not have.
        "Nguyễn Văn An", "Hồ Chí Minh", "Mª José", "Назарбаев Нұрсұлтан Әбішұлы", "Гауһар",
        "Παπαδόπουλος Ευάγγελος", "ΘΕΟΔΩΡΟΣ", "王小明", "김정은", "राम कुमार", "محمد عبد الله",
        "בן־גוריון", "ジョン・スミス", "Ито 博文", "Lǚ", "Lu\u{308}\u{30C}", "ǻ ǿ",
        "ſ ŉ \u{212A} \u{212B} ﬁ Ⅷ", "John Ⅲ", "\u{3007}", "ʔ",
        // A letter that no build spells, which a lenient conversion fails at.
        "\u{9FB3}", "Wang-2 \u{9FB3} Li", "Nguyễ\u{9FB3}n", "üüüüüüü\u{9FB3}",
        // Separators of other scripts, and what looks like one.
        "Anna\u{30FB}Maria", "Jean\u{FF0D}Pierre", "Anna\u{3001}Maria", "Anna\u{5BE}Maria",
        "Anna\u{FF65}Maria", "Anna;Maria",
        // Nothing, separators, punctuation, and marks.
        "", " ", "   ", "\t\n\r", "-", " - , ", ",", "...", "'", "''", "\"()\"", "’‘`´ʻʼ", "ь",
        "Ь ь", "-Jean-", "\u{301}", "\u{308}\u{301}\u{327}", "e\u{301}\u{308}",
        "u\u{308}\u{308}", "u\u{301}\u{308}", "ü\u{308}", "\u{308}u", "A\u{30A}\u{30A}",
        "o\u{302}\u{303}\u{304}\u{306}", "u \u{308}", "u\u{34F}\u{308}", "ı\u{307}",
        // The five letters, alone and together.
        "ÅÅ", "Ää", "ÑXX", "ÄÅÑÖÜ", "äåñöü", "üÜu\u{308}U\u{308}", "ü ü-ü,ü",
        // Two scripts in a word, and letters that look alike.
        "Привет World", "Mаria", "Саша", "Cаша", "АВСЕНКМОРТХУ", "ABCEHKMOPTXY",
        "Müller Мюллер", "Mapія", "aя",
        // Characters without a rule.
        "<", "<<", "A<B", "A<<B", "ANNA<MARIA", "\0", "A\0B", "A\nB", "A\tB", "A\r\nB",
        "A\u{B}B", "A\u{85}B", "A\u{2028}B", "A\u{3000}B", "A\u{A0}B", "１２３", "Anna 2",
        "2 Anna", "John 3rd", "€uro $", "🙂", "A🙂B", "👨\u{200D}👩\u{200D}👧", "🇺🇦", "\u{FFFF}",
        "\u{10FFFF}", "A\u{FDD0}B", "\u{E000}", "A\u{F8FF}B", "\u{100000}",
        "\u{202E}Anna\u{202C}", "\u{200F}", "A\u{2066}B\u{2069}", "A\u{200D}B", "\u{200D}",
        "A\u{200C}B", "\u{FEFF}Anna", "Anna\u{AD}Maria",
        // The soft sign, and Cyrillic letters outside the Slavic alphabets.
        "ьяна", "аьа", "ь-ь", "Һ", "ъ", "Ӏ",
        // The rules of the States at the edges of a word.
        "г", "Гг", "г-г", "г'г", "г\u{301}", "зг", "ЗГ", "Зг", "зГ", "ззг", "згг", "згзг",
        "жзг", "мозг", "зґ", "зг\u{301}", "з\u{301}г", "ия", "ияия", "Ия Ия", "и я", "ий",
    ]
    .into_iter()
    .map(String::from)
    .collect();

    // A letter with many marks, and names of the letter with most spellings,
    // up to the bound of the variants and past it.
    corpus.push(format!("a{}", "\u{301}".repeat(64)));
    corpus.push("\u{300}".repeat(64));
    for count in 1..=8 {
        corpus.push("Ü".repeat(count));
    }
    corpus.push("ö".repeat(10));
    corpus.push("ö".repeat(11));
    corpus.push("Å".repeat(11));

    for between in BETWEEN {
        // A Ukrainian letter that is spelled otherwise at the start of a word.
        for letter in ['Є', 'ї', 'Й', 'ю', 'Я'] {
            corpus.push(format!("Мар{between}{letter}на"));
        }
        // Bulgarian `ия`, which is spelled otherwise at the end of a name.
        corpus.push(format!("Мария{between}"));
        corpus.push(format!("Мария{between}н"));
        // Ukrainian `зг` and Serbian `г`.
        corpus.push(format!("з{between}г"));
        corpus.push(format!("а{between}г{between}"));
    }
    corpus
}

/// The names that the tests convert: each string of the corpus as the
/// primary identifier, as the secondary one, and with another string of the
/// corpus.
fn names() -> Vec<(String, String)> {
    let corpus = corpus();
    let mut names = Vec::new();
    for (index, text) in corpus.iter().enumerate() {
        let other = &corpus[(index * 7 + 3) % corpus.len()];
        names.push((text.clone(), String::new()));
        names.push((String::new(), text.clone()));
        names.push((text.clone(), other.clone()));
    }
    names
}

/// FNV-1a, 64 bits.
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The places that a character is converted in, besides on its own, as what
/// stands before it and after it. They are the neighbours that a rule looks
/// at: a Latin and a Cyrillic letter in front, which a combining mark joins
/// and after which no Ukrainian word starts; `З`, which Ukraine reads
/// together with `г`; `ия`, which Bulgaria spells by what follows; and `я`
/// behind, which Ukrainian spells by what stands in front.
const PLACES: [(&str, &str); 5] = [("A", ""), ("А", ""), ("З", ""), ("ия", ""), ("", "я")];

/// How an outcome is written in the record of a mode.
fn field(outcome: &Outcome) -> String {
    match outcome {
        Ok(output) => output.clone(),
        Err(unmapped) => format!("!{}", unmapped.byte_offset),
    }
}

/// Converts the characters of the block at `start` in the modes of a
/// language. Returns the record of each mode, which [`scan`] makes a digest
/// of, and the faults.
///
/// Most of the code space is in no table: an error when strict, and nothing
/// when lenient. Such a character has no line in a record. In the manner of
/// `tests/snapshot.rs`, how much the scan does with a block depends on what
/// the block holds:
///
/// 1. Each character is converted in the four modes of the first
///    alternative. When none of them writes anything for any character, the
///    block is done: an unassigned plane, a private-use area, a block of
///    symbols. The other two alternatives, which are there for five
///    letters, are not tried on it.
/// 2. Otherwise each character is converted in all twelve modes, and
///    [`convert_in_every_mode`] checks them against each other. A letter
///    outside the tables, which only a lenient conversion writes, has a
///    line in the lenient records. It must have the ordinary spelling of
///    the locale, and `write_name` must write it too: that method hands the
///    letter to the converter of the locale in another way than the others
///    do. A letter that the build cannot spell is a lenient error, with a
///    line as well, and every method must report it.
/// 3. When a strict conversion writes some character, the tables or the
///    rules for punctuation reach the block. Each of its characters then
///    has a line in every record, with the output in every one of
///    [`PLACES`], and every method is checked in all twelve modes for what
///    is not a letter outside the tables.
fn scan_block(language: &'static str, start: u32) -> (Vec<String>, Faults) {
    /// The places in the order of [`Mode::of`] of the first strict mode and
    /// of the lenient mode with the same settings.
    const STRICT: usize = 0;
    const LENIENT: usize = 3;
    let modes = Mode::of(language);
    let mut records = vec![String::new(); modes.len()];
    let mut faults = Faults::default();
    let block: Vec<String> = (start..start + BLOCK)
        .filter_map(char::from_u32)
        .map(String::from)
        .collect();

    let firsts: Vec<&Mode> = modes
        .iter()
        .filter(|mode| mode.alternative == Alternative::First)
        .collect();
    let unwritten = |text: &String| {
        firsts
            .iter()
            .all(|mode| is_unwritten(mode, text, &mode.mrz.identifier(text)))
    };
    if block.iter().all(unwritten) {
        return (records, faults);
    }

    let alone: Vec<Vec<Outcome>> = block
        .iter()
        .map(|text| convert_in_every_mode(&modes, text, &mut faults))
        .collect();
    let reached = alone.iter().any(|outcomes| outcomes[STRICT].is_ok());
    for (text, alone) in block.iter().zip(&alone) {
        let places: Vec<Vec<Outcome>> = PLACES
            .iter()
            .filter(|_| reached)
            .map(|(before, after)| {
                let placed = format!("{before}{text}{after}");
                convert_in_every_mode(&modes, &placed, &mut faults)
            })
            .collect();
        let lenient = &modes[LENIENT];
        let outside_the_tables = match (&alone[STRICT], &alone[LENIENT]) {
            (Err(_), Ok(output)) if !output.is_empty() => {
                // Written as the converter of the locale spells it.
                let ordinary = lenient
                    .ordinary
                    .map(|ordinary| ordinary.transliterate(text));
                let expected = ordinary.as_deref().map(capitals);
                faults.check(Some(output) == expected.as_ref(), || {
                    format!(
                        "{language} {text:?}: {output:?} when lenient, and the ordinary \
                         spelling is {expected:?}"
                    )
                });
                check_written(lenient, text, "", &Ok(output.clone()), &mut faults);
                true
            }
            // A letter that this build cannot spell: the same error from
            // every method.
            (Err(_), Err(_)) => {
                check_identifier(lenient, text, &alone[LENIENT], &mut faults);
                true
            }
            _ => false,
        };
        for (index, mode) in modes.iter().enumerate() {
            let outcome = &alone[index];
            if !reached && is_unwritten(mode, text, outcome) {
                continue;
            }
            if reached && !outside_the_tables {
                check_identifier(mode, text, outcome, &mut faults);
            }
            let record = &mut records[index];
            let scalar = text.chars().next().map_or(0, u32::from);
            write!(record, "{scalar:04X}\t{}", field(outcome)).unwrap();
            for place in &places {
                write!(record, "\t{}", field(&place[index])).unwrap();
            }
            record.push('\n');
        }
    }
    (records, faults)
}

/// What [`scan`] found.
#[derive(Default)]
struct Scan {
    /// The name of each mode and the digest of its record, in the order of
    /// [`Mode::all`].
    digests: Vec<(String, u64)>,
    faults: Faults,
}

/// Converts every Unicode character in every mode, once for all the tests
/// that need it.
fn scan() -> &'static Scan {
    static SCAN: OnceLock<Scan> = OnceLock::new();
    SCAN.get_or_init(|| {
        let blocks = blocks();
        let tasks: Vec<(&str, u32)> = LANGUAGES
            .iter()
            .flat_map(|language| blocks.iter().map(|start| (*language, *start)))
            .collect();
        let scanned = in_parallel(&tasks, |(language, start)| scan_block(language, *start));
        let mut scan = Scan::default();
        for (language, scanned) in LANGUAGES.iter().zip(scanned.chunks(blocks.len())) {
            let modes = Mode::of(language);
            let mut records = vec![String::new(); modes.len()];
            for (block, _) in scanned {
                for (record, part) in records.iter_mut().zip(block) {
                    record.push_str(part);
                }
            }
            for (mode, record) in modes.iter().zip(records) {
                if let Some(directory) = std::env::var_os("DUMP_OUTPUT") {
                    let name = format!("icao-{}.txt", mode.to_string().replace('/', "-"));
                    std::fs::write(std::path::Path::new(&directory).join(name), &record).unwrap();
                }
                scan.digests.push((mode.to_string(), digest(&record)));
            }
        }
        for (_, faults) in scanned {
            scan.faults.merge(faults);
        }
        scan
    })
}

/// A converter for a locale name, with the other settings at their default.
fn converter(language: &str) -> Icao9303 {
    Icao9303::new(language).unwrap()
}

fn lenient(language: &str) -> Icao9303 {
    converter(language).with_strictness(Strictness::Lenient)
}

fn national(language: &str) -> Icao9303 {
    converter(language).with_practice(Practice::National)
}

/// The error for `character` at `byte_offset`.
fn unmapped(character: char, byte_offset: usize) -> UnmappedCharacter {
    UnmappedCharacter {
        character,
        byte_offset,
    }
}

/// Every spelling of a name of ASCII letters, spaces, and the five letters,
/// by the rows of table A: an independent count for `name_variants`.
fn every_spelling(primary: &str, secondary: &str) -> Vec<String> {
    let identifier = |text: &str| -> BTreeSet<String> {
        let mut spellings = vec![String::new()];
        for letter in text.chars() {
            let rows: &[&str] = match letter.to_lowercase().next().unwrap() {
                'ä' => &["AE", "A"],
                'å' => &["AA", "A"],
                'ñ' => &["N", "NXX"],
                'ö' => &["OE", "O"],
                'ü' => &["UE", "UXX", "U"],
                _ => &[""],
            };
            let plain = &letter.to_ascii_uppercase().to_string();
            spellings = spellings
                .iter()
                .flat_map(|spelling| {
                    rows.iter().map(move |row| {
                        let row = if row.is_empty() { plain } else { *row };
                        format!("{spelling}{row}")
                    })
                })
                .collect();
        }
        spellings
            .iter()
            .map(|spelling| spelling.split_whitespace().collect::<Vec<_>>().join("<"))
            .collect()
    };
    let mut names = BTreeSet::new();
    for first in identifier(primary) {
        for second in identifier(secondary) {
            let both = !first.is_empty() && !second.is_empty();
            names.insert(format!("{first}{}{second}", if both { "<<" } else { "" }));
        }
    }
    names.into_iter().collect()
}

/// A sink that takes `room` bytes and refuses the write that would exceed
/// them.
struct Limited {
    text: String,
    room: usize,
}

impl Write for Limited {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if self.text.len() + text.len() > self.room {
            return Err(fmt::Error);
        }
        self.text.push_str(text);
        Ok(())
    }
}

/// The Ukrainian letters that are spelled otherwise at the start of a word:
/// the letter, its spelling there, and its spelling elsewhere.
const AT_THE_START: [(&str, &str, &str); 7] = [
    ("Є", "YE", "IE"),
    ("Ї", "YI", "I"),
    ("Й", "Y", "I"),
    ("Ю", "YU", "IU"),
    ("Я", "YA", "IA"),
    ("І\u{308}", "YI", "I"),
    ("И\u{306}", "Y", "I"),
];

/// Converts `Мар` and `на` around each Ukrainian letter of [`AT_THE_START`]
/// in both cases, with `between` in front of the letter, in the lenient
/// converters of both practices, and in the strict ones if `strict_too`.
/// Checks that the letter is the first of a name component (`starts`) or is
/// not, and that `filler` stands where `between` did.
fn check_ukrainian_start(between: &str, filler: &str, starts: bool, strict_too: bool) {
    for mode in Mode::of("uk") {
        if !mode.is_lenient() && !strict_too {
            continue;
        }
        for (letter, at_start, elsewhere) in AT_THE_START {
            for letter in [letter.to_string(), letter.to_lowercase()] {
                let text = format!("Мар{between}{letter}на");
                let spelling = if starts { at_start } else { elsewhere };
                assert_eq!(
                    mode.mrz.identifier(&text),
                    Ok(format!("MAR{filler}{spelling}NA")),
                    "{mode} {text:?}"
                );
            }
        }
    }
}

// Every combination of the settings.

/// Guards what every mode promises for every Unicode character on its own,
/// and next to the letters of [`PLACES`] where the tables reach: the output
/// holds `A` to `Z` and `<` in the right places, an error names the
/// character and its place, a lenient conversion agrees with the strict one
/// where that succeeds and fails only at a letter that the build cannot
/// spell, the alternative and the practice change only what they are for, a
/// lenient spelling is the ordinary one in capitals, and all the methods
/// agree.
#[test]
fn every_mode_keeps_its_promises_for_every_character() {
    scan().faults.assert_none();
}

/// Guards the spelling of every character in every mode against a change
/// that nobody decided: the digests of the scan are those of
/// `data/icao-digests.tsv`.
#[test]
fn the_output_of_every_mode_is_the_recorded_one() {
    let mut current = String::from(
        "# A digest of the output of Icao9303 for every character, for each combination of\n\
         # its settings: language/practice/strictness/alternative. tests/icao_modes.rs\n\
         # explains how to update it.\n\
         # A strict conversion has the same output in every build. A lenient one depends on\n\
         # the Cargo features: its lines are those of a build with every script and locale\n\
         # table, as the default features give, and no other build compares them.\n",
    );
    for (mode, digest) in &scan().digests {
        writeln!(current, "{mode}\t{digest:016x}").unwrap();
    }
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() && EVERY_TABLE {
        std::fs::write(DIGESTS, &current).unwrap();
        return;
    }
    let recorded = std::fs::read_to_string(DIGESTS).unwrap();
    let compared = |line: &&str| EVERY_TABLE || !line.contains("/lenient/");
    let now: Vec<&str> = current.lines().filter(compared).collect();
    let before: Vec<&str> = recorded.lines().filter(compared).collect();
    let changed: Vec<_> = now
        .iter()
        .zip(before.iter().chain(std::iter::repeat(&"")))
        .filter(|(now, before)| now != before)
        .map(|(now, _)| now)
        .collect();
    assert!(
        changed.is_empty() && now.len() == before.len(),
        "the output changed for {changed:?}. If that is intended, list the change in \
         CHANGELOG.md and run `UPDATE_SNAPSHOT=1 cargo test --test icao_modes` with the \
         default features."
    );
}

/// Guards the same promises as the scan of every character, for whole
/// names: every string of the corpus as either identifier and next to
/// another one, in every mode and with every method. `name` is the two
/// identifiers with `<<` between them, `write_name` writes the same or
/// nothing, and `name_variants` holds the name of each alternative or has
/// the error of `name`.
#[test]
fn every_mode_keeps_its_promises_for_names() {
    let names = names();
    assert!(names.len() > 1000, "{}", names.len());
    in_every_language(|modes, faults| {
        let language = modes[0].language;
        for (primary, secondary) in &names {
            let outcomes: Vec<_> = modes
                .iter()
                .map(|mode| check_name(mode, primary, secondary, faults))
                .collect();
            check_relations(
                modes,
                &outcomes,
                spellings(primary, secondary) > 1,
                practice_can_matter(language, primary) || practice_can_matter(language, secondary),
                faults,
                || format!("name({primary:?}, {secondary:?})"),
            );
        }
    })
    .assert_none();
}

/// Guards the promise that the tables are in every build and that a locale
/// name only selects the language: a spelled-out locale converts as its
/// language does, and a locale without exceptions as the default converter
/// does. The letters outside the tables are compared when strict, where
/// they are errors, and for the names that select the same locale table.
#[test]
fn a_locale_name_converts_as_its_language_does() {
    /// A language of [`LANGUAGES`], and locale names that have its rules.
    /// The names of the last column also spell the letters outside the
    /// tables as the language does.
    const NAMES: [(&str, &[&str], &[&str]); 6] = [
        (
            "C",
            &["ru", "ru_UA", "de_DE", "kk", "tr_TR", "el"],
            &["C", "POSIX", "und"],
        ),
        ("be", &["be_BY@latin"], &["be", "be_BY"]),
        ("bg", &[], &["bg", "bg_BG"]),
        ("mk", &[], &["mk", "mk_MK"]),
        (
            "sr",
            &["sr_RS@latin", "sr_RS.UTF-8@latin"],
            &["sr", "sr_RS", "sr-ME"],
        ),
        ("uk", &[], &["uk", "uk_UA", "uk-UA", "UK-ua", "uk_UA.UTF-8"]),
    ];
    // The blocks of the Latin, Greek, and Cyrillic letters and of the
    // punctuation, and every name of the corpus.
    let mut texts: Vec<String> = ('\0'..'\u{530}')
        .chain('\u{1E00}'..'\u{2070}')
        .flat_map(|scalar| [scalar.to_string(), format!("А{scalar}я")])
        .collect();
    texts.extend(corpus());
    in_every_language(|modes, faults| {
        let language = modes[0].language;
        let (_, same_tables, same_spellings) =
            NAMES.iter().find(|(base, ..)| *base == language).unwrap();
        for (names, everywhere) in [(same_tables, false), (same_spellings, true)] {
            for name in names.iter() {
                let named: Vec<Mode> = modes
                    .iter()
                    .map(|mode| Mode::new(name, mode.practice, mode.strictness, mode.alternative))
                    .collect();
                for text in &texts {
                    for (mode, named) in modes.iter().zip(&named) {
                        let expected = mode.mrz.identifier(text);
                        let outcome = named.mrz.identifier(text);
                        // A letter outside the tables has the spelling of
                        // the locale, which is another one for `el`.
                        let table_letters = modes[0].mrz.identifier(text).is_ok();
                        // It is an error where the build lacks the rules.
                        let holds = if everywhere || table_letters || !mode.is_lenient() {
                            outcome == expected
                        } else {
                            match &outcome {
                                Ok(output) => output_fault(output, false).is_none(),
                                Err(unmapped) => points_at(unmapped, text),
                            }
                        };
                        faults.check(holds, || {
                            format!("{name} {text:?}: {outcome:?}, and {mode} gives {expected:?}")
                        });
                    }
                }
            }
        }
    })
    .assert_none();
}

// The settings are independent.

/// Guards the builder: the three calls can come in any order, a later call
/// of the same kind replaces the earlier one, and a call returns a new
/// converter without changing the one it was called on.
#[test]
fn the_builder_calls_commute_and_the_last_one_wins() {
    let samples = ["Müller Peña", "Мария Згурський Гордана", "Nguyễn 2", "Ü"];
    for language in LANGUAGES {
        let base = Mode::new(
            language,
            Practice::Standard,
            Strictness::Strict,
            Alternative::First,
        )
        .mrz;
        for mode in Mode::of(language) {
            let (a, p, s) = (mode.alternative, mode.practice, mode.strictness);
            let orders = [
                base.with_alternative(a).with_practice(p).with_strictness(s),
                base.with_alternative(a).with_strictness(s).with_practice(p),
                base.with_practice(p).with_alternative(a).with_strictness(s),
                base.with_practice(p).with_strictness(s).with_alternative(a),
                base.with_strictness(s).with_alternative(a).with_practice(p),
                base.with_strictness(s).with_practice(p).with_alternative(a),
                // Each setting twice: the later call counts.
                base.with_alternative(Alternative::Escaped)
                    .with_practice(Practice::National)
                    .with_strictness(Strictness::Lenient)
                    .with_alternative(Alternative::Plain)
                    .with_strictness(s)
                    .with_alternative(a)
                    .with_practice(p),
            ];
            for built in orders {
                assert_eq!(format!("{built:?}"), format!("{:?}", mode.mrz), "{mode}");
                for sample in samples {
                    assert_eq!(
                        built.name(sample, sample),
                        mode.mrz.name(sample, sample),
                        "{mode}"
                    );
                    assert_eq!(
                        built.name_variants(sample, ""),
                        mode.mrz.name_variants(sample, ""),
                        "{mode}"
                    );
                }
            }
        }
        // The converter that the calls were made on is as it was.
        assert_eq!(base.identifier("Ü 2"), Err(unmapped('2', 3)), "{language}");
        assert_eq!(base.identifier("Ü").unwrap(), "UE", "{language}");
    }
}

/// Guards the setting that `name_variants` ignores: it returns the same
/// variants for each alternative, in every language, practice, and
/// strictness.
#[test]
fn the_variants_do_not_depend_on_the_alternative() {
    let names = names();
    in_every_language(|modes, faults| {
        for (primary, secondary) in &names {
            for (index, mode) in modes.iter().enumerate() {
                let first = modes[index - index % 3]
                    .mrz
                    .name_variants(primary, secondary);
                let variants = mode.mrz.name_variants(primary, secondary);
                faults.check(variants == first, || {
                    format!("{mode} name_variants({primary:?}, {secondary:?})")
                });
            }
        }
    })
    .assert_none();
}

/// Guards what the documentation of `Practice` lists: each letter that a
/// State spells otherwise is spelled otherwise, so that
/// [`practice_can_matter`] is not a rule that nothing ever meets.
#[test]
fn the_practice_changes_the_letters_that_it_is_for() {
    for (language, text, standard, state) in [
        ("bg", "Й", "I", "Y"),
        ("bg", "х", "KH", "H"),
        ("bg", "Ъ", "IE", "A"),
        ("bg", "ю", "IU", "YU"),
        ("bg", "Я", "IA", "YA"),
        ("bg", "ия", "IIA", "IA"),
        ("bg", "и\u{306}", "I", "Y"),
        ("sr", "Г", "H", "G"),
        ("sr", "г", "H", "G"),
        ("uk", "зг", "ZH", "ZGH"),
    ] {
        for strictness in STRICTNESSES {
            let table = converter(language).with_strictness(strictness);
            assert_eq!(
                table.identifier(text).unwrap(),
                standard,
                "{language} {text}"
            );
            let own = table.with_practice(Practice::National);
            assert_eq!(own.identifier(text).unwrap(), state, "{language} {text}");
            // A language without a rule for these letters writes them by the
            // tables in both practices.
            let others = LANGUAGES
                .iter()
                .filter(|other| !practice_can_matter(other, text));
            for other in others {
                let mode = |practice| {
                    Mode::new(other, practice, strictness, Alternative::First)
                        .mrz
                        .identifier(text)
                };
                assert_eq!(
                    mode(Practice::National),
                    mode(Practice::Standard),
                    "{other} {text}"
                );
            }
        }
    }
}

/// Guards the two traits that callers rely on: a converter is `Copy`, so a
/// builder call does not consume it, and can be shared between threads.
/// The default one is strict, writes the tables without the rule of a State
/// and without the exceptions of a language, and picks the first spelling.
#[test]
fn the_default_converter_is_copy_strict_standard_first_and_neutral() {
    fn copied<T: Copy + Send + Sync + 'static>(value: T) -> (T, T) {
        (value, value)
    }
    let default = Icao9303::default();
    let (one, other) = copied(default);
    assert_eq!(one.identifier("Ü"), other.identifier("Ü"));

    assert_eq!(Alternative::default(), Alternative::First);
    assert_eq!(Practice::default(), Practice::Standard);
    assert_eq!(Strictness::default(), Strictness::Strict);
    let explicit = default
        .with_alternative(Alternative::First)
        .with_practice(Practice::Standard)
        .with_strictness(Strictness::Strict);
    assert_eq!(format!("{explicit:?}"), format!("{default:?}"));

    // Strict, first, and without the exceptions of a language.
    assert_eq!(default.identifier("Anna 2"), Err(unmapped('2', 5)));
    assert_eq!(default.identifier("ÄÅÑÖÜ").unwrap(), "AEAANOEUE");
    assert_eq!(
        default.identifier("Гуляй Жижић Ёлкін Щ Ќ Юрій").unwrap(),
        "GULIAI<ZHIZHIC<ELKIN<SHCH<K<IURII"
    );

    // It converts every character as the converter of the locale `C` does,
    // in both strictnesses, though the two are not built the same way.
    let named = converter("C");
    for_every_character(|scalar, text, faults| {
        for strictness in STRICTNESSES {
            let expected = named.with_strictness(strictness).identifier(text);
            let outcome = default.with_strictness(strictness).identifier(text);
            faults.check(outcome == expected, || {
                format!("{scalar:?} {strictness:?}: {outcome:?}, and {expected:?} for C")
            });
        }
    })
    .assert_none();
    for (primary, secondary) in names() {
        for strictness in STRICTNESSES {
            assert_eq!(
                default
                    .with_strictness(strictness)
                    .name(&primary, &secondary),
                named.with_strictness(strictness).name(&primary, &secondary),
                "{primary:?} {secondary:?}"
            );
        }
    }
}

// Case and decomposition.

/// Guards the promise that a letter of the tables reads the same in either
/// case, composed or as a letter and a combining mark: every row of both
/// tables, in every mode, alone and next to Latin and Cyrillic letters, a
/// separator, and an apostrophe.
#[test]
fn a_letter_of_the_tables_reads_the_same_in_every_form() {
    let letters = table_letters();
    assert_eq!(letters.len(), 148);
    let places = [
        ("", ""),
        ("A", ""),
        ("", "a"),
        ("А", ""),
        ("", "а"),
        ("x ", " y"),
        ("о'", "-"),
        ("и", "я"),
    ];
    in_every_language(|modes, faults| {
        for letter in &letters {
            let forms = letter.forms();
            for (before, after) in places {
                for mode in modes {
                    // An error is at the same place for every form.
                    let convert = |form: &str| {
                        let text = format!("{before}{form}{after}");
                        let outcome = mode.mrz.identifier(&text);
                        outcome.map_err(|unmapped| unmapped.byte_offset)
                    };
                    let expected = convert(&forms[0]);
                    for form in &forms[1..] {
                        let outcome = convert(form);
                        faults.check(outcome == expected, || {
                            let capital = &forms[0];
                            format!(
                                "{mode} {before:?} {form:?} {after:?}: {outcome:?}, and \
                                 {expected:?} for {capital:?}"
                            )
                        });
                    }
                }
            }
        }
    })
    .assert_none();
}

/// Guards the same promise for whole names: a name that a strict conversion
/// accepts reads the same in capitals, in small letters, and with its
/// letters decomposed, in every mode. The rules that look at a neighbour,
/// which are the start of a Ukrainian word, Ukrainian `зг`, and Bulgarian
/// `ия`, must not look at its case.
#[test]
fn a_name_of_the_tables_reads_the_same_in_every_form() {
    let names = names();
    in_every_language(|modes, faults| {
        for (primary, secondary) in &names {
            for mode in modes {
                let Ok(expected) = modes[0]
                    .mrz
                    .name(primary, secondary)
                    .and(mode.mrz.name(primary, secondary))
                else {
                    continue;
                };
                let forms: [fn(&str) -> String; 5] = [
                    |text| text.to_uppercase(),
                    |text| text.to_lowercase(),
                    decomposed,
                    |text| decomposed(&text.to_uppercase()),
                    |text| decomposed(&text.to_lowercase()),
                ];
                for form in forms {
                    let (primary, secondary) = (form(primary), form(secondary));
                    let outcome = mode.mrz.name(&primary, &secondary);
                    faults.check(outcome.as_ref() == Ok(&expected), || {
                        format!(
                            "{mode} name({primary:?}, {secondary:?}): {outcome:?}, and \
                             {expected:?} as it was written"
                        )
                    });
                }
            }
        }
    })
    .assert_none();
    // The corpus does have names that a strict conversion accepts.
    let default = Icao9303::default();
    let accepted =
        |(primary, secondary): &&(String, String)| default.name(primary, secondary).is_ok();
    assert!(names.iter().filter(accepted).count() > 500);
}

/// Pins the letters that the mapping of case is known to trip over. Every
/// form of the Turkish `i` is `I`, dotted or not, and every form of the
/// sharp s is `SS`, in every mode.
#[test]
fn the_turkish_i_and_the_sharp_s_read_the_same_in_every_form() {
    for mode in Mode::all() {
        for form in ["I", "i", "İ", "ı", "i\u{307}", "I\u{307}"] {
            assert_eq!(mode.mrz.identifier(form).unwrap(), "I", "{mode} {form:?}");
        }
        for form in ["ß", "ẞ", "SS", "ss", "Ss"] {
            assert_eq!(mode.mrz.identifier(form).unwrap(), "SS", "{mode} {form:?}");
        }
        assert_eq!(
            mode.mrz.name("IŞIK ışık", "DİLEK dilek").unwrap(),
            "ISIK<ISIK<<DILEK<DILEK",
            "{mode}"
        );
        // The dotless `ı` with a dot above is no letter of the table.
        let dotted = mode.mrz.identifier("ı\u{307}");
        if mode.is_lenient() {
            assert_eq!(dotted.unwrap(), "I", "{mode}");
        } else {
            assert_eq!(dotted, Err(unmapped('\u{307}', 2)), "{mode}");
        }
    }
}

/// Pins the characters that Unicode pairs with a letter of the tables, by
/// case or as an equal, and that the tables do not have: the long s, the
/// Kelvin sign, the ångström sign, and `ŉ`. A strict conversion rejects
/// them, though it accepts the letter that they stand for.
#[test]
fn a_character_that_only_unicode_pairs_with_a_table_letter_is_outside_the_tables() {
    for (character, partner, spelling) in [
        // The capital of the long s is `S`.
        ('ſ', "S", "S"),
        // The small letter of the Kelvin sign is `k`.
        ('\u{212A}', "k", "K"),
        // The ångström sign is canonically the letter `Å`.
        ('\u{212B}', "Å", "AA"),
        // The capitals of `ŉ` are an apostrophe and `N`.
        ('ŉ', "ʼN", "N"),
    ] {
        for mode in Mode::all().iter().filter(|mode| !mode.is_lenient()) {
            let text = character.to_string();
            assert_eq!(
                mode.mrz.identifier(&text),
                Err(unmapped(character, 0)),
                "{mode}"
            );
            if mode.alternative != Alternative::Plain {
                assert_eq!(mode.mrz.identifier(partner).unwrap(), spelling, "{mode}");
            }
        }
    }
}

/// Pins what a lenient conversion writes for the same characters. The long
/// s, the Kelvin sign, and `ŉ` come out as their partners do. The ångström
/// sign does not: it is `A` by the ordinary rules, and the letter `Å` that
/// it equals is `AA` by table A.
#[cfg(feature = "all-scripts")]
#[test]
fn lenient_spells_the_angstrom_sign_otherwise_than_the_letter_it_equals() {
    let mrz = Icao9303::default().with_strictness(Strictness::Lenient);
    assert_eq!(mrz.identifier("ſ").unwrap(), "S");
    assert_eq!(mrz.identifier("\u{212A}").unwrap(), "K");
    assert_eq!(mrz.identifier("ŉ").unwrap(), "N");
    assert_eq!(mrz.identifier("\u{212B}ngstr\u{F6}m").unwrap(), "ANGSTROEM");
    assert_eq!(mrz.identifier("\u{C5}ngstr\u{F6}m").unwrap(), "AANGSTROEM");
    // The micro sign is a small letter whose capital is the Greek `Μ`.
    assert_eq!(mrz.identifier("µ").unwrap(), "U");
    assert_eq!(mrz.identifier(&"µ".to_uppercase()).unwrap(), "M");
}

/// Pins a place where canonically equal text converts differently. A
/// letter of table A with a second mark, such as `ǚ` of Pinyin or the
/// Danish `ǿ`, is a letter outside the tables when it is one character, and
/// a lenient conversion gives it the ordinary spelling. Decomposed, it
/// starts with the letter of the table, which keeps its spelling, and the
/// second mark is left out.
#[test]
fn lenient_reads_a_table_letter_with_a_second_mark_by_its_form() {
    let mrz = Icao9303::default().with_strictness(Strictness::Lenient);
    for (composed, decomposed, ordinary, table) in [
        ("Lǚ", "Lu\u{308}\u{30C}", "LU", "LUE"),
        ("Lǖ", "Lu\u{308}\u{304}", "LU", "LUE"),
        ("ǟ", "a\u{308}\u{304}", "A", "AE"),
        ("ȫ", "o\u{308}\u{304}", "O", "OE"),
        ("ǻ", "a\u{30A}\u{301}", "A", "AA"),
        ("ǿ", "ø\u{301}", "O", "OE"),
    ] {
        assert_eq!(mrz.identifier(composed).unwrap(), ordinary, "{composed}");
        assert_eq!(mrz.identifier(decomposed).unwrap(), table, "{composed}");
        // A strict conversion rejects both, at the character that is in no
        // table.
        let strict = Icao9303::default();
        assert!(strict.identifier(composed).is_err(), "{composed}");
        let error = strict.identifier(decomposed).unwrap_err();
        assert_eq!(
            Some(error.character),
            decomposed.chars().last(),
            "{composed}"
        );
    }
    // A Vietnamese letter has no such base, and reads the same in both forms.
    assert_eq!(mrz.identifier("Nguyễn").unwrap(), "NGUYEN");
    assert_eq!(mrz.identifier("Nguye\u{302}\u{303}n").unwrap(), "NGUYEN");
}

/// Pins that a lenient conversion of Greek does not look at case: capitals
/// with and without accents, small letters, and a final sigma written as
/// one inside a word all give the name that the mixed case gives.
#[cfg(feature = "el")]
#[test]
fn lenient_greek_reads_the_same_in_either_case() {
    let unaccented = |text: &str| -> String {
        text.chars()
            .map(|scalar| match scalar {
                'Ά' => 'Α',
                'Έ' => 'Ε',
                'Ή' => 'Η',
                'Ί' => 'Ι',
                'Ό' => 'Ο',
                'Ύ' => 'Υ',
                'Ώ' => 'Ω',
                other => other,
            })
            .collect()
    };
    for language in ["el", "el_GR", "C"] {
        let mrz = lenient(language);
        for (name, by_elot, neutral) in [
            ("Οδυσσέας", "ODYSSEAS", "ODYSSEAS"),
            ("Ευάγγελος", "EVANGELOS", "EYAGGELOS"),
            ("Αχιλλεύς", "ACHILLEFS", "ACHILLEYS"),
            ("Μπάμπης Σοφός", "BAMPIS<SOFOS", "MPAMPIS<SOFOS"),
            ("Παύλος Ξενάκης", "PAVLOS<XENAKIS", "PAYLOS<XENAKIS"),
        ] {
            let expected = if language == "C" { neutral } else { by_elot };
            let capitals = name.to_uppercase();
            let small = name.to_lowercase();
            for form in [
                name,
                &capitals,
                &unaccented(&capitals),
                &small,
                &small.replace('ς', "σ"),
            ] {
                assert_eq!(mrz.identifier(form).unwrap(), expected, "{language} {form}");
            }
        }
    }
}

// Converting an output again.

/// Guards what an output is when it is read as a name again. With each
/// filler as a space, it is a name that converts to itself in every mode,
/// so an output is a fixed point. As it stands, `<` is a symbol for a strict
/// conversion, which rejects the output at its first filler. A lenient
/// conversion reads `<` as the separator that it is: the two identifiers
/// of an output convert to the output again, and the whole output as one
/// identifier has one filler where it had two.
#[test]
fn an_output_converts_to_itself_when_its_fillers_are_separators() {
    let names = names();
    in_every_language(|modes, faults| {
        for (primary, secondary) in &names {
            for mode in modes {
                let Ok(output) = mode.mrz.name(primary, secondary) else {
                    continue;
                };
                let (first, second) = output.split_once("<<").unwrap_or((&output, ""));
                let spaced = mode
                    .mrz
                    .name(&first.replace('<', " "), &second.replace('<', " "));
                faults.check(spaced.as_ref() == Ok(&output), || {
                    format!("{mode} {output:?} with spaces converts to {spaced:?}")
                });

                // The first filler of a text, as the error of a strict
                // conversion.
                let strict = !mode.is_lenient();
                let filler = |text: &str| text.find('<').map(|at| unmapped('<', at));
                let whole = match filler(&output) {
                    Some(error) if strict => Err(error),
                    _ => Ok(output.replace("<<", "<")),
                };
                let parts = match (filler(first), filler(second)) {
                    (Some(error), _) if strict => Err(Icao9303Error::Primary(error)),
                    (None, Some(error)) if strict => Err(Icao9303Error::Secondary(error)),
                    _ => Ok(output.clone()),
                };
                let found = (mode.mrz.identifier(&output), mode.mrz.name(first, second));
                faults.check(found == (whole, parts), || {
                    format!("{mode} {output:?} as it stands converts to {found:?}")
                });
            }
        }
    })
    .assert_none();
}

// The variants.

/// Guards the list that `name_variants` returns: for every string of up to
/// four characters from a small alphabet, as one identifier and split in
/// two, it is exactly the set of spellings that table A allows, in
/// ascending order, each one once. The alphabet has the five letters, a
/// space, and the letters `a e n x`, with which two choices can give one
/// spelling.
#[test]
fn the_variants_are_exactly_the_spellings_of_table_a() {
    let alphabet = ['ä', 'Å', 'ñ', 'Ö', 'ü', 'a', 'e', 'n', 'x', ' '];
    let mut texts = vec![String::new()];
    let mut longest = texts.clone();
    for _ in 0..4 {
        longest = longest
            .iter()
            .flat_map(|text| alphabet.iter().map(move |letter| format!("{text}{letter}")))
            .collect();
        texts.extend(longest.iter().cloned());
    }
    assert_eq!(texts.len(), 11_111);
    let converters = [
        Icao9303::default(),
        lenient("uk")
            .with_practice(Practice::National)
            .with_alternative(Alternative::Escaped),
    ];
    let mut merged = 0;
    for text in &texts {
        let middle = text.char_indices().nth(2).map_or(text.len(), |(at, _)| at);
        for (primary, secondary) in [(text.as_str(), ""), text.split_at(middle)] {
            let expected = every_spelling(primary, secondary);
            merged += usize::from(expected.len() < spellings(primary, secondary));
            for mrz in converters {
                assert_eq!(
                    mrz.name_variants(primary, secondary).unwrap(),
                    expected,
                    "{primary:?} {secondary:?}"
                );
            }
        }
    }
    // The alphabet does give names in which two choices are one spelling.
    assert!(merged > 100, "{merged}");
}

/// Guards the count that the documentation states: the product of the
/// number of spellings of each letter, and an error when that is more than
/// the bound. It holds whenever no two choices give one spelling, as in
/// these names, where a consonant that no spelling has follows each of the
/// five letters.
#[test]
fn the_variants_are_as_many_as_the_product_of_the_spellings() {
    let parts = [
        "Mül", "Jör", "Åk", "Peñ", "bär", "ük", "son", "Ol", " ", "-",
    ];
    let mut texts = vec![String::new()];
    let mut longest = texts.clone();
    for _ in 0..4 {
        longest = longest
            .iter()
            .flat_map(|text| parts.iter().map(move |part| format!("{text}{part}")))
            .collect();
        texts.extend(longest.iter().cloned());
    }
    let default = Icao9303::default();
    let (mut most, mut too_many) = (0, 0);
    for (index, text) in texts.iter().enumerate() {
        let other = &texts[(index * 31 + 7) % texts.len()];
        let product = spellings(text, other);
        let variants = default.name_variants(text, other);
        if product > Icao9303::MAX_VARIANTS {
            assert_eq!(
                variants,
                Err(Icao9303Error::TooManyVariants),
                "{text:?} {other:?}"
            );
            too_many += 1;
            continue;
        }
        assert_eq!(variants.unwrap().len(), product, "{text:?} {other:?}");
        most = most.max(product);
    }
    assert!(most > 500 && too_many > 10, "{most} {too_many}");
}

/// Guards the bound of the variants in every mode. `Ü` has three spellings,
/// so a name of them has 3, 9, 27, up to 729 for six, and is an error from
/// seven on, wherever the letters stand in the two identifiers. Ten `Ö`
/// reach the bound of 1024 exactly. The bound counts the spellings before
/// two that are the same count as one: eleven `Å` have twelve spellings,
/// from eleven to twenty-two `A`, and are an error. A name with a character
/// that `name` rejects has that error, wherever the character stands.
#[test]
fn the_variants_stop_at_the_bound_in_every_mode() {
    assert_eq!(Icao9303::MAX_VARIANTS, 1024);
    for mode in Mode::all() {
        for count in 0..=9u32 {
            for in_primary in 0..=count {
                let primary = "Ü".repeat(in_primary as usize);
                let secondary = "u\u{308}".repeat((count - in_primary) as usize);
                let variants = mode.mrz.name_variants(&primary, &secondary);
                if count > 6 {
                    assert_eq!(
                        variants,
                        Err(Icao9303Error::TooManyVariants),
                        "{mode} {count}"
                    );
                    // One spelling of such a name is no problem.
                    assert!(mode.mrz.name(&primary, &secondary).is_ok(), "{mode}");
                    continue;
                }
                let variants = variants.unwrap();
                assert_eq!(variants.len(), 3usize.pow(count), "{mode} {count}");
                assert!(variants.windows(2).all(|pair| pair[0] < pair[1]), "{mode}");
                assert!(variants.contains(&mode.mrz.name(&primary, &secondary).unwrap()));
            }
        }
        let name = |letter: &str, count: usize| mode.mrz.name_variants(&letter.repeat(count), "");
        assert_eq!(name("ö", 10).unwrap().len(), 1024, "{mode}");
        assert_eq!(name("ö", 11), Err(Icao9303Error::TooManyVariants), "{mode}");
        assert_eq!(name("Å", 10).unwrap().len(), 11, "{mode}");
        assert_eq!(name("Å", 11), Err(Icao9303Error::TooManyVariants), "{mode}");
        assert_eq!(name("Ü ", 6).unwrap().len(), 729, "{mode}");

        // An unmapped character anywhere in the name comes before the bound,
        // as it does for `name`. A lenient conversion leaves the digit out.
        let seven = "ü".repeat(7);
        for (primary, secondary, error) in [
            (
                format!("{seven}1"),
                String::new(),
                Icao9303Error::Primary(unmapped('1', 14)),
            ),
            (
                format!("1{seven}"),
                String::new(),
                Icao9303Error::Primary(unmapped('1', 0)),
            ),
            (
                seven.clone(),
                "1".to_string(),
                Icao9303Error::Secondary(unmapped('1', 0)),
            ),
            (
                seven.clone(),
                format!("{seven}="),
                Icao9303Error::Secondary(unmapped('=', 14)),
            ),
        ] {
            let variants = mode.mrz.name_variants(&primary, &secondary);
            if mode.is_lenient() {
                assert_eq!(variants, Err(Icao9303Error::TooManyVariants), "{mode}");
                assert!(mode.mrz.name(&primary, &secondary).is_ok(), "{mode}");
            } else {
                assert_eq!(variants, Err(error), "{mode} {primary:?} {secondary:?}");
                assert_eq!(mode.mrz.name(&primary, &secondary), Err(error), "{mode}");
            }
        }
        // So does the letter that a lenient conversion fails at.
        let unspelled = Icao9303Error::Secondary(unmapped(UNSPELLED, 14));
        let variants = mode
            .mrz
            .name_variants(&seven, &format!("{seven}{UNSPELLED}"));
        assert_eq!(variants, Err(unspelled), "{mode}");
    }
    assert_eq!(
        Icao9303Error::TooManyVariants.to_string(),
        "the name has more than 1024 combinations of spellings"
    );
}

// Writing to a sink.

/// Guards `write_name` with a sink that fills up, in every mode: with room
/// for the whole name it writes the name, and with less it reports
/// `Icao9303Error::Output` and leaves a start of the name in the sink. The
/// names have a letter with several spellings, both kinds of filler, and a
/// run of letters outside the tables, which a lenient conversion writes
/// through the converter of the locale.
#[test]
fn a_sink_that_fills_up_holds_a_start_of_the_name() {
    for mode in Mode::all() {
        for (primary, secondary) in [
            ("Müller-Lüdenscheidt", "Jörg Peña"),
            ("Згурський", "Мария Юлія"),
            ("Nguyễn", "Văn An"),
            ("", "Åsa"),
        ] {
            let Ok(name) = mode.mrz.name(primary, secondary) else {
                // `ễ` and `ă`: outside table A, and spelled when lenient by
                // every converter that the build has the rules for.
                assert!(!mode.is_lenient() || mode.ordinary.is_none(), "{mode}");
                continue;
            };
            for room in 0..=name.len() + 1 {
                let mut sink = Limited {
                    text: String::new(),
                    room,
                };
                // Through a trait object, which `write_name` also takes.
                let sink_object: &mut dyn Write = &mut sink;
                let written = mode.mrz.write_name(primary, secondary, sink_object);
                if room >= name.len() {
                    assert_eq!(written, Ok(()), "{mode} {name} {room}");
                    assert_eq!(sink.text, name, "{mode} {room}");
                } else {
                    assert_eq!(written, Err(Icao9303Error::Output), "{mode} {name} {room}");
                    assert!(name.starts_with(&sink.text), "{mode} {name} {room}");
                }
            }
        }
    }
}

// Adversarial input.

/// Guards the names that hold nothing to write, in every mode: the empty
/// string, separators, punctuation, and the soft sign. Each is the empty
/// output, is no error, and has one variant. Next to a name it adds no
/// filler and no `<<`.
#[test]
fn a_name_of_separators_and_punctuation_is_empty_in_every_mode() {
    let every_separator: String = separators().into_iter().collect();
    for mode in Mode::all() {
        for text in [
            every_separator.as_str(),
            OMITTED,
            "",
            " ",
            "   ",
            "\t\n\r",
            "\u{A0}\u{2003}\u{202F}\u{205F}\u{3000}",
            "-",
            "--",
            "\u{2010}\u{2011}\u{2012}\u{2013}\u{2014}\u{2015}\u{2212}",
            " - , ",
            ",",
            "...",
            "'",
            "''",
            "’‘`´ʻʼ'",
            "!\"#%&()*./:;?@[\\]_{}",
            "¡¿«»·‚“”„…‹›",
            " ' . - ",
        ] {
            assert_eq!(mode.mrz.identifier(text).unwrap(), "", "{mode} {text:?}");
            assert_eq!(mode.mrz.name(text, text).unwrap(), "", "{mode} {text:?}");
            assert_eq!(mode.mrz.name_variants(text, text).unwrap(), [""], "{mode}");
            assert_eq!(
                mode.mrz.name(text, "Anna").unwrap(),
                "ANNA",
                "{mode} {text:?}"
            );
            assert_eq!(
                mode.mrz.name("Anna", text).unwrap(),
                "ANNA",
                "{mode} {text:?}"
            );
            let around = format!("{text}Anna{text}");
            assert_eq!(
                mode.mrz.name(&around, &around).unwrap(),
                "ANNA<<ANNA",
                "{mode}"
            );
        }
        // The soft sign is not written, but for Bulgarian.
        let soft = if mode.language == "bg" { "Y" } else { "" };
        assert_eq!(mode.mrz.identifier("ь").unwrap(), soft, "{mode}");
        assert_eq!(
            mode.mrz.name("Ь", "Анна").unwrap(),
            format!("{soft}{}ANNA", if soft.is_empty() { "" } else { "<<" }),
            "{mode}"
        );
    }
}

/// Guards the characters that have no rule, in every mode: each one of
/// [`WITHOUT_A_RULE`]. A strict conversion names the character and its
/// place. A lenient one leaves it out and writes no filler for it, so the
/// letters around it are one part.
#[test]
fn a_character_without_a_rule_is_an_error_or_nothing() {
    for mode in Mode::all() {
        for character in WITHOUT_A_RULE.chars() {
            let alone = character.to_string();
            let inside = format!("Anna{character}Maria");
            let (alone, inside, second) = (
                mode.mrz.identifier(&alone),
                mode.mrz.identifier(&inside),
                mode.mrz.name("Anna", &alone),
            );
            if mode.is_lenient() {
                assert_eq!(alone.unwrap(), "", "{mode} {character:?}");
                assert_eq!(inside.unwrap(), "ANNAMARIA", "{mode} {character:?}");
                assert_eq!(second.unwrap(), "ANNA", "{mode} {character:?}");
            } else {
                assert_eq!(alone, Err(unmapped(character, 0)), "{mode}");
                assert_eq!(inside, Err(unmapped(character, 4)), "{mode}");
                let in_secondary = Icao9303Error::Secondary(unmapped(character, 0));
                assert_eq!(second, Err(in_secondary), "{mode}");
            }
        }
    }
}

/// Guards the two lists of the documentation against every Unicode
/// character. Between two letters, a strict conversion writes a filler for
/// each character of [`separators`] and for no other, and leaves out each
/// character of [`OMITTED`], the soft sign, and nothing else. A lenient
/// conversion has the same separators and one more, `<`.
#[test]
fn the_separators_and_the_punctuation_are_the_listed_characters() {
    let separators = separators();
    let strict = Icao9303::default();
    let lenient = strict.with_strictness(Strictness::Lenient);
    for_every_character(|scalar, text, faults| {
        // `B` joins no combining mark.
        let between = format!("B{text}B");
        let expected = if separators.contains(&scalar) {
            Ok("B<B")
        } else if OMITTED.contains(scalar) || matches!(scalar, 'Ь' | 'ь') {
            Ok("BB")
        } else {
            Err(())
        };
        let outcome = strict.identifier(&between);
        let found = match outcome.as_deref() {
            Ok(output @ ("B<B" | "BB")) => Ok(output),
            _ => Err(()),
        };
        faults.check(found == expected, || {
            format!("strict {between:?}: {outcome:?}, and the lists have {expected:?}")
        });
        let outcome = lenient.identifier(&between);
        let separates = outcome.as_deref() == Ok("B<B");
        faults.check(
            separates == (expected == Ok("B<B") || scalar == '<'),
            || format!("lenient {between:?}: {outcome:?}"),
        );
    })
    .assert_none();
}

/// Guards the separators in every mode: each one of [`separators`] puts one
/// filler between two parts of a name, and so do all of them together. `<`
/// is a separator for a lenient conversion and an error for a strict one.
///
/// Pins the characters that look like a separator and are not on the list,
/// which [`WITHOUT_A_RULE`] has: the half-width middle dot of katakana and
/// the small comma, whose full-width forms do separate, the Mongolian vowel
/// separator, the zero-width space, and the hyphenation point. A lenient
/// conversion joins what they stand between.
#[test]
fn every_separator_separates_in_every_mode() {
    let separators = separators();
    let together: String = separators.iter().collect();
    for mode in Mode::all() {
        let convert = |between: &str| mode.mrz.identifier(&format!("Anna{between}Maria"));
        for separator in &separators {
            let outcome = convert(&separator.to_string());
            assert_eq!(outcome.unwrap(), "ANNA<MARIA", "{mode} {separator:?}");
        }
        assert_eq!(convert(&together).unwrap(), "ANNA<MARIA", "{mode}");
        assert_eq!(mode.mrz.identifier(&together).unwrap(), "", "{mode}");
        for fillers in ["<", "<<", " < ", "<-<"] {
            let outcome = convert(fillers);
            if mode.is_lenient() {
                assert_eq!(outcome.unwrap(), "ANNA<MARIA", "{mode} {fillers:?}");
            } else {
                let filler = 4 + fillers.find('<').unwrap();
                assert_eq!(outcome, Err(unmapped('<', filler)), "{mode} {fillers:?}");
            }
        }
        for other in ['\u{180E}', '\u{200B}', '\u{2027}'] {
            let outcome = convert(&other.to_string());
            if mode.is_lenient() {
                assert_eq!(outcome.unwrap(), "ANNAMARIA", "{mode} {other:?}");
            } else {
                assert_eq!(outcome, Err(unmapped(other, 4)), "{mode} {other:?}");
            }
        }
    }
    // A lenient conversion reads a line of an MRZ as the name that it holds.
    let lenient = Icao9303::default().with_strictness(Strictness::Lenient);
    assert_eq!(
        lenient.identifier("ERIKSSON<<ANNA<MARIA<<<<<<<").unwrap(),
        "ERIKSSON<ANNA<MARIA"
    );
    assert_eq!(
        lenient.name("ERIKSSON<", "<ANNA<MARIA<<<").unwrap(),
        "ERIKSSON<<ANNA<MARIA"
    );
}

/// Guards the combining marks, in every mode. A mark joins the letter in
/// front of it when the two are a letter of the tables. Any other mark is a
/// character without a rule: alone, after a separator, after a letter that
/// it does not join, and as the second mark on a letter.
#[test]
fn a_combining_mark_joins_one_letter_or_is_a_character_without_a_rule() {
    let many = format!("a{}", "\u{301}".repeat(1000));
    for mode in Mode::all() {
        let u = match mode.alternative {
            Alternative::First => "UE",
            Alternative::Plain => "U",
            Alternative::Escaped => "UXX",
            other => unreachable!("an alternative that this file does not know: {other:?}"),
        };
        for (text, character, byte_offset, lenient) in [
            // Marks without a letter.
            ("\u{301}", '\u{301}', 0, ""),
            ("\u{308}\u{301}\u{327}", '\u{308}', 0, ""),
            (" \u{308}", '\u{308}', 1, ""),
            ("u \u{308}", '\u{308}', 2, "U"),
            ("\u{308}u", '\u{308}', 0, "U"),
            // A second mark, and marks stacked on a letter.
            ("u\u{308}\u{308}", '\u{308}', 3, u),
            ("ü\u{308}", '\u{308}', 2, u),
            ("u\u{308}\u{301}", '\u{301}', 3, u),
            ("u\u{301}\u{308}", '\u{308}', 3, "U"),
            ("o\u{302}\u{303}\u{304}\u{306}", '\u{303}', 3, "O"),
            ("c\u{327}\u{301}", '\u{301}', 3, "C"),
            (many.as_str(), '\u{301}', 3, "A"),
            // A mark that makes no letter of the tables.
            ("b\u{308}", '\u{308}', 1, "B"),
            ("Два\u{301}н", '\u{301}', 6, "DVAN"),
            // A joiner between the letter and its mark keeps them apart.
            ("u\u{34F}\u{308}", '\u{34F}', 1, "U"),
            ("u\u{200D}\u{308}", '\u{200D}', 1, "U"),
            // Marks of other blocks.
            ("a\u{20D7}", '\u{20D7}', 1, "A"),
            ("a\u{FE20}", '\u{FE20}', 1, "A"),
        ] {
            let outcome = mode.mrz.identifier(text);
            if mode.is_lenient() {
                assert_eq!(outcome.unwrap(), lenient, "{mode} {text:?}");
            } else {
                assert_eq!(
                    outcome,
                    Err(unmapped(character, byte_offset)),
                    "{mode} {text:?}"
                );
            }
        }
        // A mark that joins: no error, and the letter of the table.
        assert_eq!(mode.mrz.identifier("u\u{308}").unwrap(), u, "{mode}");
        assert_eq!(
            mode.mrz.identifier("a\u{301} e\u{300}-c\u{327}").unwrap(),
            "A<E<C"
        );
    }
}

/// Pins that the tables read each letter by its own script, in every mode.
/// A word can mix Latin and Cyrillic, and nothing reports it. Letters that
/// look alike are spelled apart: the Cyrillic `С` is `S` and `Х` is `KH`,
/// where the Latin letters of the same shape are `C` and `X`.
#[test]
fn letters_that_look_alike_are_spelled_by_their_script() {
    for mode in Mode::all() {
        let convert = |text: &str| mode.mrz.identifier(text).unwrap();
        // Serbian has its own spelling for `ш`.
        let sha = if mode.language == "sr" { "SA" } else { "SHA" };
        // `Anna` in Latin letters, and with a Cyrillic `А` in front.
        assert_eq!(convert("Anna"), "ANNA", "{mode}");
        assert_eq!(convert("\u{410}nna"), "ANNA", "{mode}");
        // `Саша` in Cyrillic letters, and with a Latin `C` in front.
        assert_eq!(convert("\u{421}аша"), format!("SA{sha}"), "{mode}");
        assert_eq!(convert("Cаша"), format!("CA{sha}"), "{mode}");
        assert_eq!(convert("ABCEHKMOPTXY"), "ABCEHKMOPTXY", "{mode}");
        assert_eq!(convert("Марта World"), "MARTA<WORLD", "{mode}");
    }
    // The Cyrillic letters that look like `ABCEHKMOPTXY`.
    let cyrillic = "АВСЕНКМОРТХУ";
    let default = Icao9303::default();
    assert_eq!(default.identifier(cyrillic).unwrap(), "AVSENKMORTKHU");
    assert_eq!(
        converter("sr").identifier(cyrillic).unwrap(),
        "AVSENKMORTHU"
    );
    assert_eq!(national("bg").identifier(cyrillic).unwrap(), "AVSENKMORTHU");
    // Greek letters of the same shape are outside the tables.
    assert_eq!(
        default.identifier("\u{391}nna"),
        Err(unmapped('\u{391}', 0))
    );
}

/// Guards where a Ukrainian word starts: at a name component. `Є Ї Й Ю Я`
/// have the spelling of the start as the first letter of an identifier and
/// after a separator, whichever one it is. What is left out between two
/// letters starts nothing: an apostrophe, other punctuation, and the soft
/// sign.
#[test]
fn a_ukrainian_word_starts_at_a_name_component() {
    for separator in separators() {
        check_ukrainian_start(&separator.to_string(), "<", true, true);
    }
    // A separator next to what is left out.
    for separator in [", ", " - ", " '", "' ", ". ", " ь", "\u{2019}-\u{2018}"] {
        check_ukrainian_start(separator, "<", true, true);
    }
    for omitted in OMITTED.chars() {
        check_ukrainian_start(&omitted.to_string(), "", false, true);
    }
    for omitted in ["", "ь", "Ь", "''", "'.'", "\u{2019}ь"] {
        check_ukrainian_start(omitted, "", false, true);
    }
    // A lenient conversion reads `<` as a separator.
    check_ukrainian_start("<", "<", true, false);

    for mode in Mode::of("uk") {
        for (letter, at_start, _) in AT_THE_START {
            for letter in [letter.to_string(), letter.to_lowercase()] {
                // The first letter of each identifier, also behind what is
                // left out.
                for before in ["", "'", "\"", ". ", " - ", "ь", "\u{AB}"] {
                    let name = mode
                        .mrz
                        .name(&format!("{before}{letter}на"), &format!("{before}{letter}"));
                    let expected = format!("{at_start}NA<<{at_start}");
                    assert_eq!(name, Ok(expected), "{mode} {before:?} {letter:?}");
                }
            }
        }
        // The examples of the documentation.
        for (text, expected) in [
            ("Мар'яна", "MARIANA"),
            ("Мар`яна", "MARIANA"),
            ("О.Яна", "OIANA"),
            ("'Яна'", "YANA"),
            ("Ганна-Юлія", "HANNA<YULIIA"),
        ] {
            assert_eq!(mode.mrz.identifier(text).unwrap(), expected, "{mode}");
        }
    }
    // The rule is Ukrainian only, in every practice and strictness.
    for mode in Mode::all().iter().filter(|mode| mode.language != "uk") {
        let bulgaria = mode.language == "bg" && mode.practice == Practice::National;
        let expected = if bulgaria { "YANA<YURIY" } else { "IANA<IURII" };
        assert_eq!(mode.mrz.identifier("Яна Юрий").unwrap(), expected, "{mode}");
    }
}

/// Guards the same rule for what only a lenient conversion leaves out: each
/// character of [`WITHOUT_A_RULE`], and a stray combining mark. Between two
/// letters it starts no Ukrainian word, so an invisible character does not
/// change a spelling. In front of the first letter of an identifier it
/// leaves that letter the first.
#[test]
fn lenient_starts_no_ukrainian_word_at_a_character_that_it_leaves_out() {
    let dropped: Vec<String> = WITHOUT_A_RULE
        .chars()
        .chain(['\u{301}', '\u{20D7}'])
        .map(String::from)
        .collect();
    for dropped in &dropped {
        check_ukrainian_start(dropped, "", false, false);
    }
    for mode in Mode::of("uk").iter().filter(|mode| mode.is_lenient()) {
        for dropped in &dropped {
            let name = mode
                .mrz
                .name(&format!("{dropped}Яна"), &format!("1{dropped}їжак"));
            assert_eq!(name.unwrap(), "YANA<<YIZHAK", "{mode} {dropped:?}");
        }
    }
    // A letter between the two, of the tables or outside them, is written,
    // and the letter behind it is not the first.
    check_ukrainian_start("x", "X", false, true);
    #[cfg(feature = "uk")]
    check_ukrainian_start("ұ", "U", false, false);
    #[cfg(all(feature = "uk", feature = "script-han"))]
    check_ukrainian_start("王", "WANG", false, false);
    // A letter whose ordinary spelling has no letter is left out as well.
    #[cfg(all(feature = "uk", feature = "all-scripts"))]
    check_ukrainian_start("ʔ", "", false, false);
}

/// Guards the seven apostrophes of the documentation: none of them starts a
/// Ukrainian word, however it was typed. The grave and the acute accent,
/// the ʻokina, and the left single quotation mark once did.
#[test]
fn a_ukrainian_word_does_not_start_after_any_apostrophe() {
    for apostrophe in [
        "'", "`", "\u{B4}", "\u{2BB}", "\u{2BC}", "\u{2018}", "\u{2019}",
    ] {
        check_ukrainian_start(apostrophe, "", false, true);
    }
}

/// Guards Bulgaria's rule for `ия`: `IA` where the pair ends a name
/// component, and `IYA` elsewhere. A component ends at the end of the
/// identifier and at a separator, whichever one it is, also behind
/// punctuation that is left out. Punctuation with a letter behind it ends
/// nothing.
#[test]
fn bulgarian_iya_is_ia_at_the_end_of_a_name_component() {
    for strictness in STRICTNESSES {
        let mrz = national("bg").with_strictness(strictness);
        let convert = |text: &str| mrz.identifier(text);
        for (text, expected) in [
            ("Мария", "MARIA"),
            ("МАРИЯ", "MARIA"),
            ("мариЯ", "MARIA"),
            ("марИя", "MARIA"),
            ("ия", "IA"),
            ("Ия Ия", "IA<IA"),
            ("Мария Иванова", "MARIA<IVANOVA"),
            ("Мария-Луиза", "MARIA<LUIZA"),
            ("Мария.", "MARIA"),
            ("Мария' -", "MARIA"),
            // A letter follows, of either script and case, or the soft sign,
            // which Bulgarian writes.
            ("Мариян", "MARIYAN"),
            ("МАРИЯН", "MARIYAN"),
            ("МарияН", "MARIYAN"),
            ("Марияx", "MARIYAX"),
            ("МарияX", "MARIYAX"),
            ("Марияь", "MARIYAY"),
            ("Юлиянова", "YULIYANOVA"),
            ("ияия", "IYAIA"),
            // A letter follows behind what is left out.
            ("Мария'н", "MARIYAN"),
            ("Мария.Н", "MARIYAN"),
            ("Мария\u{2019}.н", "MARIYAN"),
            // The pair is two letters that stand together.
            ("и я", "I<YA"),
            ("и'я", "IYA"),
            ("Майя", "MAYYA"),
            ("Мая", "MAYA"),
        ] {
            assert_eq!(convert(text).unwrap(), expected, "{strictness:?} {text:?}");
        }
        for separator in separators() {
            for (text, expected) in [
                (format!("Мария{separator}Ана"), "MARIA<ANA"),
                (format!("Мария{separator}"), "MARIA"),
                (format!("Мария'{separator}н"), "MARIA<N"),
            ] {
                assert_eq!(convert(&text).unwrap(), expected, "{strictness:?} {text:?}");
            }
        }
        for omitted in OMITTED.chars() {
            for (text, expected) in [
                (format!("Мария{omitted}н"), "MARIYAN"),
                (format!("Мария{omitted}"), "MARIA"),
                (format!("Мария{omitted} н"), "MARIA<N"),
            ] {
                assert_eq!(convert(&text).unwrap(), expected, "{strictness:?} {text:?}");
            }
        }
        // Each identifier ends a name.
        assert_eq!(mrz.name("Мария", "Илия").unwrap(), "MARIA<<ILIA");
        // By the tables, and in a language without the rule.
        let table = converter("bg").with_strictness(strictness);
        assert_eq!(table.identifier("Мария Мариян").unwrap(), "MARIIA<MARIIAN");
        assert_eq!(national("ru").identifier("Мария").unwrap(), "MARIIA");
        assert_eq!(national("uk").identifier("Мария").unwrap(), "MARYIA");
    }
    // A character without a rule is an error when strict, at its place
    // behind the pair.
    let strict = national("bg");
    for character in ['1', '<', '\u{301}', '\u{200D}'] {
        let text = format!("Мария{character}");
        assert_eq!(
            strict.identifier(&text),
            Err(unmapped(character, 10)),
            "{text:?}"
        );
    }
}

/// Guards Bulgaria's rule for what only a lenient conversion leaves out:
/// each character of [`WITHOUT_A_RULE`], and a stray combining mark. It
/// ends no name component, so the pair is `IYA` when a letter follows
/// behind it, and `IA` when nothing or a separator does. `<` is a separator.
///
/// Pins one corner: a letter outside the tables continues the component,
/// also when its ordinary spelling has no letter and nothing of it is
/// written, as for the glottal stop. The output then ends in `IYA`.
#[test]
fn lenient_ends_no_bulgarian_name_at_a_character_that_it_leaves_out() {
    let mrz = national("bg").with_strictness(Strictness::Lenient);
    for dropped in WITHOUT_A_RULE.chars().chain(['\u{301}', '\u{20D7}']) {
        for (text, expected) in [
            (format!("Мария{dropped}н"), "MARIYAN"),
            (format!("Мария{dropped}"), "MARIA"),
            (format!("Мария{dropped} н"), "MARIA<N"),
            (format!("Мария{dropped}'{dropped}"), "MARIA"),
        ] {
            assert_eq!(mrz.identifier(&text).unwrap(), expected, "{text:?}");
        }
    }
    assert_eq!(mrz.identifier("Мария<н").unwrap(), "MARIA<N");
    assert_eq!(mrz.name("Мария1", "Илия<").unwrap(), "MARIA<<ILIA");
    // The letters outside the tables need the rules of the locale.
    #[cfg(feature = "bg")]
    assert_eq!(mrz.identifier("Марияұ").unwrap(), "MARIYAU");
    #[cfg(all(feature = "bg", feature = "script-han"))]
    assert_eq!(mrz.identifier("Мария王").unwrap(), "MARIYAWANG");
    #[cfg(all(feature = "bg", feature = "all-scripts"))]
    assert_eq!(mrz.identifier("Марияʔ").unwrap(), "MARIYA");
}

/// Guards the rules of Serbia and Ukraine at the edges of a word and across
/// separators. Serbian `Г` is `G` wherever it stands. Ukrainian `зг` is
/// `ZGH` when the two letters stand together, in either case, and is read
/// letter by letter when anything stands between them.
#[test]
fn serbian_g_and_ukrainian_zgh_at_the_edges_of_a_word() {
    for strictness in STRICTNESSES {
        let serbian = national("sr").with_strictness(strictness);
        let table = converter("sr").with_strictness(strictness);
        for (text, by_table, by_serbia) in [
            ("г", "H", "G"),
            ("Г", "H", "G"),
            ("Гг", "HH", "GG"),
            ("ага", "AHA", "AGA"),
            ("г г", "H<H", "G<G"),
            ("г-г", "H<H", "G<G"),
            ("г'г", "HH", "GG"),
            ("Гига Григ", "HIHA<HRIH", "GIGA<GRIG"),
            // `Ѓ` is another letter, composed or not.
            ("Ѓ", "G", "G"),
            ("г\u{301}", "G", "G"),
            ("Ґ", "G", "G"),
        ] {
            assert_eq!(table.identifier(text).unwrap(), by_table, "{text:?}");
            assert_eq!(serbian.identifier(text).unwrap(), by_serbia, "{text:?}");
        }
        assert_eq!(serbian.name("Г", "г").unwrap(), "G<<G");

        let ukrainian = national("uk").with_strictness(strictness);
        let table = converter("uk").with_strictness(strictness);
        for (text, by_table, by_ukraine) in [
            ("зг", "ZH", "ZGH"),
            ("ЗГ", "ZH", "ZGH"),
            ("Зг", "ZH", "ZGH"),
            ("зГ", "ZH", "ZGH"),
            ("мозг", "MOZH", "MOZGH"),
            ("згзг", "ZHZH", "ZGHZGH"),
            ("ззг", "ZZH", "ZZGH"),
            ("згг", "ZHH", "ZGHH"),
            ("жзг", "ZHZH", "ZHZGH"),
            ("зг зг", "ZH<ZH", "ZGH<ZGH"),
            // Not the pair: a separator or punctuation between the two.
            ("з г", "Z<H", "Z<H"),
            ("з-г", "Z<H", "Z<H"),
            ("з,г", "Z<H", "Z<H"),
            ("з'г", "ZH", "ZH"),
            ("з.г", "ZH", "ZH"),
            ("з\u{2019}г", "ZH", "ZH"),
            // Not the pair: other letters.
            ("ж", "ZH", "ZH"),
            ("зґ", "ZG", "ZG"),
            ("зѓ", "ZG", "ZG"),
            // `ѓ` as `г` and its accent is that letter too.
            ("зг\u{301}", "ZG", "ZG"),
            ("ЗГ\u{301}А", "ZGA", "ZGA"),
            ("zг", "ZH", "ZH"),
            ("г", "H", "H"),
            ("з", "Z", "Z"),
        ] {
            assert_eq!(table.identifier(text).unwrap(), by_table, "{text:?}");
            assert_eq!(ukrainian.identifier(text).unwrap(), by_ukraine, "{text:?}");
        }
        // The two identifiers are read apart.
        assert_eq!(ukrainian.name("з", "г").unwrap(), "Z<<H");
    }
    for practice in PRACTICES {
        let ukrainian = converter("uk").with_practice(practice);
        for separator in separators() {
            let outcome = ukrainian.identifier(&format!("з{separator}г"));
            assert_eq!(outcome.unwrap(), "Z<H", "{practice:?} {separator:?}");
        }
        for omitted in OMITTED.chars() {
            let outcome = ukrainian.identifier(&format!("з{omitted}г"));
            assert_eq!(outcome.unwrap(), "ZH", "{practice:?} {omitted:?}");
        }
    }
    // A character that a lenient conversion leaves out keeps the two apart,
    // and `<` separates them.
    let ukrainian = national("uk").with_strictness(Strictness::Lenient);
    for between in ["1", "\u{200D}", "\u{301}", "\u{AD}"] {
        assert_eq!(ukrainian.identifier(&format!("з{between}г")).unwrap(), "ZH");
    }
    assert_eq!(ukrainian.identifier("з<г").unwrap(), "Z<H");
    // A mark behind the pair that makes no letter of `г` is a stray mark.
    assert_eq!(
        national("uk").identifier("зг\u{300}"),
        Err(unmapped('\u{300}', 4))
    );
    assert_eq!(ukrainian.identifier("зг\u{300}а").unwrap(), "ZGHA");
}

/// Guards the promise that a letter of the tables reads the same composed
/// and as a letter and a combining mark, against Ukraine's rule for `зг`:
/// `зѓ` is two letters of table B, and the `г` of a decomposed `ѓ` is not
/// the second letter of the pair.
#[test]
fn ukrainian_practice_reads_a_decomposed_letter_after_z() {
    for strictness in STRICTNESSES {
        let ukrainian = national("uk").with_strictness(strictness);
        assert_eq!(ukrainian.identifier("зѓ").unwrap(), "ZG");
        assert_eq!(
            ukrainian.identifier("зг\u{301}"),
            ukrainian.identifier("зѓ")
        );
        assert_eq!(
            ukrainian.identifier("Зг\u{301}а Згурський").unwrap(),
            "ZGA<ZGHURSKYI"
        );
    }
}

// The letters that a build cannot spell, and the Cargo features.

/// Guards the first of the two cases in which a lenient conversion fails:
/// a letter outside the tables that the converter of the locale has no
/// spelling for. The error names the letter and its place in the
/// identifier, wherever it stands: alone, behind letters of the tables, a
/// separator, and what is left out. Every method reports it, `write_name`
/// before it writes, and `name_variants` before it counts.
#[test]
fn lenient_fails_at_a_letter_that_no_table_spells() {
    let seven = "ü".repeat(7);
    for mode in Mode::all().iter().filter(|mode| mode.is_lenient()) {
        for (text, byte_offset) in [
            ("\u{9FB3}", 0),
            ("Wang \u{9FB3}", 5),
            ("Wang-2 \u{9FB3} Li", 7),
            ("O'\u{9FB3}", 2),
            ("\u{301}\u{9FB3}", 2),
            ("Ü\u{9FB3}Ü", 2),
            ("A\u{9FB3}B\u{9FB3}", 1),
        ] {
            let error = unmapped(UNSPELLED, byte_offset);
            assert!(text[byte_offset..].starts_with(UNSPELLED));
            assert_eq!(mode.mrz.identifier(text), Err(error), "{mode} {text:?}");
            let (primary, secondary) = (
                Icao9303Error::Primary(error),
                Icao9303Error::Secondary(error),
            );
            assert_eq!(mode.mrz.name(text, "Li"), Err(primary), "{mode} {text:?}");
            assert_eq!(mode.mrz.name("Li", text), Err(secondary), "{mode} {text:?}");
            let mut sink = String::from(KEPT);
            assert_eq!(
                mode.mrz.write_name("Li", text, &mut sink),
                Err(secondary),
                "{mode}"
            );
            assert_eq!(sink, KEPT, "{mode} {text:?}");
            assert_eq!(
                mode.mrz.name_variants(text, "ü"),
                Err(primary),
                "{mode} {text:?}"
            );
            assert_eq!(
                mode.mrz.name_variants(&seven, text),
                Err(secondary),
                "{mode} {text:?}"
            );
        }
        // A strict conversion fails at the first character without a rule,
        // which a lenient one may have left out.
        let strict = mode.mrz.with_strictness(Strictness::Strict);
        assert_eq!(
            strict.identifier("Wang-2 \u{9FB3} Li"),
            Err(unmapped('2', 5)),
            "{mode}"
        );
    }
    let error = Icao9303Error::Secondary(unmapped(UNSPELLED, 5));
    assert_eq!(
        error.to_string(),
        "secondary identifier: unmapped character '\u{9FB3}' at byte 5"
    );
}

/// Guards the place of that error inside a run of letters outside the
/// tables, which the converter of the locale reads as one piece: the offset
/// counts from the start of the identifier, not of the run. The default
/// converter spells `ễ` and `ă` in every build.
#[test]
fn lenient_names_the_letter_that_fails_inside_a_run() {
    let mrz = Icao9303::default().with_strictness(Strictness::Lenient);
    for (text, byte_offset) in [
        ("Nguyễ\u{9FB3}n", 7),
        ("ễ\u{9FB3}ễ", 3),
        ("Văn ễă\u{9FB3}", 10),
        ("ễ\u{301}\u{9FB3}", 5),
    ] {
        let error = unmapped(UNSPELLED, byte_offset);
        assert!(text[byte_offset..].starts_with(UNSPELLED));
        assert_eq!(mrz.identifier(text), Err(error), "{text:?}");
        assert_eq!(
            mrz.name("Nguyễn", text),
            Err(Icao9303Error::Secondary(error)),
            "{text:?}"
        );
    }
    // Without the letter the same names are spelled.
    assert_eq!(mrz.name("Nguyễn", "Văn ễă").unwrap(), "NGUYEN<<VAN<EA");
    // With a script table that has `王`, the run starts in front of the letter.
    #[cfg(feature = "script-han")]
    assert_eq!(
        mrz.name("王", "小\u{9FB3}明"),
        Err(Icao9303Error::Secondary(unmapped(UNSPELLED, 3)))
    );
}

/// Guards the second case: a build without the Cargo feature of the rules
/// of the converter's locale. `Icao9303::new` still accepts the locale, and
/// a strict conversion and the letters of the tables are as in every build.
/// A lenient conversion fails at any letter outside the tables, also one
/// that the neutral rules spell, because a feature must not change a
/// spelling. What is not a letter is still left out.
#[test]
fn lenient_fails_at_a_letter_outside_the_tables_without_the_rules_of_the_locale() {
    for (locale, built_in) in [
        ("uk", cfg!(feature = "uk")),
        ("sr", cfg!(feature = "sr")),
        ("el", cfg!(feature = "el")),
        ("de", cfg!(feature = "de")),
        ("ru", cfg!(feature = "ru")),
        ("bg", cfg!(feature = "bg")),
        ("mk", cfg!(feature = "mk")),
    ] {
        assert_eq!(Transliterator::new(locale).is_ok(), built_in, "{locale}");
        let mrz = lenient(locale);
        let tables = mrz.name("Müller-2", "Zoë \u{1F600}+\u{301}");
        assert_eq!(tables.unwrap(), "MUELLER<<ZOE", "{locale}");
        let outside = mrz.name("Müller", "Anna-2 Nguyễn");
        if built_in {
            assert_eq!(outside.unwrap(), "MUELLER<<ANNA<NGUYEN", "{locale}");
        } else {
            let error = Icao9303Error::Secondary(unmapped('ễ', 11));
            assert_eq!(outside, Err(error), "{locale}");
            assert_eq!(
                mrz.name_variants("Müller", "Anna-2 Nguyễn"),
                Err(error),
                "{locale}"
            );
        }
        let strict = converter(locale).identifier("Anna-2 Nguyễn");
        assert_eq!(strict, Err(unmapped('2', 5)), "{locale}");
    }
    // The default converter and a locale without rules of its own have the
    // neutral rules in every build.
    for mrz in [
        Icao9303::default(),
        converter("be"),
        converter("fr"),
        converter("pl"),
    ] {
        let mrz = mrz.with_strictness(Strictness::Lenient);
        assert_eq!(mrz.identifier("Anna-2 Nguyễn").unwrap(), "ANNA<NGUYEN");
    }
}

/// Guards the same for the table of a script: without it, the neutral rules
/// have no spelling for the Kazakh letters, and a lenient conversion names
/// the first of them where it once left them out.
#[test]
fn lenient_fails_at_a_letter_whose_script_table_is_not_built_in() {
    let mrz = Icao9303::default().with_strictness(Strictness::Lenient);
    for (text, expected, error) in [
        ("Нұрсұлтан", "NURSULTAN", unmapped('ұ', 2)),
        ("Әлия", "ALIIA", unmapped('Ә', 0)),
        ("Ғани Гауһар", "GANI<GAUHAR", unmapped('һ', 15)),
    ] {
        let outcome = mrz.identifier(text);
        if cfg!(feature = "script-cyrillic") {
            assert_eq!(outcome.unwrap(), expected, "{text}");
        } else {
            assert_eq!(outcome, Err(error), "{text}");
        }
    }
}

/// Guards the letters that stand for numbers, which are letters for a
/// lenient conversion: a Roman numeral is written as its letters, like the
/// same number in ASCII letters. A strict conversion rejects it.
///
/// Pins the letters that are left out without an error: one whose ordinary
/// spelling has no ASCII letter, such as the ideographic zero, the glottal
/// stop, and the Arabic ʿayn.
#[test]
fn lenient_writes_a_roman_numeral_as_its_letters() {
    for mode in Mode::all() {
        for (text, expected, numeral, byte_offset) in [
            ("John Ⅲ", "JOHN<III", 'Ⅲ', 5),
            ("Henry Ⅷ", "HENRY<VIII", 'Ⅷ', 6),
            ("ⅷ", "VIII", 'ⅷ', 0),
            ("Ⅻ Ⅼ", "XII<L", 'Ⅻ', 0),
        ] {
            let outcome = mode.mrz.identifier(text);
            // Without the rules of the locale, no letter outside the tables
            // is spelled.
            if mode.is_lenient() && mode.ordinary.is_some() {
                assert_eq!(outcome.unwrap(), expected, "{mode} {text}");
            } else {
                assert_eq!(
                    outcome,
                    Err(unmapped(numeral, byte_offset)),
                    "{mode} {text}"
                );
            }
        }
        assert_eq!(
            mode.mrz.identifier("John III").unwrap(),
            "JOHN<III",
            "{mode}"
        );
    }
    #[cfg(feature = "all-scripts")]
    {
        let mrz = Icao9303::default().with_strictness(Strictness::Lenient);
        assert_eq!(mrz.identifier("\u{3007}").unwrap(), "");
        assert_eq!(mrz.identifier("ʔ").unwrap(), "");
        assert_eq!(mrz.name("عبد", "ع").unwrap(), "BD");
    }
}

/// Guards the promise that no Cargo feature turns the tables on or off: a
/// converter is built for each language in every build, and the letters
/// with exceptions have their spelling. The digests of the strict modes,
/// which every build compares, guard the rest.
#[test]
fn the_tables_are_in_every_build() {
    for (language, text, expected) in [
        ("be", "Ёлкін Ганна", "IOLKIN<HANNA"),
        ("bg", "Щерев Кьосев", "SHTEREV<KYOSEV"),
        ("mk", "Ѓорѓи Ќосев Џамбазов", "GJORGJI<KJOSEV<DJAMBAZOV"),
        ("sr", "Гордана Живковић", "HORDANA<ZIVKOVIC"),
        ("uk", "Юлія Згурський", "YULIIA<ZHURSKYI"),
        ("ru", "Юлия Щукин", "IULIIA<SHCHUKIN"),
        ("de", "Jürgen Weiß", "JUERGEN<WEISS"),
        ("el", "Müller", "MUELLER"),
    ] {
        for strictness in STRICTNESSES {
            let mrz = converter(language).with_strictness(strictness);
            assert_eq!(mrz.identifier(text).unwrap(), expected, "{language}");
        }
    }
}

// Long names.

/// Guards against a conversion that takes more than linear time: names of a
/// megabyte convert within a bound that a quadratic loop would miss by
/// hours. The names repeat what makes a rule look at its neighbours: marks
/// that a search for the next letter skips, the Ukrainian letters that ask
/// where the word started, Bulgarian `ия`, letters outside the tables, and
/// separators.
#[test]
fn a_name_of_a_megabyte_converts_in_linear_time() {
    const BYTES: usize = 1 << 20;
    /// Far more than a debug build on a busy machine needs for one name,
    /// which is a second or two.
    const BOUND: Duration = Duration::from_secs(60);
    let repeated = |part: &str| part.repeat(BYTES / part.len());
    let marks = repeated("\u{301}");
    let names = [
        ("C", repeated("a")),
        ("C", repeated("Ü")),
        ("C", repeated("- ")),
        ("C", repeated("a ")),
        ("C", repeated("1")),
        ("C", format!("a{marks}")),
        ("C", repeated("ễa")),
        ("uk", format!("я{marks}")),
        ("uk", format!("{marks}я")),
        ("uk", repeated("\u{301}я")),
        ("uk", repeated("'я")),
        ("uk", repeated("зг")),
        ("bg", repeated("ия")),
        ("bg", format!("ия{marks}")),
        ("bg", repeated("ия\u{301}\u{301}\u{301}\u{301}")),
    ];
    in_parallel(&names, |(language, text)| {
        let shown: String = text.chars().take(8).collect();
        for strictness in STRICTNESSES {
            let mrz = national(language).with_strictness(strictness);
            let start = Instant::now();
            let name = mrz.name(text, "");
            let elapsed = start.elapsed();
            assert!(elapsed < BOUND, "{language} {shown:?}: {elapsed:?}");
            match &name {
                Ok(output) => assert_eq!(output_fault(output, true), None, "{shown:?}"),
                Err(_) => assert_eq!(strictness, Strictness::Strict, "{shown:?}"),
            }
        }
    });

    // What the longest of them are, with every method.
    let default = Icao9303::default();
    assert_eq!(default.identifier(&repeated("a")).unwrap(), repeated("A"));
    assert_eq!(default.identifier(&repeated("Ü")).unwrap(), repeated("UE"));
    assert_eq!(default.identifier(&repeated("- ")).unwrap(), "");
    let parts = repeated("a ");
    let name = default.name(&parts, &parts).unwrap();
    assert_eq!(name.len(), 2 * BYTES);
    assert!(name.starts_with("A<A<A") && name.ends_with("A<A<A"));
    assert_eq!(name.matches("<<").count(), 1);
    let mut written = String::new();
    default.write_name(&parts, &parts, &mut written).unwrap();
    assert_eq!(written, name);
    assert_eq!(default.name_variants(&parts, &parts).unwrap(), [name]);
    let variants = default.name_variants(&repeated("Ü"), "");
    assert_eq!(variants, Err(Icao9303Error::TooManyVariants));
}
