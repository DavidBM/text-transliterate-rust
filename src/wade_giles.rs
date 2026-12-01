//! Wade-Giles, as a passport of Taiwan prints it.
//!
//! Wade-Giles is the spelling of Mandarin that Thomas Wade and Herbert Giles
//! made in the nineteenth century. Most people in Taiwan have their name in
//! it: `張` is `Chang`, where pinyin writes `Zhang`. This module turns one
//! pinyin syllable, as the tables spell it, into Wade-Giles, for the name API
//! to use on a name from Taiwan. Nothing in the conversion of running text
//! calls it.
//!
//! The source is the comparison table of the Bureau of Consular Affairs,
//! Ministry of Foreign Affairs, Taipei: 護照外文姓名拼音對照表, published 28 May
//! 2026, <https://www.boca.gov.tw/cp-2-4226-c0eff-1.html>. A citizen may
//! choose among Hanyu Pinyin, Tongyong Pinyin, Wade-Giles and MPS II, and the
//! table gives every syllable in all four. `tests/data/wade-giles-boca.tsv`
//! holds its 409 rows, and a test checks each one.
//!
//! The Bureau prints Wade-Giles in capitals, without the apostrophe and
//! without the marks on its vowels. The table below does the same, with a
//! capital at the start only, as the crate's tables write a syllable.
//!
//! | Pinyin | Wade-Giles | Rule |
//! | --- | --- | --- |
//! | `Bao` `Dong` `Gao` | `Pao` `Tung` `Kao` | `b d g` are `p t k` |
//! | `Pan` `Tang` `Kong` | `Pan` `Tang` `Kung` | `p t k` are `p' t' k'`, and the apostrophe is not printed |
//! | `Zhang` `Chang` | `Chang` `Chang` | `zh` is `ch`, and `ch` is `ch'` |
//! | `Jiang` `Qiu` `Xie` | `Chiang` `Chiu` `Hsieh` | `j q x` are `ch ch' hs` |
//! | `Zeng` `Cai` `Zi` `Si` | `Tseng` `Tsai` `Tzu` `Ssu` | `z c` are `ts ts'`, and `tz tz'` in `zi ci` |
//! | `Ren` `Ri` | `Jen` `Jih` | `r` is `j` |
//! | `Xu` `Lyu` `Yu` | `Hsu` `Lu` `Yu` | `ü` is printed as `u` |
//! | `Xie` `Lian` `Yan` | `Hsieh` `Lien` `Yen` | `ie` is `ieh`, and `ian` is `ien` |
//! | `Luo` `Guo` | `Lo` `Kuo` | `uo` is `o`, but not after `g k h sh` |
//! | `Gui` `Hui` | `Kuei` `Hui` | `ui` is `uei` after `g k` |
//! | `Zhong` `Xiong` | `Chung` `Hsiung` | `ong` is `ung` |
//! | `He` `Ke` `Ge` | `Ho` `Ko` `Ko` | `e` is `o` after `g k h` |
//! | `You` | `Yu` | the same as `Yu` for pinyin `yu` |
//!
//! Where the Bureau allows two spellings, [`wade_giles`] gives one and
//! [`other_spelling`] the other:
//!
//! | Pinyin | Bureau | Here | Other |
//! | --- | --- | --- | --- |
//! | `Ge` `Ke` | `KE` or `KO` | `Ko` | `Ke` |
//! | `He` | `HE` or `HO` | `Ho` | `He` |
//! | `E` | `E` or `O` | `O` | `E` |
//! | `Yi` | `YI` or `I` | `Yi` | `I` |
//!
//! `Ko`, `Ho` and `O` are what Wade and Giles wrote, and what the families
//! `柯`, `葛`, `何` and `賀` of Taiwan use. For `yi` their spelling is the one
//! letter `I`, and the Bureau's first spelling, `Yi`, is taken.
//!
//! What this module does not do:
//!
//! - It does not tell which system a person chose. A passport of Taiwan may
//!   also have Hanyu Pinyin, Tongyong Pinyin, MPS II, a spelling of the
//!   Taiwanese or Hakka reading, or a spelling the family has always used.
//! - Without the apostrophe, two pinyin syllables often share a spelling:
//!   `Chang` is `zhang` and `chang`, and `Chu` is `zhu`, `chu`, `ju` and `qu`.
//!   The conversion cannot be undone.
//! - It does not join syllables. A given name of two syllables has a hyphen
//!   in a passport of Taiwan (`Ying-wen`), which the caller writes.
//! - It reads the tables' spelling only, with a capital at the start:
//!   `Zhang`, not `zhang` or `ZHANG`.

