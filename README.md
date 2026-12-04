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

Greek and Ukrainian follow the standards that their passports use, ELOT 743 and the Ukrainian standard of 2010. Greek is read that way in every profile, and Ukrainian in its locale:

```rust
assert_eq!(transliterate("Ευάγγελος Παπαδόπουλος"), "Evangelos Papadopoulos");
assert_eq!(transliterate("Μπάμπης, ΘΕΟΔΩΡΟΣ"), "Bampis, THEODOROS");

let ukrainian = Transliterator::new("uk-UA").unwrap();
assert_eq!(ukrainian.transliterate("Володимир Зеленський"), "Volodymyr Zelenskyi");
assert_eq!(ukrainian.transliterate("Юрій Гаєвич, Знам'янка"), "Yurii Haievych, Znamianka");
```

Scripts that spell a character by its neighbours are read that way. A small kana changes the syllable before it, a Korean word is spelled as it sounds, and an Indian consonant carries a vowel that is not written:

```rust
assert_eq!(transliterate("きょうこ, がっこう"), "kyouko, gakkou");
assert_eq!(transliterate("박, 종로구, 독립문"), "Bak, Jongnogu, Dongnimmun");
assert_eq!(transliterate("विजय शर्मा"), "vijay sharma");
assert_eq!(transliterate("مُحَمَّد, שָׁלוֹם"), "muhammad, shalom");
```

For the name of a person, `NameTransliterator` gives letters only, with capitals, and every spelling in use:

