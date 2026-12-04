#!/usr/bin/env python3
"""Counts how people spell their names in Latin letters, from Wikipedia.

A one-time count, not a part of the generator. It made the samples
`tests/data/arabic-name-spellings.tsv`, `persian-name-spellings.tsv`,
`hebrew-name-spellings.tsv`, and `measured-tamil.tsv`, and needs the network.

For every article in some categories of the English Wikipedia it takes the
English title and the title of the same article in another language (its
interlanguage link), and cuts the two into words. The English title of a
living person is the spelling that the person uses, and the other title is
the name in its own script.

    python3 tools/wikipedia_names.py fetch LANGUAGE RAW CATEGORY...
    python3 tools/wikipedia_names.py words RAW FIRST LAST OUT [--arabic-pairs]

`fetch` writes one line per article to RAW: category, English title, title
in LANGUAGE (`ar`, `fa`, `he`, `ta`). `words` cuts those lines into words
and writes OUT. FIRST and LAST are the code points of the script's block, in
hexadecimal: `0600 06FF` for Arabic and Persian, `0590 05FF` for Hebrew,
`0B80 0BFF` for Tamil.

A title is dropped if it has another number of words in the two languages,
or an initial in one and a whole word in the other. A word is dropped if it
is an initial, if it has a character outside the block, or if its English
side has anything but letters. Nothing else is filtered: a word of a name
that is translated or missing in one title pairs with the wrong word, so the
counts hold some pairs that are not the same name. The generator
(`name_spellings.py`) keeps a spelling only if several titles have it.

With `--arabic-pairs`, two words of an Arabic title are one name where the
first is `عبد` (`عبد الله`, Abdullah) or the second is `الدين` (`نور الدين`,
Noureddine). English writes such a name as one word more often than as two,
so a title with one has fewer words in English. The pair is counted under
its two words with a space between them, and its spelling is the one
English word, or the two (a hyphen between them counts as a space). Where
English has two words, each word is counted on its own as well. A title
with as many words in both languages is dropped if its English word for
`عبد` has more than six letters: it is the whole name, as in "Abdullah Al
Thani", and the words do not stand beside their own.

Each line of OUT is a word, its most frequent English spelling, the number
of titles with the word, and every spelling with its count, with a comma
and a space between two spellings.
"""

import collections
import json
import re
import sys
import time
import unicodedata
import urllib.parse
import urllib.request

API = "https://en.wikipedia.org/w/api.php?"
AGENT = "transliteration-sample/1.0 (research script)"


def get(parameters):
    """One answer of the API. Wikipedia limits how fast a client may ask."""
    request = urllib.request.Request(API + urllib.parse.urlencode(parameters), headers={"User-Agent": AGENT})
    for attempt in range(8):
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                return json.load(response)
        except OSError as error:
            print("retry", error, file=sys.stderr, flush=True)
            time.sleep(5 * (attempt + 1))
    raise SystemExit("no answer")


def fetch(language, out, categories):
    """Writes the title pairs of every article in `categories`."""
    with open(out, "w", encoding="utf-8") as output:
        for category in categories:
            pairs = {}
            parameters = {
                "action": "query", "format": "json", "generator": "categorymembers",
                "gcmtitle": "Category:" + category, "gcmlimit": "500", "gcmnamespace": "0",
                "prop": "langlinks", "lllang": language, "lllimit": "500",
            }
            more = {}
            while True:
                data = get({**parameters, **more})
                for page in data.get("query", {}).get("pages", {}).values():
                    for link in page.get("langlinks", []):
                        pairs[page["title"]] = link["*"]
                if "continue" not in data:
                    break
                more = data["continue"]
                time.sleep(1.5)
            print(category, len(pairs), file=sys.stderr, flush=True)
            time.sleep(1.5)
            for english, other in sorted(pairs.items()):
                output.write(f"{category}\t{english}\t{other}\n")


