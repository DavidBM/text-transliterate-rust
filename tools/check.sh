#!/usr/bin/env bash
# Runs every check that CI runs, and prints one line for each.
#
#     tools/check.sh
#
# It exits with an error if any check fails or could not run. A check that
# needs a tool you do not have says how to install it.
set -u
cd "$(dirname "$0")/.." || exit 1

failed=0
report() { # report <status> <name>
    if [ "$1" -eq 0 ]; then echo "ok    $2"; else echo "FAIL  $2"; failed=1; fi
}
quiet() { "$@" > /dev/null 2>&1; }

FEATURES=(
    ""
    "--all-features"
    "--no-default-features"
    "--no-default-features --features de"
    "--no-default-features --features ru"
    "--no-default-features --features el"
    "--no-default-features --features uk"
    "--no-default-features --features all-scripts"
    "--no-default-features --features all-locales"
)

quiet cargo fmt --check; report $? "format"
quiet cargo fmt --check --manifest-path benchmarks/compare/Cargo.toml; report $? "format of the benchmark harness"

for features in "${FEATURES[@]}"; do
    # shellcheck disable=SC2086
    quiet cargo test $features; report $? "tests [$features]"
    # The lints that forbid panicking code apply to the library.
    # shellcheck disable=SC2086
    quiet cargo clippy --lib $features -- -D warnings; report $? "clippy [$features]"
done
quiet cargo clippy --all-targets --all-features -- -D warnings; report $? "clippy, tests included"
quiet cargo clippy --release --manifest-path benchmarks/compare/Cargo.toml -- -D warnings
report $? "clippy of the benchmark harness"

RUSTDOCFLAGS="-D warnings" quiet cargo doc --no-deps --all-features; report $? "documentation"
RUSTDOCFLAGS="-D warnings" quiet cargo doc --no-deps --all-features --document-private-items
report $? "internal documentation"

# no_std, on a target without an operating system.
if rustup target list --installed 2> /dev/null | grep -q thumbv7em-none-eabi; then
    for features in "" "--all-features" "--no-default-features"; do
        # shellcheck disable=SC2086
        quiet cargo check --target thumbv7em-none-eabi $features; report $? "no_std [$features]"
    done
else
    report 1 "no_std (run: rustup target add thumbv7em-none-eabi)"
fi

# The oldest supported Rust builds the crate and gives the same output.
msrv="$(sed -n 's/^rust-version = "\(.*\)"/\1/p' Cargo.toml)"
if quiet cargo "+$msrv" --version; then
    for features in "" "--all-features" "--no-default-features"; do
        # shellcheck disable=SC2086
        CARGO_TARGET_DIR=target/msrv quiet cargo "+$msrv" check --lib $features
        report $? "Rust $msrv builds [$features]"
    done
    CARGO_TARGET_DIR=target/msrv quiet cargo "+$msrv" test --test snapshot --test anyascii --test context --test greek --test icao --test icao_modes --test reading --test name --test measured
    report $? "Rust $msrv gives the same output"
else
    report 1 "Rust $msrv (run: rustup toolchain install $msrv --profile minimal)"
fi

if quiet cargo deny --version; then
    quiet cargo deny check licenses; report $? "licenses"
else
    report 1 "licenses (run: cargo install cargo-deny --locked)"
fi

# The generator is deterministic, and its output is checked in.
before="$(cat Cargo.toml src/generated_*.rs src/generated/* tests/data/* | sha256sum)"
quiet python3 -B tools/generate.py
after="$(cat Cargo.toml src/generated_*.rs src/generated/* tests/data/* | sha256sum)"
[ "$before" = "$after" ]; report $? "generated files are up to date"

# The Wade-Giles table in src/wade_giles.rs is the one that its script
# derives, and agrees with the table of Taiwan's Bureau of Consular Affairs.
quiet python3 -B tools/wade_giles.py; report $? "the Wade-Giles table matches its source"

# A release build of the proof links only if no panic is reachable.
PROOFS=(
    ""
    "--no-default-features"
    "--no-default-features --features text-transliterate/de"
    "--no-default-features --features text-transliterate/ru"
    "--no-default-features --features text-transliterate/all-scripts"
    "--no-default-features --features text-transliterate/all-locales"
)
for features in "${PROOFS[@]}"; do
    # shellcheck disable=SC2086
    (cd proofs/no-panic && quiet cargo build --release --locked $features); report $? "no-panic proof [$features]"
done
# The proof must reject a function that can panic, or it proves nothing.
canary="$(cd proofs/no-panic && cargo build --release --locked --features canary 2>&1)"
if [ $? -ne 0 ] && grep -qF 'detected panic in function `canary`' <<< "$canary"; then
    report 0 "no-panic proof rejects a panic"
else
    report 1 "no-panic proof rejects a panic"
fi

exit "$failed"
