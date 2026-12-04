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

## 8.0.1 (2026-12-04)

### Output

No change.

### Documentation

- Credit Wikipedia article titles as the source of the Arabic, Persian, and
  Hebrew name spelling counts and link to the samples.
- Clarify the 8.0 performance note for `NameTransliterator`. The measured
  speedup applies to the ASCII fast path.

## 8.0.0 (2026-12-04)

This release changes the spelling of Greek outside the locale `el`, of
Korean, of katakana with the long vowel mark, and of Tamil, and what
`NameTransliterator` writes for Arabic, Persian, and Hebrew names.
Re-convert stored text in those scripts when you upgrade.

### Output

Every change below is in `tests/data/reading-*.tsv` or
`tests/data/names-people.tsv` with examples.

**In every profile**

| Script | Before | Now | Rule |
| --- | --- | --- | --- |
| Greek | `Γεωργίου` `Georgioy`, `Σταύρος` `Stayros`, `Ευάγγελος` `Eyaggelos`, `Μπάμπης` `Mpampis` | `Georgiou`, `Stavros`, `Evangelos`, `Bampis` | The pairs of letters of ELOT 743 are read in every profile: `ου`, `αυ` `ευ` `ηυ`, `γγ` `γξ` `γχ`, and `μπ` at the start and the end of a word. Greek is the one language written in these letters, and the spelling letter by letter was right in none. The locale `el` is unchanged, and the other profiles now give what it gives |
| Hangul | `종로구` `JongRoGu`, `신라` `SinRa`, `독립문` `DokRipMun`, `한국어` `HanGukEo` | `Jongnogu`, `Silla`, `Dongnimmun`, `Hangugeo` | A run of syllables is a word, and the sound changes between its syllables are written, as chapter 3, clause 1 of the Revised Romanization says: a final before a vowel moves to it, `k t p` before `ㄴ ㅁ` are `ng n m`, `ㄹ` after a consonant is `n`, `ㄴ` and `ㄹ` that meet are `ll`, and `ㄷ ㅌ` before `이` are `j ch`. 7.0 spelled every syllable on its own, which is the rule for the name of a person |
| | `서울` `SeoUl`, `대한민국` `DaeHanMinGuk` | `Seoul`, `Daehanminguk` | A word has one capital, at its start |
| | `박민수` `BakMinSu`, `한복남` `HanBokNam` | `Bangminsu`, `Hanbongnam` | The same rule reaches the name of a person where it goes through `Transliterator`, which cannot know that the text is a name. Tell it with the new `Content::Names`, and it reads a name a syllable at a time, with one capital: `Bakminsu`, `Hanboknam`. `NameTransliterator` and `Icao9303` do so as before: `Bakminsu`, `BAKMINSU` |
| Japanese kana | `ユーコ` `yuko`, `サトー` `sato`, `ラーメン` `ramen`, `コーヒー` `kohi` | `yuuko`, `satoo`, `raamen`, `koohii` | The long vowel mark `ー` repeats the vowel before it, in katakana, hiragana, and the half-width forms. It was left out, so `ユーコ` and `ゆうこ` had two spellings. A mark with no vowel before it is still not written |
| Tamil | `முருகன்` `murukan`, `ஆறுமுகம்` `arumukam`, `நாகராஜன்` `nakarajan` | `murugan`, `arumugam`, `nagarajan` | `க` between vowels is `g`. It stays `k` in Kumar, Krishnan, and Sekar inside a name, and is `h` in Maha and Mahe at the start of a word and in Mohan. Measured on 870 words of the names of Tamil politicians (`tests/data/measured-tamil.tsv`): 303 have their most frequent spelling, from 275 |

**In a locale**

| Locale | Before | Now | Rule |
| --- | --- | --- | --- |
| `ko` | `金敏俊` `GimMinJun`, `獨立門` `DokRipMun`, `서울特別市` `SeoUlTeukByeolSi` | `Gimminjun`, `Dongnimmun`, `Seoulteukbyeolsi` | Han characters and Hangul are syllables of one word, with its sound changes and one capital |