def title_words(title):
    """The words of a title, without what stands in brackets."""
    title = re.sub(r"\s*\(.*?\)", "", title)
    return [word for word in re.split(r"[\s,]+", title) if word]


def initial(word):
    """Whether `word` is an initial: `M.`, or one letter."""
    letters = [scalar for scalar in word.replace(".", "") if unicodedata.category(scalar)[0] == "L"]
    return "." in word or len(letters) <= 1


def arabic_pairs(theirs):
    """The words of an Arabic title, with the two words of a name of `عبد`
    or of `الدين` as one item, and whether there is such an item."""
    joined = []
    index = 0
    while index < len(theirs):
        pair = theirs[index:index + 2]
        if len(pair) == 2 and (pair[0] == "عبد" or pair[1] == "الدين"):
            joined.append(" ".join(pair))
            index += 2
        else:
            joined.append(theirs[index])
            index += 1
    return joined, len(joined) != len(theirs)


def words(raw, first, last, out, pairs=False):
    """Cuts the title pairs of `raw` into words and counts the spellings."""
    counts = collections.defaultdict(collections.Counter)
    seen = set()
    titles = 0
    for line in open(raw, encoding="utf-8"):
        _, english, other = line.rstrip("\n").split("\t")
        if english in seen:
            continue
        seen.add(english)
        ours, theirs = title_words(english), title_words(other)
        joined, has_pair = arabic_pairs(theirs) if pairs else (theirs, False)
        if has_pair and len(ours) == len(theirs):
            # English writes the pair as two words too. Count it as a pair
            # here, and its two words on their own below.
            index = 0
            found = []
            for item in joined:
                if " " in item:
                    found.append((item, ours[index:index + 2]))
                    index += 2
                else:
                    index += 1
            # `Abdullah Al Thani` has as many words as `عبد الله آل ثاني`
            # by chance of another word. `عبد` with the article of the
            # next word is six letters at most, as in `Abdoul`.
            if any(item.startswith("عبد ") and len(spelled[0]) > 6 for item, spelled in found):
                continue
            for item, spelled in found:
                spelling = " ".join(spelled)
                if re.fullmatch(r"[A-Za-z]+ [A-Za-z]+", spelling):
                    counts[item][spelling] += 1
        elif has_pair and len(ours) == len(joined):
            theirs = joined
        if len(ours) != len(theirs):
            continue
        if any(initial(a) != initial(b) for a, b in zip(ours, theirs)):
            continue
        titles += 1
        for spelling, word in zip(ours, theirs):
            if initial(spelling):
                continue
            if not all(first <= ord(scalar) <= last or scalar in "\u200c\u200d " for scalar in word):
                continue
            if " " in word:
                # `Abdul-Rahman` is the two words `Abdul Rahman`.
                spelling = spelling.replace("-", " ")
                if not re.fullmatch(r"[A-Za-z]+( [A-Za-z]+)?", spelling):
                    continue
            elif not re.fullmatch(r"[A-Za-z]+", spelling):
                continue
            counts[word][spelling] += 1
    with open(out, "w", encoding="utf-8") as output:
        for word, spellings in sorted(counts.items()):
            best, _ = spellings.most_common(1)[0]
            listed = ", ".join(f"{spelling}:{count}" for spelling, count in spellings.most_common())
            output.write(f"{word}\t{best}\t{sum(spellings.values())}\t{listed}\n")
    print(titles, "titles,", len(counts), "words", file=sys.stderr)


def main(arguments):
    if len(arguments) >= 4 and arguments[0] == "fetch":
        fetch(arguments[1], arguments[2], arguments[3:])
    elif len(arguments) in (5, 6) and arguments[0] == "words" and arguments[5:] in ([], ["--arabic-pairs"]):
        words(arguments[1], int(arguments[2], 16), int(arguments[3], 16), arguments[4], len(arguments) == 6)
    else:
        print(__doc__, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
