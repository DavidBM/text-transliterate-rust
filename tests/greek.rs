//! The Greek locales follow ELOT 743, the standard of Greek passports.

use text_transliterate::{TransliterationError, Transliterator};

#[cfg(not(feature = "el"))]
#[test]
fn the_greek_profile_needs_its_feature() {
    for name in ["el", "el_GR", "el-CY", "el_GR.UTF-8", "el_GR@euro"] {
        assert_eq!(
            Transliterator::new(name).err(),
            Some(TransliterationError::LocaleFeatureDisabled("el")),
            "{name}"
        );
    }
}

#[cfg(feature = "el")]
mod elot743 {
    use super::*;

    fn greek(text: &str) -> String {
        let converter = Transliterator::new("el_GR").unwrap();
        let value = converter.transliterate(text).into_owned();
        let mut written = String::new();
        converter.write_transliteration(text, &mut written).unwrap();
        assert_eq!(written, value, "{text}");
        assert_eq!(converter.try_transliterate(text).unwrap(), value, "{text}");
        value
    }

    #[test]
    fn every_greek_locale_name_selects_the_profile() {
        for name in ["el", "el_GR", "el-CY", "el_GR.UTF-8", "el_GR@euro"] {
            let converter = Transliterator::new(name).unwrap();
            assert_eq!(converter.transliterate("Ευαγγελία"), "Evangelia", "{name}");
        }
        assert_eq!(
            Transliterator::new("el_XX").err(),
            Some(TransliterationError::UnknownLocale)
        );
    }

    /// Names with the output of the Hellenic Passport Centre's converter
    /// (passport.gov.gr, `GrElotConverter`).
    #[test]
    fn names_match_the_passport_centre_converter() {
        for (input, expected) in [
            ("Γεώργιος Παπαδόπουλος", "Georgios Papadopoulos"),
            ("Ευάγγελος", "Evangelos"),
            ("Ευθύμιος", "Efthymios"),
            ("Ελευθέριος", "Eleftherios"),
            ("Παύλος", "Pavlos"),
            ("Σταύρος", "Stavros"),
            ("Αυγερινός", "Avgerinos"),
            ("Αυξέντιος", "Afxentios"),
            ("Αχιλλεύς", "Achillefs"),
            ("Ευφροσύνη", "Effrosyni"),
            ("Ευτυχία", "Eftychia"),
            ("Ναυσικά", "Nafsika"),
            ("Μπάμπης", "Bampis"),
            ("Χαράλαμπος", "Charalampos"),
            ("Γιάκομπ", "Giakob"),
            ("Γκίκας", "Gkikas"),
            ("Αγγελική", "Angeliki"),
            ("Ντίνος", "Ntinos"),
            ("Κωνσταντίνος", "Konstantinos"),
            ("Τζαννετάκης", "Tzannetakis"),
            ("Τσίπρας", "Tsipras"),
            ("Κυριάκος Μητσοτάκης", "Kyriakos Mitsotakis"),
            ("Ντόρα Μπακογιάννη", "Ntora Bakogianni"),
            ("Γιάννης Αντετοκούνμπο", "Giannis Antetokounmpo"),
            ("Αικατερίνη", "Aikaterini"),
            ("Ειρήνη", "Eirini"),
            ("Οικονόμου", "Oikonomou"),
            ("Χρήστος", "Christos"),
            ("Ιωάννης", "Ioannis"),
            ("Υψηλάντης", "Ypsilantis"),
            ("Φωτεινή", "Foteini"),
            ("Βασίλειος", "Vasileios"),
            ("Ηλίας", "Ilias"),
            ("Θεόδωρος", "Theodoros"),
            ("Ξενοφών", "Xenofon"),
            ("Ψαρράς", "Psarras"),
            ("Παπαϊωάννου", "Papaioannou"),
            ("Καΐρης", "Kairis"),
            ("Ταΰγετος", "Taygetos"),
            ("Προϋπολογισμός", "Proypologismos"),
            ("Μωυσής", "Moysis"),
            ("Ογκολόγος", "Ogkologos"),
            ("Εγχείρηση", "Encheirisi"),
            ("Λάρυγξ", "Larynx"),
            ("Ευαγγελία-Μπέττυ", "Evangelia-Betty"),
            ("Μπαμπ", "Bab"),
            ("ΑΫΛΟΣ", "AYLOS"),
            ("ΆΥΛΟΣ", "AYLOS"),
            ("ΑΥΛΟΣ", "AVLOS"),
            ("ΘΑΛΗΣ", "THALIS"),
            ("Θαλής", "Thalis"),
        ] {
            assert_eq!(greek(input), expected, "{input}");
        }
    }