**`NameTransliterator`**

| Names | Before | Now | Rule |
| --- | --- | --- | --- |
| Arabic without vowel marks | `محمد` `Mhmd`, `حسين` `Hsin`, `يوسف` `Yusf`, `فاطمة` `Fatmah` | `Mohamed`, `Hussein`, `Youssef`, `Fatima` | A common name has the spelling that most of its bearers use, and the `_variants` methods give the others: `Mohamed`, `Mohammed`, `Mohammad`, `Mohamad`, `Muhammad`. The table has 537 names, counted in the names of 11,005 people from 18 Arab countries (`tests/data/arabic-name-spellings.tsv`). A name that is not in it is spelled from its letters, as before. So is a word with vowel marks: `مُحَمَّد` is `Muhammad` |
| | `عبد الله` `Bd Allah`, `عبد الرحمن` `Bd Alrhmn`, `نور الدين` `Nur Aldin` | `Abdullah`, `Abdulrahman`, `Noureddine` | `عبد` with the word after it, and a word with `الدين` after it, are one name, also where they are typed as one word. Further spellings: `Abdulla`, `Abdallah`, `Abdel Rahman` |
| Persian, locale `fa` | `محمد` `Mhmd`, `حسین` `Hsin`, `رضا` `Rza` | `Mohammad`, `Hossein`, `Reza` | The same for the names of Iranians, who spell the names they share with the Arabs in their own way. 152 names, from 2,512 people (`tests/data/persian-name-spellings.tsv`) |
| Hebrew without points | `יוסף` `Yvsf`, `דוד כהן` `Dvd Khn`, `משה` `Mshh` | `Yosef`, `David Cohen`, `Moshe` | The same for Hebrew: 246 names, from the names of 3,279 Israelis (`tests/data/hebrew-name-spellings.tsv`) |
| Japanese in kana | `サトー` `Sato` | `Satoo`, and further `Sato`, `Satoh`, `Satou` | A name with the long vowel mark has the spellings of a long vowel, and the one that hiragana would give |
| A custom rule for a part of a name | `山田さとう` with the rule `山田` to `yamada`: `Yamadasatou` only | `Yamadasatou`, `Yamadasato`, `Yamadasatoh` | The part of the name that no rule spells keeps its spellings |

**`Icao9303`, lenient**

| Names | Before | Now | Rule |
| --- | --- | --- | --- |
| Greek, in a locale other than `el` | `Ευάγγελος` `EYAGGELOS`, `Παύλος` `PAYLOS` | `EVANGELOS`, `PAVLOS` | A lenient converter writes this crate's spelling for a letter outside the tables of the standard, and that spelling changed. `Icao9303::new("el")` is unchanged |
| Kana, Tamil | `サトー` `SATO`, `முருகன்` `MURUKAN` | `SATOO`, `MURUGAN` | The same |

The spelling of a single character on its own did not change, and neither
did `tests/data/anyascii-differences.tsv`.

### Added

- **`Content` and `Transliterator::with_content`**: the caller says what
  the text is. `Content::Text` is the default. With `Content::Names` the
  plain converter reads Korean a syllable at a time, as the standard does
  for the name of a person: `박민수` is `Bakminsu`, where text gives
  `Bangminsu`. Nothing else changes: digits and punctuation stay, and no
  other script depends on it. Use it for a field that holds a name where
  `NameTransliterator` does too much, and keep the default for addresses.
- **`NameTransliterator::with_rules` takes a reading in another script.**
  The replacement of a rule can be kana, or any text the crate reads:
  `("佐藤", "さとう")`. The reading is converted like the rest of the
  name, with every spelling in use: `Satou`, `Sato`, `Satoh`. A dictionary
  of name readings can be passed as it is. The rules of 7.0, with ASCII
  replacements, work as before. `with_rules` no longer returns
  `CustomRuleError::NonAsciiOutput`; `Transliterator::with_rules` still
  does.
