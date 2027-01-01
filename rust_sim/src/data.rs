use crate::ids::{
    BondId, Faction, Gender, HeroId, Quality, RoleClass, TreasureId, TreasureType, Troop,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub const TAG_XIANREN: u8 = 1 << 0;
pub const TAG_HUANGJIN: u8 = 1 << 1;
pub const TAG_GUAN: u8 = 1 << 2;
pub const TAG_SUN: u8 = 1 << 3;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HeroPanel {
    pub cost: u8,
    pub b_atk: f64,
    pub b_int: f64,
    pub b_def: f64,
    pub b_spd: f64,
    pub g_atk: f64,
    pub g_int: f64,
    pub g_def: f64,
    pub g_spd: f64,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct HeroDef {
    pub id: HeroId,
    pub hid: String,
    pub name: String,
    pub faction: Faction,
    pub cost: u8,
    pub troops: [Troop; 2],
    pub troop_count: usize,
    pub role: String,
    pub role_class: RoleClass,
    pub initial_quality: Quality,
    pub cur_quality: Quality,
    pub panels: [Option<HeroPanel>; 5],
    pub g_atk: f64,
    pub g_int: f64,
    pub g_def: f64,
    pub g_spd: f64,
    pub b_atk: f64,
    pub b_int: f64,
    pub b_def: f64,
    pub b_spd: f64,
    pub innate_name: String,
    pub sk1_name: String,
    pub sk2_name: String,
    pub gender: Gender,
    pub tags: u8,
    pub owned: bool,
    pub red: u8,
    pub sim_level: u8,
    pub roster_level: u8,
}

impl HeroDef {
    #[inline]
    pub fn has_troop(&self, tr: Troop) -> bool {
        (0..self.troop_count).any(|i| self.troops[i] == tr)
    }

    #[inline]
    pub fn troops_slice(&self) -> &[Troop] {
        &self.troops[..self.troop_count]
    }

    #[allow(dead_code)]
    #[inline]
    pub fn has_tag(&self, bit: u8) -> bool {
        (self.tags & bit) != 0
    }

    #[inline]
    pub fn skill_name(&self, skill_idx: u8) -> &str {
        if skill_idx == 2 && !self.sk2_name.is_empty() {
            &self.sk2_name
        } else {
            &self.sk1_name
        }
    }

    #[inline]
    pub fn has_sk2(&self) -> bool {
        !self.sk2_name.is_empty()
    }

    #[inline]
    pub fn panel_for_quality(&self, q: Quality) -> HeroPanel {
        let eff = q.max(self.initial_quality);
        if let Some(p) = self.panels[eff as usize] {
            return p;
        }
        HeroPanel {
            cost: self.cost,
            b_atk: self.b_atk,
            b_int: self.b_int,
            b_def: self.b_def,
            b_spd: self.b_spd,
            g_atk: self.g_atk,
            g_int: self.g_int,
            g_def: self.g_def,
            g_spd: self.g_spd,
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct TreasureDef {
    pub id: TreasureId,
    pub tid: String,
    pub name: String,
    pub quality: String,
    pub initial_quality: Quality,
    pub cur_quality: Quality,
    pub category: String,
    pub ttype: TreasureType,
    pub prob: f64,
    pub prob_by_q: [f64; 5],
    pub owned: bool,
    pub cur_level: u8,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct BondDef {
    pub id: BondId,
    pub name: String,
    pub req: u8,
    pub members: Vec<HeroId>,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct GameData {
    pub heroes: Vec<HeroDef>,         // indexed by HeroId as usize (79)
    pub treasures: Vec<TreasureDef>,  // indexed by TreasureId as usize (113)
    pub bonds: Vec<BondDef>,          // indexed by BondId as usize (54)
    pub cost_cap: u8,
    pub owned_heroes: Vec<HeroId>,
    pub owned_treasures: Vec<TreasureId>,
    pub owned_treasure_mask: u128,
    pub lv10_treasure_mask: u128,
}

#[derive(Deserialize)]
struct FullGameJson {
    #[serde(rename = "01_全武将图鉴(79)")]
    heroes: Vec<RawHeroRow>,
    #[serde(rename = "03_全宝物图鉴(113)")]
    treasures: Vec<RawTreasureRow>,
    #[serde(rename = "04_缘分羁绊汇总(54)")]
    bonds: Vec<RawBondRow>,
}

#[derive(Deserialize)]
struct RawHeroRow {
    #[serde(rename = "编号")]
    hid: String,
    #[serde(rename = "武将")]
    name: String,
    #[serde(rename = "阵营")]
    faction: String,
    #[serde(rename = "御值")]
    cost: String,
    #[serde(rename = "兵种")]
    troops: String,
    #[serde(rename = "定位标签")]
    role: String,
    #[serde(rename = "初始品质", default)]
    initial_quality: String,
    #[serde(rename = "武力成长")]
    g_atk: String,
    #[serde(rename = "智力成长")]
    g_int: String,
    #[serde(rename = "统率成长")]
    g_def: String,
    #[serde(rename = "先攻成长")]
    g_spd: String,
    #[serde(rename = "基础武力", default)]
    b_atk: f64,
    #[serde(rename = "基础智力", default)]
    b_int: f64,
    #[serde(rename = "基础统率", default)]
    b_def: f64,
    #[serde(rename = "基础先攻", default)]
    b_spd: f64,
    #[serde(rename = "自带宝物")]
    innate_name: String,
    #[serde(rename = "橙色专属战法（战法预览）")]
    skills_raw: String,
}

#[derive(Deserialize)]
struct RawTreasureRow {
    #[serde(rename = "编号")]
    tid: String,
    #[serde(rename = "宝物名")]
    name: String,
    #[serde(rename = "品质")]
    quality: String,
    #[serde(rename = "类别")]
    category: String,
    #[serde(rename = "类型")]
    ttype: String,
    #[serde(rename = "概率")]
    prob: String,
}

#[derive(Deserialize)]
struct TreasureSkillsFile {
    treasures: Vec<RawTreasureSkillRow>,
}

#[derive(Deserialize)]
struct RawTreasureSkillRow {
    name: String,
    #[serde(rename = "upProbability", default)]
    up_probability: Vec<Vec<f64>>,
}

#[derive(Deserialize)]
struct RawBondRow {
    #[serde(rename = "缘分名称")]
    name: String,
    #[serde(rename = "激活人数")]
    req: String,
    #[serde(rename = "成员")]
    members: String,
}

#[derive(Deserialize)]
struct MyRosterJson {
    meta: RosterMeta,
    owned_heroes: Vec<OwnedHeroRow>,
    owned_treasures: Vec<OwnedTreasureRow>,
}

#[derive(Deserialize)]
struct RosterMeta {
    cost_cap: u8,
}

#[derive(Deserialize)]
struct OwnedHeroRow {
    name: String,
    red: u8,
    level: u8,
    #[serde(default)]
    quality: Option<String>,
}

#[derive(Deserialize)]
struct OwnedTreasureRow {
    name: String,
    level: u8,
    #[serde(default)]
    quality: Option<String>,
}

fn parse_skill_name(raw: &str, prefix: &str) -> String {
    if let Some(pos) = raw.find(prefix) {
        let rest = &raw[pos + prefix.len()..];
        let end = rest
            .find(|c| c == '：' || c == ':' || c == '\n')
            .unwrap_or(rest.len());
        rest[..end].trim().to_string()
    } else {
        String::new()
    }
}

fn compute_role_class(id: HeroId, role: &str) -> RoleClass {
    if role.contains("治疗") {
        return RoleClass::Heal;
    }
    if role.contains("防御")
        || matches!(
            id,
            HeroId::CaoCao
                | HeroId::SunJian
                | HeroId::GaoShun
                | HeroId::ZhouTai
                | HeroId::CaoRen
                | HeroId::WenChou
                | HeroId::ChenDao
                | HeroId::YuJin
                | HeroId::DaQiao
                | HeroId::ZhangLiang
        )
    {
        return RoleClass::Tank;
    }
    if role.contains("智力")
        || matches!(
            id,
            HeroId::SiMaYi
                | HeroId::PangTong
                | HeroId::ZhuGeLiang
                | HeroId::LiRu
                | HeroId::XiaoQiao
                | HeroId::ZhangBaoQun
        )
    {
        return RoleClass::Int;
    }
    if role.contains("武力") {
        return RoleClass::Phys;
    }
    RoleClass::Sup
}

fn is_female(id: HeroId) -> bool {
    matches!(
        id,
        HeroId::ZhangChunHua
            | HeroId::HuangYueYing
            | HeroId::GuanYinPing
            | HeroId::MaYunLu
            | HeroId::SunShangXiang
            | HeroId::DaQiao
            | HeroId::XiaoQiao
            | HeroId::DiaoChan
            | HeroId::CaiYan
    )
}

/// 01b_低星武将升阶对照(24)：蓝→紫 与 蓝/紫→橙 实机/预览 1 级面板与御值。
/// 注：管亥升橙面板游戏内暂为「待补」，此处返回 `None` 仅更新御值至 4。
fn promoted_hero_panel(id: HeroId, q: Quality, init: HeroPanel) -> Option<HeroPanel> {
    let p = |cost, b_atk, b_int, b_def, b_spd, g_atk, g_int, g_def, g_spd| HeroPanel {
        cost,
        b_atk,
        b_int,
        b_def,
        b_spd,
        g_atk,
        g_int,
        g_def,
        g_spd,
    };
    match (id, q) {
        // 4 名良将(蓝) 升紫
        (HeroId::NiuJin, Quality::Purple) => {
            Some(p(2, 74.0, 57.0, 65.0, 48.0, 2.05, 1.69, 1.82, 1.37))
        }
        (HeroId::MengDa, Quality::Purple) => {
            Some(p(2, 69.0, 67.0, 68.0, 48.0, 1.96, 1.82, 1.81, 1.37))
        }
        (HeroId::PanZhang, Quality::Purple) => {
            Some(p(2, 73.0, 45.0, 69.0, 50.0, 2.39, 1.17, 1.60, 1.52))
        }
        (HeroId::HuCheEr, Quality::Purple) => {
            Some(p(2, 76.0, 61.0, 60.0, 48.0, 2.12, 1.81, 1.61, 1.37))
        }
        // 24 名蓝/紫起步武将 升橙（管亥四维待补，保留初始四维并将御值更新为 4）
        (HeroId::LiDian, Quality::Orange) => {
            Some(p(4, 87.0, 87.0, 86.0, 54.0, 2.02, 1.87, 1.90, 1.56))
        }
        (HeroId::CaoZhang, Quality::Orange) => {
            Some(p(5, 97.0, 44.0, 89.0, 61.0, 2.33, 1.43, 2.09, 1.75))
        }
        (HeroId::CaoHong, Quality::Orange) => {
            Some(p(5, 95.0, 63.0, 78.0, 68.0, 1.24, 1.02, 2.86, 2.05))
        }
        (HeroId::LeJin, Quality::Orange) => {
            Some(p(4, 93.0, 74.0, 93.0, 54.0, 2.71, 1.22, 0.98, 1.65))
        }
        (HeroId::NiuJin, Quality::Orange) => {
            Some(p(4, 82.0, 63.0, 72.0, 53.0, 2.28, 1.88, 2.03, 1.53))
        }
        (HeroId::ChenQun, Quality::Orange) => {
            Some(p(4, 59.0, 97.0, 92.0, 62.0, 1.45, 2.11, 1.90, 1.76))
        }
        (HeroId::GuanPing, Quality::Orange) => {
            Some(p(5, 95.0, 77.0, 81.0, 61.0, 2.25, 1.84, 1.95, 1.75))
        }
        (HeroId::MaDai, Quality::Orange) => {
            Some(p(4, 93.0, 71.0, 88.0, 57.0, 2.43, 0.98, 1.58, 1.72))
        }
        (HeroId::ZhangBaoShu, Quality::Orange) => {
            Some(p(5, 90.0, 60.0, 80.0, 61.0, 2.60, 1.23, 1.89, 1.85))
        }
        (HeroId::MengDa, Quality::Orange) => {
            Some(p(4, 77.0, 75.0, 76.0, 53.0, 2.18, 2.03, 2.01, 1.53))
        }
        (HeroId::MaLiang, Quality::Orange) => {
            Some(p(4, 76.0, 93.0, 78.0, 62.0, 0.89, 2.73, 0.87, 1.86))
        }
        (HeroId::MaSu, Quality::Orange) => {
            Some(p(4, 79.0, 98.0, 79.0, 62.0, 1.66, 2.08, 1.73, 1.76))
        }
        (HeroId::XuSheng, Quality::Orange) => {
            Some(p(5, 91.0, 89.0, 95.0, 61.0, 2.07, 1.86, 1.97, 1.75))
        }
        (HeroId::DingFeng, Quality::Orange) => {
            Some(p(4, 95.0, 83.0, 97.0, 57.0, 2.01, 1.77, 1.79, 1.63))
        }
        (HeroId::LingCao, Quality::Orange) => {
            Some(p(4, 77.0, 58.0, 64.0, 54.0, 2.43, 2.43, 1.93, 1.56))
        }
        (HeroId::HanDang, Quality::Orange) => {
            Some(p(5, 92.0, 76.0, 89.0, 61.0, 2.18, 1.80, 2.00, 1.75))
        }
        (HeroId::PanZhang, Quality::Orange) => {
            Some(p(4, 81.0, 50.0, 77.0, 56.0, 2.65, 1.30, 1.78, 1.69))
        }
        (HeroId::ZhuGeJin, Quality::Orange) => {
            Some(p(4, 65.0, 93.0, 76.0, 62.0, 1.65, 2.23, 1.86, 1.76))
        }
        (HeroId::ZhangLu, Quality::Orange) => {
            Some(p(5, 67.0, 87.0, 87.0, 57.0, 1.86, 2.33, 2.17, 1.62))
        }
        (HeroId::GaoLan, Quality::Orange) => {
            Some(p(5, 95.0, 76.0, 82.0, 57.0, 2.26, 1.84, 1.97, 1.62))
        }
        (HeroId::ShenPei, Quality::Orange) => {
            Some(p(4, 83.0, 92.0, 93.0, 57.0, 1.67, 1.88, 2.00, 1.63))
        }
        (HeroId::ZhangYan, Quality::Orange) => {
            Some(p(4, 95.0, 72.0, 93.0, 57.0, 2.56, 0.77, 1.26, 1.72))
        }
        (HeroId::GuanHai, Quality::Orange) => Some(HeroPanel { cost: 4, ..init }),
        (HeroId::HuCheEr, Quality::Orange) => {
            Some(p(4, 85.0, 68.0, 67.0, 53.0, 2.35, 2.01, 1.79, 1.53))
        }
        _ => None,
    }
}

fn load_treasure_prob_map(full_game_path: &Path) -> HashMap<TreasureId, [f64; 5]> {
    let mut map = HashMap::new();
    let Some(parent) = full_game_path.parent() else {
        return map;
    };
    let skills_path = parent.join("v1.0.7.278").join("treasure_skills_113.json");
    let Ok(s) = fs::read_to_string(&skills_path) else {
        return map;
    };
    let Ok(parsed) = serde_json::from_str::<TreasureSkillsFile>(&s) else {
        return map;
    };
    for row in parsed.treasures {
        let tid = TreasureId::from_name(&row.name)
            .or_else(|| TreasureId::from_name(&row.name.replace('槊', "矟")));
        let Some(id) = tid else {
            continue;
        };
        let mut arr = [0.0f64; 5];
        for q in 2..=4 {
            if let Some(lv_arr) = row.up_probability.get(q - 1) {
                if let Some(&last) = lv_arr.last() {
                    if last > 0.0 {
                        arr[q] = last / 10000.0;
                    }
                }
            }
        }
        map.insert(id, arr);
    }
    map
}

impl GameData {
    pub fn load(full_game_path: &Path, my_roster_path: &Path) -> Result<Self, String> {
        let fg_str = fs::read_to_string(full_game_path)
            .map_err(|e| format!("Failed to read {}: {}", full_game_path.display(), e))?;
        let fg: FullGameJson = serde_json::from_str(&fg_str)
            .map_err(|e| format!("Failed to parse {}: {}", full_game_path.display(), e))?;

        let mr_str = fs::read_to_string(my_roster_path)
            .map_err(|e| format!("Failed to read {}: {}", my_roster_path.display(), e))?;
        let mr: MyRosterJson = serde_json::from_str(&mr_str)
            .map_err(|e| format!("Failed to parse {}: {}", my_roster_path.display(), e))?;

        let treasure_prob_map = load_treasure_prob_map(full_game_path);

        let mut owned_hero_map: [(bool, u8, u8, Option<Quality>); HeroId::COUNT] =
            [(false, 0u8, 1u8, None); HeroId::COUNT];
        let mut owned_heroes = Vec::new();
        for oh in &mr.owned_heroes {
            if let Some(hid) = HeroId::from_name(&oh.name) {
                let q = oh.quality.as_deref().and_then(Quality::from_str);
                owned_hero_map[hid as usize] = (true, oh.red, oh.level, q);
                owned_heroes.push(hid);
            }
        }

        let mut owned_treasure_map: [(bool, u8, Option<Quality>); TreasureId::COUNT] =
            [(false, 0u8, None); TreasureId::COUNT];
        let mut owned_treasures = Vec::new();
        let mut owned_treasure_mask = 0u128;
        let mut lv10_treasure_mask = 0u128;
        for ot in &mr.owned_treasures {
            if let Some(tid) = TreasureId::from_name(&ot.name) {
                let q = ot.quality.as_deref().and_then(Quality::from_str);
                owned_treasure_map[tid as usize] = (true, ot.level, q);
                owned_treasures.push(tid);
                owned_treasure_mask |= tid.bit();
                if ot.level >= 10 {
                    lv10_treasure_mask |= tid.bit();
                }
            }
        }

        let mut heroes_opt: Vec<Option<HeroDef>> = vec![None; HeroId::COUNT];
        for row in fg.heroes {
            let id = HeroId::from_name(&row.name)
                .ok_or_else(|| format!("Unknown hero in JSON: {}", row.name))?;
            let faction = Faction::from_str(row.faction.trim())
                .ok_or_else(|| format!("Unknown faction {} for {}", row.faction, row.name))?;
            let cost: u8 = row
                .cost
                .trim()
                .parse()
                .map_err(|_| format!("Invalid cost {} for {}", row.cost, row.name))?;

            let mut troops = [Troop::Qiang; 2];
            let mut troop_count = 0usize;
            for part in row.troops.split('/') {
                let p = part.trim();
                if !p.is_empty() {
                    if troop_count < 2 {
                        troops[troop_count] = Troop::from_str(p)
                            .ok_or_else(|| format!("Unknown troop {} for {}", p, row.name))?;
                        troop_count += 1;
                    }
                }
            }
            let parse_f = |s: &str| -> Result<f64, String> {
                s.trim()
                    .trim_start_matches('+')
                    .parse::<f64>()
                    .map_err(|_| format!("Invalid growth {} for {}", s, row.name))
            };
            let g_atk = parse_f(&row.g_atk)?;
            let g_int = parse_f(&row.g_int)?;
            let g_def = parse_f(&row.g_def)?;
            let g_spd = parse_f(&row.g_spd)?;

            let sk1_name = parse_skill_name(&row.skills_raw, "1.");
            let sk2_name = parse_skill_name(&row.skills_raw, "2.");

            let mut tags = 0u8;
            if row.role.contains("仙人") {
                tags |= TAG_XIANREN;
            }
            if row.role.contains("黄巾") {
                tags |= TAG_HUANGJIN;
            }
            if row.name.starts_with('关') {
                tags |= TAG_GUAN;
            }
            if row.name.starts_with('孙') {
                tags |= TAG_SUN;
            }

            let initial_quality =
                Quality::from_str(&row.initial_quality).unwrap_or(Quality::Orange);
            let (owned, red, roster_level, quality_opt) = owned_hero_map[id as usize];
            let cur_quality = quality_opt.unwrap_or(initial_quality).max(initial_quality);

            let init_panel = HeroPanel {
                cost,
                b_atk: row.b_atk,
                b_int: row.b_int,
                b_def: row.b_def,
                b_spd: row.b_spd,
                g_atk,
                g_int,
                g_def,
                g_spd,
            };
            let mut panels = [None; 5];
            panels[initial_quality as usize] = Some(init_panel);
            if initial_quality < Quality::Purple {
                panels[Quality::Purple as usize] =
                    promoted_hero_panel(id, Quality::Purple, init_panel);
            }
            if initial_quality < Quality::Orange {
                panels[Quality::Orange as usize] =
                    promoted_hero_panel(id, Quality::Orange, init_panel);
            }
            let eff_panel = panels[cur_quality as usize].unwrap_or(init_panel);

            let role_class = compute_role_class(id, &row.role);
            let gender = if is_female(id) { Gender::F } else { Gender::M };

            heroes_opt[id as usize] = Some(HeroDef {
                id,
                hid: row.hid,
                name: row.name,
                faction,
                cost: eff_panel.cost,
                troops,
                troop_count,
                role: row.role,
                role_class,
                initial_quality,
                cur_quality,
                panels,
                g_atk: eff_panel.g_atk,
                g_int: eff_panel.g_int,
                g_def: eff_panel.g_def,
                g_spd: eff_panel.g_spd,
                b_atk: eff_panel.b_atk,
                b_int: eff_panel.b_int,
                b_def: eff_panel.b_def,
                b_spd: eff_panel.b_spd,
                innate_name: row.innate_name,
                sk1_name,
                sk2_name,
                gender,
                tags,
                owned,
                red,
                sim_level: 41,
                roster_level,
            });
        }
        let heroes: Vec<HeroDef> = heroes_opt
            .into_iter()
            .enumerate()
            .map(|(i, opt)| opt.ok_or_else(|| format!("Missing HeroId index {}", i)))
            .collect::<Result<Vec<_>, _>>()?;

        let mut treasures_opt: Vec<Option<TreasureDef>> = vec![None; TreasureId::COUNT];
        for row in fg.treasures {
            let id = TreasureId::from_name(&row.name)
                .ok_or_else(|| format!("Unknown treasure in JSON: {}", row.name))?;
            let ttype = TreasureType::from_str(row.ttype.trim())
                .ok_or_else(|| format!("Unknown ttype {} for {}", row.ttype, row.name))?;
            let fallback_prob: f64 = row
                .prob
                .trim()
                .trim_end_matches('%')
                .parse::<f64>()
                .map_err(|_| format!("Invalid prob {} for {}", row.prob, row.name))?
                / 100.0;
            let initial_quality = Quality::from_str(&row.quality).unwrap_or(Quality::Orange);
            let (owned, cur_level, quality_opt) = owned_treasure_map[id as usize];
            let cur_quality = quality_opt.unwrap_or(initial_quality).max(initial_quality);

            let mut prob_by_q = treasure_prob_map.get(&id).copied().unwrap_or([0.0; 5]);
            if prob_by_q[initial_quality as usize] <= 0.0 {
                prob_by_q[initial_quality as usize] = fallback_prob;
            }
            for q in 2..=4 {
                if prob_by_q[q] <= 0.0 {
                    prob_by_q[q] = fallback_prob;
                }
            }
            let prob = prob_by_q[cur_quality as usize];

            treasures_opt[id as usize] = Some(TreasureDef {
                id,
                tid: row.tid,
                name: row.name,
                quality: row.quality,
                initial_quality,
                cur_quality,
                category: row.category,
                ttype,
                prob,
                prob_by_q,
                owned,
                cur_level,
            });
        }
        let treasures: Vec<TreasureDef> = treasures_opt
            .into_iter()
            .enumerate()
            .map(|(i, opt)| opt.ok_or_else(|| format!("Missing TreasureId index {}", i)))
            .collect::<Result<Vec<_>, _>>()?;

        let mut bonds_opt: Vec<Option<BondDef>> = vec![None; BondId::COUNT];
        for row in fg.bonds {
            if let Some(id) = BondId::from_name(&row.name) {
                let req: u8 = row.req.trim().parse().unwrap_or(2);
                let mut members = Vec::new();
                for m in row.members.split('/') {
                    if let Some(hid) = HeroId::from_name(m.trim()) {
                        members.push(hid);
                    }
                }
                bonds_opt[id as usize] = Some(BondDef {
                    id,
                    name: row.name,
                    req,
                    members,
                });
            }
        }
        let bonds: Vec<BondDef> = bonds_opt
            .into_iter()
            .enumerate()
            .map(|(i, opt)| opt.ok_or_else(|| format!("Missing BondId index {}", i)))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(GameData {
            heroes,
            treasures,
            bonds,
            cost_cap: mr.meta.cost_cap,
            owned_heroes,
            owned_treasures,
            owned_treasure_mask,
            lv10_treasure_mask,
        })
    }

    #[allow(dead_code)]
    pub fn set_hero_quality(&mut self, id: HeroId, q: Quality) {
        let h = &mut self.heroes[id as usize];
        let eff = q.max(h.initial_quality);
        h.cur_quality = eff;
        let p = h.panel_for_quality(eff);
        h.cost = p.cost;
        h.b_atk = p.b_atk;
        h.b_int = p.b_int;
        h.b_def = p.b_def;
        h.b_spd = p.b_spd;
        h.g_atk = p.g_atk;
        h.g_int = p.g_int;
        h.g_def = p.g_def;
        h.g_spd = p.g_spd;
    }

    #[allow(dead_code)]
    pub fn set_treasure_quality(&mut self, id: TreasureId, q: Quality) {
        let t = &mut self.treasures[id as usize];
        let eff = q.max(t.initial_quality);
        t.cur_quality = eff;
        t.prob = t.prob_by_q[eff as usize];
    }

    #[inline]
    pub fn hero(&self, id: HeroId) -> &HeroDef {
        &self.heroes[id as usize]
    }

    #[inline]
    pub fn treasure(&self, id: TreasureId) -> &TreasureDef {
        &self.treasures[id as usize]
    }
}