    /// The examples of note 10 of the standard, without their accents.
    #[test]
    fn an_accented_upsilon_still_reads_with_its_vowel() {
        for (input, expected) in [
            ("αύρ", "avr"),
            ("αύχ", "afch"),
            ("εύβ", "evv"),
            ("εύξ", "efx"),
            ("ηύρ", "ivr"),
            ("ηύξ", "ifx"),
        ] {
            assert_eq!(greek(input), expected, "{input}");
        }
    }

    #[test]
    fn a_pair_is_read_letter_by_letter_when_its_accents_say_so() {
        for (input, expected) in [
            // The accent is on the first vowel.
            ("άυλος όυ έυ ήυ", "aylos oy ey iy"),
            // The upsilon has a diaeresis.
            ("αϋ εϋ ηϋ οϋ αΰ", "ay ey iy oy ay"),
            // The same letters, with the marks as separate characters.
            ("α\u{301}υ αυ\u{308} αυ\u{301}ρ ου\u{301}", "ay ay avr ou"),
            ("α\u{308}\u{301}υ\u{344}", "ay"),
        ] {
            assert_eq!(greek(input), expected, "{input}");
        }
    }

    #[test]
    fn the_sound_of_upsilon_follows_the_next_letter() {
        // A vowel or a voiced consonant makes it `v`.
        assert_eq!(
            greek("αυα αυβ αυγ αυδ αυζ αυλ αυμ αυν αυρ"),
            "ava avv avg avd avz avl avm avn avr"
        );
        assert_eq!(
            greek("ευε ευη ευι ευο ευω ευά ευϊ"),
            "eve evi evi evo evo eva evi"
        );
        // Everything else makes it `f`, and so does the end of the word.
        assert_eq!(
            greek("αυθ αυκ αυξ αυπ αυσ αυς αυτ αυφ αυχ αυψ"),
            "afth afk afx afp afs afs aft aff afch afps"
        );
        assert_eq!(greek("αυ ευ. ηυ, αυx"), "af ef. if, afx");
    }

    #[test]
    fn mp_is_b_at_the_edges_of_a_word() {
        assert_eq!(greek("μπαμπάς λάμπα κομπ"), "bampas lampa kob");
        assert_eq!(greek("Μπ ΜΠ μπ"), "B B b");
        assert_eq!(greek("ά\u{301}μπα x-μπα αμπ-x"), "ampa x-ba ab-x");
    }

    #[test]
    fn the_output_takes_the_case_of_the_greek_letters() {
        for (input, expected) in [
            ("ΟΥΡΑΝΟΣ Ουρανός ουρανός", "OURANOS Ouranos ouranos"),
            ("ΕΥΑΓΓΕΛΟΣ Ευάγγελος", "EVANGELOS Evangelos"),
            ("ΜΠΑΜΠΗΣ Μπάμπης", "BAMPIS Bampis"),
            ("ΓΚΙΚΑΣ Γκίκας", "GKIKAS Gkikas"),
            ("ΧΑΡΑ Χαρά ΨΑΡΙ Ψάρι", "CHARA Chara PSARI Psari"),
            ("Χ. Θ Ψ", "Ch. Th Ps"),
            ("ΑΧ ΨΥΧΗ", "ACH PSYCHI"),
            ("ΆΓΓΕΛΟΣ Άγγελος", "ANGELOS Angelos"),
        ] {
            assert_eq!(greek(input), expected, "{input}");
        }
    }