```rust
use text_transliterate::NameTransliterator;

let names = NameTransliterator::default();
assert_eq!(names.given("きょうこ").unwrap(), "Kyouko");
assert_eq!(names.family_variants("さとう").unwrap(), ["Satou", "Sato", "Satoh"]);
assert_eq!(names.family_variants("김").unwrap(), ["Gim", "Kim"]);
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

## Scripts that are read in context

A table gives one spelling per character. That is wrong for a script where a character is spelled by what stands beside it, so the crate reads these scripts in code, in every profile. Each module names the standard it follows and what it cannot do.

| Script | Follows | Examples |
| --- | --- | --- |
| Japanese kana | Hepburn, with long vowels as the kana write them | `きょうこ → kyouko`, `ファミリー → famirii`, `ユーコ → yuuko`, `がっこう → gakkou`, `ﾔﾏﾀﾞ → yamada`, `いすゞ → isuzu`, `ジョン・スミス → jon sumisu` |
| Hangul | the Revised Romanization of Korean, with the sound changes between the syllables of a word | `박 → Bak`, `옷 → Ot`, `종로구 → Jongnogu`, `신라 → Silla`, `한국어 → Hangugeo`, also for text in decomposed letters |
| Greek | ELOT 743, the standard of Greek passports | `Γεωργίου → Georgiou`, `Σταύρος → Stavros`, `Ευάγγελος → Evangelos`, `Μπάμπης → Bampis` |
| Arabic | the United Nations system of 2017 | `مُحَمَّد → muhammad`, `فاطمة → fatmah`, `إبراهيم → ibrahim`, `يوسف → yusf` |
| Hebrew | the Academy of the Hebrew Language, 2006 | `שָׁלוֹם → shalom`, `יוֹסֵף → yosef`, `בּ → b` |
| Devanagari, Bengali, Gurmukhi, Gujarati, Oriya, Tamil, Telugu, Kannada, Malayalam | the Hunterian system, in which India writes names | `विजय शर्मा → vijay sharma`, `कृष्ण → krishna`, `রবীন্দ্রনাথ → rabindranath`, `தமிழ் → tamil`, `முருகன் → murugan` |
| Thai | the Royal Thai General System of Transcription (1999), a syllable at a time | `สมชาย → somchai`, `เทพ → thep`, `ประยุทธ์ → prayut`, `กรุงเทพ → krungthep` |
| Armenian | BGN/PCGN 1981 | `Արտուր → Artur` |
| Han | Mandarin, as the tables have it | `吕 → Lyu` as on a Chinese passport, and `佐々木 → ZuoZuoMu` |

A locale changes the reading where its language differs:

| Locale | What changes | Examples |
| --- | --- | --- |
| `ja` | A kanji is unmapped. Its reading depends on the name, and no rule can tell it. Supply readings with `with_rules`. | `山田 → ??`, and an error from `try_transliterate` |
| `ko` | Han characters are read in Korean, with the initial sound rule. | `金敏俊 → Gimminjun`, `李 → I`, `林 → Im` |
| `zh-HK`, `yue` | Han characters are read in Cantonese, as the Hong Kong government spells names. | `陳大文 → ChanTaiMan`, `黃 → Wong`, `吳 → Ng` |
| `fa` | The Arabic script as Persian reads it. | `رضا → rza`, `پرویز → prviz` |
| `bg` | The Bulgarian Transliteration Act of 2009. | `Христо → Hristo`, `Мария → Maria`, `България → Bulgaria` |
| `mk` | The Macedonian orthography of 2017, as in passports. | `Ѓорѓи → Gjorgji`, `Ќосе → Kjose` |
| `ru` | No apostrophe for the soft and the hard sign. | `Наталья → Natalya` |
| `ka` | The national system without its apostrophes. | `წერეთელი → tsereteli` |
| `hy` | `ye` and `vo` at the start of a word, and no apostrophes. | `Երևան → Yerevan`, `Թումանյան → Tumanyan` |
| `mr`, `sa` | The scripts of India as Marathi and Sanskrit read them. | `राम → rama` in Sanskrit |

### What a rule cannot do

Writing leaves things out, and a rule cannot put them back. Know these before you store the output:

- **Arabic and Hebrew are written without their short vowels.** `محمد` is `mhmd` and `דוד` is `dvd`. With vowel marks, the reading is complete: `مُحَمَّد` is `muhammad`. For the name of a person, `NameTransliterator` has tables of the common names with the spellings of their bearers: `Mohamed`, `Mohammed`, `Muhammad`, and `David`. A name outside the tables is still spelled from its letters.
- **Korean is read as words, and the name of a person is not a word like others.** The standard writes the sound changes between the syllables of a word, and the crate does: `종로` is `Jongno` and `독립문` is `Dongnimmun`. The standard writes no such change inside the name of a person, and plain text does not say what is a name, so `transliterate` turns `박민수` into `Bangminsu`. Say that the text is a name, and it is read a syllable at a time: `Transliterator::default().with_content(Content::Names)` gives `Bakminsu`, and so does `NameTransliterator`, which also keeps letters only and gives every spelling in use. No hyphen is written before the unit of an address: `종로구` is `Jongnogu`, where the standard has `Jongno-gu`. A sound that only a speaker adds is not written either: `학여울` is `Hagyeoul`, and the standard has `Hangnyeoul`.
- **Thai does not mark where a syllable or a word ends**, or which vowel stands between two consonants. The rules guess from the letters, and are right for most names. No space is added: `กรุงเทพ` is `krungthep`. A compound of Pali or Sanskrit words has a vowel between its parts that is not written. The crate knows 36 such word parts, so that `เพชรบุรี` is `phetchaburi`, and reads any other compound without that vowel.
- **Japanese long vowels are written as the kana write them**: `さとう` is `satou`. The long vowel mark of katakana repeats the vowel before it, so `サトー` is `satoo` and `ユーコ` is `yuuko`. A passport has `SATO`, and `NameTransliterator` gives that spelling as a variant.
- **Tamil writes `k` and `g` with one letter**, and likewise `t` and `d`, `p` and `b`, `s` and `ch`. The crate writes the voiced sound after a nasal and for `க` between vowels: `முருகன்` is `murugan`. At the start of a word it cannot know: `கணேசன்` is `kanesan`, and the name is Ganesan.
- **A name is spelled as its bearer likes.** The rules give the regular spelling. `tests/data/measured-*.tsv` hold real names with their official spelling, and the tests count how many come out the same:

| Sample | Same spelling |
| --- | --- |
| Korean family names and given names, by the standard | 236 of 236 |
| The standard's own Korean examples, which include place names with sound changes | 78 of 83, from 60 before |
| The cities, counties, and districts of South Korea | 238 of 238 |
| Names of India: districts and members of parliament, 2,108 words in six languages | 1,497 (71%), from 494 before |
| Tamil names: 870 words from the names of members of parliament and of the assembly of Tamil Nadu | 303 (35%), from 275 before `k` between vowels was voiced |
| The provinces and districts of Thailand, by the official list | 899 of 918 (98%), all 77 provinces, from 145 before |
| Thai names the rules were not fitted to: 1,527 given and family names, with the spelling of Wikipedia's editors | 1,247 (82%) |
| The 100 most common family names of Hong Kong, as the government spells them | 96 |
| The 100 most common family names of Taiwan in Wade-Giles (`NameTransliterator`) | 100 |

## Names of people

`NameTransliterator` converts a family name or the given names of a person, for a record or a search:

```rust
use text_transliterate::NameTransliterator;

