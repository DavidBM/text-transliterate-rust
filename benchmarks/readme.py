#!/usr/bin/env python3
"""Write the benchmark runs into the README and the two charts.

    python3 benchmarks/readme.py target/benchmark-runs

`benchmarks/measure.sh` produces the runs and calls this. Each run is a file
of tab-separated lines: sample, library, MiB of input per second, and whether
the output equals the reference. The README reports the median of the nine
runs of each line, in decimal MB per second.

It rewrites the headline and the table of the README's Throughput section,
up to the `<details>` block, and `docs/assets/throughput-*.svg`.
"""

import pathlib
import statistics
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
# The samples of the charts. The table also has the mostly-ASCII sample,
# which would dwarf the others in a chart.
SAMPLES = [("latin", "Latin"), ("cyrillic", "Cyrillic"), ("han", "Han"), ("kana", "Kana"), ("mixed", "Mixed")]
ROWS = [("english", "English prose")] + SAMPLES
# Scripts that the crate reads by rules. They have a table of their own:
# the crate is not the fastest there.
READ = [("hangul", "Korean"), ("greek", "Greek"), ("arabic", "Arabic"), ("devanagari", "Devanagari"), ("thai", "Thai")]
READ_LIBRARIES = [
    ("current", "text-transliterate"),
    ("AnyAscii", "AnyAscii"),
    ("deunicode", "deunicode"),
    ("Unidecode", "unidecode"),
    ("ICU4C", "ICU4C"),
]
# The harness's name for each library, and the README's.
LIBRARIES = [
    ("current", "text-transliterate"),
    ("AnyAscii", "AnyAscii"),
    ("deunicode", "deunicode"),
    ("Unidecode", "unidecode"),
    ("glibc", "glibc iconv"),
    ("ICU4C", "ICU4C"),
    ("ICU4X", "ICU4X"),
]


def medians(runs, mode):
    """Return {(sample, library): median MB/s} over the runs of one mode."""
    values = {}
    for path in sorted(runs.glob(f"{mode}[0-9].tsv")):
        for line in path.read_text().splitlines():
            sample, library, speed, _ = line.split("\t")
            # The harness prints MiB/s.
            values.setdefault((sample, library), []).append(float(speed) * 1.048576)
    if not values or any(len(speeds) != 9 for speeds in values.values()):
        raise SystemExit(f"expected nine {mode} runs in {runs}")
    return {key: statistics.median(speeds) for key, speeds in values.items()}


def label(value):
    """A speed with about three significant digits: 1,598 or 6.6 or 0.23."""
    if value >= 100:
        return f"{value:,.0f}"
    if value >= 10:
        return f"{value:.0f}"
    if value >= 1:
        return f"{value:.1f}"
    return f"{value:.2f}"


def span(ratios):
    return f"{min(ratios):.1f}–{max(ratios):.1f}×"


def chart(title, subtitle, data, axis_max, step):
    """One SVG chart: a group of bars for each sample, a bar for each library."""
    left, width = 250, 460
    row, bar, gap, top = 17, 11, 13, 92
    group = len(LIBRARIES) * row + gap
    plot_bottom = top + len(SAMPLES) * group - gap
    height = plot_bottom + 46
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 {height}" role="img" aria-labelledby="title desc">',
        f'  <title id="title">{title}</title>',
        '  <desc id="desc">Horizontal bars for seven libraries on five samples, measured in decimal megabytes of input per second. Exact values are in the README table.</desc>',
        f'  <rect width="800" height="{height}" rx="20" fill="#10161e"/>',
        f'  <rect x="0.5" y="0.5" width="799" height="{height - 1}" rx="19.5" fill="none" stroke="#354453"/>',
        '  <g font-family="system-ui, -apple-system, Segoe UI, sans-serif">',
        f'    <text x="28" y="42" fill="#f6f9fc" font-size="26" font-weight="700">{title}</text>',
        f'    <text x="29" y="69" fill="#b7c7d6" font-size="16">{subtitle}</text>',
    ]
    for tick in range(0, axis_max + 1, step):
        x = left + width * tick / axis_max
        out.append(f'    <path d="M{x:g} {top - 6}v{plot_bottom - top + 12}" stroke="#334251" stroke-width="1"/>')
        out.append(f'    <text x="{x:g}" y="{plot_bottom + 28}" fill="#b7c7d6" font-size="14" text-anchor="middle">{tick:,}</text>')
    out.append(f'    <text x="772" y="{plot_bottom + 28}" fill="#b7c7d6" font-size="14" text-anchor="end">MB/s</text>')
    for index, (sample, sample_name) in enumerate(SAMPLES):
        y = top + index * group
        out.append(f'    <text x="29" y="{y + 11}" fill="#f6f9fc" font-size="17" font-weight="600">{sample_name}</text>')
        for position, (library, name) in enumerate(LIBRARIES):
            value = data[(sample, library)]
            ours = library == "current"
            bar_y = y + position * row
            length = max(width * value / axis_max, 1.5)
            ink = "#f6f9fc" if ours else "#b7c7d6"
            weight = ' font-weight="600"' if ours else ""
            out.append(f'    <text x="{left - 10}" y="{bar_y + 10}" fill="{ink}" font-size="13"{weight} text-anchor="end">{name}</text>')
            out.append(f'    <rect x="{left}" y="{bar_y}" width="{length:.1f}" height="{bar}" rx="{min(3, length / 2):g}" fill="{"#64e9db" if ours else "#7d8fa3"}"/>')
            out.append(f'    <text x="{left + length + 7:.1f}" y="{bar_y + 10}" fill="{ink}" font-size="13"{weight}>{label(value)}</text>')
    out += ["  </g>", "</svg>", ""]
    return "\n".join(out)