- **Tables of Arabic, Persian, and Hebrew names** for `NameTransliterator`,
  as listed above. `tools/wikipedia_names.py` counts the spellings and
  `tools/name_spellings.py` chooses from the counts.
- **The snapshot of the output** (`tests/snapshot.rs`) covers every pair of
  Greek letters and the pairs of Hangul syllables that show each sound
  change.
- **The benchmark has a Korean and a Greek sample**, and the comparison
  table of the README a Greek row.

### Changed

- **Korean and Greek text is slower than in 7.0.** Each Hangul syllable
  and each Greek letter that can start or end a pair is now read in code,
  where 7.0 took it from a table. On the benchmark's machine Korean converts
  at about 630 MB/s and Greek at about 900, where one build of 7.0 measured
  about 1,500 for both. The benchmark has a sample of each, and the README
  lists them with the other scripts that are read by rules.
- **Arabic and Devanagari text is faster**, with the same output: about
  565 MB/s and 370 on the benchmark's machine, where 7.0 measured 264 and
  222. Hebrew text without points converts about twice as fast. Thai is
  as before.
- **`NameTransliterator` has a fast path for ASCII alphabetic words** in
  `given` and `family` when no custom rules are set. In a pinned-CPU test
  across three function alignments, `given` took 25 ns for `Sean` and 47 ns
  for `Mary Anne`, down from 71 ns and 137 ns in 7.0. The three samples
  with accents were within the benchmark's roughly 20% noise range.
- **A locale is faster**, with the same output. In 7.0 a locale took every
  character through the general loop. Now it takes there only the
  characters that it spells in its own way, and the rest go the way of the
  neutral profile. A letter that a standard writes in one way wherever it
  stands comes from a table, and the standard is asked about the others:
  in Ukrainian `з`, `є`, `ї`, `й`, `ю`, `я` and the capitals of two
  letters. On the benchmark's machine, in MB/s, for text of the locale's
  own language:

  | Locale | 7.0 | Now |
  | --- | ---: | ---: |
  | `uk` | 107 | 590 |
  | `el` | 115 | 630 |
  | `ru`, `mk` | 145 | 740 |
  | `bg` | 131 | 470 |
  | `sr`, `mn` | 135 | 390 |
  | `ka` | 202 | 740 |
  | `hy` | 115 | 300 |
  | `fa` | 76 | 445 |
  | `mr`, `sa` | 120 | 350 |
  | `ko`, Hangul | 130 | 640 |
  | `ja`, kana | 67 | 500 |
  | `de` | 990 | 1,220 |
  | `sv`, `da` | 750 to 830 | 1,300 to 1,500 |

  Each figure is the median of three builds, and moves by a fifth from one
  build to the next. A locale that reads Han characters gains nothing on
  them: `yue` and `zh-HK` convert Chinese text at about 100 MB/s, as
  before, and `ja` a text of kanji alone at about 200. `ko` converts text
  that mixes Han characters and Hangul at about 40 MB/s, where 7.0 measured
  55, because it now reads them as the syllables of one word.
- **The first spelling of an Arabic name is the most frequent one of the
  sample**, which is of Wikipedia's articles: many footballers, and many
  people of the Maghreb. `محمد` is `Mohamed` first and `Muhammad` fifth.
  Search with all the spellings.

### Known limits

- Korean: no hyphen is written before the unit of an address. `종로구` is
  `Jongnogu`, and the standard allows `Jongno-gu`. A sound that Korean
  adds between the parts of a compound is not written: `학여울` is
  `Hagyeoul`, and the standard has `Hangnyeoul`.
- Tamil writes `k` and `g`, `t` and `d`, `p` and `b` with one letter each.
  At the start of a word no rule can choose: `கணேசன்` is `kanesan`, and
  the name is Ganesan.
- An Arabic or Hebrew name that is not in the tables is still spelled
  without its short vowels: `نتنياهو` is `Ntnyahu` and `נתניהו` is
  `Ntnyhv`. The tables hold 62% of the words of the Arabic sample's own
  names, 37% of the Persian, and 46% of the Hebrew.
  `Transliterator` does not use the tables: in ordinary text a word such as
  `علي` is not always a name.

