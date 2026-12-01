//! Chinese family names that are not read as their characters are read in
//! other words.
//!
//! The tables give a Han character one Mandarin reading, the one it has in
//! most words: `曾` is `Ceng`, as in `曾经` (céngjīng, "once"). As a family
//! name the same character is `Zēng`. A dictionary marks such a reading with
//! the note `姓` ("family name"). This module holds those readings, for the
//! name API to use on the family name of a person. It is data: nothing in the
//! conversion of running text calls it, because a rule cannot tell where a
//! family name stands in a text.
//!
//! | Name | Tables | As a family name |
//! | --- | --- | --- |
//! | `曾` | `Ceng` | `Zeng` |
//! | `单` `單` | `Dan` | `Shan` |
//! | `区` `區` | `Qu` | `Ou` |
//! | `仇` | `Chou` | `Qiu` |
//! | `解` | `Jie` | `Xie` |
//! | `查` | `Cha` | `Zha` |
//! | `朴` | `Pu` | `Piao` |
//! | `缪` `繆` | `Mou` | `Miao` |
//! | `翟` | `Di` | `Zhai` |
//! | `薄` | `Bao` | `Bo` |
//! | `都` | `Dou` | `Du` |
//! | `卜` | `Bo` | `Bu` |
//! | `乜` | `Mie` | `Nie` |
//! | `盖` `蓋` | `Gai` | `Ge` |
//! | `乐` `樂` | `Le` | `Yue` |
//! | `覃` | `Tan` | `Qin` |
//! | `賁` | `Bi` | `Ben` (the simplified `贲` is `Ben` in the tables) |
//! | `万俟` `萬俟` | `WanQi` | `MoQi` |
//! | `尉迟` `尉遲` | `WeiChi` | `YuChi` |
//! | `澹台` `澹臺` | `DanTai` | `TanTai` |
//! | `拓跋` | `TaBa` | `TuoBa` |
//! | `单于` `單于` | `DanYu` | `ChanYu` |
//! | `乐正` `樂正` | `LeZheng` | `YueZheng` |
//!
//! These are all the names with another reading among the 504 names of the
//! Hundred Family Surnames (百家姓), the 100 most common names in the Ministry
//! of Public Security's report for 2019, and the 400 most common names of
//! Yuan Yida and Qiu Jiaru (中国四百大姓, 2013). `tools/family_names.py`
//! compares every name of the three lists, in its simplified and its
//! traditional form, with the tables.
//!
//! Each reading has the note `姓` under it in two dictionaries: the Xinhua
//! Zidian (新华字典), as 汉典 gives it at <https://www.zdic.net>, and the
//! Revised Mandarin Chinese Dictionary of the Ministry of Education in
//! Taipei (重編國語辭典修訂本), at <https://www.moedict.tw>. The script quotes
//! the note for each name.
//!
//! A reading is spelled as the tables spell it: without tones, a capital for
//! each syllable, and no space in a name of two characters.
//!
//! What this module does not do:
//!
//! - It does not find the family name in a text. The caller gives it text
//!   that starts with one.
//! - Some names have two readings, and families differ: `乐` is `Yuè` for
//!   some and `Lè` for others, and `覃` is `Qín` or `Tán`. [`family_name`]
//!   gives the reading the lists give. [`other_reading`] gives the second
//!   one, for a caller that offers both.
//! - `单于` and `乐正` are names of two characters, and `单` and `乐` are names
//!   too. A person called `单于飞` may be `Shan Yufei`. The longer name is
//!   read first here.
//! - Names outside the three lists are not covered: `员` (Yùn), `繁` (Pó),
//!   `种` (Chóng), `祭` (Zhài) and `召` (Shào) are examples.

/// The reading of the family name at the start of `text`, where it is not the
/// reading the tables give its characters, and the number of characters the
/// name has (one or two). `None` means the tables read the name rightly, or
/// the text does not start with a family name known here.
///
/// A name of two characters is tried first: `尉迟恭` is `YuChi` and two
/// characters, while `尉` on its own is `Wei`, as in the tables.
pub(super) fn family_name(text: &str) -> Option<(&'static str, usize)> {
    let mut scalars = text.chars();
    let first = scalars.next()?;
    if let Some(reading) = scalars.next().and_then(|second| double(first, second)) {
        return Some((reading, 2));
    }
    single(first).map(|reading| (reading, 1))
}

