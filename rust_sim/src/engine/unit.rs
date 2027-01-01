use crate::data::{GameData, TAG_GUAN, TAG_SUN, TAG_XIANREN};
use crate::ids::{
    BuffKind, CtrlType, DotType, Faction, Gender, HeroId, LianhuanMode, Pos, Quality, TreasureId,
    Troop,
};
use serde::{Deserialize, Serialize};

pub const MAX_TURNS: i8 = 8;
#[allow(dead_code)]
pub const BASE_TROOPS: f64 = 8400.0;
pub const MAX_TEMP_BUFFS: usize = 64;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct UnitSpec {
    pub hero: HeroId,
    pub pos: Pos,
    pub skill_idx: u8,
    pub treasures: [TreasureId; 2],
    pub treasure_len: u8,
    pub troop: Troop,
    pub red_override: Option<u8>,
    pub level_override: Option<u8>,
    pub troops_override: Option<f64>,
    pub quality_override: Option<Quality>,
}

impl UnitSpec {
    #[inline]
    pub fn new(
        hero: HeroId,
        pos: Pos,
        skill_idx: u8,
        t0: TreasureId,
        t1: TreasureId,
        troop: Troop,
    ) -> Self {
        Self {
            hero,
            pos,
            skill_idx,
            treasures: [t0, t1],
            treasure_len: 2,
            troop,
            red_override: None,
            level_override: None,
            troops_override: None,
            quality_override: None,
        }
    }

    #[inline]
    pub fn with_red(mut self, red: u8) -> Self {
        self.red_override = Some(red);
        self
    }

    #[allow(dead_code)]
    #[inline]
    pub fn with_quality(mut self, q: Quality) -> Self {
        self.quality_override = Some(q);
        self
    }

    pub fn to_json(&self) -> UnitSpecJson {
        let treasures = (0..self.treasure_len as usize)
            .map(|i| self.treasures[i].name().to_string())
            .collect();
        UnitSpecJson {
            hero_name: self.hero.name().to_string(),
            pos: self.pos.as_str().to_string(),
            skill_idx: self.skill_idx,
            treasures,
            troop: self.troop.as_str().to_string(),
            red_override: self.red_override,
            level_override: self.level_override,
            troops_override: self.troops_override,
            quality_override: self.quality_override,
        }
    }

