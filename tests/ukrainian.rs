//! The Ukrainian locales follow the standard of 2010: resolution 55 of the
//! Cabinet of Ministers of Ukraine, which Ukrainian passports use.

use text_transliterate::{TransliterationError, Transliterator};

#[cfg(not(feature = "uk"))]
#[test]
fn the_ukrainian_profile_needs_its_feature() {
    for name in ["uk", "uk_UA", "uk-UA.UTF-8"] {
        assert_eq!(
            Transliterator::new(name).err(),
            Some(TransliterationError::LocaleFeatureDisabled("uk")),
            "{name}"
        );
    }
}

#[cfg(feature = "uk")]
mod standard_of_2010 {
    use super::*;

    fn ukrainian(text: &str) -> String {
        let converter = Transliterator::new("uk_UA").unwrap();
        let value = converter.transliterate(text).into_owned();
        let mut written = String::new();
        converter.write_transliteration(text, &mut written).unwrap();
        assert_eq!(written, value, "{text}");
        assert_eq!(converter.try_transliterate(text).unwrap(), value, "{text}");
        value
    }

    #[test]
    fn every_ukrainian_locale_name_selects_the_profile() {
        for name in ["uk", "uk_UA", "uk-UA.UTF-8"] {
            let converter = Transliterator::new(name).unwrap();
            assert_eq!(converter.transliterate("Юрій"), "Yurii", "{name}");
        }
        assert_eq!(
            Transliterator::new("uk_XX").err(),
            Some(TransliterationError::UnknownLocale)
        );
    }

    /// Every example in the table of the resolution, and the two of its
    /// first note.
    #[test]
    fn the_examples_of_the_resolution_convert_as_it_says() {
        for (input, expected) in [
            ("Алушта", "Alushta"),
            ("Андрій", "Andrii"),
            ("Борщагівка", "Borshchahivka"),
            ("Борисенко", "Borysenko"),
            ("Вінниця", "Vinnytsia"),
            ("Володимир", "Volodymyr"),
            ("Гадяч", "Hadiach"),
            ("Богдан", "Bohdan"),
            ("Згурський", "Zghurskyi"),
            ("Ґалаґан", "Galagan"),
            ("Ґорґани", "Gorgany"),
            ("Донецьк", "Donetsk"),
            ("Дмитро", "Dmytro"),
            ("Рівне", "Rivne"),
            ("Олег", "Oleh"),
            ("Есмань", "Esman"),
            ("Єнакієве", "Yenakiieve"),
            ("Гаєвич", "Haievych"),
            ("Короп'є", "Koropie"),
            ("Житомир", "Zhytomyr"),
            ("Жанна", "Zhanna"),
            ("Жежелів", "Zhezheliv"),
            ("Закарпаття", "Zakarpattia"),
            ("Казимирчук", "Kazymyrchuk"),
            ("Медвин", "Medvyn"),
            ("Михайленко", "Mykhailenko"),
            ("Іванків", "Ivankiv"),
            ("Іващенко", "Ivashchenko"),
            ("Їжакевич", "Yizhakevych"),
            ("Кадиївка", "Kadyivka"),
            ("Мар'їне", "Marine"),
            ("Йосипівка", "Yosypivka"),
            ("Стрий", "Stryi"),
            ("Олексій", "Oleksii"),
            ("Київ", "Kyiv"),
            ("Коваленко", "Kovalenko"),
            ("Лебедин", "Lebedyn"),
            ("Леонід", "Leonid"),
            ("Миколаїв", "Mykolaiv"),
            ("Маринич", "Marynych"),
            ("Ніжин", "Nizhyn"),
            ("Наталія", "Nataliia"),
            ("Одеса", "Odesa"),
            ("Онищенко", "Onyshchenko"),
            ("Полтава", "Poltava"),
            ("Петро", "Petro"),
            ("Решетилівка", "Reshetylivka"),
            ("Рибчинський", "Rybchynskyi"),
            ("Суми", "Sumy"),
            ("Соломія", "Solomiia"),
            ("Тернопіль", "Ternopil"),
            ("Троць", "Trots"),
            ("Ужгород", "Uzhhorod"),
            ("Уляна", "Uliana"),
            ("Фастів", "Fastiv"),
            ("Філіпчук", "Filipchuk"),
            ("Харків", "Kharkiv"),
            ("Христина", "Khrystyna"),
            ("Біла Церква", "Bila Tserkva"),
            ("Стеценко", "Stetsenko"),
            ("Чернівці", "Chernivtsi"),
            ("Шевченко", "Shevchenko"),
            ("Шостка", "Shostka"),
            ("Кишеньки", "Kyshenky"),
            ("Щербухи", "Shcherbukhy"),
            ("Гоща", "Hoshcha"),
            ("Гаращенко", "Harashchenko"),
            ("Юрій", "Yurii"),
            ("Корюківка", "Koriukivka"),
            ("Яготин", "Yahotyn"),
            ("Ярошенко", "Yaroshenko"),
            ("Костянтин", "Kostiantyn"),
            ("Знам'янка", "Znamianka"),
            ("Феодосія", "Feodosiia"),
            ("Згорани", "Zghorany"),
            ("Розгон", "Rozghon"),
        ] {
            assert_eq!(ukrainian(input), expected, "{input}");
        }
    }