/// The Wade-Giles spelling of one pinyin syllable, as a passport of Taiwan
/// prints it: no apostrophe, no marks, a capital at the start. `pinyin` is a
/// syllable without tone as the crate's tables spell it, so `lü` is `Lyu`.
/// `None` means `pinyin` is not a syllable of Mandarin in that spelling.
///
/// The table holds every syllable of the Bureau's table and ten more that
/// some character has as its reading (`Dia`, `Kei`, `Rua` and others), by
/// the same rules. `Lyue` and `Nyue` are read as `Lue` and `Nue`.
pub(super) fn wade_giles(pinyin: &str) -> Option<&'static str> {
    Some(match pinyin {
        // BEGIN TABLE (tools/wade_giles.py)
        "A" => "A",
        "Ai" => "Ai",
        "An" => "An",
        "Ang" => "Ang",
        "Ao" => "Ao",
        "Ba" => "Pa",
        "Bai" => "Pai",
        "Ban" => "Pan",
        "Bang" => "Pang",
        "Bao" => "Pao",
        "Bei" => "Pei",
        "Ben" => "Pen",
        "Beng" => "Peng",
        "Bi" => "Pi",
        "Bian" => "Pien",
        "Biang" => "Piang",
        "Biao" => "Piao",
        "Bie" => "Pieh",
        "Bin" => "Pin",
        "Bing" => "Ping",
        "Bo" => "Po",
        "Bong" => "Pung",
        "Bu" => "Pu",
        "Ca" => "Tsa",
        "Cai" => "Tsai",
        "Can" => "Tsan",
        "Cang" => "Tsang",
        "Cao" => "Tsao",
        "Ce" => "Tse",
        "Cei" => "Tsei",
        "Cen" => "Tsen",
        "Ceng" => "Tseng",
        "Cha" => "Cha",
        "Chai" => "Chai",
        "Chan" => "Chan",
        "Chang" => "Chang",
        "Chao" => "Chao",
        "Che" => "Che",
        "Chen" => "Chen",
        "Cheng" => "Cheng",
        "Chi" => "Chih",
        "Chong" => "Chung",
        "Chou" => "Chou",
        "Chu" => "Chu",
        "Chua" => "Chua",
        "Chuai" => "Chuai",
        "Chuan" => "Chuan",
        "Chuang" => "Chuang",
        "Chui" => "Chui",
        "Chun" => "Chun",
        "Chuo" => "Cho",
        "Ci" => "Tzu",
        "Cong" => "Tsung",
        "Cou" => "Tsou",
        "Cu" => "Tsu",
        "Cuan" => "Tsuan",
        "Cui" => "Tsui",
        "Cun" => "Tsun",
        "Cuo" => "Tso",
        "Da" => "Ta",
        "Dai" => "Tai",
        "Dan" => "Tan",
        "Dang" => "Tang",
        "Dao" => "Tao",
        "De" => "Te",
        "Dei" => "Tei",
        "Den" => "Ten",
        "Deng" => "Teng",
        "Di" => "Ti",
        "Dia" => "Tia",
        "Dian" => "Tien",
        "Diang" => "Tiang",
        "Diao" => "Tiao",
        "Die" => "Tieh",
        "Din" => "Tin",
        "Ding" => "Ting",
        "Diu" => "Tiu",
        "Dong" => "Tung",
        "Dou" => "Tou",
        "Du" => "Tu",
        "Duan" => "Tuan",
        "Dui" => "Tui",
        "Dun" => "Tun",
        "Duo" => "To",
        "E" => "O",
        "Ei" => "Ei",
        "En" => "En",
        "Eng" => "Eng",
        "Er" => "Erh",
        "Fa" => "Fa",
        "Fan" => "Fan",
        "Fang" => "Fang",
        "Fei" => "Fei",
        "Fen" => "Fen",
        "Feng" => "Feng",
        "Fiao" => "Fiao",
        "Fo" => "Fo",
        "Fou" => "Fou",
        "Fu" => "Fu",
        "Ga" => "Ka",
        "Gai" => "Kai",
        "Gan" => "Kan",
        "Gang" => "Kang",
        "Gao" => "Kao",
        "Ge" => "Ko",
        "Gei" => "Kei",
        "Gen" => "Ken",
        "Geng" => "Keng",
        "Gong" => "Kung",
        "Gou" => "Kou",
        "Gu" => "Ku",
        "Gua" => "Kua",
        "Guai" => "Kuai",
        "Guan" => "Kuan",
        "Guang" => "Kuang",
        "Gui" => "Kuei",
        "Gun" => "Kun",
        "Guo" => "Kuo",
        "Ha" => "Ha",
        "Hai" => "Hai",
        "Han" => "Han",
        "Hang" => "Hang",
        "Hao" => "Hao",
        "He" => "Ho",
        "Hei" => "Hei",
        "Hen" => "Hen",
        "Heng" => "Heng",
        "Hong" => "Hung",
        "Hou" => "Hou",
        "Hu" => "Hu",
        "Hua" => "Hua",
        "Huai" => "Huai",
        "Huan" => "Huan",
        "Huang" => "Huang",
        "Hui" => "Hui",
        "Hun" => "Hun",
        "Huo" => "Huo",
        "Ji" => "Chi",
        "Jia" => "Chia",
        "Jian" => "Chien",
        "Jiang" => "Chiang",
        "Jiao" => "Chiao",
        "Jie" => "Chieh",
        "Jin" => "Chin",
        "Jing" => "Ching",
        "Jiong" => "Chiung",
        "Jiu" => "Chiu",
        "Ju" => "Chu",
        "Juan" => "Chuan",
        "Jue" => "Chueh",
        "Jun" => "Chun",
        "Ka" => "Ka",
        "Kai" => "Kai",
        "Kan" => "Kan",
        "Kang" => "Kang",
        "Kao" => "Kao",
        "Ke" => "Ko",
        "Kei" => "Kei",
        "Ken" => "Ken",
        "Keng" => "Keng",
        "Kong" => "Kung",
        "Kou" => "Kou",
        "Ku" => "Ku",
        "Kua" => "Kua",
        "Kuai" => "Kuai",
        "Kuan" => "Kuan",
        "Kuang" => "Kuang",
        "Kui" => "Kuei",
        "Kun" => "Kun",
        "Kuo" => "Kuo",
        "La" => "La",
        "Lai" => "Lai",
        "Lan" => "Lan",
        "Lang" => "Lang",
        "Lao" => "Lao",
        "Le" => "Le",
        "Lei" => "Lei",
        "Leng" => "Leng",
        "Li" => "Li",
        "Lia" => "Lia",
        "Lian" => "Lien",
        "Liang" => "Liang",
        "Liao" => "Liao",
        "Lie" => "Lieh",
        "Lin" => "Lin",
        "Ling" => "Ling",
        "Liu" => "Liu",
        "Lo" => "Lo",
        "Long" => "Lung",
        "Lou" => "Lou",
        "Lu" => "Lu",
        "Luan" => "Luan",
        "Lue" => "Lueh",
        "Lun" => "Lun",
        "Luo" => "Lo",
        "Lyu" => "Lu",
        "Lyue" => "Lueh",
        "Ma" => "Ma",
        "Mai" => "Mai",
        "Man" => "Man",
        "Mang" => "Mang",
        "Mao" => "Mao",
        "Me" => "Me",
        "Mei" => "Mei",
        "Men" => "Men",
        "Meng" => "Meng",
        "Mi" => "Mi",
        "Mian" => "Mien",
        "Miao" => "Miao",
        "Mie" => "Mieh",
        "Min" => "Min",
        "Ming" => "Ming",
        "Miu" => "Miu",
        "Mo" => "Mo",
        "Mou" => "Mou",
        "Mu" => "Mu",
        "Na" => "Na",
        "Nai" => "Nai",
        "Nan" => "Nan",
        "Nang" => "Nang",
        "Nao" => "Nao",
        "Ne" => "Ne",
        "Nei" => "Nei",
        "Nen" => "Nen",
        "Neng" => "Neng",
        "Ni" => "Ni",
        "Nian" => "Nien",
        "Niang" => "Niang",
        "Niao" => "Niao",
        "Nie" => "Nieh",
        "Nin" => "Nin",
        "Ning" => "Ning",
        "Niu" => "Niu",
        "Nong" => "Nung",
        "Nou" => "Nou",
        "Nu" => "Nu",
        "Nuan" => "Nuan",
        "Nue" => "Nueh",
        "Nun" => "Nun",
        "Nuo" => "No",
        "Nyu" => "Nu",
        "Nyue" => "Nueh",
        "O" => "O",
        "Ou" => "Ou",
        "Pa" => "Pa",
        "Pai" => "Pai",
        "Pan" => "Pan",
        "Pang" => "Pang",
        "Pao" => "Pao",
        "Pei" => "Pei",
        "Pen" => "Pen",
        "Peng" => "Peng",
        "Pi" => "Pi",
        "Pian" => "Pien",
        "Piao" => "Piao",
        "Pie" => "Pieh",
        "Pin" => "Pin",
        "Ping" => "Ping",
        "Po" => "Po",
        "Pou" => "Pou",
        "Pu" => "Pu",
        "Qi" => "Chi",
        "Qia" => "Chia",
        "Qian" => "Chien",
        "Qiang" => "Chiang",
        "Qiao" => "Chiao",
        "Qie" => "Chieh",
        "Qin" => "Chin",
        "Qing" => "Ching",
        "Qiong" => "Chiung",
        "Qiu" => "Chiu",
        "Qu" => "Chu",
        "Quan" => "Chuan",
        "Que" => "Chueh",
        "Qun" => "Chun",
        "Ran" => "Jan",
        "Rang" => "Jang",
        "Rao" => "Jao",
        "Re" => "Je",
        "Ren" => "Jen",
        "Reng" => "Jeng",
        "Ri" => "Jih",
        "Rong" => "Jung",
        "Rou" => "Jou",
        "Ru" => "Ju",
        "Rua" => "Jua",
        "Ruan" => "Juan",
        "Rui" => "Jui",
        "Run" => "Jun",
        "Ruo" => "Jo",
        "Sa" => "Sa",
        "Sai" => "Sai",
        "San" => "San",
        "Sang" => "Sang",
        "Sao" => "Sao",
        "Se" => "Se",
        "Sen" => "Sen",
        "Seng" => "Seng",
        "Sha" => "Sha",
        "Shai" => "Shai",
        "Shan" => "Shan",
        "Shang" => "Shang",
        "Shao" => "Shao",
        "She" => "She",
        "Shei" => "Shei",
        "Shen" => "Shen",
        "Sheng" => "Sheng",
        "Shi" => "Shih",
        "Shou" => "Shou",
        "Shu" => "Shu",
        "Shua" => "Shua",
        "Shuai" => "Shuai",
        "Shuan" => "Shuan",
        "Shuang" => "Shuang",
        "Shui" => "Shui",
        "Shun" => "Shun",
        "Shuo" => "Shuo",
        "Si" => "Ssu",
        "Song" => "Sung",
        "Sou" => "Sou",
        "Su" => "Su",
        "Suan" => "Suan",
        "Sui" => "Sui",
        "Sun" => "Sun",
        "Suo" => "So",
        "Ta" => "Ta",
        "Tai" => "Tai",
        "Tan" => "Tan",
        "Tang" => "Tang",
        "Tao" => "Tao",
        "Te" => "Te",
        "Teng" => "Teng",
        "Ti" => "Ti",
        "Tian" => "Tien",
        "Tiao" => "Tiao",
        "Tie" => "Tieh",
        "Ting" => "Ting",
        "Tong" => "Tung",
        "Tou" => "Tou",
        "Tu" => "Tu",
        "Tuan" => "Tuan",
        "Tui" => "Tui",
        "Tun" => "Tun",
        "Tuo" => "To",
        "Wa" => "Wa",
        "Wai" => "Wai",
        "Wan" => "Wan",
        "Wang" => "Wang",
        "Wei" => "Wei",
        "Wen" => "Wen",
        "Weng" => "Weng",
        "Wo" => "Wo",
        "Wu" => "Wu",
        "Xi" => "Hsi",
        "Xia" => "Hsia",
        "Xian" => "Hsien",
        "Xiang" => "Hsiang",
        "Xiao" => "Hsiao",
        "Xie" => "Hsieh",
        "Xin" => "Hsin",
        "Xing" => "Hsing",
        "Xiong" => "Hsiung",
        "Xiu" => "Hsiu",
        "Xu" => "Hsu",
        "Xuan" => "Hsuan",
        "Xue" => "Hsueh",
        "Xun" => "Hsun",
        "Ya" => "Ya",
        "Yai" => "Yai",
        "Yan" => "Yen",
        "Yang" => "Yang",
        "Yao" => "Yao",
        "Ye" => "Yeh",
        "Yi" => "Yi",
        "Yin" => "Yin",
        "Ying" => "Ying",
        "Yo" => "Yo",
        "Yong" => "Yung",
        "You" => "Yu",
        "Yu" => "Yu",
        "Yuan" => "Yuan",
        "Yue" => "Yueh",
        "Yun" => "Yun",
        "Za" => "Tsa",
        "Zai" => "Tsai",
        "Zan" => "Tsan",
        "Zang" => "Tsang",
        "Zao" => "Tsao",
        "Ze" => "Tse",
        "Zei" => "Tsei",
        "Zen" => "Tsen",
        "Zeng" => "Tseng",
        "Zha" => "Cha",
        "Zhai" => "Chai",
        "Zhan" => "Chan",
        "Zhang" => "Chang",
        "Zhao" => "Chao",
        "Zhe" => "Che",
        "Zhei" => "Chei",
        "Zhen" => "Chen",
        "Zheng" => "Cheng",
        "Zhi" => "Chih",
        "Zhong" => "Chung",
        "Zhou" => "Chou",
        "Zhu" => "Chu",
        "Zhua" => "Chua",
        "Zhuai" => "Chuai",
        "Zhuan" => "Chuan",
        "Zhuang" => "Chuang",
        "Zhui" => "Chui",
        "Zhun" => "Chun",
        "Zhuo" => "Cho",
        "Zi" => "Tzu",
        "Zong" => "Tsung",
        "Zou" => "Tsou",
        "Zu" => "Tsu",
        "Zuan" => "Tsuan",
        "Zui" => "Tsui",
        "Zun" => "Tsun",
        "Zuo" => "Tso",
        // END TABLE
        _ => return None,
    })
}

