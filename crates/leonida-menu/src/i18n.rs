//! Simplified Chinese presentation layer. Game IDs and configuration remain upstream values.
use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

const DATA: &str = include_str!("zh.tsv");
const CATALOG: &str = include_str!("official-names.tsv");

pub struct CatalogName {
    pub display: &'static str,
    pub english: &'static str,
}

/// Exact item IDs, not English names: names can be shared by unrelated assets.
pub fn catalog_name(id: &str) -> Option<&'static CatalogName> {
    static NAMES: OnceLock<HashMap<&'static str, CatalogName>> = OnceLock::new();
    NAMES.get_or_init(|| CATALOG.lines().map(|line| {
        let fields: Vec<_> = line.split('\t').collect();
        (fields[0], CatalogName { display: fields[1], english: fields[3] })
    }).collect()).get(id)
}

pub fn catalog_help(id: &str, original_help: &str) -> Option<String> {
    catalog_name(id).map(|name| format!(
        "{}；英文：{}。{}", name.display, name.english, translate(original_help)
    ))
}

fn dictionary() -> &'static HashMap<String, &'static str> {
    static DICT: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    DICT.get_or_init(|| DATA.lines().filter_map(|line| {
        let (en, zh) = line.split_once('\t')?;
        Some((en.to_ascii_lowercase(), zh))
    }).collect())
}

pub fn translate(text: &str) -> Cow<'_, str> {
    if let Some(zh) = dictionary().get(&text.to_ascii_lowercase()) {
        return Cow::Borrowed(zh);
    }
    // Generated catalogue descriptions retain model names and internal IDs.
    if text.starts_with("Spawns a ") {
        return Cow::Borrowed("在附近生成所选载具；船只需要开阔水面。左右方向键翻页。");
    }
    if text.ends_with(": carry it, with 250 rounds. Left and Right turn the page.") {
        return Cow::Borrowed("给予所选武器及250发弹药。左右方向键翻页。");
    }
    if let Some(hour) = text.strip_prefix("The time of day to ").and_then(|s| s.strip_suffix('.')) {
        return Cow::Owned(format!("将游戏时间设为 {hour}。"));
    }
    if text.ends_with(" rank, 0-100 (character progress; applies at once).") {
        return Cow::Borrowed("设置角色属性等级，范围0至100；立即影响角色进度。");
    }
    if text.ends_with("On foot only. Type to filter the list.") {
        return Cow::Borrowed("切换所选角色模型，仅限步行时使用。输入英文筛选列表。");
    }
    if text.starts_with("Type to search ") {
        return Cow::Borrowed("输入英文名称搜索...");
    }
    if text.starts_with("GHST Trainer ") && text.contains("GPL-3.0-or-later") {
        return Cow::Borrowed("GHST 0.4.6 简体中文社区版。F4开关；方向键移动，回车确认，退格返回。GPL-3.0-or-later。");
    }
    for (suffix, translated_suffix) in [(" on", "已开启"), (" off", "已关闭")] {
        if let Some(label) = text.strip_suffix(suffix)
            && let Some(zh) = dictionary().get(&label.to_ascii_lowercase())
        {
            return Cow::Owned(format!("{zh}：{translated_suffix}"));
        }
    }
    Cow::Borrowed(text)
}

/// Rasterise only characters used by the translation, rather than the whole CJK range.
pub fn characters() -> BTreeSet<char> {
    let mut out: BTreeSet<char> = DATA.lines()
        .filter_map(|line| line.split_once('\t').map(|(_, zh)| zh))
        .flat_map(str::chars).filter(|c| !c.is_ascii()).collect();
    out.extend(CATALOG.chars().filter(|c| !c.is_ascii()));
    for c in include_str!("i18n.rs").chars() {
        if !c.is_ascii() { out.insert(c); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_never_changes_game_identifiers() {
        assert_eq!(translate("player.god"), "player.god");
        assert_eq!(translate("LOADOUT_CHEAT_BASIC_WEAPONS"), "LOADOUT_CHEAT_BASIC_WEAPONS");
        assert_eq!(translate("GOD MODE"), "无敌模式");
        assert_eq!(translate("God mode on"), "无敌模式：已开启");
    }

    #[test]
    fn official_names_cover_every_vehicle_and_weapon_by_id() {
        let ids: BTreeSet<_> = CATALOG.lines()
            .map(|line| line.split('\t').next().unwrap()).collect();
        assert_eq!(ids.len(), 382);
        assert_eq!(CATALOG.lines().count(), 382);
        for (_, model) in crate::catalog::VEHICLES {
            assert!(catalog_name(&format!("model.{model}")).is_some(), "{model}");
        }
        for weapon in crate::catalog::WEAPONS {
            let name = catalog_name(&format!("weapon.{:08x}", weapon.hash)).unwrap();
            assert_eq!(name.english, weapon.name);
            assert!(!name.display.contains('['));
        }
        assert_eq!(catalog_name("weapon.ed6e6008").unwrap().display, "开山刀");
        assert_eq!(catalog_name("model.dubsta").unwrap().display, "贝飞特迪布达");
        assert_ne!(catalog_name("model.trailerbaggage1").unwrap().display,
                   catalog_name("model.trailerbaggage2").unwrap().display);
    }

    #[test]
    fn all_fixed_menu_labels_are_translated() {
        let mut missing = BTreeSet::new();
        for page in crate::tree::pages() {
            assert_ne!(translate(page.title), page.title);
            for item in page.items {
                if item.id.starts_with("model.") || item.id.starts_with("ped.")
                    || item.id.starts_with("weapon.") || item.label == "Mandy" {
                    continue;
                }
                if !item.label.is_empty() && translate(item.label) == item.label {
                    missing.insert(item.label.to_owned());
                }
            }
        }
        assert!(missing.is_empty(), "Missing menu translations: {missing:?}");
    }
}
