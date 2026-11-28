//! Link-time proof that transliteration cannot panic.
//!
//! Each `#[no_panic]` function fails to link when the optimizer cannot rule
//! out a panic in it or in anything it calls. A release build that links is
//! the proof. The inputs arrive at run time, so the result covers every
//! locale, text, fallback policy, and custom rule set.
//!
//! ```sh
//! cargo build --release --manifest-path proofs/no-panic/Cargo.toml
//! ```
//!
//! The sinks stand in for the caller's output. Conversions that return or
//! append to a `String` run the same engine and add only allocation.

use no_panic::no_panic;
use std::fmt::{self, Write};
use text_transliterate::{
    CustomRuleError, CustomTransliterator, TransliterationError, Transliterator, Unmapped,
};

/// Accepts every write, like a `String` whose allocations succeed.
#[derive(Default)]
struct Unbounded {
    length: usize,
    checksum: u64,
}

impl Write for Unbounded {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            self.checksum = self.checksum.rotate_left(5) ^ u64::from(byte);
        }
        self.length = self.length.wrapping_add(text.len());
        Ok(())
    }
}

/// Fails once full, which covers every early exit on a sink error.
#[derive(Default)]
struct Bounded {
    bytes: [u8; 32],
    used: usize,
}

impl Write for Bounded {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let free = self.bytes.get_mut(self.used..).ok_or(fmt::Error)?;
        let slot = free.get_mut(..text.len()).ok_or(fmt::Error)?;
        for (to, from) in slot.iter_mut().zip(text.bytes()) {
            *to = from;
        }
        self.used = self.used.wrapping_add(text.len());
        Ok(())
    }
}

#[no_panic]
fn select(locale: &str, unmapped: Unmapped) -> Result<Transliterator, TransliterationError> {
    Ok(Transliterator::new(locale)?.with_unmapped(unmapped))
}

#[no_panic]
fn write_unbounded(engine: &Transliterator, text: &str, sink: &mut Unbounded) -> fmt::Result {
    engine.write_transliteration(text, sink)
}

#[no_panic]
fn write_bounded(engine: &Transliterator, text: &str, sink: &mut Bounded) -> fmt::Result {
    engine.write_transliteration(text, sink)
}

#[no_panic]
fn customize<'rules>(
    engine: Transliterator,
    rules: &'rules [(&'rules str, &'rules str)],
) -> Result<CustomTransliterator<'rules>, CustomRuleError> {
    engine.with_rules(rules)
}

#[no_panic]
fn write_custom_unbounded(
    engine: &CustomTransliterator<'_>,
    text: &str,
    sink: &mut Unbounded,
) -> fmt::Result {
    engine.write_transliteration(text, sink)
}

#[no_panic]
fn write_custom_bounded(
    engine: &CustomTransliterator<'_>,
    text: &str,
    sink: &mut Bounded,
) -> fmt::Result {
    engine.write_transliteration(text, sink)
}

/// Shows that the proof can fail. Only the `canary` feature compiles it.
#[cfg(feature = "canary")]
#[no_panic]
fn canary(text: &str) -> u8 {
    text.as_bytes()[0]
}

fn report(name: &str, result: fmt::Result, unbounded: &Unbounded, bounded: &Bounded) {
    println!(
        "{name}: {result:?}, {} bytes, checksum {:016x}, first bytes {:?}",
        unbounded.length,
        unbounded.checksum,
        String::from_utf8_lossy(&bounded.bytes[..bounded.used]),
    );
}

/// Usage: `no-panic-proof [LOCALE [TEXT [replace|drop [FROM TO]...]]]`
fn main() {
    let mut arguments = std::env::args().skip(1);
    let locale = arguments.next().unwrap_or_default();
    let text = arguments.next().unwrap_or_default();
    let unmapped = match arguments.next().as_deref() {
        Some("drop") => Unmapped::Drop,
        _ => Unmapped::Replace,
    };
    let pairs: Vec<String> = arguments.collect();
    let rules: Vec<(&str, &str)> = pairs
        .chunks_exact(2)
        .map(|pair| (pair[0].as_str(), pair[1].as_str()))
        .collect();
    #[cfg(feature = "canary")]
    println!("canary: {}", canary(&text));

    let engine = select(&locale, unmapped).unwrap_or_else(|error| {
        println!("locale: {error}, using the neutral profile");
        Transliterator::default().with_unmapped(unmapped)
    });
    let (mut unbounded, mut bounded) = (Unbounded::default(), Bounded::default());
    let result = write_unbounded(&engine, &text, &mut unbounded);
    let _ = write_bounded(&engine, &text, &mut bounded);
    report("locale rules", result, &unbounded, &bounded);

    match customize(engine, &rules) {
        Ok(custom) => {
            let (mut unbounded, mut bounded) = (Unbounded::default(), Bounded::default());
            let result = write_custom_unbounded(&custom, &text, &mut unbounded);
            let _ = write_custom_bounded(&custom, &text, &mut bounded);
            report("custom rules", result, &unbounded, &bounded);
        }
        Err(error) => println!("custom rules: {error}"),
    }
}