## 7.0.0 (2026-12-01)

This release changes the spelling of text in Japanese, Korean, Chinese,
Arabic, Persian, Hebrew, Thai, Armenian, and the scripts of India, and of
several locales. Re-convert stored text in those scripts when you upgrade.

Before this release the crate spelled these scripts one character at a
time, from the table of AnyAscii. That is wrong where a character is spelled by its
neighbours, and it gave `kiyouko` for `きょうこ`, `Bag` for `박`, and `vijy`
for `विजय`. The rule from this release on: the neutral profile departs from
AnyAscii where AnyAscii is wrong for every language that writes the script,
and a locale writes what a reader of its language expects.

### Output

Every change below is in `tests/data/reading-*.tsv` with examples, which
`tests/reading.rs` checks line by line. `tests/data/anyascii-differences.tsv`
lists every single character that the neutral profile now spells
differently from AnyAscii, with the reason.

**In every profile**

| Script | Before | Now | Rule |
| --- | --- | --- | --- |
| Japanese kana | `きょうこ` `kiyouko`, `ジョン` `jiyon` | `kyouko`, `jon` | a small `ゃ ゅ ょ` after a kana in `i` |
| | `ファ` `fua`, `ティ` `tei`, `ヴァ` `vua` | `fa`, `ti`, `va` | a small vowel in the pairs that write foreign sounds |
| | `がっこう` `gatkou`, `あっ` `at` | `gakkou`, `a` | `っ` doubles the consonant after it, and is not written where none follows |
| | `ﾔﾏﾀﾞ` `yamata'`, `か` + U+3099 `ka'` | `yamada`, `ga` | a voicing mark changes the kana before it |
| | `いすゞ` `isu-'`, `こゝろ` `ko-ro` | `isuzu`, `kokoro` | an iteration mark repeats the kana before it |
| | `ジョン・スミス` `jiyon-sumisu` | `jon sumisu` | the dot between two words is a space |
| Han | `佐々木` `Zuo-Mu` | `ZuoZuoMu` | `々` repeats the character before it |
| | `吕` `Lu`, `女` `Nu` (131 characters) | `Lyu`, `Nyu` | Mandarin `lü` and `nü` are written with `yu`, as on a Chinese passport (GB/T 28039-2011). `lüe` and `nüe` stay `Lue` and `Nue`, as the passport rule of 2021 has them |
| Hangul | `박` `Bag`, `옷` `Os`, `꽃` `Kkoch`, `라` `La` (8,148 of the 11,172 syllables) | `Bak`, `Ot`, `Kkot`, `Ra` | a syllable is spelled as it sounds, by the Revised Romanization: its final consonant as at the end of a word, and an initial `ㄹ` as `r` |
| | `ᄇ` `ᅡ` `ᆨ` (the letters of `박` in normalization form D) `bag` | `Bak` | letters that make a syllable are read as that syllable |
| | `ㅇ` *nothing* | `ng` | the letter on its own |
| Arabic | `فاطمة` `ftmh`, `رضا` `rd` | `fatmah`, `rda` | alif is the long vowel `a`, and a last `ة` is `ah` |
| | `مُحَمَّد` `muhamad` | `muhammad` | shadda doubles its consonant |
| | `أحمد` `'hmd`, `إبراهيم` `'brhym` | `ahmd`, `ibrahim` | a hamza at the start of a word is not written, and its seat tells the vowel |
| | `يوسف` `ywsf` | `yusf` | without vowel marks, `و` and `ي` between consonants are the long vowels `u` and `i` |
| Hebrew | `בּ` `v`, `כּ` `kh`, `פּ` `f` | `b`, `k`, `p` | the dot that hardens a letter is read |
| | `שָׁלוֹם` `sahlvom`, `יוֹסֵף` `yvosef` | `shalom`, `yosef` | a letter is read with all of its points, in any order |
| | `ש` `s`, `דוד כהן` `dvd khhn`, `פרץ` `frts` | `sh`, `dvd k'hn`, `prts` | without points: `ש` is `sh`, and `ב כ פ` at the start of a word are `b k p` |
| The scripts of India | `विजय` `vijy`, `शर्मा` `srma`, `लक्ष्मी` `lksmi` | `vijay`, `sharma`, `lakshmi` | a consonant carries the vowel `a` unless a sign says otherwise; the letters are those of the Hunterian system |
| | `राम` `ram`, `कृष्ण` `krsn`, `सिंह` `simh` | `ram`, `krishna`, `singh` | the vowel that is written by no sign is silent at the end of a word, and in some places inside one |
| | `রবীন্দ্রনাথ` `rbindrnath`, `தமிழ்` `tmil` | `rabindranath`, `tamil` | the same for Bengali, Gurmukhi, Gujarati, Oriya, Tamil, Telugu, Kannada, and Malayalam, each with its own habits |
| Thai | `เทพ` `ethph`, `ไทย` `aithy`, `โชค` `ochkh` | `thep`, `thai`, `chok` | a vowel that is written in front of its consonant is read after it |
| | `สมชาย` `smchay`, `ประยุทธ์` `prayuthth`, `สุวรรณ` `suwrrn` | `somchai`, `prayut`, `suwan` | the Royal Thai General System: a consonant is spelled by its place in the syllable, a vowel that is not written is `a` or `o`, and the silencing mark is obeyed. A hyphen stands where the system needs one: `สะอาด` is `sa-at`. Thirty-six word parts of Pali and Sanskrit are read as words, with the vowel that joins them to the next part: `เพชรบุรี` is `phetchaburi` |
| Armenian | `Արտուր` `Artowr` | `Artur` | `ու` is one vowel |