    #[cfg(feature = "all-scripts")]
    #[test]
    fn other_text_converts_as_in_the_neutral_profile() {
        let neutral = Transliterator::default();
        for text in ["Müller, Жуков, 12½, 你好", "μ µm ; ·", "ἁγία ᾳ"] {
            assert_eq!(greek(text), neutral.transliterate(text), "{text}");
        }
    }

    /// Every profile reads Greek as the standard does: the neutral profile
    /// and a locale of another language give what `el` gives.
    #[cfg(feature = "all-scripts")]
    #[test]
    fn every_profile_reads_greek_as_the_locale_does() {
        let neutral = Transliterator::default();
        assert_eq!(
            neutral.transliterate("Ευάγγελος Μπάμπης"),
            "Evangelos Bampis"
        );
        let words = [
            "Γεωργίου",
            "Παπαδόπουλος",
            "Σταύρος",
            "ΓΕΩΡΓΙΟΥ ΑΥΓΗ",
            "Αυτοκίνητο, Ευτυχία. Αχιλλεύς",
            "αϋπνία άυλος όυ οϋ ού",
            "Οὐρανός αὐτός εὖ αῦ",
            "α υ, αυ αυα αυθ ευ. ευξ Ευ1",
            "μπ Μπ ΜΠ μΠ αμπ α μπ μπέμπα Εμπορος",
            "γγ αγγ γκ γξ γχ Σφίγξ Έγχρωμος",
            "ηύρα ΗΥ ΕΥ οΥ Ου ΟΥ",
            "Aυ aυ ςυ βυ Жυ 山υ",
            "Τζον Ντίνος Θεοδωράκης Ξενάκης",
            // In normalization form D.
            "Σταυ\u{301}ρος α\u{301}υλος αυ\u{308}πνι\u{301}α Γεωργι\u{301}ου",
            "Ευα\u{301}γγελος Μπα\u{301}μπης Αχιλλευ\u{301}ς ου\u{301} ο\u{301}υ ου\u{308}",
        ];
        for text in words {
            assert_eq!(neutral.transliterate(text), greek(text), "{text}");
        }
        // Each character of the Greek block on its own, and every pair of
        // two, also those that no table maps.
        let locale = Transliterator::new("el").unwrap();
        let letters: Vec<char> = ('\u{370}'..='\u{3ff}').collect();
        for &first in &letters {
            let alone = String::from(first);
            assert_eq!(
                neutral.transliterate(&alone),
                locale.transliterate(&alone),
                "{alone}"
            );
            for &second in &letters {
                for text in [
                    format!("{first}{second}"),
                    format!("α{first}{second}α"),
                    format!("{first}{second}τ"),
                ] {
                    assert_eq!(
                        neutral.transliterate(&text),
                        locale.transliterate(&text),
                        "{text}"
                    );
                }
            }
        }
        #[cfg(feature = "all-locales")]
        for locale in ["de", "ru", "tr", "ja", "ko", "uk"] {
            let other = Transliterator::new(locale).unwrap();
            assert_eq!(
                other.transliterate("Γεωργίου Σταύρος Μπάμπης"),
                "Georgiou Stavros Bampis",
                "{locale}"
            );
        }
    }

    #[test]
    fn custom_rules_come_before_the_greek_rules() {
        let converter = Transliterator::new("el").unwrap();
        let rules = [("ου", "u"), ("Γιώργος", "George")];
        let custom = converter.with_rules(&rules).unwrap();
        assert_eq!(
            custom.transliterate("Γιώργος Παπαδόπουλος"),
            "George Papadopulos"
        );
    }
}