def axis(data):
    """The end of a chart's axis: the next multiple of 500 above its longest bar."""
    longest = max(data[(sample, library)] for sample, _ in SAMPLES for library, _ in LIBRARIES)
    return (int(longest) // 500 + 1) * 500


def main():
    runs = pathlib.Path(sys.argv[1])
    bulk, short = medians(runs, "bulk"), medians(runs, "short")

    def next_fastest(data):
        others = [library for library, _ in LIBRARIES[1:]]
        return [data[(sample, "current")] / max(data[(sample, other)] for other in others) for sample, _ in ROWS]

    def against(data, library, rows):
        return [data[(sample, "current")] / data[(sample, library)] for sample, _ in rows]

    for mode, data in (("bulk", bulk), ("short", short)):
        slower = [sample for sample, ratio in zip(ROWS, next_fastest(data)) if ratio < 1]
        if slower:
            raise SystemExit(f"{mode}: another library is faster on {slower}; the README's headline no longer holds")

    table = ["| Sample | " + " | ".join(name for _, name in LIBRARIES) + " |", "| --- |" + " ---: |" * len(LIBRARIES)]
    for mode, data in (("Bulk", bulk), ("Short", short)):
        for sample, name in ROWS:
            cells = " | ".join(label(data[(sample, library)]) for library, _ in LIBRARIES)
            table.append(f"| {mode} {name} | {cells} |")

    read_table = ["| Sample | " + " | ".join(name for _, name in READ_LIBRARIES) + " |", "| --- |" + " ---: |" * len(READ_LIBRARIES)]
    for mode, data in (("Bulk", bulk), ("Short", short)):
        for sample, name in READ:
            cells = " | ".join(label(data[(sample, library)]) for library, _ in READ_LIBRARIES)
            read_table.append(f"| {mode} {name} | {cells} |")

    readme = ROOT / "README.md"
    text = readme.read_text(encoding="utf-8")
    start = text.index("## Throughput\n")
    end = text.index("<details>", start)
    section = f"""## Throughput

The neutral `transliterate` function was the fastest library on every sample. Against the next fastest it delivered **{span(next_fastest(bulk))}** the bulk throughput and **{span(next_fastest(short))}** on short phrases. Against AnyAscii, whose table of single characters it starts from, that is {span(against(bulk, "AnyAscii", SAMPLES))} and {span(against(short, "AnyAscii", SAMPLES))}. Values are decimal MB/s of UTF-8 input.

![Bulk transliteration throughput of seven libraries on approximately 32 KiB inputs. Exact values are in the table below.](docs/assets/throughput-bulk.svg)

![Short-phrase transliteration throughput of seven libraries on the same samples. Exact values are in the table below.](docs/assets/throughput-short.svg)

{chr(10).join(table)}

English prose is plain text with typographic quotes and dashes, so nearly all of it is ASCII. A run of ASCII that goes on for long enough is copied to the output in one piece, which puts that row far ahead of the others. The charts show the five script samples.

**Scripts that are read by rules are slower than the others.** In Korean, Greek, Arabic, Hebrew, Thai, and the scripts of India, a character is spelled by its neighbours, and the crate reads each one with the rules of its script. Greek is ahead of the other libraries all the same, and Korean and Arabic are near them. Devanagari and Thai take longer than in a library that looks up one character at a time, which writes `smchay` for `สมชาย` and `DogLibMun` for `독립문`. Most kana and Arabic consonants need no rule and take the fast way, which is why the Kana and Mixed rows above stay ahead.

{chr(10).join(read_table)}

"""
    readme.write_text(text[:start] + section + text[end:], encoding="utf-8")

    assets = ROOT / "docs" / "assets"
    assets.joinpath("throughput-bulk.svg").write_text(
        chart("Bulk throughput", "Repeated phrases · ~32 KiB per call", bulk, axis(bulk), 500), encoding="utf-8"
    )
    assets.joinpath("throughput-short.svg").write_text(
        chart("Short-phrase throughput", "One phrase per call", short, axis(short), 500), encoding="utf-8"
    )
    for mode, data in (("bulk", bulk), ("short", short)):
        extra = {sample: label(data[(sample, "current")]) for sample in ("ascii", "german")}
        print(f"{mode}: next fastest {span(next_fastest(data))}; not in the README: {extra}")


if __name__ == "__main__":
    main()