let names = NameTransliterator::default();
// Letters only: no apostrophe, no full stop, no digit. A hyphen stays.
assert_eq!(names.family("O’Brien-Müller").unwrap(), "OBrien-Muller");
// A capital for a script that has none.
assert_eq!(names.family("წერეთელი").unwrap(), "Tsereteli");
assert_eq!(names.given("ジョン・スミス").unwrap(), "Jon Sumisu");
// A letter without a mapping is an error, never a `?`.
assert!(NameTransliterator::new("ja").unwrap().family("山田").is_err());
```

The family name and the given names are converted apart, because some rules hold for one of them only:

```rust
let chinese = NameTransliterator::new("zh-CN").unwrap();
assert_eq!(chinese.family("曾").unwrap(), "Zeng"); // the reading of the family name
assert_eq!(chinese.given("曾").unwrap(), "Ceng");  // the reading in other words

let korean = NameTransliterator::new("ko").unwrap();
assert_eq!(korean.family("金").unwrap(), "Gim");
assert_eq!(korean.given("敏俊").unwrap(), "Minjun");
```

### Every spelling in use

One name has several Latin spellings where the documents of a country have followed different rules over time, or let the holder choose. `family_variants` and `given_variants` return them all, with the spelling of `family` or `given` first. Store the first, and search with all of them.

```rust
let names = NameTransliterator::default();
assert_eq!(names.family_variants("さとう").unwrap(), ["Satou", "Sato", "Satoh"]);
assert_eq!(names.family_variants("박").unwrap(), ["Bak", "Park", "Pak"]);

let taiwanese = NameTransliterator::new("zh-TW").unwrap();
assert_eq!(taiwanese.family_variants("張").unwrap(), ["Chang", "Zhang"]);
assert_eq!(taiwanese.given_variants("英文").unwrap(), ["Ying-wen", "Yingwen"]);

let russian = NameTransliterator::new("ru").unwrap();
assert_eq!(russian.given_variants("Юлия").unwrap(), ["Yuliya", "Iuliia"]);