    pub fn from_json(j: &UnitSpecJson, data: &GameData) -> Result<Self, String> {
        let hero = HeroId::from_name(&j.hero_name)
            .ok_or_else(|| format!("Unknown hero {}", j.hero_name))?;
        let pos = Pos::from_str(&j.pos).ok_or_else(|| format!("Unknown pos {}", j.pos))?;
        let h = data.hero(hero);
        let troop = if j.troop.is_empty() {
            h.troops[0]
        } else {
            let tr = Troop::from_str(&j.troop)
                .ok_or_else(|| format!("Unknown troop {}", j.troop))?;
            if h.has_troop(tr) { tr } else { h.troops[0] }
        };
        let mut treasures = [TreasureId::YunChenShuangQiang; 2];
        let mut tlen = 0u8;
        for tn in j.treasures.iter().take(2) {
            treasures[tlen as usize] = TreasureId::from_name(tn)
                .ok_or_else(|| format!("Unknown treasure {}", tn))?;
            tlen += 1;
        }
        Ok(Self {
            hero,
            pos,
            skill_idx: j.skill_idx,
            treasures,
            treasure_len: tlen,
            troop,
            red_override: j.red_override,
            level_override: j.level_override,
            troops_override: j.troops_override,
            quality_override: j.quality_override,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UnitSpecJson {
    pub hero_name: String,
    pub pos: String,
    pub skill_idx: u8,
    pub treasures: Vec<String>,
    pub troop: String,
    pub red_override: Option<u8>,
    pub level_override: Option<u8>,
    pub troops_override: Option<f64>,
    #[serde(default)]
    pub quality_override: Option<Quality>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct URef {
    pub side: usize,
    pub idx: usize,
}

#[derive(Copy, Clone, Debug)]
pub struct Pool {
    pub items: [URef; 6],
    pub len: usize,
}

impl Pool {
    #[inline]
    pub fn new() -> Self {
        Self {
            items: [URef { side: 0, idx: 0 }; 6],
            len: 0,
        }
    }
    #[inline]
    pub fn push(&mut self, r: URef) {
        debug_assert!(self.len < 6);
        self.items[self.len] = r;
        self.len += 1;
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    #[inline]
    pub fn as_slice(&self) -> &[URef] {
        &self.items[..self.len]
    }
    #[allow(dead_code)]
    #[inline]
    pub fn as_mut_slice(&mut self) -> &mut [URef] {
        &mut self.items[..self.len]
    }
}

#[derive(Copy, Clone, Debug)]
pub struct TempBuff {
    pub kind: BuffKind,
    pub val: f64,
    pub turns: i8,
}

#[derive(Copy, Clone, Debug)]
pub struct DotSlot {
    pub turns: i8,
    pub src_side: u8,
    pub src_idx: u8,
}

impl DotSlot {
    pub const EMPTY: Self = Self {
        turns: 0,
        src_side: 0,
        src_idx: 0,
    };
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Unit {
    pub hero: HeroId,
    pub faction: Faction,
    pub gender: Gender,
    pub tags: u8,
    pub side: usize,
    pub idx: usize,
    pub pos: Pos,
    pub troop: Troop,
    pub quality: Quality,
    /// Effective skill index: 0 = no orange skill, 1 = sk1, 2 = sk2
    pub sk: u8,
    pub treasures: [TreasureId; 2],
    pub treasure_len: u8,
    pub treasure_mask: u128,

    pub base_atk: f64,
    pub base_int: f64,
    pub base_def: f64,
    pub base_spd: f64,

    pub perm_atk: f64,
    pub perm_int: f64,
    pub perm_def: f64,
    pub perm_spd: f64,

    pub temp_buffs: [TempBuff; MAX_TEMP_BUFFS],
    pub temp_len: usize,
    pub dots: [DotSlot; DotType::COUNT],
    pub dot_order: [u8; DotType::COUNT], // tracks insertion order for cleanse parity
    pub dot_count: u8,
    pub ctrls: [i8; CtrlType::COUNT],
    pub ctrl_order: [u8; CtrlType::COUNT],
    pub ctrl_count: u8,
    pub provoke_src: i8, // -1 if None

    pub max_hp: f64,
    pub hp: f64,
    pub wounded: f64,
    pub shield: f64,
    pub shield_turns: i8,
    pub resist_stacks: i16,
    pub resist_turns: i8,
    pub resist_from_zhoutai: i16,
    pub xuming_turns: i8,
    pub tenacity_turns: i8,
    pub calm_turns: i8,
    pub keji_turns: i8,
    pub wuxie_turns: i8,
    pub bihuo_turns: i8,
    pub no_aid_turns: i8,
    pub hard_heal_turns: i8,
    pub immune_turns: i8,
    pub wusheng_turns: i8,
    pub yaoshi_turns: i8,

    pub dmg_up_perm: f64,
    pub phys_dmg_up_perm: f64,
    pub int_dmg_up_perm: f64,
    pub dmg_down_perm: f64,
    pub phys_dmg_down_perm: f64,
    pub int_dmg_down_perm: f64,
    pub dot_dmg_down_perm: f64,
    pub penetration_perm: f64,
    pub crit_rate_perm: f64,
    pub phys_crit_perm: f64,
    pub int_crit_perm: f64,
    pub crit_dmg_perm: f64,
    pub combo_perm: f64,
    pub dodge_perm: f64,
    pub must_hit_turns: i8,
    pub heal_out_perm: f64,
    pub heal_in_perm: f64,
    pub lifesteal_phys_perm: f64,
    pub lifesteal_int_perm: f64,
    pub reflect_phys_perm: f64,
    pub reflect_int_perm: f64,
    pub active_prob_perm: f64,
    pub pursuit_prob_perm: f64,
    pub innate_prob_perm: f64,
    pub atk_coeff_bonus: f64,

    pub yunlong_stacks: i8,
    pub yunlong_thresh_mask: u8, // bit0=80, bit1=60, bit2=30
    pub lvbu_stacks: i8,
    pub sima_ls_stacks: i8,
    pub sima_crit_stacks: i8,
    pub sima_debuff_turn: i8,
    pub caoren_dr_stacks: i8,
    pub dianwei_zhongyong: i8,
    pub zhangliao_poshi: i8,
    pub zhangliao_dodge_cnt: i8,
    pub gongsun_dodge_cnt: i8,
    pub taishici_extra_turn: i8,
    pub ganning_ruiqi: i8,
    pub yuanshao_phys_ord: i8,
    pub yuanshao_int_ord: i8,
    pub dengai_tuntian: i8,
    pub hz_stacks: i8,
    pub jinguo_stacks: i8,
    pub yinhui_stacks: i8,
    pub yangyouji_stacks: i8,
    pub kongque_debuff: i8,
    pub pixiu_triggered: bool,
    pub zongqin_66: bool,
    pub zongqin_33: bool,
    pub zhangliao_undying: bool,
    pub dianwei_triggered: bool,
    pub ganning_triggered: bool,
    pub youfeng_triggered: bool,
    pub tianzimi_next_dr: bool,
    pub yingwu_next_prob: f64,
    pub gyp_next_prob: f64,
    pub gyp_used_turn: i8,
    pub guding_atk_cnt: i16,
    pub qingluo_used_turn: i8,
    pub cangzhu_used_turn: [i8; 3],
    pub qice_used_turn: [i8; 3],
    pub first_skill_dmg_turn: i8,
    pub first_ctrl_turn: i8,
    pub taoyuan_shared_turn: i8,
    pub wusheng_heal_turn: i8,
    pub hurt_this_turn: bool,
    pub huolao_hit_mask: u8,
    pub prep_innate: i8,
    pub prep_t: [i8; 2],
    pub lock_target_idx: i8, // -1 if None
    pub lock_target_turns: i8,
    pub lianhuan_turns: i8,
    pub lianhuan_mode: LianhuanMode,
    pub mafei_turns: i8,
    pub xiuzheng_turns: i8,
    pub xiuzheng_nuke_src: i8, // -1 if None
    pub xianzhen_turns: i8,
    pub xianzhen_atk_bonus: f64,
    pub xianzhen_def_bonus: f64,
    pub xianzhen_hits_turn: i8,
    pub lusu_buff_turns: i8,
    pub lusu_src_idx: i8, // -1 if None
    pub acted_active_turn: i8,
    pub dot_ticked_turn: i8,
    pub dealt_dmg: f64,
    pub done_heal: f64,
}

impl Unit {
    #[inline]
    pub fn alive(&self) -> bool {
        self.hp > 0.5
    }

    #[inline]
    pub fn hp_ratio(&self) -> f64 {
        (self.hp / self.max_hp).max(0.0)
    }

    #[inline]
    pub fn lost_ratio(&self) -> f64 {
        (1.0 - self.hp / self.max_hp).max(0.0)
    }

    #[inline]
    pub fn has_treasure(&self, t: TreasureId) -> bool {
        (self.treasure_mask & t.bit()) != 0
    }

    #[inline]
    pub fn has_tag(&self, bit: u8) -> bool {
        (self.tags & bit) != 0
    }

    #[inline]
    pub fn is_guan(&self) -> bool {
        self.has_tag(TAG_GUAN)
    }

    #[inline]
    pub fn is_sun(&self) -> bool {
        self.has_tag(TAG_SUN)
    }

    #[inline]
    pub fn is_xianren(&self) -> bool {
        self.has_tag(TAG_XIANREN)
    }

    #[inline]
    pub fn has_dot_type(&self, d: DotType) -> bool {
        self.dots[d as usize].turns > 0
    }

    #[inline]
    pub fn has_dot(&self) -> bool {
        self.dot_count > 0
    }

    #[inline]
    pub fn has_ctrl(&self, c: CtrlType) -> bool {
        self.ctrls[c as usize] > 0
    }

    #[inline]
    pub fn is_controlled(&self) -> bool {
        self.ctrl_count > 0
    }

    #[inline]
    pub fn set_dot(&mut self, d: DotType, turns: i8, src_side: u8, src_idx: u8) {
        let di = d as usize;
        if self.dots[di].turns <= 0 {
            self.dot_order[self.dot_count as usize] = di as u8;
            self.dot_count += 1;
        }
        self.dots[di] = DotSlot {
            turns,
            src_side,
            src_idx,
        };
    }

    #[inline]
    pub fn remove_dot(&mut self, d: DotType) {
        let di = d as usize;
        if self.dots[di].turns > 0 {
            self.dots[di] = DotSlot::EMPTY;
            let cnt = self.dot_count as usize;
            for i in 0..cnt {
                if self.dot_order[i] == di as u8 {
                    for j in i..(cnt - 1) {
                        self.dot_order[j] = self.dot_order[j + 1];
                    }
                    self.dot_count -= 1;
                    break;
                }
            }
        }
    }

    #[inline]
    pub fn set_ctrl(&mut self, c: CtrlType, turns: i8) {
        let ci = c as usize;
        if self.ctrls[ci] <= 0 {
            self.ctrl_order[self.ctrl_count as usize] = ci as u8;
            self.ctrl_count += 1;
            self.ctrls[ci] = turns;
        } else if turns > self.ctrls[ci] {
            self.ctrls[ci] = turns;
        }
    }

    #[inline]
    pub fn clear_ctrls(&mut self) {
        self.ctrls = [0; CtrlType::COUNT];
        self.ctrl_count = 0;
    }

    #[inline]
    pub fn clear_dots(&mut self) {
        self.dots = [DotSlot::EMPTY; DotType::COUNT];
        self.dot_count = 0;
    }

    #[inline]
    pub fn add_temp(&mut self, kind: BuffKind, val: f64, turns: i8) {
        if self.temp_len < MAX_TEMP_BUFFS {
            self.temp_buffs[self.temp_len] = TempBuff { kind, val, turns };
            self.temp_len += 1;
        } else {
            // Merge into existing same-kind/same-turns slot if full (rare)
            for i in 0..self.temp_len {
                if self.temp_buffs[i].kind == kind && self.temp_buffs[i].turns == turns {
                    self.temp_buffs[i].val += val;
                    return;
                }
            }
        }
    }

    #[inline]
    pub fn get_temp(&self, kind: BuffKind) -> f64 {
        if self.temp_len == 0 {
            return 0.0;
        }
        if self.keji_turns > 0 && kind.is_keji_blocked() {
            return 0.0;
        }
        let mut s = 0.0;
        for i in 0..self.temp_len {
            let b = self.temp_buffs[i];
            if b.kind == kind && b.turns > 0 {
                s += b.val;
            }
        }
        s
    }

    #[inline]
    pub fn has_positive_buff(&self) -> bool {
        if self.shield > 0.0 || self.resist_stacks > 0 {
            return true;
        }
        for i in 0..self.temp_len {
            let b = self.temp_buffs[i];
            if !b.kind.is_debuff() && b.val > 0.0 && b.turns > 0 {
                return true;
            }
        }
        false
    }

    #[inline]
    pub fn has_debuff(&self) -> bool {
        if self.dot_count > 0
            || self.ctrl_count > 0
            || self.hard_heal_turns > 0
            || self.lianhuan_turns > 0
            || self.yaoshi_turns > 0
        {
            return true;
        }
        for i in 0..self.temp_len {
            let b = self.temp_buffs[i];
            if b.kind.is_debuff() && b.turns > 0 {
                return true;
            }
        }
        false
    }

    pub fn cleanse(&mut self, count: usize, only_dot_or_ctrl: bool) -> usize {
        let mut removed = 0;
        for _ in 0..count {
            if self.ctrl_count > 0 {
                let ci = self.ctrl_order[0] as usize;
                self.ctrls[ci] = 0;
                let cnt = self.ctrl_count as usize;
                for j in 0..(cnt - 1) {
                    self.ctrl_order[j] = self.ctrl_order[j + 1];
                }
                self.ctrl_count -= 1;
                removed += 1;
            } else if self.dot_count > 0 {
                let di = self.dot_order[0] as usize;
                self.dots[di] = DotSlot::EMPTY;
                let cnt = self.dot_count as usize;
                for j in 0..(cnt - 1) {
                    self.dot_order[j] = self.dot_order[j + 1];
                }
                self.dot_count -= 1;
                removed += 1;
            } else if !only_dot_or_ctrl {
                let mut found = false;
                'outer: for &kind in &BuffKind::CLEANSE_ORDER {
                    for i in 0..self.temp_len {
                        if self.temp_buffs[i].kind == kind {
                            for j in i..(self.temp_len - 1) {
                                self.temp_buffs[j] = self.temp_buffs[j + 1];
                            }
                            self.temp_len -= 1;
                            removed += 1;
                            found = true;
                            break 'outer;
                        }
                    }
                }
                if !found && self.yaoshi_turns > 0 {
                    self.yaoshi_turns = 0;
                    removed += 1;
                } else if !found && self.hard_heal_turns > 0 {
                    self.hard_heal_turns = 0;
                    removed += 1;
                } else if !found {
                    break;
                }
            } else {
                break;
            }
        }
        removed
    }

    #[inline]
    pub fn atk(&self) -> f64 {
        let yl = super::heroes::hero_stat_bonus_all(self);
        let xz = if self.xianzhen_turns > 0 {
            self.xianzhen_atk_bonus
        } else {
            0.0
        };
        let v = self.base_atk
            + self.perm_atk
            + yl
            + xz
            + self.get_temp(BuffKind::AtkFlat)
            - self.get_temp(BuffKind::AtkDebuff);
        let mult = (1.0 + self.get_temp(BuffKind::AtkPct) - self.get_temp(BuffKind::AtkPctDebuff))
            .max(0.30);
        (v * mult).max(20.0)
    }

    #[inline]
    pub fn intel(&self) -> f64 {
        let yl = super::heroes::hero_stat_bonus_all(self);
        let ys = if self.yaoshi_turns > 0 && self.keji_turns <= 0 {
            33.6
        } else {
            0.0
        };
        let v = self.base_int
            + self.perm_int
            + yl
            + self.get_temp(BuffKind::IntFlat)
            - self.get_temp(BuffKind::IntDebuff)
            - ys;
        let mult = (1.0 + self.get_temp(BuffKind::IntPct) - self.get_temp(BuffKind::IntPctDebuff))
            .max(0.30);
        (v * mult).max(20.0)
    }

    #[inline]
    pub fn defense(&self) -> f64 {
        let yl = super::heroes::hero_stat_bonus_all(self);
        let xz = if self.xianzhen_turns > 0 {
            self.xianzhen_def_bonus
        } else {
            0.0
        };
        let ys = if self.yaoshi_turns > 0 && self.keji_turns <= 0 {
            33.6
        } else {
            0.0
        };
        let v = self.base_def
            + self.perm_def
            + yl
            + xz
            + self.get_temp(BuffKind::DefFlat)
            - self.get_temp(BuffKind::DefDebuff)
            - ys;
        let mult = (1.0 + self.get_temp(BuffKind::DefPct) - self.get_temp(BuffKind::DefPctDebuff))
            .max(0.30);
        (v * mult).max(20.0)
    }

    #[inline]
    pub fn spd(&self) -> f64 {
        let mut sp = self.base_spd
            + self.perm_spd
            + self.get_temp(BuffKind::SpdFlat)
            - self.get_temp(BuffKind::SpdDebuff);
        if self.has_dot_type(DotType::NiShui) {
            sp *= 0.85;
        }
        sp.max(20.0)
    }

    #[inline]
    pub fn highest_stat(&self) -> f64 {
        self.atk().max(self.intel()).max(self.defense())
    }
}

pub fn build_unit(spec: &UnitSpec, data: &GameData, side: usize, idx: usize) -> Unit {
    let h = data.hero(spec.hero);
    let lvl = spec.level_override.unwrap_or(h.sim_level) as f64;
    let red = spec.red_override.unwrap_or(h.red) as f64;
    let quality = spec
        .quality_override
        .unwrap_or(h.cur_quality)
        .max(h.initial_quality);
    let panel = h.panel_for_quality(quality);
    let troop = if h.has_troop(spec.troop) {
        spec.troop
    } else {
        h.troops[0]
    };
    let sk = if h.sk1_name.is_empty() {
        0
    } else if spec.skill_idx == 2 && h.has_sk2() {
        2
    } else {
        1
    };

    // 热更包 v1.0.7.278 真实1级基础四维 + 科技/城建/爵位平值拟合（对齐战报4&5非主属性+40与原伤害公式均值尺度）
    let tech = 40.0;
    let tech_spd = 30.0;
    let (mut b_atk, mut b_int, mut b_def, b_spd) = if panel.b_atk > 0.0 {
        (
            panel.b_atk + (lvl - 1.0) * panel.g_atk + tech,
            panel.b_int + (lvl - 1.0) * panel.g_int + tech,
            panel.b_def + (lvl - 1.0) * panel.g_def + tech,
            panel.b_spd + (lvl - 1.0) * panel.g_spd + tech_spd,
        )
    } else {
        (
            58.0 + 22.0 * panel.g_atk + (lvl - 1.0) * panel.g_atk + 20.0,
            58.0 + 22.0 * panel.g_int + (lvl - 1.0) * panel.g_int + 20.0,
            58.0 + 22.0 * panel.g_def + (lvl - 1.0) * panel.g_def + 20.0,
            42.0 + 18.0 * panel.g_spd + (lvl - 1.0) * panel.g_spd + 20.0,
        )
    };

    let free_pts = (((lvl as u32) / 10) as f64) * 10.0 + red * 10.0;
    if h.role.contains("智力") || h.role.contains("治疗") {
        b_int += free_pts;
    } else if h.role.contains("防御") {
        b_def += free_pts;
    } else if h.role.contains("武力") {
        b_atk += free_pts;
    } else {
        let m = panel.g_atk.max(panel.g_int).max(panel.g_def);
        if m == panel.g_int {
            b_int += free_pts;
        } else if m == panel.g_def {
            b_def += free_pts;
        } else {
            b_atk += free_pts;
        }
    }

    let max_hp = spec
        .troops_override
        .unwrap_or_else(|| 8000.0 + (lvl - 40.0) * 430.0);

    let mut treasure_mask = 0u128;
    for i in 0..(spec.treasure_len as usize) {
        treasure_mask |= spec.treasures[i].bit();
    }

    Unit {
        hero: spec.hero,
        faction: h.faction,
        gender: h.gender,
        tags: h.tags,
        side,
        idx,
        pos: spec.pos,
        troop,
        quality,
        sk,
        treasures: spec.treasures,
        treasure_len: spec.treasure_len,
        treasure_mask,
        base_atk: b_atk,
        base_int: b_int,
        base_def: b_def,
        base_spd: b_spd,
        perm_atk: 0.0,
        perm_int: 0.0,
        perm_def: 0.0,
        perm_spd: 0.0,
        temp_buffs: [TempBuff {
            kind: BuffKind::AtkFlat,
            val: 0.0,
            turns: 0,
        }; MAX_TEMP_BUFFS],
        temp_len: 0,
        dots: [DotSlot::EMPTY; DotType::COUNT],
        dot_order: [0; DotType::COUNT],
        dot_count: 0,
        ctrls: [0; CtrlType::COUNT],
        ctrl_order: [0; CtrlType::COUNT],
        ctrl_count: 0,
        provoke_src: -1,
        max_hp,
        hp: max_hp,
        wounded: 0.0,
        shield: 0.0,
        shield_turns: 0,
        resist_stacks: 0,
        resist_turns: 0,
        resist_from_zhoutai: 0,
        xuming_turns: 0,
        tenacity_turns: 0,
        calm_turns: 0,
        keji_turns: 0,
        wuxie_turns: 0,
        bihuo_turns: 0,
        no_aid_turns: 0,
        hard_heal_turns: 0,
        immune_turns: 0,
        wusheng_turns: 0,
        yaoshi_turns: 0,
        dmg_up_perm: 0.0,
        phys_dmg_up_perm: 0.0,
        int_dmg_up_perm: 0.0,
        dmg_down_perm: 0.0,
        phys_dmg_down_perm: 0.0,
        int_dmg_down_perm: 0.0,
        dot_dmg_down_perm: 0.0,
        penetration_perm: 0.0,
        crit_rate_perm: 0.05,
        phys_crit_perm: 0.0,
        int_crit_perm: 0.0,
        crit_dmg_perm: 0.50,
        combo_perm: 0.0,
        dodge_perm: 0.0,
        must_hit_turns: 0,
        heal_out_perm: 0.0,
        heal_in_perm: 0.0,
        lifesteal_phys_perm: 0.0,
        lifesteal_int_perm: 0.0,
        reflect_phys_perm: 0.0,
        reflect_int_perm: 0.0,
        active_prob_perm: 0.0,
        pursuit_prob_perm: 0.0,
        innate_prob_perm: 0.0,
        atk_coeff_bonus: 0.0,
        yunlong_stacks: 0,
        yunlong_thresh_mask: 0,
        lvbu_stacks: 0,
        sima_ls_stacks: 0,
        sima_crit_stacks: 0,
        sima_debuff_turn: -1,
        caoren_dr_stacks: 0,
        dianwei_zhongyong: 0,
        zhangliao_poshi: 0,
        zhangliao_dodge_cnt: 0,
        gongsun_dodge_cnt: 0,
        taishici_extra_turn: -1,
        ganning_ruiqi: 0,
        yuanshao_phys_ord: 0,
        yuanshao_int_ord: 0,
        dengai_tuntian: 0,
        hz_stacks: 0,
        jinguo_stacks: 0,
        yinhui_stacks: 0,
        yangyouji_stacks: 0,
        kongque_debuff: 0,
        pixiu_triggered: false,
        zongqin_66: false,
        zongqin_33: false,
        zhangliao_undying: false,
        dianwei_triggered: false,
        ganning_triggered: false,
        youfeng_triggered: false,
        tianzimi_next_dr: false,
        yingwu_next_prob: 0.0,
        gyp_next_prob: 0.0,
        gyp_used_turn: -1,
        guding_atk_cnt: 0,
        qingluo_used_turn: -1,
        cangzhu_used_turn: [-1; 3],
        qice_used_turn: [-1; 3],
        first_skill_dmg_turn: -1,
        first_ctrl_turn: -1,
        taoyuan_shared_turn: -1,
        wusheng_heal_turn: -1,
        hurt_this_turn: false,
        huolao_hit_mask: 0,
        prep_innate: 0,
        prep_t: [0; 2],
        lock_target_idx: -1,
        lock_target_turns: 0,
        lianhuan_turns: 0,
        lianhuan_mode: LianhuanMode::ShareDmg,
        mafei_turns: 0,
        xiuzheng_turns: 0,
        xiuzheng_nuke_src: -1,
        xianzhen_turns: 0,
        xianzhen_atk_bonus: 0.0,
        xianzhen_def_bonus: 0.0,
        xianzhen_hits_turn: 0,
        lusu_buff_turns: 0,
        lusu_src_idx: -1,
        acted_active_turn: 0,
        dot_ticked_turn: 0,
        dealt_dmg: 0.0,
        done_heal: 0.0,
    }
}