**In a locale**

| Locale | Before | Now | Source |
| --- | --- | --- | --- |
| `ja` | `山田` `ShanTian` | unmapped: `??`, and an error from `try_transliterate` | no rule can tell the reading of a kanji; the neutral profile still gives the Mandarin reading |
| `ko` | `金敏俊` `JinMinJun`, `李` `Li`, `林` `Lin` | `GimMinJun`, `I`, `Im` | Han characters in their Korean reading (Unihan, kHangul), with the initial sound rule of the Korean orthography. A character without a Korean reading is unmapped |
| `zh-HK`, `yue` | `陳` `Chen`, `黃` `Huang`, `吳` `Wu` | `Chan`, `Wong`, `Ng` | Han characters in Cantonese (Unihan, kCantonese), as the Hong Kong government spells names. A character without a Cantonese reading is unmapped |
| `fa` | `رضا` `rd`, `وحيد` `whyd`, `ثامر` `thmr` | `rza`, `vhid`, `samr` | the Arabic script as Persian reads it: `ض ذ ظ` are `z`, `ث` is `s`, `و` is `v` |
| `ru` | `Наталья` `Natal'ya`, `Подъячев` `Pod'yachev` | `Natalya`, `Podyachev` | no apostrophe for the soft and the hard sign |
| `bg` | `Христо` `Khristo`, `Щерев` `Shcherev`, `Мария` `Mariya`, `България` `B'lgariya` | `Hristo`, `Shterev`, `Maria`, `Bulgaria` | the Transliteration Act of 2009 |
| `mk` | `Ѓорѓи` `Gorgi`, `Ќосе` `Kose`, `Христов` `Khristov` | `Gjorgji`, `Kjose`, `Hristov` | the Macedonian orthography of 2017, as in passports |
| `ka` | `წერეთელი` `ts'ereteli` | `tsereteli` | the national system of romanization without its apostrophes |
| `hy` | `Երևան` `Erevan`, `Ոսկան` `Oskan`, `Թումանյան` `T'umanyan` | `Yerevan`, `Voskan`, `Tumanyan` | `ye` and `vo` at the start of a word (BGN/PCGN 1981), no apostrophes, and one `r` for `ռ` |
| `mr`, `sa` | as the neutral profile | `ज्ञ` is `dny` in Marathi; Sanskrit keeps every vowel: `राम` is `rama` | the habits of the language |