// Arabic and Hebrew do not write their short vowels. A common name has the
// spellings of the people who bear it, the most frequent first.
assert_eq!(
    names.given_variants("محمد").unwrap(),
    ["Mohamed", "Mohammed", "Mohammad", "Mohamad", "Muhammad"]
);
assert_eq!(names.given("عبد الرحمن").unwrap(), "Abdulrahman");
assert_eq!(names.family_variants("לוי").unwrap(), ["Levi", "Levy"]);
let persian = NameTransliterator::new("fa").unwrap();
assert_eq!(persian.given("محمد").unwrap(), "Mohammad");
```

| Names | First spelling | Further spellings |
| --- | --- | --- |
| Japanese in kana | as the kana write it: `Satou`, `Nanba`, and `Satoo` for `サトー` | a long vowel without its second letter or with `h`, and `m` before `b m p`, as on passports: `Sato`, `Satoh`, `Namba`. A name with the long vowel mark also has the spelling that hiragana would give: `Satou` |
| Korean | the Revised Romanization: `Gim`, `Minjun` | what passports show for 164 family names, most common first: `Kim`. The standard leaves family names open, and 99 of 100 people named `김` write `Kim` |
| Chinese | Hanyu Pinyin, with the reading that a family name has as a name: `Zeng`, `Yuchi`, `Xiaoming` | `Lu` for `Lyu`, as passports had it before 2012, and the second reading of the few family names that have two |
| Chinese, locale `zh-TW` | Wade-Giles as on most passports of Taiwan: `Chang`, `Ying-wen` | Hanyu Pinyin, which a citizen may choose |
| Chinese, locales `zh-HK` and `yue` | Cantonese as the Hong Kong government spells it, one word per syllable: `Chan`, `Tai Man` | the other spellings in use for the same sound: `Dai Man` |
| Cyrillic | the spelling of the locale: `Yuliya` | the two spellings of ICAO Doc 9303 that a passport can have: `Iuliia` |
| Arabic without vowel marks | the spelling that most bearers of the name use: `Mohamed`, `Hussein`, `Fatima`. `عبد` and the word after it are one name, and so is a word with `الدين` after it: `Abdullah`, `Noureddine` | the other spellings in use, most common first, eight at most: `Mohammed`, `Mohammad`, `Mohamad`, `Muhammad`, and `Abdel Rahman` beside `Abdulrahman` |
| Persian without vowel marks, locale `fa` | the spelling of Iranians: `Mohammad`, `Hossein`, `Reza` | the others in use: `Mohamad` |
| Hebrew without points | the spelling that most bearers use: `Yosef`, `David`, `Cohen` | the others in use: `Yousef`, and `Levy` beside `Levi` |

The Arabic, Persian, and Hebrew spellings are counted in the titles of Wikipedia: the English title of the article on a person is the name as its bearer writes it, and the title in the other language is the name in its own script. `tests/data/*-name-spellings.tsv` hold the counts and name the articles: 11,005 people of 18 Arab countries, 2,512 Iranians, and 3,279 Israelis. A word is in a table if five people or more of the sample have it, which gives 537 Arabic, 152 Persian, and 246 Hebrew words.

- **The first spelling is the most frequent of the sample, and the sample is not the population.** Seven in ten of the Arabic articles are of footballers, and one in three is of a person from Morocco, Algeria, or Tunisia. So `محمد` is `Mohamed` first, and `Muhammad` is among the others. Search with all of them.
- **A name outside the tables is spelled from its letters**, without its short vowels: `نتنياهو` is `Ntnyahu`. Of the words of the sample's own names, the tables hold 62% for Arabic (11,267 of 18,195), 37% for Persian, and 46% for Hebrew. They hold the common names and miss the rare ones, and most family names are rare.
- **A word with vowel marks is read as the marks say**, and has one spelling: `مُحَمَّد` is `Muhammad`.
- **Only `NameTransliterator` uses the tables.** In ordinary text a word such as `علي` is not always a name, so `Transliterator` reads the letters, and so does a lenient `Icao9303`.

### Names that no rule can read

A Japanese name in kanji has a reading that only its bearer knows. With the locale `ja`, a kanji is an error, and you supply the readings you have:

```rust
let readings = [("山田", "やまだ"), ("佐藤", "さとう"), ("太郎", "tarou")];
let japanese = NameTransliterator::new("ja").unwrap().with_rules(&readings).unwrap();
assert_eq!(japanese.family("山田").unwrap(), "Yamada");
assert_eq!(japanese.given("太郎").unwrap(), "Tarou");
// A reading in kana has every spelling of a name in kana.
assert_eq!(japanese.family_variants("佐藤").unwrap(), ["Satou", "Sato", "Satoh"]);
assert!(japanese.family("鈴木").is_err());
```

A rule gives the reading in kana or the spelling in ASCII. Write the reading in kana where you have it, as a dictionary of names does: the crate then spells it as it spells any name in kana, with the spellings in use. A rule that writes ASCII fixes the spelling of its part of the name, and the rest of the name keeps its spellings.

`Transliterator::with_rules` takes rules for ordinary text. Their replacements are ASCII.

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
| Characters read by their neighbours: kana, Hangul, Arabic, Hebrew, Thai, the scripts of India | ✓ | – | – | – | – | in part | in part |
| Names of people: letters only, capitals, every spelling in use | ✓ | – | – | – | – | – | – |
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
| Kana | `きょうと` | `kyouto` | `kiyouto` | `kiyouto` | `kiyouto` | `????` | `kyouto` | `kyouto` |
| Hangul | `독립문` | `Dongnimmun` | `DogLibMun` | `dogribmun` | `dogribmun` | `???` | `doglibmun` | `doglibmun` |
| Greek | `Σταύρος` | `Stavros` | `Stayros` | `Stauros` | `Stauros` | `???????` | `Stauros` | `Stauros` |
| Arabic | `مرحبا` | `mrhba` | `mrhb` | `mrHb` | `mrHb` | `?????` | `mrhba` | `mrhba` |
| Arabic with vowel marks | `مُحَمَّد` | `muhammad` | `muhamad` | `muHamaWd` | `muHamaWd` | `????` | `muhamad` | `muhamad` |
| Devanagari | `विजय शर्मा` | `vijay sharma` | `vijy srma` | `vijy shrmaa` | `vijy shrmaa` | `???? ?????` | `vijaya sarma` | `विजय शर्मा` |
| Thai | `สมชาย` | `somchai` | `smchay` | `smchaay` | `smchaay` | `?????` | `smchay` | `สมชาย` |
| Symbols | `½ € ™ …` | `1/2 EUR TM ...` | `1/2 EUR TM ...` | `1/2 EUR tm ...` | `1/2 EUR tm ...` | ` 1/2  EUR (TM) ...` | ` 1/2 € ™ ...` | ` 1/2 € ™ ...` |
| A fraction after a digit | `12½ Main St` | `12 1/2 Main St` | `121/2 Main St` | `121/2 Main St` | `121/2 Main St` | `12 1/2  Main St` | `12 1/2 Main St` | `12 1/2 Main St` |
| Emoji | `🚀` | `:rocket:` | `:rocket:` | `rocket` | *empty* | `?` | `🚀` | `🚀` |
| A character with no mapping | `a\u{10ffff}b` | `a?b` | `ab` | `a[?]b` | `ab` | `a?b` | `a\u{10ffff}b` | `a\u{10ffff}b` |

`␣` marks a trailing space, and `–` means the library has no German rules. The ICU4X column runs the transliterators of Latin, kana, Han, Hangul, Cyrillic, Greek, and Arabic, so it leaves Devanagari and Thai as they are. Five differences are easy to miss:

- **Characters that are read together.** `きょ` is one syllable, `kyo`, a Korean final consonant is spelled as it sounds, and an Indian consonant carries a vowel. The libraries that convert one character at a time write `kiyouto`, `DogLibMun`, and `vijy srma`.
- **Capitals.** A capital that becomes several letters has to match the word. AnyAscii writes `AeTHER`, and it, deunicode, and unidecode write `ZhUKOV`. With German rules, glibc writes `AEpfel`.
- **Fractions.** `12½` reads as `121/2` in AnyAscii, deunicode, and unidecode.
- **Decomposed input.** `a` followed by a combining diaeresis is the same letter as `ä`. glibc's German rules miss it.
- **Unmapped input.** AnyAscii and unidecode drop the character silently. ICU passes it through, so the result is no longer ASCII.

```sh
EXAMPLES=1 cargo run --release --locked --manifest-path benchmarks/compare/Cargo.toml
```

That prints the columns for the Rust crates. The glibc and ICU4C columns need the harness features described under [Throughput](#throughput), and glibc's German rows need the `de_DE.UTF-8` locale.

## Throughput

The neutral `transliterate` function was the fastest library on every sample. Against the next fastest it delivered **1.4–2.5×** the bulk throughput and **1.5–2.4×** on short phrases. Against AnyAscii, whose table of single characters it starts from, that is 1.9–2.8× and 1.6–3.0×. Values are decimal MB/s of UTF-8 input.

![Bulk transliteration throughput of seven libraries on approximately 32 KiB inputs. Exact values are in the table below.](docs/assets/throughput-bulk.svg)

![Short-phrase transliteration throughput of seven libraries on the same samples. Exact values are in the table below.](docs/assets/throughput-short.svg)

| Sample | text-transliterate | AnyAscii | deunicode | unidecode | glibc iconv | ICU4C | ICU4X |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Bulk English prose | 5,321 | 2,091 | 311 | 383 | 621 | 6.5 | 0.14 |
| Bulk Latin | 2,132 | 1,143 | 338 | 406 | 217 | 2.3 | 0.16 |
| Bulk Cyrillic | 1,531 | 538 | 528 | 653 | 79 | 6.6 | 0.23 |
| Bulk Han | 1,307 | 584 | 760 | 959 | 102 | 0.22 | 0.02 |
| Bulk Kana | 1,617 | 797 | 874 | 1,007 | 104 | 2.0 | 0.14 |
| Bulk Mixed | 1,231 | 628 | 473 | 525 | 115 | 0.77 | 0.02 |
| Short English prose | 3,387 | 1,521 | 525 | 314 | 560 | 6.6 | 0.15 |
| Short Latin | 1,274 | 776 | 318 | 305 | 186 | 3.4 | 0.17 |
| Short Cyrillic | 1,096 | 437 | 482 | 440 | 74 | 7.1 | 0.23 |
| Short Han | 1,211 | 404 | 514 | 475 | 95 | 0.17 | 0.02 |
| Short Kana | 1,133 | 560 | 732 | 546 | 95 | 2.2 | 0.14 |
| Short Mixed | 919 | 476 | 441 | 373 | 106 | 0.90 | 0.02 |

English prose is plain text with typographic quotes and dashes, so nearly all of it is ASCII. A run of ASCII that goes on for long enough is copied to the output in one piece, which puts that row far ahead of the others. The charts show the five script samples.

**Scripts that are read by rules are slower than the others.** In Korean, Greek, Arabic, Hebrew, Thai, and the scripts of India, a character is spelled by its neighbours, and the crate reads each one with the rules of its script. Greek is ahead of the other libraries all the same, and Korean and Arabic are near them. Devanagari and Thai take longer than in a library that looks up one character at a time, which writes `smchay` for `สมชาย` and `DogLibMun` for `독립문`. Most kana and Arabic consonants need no rule and take the fast way, which is why the Kana and Mixed rows above stay ahead.

| Sample | text-transliterate | AnyAscii | deunicode | unidecode | ICU4C |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bulk Korean | 623 | 641 | 672 | 800 | 1.8 |
| Bulk Greek | 877 | 527 | 559 | 682 | 2.0 |
| Bulk Arabic | 530 | 550 | 581 | 710 | 4.1 |
| Bulk Devanagari | 360 | 750 | 793 | 848 | 2.5 |
| Bulk Thai | 130 | 805 | 817 | 883 | 2.7 |
| Short Korean | 538 | 515 | 585 | 512 | 2.2 |
| Short Greek | 831 | 445 | 484 | 508 | 2.5 |
| Short Arabic | 458 | 512 | 520 | 469 | 6.5 |
| Short Devanagari | 334 | 709 | 724 | 603 | 3.4 |
| Short Thai | 124 | 726 | 715 | 505 | 3.4 |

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

The default build includes all locale profiles and supplementary scripts: `all-locales` and `all-scripts`. With default features off, the table that all locales share remains available, which covers Latin text. Enable the language and script data you need.

```toml
[dependencies]
text-transliterate = { version = "8", default-features = false, features = ["de", "ru"] }
```

`de` enables German spellings, `ru` enables the Russian rules and the Cyrillic table, `el` and `uk` enable the Greek and Ukrainian passport spellings, `ja` enables the Japanese rules plus the kana and Han tables, and `ko` the Korean readings of Han characters. `all-locales` enables the rules of every locale. When a locale needs an omitted override, the error names the required Cargo feature. Locale identifiers include `de-CH`, `de_DE.UTF-8`, and `sr_RS@latin`.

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

**The rule for a spelling: write what is natural and correct for the language.** Where a strict standard applies, as in a passport's machine-readable zone, the crate follows the standard. Where none does, it writes what people of that country expect.

**The neutral profile takes the spelling of [AnyAscii](https://github.com/anyascii/anyascii) 0.3.3 for a character on its own**, unless that spelling is wrong for every language that writes the character. That gives **`Привет → Privet`** and **`你好 → NiHao`**. A test compares every Unicode character with the `any_ascii` crate, and only the characters listed in [`tests/data/anyascii-differences.tsv`](tests/data/anyascii-differences.tsv) may differ. Each line has both spellings and the reason:

| Characters | This crate | AnyAscii | Why |
| --- | --- | --- | --- |
| 15 currency signs | `¥ → JPY`, `₽ → RUB` | `Y`, `Rb` | A letter reads as an initial. |
| 6 arrows | `→` is `->` | `>` | AnyAscii drops the shaft. |
| 18 negated signs | `≠` is `!=` | `=` | AnyAscii drops the negation. |
| 8,148 Hangul syllables | `박 → Bak`, `라 → Ra` | `Bag`, `La` | A syllable is spelled as it sounds, by the Revised Romanization. |
| 131 Han characters | `吕 → Lyu`, `女 → Nyu` | `Lu`, `Nu` | Mandarin `lü` is not `lu`. A Chinese passport prints `LYU`. |
| The consonants of nine scripts of India | `क → ka`, `श → sha` | `k`, `s` | A consonant on its own is spoken with `a`, and India writes `sh`. |
| A few letters and marks of Arabic, Hebrew, Thai, kana, and Hangul | `ا → a`, `ש → sh`, `・` is a space | *nothing*, `s`, `-` | Each is in the list with its reason. |

**Characters that are spelled by their neighbours are read in code**, as [Scripts that are read in context](#scripts-that-are-read-in-context) describes. AnyAscii converts one character at a time, so its output differs there by design: `きょうこ` is `kyouko` here and `kiyouko` in AnyAscii.

**Two rules look at the neighbours**, which a table of single characters cannot do:

- **Capitals.** A capital that becomes several letters is written in capitals among capitals: `ЖУКОВ → ZHUKOV` and `ÆSIR → AESIR`, where AnyAscii writes `ZhUKOV` and `AeSIR`. `Ĳ` stays `IJ`, as Dutch writes it.
- **Fractions.** A fraction gets a space after a digit: `12½ → 12 1/2`, where AnyAscii writes `121/2`.

**A locale writes what a reader of its language expects.** The rules come from the country's own standard where there is one. The others are the rules that GNU libc 2.43 gives to that locale alone, such as German `ä → ae` and Croatian `đ → dj`. These include rules for several characters at once.

| Locale | Source |
| --- | --- |
| `el` | ELOT 743, below |
| `uk` | the Ukrainian standard of 2010, below |
| `bg` | the Transliteration Act of 2009 (State Gazette 19 of 2009), which has the letters of Bulgarian passports |
| `mk` | the Macedonian orthography of 2017, section 353, and the Macedonian rows of ICAO Doc 9303 |
| `mn` | the Mongolian standard MNS 5217:2012 |
| `ko` | the Revised Romanization of Korean (2000, amended 2014), the Korean orthography for the initial sound rule, and the readings of the Unicode Han database |
| `zh-HK`, `yue` | the Cantonese readings of the Unicode Han database, spelled as the Hong Kong government spells names. The government publishes no rule, so each sound has the spelling most frequent among 9,744 names in its own lists |
| `fa` | the United Nations system for Persian of 2012, with the digraphs of BGN/PCGN 1958 |
| `ka` | the national system of romanization (decree 109 of 2011), without its apostrophes. No table of the passport office is published |
| `hy` | BGN/PCGN 1981, without its apostrophes. No table of the passport office is published |
| `ru` | the neutral spelling without an apostrophe for `ь` and `ъ`. The spelling of a Russian passport is that of `Icao9303`, and `NameTransliterator` gives it as a variant |

Kazakh (`kk`) has no rules of its own. Kazakhstan publishes no table for its passports, and its Latin alphabet is not settled.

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

Distinct inputs can have identical output. The neutral profile reads Han characters in Mandarin, also in Japanese and Korean text: choose the locale `ja`, `ko`, or `zh-HK` where you know the language.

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

The Arabic, Persian, and Hebrew name tables use spelling frequencies counted from Wikipedia article titles. The sources and sampling method are documented with the [name spelling counts](data/source/README.md#name-spelling-counts).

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

## Upgrading to 8.0

Version 8.0 changes output. No public item is removed. The [changelog](CHANGELOG.md) has the full list. In short:

- **The pairs of Greek letters are read in every profile**: `Γεωργίου → Georgiou` and `Ευάγγελος → Evangelos`, which were `Georgioy` and `Eyaggelos` outside the locale `el`. The locale `el` is unchanged.
- **Korean is written a word at a time**, with the sound changes between its syllables and one capital: `종로구 → Jongnogu` and `독립문 → Dongnimmun`, which were `JongRoGu` and `DokRipMun`. For a field that holds the name of a person, the new `Content::Names` reads a syllable at a time: `박민수 → Bakminsu`.
- **The long vowel mark of kana repeats its vowel**: `サトー → satoo`, which was `sato`.
- **Tamil `க` between vowels is `g`**: `முருகன் → murugan`, which was `murukan`.
- **`NameTransliterator` spells a common Arabic, Persian, or Hebrew name as most of its bearers do**: `محمد → Mohamed` and `יוסף → Yosef`, with the other spellings in the `_variants` methods. Its `with_rules` takes a reading in another script, such as kana, and no longer returns `CustomRuleError::NonAsciiOutput`.
- **A locale converts faster**, with the same output: `uk`, `el`, `fa`, `ko`, and `ja` four to seven times as fast on their own text.

Text in Greek, Korean, kana, and Tamil that was converted with an earlier version and stored has to be converted again to match. So do names from `NameTransliterator` in Arabic, Persian, and Hebrew.

## Upgrading to 7.0

Version 7.0 changes output. No public item is removed or changed. The [changelog](CHANGELOG.md) has the full list. In short:

- **Scripts whose characters are spelled by their neighbours are read by rules**, in every profile: `きょうこ → kyouko`, `박 → Bak`, `مُحَمَّد → muhammad`, `שָׁלוֹם → shalom`, `विजय → vijay`, `สมชาย → somchai`. Before, each character was looked up on its own.
- **Mandarin `lü` and `nü` are `Lyu` and `Nyu`**, as on a Chinese passport.
- **More locales have rules of their own**: `ko` and `zh-HK` read Han characters in Korean and Cantonese, `fa` reads the Arabic script as Persian does, and `ru`, `bg`, `mk`, `ka`, `hy`, `mr`, and `sa` follow their country's practice. `ja` leaves a kanji unmapped, because no rule can tell its reading.
- **These locales need their Cargo feature** in a build without the default features, where they gave the neutral profile before.
- **`NameTransliterator` is new**: the names of people, with letters only and every spelling in use.
- **The Cargo feature `all-locales`** is the new name of `all-glibc`, which still works.

Text in Latin, Greek, and Cyrillic outside the locales above converts as in 6.1. Text in the other scripts that was converted with an earlier version and stored has to be converted again to match.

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
