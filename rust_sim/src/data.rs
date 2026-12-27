use crate::ids::{BondId, Faction, Gender, HeroId, RoleClass, TreasureId, TreasureType, Troop};
use serde::Deserialize;
use std::fs;
use std::path::Path;

pub const TAG_XIANREN: u8 = 1 << 0;
pub const TAG_HUANGJIN: u8 = 1 << 1;
pub const TAG_GUAN: u8 = 1 << 2;
pub const TAG_SUN: u8 = 1 << 3;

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
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct TreasureDef {
    pub id: TreasureId,
    pub tid: String,
    pub name: String,
    pub quality: String,
    pub category: String,
    pub ttype: TreasureType,
    pub prob: f64,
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
}

#[derive(Deserialize)]
struct OwnedTreasureRow {
    name: String,
    level: u8,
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

        let mut owned_hero_map = [(false, 0u8, 1u8); HeroId::COUNT];
        let mut owned_heroes = Vec::new();
        for oh in &mr.owned_heroes {
            if let Some(hid) = HeroId::from_name(&oh.name) {
                owned_hero_map[hid as usize] = (true, oh.red, oh.level);
                owned_heroes.push(hid);
            }
        }

        let mut owned_treasure_map = [(false, 0u8); TreasureId::COUNT];
        let mut owned_treasures = Vec::new();
        let mut owned_treasure_mask = 0u128;
        let mut lv10_treasure_mask = 0u128;
        for ot in &mr.owned_treasures {
            if let Some(tid) = TreasureId::from_name(&ot.name) {
                owned_treasure_map[tid as usize] = (true, ot.level);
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

            let (owned, red, roster_level) = owned_hero_map[id as usize];
            let role_class = compute_role_class(id, &row.role);
            let gender = if is_female(id) { Gender::F } else { Gender::M };

            heroes_opt[id as usize] = Some(HeroDef {
                id,
                hid: row.hid,
                name: row.name,
                faction,
                cost,
                troops,
                troop_count,
                role: row.role,
                role_class,
                g_atk,
                g_int,
                g_def,
                g_spd,
                b_atk: row.b_atk,
                b_int: row.b_int,
                b_def: row.b_def,
                b_spd: row.b_spd,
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
            let prob: f64 = row
                .prob
                .trim()
                .trim_end_matches('%')
                .parse::<f64>()
                .map_err(|_| format!("Invalid prob {} for {}", row.prob, row.name))?
                / 100.0;
            let (owned, cur_level) = owned_treasure_map[id as usize];
            treasures_opt[id as usize] = Some(TreasureDef {
                id,
                tid: row.tid,
                name: row.name,
                quality: row.quality,
                category: row.category,
                ttype,
                prob,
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

    #[inline]
    pub fn hero(&self, id: HeroId) -> &HeroDef {
        &self.heroes[id as usize]
    }

    #[inline]
    pub fn treasure(&self, id: TreasureId) -> &TreasureDef {
        &self.treasures[id as usize]
    }
}