The other locales spell these scripts as the neutral profile does. Kazakh
(`kk`) has no rules of its own: Kazakhstan publishes no table for its
passports, and its Latin alphabet is not settled.

**`Icao9303`** writes the tables of the standard as before. A lenient
converter spells a letter that the tables do not have as the locale does,
so it follows the changes above: `Icao9303::default()` with
`Strictness::Lenient` gives `KYOUKO` for `きょうこ`, and `KIYOUKO` before.

### Added

- **`NameTransliterator` converts the names of people.** It takes the
  family name and the given names apart, and gives letters only, with a
  capital where a reader expects one.

  | Method | Result |
  | --- | --- |
  | `NameTransliterator::default()`, `NameTransliterator::new("ko")` | the neutral profile, or the rules of a locale |
  | `family("წერეთელი")`, `given("きょうこ")` | `Tsereteli`, `Kyouko`: one spelling, or the first letter that has no mapping |
  | `family("O'Brien-Müller")` | `OBrien-Muller`: what is not a letter is left out, and a hyphen stays |
  | `family_variants("さとう")` | `Satou`, `Sato`, `Satoh`: every spelling in use, the one of `family` first, at most `MAX_VARIANTS` (256) |
  | `with_rules(&[("山田", "yamada")])` | your own readings first, for the names that no rule can read |

  What it knows about names:

  | Names | `family` and `given` | Further spellings |
  | --- | --- | --- |
  | Japanese in kana | `Satou`, `Nanba` | a long vowel without its second letter or with `h`, and `m` before `b m p`: `Sato`, `Satoh`, `Namba` |
  | Korean | `Gim`, `Minjun` | the spellings of 164 family names in passports, most common first: `Kim` |
  | Korean in Han characters, locale `ko` | `金` is `Gim` as a family name and `Geum` in a given name | as above |
  | Chinese | a family name has its own reading: `曾` is `Zeng`, `尉迟` is `Yuchi` | `Lu` for `Lyu`, and the second reading of the few names that have two |
  | Chinese, locale `zh-TW` | Wade-Giles as on Taiwan's passports: `Chang`, `Ying-wen` | Hanyu Pinyin: `Zhang`, `Yingwen` |
  | Chinese, locales `zh-HK` and `yue` | Cantonese, one word per syllable: `Chan`, `Tai Man` | the other spellings in use for a sound: `Dai Man` |
  | Cyrillic | the spelling of the locale: `Yuliya` | the two of ICAO Doc 9303: `Iuliia` |

- **The Cargo feature `all-locales`** holds the rules of every locale, and
  is in the default features. It is the feature `all-glibc` under a name
  that fits: the rules are no longer those of GNU libc alone. `all-glibc`
  still works.

### Changed

- **More locales have rules of their own**, so more locale names need their
  Cargo feature in a build without the default features. `Transliterator::new`
  returns `LocaleFeatureDisabled` there for `bg`, `fa`, `hy`, `ka`, `mk`,
  `mr`, `ru`, `sa`, `yue`, and `zh-HK`, where it returned the neutral
  profile before.
- **A lenient `Icao9303` for `ru`, `bg`, or `mk` needs the Cargo feature of
  its locale** to convert a letter outside the tables, as the other locales
  with rules of their own do. Without it, such a letter is an error.
- **A rule that reads several characters together takes them all.** A
  custom rule for the second of them does not match then: with a rule for
  `ょ`, `きょ` is still `kyo`. A custom rule that starts at the first
  character comes first, as before.

### Sources

The crate now also embeds data from the Unicode Han database (Unihan
18.0.0): the Korean and Cantonese readings of Han characters, and the
Mandarin readings with `ü`. `data/source/README.md` has the details. The
family names of Korea come from counts of passports that the Korean
government published, and the Hong Kong spellings from names in lists of
the Hong Kong government. Each module names its sources.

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