/// A second reading of the family name at the start of `text`, which some
/// families of that name use, and the number of characters of the name.
///
/// For `乐`, `覃`, `盖` and `賁` it is the reading of the tables, which
/// [`family_name`] replaces. For `隗` and `钭` the tables hold the first
/// reading and this is the other one. `朴` is `Pu` in Taiwan.
pub(super) fn other_reading(text: &str) -> Option<(&'static str, usize)> {
    let reading = match text.chars().next()? {
        '乐' => "Le",  // 乐
        '樂' => "Le",  // 樂
        '覃' => "Tan", // 覃
        '盖' => "Gai", // 盖
        '蓋' => "Gai", // 蓋
        '隗' => "Kui", // 隗
        '钭' => "Tou", // 钭
        '鈄' => "Tou", // 鈄
        '賁' => "Bi",  // 賁
        '朴' => "Pu",  // 朴
        _ => return None,
    };
    Some((reading, 1))
}

/// The reading of a family name of one character, where the tables have
/// another. The comment on each line is the name, for `tools/family_names.py`.
fn single(name: char) -> Option<&'static str> {
    Some(match name {
        '曾' => "Zeng", // 曾
        '单' => "Shan", // 单
        '單' => "Shan", // 單
        '区' => "Ou",   // 区
        '區' => "Ou",   // 區
        '仇' => "Qiu",  // 仇
        '解' => "Xie",  // 解
        '查' => "Zha",  // 查
        '朴' => "Piao", // 朴
        '缪' => "Miao", // 缪
        '繆' => "Miao", // 繆
        '翟' => "Zhai", // 翟
        '薄' => "Bo",   // 薄
        '都' => "Du",   // 都
        '卜' => "Bu",   // 卜
        '乜' => "Nie",  // 乜
        '盖' => "Ge",   // 盖
        '蓋' => "Ge",   // 蓋
        '乐' => "Yue",  // 乐
        '樂' => "Yue",  // 樂
        '覃' => "Qin",  // 覃
        '賁' => "Ben",  // 賁
        _ => return None,
    })
}

/// The reading of a family name of two characters, where the tables have
/// another for either character.
fn double(first: char, second: char) -> Option<&'static str> {
    Some(match (first, second) {
        ('万', '俟') => "MoQi",     // 万俟
        ('萬', '俟') => "MoQi",     // 萬俟
        ('尉', '迟') => "YuChi",    // 尉迟
        ('尉', '遲') => "YuChi",    // 尉遲
        ('澹', '台') => "TanTai",   // 澹台
        ('澹', '臺') => "TanTai",   // 澹臺
        ('拓', '跋') => "TuoBa",    // 拓跋
        ('单', '于') => "ChanYu",   // 单于
        ('單', '于') => "ChanYu",   // 單于
        ('乐', '正') => "YueZheng", // 乐正
        ('樂', '正') => "YueZheng", // 樂正
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::{family_name, other_reading};

    #[test]
    fn a_family_name_has_its_own_reading() {
        assert_eq!(family_name("曾国藩"), Some(("Zeng", 1)));
        assert_eq!(family_name("单田芳"), Some(("Shan", 1)));
        assert_eq!(family_name("區"), Some(("Ou", 1)));
        assert_eq!(family_name("仇英"), Some(("Qiu", 1)));
        assert_eq!(family_name("解缙"), Some(("Xie", 1)));
        assert_eq!(family_name("查良镛"), Some(("Zha", 1)));
        assert_eq!(family_name("朴树"), Some(("Piao", 1)));
    }

    #[test]
    fn a_name_of_two_characters_is_read_before_its_first_character() {
        assert_eq!(family_name("尉迟恭"), Some(("YuChi", 2)));
        assert_eq!(family_name("尉遲恭"), Some(("YuChi", 2)));
        assert_eq!(family_name("万俟卨"), Some(("MoQi", 2)));
        assert_eq!(family_name("单于"), Some(("ChanYu", 2)));
        assert_eq!(family_name("单"), Some(("Shan", 1)));
        assert_eq!(family_name("乐正克"), Some(("YueZheng", 2)));
        assert_eq!(family_name("乐毅"), Some(("Yue", 1)));
    }

    #[test]
    fn a_name_that_the_tables_read_rightly_has_no_entry() {
        assert_eq!(family_name("张伟"), None);
        assert_eq!(family_name("尉"), None);
        assert_eq!(family_name("万里"), None);
        assert_eq!(family_name("欧阳修"), None);
        assert_eq!(family_name(""), None);
        assert_eq!(family_name("Zeng"), None);
    }

    #[test]
    fn a_second_reading_is_offered_apart() {
        assert_eq!(other_reading("乐嘉"), Some(("Le", 1)));
        assert_eq!(other_reading("覃"), Some(("Tan", 1)));
        assert_eq!(other_reading("隗囂"), Some(("Kui", 1)));
        assert_eq!(other_reading("曾"), None);
        assert_eq!(other_reading(""), None);
    }
}
