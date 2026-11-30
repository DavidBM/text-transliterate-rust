#!/usr/bin/env bash
# Measures the throughput figures of the README and rewrites them.
#
#     benchmarks/measure.sh
#
# One build is a poor estimate: the same source, placed differently in
# memory, moves a result by up to 20%. So this builds the harness three
# times, with functions aligned to 16, 32, and 64 bytes, runs each build
# three times, and reports the median of the nine runs.
#
# The README table has seven libraries, two of which are system libraries:
#   - ICU4C: set RUST_ICU_MAJOR_VERSION_NUMBER, and RUST_ICU_LINK_SEARCH_DIR
#     and LD_LIBRARY_PATH when the libraries are outside the default paths.
#   - glibc iconv: needs Linux with glibc.
# Set CORE to the logical CPU to run on (default 3). Close other programs:
# anything else that runs on the machine shows up in the figures.
set -eu
cd "$(dirname "$0")/.."

runs=target/benchmark-runs
manifest=benchmarks/compare/Cargo.toml
core="${CORE:-3}"

for alignment in 4 5 6; do
    CARGO_TARGET_DIR="target/benchmark-$alignment" \
        RUSTFLAGS="-C llvm-args=-align-all-functions=$alignment" \
        cargo build --quiet --release --locked --manifest-path "$manifest" --features icu4c,glibc-iconv
done

rm -rf "$runs"
mkdir -p "$runs"
run=0
for _ in 1 2 3; do
    for alignment in 4 5 6; do
        run=$((run + 1))
        binary="target/benchmark-$alignment/release/transliteration-comparison"
        taskset -c "$core" "$binary" > "$runs/bulk$run.tsv"
        SHORT=1 taskset -c "$core" "$binary" > "$runs/short$run.tsv"
    done
done

python3 -B benchmarks/readme.py "$runs"