    /// Examples of the romanization agreement of BGN and PCGN, and of the
    /// toponymic guidelines that Ukraine gave to the United Nations.
    #[test]
    fn further_official_examples_convert_as_published() {
        for (input, expected) in [
            ("Єди-Кую", "Yedy-Kuiu"),
            ("Побєда", "Pobieda"),
            ("Їжівці", "Yizhivtsi"),
            ("Кропивницький", "Kropyvnytskyi"),
            ("Юр'ївка", "Yurivka"),
            ("Поляна", "Poliana"),
            ("Хмельницький", "Khmelnytskyi"),
            ("Запоріжжя", "Zaporizhzhia"),
            ("Щасливе", "Shchaslyve"),
            ("Верхнє", "Verkhnie"),
            ("Катюжанка", "Katiuzhanka"),
            ("Єзупіль", "Yezupil"),
            ("В'язівок", "Viazivok"),
            ("Мліїв", "Mliiv"),
            ("Дуб'є", "Dubie"),
            ("Мар'янівка", "Marianivka"),
            ("Яр-під-Зайчиком", "Yar-pid-Zaichykom"),
            ("Гори-Стрийовецькі", "Hory-Stryiovetski"),
            ("Ічня", "Ichnia"),
        ] {
            assert_eq!(ukrainian(input), expected, "{input}");
        }
    }

    #[test]
    fn a_word_starts_after_anything_but_a_letter_or_an_apostrophe() {
        // The start of the text, a space, a hyphen, and punctuation.
        assert_eq!(
            ukrainian("Яна Юрій-Євген (Їжак) 5я"),
            "Yana Yurii-Yevhen (Yizhak) 5ya"
        );
        // A letter, a soft sign, and each kind of apostrophe.
        assert_eq!(
            ukrainian("мія мья м'я м\u{2019}я м\u{2bc}я"),
            "miia mia mia mia mia"
        );
        // A Latin letter counts as a letter.
        assert_eq!(ukrainian("xя"), "xia");
    }

    #[test]
    fn an_apostrophe_is_only_dropped_inside_a_ukrainian_word() {
        assert_eq!(
            ukrainian("п'ять, 'я', it's, д' x"),
            "piat, 'ya', it's, d' x"
        );
        assert_eq!(ukrainian("\u{2019}я д\u{2019}"), "'ya d'");
    }

    #[test]
    fn the_output_takes_the_case_of_the_ukrainian_letters() {
        for (input, expected) in [
            (
                "ЩЕРБУХИ Щербухи щербухи",
                "SHCHERBUKHY Shcherbukhy shcherbukhy",
            ),
            ("ГАЄВИЧ ЄНАКІЄВЕ", "HAIEVYCH YENAKIIEVE"),
            (
                "ЗГУРСЬКИЙ Згурський згурський",
                "ZGHURSKYI Zghurskyi zghurskyi",
            ),
            ("ЮРІЙ Юрій Я. Ю", "YURII Yurii Ya. Yu"),
            ("ХАРКІВ, КИЇВ", "KHARKIV, KYIV"),
        ] {
            assert_eq!(ukrainian(input), expected, "{input}");
        }
    }

    #[cfg(feature = "all-scripts")]
    #[test]
    fn other_text_converts_as_in_the_neutral_profile() {
        let neutral = Transliterator::default();
        // `ё`, `ъ`, `ы`, and `э` are not Ukrainian letters.
        for text in ["Müller, 12½, 你好, Ελλάδα", "ёж, объём, мы, это"] {
            assert_eq!(ukrainian(text), neutral.transliterate(text), "{text}");
        }
        // The neutral profile reads the letters as Russian ones.
        assert_eq!(neutral.transliterate("Гаєвич, Київ"), "Gaievich, Kiiv");
    }

    #[test]
    fn custom_rules_come_before_the_standard() {
        let converter = Transliterator::new("uk").unwrap();
        let rules = [("Київ", "Kiev")];
        let custom = converter.with_rules(&rules).unwrap();
        assert_eq!(custom.transliterate("Київ, Харків"), "Kiev, Kharkiv");
    }
}