/// The second Wade-Giles spelling that the Bureau allows for `pinyin`, for
/// the five syllables that have one.
pub(super) fn other_spelling(pinyin: &str) -> Option<&'static str> {
    Some(match pinyin {
        "Ge" | "Ke" => "Ke",
        "He" => "He",
        "E" => "E",
        "Yi" => "I",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{other_spelling, wade_giles};

    #[test]
    fn the_names_of_the_task_are_spelled_as_in_taiwan() {
        assert_eq!(wade_giles("Zhang"), Some("Chang"));
        assert_eq!(wade_giles("Xie"), Some("Hsieh"));
        assert_eq!(wade_giles("Xu"), Some("Hsu"));
        assert_eq!(wade_giles("Zhou"), Some("Chou"));
        assert_eq!(wade_giles("Cai"), Some("Tsai"));
        assert_eq!(wade_giles("Lyu"), Some("Lu"));
    }

    #[test]
    fn a_syllable_is_read_in_the_spelling_of_the_tables_only() {
        assert_eq!(wade_giles("zhang"), None);
        assert_eq!(wade_giles("ZHANG"), None);
        assert_eq!(wade_giles("Zhangwei"), None);
        assert_eq!(wade_giles(""), None);
        assert_eq!(wade_giles("張"), None);
    }

    #[test]
    fn the_bureau_allows_a_second_spelling_for_five_syllables() {
        assert_eq!(wade_giles("He"), Some("Ho"));
        assert_eq!(other_spelling("He"), Some("He"));
        assert_eq!(wade_giles("Yi"), Some("Yi"));
        assert_eq!(other_spelling("Yi"), Some("I"));
        assert_eq!(other_spelling("Zhang"), None);
    }
}
