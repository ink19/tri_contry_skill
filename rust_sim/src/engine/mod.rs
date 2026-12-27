pub mod skills;
pub mod unit;

pub use unit::{build_unit, Pool, URef, Unit, UnitSpec, UnitSpecJson, MAX_TURNS};

use crate::data::GameData;
use crate::ids::{
    BondId, BuffKind, CtrlType, DmgType, DotType, Faction, Gender, HeroId, Pos, StatType,
    TreasureId, TreasureType, Troop,
};
use crate::rng::FastRng;
use serde::{Deserialize, Serialize};

#[inline]
pub fn troop_counter(src: Troop, tgt: Troop) -> (f64, f64) {
    match (src, tgt) {
        (Troop::Qiang, Troop::Qi) => (1.05, 0.95),
        (Troop::Qi, Troop::Gong) => (1.05, 0.95),
        (Troop::Gong, Troop::Qiang) => (1.05, 0.95),
        (Troop::Qi, Troop::Qiang) => (0.95, 1.05),
        (Troop::Gong, Troop::Qi) => (0.95, 1.05),
        (Troop::Qiang, Troop::Gong) => (0.95, 1.05),
        _ => (1.0, 1.0),
    }
}

pub fn check_faction_bonus(units: &[Unit; 3]) -> (f64, Option<usize>) {
    let mut counts = [0u8; 4];
    for u in units {
        counts[u.faction as usize] += 1;
    }
    let distinct = counts.iter().filter(|&&c| c > 0).count();
    if distinct == 1 {
        return (0.10, None);
    }
    if distinct == 3 {
        for u in units {
            if u.has_treasure(TreasureId::FengHuangBuYao) {
                return (0.10, None);
            }
        }
        for u in units {
            if u.hero == HeroId::ZhuGeLiang
                && u.sk == 1
                && counts[Faction::Wei as usize] == 1
                && counts[Faction::Qun as usize] == 1
                && counts[Faction::Shu as usize] == 1
            {
                return (0.10, None);
            }
        }
        for u in units {
            if u.hero == HeroId::YuanShao && u.sk == 1 {
                return (0.08, None);
            }
        }
    }
    if distinct == 2 {
        for u in units {
            if u.hero == HeroId::CaoCao && u.sk == 2 && counts[Faction::Qun as usize] >= 2 {
                return (0.10, Some(u.idx));
            }
            if u.hero == HeroId::XunYu && u.sk == 1 && counts[Faction::Wei as usize] >= 2 {
                let other = units.iter().find(|x| x.faction != Faction::Wei).map(|x| x.idx);
                return (0.10, other);
            }
            if u.hero == HeroId::LiuBei
                && u.sk == 2
                && counts[Faction::Shu as usize] >= 2
                && counts[Faction::Qun as usize] == 1
            {
                return (0.10, None);
            }
            if u.hero == HeroId::HuaTuo && u.sk == 2 && counts[Faction::Qun as usize] >= 2 {
                let other = units.iter().find(|x| x.faction != Faction::Qun).map(|x| x.idx);
                return (0.10, other);
            }
            if ((u.hero == HeroId::SunQuan && u.sk == 2) || (u.hero == HeroId::LuSu && u.sk == 2))
                && counts[Faction::Wu as usize] >= 2
                && counts[Faction::Shu as usize] == 1
            {
                return (0.10, None);
            }
        }
    }
    (0.0, None)
}

#[derive(Copy, Clone, Debug)]
pub struct DmgParams {
    pub dmg_type: DmgType,
    pub is_skill: bool,
    pub is_innate: bool,
    pub is_dot: bool,
    pub extra_crit: f64,
    pub extra_crit_dmg: f64,
    pub armor_pierce: f64,
    pub extra_dmg_up: f64,
    pub flat_bonus: f64,
    pub can_aid: bool,
    pub allow_lvbu: bool,
    pub allow_zhuge: bool,
    pub allow_lianhuan: bool,
}

impl DmgParams {
    #[inline]
    pub fn skill(dmg_type: DmgType) -> Self {
        Self {
            dmg_type,
            is_skill: true,
            is_innate: false,
            is_dot: false,
            extra_crit: 0.0,
            extra_crit_dmg: 0.0,
            armor_pierce: 0.0,
            extra_dmg_up: 0.0,
            flat_bonus: 0.0,
            can_aid: true,
            allow_lvbu: true,
            allow_zhuge: true,
            allow_lianhuan: true,
        }
    }

    #[inline]
    pub fn innate(dmg_type: DmgType) -> Self {
        let mut p = Self::skill(dmg_type);
        p.is_innate = true;
        p
    }

    #[inline]
    pub fn normal(flat_bonus: f64) -> Self {
        Self {
            dmg_type: DmgType::Phys,
            is_skill: false,
            is_innate: false,
            is_dot: false,
            extra_crit: 0.0,
            extra_crit_dmg: 0.0,
            armor_pierce: 0.0,
            extra_dmg_up: 0.0,
            flat_bonus,
            can_aid: true,
            allow_lvbu: true,
            allow_zhuge: true,
            allow_lianhuan: true,
        }
    }

    #[inline]
    pub fn dot(dmg_type: DmgType) -> Self {
        Self {
            dmg_type,
            is_skill: false,
            is_innate: false,
            is_dot: true,
            extra_crit: 0.0,
            extra_crit_dmg: 0.0,
            armor_pierce: 0.0,
            extra_dmg_up: 0.0,
            flat_bonus: 0.0,
            can_aid: true,
            allow_lvbu: true,
            allow_zhuge: true,
            allow_lianhuan: true,
        }
    }
}

#[allow(dead_code)]
#[derive(Copy, Clone, Debug)]
pub struct BattleResult {
    pub res: i8,
    pub hp0_pct: f64,
    pub hp1_pct: f64,
    pub lost0: f64,
    pub lost1: f64,
    pub turns: i8,
}

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
pub struct MatchupResult {
    pub win: f64,
    pub draw: f64,
    pub loss: f64,
    pub score: f64,
    pub hp0: f64,
    pub hp1: f64,
    pub exchange: f64,
}

pub struct BattleSim<'a> {
    pub data: &'a GameData,
    pub rng: &'a mut FastRng,
    pub teams: [[Unit; 3]; 2],
    pub bond_mask: [u64; 2],
    pub bond_members: [[u8; BondId::COUNT]; 2],
    pub enemy_atk_counter: [u32; 2],
    pub team_lost_hp: [f64; 2],
    pub turn: i8,
    pub has_xianren: bool,
}

impl<'a> BattleSim<'a> {
    pub fn new(
        data: &'a GameData,
        team0: &[UnitSpec; 3],
        team1: &[UnitSpec; 3],
        rng: &'a mut FastRng,
    ) -> Self {
        let t0 = [
            build_unit(&team0[0], data, 0, 0),
            build_unit(&team0[1], data, 0, 1),
            build_unit(&team0[2], data, 0, 2),
        ];
        let t1 = [
            build_unit(&team1[0], data, 1, 0),
            build_unit(&team1[1], data, 1, 1),
            build_unit(&team1[2], data, 1, 2),
        ];
        let has_xianren = t0.iter().any(|u| u.is_xianren()) || t1.iter().any(|u| u.is_xianren());
        Self {
            data,
            rng,
            teams: [t0, t1],
            bond_mask: [0; 2],
            bond_members: [[0; BondId::COUNT]; 2],
            enemy_atk_counter: [0; 2],
            team_lost_hp: [0.0; 2],
            turn: 0,
            has_xianren,
        }
    }

    #[inline]
    pub fn u(&self, r: URef) -> &Unit {
        &self.teams[r.side][r.idx]
    }

    #[inline]
    pub fn um(&mut self, r: URef) -> &mut Unit {
        &mut self.teams[r.side][r.idx]
    }

    #[inline]
    pub fn has_bond(&self, side: usize, b: BondId) -> bool {
        (self.bond_mask[side] & b.bit()) != 0
    }

    #[inline]
    pub fn is_bond_member(&self, r: URef, b: BondId) -> bool {
        (self.bond_members[r.side][b as usize] & (1u8 << r.idx)) != 0
    }

    #[inline]
    pub fn allies_by_side(&self, side: usize) -> Pool {
        let mut p = Pool::new();
        for idx in 0..3 {
            if self.teams[side][idx].alive() {
                p.push(URef { side, idx });
            }
        }
        p
    }

    #[inline]
    pub fn allies(&self, r: URef) -> Pool {
        self.allies_by_side(r.side)
    }

    #[inline]
    pub fn enemies(&self, r: URef) -> Pool {
        self.allies_by_side(1 - r.side)
    }

    #[inline]
    pub fn side_alive_count(&self, side: usize) -> usize {
        (0..3).filter(|&i| self.teams[side][i].alive()).count()
    }

    #[inline]
    pub fn max_by_key<F: Fn(&Unit) -> f64>(&self, pool: Pool, f: F) -> Option<URef> {
        if pool.is_empty() {
            return None;
        }
        let mut best = pool.items[0];
        let mut best_v = f(self.u(best));
        for &r in &pool.as_slice()[1..] {
            let v = f(self.u(r));
            if v > best_v {
                best_v = v;
                best = r;
            }
        }
        Some(best)
    }

    #[inline]
    pub fn min_by_key<F: Fn(&Unit) -> f64>(&self, pool: Pool, f: F) -> Option<URef> {
        if pool.is_empty() {
            return None;
        }
        let mut best = pool.items[0];
        let mut best_v = f(self.u(best));
        for &r in &pool.as_slice()[1..] {
            let v = f(self.u(r));
            if v < best_v {
                best_v = v;
                best = r;
            }
        }
        Some(best)
    }

    pub fn pick_targets(
        &mut self,
        src: URef,
        pool: Pool,
        k: usize,
        prefer_front: bool,
    ) -> Pool {
        let mut out = Pool::new();
        if pool.is_empty() || k == 0 {
            return out;
        }
        if self.u(src).has_ctrl(CtrlType::HunLuan) {
            let mut all_alive = Pool::new();
            for side in 0..2 {
                for idx in 0..3 {
                    let r = URef { side, idx };
                    if self.u(r).alive() && r != src {
                        all_alive.push(r);
                    }
                }
            }
            if all_alive.is_empty() {
                return out;
            }
            out.len = self
                .rng
                .sample_copy(all_alive.as_slice(), k, &mut out.items);
            return out;
        }

        if prefer_front {
            let mut fronts = Pool::new();
            let mut backs = Pool::new();
            for &r in pool.as_slice() {
                if self.u(r).pos == Pos::Front {
                    fronts.push(r);
                } else {
                    backs.push(r);
                }
            }
            if !fronts.is_empty() {
                let n1 = self.rng.sample_copy(fronts.as_slice(), k, &mut out.items);
                out.len = n1;
                if n1 < k && !backs.is_empty() {
                    let n2 = self.rng.sample_copy(
                        backs.as_slice(),
                        k - n1,
                        &mut out.items[n1..],
                    );
                    out.len = n1 + n2;
                }
                return out;
            }
        }

        out.len = self.rng.sample_copy(pool.as_slice(), k, &mut out.items);
        out
    }

    pub fn notify_buff_gained(&mut self, target: URef) {
        let al = self.allies(target);
        for &u in al.as_slice() {
            if self.u(u).has_treasure(TreasureId::CangZhuBi)
                && self.u(u).cangzhu_used_turn[target.idx] != self.turn
            {
                self.um(u).cangzhu_used_turn[target.idx] = self.turn;
                self.apply_heal(u, target, 0.40, StatType::Int, false, 0.0);
                let tgt = self.um(target);
                if tgt.immune_turns < 1 {
                    tgt.immune_turns = 1;
                }
            }
        }
    }

    pub fn apply_nonctrl_debuff(
        &mut self,
        src: URef,
        tgt: URef,
        kind: BuffKind,
        val: f64,
        mut turns: i8,
    ) {
        if !self.u(tgt).alive() || self.u(tgt).wuxie_turns > 0 {
            return;
        }
        if self.u(src).hero == HeroId::ZhangBaoQun {
            turns += 1;
            let tu = self.um(tgt);
            if tu.yaoshi_turns < turns {
                tu.yaoshi_turns = turns;
            }
        }
        self.um(tgt).add_temp(kind, val, turns);
        self._on_debuff_applied(src, tgt, false);
    }

    pub fn apply_dot(&mut self, src: URef, tgt: URef, dot: DotType, mut turns: i8) {
        if !self.u(tgt).alive() || self.u(tgt).wuxie_turns > 0 {
            return;
        }
        if self.u(tgt).immune_turns > 0 && self.rng.random() < 0.35 {
            return;
        }
        if self.u(src).hero == HeroId::ZhangBaoQun {
            turns += 1;
            let tu = self.um(tgt);
            if tu.yaoshi_turns < turns {
                tu.yaoshi_turns = turns;
            }
        }
        let old_t = self.u(tgt).dots[dot as usize].turns;
        let new_t = old_t.max(turns);
        self.um(tgt)
            .set_dot(dot, new_t, src.side as u8, src.idx as u8);
        self._on_debuff_applied(src, tgt, true);
    }

    pub fn apply_ctrl(&mut self, src: URef, tgt: URef, ctrl: CtrlType, turns: i8) {
        if !self.u(tgt).alive() || self.u(tgt).calm_turns > 0 || self.u(tgt).wuxie_turns > 0 {
            return;
        }
        if self.u(tgt).immune_turns > 0 && self.rng.random() < 0.35 {
            return;
        }
        self.um(tgt).set_ctrl(ctrl, turns);
        if ctrl == CtrlType::TiaoXin {
            self.um(tgt).provoke_src = src.idx as i8;
        }
        for actor in [src, tgt] {
            if self.is_bond_member(actor, BondId::JiangBiaoHuChen)
                && self.u(actor).first_ctrl_turn != self.turn
            {
                self.um(actor).first_ctrl_turn = self.turn;
                self.apply_heal(actor, actor, 1.50, StatType::Highest, false, 0.0);
            }
        }
        self._on_debuff_applied(src, tgt, false);
    }

    pub fn _on_debuff_applied(&mut self, src: URef, tgt: URef, is_dot: bool) {
        for side in 0..2 {
            for idx in 0..3 {
                let r = URef { side, idx };
                if self.u(r).alive()
                    && self.u(r).hero == HeroId::SiMaYi
                    && self.u(r).sima_debuff_turn != self.turn
                {
                    let roll = self.rng.random();
                    let cur_turn = self.turn;
                    let u = self.um(r);
                    u.sima_debuff_turn = cur_turn;
                    if roll < 0.50 {
                        if u.sima_ls_stacks < 6 {
                            u.sima_ls_stacks += 1;
                            u.lifesteal_int_perm += 0.10;
                        } else if u.sima_crit_stacks < 6 {
                            u.sima_crit_stacks += 1;
                            u.int_crit_perm += 0.10;
                        }
                    } else if u.sima_crit_stacks < 6 {
                        u.sima_crit_stacks += 1;
                        u.int_crit_perm += 0.10;
                    } else if u.sima_ls_stacks < 6 {
                        u.sima_ls_stacks += 1;
                        u.lifesteal_int_perm += 0.10;
                    }
                }
            }
        }
        if self.u(src).has_treasure(TreasureId::QiCeJi)
            && src.side != tgt.side
            && self.u(src).qice_used_turn[tgt.idx] != self.turn
        {
            self.um(src).qice_used_turn[tgt.idx] = self.turn;
            if self.rng.random() < 0.788 {
                let intel = self.u(src).intel();
                self.um(tgt)
                    .add_temp(BuffKind::HealInDebuff, 0.40 * (1.0 + intel / 600.0), 1);
                let d = self.rng.choose(&[
                    DotType::KuiTao,
                    DotType::ZhuoShao,
                    DotType::ZhongDu,
                    DotType::ShangSun,
                ]);
                if !self.u(tgt).has_dot_type(d) {
                    self.um(tgt).set_dot(d, 1, src.side as u8, src.idx as u8);
                }
            }
        }
        if is_dot && src.side != tgt.side {
            let al = self.allies(src);
            for &a in al.as_slice() {
                if self.u(a).hero == HeroId::WenChou
                    && self.u(a).sk == 1
                    && self.u(a).get_temp(BuffKind::WenchouT) < 1.0
                {
                    let au = self.um(a);
                    au.add_temp(BuffKind::WenchouT, 1.0, 1);
                    au.add_temp(BuffKind::DmgDown, 0.04, 2);
                }
            }
        }
    }

    pub fn apply_heal(
        &mut self,
        src: URef,
        mut tgt: URef,
        mut rate: f64,
        stat_type: StatType,
        extra_lost_scale: bool,
        fixed_val: f64,
    ) -> f64 {
        if fixed_val == 0.0
            && self.u(src).has_ctrl(CtrlType::HunLuan)
            && tgt.side == src.side
        {
            let es = self.enemies(src);
            if !es.is_empty() && self.rng.random() < 0.50 {
                tgt = self.rng.choose(es.as_slice());
            }
        }
        if !self.u(tgt).alive() || self.u(tgt).wounded <= 0.5 {
            return 0.0;
        }
        let s = match stat_type {
            StatType::Int => self.u(src).intel(),
            StatType::Def => self.u(src).defense(),
            StatType::Atk => self.u(src).atk(),
            StatType::Highest => self.u(src).highest_stat(),
        };
        if self.u(src).hero == HeroId::XunYu
            && self.u(src).sk == 2
            && self.u(tgt).defense() > self.u(src).defense()
        {
            rate += 0.16;
        }
        let su = self.u(src);
        let heal_out =
            1.0 + su.heal_out_perm + su.get_temp(BuffKind::HealOut) - su.get_temp(BuffKind::HealOutDebuff);
        let tu = self.u(tgt);
        let mut heal_in =
            1.0 + tu.heal_in_perm + tu.get_temp(BuffKind::HealIn) - tu.get_temp(BuffKind::HealInDebuff);
        if tu.hard_heal_turns > 0 {
            heal_in -= 0.50;
        }
        let heal_mult = heal_out.max(0.10) * heal_in.max(0.10);

        let raw = if fixed_val > 0.0 {
            fixed_val * heal_mult
        } else {
            let troop_base = su.hp.max(400.0).powf(0.15) * 90.0;
            let stat_scale = 0.45 + s / 420.0;
            let lost_mult = if extra_lost_scale {
                1.0 + 0.5 * tu.lost_ratio()
            } else {
                1.0
            };
            troop_base * rate * stat_scale * lost_mult * heal_mult
        };

        let actual = raw.min(tu.wounded).min(tu.max_hp - tu.hp);
        if actual <= 0.0 {
            return 0.0;
        }
        {
            let tu_m = self.um(tgt);
            tu_m.hp += actual;
            tu_m.wounded = (tu_m.wounded - actual).max(0.0);
        }
        self.um(src).done_heal += actual;

        if self.u(src).hero == HeroId::HuaTuo && self.u(src).sk == 1 && self.rng.random() < 0.24 {
            let a = self.u(tgt).atk();
            let i = self.u(tgt).intel();
            let d = self.u(tgt).defense();
            if a >= i && a >= d {
                self.um(tgt).add_temp(BuffKind::AtkFlat, 18.0, 2);
            } else if i >= d {
                self.um(tgt).add_temp(BuffKind::IntFlat, 18.0, 2);
            } else {
                self.um(tgt).add_temp(BuffKind::DefFlat, 18.0, 2);
            }
            self.notify_buff_gained(tgt);
        }

        let es = self.enemies(src);
        for &e in es.as_slice() {
            if self.u(e).has_treasure(TreasureId::ZhaoWuKui) && self.rng.random() < 0.50 {
                let eatk = self.u(e).atk();
                self.um(src)
                    .add_temp(BuffKind::DmgDownDebuff, 0.11 * (1.0 + eatk / 500.0), 1);
            }
        }
        actual
    }

    pub fn _trigger_dodge_effects(&mut self, _attacker: URef, defender: URef) {
        if self.u(defender).has_treasure(TreasureId::XianDengHuFu) && self.rng.random() < 0.50 {
            self.apply_heal(defender, defender, 0.23, StatType::Highest, true, 0.0);
        }
        if self.u(defender).has_treasure(TreasureId::YinHuiBaiYi) && self.u(defender).yinhui_stacks < 9
        {
            let du = self.um(defender);
            du.yinhui_stacks += 1;
            du.perm_atk += 6.0;
            du.perm_int += 6.0;
        }
        if self.is_bond_member(defender, BondId::BaiMaXiaoQi) && self.rng.random() < 0.50 {
            self.apply_heal(defender, defender, 0.20, StatType::Atk, false, 0.0);
        }
        if self.u(defender).hero == HeroId::ZhangLiao && self.u(defender).zhangliao_dodge_cnt < 4 {
            let es = self.enemies(defender);
            if !es.is_empty() {
                self.um(defender).zhangliao_dodge_cnt += 1;
                let e_ret = self.rng.choose(es.as_slice());
                let higher = self.u(e_ret).hp_ratio() > self.u(defender).hp_ratio();
                let du = self.um(defender);
                if higher {
                    du.zhangliao_poshi = (du.zhangliao_poshi + 1).min(6);
                } else {
                    du.zhangliao_poshi = (du.zhangliao_poshi - 1).max(0);
                }
                self.deal_damage(defender, e_ret, 0.45, DmgParams::innate(DmgType::Phys));
            }
        }
        if self.u(defender).hero == HeroId::GongSunZan
            && self.u(defender).gongsun_dodge_cnt < 3
            && !self.u(defender).has_ctrl(CtrlType::QieZhan)
            && !self.enemies(defender).is_empty()
        {
            self.um(defender).gongsun_dodge_cnt += 1;
            self._do_single_normal_attack(defender, None, false);
        }
    }

    pub fn _check_dodge(&mut self, src: URef, tgt: URef) -> bool {
        if self.u(src).must_hit_turns > 0 {
            return false;
        }
        let mut dodge_p = self.u(tgt).dodge_perm + self.u(tgt).get_temp(BuffKind::Dodge);
        let src_has_dot = self.u(src).has_dot();
        for idx in 0..3 {
            let a = &self.teams[tgt.side][idx];
            if a.alive() && a.hero == HeroId::LvMeng {
                dodge_p += if src_has_dot { 0.25 } else { 0.15 };
            }
        }
        if dodge_p > 0.0 && self.rng.random() < dodge_p.min(0.75) {
            self._trigger_dodge_effects(src, tgt);
            return true;
        }
        false
    }

    pub fn deal_damage(&mut self, src: URef, mut tgt: URef, rate: f64, p: DmgParams) -> f64 {
        if !self.u(src).alive() || !self.u(tgt).alive() {
            return 0.0;
        }
        if self.u(src).hero == HeroId::ZhangBaoQun && !p.is_dot {
            return 0.0;
        }

        // 援护拦截
        if p.can_aid && !p.is_dot && src.side != tgt.side {
            let al = self.allies(tgt);
            for &a in al.as_slice() {
                if a != tgt && self.u(a).no_aid_turns <= 0 {
                    let aid_p = self.u(a).get_temp(BuffKind::AidChance);
                    if aid_p > 0.0 && self.rng.random() < aid_p.min(0.85) {
                        tgt = a;
                        break;
                    }
                }
            }
        }

        // 闪避可躲避武力技能攻击
        if p.is_skill && p.dmg_type == DmgType::Phys && !p.is_dot && src.side != tgt.side {
            if self._check_dodge(src, tgt) {
                return 0.0;
            }
        }

        // 抵御仅挡技能伤害
        if self.u(tgt).resist_stacks > 0 && p.is_skill && !p.is_dot {
            self.um(tgt).resist_stacks -= 1;
            if self.u(tgt).resist_from_zhoutai > 0 {
                self.um(tgt).resist_from_zhoutai -= 1;
                let al = self.allies(tgt);
                for &a in al.as_slice() {
                    if self.u(a).hero == HeroId::ZhouTai && self.u(a).sk == 1 {
                        let heal_t = self.rng.choose(al.as_slice());
                        self.apply_heal(a, heal_t, 0.32, StatType::Def, false, 0.0);
                    }
                }
            }
            return 0.0;
        }

        // 基础伤害公式
        let troop_base = match p.dmg_type {
            DmgType::Phys => {
                let a_stat = self.u(src).atk();
                let d_stat = self.u(tgt).defense() * (1.0 - p.armor_pierce);
                (460.0 + 0.028 * self.u(src).hp + 0.80 * a_stat - 1.58 * d_stat).max(80.0)
            }
            DmgType::Int => {
                let a_stat = self.u(src).intel();
                let d_stat = self.u(tgt).intel() * (1.0 - p.armor_pierce);
                (460.0 + 0.028 * self.u(src).hp + 0.80 * a_stat - 1.58 * d_stat).max(80.0)
            }
            DmgType::Special => {
                let a_stat = self.u(src).highest_stat();
                (460.0 + 0.028 * self.u(src).hp + 0.80 * a_stat - 1.58 * 180.0).max(120.0)
            }
        };

        let (tc_atk, mut tc_def) = troop_counter(self.u(src).troop, self.u(tgt).troop);
        if self.u(tgt).troop == Troop::Dun {
            tc_def *= 0.96;
        }

        let mut dmg_up = self.u(src).dmg_up_perm
            + self.u(src).get_temp(BuffKind::DmgUp)
            - self.u(src).get_temp(BuffKind::DmgUpDebuff)
            + p.extra_dmg_up;
        if self.u(src).has_ctrl(CtrlType::TiaoXin)
            && self.u(src).provoke_src >= 0
            && tgt.idx as i8 != self.u(src).provoke_src
        {
            dmg_up -= 0.10;
        }
        match p.dmg_type {
            DmgType::Phys => {
                let su = self.u(src);
                dmg_up += su.phys_dmg_up_perm
                    + su.get_temp(BuffKind::PhysDmgUp)
                    + (su.zhangliao_poshi as f64) * 0.08
                    + (su.dianwei_zhongyong as f64) * 0.15;
            }
            DmgType::Int => {
                let su = self.u(src);
                dmg_up += su.int_dmg_up_perm
                    + su.get_temp(BuffKind::IntDmgUp)
                    - su.get_temp(BuffKind::IntDmgUpDebuff);
            }
            DmgType::Special => {}
        }
        if self.u(src).yunlong_stacks > 0 {
            dmg_up += (self.u(src).yunlong_stacks as f64) * 0.04;
        }
        if self.u(src).dengai_tuntian > 0 {
            dmg_up += (self.u(src).dengai_tuntian as f64) * 0.01;
        }
        if self.u(src).wusheng_turns > 0 {
            dmg_up += 0.10;
        }
        if p.is_skill && !p.is_dot {
            for idx in 0..3 {
                let a_ref = URef {
                    side: src.side,
                    idx,
                };
                if self.u(a_ref).alive() && self.u(a_ref).hero == HeroId::YuanShao {
                    if p.dmg_type == DmgType::Phys && self.u(a_ref).yuanshao_phys_ord > 0 {
                        let hs = self.u(a_ref).highest_stat();
                        self.um(a_ref).yuanshao_phys_ord -= 1;
                        dmg_up += 0.20 * (1.0 + hs / 450.0);
                    } else if p.dmg_type == DmgType::Int && self.u(a_ref).yuanshao_int_ord > 0 {
                        let hs = self.u(a_ref).highest_stat();
                        self.um(a_ref).yuanshao_int_ord -= 1;
                        dmg_up += 0.20 * (1.0 + hs / 450.0);
                    }
                }
            }
        }

        let mut dmg_down = self.u(tgt).dmg_down_perm
            + self.u(tgt).get_temp(BuffKind::DmgDown)
            - self.u(tgt).get_temp(BuffKind::DmgDownDebuff);
        match p.dmg_type {
            DmgType::Phys => {
                let tu = self.u(tgt);
                dmg_down += tu.phys_dmg_down_perm + tu.get_temp(BuffKind::PhysDmgDown);
            }
            DmgType::Int => {
                let tu = self.u(tgt);
                let kq = if tu.keji_turns > 0 {
                    0.0
                } else {
                    (tu.kongque_debuff as f64) * 0.1272
                };
                dmg_down += tu.int_dmg_down_perm + tu.get_temp(BuffKind::IntDmgDown) - kq;
            }
            DmgType::Special => {}
        }
        if p.is_dot {
            dmg_down += self.u(tgt).dot_dmg_down_perm;
            if self.u(tgt).yaoshi_turns > 0 && self.u(tgt).keji_turns <= 0 {
                dmg_up += 0.25;
            }
        }
        if self.u(tgt).bihuo_turns > 0 {
            dmg_down += 0.35;
        }
        if self.u(tgt).dengai_tuntian > 0 {
            dmg_down += (self.u(tgt).dengai_tuntian as f64) * 0.01;
        }
        if !p.is_skill && !p.is_dot && self.u(tgt).resist_from_zhoutai > 0 {
            dmg_down += 0.40;
        }
        if p.is_skill && p.dmg_type == DmgType::Int && !p.is_dot && src.side != tgt.side {
            for idx in 0..3 {
                let a = &self.teams[tgt.side][idx];
                if a.alive() && a.hero == HeroId::ZhuGeLiang {
                    dmg_down += 0.16 * (1.0 + a.intel() / 450.0);
                }
            }
        }

        if p.dmg_type == DmgType::Phys
            && self.u(src).has_treasure(TreasureId::QingMangMoE)
            && self.u(tgt).has_debuff()
        {
            dmg_up += 0.222;
        }
        if self.u(src).hero == HeroId::HuangZhong && self.u(src).sk == 2 && self.u(tgt).has_dot() {
            dmg_up += 0.20;
        }
        if self.is_bond_member(src, BondId::HeBeiShuangXiong) && self.u(tgt).has_dot() {
            dmg_up += 0.05;
        }
        if self.is_bond_member(tgt, BondId::HeBeiShuangXiong) && self.u(src).has_dot() {
            dmg_down += 0.05;
        }
        if self.u(src).gender != self.u(tgt).gender {
            if self.is_bond_member(src, BondId::JinGuoYingHao) {
                dmg_up += 0.12;
            }
            if self.is_bond_member(tgt, BondId::JinGuoZhiShi) {
                dmg_down += 0.08;
            }
        }
        if self.u(tgt).hero == HeroId::DaQiao
            && self.u(tgt).sk == 1
            && self.u(src).gender == Gender::M
        {
            dmg_down += 0.13 * (1.0 + self.u(tgt).intel() / 500.0);
        }
        if self.has_bond(src.side, BondId::ChiBiGongCheng) && self.u(tgt).faction == Faction::Wei {
            dmg_up += 0.13;
        }
        if self.u(tgt).is_controlled() {
            for idx in 0..3 {
                let a = &self.teams[src.side][idx];
                if a.alive() && a.hero == HeroId::GuoJia && a.sk == 1 {
                    dmg_up += 0.04;
                }
            }
        }
        if self.u(tgt).hero == HeroId::YuJin
            && self.u(tgt).sk == 1
            && self.u(src).has_ctrl(CtrlType::TiaoXin)
        {
            dmg_down += 0.33;
        }
        if self.u(tgt).hero == HeroId::ZhangLiang
            && self.u(tgt).sk == 2
            && self.u(src).spd() < self.u(tgt).spd()
        {
            dmg_down += 0.14;
        }
        if self.u(tgt).hero == HeroId::HuangGai && self.u(tgt).sk == 2 {
            dmg_down += 0.13 * (1.0 + self.u(tgt).lost_ratio());
        }
        if self.u(src).hero == HeroId::ZhangJiao
            && self.u(src).sk == 2
            && self.u(tgt).has_dot_type(DotType::YaoShu)
        {
            dmg_up += 0.30;
        }
        if p.is_skill && self.u(tgt).has_treasure(TreasureId::JiuJieZhang) {
            dmg_down += 0.05;
        }
        if p.is_skill && self.u(tgt).tianzimi_next_dr {
            dmg_down += 0.20;
            self.um(tgt).tianzimi_next_dr = false;
        }
        if self.u(tgt).mafei_turns > 0 {
            dmg_down += 0.18;
        }
        let hyy_dr = self.u(tgt).get_temp(BuffKind::HyyMaleDr);
        if hyy_dr > 0.0 && self.u(src).gender == Gender::M {
            dmg_down += hyy_dr;
        }

        // 高免伤双曲线软上限
        let mut eff_dr = if dmg_down <= 0.50 {
            dmg_down.max(-0.60)
        } else {
            let over = dmg_down - 0.50;
            0.50 + 0.50 * over / (1.0 + over)
        };
        let pen = self.u(src).penetration_perm;
        if eff_dr > 0.0 && pen > 0.0 {
            eff_dr = (eff_dr - pen).max(0.0);
        }
        let dmg_mod = ((1.0 + dmg_up) * (1.0 - eff_dr)).max(0.15);

        // 暴击判定
        let mut crit_p = self.u(src).crit_rate_perm
            + self.u(src).get_temp(BuffKind::CritRate)
            + p.extra_crit;
        let mut crit_d = self.u(src).crit_dmg_perm
            + self.u(src).get_temp(BuffKind::CritDmg)
            + p.extra_crit_dmg;
        match p.dmg_type {
            DmgType::Phys => {
                let su = self.u(src);
                crit_p += su.phys_crit_perm
                    + su.get_temp(BuffKind::PhysCrit)
                    + (su.ganning_ruiqi as f64) * 0.12;
                if su.wusheng_turns > 0 {
                    crit_p += 0.15;
                }
            }
            DmgType::Int => {
                let su = self.u(src);
                crit_p += su.int_crit_perm + su.get_temp(BuffKind::IntCrit);
            }
            DmgType::Special => {}
        }
        if p.is_skill
            && self.u(src).hero == HeroId::XuChu
            && self.u(src).sk == 1
            && self.u(src).first_skill_dmg_turn != self.turn
        {
            crit_p += 0.20;
            crit_d += 0.36;
        }
        if self.u(src).hero == HeroId::MaYunLu && self.u(src).sk == 2 && self.u(tgt).has_dot() {
            crit_d += 0.46;
        }
        if self.u(src).hero == HeroId::SunShangXiang
            && self.u(src).sk == 2
            && self.u(tgt).is_controlled()
        {
            crit_p += 0.22;
            crit_d += 0.22;
        }

        let mut crit_mult = 1.0;
        let mut did_crit = false;
        if self.u(tgt).tenacity_turns <= 0 && self.rng.random() < crit_p.clamp(0.0, 1.0) {
            crit_mult = 1.0 + crit_d;
            did_crit = true;
        }

        if did_crit && !p.is_dot {
            let al = self.allies(src);
            for &a in al.as_slice() {
                if self.u(a).hero == HeroId::SunJian && self.rng.random() < 0.45 {
                    self.apply_heal(a, a, 0.80, StatType::Def, false, 0.0);
                }
            }
        }

        let mut raw_dmg = (troop_base * rate + p.flat_bonus) * tc_atk * tc_def * dmg_mod * crit_mult;
        if p.is_skill && self.u(tgt).hero == HeroId::SunCe && self.u(tgt).sk == 2 {
            raw_dmg = (raw_dmg - 50.0 * (1.0 + self.u(tgt).lost_ratio())).max(10.0);
        }
        if p.is_skill
            && self.u(src).hero == HeroId::XuChu
            && self.u(src).sk == 2
            && self.rng.random() < 0.40
        {
            self.um(tgt).add_temp(BuffKind::DmgDownDebuff, 0.11, 2);
        }
        if self.u(src).hero == HeroId::MaChao
            && self.u(src).sk == 2
            && matches!(p.dmg_type, DmgType::Phys | DmgType::Special)
        {
            let conv = raw_dmg * 0.15;
            raw_dmg *= 0.85;
            let al = self.allies(src);
            if let Some(best_w) = self.max_by_key(al, |x| x.wounded) {
                self.apply_heal(src, best_w, 0.0, StatType::Int, false, conv * 5.0 * 0.45);
            }
        }

        if p.is_skill && !p.is_dot && self.is_bond_member(tgt, BondId::TaoYuanJieYi) {
            let mut bond_u = Pool::new();
            for idx in 0..3 {
                let r = URef {
                    side: tgt.side,
                    idx,
                };
                if self.u(r).alive() && self.is_bond_member(r, BondId::TaoYuanJieYi) {
                    bond_u.push(r);
                }
            }
            if bond_u.len > 1 && self.u(tgt).taoyuan_shared_turn != self.turn {
                self.um(tgt).taoyuan_shared_turn = self.turn;
                let share = raw_dmg * 0.40 / ((bond_u.len - 1) as f64);
                raw_dmg *= 0.60;
                for &bu in bond_u.as_slice() {
                    if bu != tgt {
                        self._apply_hp_loss(src, bu, share);
                    }
                }
            }
        }

        let actual = self._apply_hp_loss(src, tgt, raw_dmg);
        self.um(src).dealt_dmg += actual;
        self.um(tgt).hurt_this_turn = true;

        // 【受伤】+25%独立追伤
        if actual > 0.0 && self.u(tgt).alive() && self.u(tgt).get_temp(BuffKind::Injured) > 0.0 {
            let extra_inj = self._apply_hp_loss(src, tgt, actual * 0.25);
            self.um(src).dealt_dmg += extra_inj;
        }

        // 邓艾屯田受击概率回血
        if actual > 0.0 && self.u(tgt).alive() && self.u(tgt).dengai_tuntian > 0 && !p.is_dot {
            if self.rng.random() < 0.28 {
                self.apply_heal(tgt, tgt, 0.65, StatType::Def, false, 0.0);
            }
        }

        // 【连环】35%传导
        if p.allow_lianhuan
            && actual > 0.0
            && self.u(tgt).lianhuan_turns > 0
            && self.u(tgt).lianhuan_mode == 0
        {
            let al = self.allies(tgt);
            for &other in al.as_slice() {
                if other != tgt && self.u(other).lianhuan_turns > 0 && self.u(other).alive() {
                    self._apply_hp_loss(src, other, actual * 0.35);
                }
            }
        }

        if p.is_skill {
            self.um(src).first_skill_dmg_turn = self.turn;
        }

        if p.is_skill
            && self.u(tgt).alive()
            && self.u(tgt).hp_ratio() < 0.12
            && self.is_bond_member(src, BondId::DingJunZhanJiang)
        {
            let kill_dmg = self.u(tgt).hp + self.u(tgt).shield + 10.0;
            self._apply_hp_loss(src, tgt, kill_dmg);
        }

        if p.is_skill
            && self.u(tgt).has_dot_type(DotType::KuiTao)
            && self.is_bond_member(src, BondId::WuShengYiFeng)
            && self.u(src).wusheng_heal_turn != self.turn
        {
            self.um(src).wusheng_heal_turn = self.turn;
            self.apply_heal(src, src, 0.80, StatType::Atk, false, 0.0);
        }

        if p.is_skill
            && self.u(src).hero == HeroId::LvBu
            && self.u(src).sk == 2
            && (self.u(src).huolao_hit_mask & (1u8 << tgt.idx)) == 0
        {
            let su = self.um(src);
            su.huolao_hit_mask |= 1u8 << tgt.idx;
            su.add_temp(BuffKind::DmgUp, 0.17, 1);
        }

        if actual > 0.0 && !p.is_dot {
            let ls = match p.dmg_type {
                DmgType::Phys => {
                    self.u(src).lifesteal_phys_perm + self.u(src).get_temp(BuffKind::LifestealPhys)
                }
                DmgType::Int => {
                    self.u(src).lifesteal_int_perm + self.u(src).get_temp(BuffKind::LifestealInt)
                }
                DmgType::Special => 0.0,
            };
            if ls > 0.0 {
                self.apply_heal(src, src, 0.0, StatType::Int, false, actual * ls);
            }
        }

        // 【遁甲天书】第3回合起武力最高友方物理伤为兵力最低友方回血20%
        if self.turn >= 3 && p.dmg_type == DmgType::Phys && actual > 0.0 {
            let al = self.allies(src);
            if let Some(top_a) = self.max_by_key(al, |x| x.atk()) {
                if top_a == src
                    && al
                        .as_slice()
                        .iter()
                        .any(|&a| self.u(a).has_treasure(TreasureId::DunJiaTianShu))
                {
                    if let Some(low_hp) = self.min_by_key(al, |x| x.hp) {
                        self.apply_heal(src, low_hp, 0.0, StatType::Int, false, actual * 0.20);
                    }
                }
            }
        }

        // 缘分【魏之肱骨】：造成和受到武力或智力伤害后有15%几率恢复自身兵力（恢复率20%，受武力影响）
        if actual > 0.0 && !p.is_dot && matches!(p.dmg_type, DmgType::Phys | DmgType::Int) {
            if self.u(src).alive()
                && self.is_bond_member(src, BondId::WeiZhiGongGu)
                && self.rng.random() < 0.15
            {
                self.apply_heal(src, src, 0.20, StatType::Atk, false, 0.0);
            }
            if self.u(tgt).alive()
                && self.is_bond_member(tgt, BondId::WeiZhiGongGu)
                && self.rng.random() < 0.15
            {
                self.apply_heal(tgt, tgt, 0.20, StatType::Atk, false, 0.0);
            }
        }

        // 反刃/反计
        if actual > 0.0 && !p.is_dot && self.u(src).alive() && src.side != tgt.side {
            let ref_r = match p.dmg_type {
                DmgType::Phys => {
                    self.u(tgt).reflect_phys_perm + self.u(tgt).get_temp(BuffKind::ReflectPhys)
                }
                DmgType::Int => {
                    self.u(tgt).reflect_int_perm + self.u(tgt).get_temp(BuffKind::ReflectInt)
                }
                DmgType::Special => 0.0,
            };
            if ref_r > 0.0 {
                self._apply_hp_loss(tgt, src, actual * ref_r);
            }
        }

        // 受击触发
        if actual > 0.0 && !p.is_dot && self.u(tgt).alive() {
            if self.u(tgt).hero == HeroId::XiaHouDun
                && matches!(p.dmg_type, DmgType::Phys | DmgType::Int)
                && self.u(src).alive()
            {
                if self.u(tgt).sk != 2 && self.rng.random() < 0.20 {
                    let deb = if self.u(tgt).sk == 1 && self.u(tgt).defense() > self.u(src).defense()
                    {
                        0.25
                    } else {
                        0.15
                    };
                    let tatk = self.u(tgt).atk();
                    self.um(src)
                        .add_temp(BuffKind::DmgUpDebuff, deb * (1.0 + tatk / 500.0), 1);
                }
                if self.rng.random() < 0.20 {
                    let r = 0.72 * if self.u(tgt).sk == 2 { 1.40 } else { 1.0 };
                    let mut dp = DmgParams::innate(DmgType::Phys);
                    dp.allow_zhuge = false;
                    let d_ret = self.deal_damage(tgt, src, r, dp);
                    if self.u(tgt).sk == 2 && d_ret > 0.0 {
                        self.apply_heal(tgt, tgt, 0.0, StatType::Int, false, d_ret * 1.50 * 0.45);
                    }
                }
            }
            if self.u(tgt).hero == HeroId::ChenDao
                && matches!(p.dmg_type, DmgType::Phys | DmgType::Int)
                && self.rng.random() < 0.20
            {
                self.apply_heal(tgt, tgt, 0.44, StatType::Def, true, 0.0);
            }
            if self.u(tgt).hero == HeroId::DaQiao
                && p.is_skill
                && self.u(src).alive()
                && self.rng.random() < 0.50
            {
                let c = self.rng.choose(&[CtrlType::ShiCe, CtrlType::QieZhan]);
                self.apply_ctrl(tgt, src, c, 1);
            }
            if self.u(tgt).has_treasure(TreasureId::YanXinJing)
                && matches!(p.dmg_type, DmgType::Phys | DmgType::Int)
                && self.rng.random() < 0.20
            {
                self.apply_heal(tgt, tgt, 0.268, StatType::Def, false, 0.0);
            }
            if self.u(tgt).has_treasure(TreasureId::JinGuoSuYi)
                && matches!(p.dmg_type, DmgType::Phys | DmgType::Int)
                && self.rng.random() < 0.20
                && self.u(tgt).jinguo_stacks < 6
            {
                let reached_6 = {
                    let tu = self.um(tgt);
                    tu.jinguo_stacks += 1;
                    tu.dmg_up_perm += 0.04;
                    tu.jinguo_stacks == 6
                };
                if reached_6 {
                    let es = self.enemies(tgt);
                    for &e in es.as_slice() {
                        if self.u(e).gender == Gender::M {
                            self.deal_damage(tgt, e, 2.50, DmgParams::skill(DmgType::Int));
                        }
                    }
                }
            }
            if p.is_skill
                && self.u(tgt).has_treasure(TreasureId::JiuJieZhang)
                && self.rng.random() < 0.75
            {
                match self.rng.gen_range(5) {
                    0 => self.apply_dot(tgt, src, DotType::YaoShu, 1),
                    1 => self.apply_dot(tgt, src, DotType::KuiTao, 1),
                    2 => self.apply_dot(tgt, src, DotType::ShangSun, 1),
                    3 => self.apply_ctrl(tgt, src, CtrlType::ShiCe, 1),
                    _ => self.apply_ctrl(tgt, src, CtrlType::QieZhan, 1),
                }
            }
            if p.is_skill && self.u(tgt).has_treasure(TreasureId::TianZiMian) {
                if actual < self.u(tgt).max_hp * 0.08 {
                    self.um(tgt).tianzimi_next_dr = true;
                } else {
                    self.apply_heal(tgt, tgt, 0.50, StatType::Def, false, 0.0);
                }
            }
            self._check_hp_thresholds(tgt);
        }

        // 诸葛亮【卧龙铛】
        if p.allow_zhuge
            && p.is_skill
            && p.dmg_type == DmgType::Phys
            && !p.is_dot
            && self.u(src).alive()
            && src.side != tgt.side
        {
            let al = self.allies_by_side(tgt.side);
            for &a in al.as_slice() {
                if self.u(a).hero == HeroId::ZhuGeLiang && self.rng.random() < 0.50 {
                    let mut dp = DmgParams::innate(DmgType::Int);
                    dp.allow_zhuge = false;
                    self.deal_damage(a, src, 1.20, dp);
                }
            }
        }

        // 吕布【红锦百花袍】
        if p.allow_lvbu
            && self.u(src).alive()
            && self.u(tgt).alive()
            && self.u(src).hero == HeroId::LvBu
            && p.dmg_type == DmgType::Phys
            && !p.is_innate
            && self.rng.random() < 0.50
        {
            let mult = 1.0 + ((self.u(src).lvbu_stacks as f64) * 0.20).min(2.0);
            self.um(src).lvbu_stacks = (self.u(src).lvbu_stacks + 1).min(10);
            let mut dp = DmgParams::innate(DmgType::Phys);
            dp.allow_lvbu = false;
            self.deal_damage(src, tgt, 0.44 * mult, dp);
        }

        if !self.u(tgt).alive() {
            self._on_unit_killed(src, tgt);
        }
        actual
    }

    pub fn _apply_hp_loss(&mut self, _src: URef, tgt: URef, mut dmg: f64) -> f64 {
        if !self.u(tgt).alive() || dmg <= 0.0 {
            return 0.0;
        }
        {
            let tu = self.um(tgt);
            if tu.shield > 0.0 {
                let want = dmg * 0.85;
                let absorbed = tu.shield.min(want);
                tu.shield -= absorbed;
                dmg -= absorbed;
            }
        }
        let actual = {
            let tu = self.um(tgt);
            let act = tu.hp.min(dmg);
            tu.hp -= act;
            tu.wounded += act * 0.95;
            act
        };

        if actual > 0.0 {
            self.team_lost_hp[tgt.side] += actual;
            let total_max: f64 = self.teams[tgt.side].iter().map(|x| x.max_hp).sum();
            let stacks = (self.team_lost_hp[tgt.side] / (total_max * 0.10)) as i8;
            for idx in 0..3 {
                let a = &mut self.teams[tgt.side][idx];
                if a.alive() && a.hero == HeroId::DianWei && stacks > a.dianwei_zhongyong {
                    let was_full = a.dianwei_zhongyong >= 6;
                    let new_st = stacks.min(6);
                    let diff_st = new_st - a.dianwei_zhongyong;
                    a.dianwei_zhongyong = new_st;
                    a.lifesteal_phys_perm += 0.15 * (diff_st as f64);
                    if !was_full && a.dianwei_zhongyong >= 6 {
                        a.dmg_down_perm += 0.33;
                    }
                }
            }
        }

        if self.u(tgt).hp <= 0.5 {
            if self.u(tgt).xuming_turns > 0 {
                self.um(tgt).hp = 1.0;
            } else if self.u(tgt).hero == HeroId::ZhangLiao
                && self.u(tgt).sk == 2
                && !self.u(tgt).zhangliao_undying
            {
                let tu = self.um(tgt);
                tu.zhangliao_undying = true;
                tu.hp = 1.0;
                tu.add_temp(BuffKind::PhysDmgUp, 0.15, 1);
                tu.add_temp(BuffKind::LifestealPhys, 0.35, 1);
            } else if self.is_bond_member(tgt, BondId::YouFengLaiYi) {
                let tgt_pos = self.u(tgt).pos;
                let mut partner = None;
                for idx in 0..3 {
                    let r = URef {
                        side: tgt.side,
                        idx,
                    };
                    if r != tgt
                        && self.is_bond_member(r, BondId::YouFengLaiYi)
                        && self.u(r).alive()
                        && self.u(r).pos == tgt_pos
                    {
                        partner = Some(r);
                        break;
                    }
                }
                if let Some(p_ref) = partner {
                    if !self.u(tgt).youfeng_triggered && !self.u(p_ref).youfeng_triggered {
                        let p_hp = self.u(p_ref).hp;
                        self.um(p_ref).youfeng_triggered = true;
                        let tu = self.um(tgt);
                        tu.youfeng_triggered = true;
                        tu.hp = (tu.wounded * 0.15).max(1.0);
                        tu.wounded *= 0.85;
                        tu.shield += p_hp * 0.75;
                        tu.shield_turns = tu.shield_turns.max(2);
                    }
                }
            }
        }
        actual
    }

    pub fn _check_hp_thresholds(&mut self, u: URef) {
        let r = self.u(u).hp_ratio();
        if self.u(u).hero == HeroId::ZhaoYun && self.u(u).sk == 1 {
            let uu = self.um(u);
            for &(th, bit, add) in &[(0.80, 1u8, 2i8), (0.60, 2u8, 2i8), (0.30, 4u8, 3i8)] {
                if r < th && (uu.yunlong_thresh_mask & bit) == 0 {
                    uu.yunlong_thresh_mask |= bit;
                    uu.yunlong_stacks = (uu.yunlong_stacks + add).min(12);
                }
            }
        }
        if self.u(u).has_treasure(TreasureId::PiXiuGuan) && !self.u(u).pixiu_triggered && r < 0.67 {
            {
                let uu = self.um(u);
                uu.pixiu_triggered = true;
                uu.calm_turns = uu.calm_turns.max(2);
                uu.clear_ctrls();
            }
            self.notify_buff_gained(u);
        }
        if self.u(u).has_treasure(TreasureId::DaHanZongQinPu) {
            if !self.u(u).zongqin_66 && r < 0.66 {
                {
                    let uu = self.um(u);
                    uu.zongqin_66 = true;
                    uu.add_temp(BuffKind::DmgUp, 0.328, 2);
                    uu.shield += (uu.max_hp - uu.hp) * 0.25;
                    uu.shield_turns = uu.shield_turns.max(2);
                }
                self.notify_buff_gained(u);
            }
            if !self.u(u).zongqin_33 && r < 0.33 {
                {
                    let uu = self.um(u);
                    uu.zongqin_33 = true;
                    uu.add_temp(BuffKind::DmgUp, 0.328, 2);
                    uu.shield += (uu.max_hp - uu.hp) * 0.25;
                    uu.shield_turns = uu.shield_turns.max(2);
                }
                self.notify_buff_gained(u);
            }
        }
    }

    pub fn _on_unit_killed(&mut self, killer: URef, victim: URef) {
        if self.is_bond_member(killer, BondId::BeiDingWuHuan) {
            self.apply_heal(killer, killer, 2.00, StatType::Highest, true, 0.0);
        }
        let al = self.allies(victim);
        for &a in al.as_slice() {
            if self.u(a).hero == HeroId::DianWei
                && self.u(a).sk == 1
                && !self.u(a).dianwei_triggered
            {
                self.um(a).dianwei_triggered = true;
                let es = self.enemies(a);
                let ts = self.pick_targets(a, es, 2, false);
                for &e in ts.as_slice() {
                    self.apply_ctrl(a, e, CtrlType::ZhenShe, 1);
                    self.apply_dot(a, e, DotType::KuiTao, 2);
                }
            }
        }
        for side in 0..2 {
            for idx in 0..3 {
                let r = URef { side, idx };
                if r != victim
                    && self.u(r).alive()
                    && self.u(r).hero == HeroId::GanNing
                    && self.u(r).sk == 1
                    && !self.u(r).ganning_triggered
                {
                    let uu = self.um(r);
                    uu.ganning_triggered = true;
                    uu.cleanse(99, false);
                    self._cast_innate_active(r);
                }
            }
        }
    }

    pub fn setup_battle(&mut self) {
        for side in 0..2 {
            let n_front = self.teams[side]
                .iter()
                .filter(|u| u.pos == Pos::Front)
                .count();
            for u in &mut self.teams[side] {
                if n_front == 1 {
                    if u.pos == Pos::Front {
                        u.dmg_down_perm += 0.04;
                    } else {
                        u.dmg_up_perm += 0.04;
                    }
                } else if u.pos == Pos::Front {
                    u.dmg_up_perm += 0.06;
                } else {
                    u.dmg_down_perm += 0.04;
                }
            }

            let t0 = self.teams[side][0].troop;
            if self.teams[side][1].troop == t0 && self.teams[side][2].troop == t0 {
                for u in &mut self.teams[side] {
                    match t0 {
                        Troop::Qi | Troop::Qiang | Troop::Gong => {
                            u.base_spd *= 1.10;
                            u.base_atk *= 1.05;
                            u.base_int *= 1.05;
                            u.base_def *= 1.05;
                        }
                        Troop::Dun => {
                            u.base_atk *= 1.05;
                            u.base_int *= 1.05;
                            u.dmg_down_perm += 0.05;
                        }
                    }
                }
            }

            let (fac_pct, bridge_idx) = check_faction_bonus(&self.teams[side]);
            if fac_pct > 0.0 {
                for u in &mut self.teams[side] {
                    u.base_atk *= 1.0 + fac_pct;
                    u.base_int *= 1.0 + fac_pct;
                    u.base_def *= 1.0 + fac_pct;
                    u.base_spd *= 1.0 + fac_pct;
                }
                if let Some(bidx) = bridge_idx {
                    let has_xunyu_sk1 = self.teams[side]
                        .iter()
                        .any(|u| u.hero == HeroId::XunYu && u.sk == 1);
                    let has_huatuo_sk2 = self.teams[side]
                        .iter()
                        .any(|u| u.hero == HeroId::HuaTuo && u.sk == 2);
                    if has_xunyu_sk1 {
                        self.teams[side][bidx].dmg_up_perm += 0.066;
                    }
                    if has_huatuo_sk2 {
                        self.teams[side][bidx].dmg_down_perm += 0.05;
                    }
                }
            }

            // Active bonds
            let team_heroes = [
                self.teams[side][0].hero,
                self.teams[side][1].hero,
                self.teams[side][2].hero,
            ];
            let mut active_bonds = [(BondId::SanFenTianXia, 0u8); 16];
            let mut active_cnt = 0usize;
            for b in &self.data.bonds {
                let mut mask = 0u8;
                let mut mcnt = 0u8;
                for &mh in &b.members {
                    for (idx, &th) in team_heroes.iter().enumerate() {
                        if th == mh && (mask & (1u8 << idx)) == 0 {
                            mask |= 1u8 << idx;
                            mcnt += 1;
                        }
                    }
                }
                if mcnt >= b.req {
                    self.bond_mask[side] |= b.id.bit();
                    self.bond_members[side][b.id as usize] = mask;
                    if active_cnt < 16 {
                        active_bonds[active_cnt] = (b.id, mask);
                        active_cnt += 1;
                    }
                }
            }
            for i in 0..active_cnt {
                let (bid, mask) = active_bonds[i];
                self._apply_bond_prebattle(side, bid, mask);
            }
        }

        for side in 0..2 {
            for idx in 0..3 {
                self._apply_hero_prebattle(URef { side, idx });
            }
        }
        for side in 0..2 {
            for idx in 0..3 {
                self._apply_treasure_prebattle(URef { side, idx });
            }
        }

        for side in 0..2 {
            let opp_side = 1 - side;
            if self.has_bond(side, BondId::QunXiongGeJu) {
                for idx in 0..3 {
                    let e = &mut self.teams[opp_side][idx];
                    e.add_temp(BuffKind::ActiveProb, -0.10, 2);
                    e.add_temp(BuffKind::PursuitProb, -0.07, 2);
                }
            }
            for idx in 0..3 {
                let u = URef { side, idx };
                if self.u(u).has_treasure(TreasureId::SunZiCanPian) {
                    for eidx in 0..3 {
                        let e = URef {
                            side: opp_side,
                            idx: eidx,
                        };
                        self.apply_nonctrl_debuff(u, e, BuffKind::IntDebuff, 48.0, 2);
                        self.apply_nonctrl_debuff(u, e, BuffKind::DefDebuff, 48.0, 2);
                    }
                }
                if self.u(u).has_treasure(TreasureId::LangJiangYin) {
                    let scale = 1.0 + self.u(u).defense() / 1000.0;
                    let is_zb = self.u(u).hero == HeroId::ZhangBaoQun;
                    let mut ef = Pool::new();
                    let mut eb = Pool::new();
                    let mut all_opps = Pool::new();
                    for eidx in 0..3 {
                        let er = URef {
                            side: opp_side,
                            idx: eidx,
                        };
                        all_opps.push(er);
                        if self.u(er).pos == Pos::Front {
                            ef.push(er);
                        } else {
                            eb.push(er);
                        }
                    }
                    let ef_pool = if ef.is_empty() { all_opps } else { ef };
                    let eb_pool = if eb.is_empty() { all_opps } else { eb };
                    let t1 = self.rng.choose(ef_pool.as_slice());
                    {
                        let tu = self.um(t1);
                        tu.perm_def -= 25.0;
                        tu.heal_in_perm -= 0.25 * scale;
                        if is_zb {
                            tu.yaoshi_turns = tu.yaoshi_turns.max(3);
                        }
                    }
                    let t2 = self.rng.choose(eb_pool.as_slice());
                    {
                        let tu = self.um(t2);
                        tu.perm_atk -= 25.0;
                        tu.heal_out_perm -= 0.25 * scale;
                        if is_zb {
                            tu.yaoshi_turns = tu.yaoshi_turns.max(3);
                        }
                    }
                }
                if self.u(u).has_treasure(TreasureId::TaiPingYaoShu) {
                    let opps = self.allies_by_side(opp_side);
                    let k = if self.rng.gen_range(2) == 0 { 2 } else { 3 };
                    let mut dst = [URef { side: 0, idx: 0 }; 3];
                    let cnt = self.rng.sample_copy(opps.as_slice(), k, &mut dst);
                    for i in 0..cnt {
                        self.apply_dot(u, dst[i], DotType::YaoShu, 2);
                        self.apply_dot(u, dst[i], DotType::ZhongDu, 2);
                    }
                }
                if self.u(u).has_treasure(TreasureId::DunJiaTianShu) {
                    let opps = self.allies_by_side(opp_side);
                    let mut dst = [URef { side: 0, idx: 0 }; 2];
                    let cnt = self.rng.sample_copy(opps.as_slice(), 2, &mut dst);
                    let intel = self.u(u).intel();
                    for i in 0..cnt {
                        self.apply_nonctrl_debuff(
                            u,
                            dst[i],
                            BuffKind::DmgUpDebuff,
                            0.12 * (1.0 + intel / 600.0),
                            2,
                        );
                    }
                }
                if self.u(u).hero == HeroId::DengAi && self.u(u).sk == 1 {
                    for eidx in 0..3 {
                        self.apply_nonctrl_debuff(
                            u,
                            URef {
                                side: opp_side,
                                idx: eidx,
                            },
                            BuffKind::DmgUpDebuff,
                            0.18,
                            2,
                        );
                    }
                }
                if self.u(u).hero == HeroId::LiRu && self.u(u).sk == 2 {
                    let steal = 5.0 * (1.0 + self.u(u).intel() / 350.0);
                    for eidx in 0..3 {
                        self.teams[opp_side][eidx].perm_def -= steal;
                    }
                    let mut fronts = Pool::new();
                    let mut all_u = Pool::new();
                    for aidx in 0..3 {
                        let ar = URef { side, idx: aidx };
                        all_u.push(ar);
                        if self.u(ar).pos == Pos::Front {
                            fronts.push(ar);
                        }
                    }
                    let fp = if fronts.is_empty() { all_u } else { fronts };
                    let pick = self.rng.choose(fp.as_slice());
                    self.um(pick).perm_def += steal * 3.0;
                }
                if self.u(u).hero == HeroId::YuanShao && self.u(u).sk == 2 {
                    let u_def = self.u(u).defense();
                    for ts in 0..2 {
                        for xidx in 0..3 {
                            let xr = URef {
                                side: ts,
                                idx: xidx,
                            };
                            if self.u(xr).intel() > u_def {
                                self.apply_ctrl(u, xr, CtrlType::HunLuan, 2);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn start_turn(&mut self, turn: i8) {
        self.turn = turn;
        for side in 0..2 {
            let units = self.allies_by_side(side);
            if units.is_empty() {
                continue;
            }

            if self.has_bond(side, BondId::WuHuShangJiang) {
                if turn <= 2 {
                    let mut fs = Pool::new();
                    for &a in units.as_slice() {
                        if self.u(a).pos == Pos::Front {
                            fs.push(a);
                        }
                    }
                    let fp = if fs.is_empty() { units } else { fs };
                    let t = self.rng.choose(fp.as_slice());
                    self.um(t).add_temp(BuffKind::PhysDmgDown, 0.50, 1);
                } else {
                    let mut bs = Pool::new();
                    for &a in units.as_slice() {
                        if self.u(a).pos == Pos::Back {
                            bs.push(a);
                        }
                    }
                    let bp = if bs.is_empty() { units } else { bs };
                    let t = self.rng.choose(bp.as_slice());
                    self.um(t).add_temp(BuffKind::LifestealPhys, 0.60, 1);
                }
            }
            if self.has_bond(side, BondId::XiShuZhiZhi) {
                let mut ms = Pool::new();
                for &a in units.as_slice() {
                    if self.is_bond_member(a, BondId::XiShuZhiZhi) {
                        ms.push(a);
                    }
                }
                if let Some(t) = self.max_by_key(ms, |x| x.wounded) {
                    let tu = self.um(t);
                    tu.resist_stacks = tu.resist_stacks.max(1);
                    tu.resist_turns = 1;
                }
            }
            if self.has_bond(side, BondId::CaoWeiZhiNang) {
                let mut ms = Pool::new();
                for &a in units.as_slice() {
                    if self.is_bond_member(a, BondId::CaoWeiZhiNang) {
                        ms.push(a);
                    }
                }
                if let Some(t) = self.max_by_key(ms, |x| x.wounded) {
                    let tu = self.um(t);
                    tu.resist_stacks = tu.resist_stacks.max(1);
                    tu.resist_turns = 1;
                }
            }
            if self.has_bond(side, BondId::DongWuDuDu) && turn == 3 {
                if let Some(t) = self.max_by_key(units, |x| x.wounded) {
                    let tu = self.um(t);
                    tu.shield += tu.max_hp * 0.40;
                    tu.shield_turns = 2;
                }
            }
            if self.has_bond(side, BondId::LangGuLongYin) {
                for &a in units.as_slice() {
                    if self.is_bond_member(a, BondId::LangGuLongYin) {
                        let lr = self.u(a).lost_ratio();
                        self.um(a).add_temp(BuffKind::LifestealInt, 0.08 * (1.0 + lr), 1);
                    }
                }
            }
            if self.has_bond(side, BondId::HuangTianDangLi) {
                let t = self.rng.choose(units.as_slice());
                self.um(t).add_temp(BuffKind::ActiveProb, 0.12, 1);
            }
            if self.has_bond(side, BondId::FeiJiangYuYi) {
                if turn % 2 == 0 {
                    if let Some(t) = self.max_by_key(units, |x| x.atk()) {
                        self.um(t).add_temp(BuffKind::ActiveProb, 0.20, 1);
                    }
                } else if let Some(t) = self.max_by_key(units, |x| x.defense()) {
                    self.um(t).add_temp(BuffKind::AidChance, 0.50, 1);
                }
            }
            if self.has_bond(side, BondId::WuZiLiangJiang) && turn == 3 {
                for &a in units.as_slice() {
                    if self.is_bond_member(a, BondId::WuZiLiangJiang) {
                        let lr = self.u(a).lost_ratio();
                        self.um(a).add_temp(BuffKind::Dodge, 0.20 * (1.0 + lr), 2);
                    }
                }
            }

            for &u in units.as_slice() {
                {
                    let uu = self.um(u);
                    uu.hurt_this_turn = false;
                    uu.huolao_hit_mask = 0;
                    uu.zhangliao_dodge_cnt = 0;
                    uu.gongsun_dodge_cnt = 0;
                    uu.xianzhen_hits_turn = 0;
                }
                let hero = self.u(u).hero;
                let sk = self.u(u).sk;

                match hero {
                    HeroId::HuaTuo => {
                        if let Some(t) = self.max_by_key(units, |x| x.wounded) {
                            self.apply_heal(u, t, 1.50, StatType::Int, false, 0.0);
                            let intel = self.u(u).intel();
                            self.um(t).add_temp(BuffKind::DmgUp, 0.16 * (1.0 + intel / 680.0), 2);
                            if self.rng.random() < 0.75 {
                                let tu = self.um(t);
                                tu.calm_turns = tu.calm_turns.max(1);
                                tu.clear_ctrls();
                            }
                            if self.rng.random() < 0.75 {
                                let tu = self.um(t);
                                tu.keji_turns = tu.keji_turns.max(1);
                            }
                            self.notify_buff_gained(t);
                        }
                    }
                    HeroId::ChenDao => {
                        self.um(u).add_temp(BuffKind::AidChance, 0.35, 1);
                    }
                    HeroId::YuanShao => {
                        let uu = self.um(u);
                        uu.yuanshao_phys_ord = (uu.yuanshao_phys_ord + 2).min(6);
                        uu.yuanshao_int_ord = (uu.yuanshao_int_ord + 2).min(6);
                    }
                    HeroId::LeJin if turn <= 4 => {
                        let es = self.enemies(u);
                        if !es.is_empty() {
                            let ts = self.pick_targets(u, es, 1, true);
                            if !ts.is_empty() {
                                let e = ts.items[0];
                                self.deal_damage(u, e, 0.85, DmgParams::innate(DmgType::Phys));
                                if self.u(e).alive() && self.rng.random() < 0.75 {
                                    self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                                }
                            }
                        }
                    }
                    HeroId::GuanYu => {
                        if sk == 1 && turn == 2 {
                            let es = self.enemies(u);
                            for &e in es.as_slice() {
                                self.apply_dot(u, e, DotType::NiShui, 3);
                            }
                        } else if sk == 2 && turn >= 2 && !self.u(u).has_debuff() {
                            let uu = self.um(u);
                            uu.add_temp(BuffKind::DmgUp, 0.27, 1);
                            uu.add_temp(BuffKind::ActiveProb, 0.15, 1);
                        }
                    }
                    HeroId::ZhuGeLiang if sk == 2 && turn == 3 => {
                        let uu = self.um(u);
                        uu.xuming_turns = uu.xuming_turns.max(2);
                    }
                    HeroId::MaYunLu if sk == 1 && (turn == 3 || turn == 6) => {
                        if let Some(top_a) = self.max_by_key(units, |x| x.atk()) {
                            self.um(top_a).add_temp(BuffKind::ExtraNormalAtks, 3.0, 1);
                        }
                    }
                    HeroId::ZhangFei if sk == 1 && turn == 1 => {
                        let es = self.enemies(u);
                        if !es.is_empty() {
                            let e = self.rng.choose(es.as_slice());
                            self.apply_dot(u, e, DotType::KuiTao, 2);
                            let dur = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                            if self.u(u).atk() > self.u(e).highest_stat() {
                                self.apply_ctrl(u, e, CtrlType::ShiCe, dur);
                            } else {
                                self.apply_ctrl(u, e, CtrlType::QieZhan, dur);
                            }
                        }
                    }
                    HeroId::DianWei if sk == 2 => {
                        if self.min_by_key(units, |x| x.hp) == Some(u) {
                            self.apply_heal(u, u, 0.60, StatType::Atk, true, 0.0);
                        } else {
                            self.um(u).add_temp(BuffKind::AidChance, 0.30, 1);
                        }
                    }
                    HeroId::ZhangLiao if sk == 1 => {
                        let uu = self.um(u);
                        uu.zhangliao_poshi = (uu.zhangliao_poshi + 1).min(6);
                    }
                    HeroId::XuHuang if sk == 1 && !self.u(u).has_positive_buff() => {
                        self.um(u).add_temp(BuffKind::DmgUp, 0.27, 1);
                    }
                    HeroId::SunQuan => {
                        if sk == 1 {
                            let my_hp: f64 = units.as_slice().iter().map(|&a| self.u(a).hp).sum();
                            let es = self.enemies(u);
                            let en_hp: f64 = es.as_slice().iter().map(|&e| self.u(e).hp).sum();
                            let b = 0.10
                                * (1.0 + self.u(u).highest_stat() / 400.0)
                                * if my_hp < en_hp { 2.0 } else { 1.0 };
                            for &a in units.as_slice() {
                                self.um(a).add_temp(BuffKind::CritRate, b, 1);
                            }
                        } else if sk == 2 && turn == 1 {
                            let k = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                            let mut dst = [URef { side: 0, idx: 0 }; 2];
                            let cnt = self.rng.sample_copy(units.as_slice(), k, &mut dst);
                            for i in 0..cnt {
                                let au = self.um(dst[i]);
                                au.resist_stacks += 1;
                                au.resist_turns = 1;
                            }
                        }
                    }
                    HeroId::LuSu if sk == 1 && self.rng.random() < 0.80 => {
                        if let Some(t) = self.max_by_key(units, |x| x.wounded) {
                            let tu = self.um(t);
                            tu.resist_stacks += 1;
                            tu.resist_turns = 1;
                        }
                    }
                    HeroId::HuangGai if sk == 1 => {
                        let uu = self.um(u);
                        uu.hp = (uu.hp * 0.94).max(1.0);
                        let es = self.enemies(u);
                        for &e in es.as_slice() {
                            if self.u(e).has_dot() {
                                self.um(e).add_temp(BuffKind::DmgDownDebuff, 0.26, 1);
                            }
                        }
                    }
                    HeroId::GongSunZan
                        if sk == 2 && self.u(u).troop == Troop::Qi && self.rng.random() < 0.50 =>
                    {
                        self.um(u).must_hit_turns = 1;
                    }
                    HeroId::ZhangBaoQun if sk == 1 && turn % 2 == 0 => {
                        let es = self.enemies(u);
                        if !es.is_empty() {
                            let mut no_ys = Pool::new();
                            for &e in es.as_slice() {
                                if !self.u(e).has_dot_type(DotType::YaoShu) {
                                    no_ys.push(e);
                                }
                            }
                            let pool = if no_ys.is_empty() { es } else { no_ys };
                            let tgt = self.rng.choose(pool.as_slice());
                            self.apply_dot(u, tgt, DotType::YaoShu, 1);
                        }
                    }
                    HeroId::ZhangLiang if sk == 1 => {
                        let mut cnt = 0;
                        for ts in 0..2 {
                            for xidx in 0..3 {
                                let x = &self.teams[ts][xidx];
                                if x.alive() && x.has_dot_type(DotType::YaoShu) {
                                    cnt += 1;
                                }
                            }
                        }
                        if cnt > 0 {
                            self.um(u)
                                .add_temp(BuffKind::DmgDown, 0.08 * (cnt as f64), 1);
                        }
                    }
                    HeroId::LiRu if sk == 1 && turn % 2 == 0 => {
                        let es = self.enemies(u);
                        for &e in es.as_slice() {
                            if self.u(e).has_dot() {
                                self.deal_damage(u, e, 0.90, DmgParams::skill(DmgType::Int));
                            }
                        }
                    }
                    HeroId::HuangYueYing if self.u(u).pos == Pos::Front => {
                        if sk == 1 {
                            let t = units
                                .as_slice()
                                .iter()
                                .copied()
                                .find(|&a| self.u(a).get_temp(BuffKind::HyyTarget) > 0.0)
                                .unwrap_or(units.items[0]);
                            self.um(t).add_temp(BuffKind::AidChance, 0.25, 1);
                        } else if sk == 2 {
                            let uu = self.um(u);
                            uu.add_temp(BuffKind::AidChance, 0.25, 1);
                            uu.add_temp(BuffKind::PhysDmgDown, 0.12, 1);
                        }
                    }
                    _ => {}
                }

                if self.u(u).has_treasure(TreasureId::XianFengKai) && self.rng.random() < 0.80 {
                    let add = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                    let uu = self.um(u);
                    uu.resist_stacks += add;
                    uu.resist_turns = 1;
                }
                if self.u(u).has_treasure(TreasureId::YuJuJian) && self.rng.random() < 0.50 {
                    let lr = self.u(u).lost_ratio();
                    {
                        let uu = self.um(u);
                        uu.add_temp(BuffKind::PhysDmgUp, 0.36, 1);
                        uu.add_temp(BuffKind::LifestealPhys, 0.36 * (0.5 + lr), 1);
                    }
                    self.notify_buff_gained(u);
                }
                if self.u(u).has_treasure(TreasureId::ChiJiZe) && turn % 2 == 0 {
                    let es = self.enemies(u);
                    if !es.is_empty() {
                        let t1 = self.max_by_key(es, |x| x.atk()).unwrap();
                        let t2 = self.max_by_key(es, |x| x.intel()).unwrap();
                        let u_def = self.u(u).defense();
                        for tgt in [t1, t2] {
                            if self.rng.random() < 0.70 {
                                let extra = if self.u(tgt).has_ctrl(CtrlType::TiaoXin) {
                                    0.13
                                } else {
                                    0.0
                                };
                                self.apply_ctrl(u, tgt, CtrlType::TiaoXin, 1);
                                self.apply_nonctrl_debuff(
                                    u,
                                    tgt,
                                    BuffKind::DmgUpDebuff,
                                    (0.13 + extra) * (1.0 + u_def / 600.0),
                                    1,
                                );
                            }
                        }
                    }
                }
                if self.u(u).has_treasure(TreasureId::TianRenLu) {
                    let my_dr =
                        (self.u(u).dmg_down_perm + self.u(u).get_temp(BuffKind::DmgDown)).max(0.0);
                    if my_dr > 0.0 {
                        let mut dst = [URef { side: 0, idx: 0 }; 2];
                        let cnt = self.rng.sample_copy(units.as_slice(), 2, &mut dst);
                        for i in 0..cnt {
                            self.um(dst[i]).add_temp(BuffKind::DmgDown, my_dr * 0.50, 1);
                        }
                    }
                }
                if self.u(u).has_treasure(TreasureId::XieZhiGuan) && turn == 3 {
                    let sc = 1.0 + self.u(u).defense() / 500.0;
                    if let Some(top_a) = self.max_by_key(units, |x| x.atk()) {
                        self.um(top_a).perm_atk += 23.4 * sc;
                    }
                    if let Some(top_i) = self.max_by_key(units, |x| x.intel()) {
                        self.um(top_i).heal_out_perm += 0.1272 * sc;
                    }
                }
                if self.u(u).has_treasure(TreasureId::QiXingDeng) {
                    if let Some(t) = self.max_by_key(units, |x| x.wounded) {
                        self.apply_heal(u, t, 0.80, StatType::Int, false, 0.0);
                        let tu = self.um(t);
                        tu.xuming_turns = tu.xuming_turns.max(1);
                    }
                }
                if self.u(u).xiuzheng_turns > 0 {
                    self.apply_heal(u, u, 0.75, StatType::Int, false, 0.0);
                    let has_fz_sk2 = units
                        .as_slice()
                        .iter()
                        .any(|&a| self.u(a).hero == HeroId::FaZheng && self.u(a).sk == 2);
                    if has_fz_sk2 {
                        self.um(u).cleanse(99, false);
                    }
                }
            }
        }
    }

    pub fn _try_xianzhen_strike(&mut self, u: URef) {
        if self.u(u).xianzhen_turns > 0
            && self.u(u).xianzhen_hits_turn < 2
            && !self.enemies(u).is_empty()
            && self.rng.random() < 0.30
        {
            self.um(u).xianzhen_hits_turn += 1;
            let es = self.enemies(u);
            let e = self.rng.choose(es.as_slice());
            self.deal_damage(u, e, 0.58, DmgParams::skill(DmgType::Phys));
            if self.u(e).alive() && self.u(e).pos == Pos::Back {
                self.um(e).add_temp(BuffKind::DmgUpDebuff, 0.08, 2);
            }
        }
    }

    pub fn run_normal_phase(&mut self, order: Pool) {
        let both_shield = self
            .teams
            .iter()
            .all(|side| side.iter().all(|x| x.troop == Troop::Dun));
        for atk_round in 1..=3 {
            for &u in order.as_slice() {
                if !self.u(u).alive() || self.enemies(u).is_empty() {
                    continue;
                }
                if atk_round == 1 {
                    let dot_cnt = self.u(u).dot_count as usize;
                    let mut snap = [(0u8, 0u8, 0u8); DotType::COUNT];
                    for i in 0..dot_cnt {
                        let di = self.u(u).dot_order[i];
                        let slot = self.u(u).dots[di as usize];
                        snap[i] = (di, slot.src_side, slot.src_idx);
                    }
                    for i in 0..dot_cnt {
                        if !self.u(u).alive() {
                            break;
                        }
                        let (di, s_side, s_idx) = snap[i];
                        let d = DotType::ALL[di as usize];
                        let src_u = URef {
                            side: s_side as usize,
                            idx: s_idx as usize,
                        };
                        // DamageEffectConfig.bytes 官方常量（灼烧/中毒/溃逃/伤损均为 0.65）
                        // 实机战报 game_rules_doc 交叉验证：溃逃/普攻 1.6209 vs 0.65/0.40=1.625；溃逃/碧蛟长刀 0.9270~0.9294 vs 0.65/0.70=0.9286
                        let mut rate = 0.65;
                        if (0..3).any(|idx| {
                            let x = &self.teams[s_side as usize][idx];
                            x.alive() && x.hero == HeroId::ZhangBaoQun && x.sk == 2
                        }) {
                            rate *= 2.20;
                        }
                        let dmg_t = if d.is_phys() {
                            DmgType::Phys
                        } else {
                            DmgType::Int
                        };
                        let caster = if self.u(src_u).alive() {
                            src_u
                        } else {
                            let es = self.enemies(u);
                            if !es.is_empty() {
                                es.items[0]
                            } else {
                                u
                            }
                        };
                        self.deal_damage(caster, u, rate, DmgParams::dot(dmg_t));
                    }
                    if !self.u(u).alive() {
                        continue;
                    }
                    if self.u(u).hero == HeroId::CaoRen {
                        let es = self.enemies(u);
                        if !es.is_empty() {
                            let mut backs = Pool::new();
                            for &e in es.as_slice() {
                                if self.u(e).pos == Pos::Back {
                                    backs.push(e);
                                }
                            }
                            let bp = if backs.is_empty() { es } else { backs };
                            let tgt = self.rng.choose(bp.as_slice());
                            self.apply_ctrl(u, tgt, CtrlType::TiaoXin, 1);
                        }
                    }
                    if self.u(u).hero == HeroId::MengDa
                        && self.side_alive_count(u.side) >= self.side_alive_count(1 - u.side)
                    {
                        self.um(u).add_temp(BuffKind::PhysDmgUp, 0.385, 1);
                    }
                }

                if self.turn == 1 && atk_round == 1 {
                    if self.u(u).troop == Troop::Dun {
                        let uu = self.um(u);
                        uu.shield += uu.max_hp * 0.02;
                        uu.shield_turns = uu.shield_turns.max(2);
                    }
                    self._try_xianzhen_strike(u);
                    if self.u(u).hero == HeroId::LvBu && self.u(u).sk == 1 {
                        let es = self.enemies(u);
                        if !es.is_empty() {
                            let mut backs = Pool::new();
                            for &e in es.as_slice() {
                                if self.u(e).pos == Pos::Back {
                                    backs.push(e);
                                }
                            }
                            let bp = if backs.is_empty() { es } else { backs };
                            let t = self.rng.choose(bp.as_slice());
                            {
                                let uu = self.um(u);
                                uu.lock_target_idx = t.idx as i8;
                                uu.lock_target_turns = 1;
                            }
                            self._do_single_normal_attack(u, Some(t), true);
                        }
                    }
                    continue;
                }

                if self.turn == 1 && atk_round == 2 && both_shield {
                    let uu = self.um(u);
                    uu.shield += uu.max_hp * 0.02;
                    uu.shield_turns = uu.shield_turns.max(2);
                    continue;
                }

                if self.u(u).has_ctrl(CtrlType::ZhenShe) {
                    continue;
                }
                if atk_round == 1
                    && self.u(u).has_treasure(TreasureId::ChuanGuoYuXi)
                    && self.rng.random() < 0.30
                {
                    self.um(u).cleanse(1, false);
                }
                if self.u(u).has_ctrl(CtrlType::QieZhan) {
                    continue;
                }

                // 首回合第2轮骑兵冲锋 vs 枪兵反制
                if self.turn == 1 && atk_round == 2 && self.u(u).troop == Troop::Qi {
                    let es = self.enemies(u);
                    if !es.is_empty() {
                        let picked = self.pick_targets(u, es, 1, true);
                        if !picked.is_empty() {
                            let t_c = picked.items[0];
                            if self.u(t_c).troop == Troop::Qiang {
                                self.deal_damage(t_c, u, 0.75, DmgParams::normal(0.0));
                            } else {
                                self.deal_damage(u, t_c, 0.55, DmgParams::normal(0.0));
                                if self.u(u).has_treasure(TreasureId::ShiKuiShouDai)
                                    && self.u(t_c).alive()
                                {
                                    let uatk = self.u(u).atk();
                                    self.um(t_c).add_temp(
                                        BuffKind::PhysDmgDown,
                                        -0.068 * (1.0 + uatk / 400.0),
                                        2,
                                    );
                                    let es2 = self.enemies(u);
                                    for &o in es2.as_slice() {
                                        if o != t_c {
                                            let c = if self.u(o).atk() > self.u(o).intel() {
                                                CtrlType::HunLuan
                                            } else {
                                                CtrlType::QieZhan
                                            };
                                            self.apply_ctrl(u, o, c, 1);
                                        }
                                    }
                                }
                                if self.u(u).has_treasure(TreasureId::MaShuo)
                                    && self.u(t_c).alive()
                                {
                                    self.deal_damage(
                                        u,
                                        t_c,
                                        0.966,
                                        DmgParams::skill(DmgType::Phys),
                                    );
                                    self.apply_ctrl(u, t_c, CtrlType::ShiCe, 2);
                                }
                            }
                        }
                    }
                }

                self._try_xianzhen_strike(u);

                let mut num_atks = 1usize;
                if atk_round == 1 {
                    num_atks += self.u(u).get_temp(BuffKind::ExtraNormalAtks) as usize;
                }
                let mut combo_p = self.u(u).combo_perm + self.u(u).get_temp(BuffKind::Combo);
                if self.u(u).lianhuan_turns > 0 && self.u(u).lianhuan_mode == 1 {
                    combo_p -= 0.50;
                }
                if self.u(u).hero == HeroId::XiaHouYuan && self.u(u).sk == 2 {
                    combo_p = 0.0;
                }
                if self.rng.random() < combo_p.clamp(0.0, 0.90) {
                    num_atks += 1;
                }
                for _ in 0..num_atks {
                    if !self.u(u).alive() || self.enemies(u).is_empty() {
                        break;
                    }
                    self._do_single_normal_attack(u, None, false);
                }
            }
        }
    }

    pub fn run_active_phase(&mut self, order: Pool) {
        for &u in order.as_slice() {
            if !self.u(u).alive() || self.enemies(u).is_empty() {
                continue;
            }
            if self.u(u).has_ctrl(CtrlType::ZhenShe) {
                continue;
            }
            if self.u(u).has_treasure(TreasureId::ChuanGuoYuXi) && self.rng.random() < 0.30 {
                self.um(u).cleanse(1, false);
            }

            // 刘备【蜀主剑】指挥100%
            let al_lb = self.allies(u);
            for &lb in al_lb.as_slice() {
                if self.u(lb).hero == HeroId::LiuBei {
                    let al_now = self.allies(u);
                    let most_w = self.max_by_key(al_now, |x| x.wounded);
                    self.apply_heal(lb, u, 0.60, StatType::Highest, false, 0.0);
                    if most_w == Some(u) {
                        self.apply_heal(lb, u, 0.70, StatType::Highest, false, 0.0);
                    } else if self.rng.random() < 0.75 {
                        self.um(u).cleanse(1, false);
                    }
                }
            }

            let hero = self.u(u).hero;
            let sk = self.u(u).sk;
            if hero == HeroId::SiMaYi && self.turn % 2 == 0 {
                let es = self.enemies(u);
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.deal_damage(u, e, 1.36, DmgParams::innate(DmgType::Int));
                }
            }
            if hero == HeroId::ZhouTai {
                let mut stacks = 1i16;
                if self.rng.random() < 0.75 {
                    stacks += 1;
                }
                if self.rng.random() < 0.50 {
                    stacks += 1;
                }
                let uu = self.um(u);
                uu.add_temp(BuffKind::AidChance, 0.40, 1);
                uu.resist_stacks += stacks;
                uu.resist_from_zhoutai += stacks;
                uu.resist_turns = uu.resist_turns.max(1);
            }
            if hero == HeroId::ZhangChunHua {
                let al = self.allies(u);
                let sima = al
                    .as_slice()
                    .iter()
                    .copied()
                    .find(|&a| self.u(a).hero == HeroId::SiMaYi);
                let t_h = if let Some(sm) = sima {
                    if self.turn <= 3 && sk == 1 {
                        sm
                    } else {
                        self.rng.choose(al.as_slice())
                    }
                } else {
                    self.rng.choose(al.as_slice())
                };
                let rate = 1.10 * if sk == 1 { 1.33 } else { 1.0 };
                self.apply_heal(u, t_h, rate, StatType::Int, false, 0.0);
                if sk == 1 {
                    self.um(t_h).add_temp(BuffKind::DmgDown, 0.06, 2);
                    self.notify_buff_gained(t_h);
                }
                let es = self.enemies(u);
                if !es.is_empty() {
                    let er = self.rng.choose(es.as_slice());
                    let eu = self.um(er);
                    eu.hard_heal_turns = eu.hard_heal_turns.max(1);
                }
            }
            if hero == HeroId::HuangZhong && sk != 1 && self.u(u).hz_stacks >= 4 {
                let es = self.enemies(u);
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.deal_damage(u, e, 2.20, DmgParams::innate(DmgType::Phys));
                    if self.u(e).alive() && self.rng.random() < 0.75 {
                        let eu = self.um(e);
                        eu.hard_heal_turns = eu.hard_heal_turns.max(1);
                    }
                }
            }
            if hero == HeroId::SunCe {
                let es = self.enemies(u);
                if !es.is_empty() {
                    let ts = if sk == 1 {
                        let mut fs = Pool::new();
                        for &e in es.as_slice() {
                            if self.u(e).pos == Pos::Front {
                                fs.push(e);
                            }
                        }
                        if fs.is_empty() { es } else { fs }
                    } else {
                        self.pick_targets(u, es, 1, true)
                    };
                    let r = 1.64 * if sk == 1 { 0.85 } else { 1.0 };
                    for &e in ts.as_slice() {
                        let mut dp = DmgParams::innate(DmgType::Phys);
                        dp.armor_pierce = 0.60;
                        dp.extra_crit = if self.u(e).has_dot() { 0.60 } else { 0.0 };
                        self.deal_damage(u, e, r, dp);
                    }
                    if sk == 2 {
                        let lr = self.u(u).lost_ratio();
                        self.apply_heal(u, u, 0.0, StatType::Int, false, 260.0 * (1.0 + lr));
                    }
                }
            }
            if hero == HeroId::DiaoChan && self.turn % 2 == 0 && !self.enemies(u).is_empty() {
                let al = self.allies(u);
                if let Some(low_i) = self.min_by_key(al, |x| x.intel()) {
                    self.apply_heal(u, low_i, 3.80, StatType::Int, false, 0.0);
                    let u_int = self.u(u).intel();
                    self.um(low_i)
                        .add_temp(BuffKind::DmgDown, 0.33 * (1.0 + u_int / 550.0), 1);
                    let es = self.enemies(u);
                    let mut males = Pool::new();
                    for &e in es.as_slice() {
                        if self.u(e).gender == Gender::M {
                            males.push(e);
                        }
                    }
                    if !males.is_empty() && self.u(low_i).alive() {
                        let duel_e = self.rng.choose(males.as_slice());
                        for _ in 0..4 {
                            if self.u(low_i).alive() && self.u(duel_e).alive() {
                                self._do_single_normal_attack(low_i, Some(duel_e), false);
                            }
                            if self.u(low_i).alive() && self.u(duel_e).alive() {
                                self._do_single_normal_attack(duel_e, Some(low_i), false);
                            }
                        }
                    } else if self.u(low_i).alive() {
                        for _ in 0..2 {
                            if self.u(low_i).alive() && !self.enemies(low_i).is_empty() {
                                self._do_single_normal_attack(low_i, None, false);
                            }
                        }
                    }
                }
            }
            if hero == HeroId::GuoJia && sk == 1 {
                let es = self.enemies(u);
                if !es.is_empty() {
                    let mut no_dot = Pool::new();
                    for &e in es.as_slice() {
                        if !self.u(e).has_dot() {
                            no_dot.push(e);
                        }
                    }
                    let pool = if no_dot.is_empty() { es } else { no_dot };
                    let tgt = self.rng.choose(pool.as_slice());
                    let d = self
                        .rng
                        .choose(&[DotType::ZhuoShao, DotType::ZhongDu, DotType::KuiTao]);
                    self.apply_dot(u, tgt, d, 1);
                }
            }
            if hero == HeroId::LvMeng && sk == 2 {
                if self.turn % 2 == 1 {
                    let v = self.u(u).atk() * 0.08;
                    self.um(u).add_temp(BuffKind::IntFlat, v, 1);
                } else {
                    let p = 0.33 * (1.0 + self.u(u).intel() / 500.0);
                    let es = self.enemies(u);
                    for &e in es.as_slice() {
                        if self.rng.random() < p {
                            self.um(e).add_temp(BuffKind::Injured, 1.0, 1);
                        }
                    }
                }
            }
            if hero == HeroId::ZhangZhao && sk == 1 && !self.u(u).hurt_this_turn {
                self.um(u).add_temp(BuffKind::HealOut, 0.35, 1);
            }
            if self.u(u).has_treasure(TreasureId::XiYuanXiaoWeiYin) && !self.enemies(u).is_empty() {
                let al = self.allies(u);
                if let Some(top_a) = self.max_by_key(al, |x| x.atk()) {
                    let es = self.enemies(u);
                    if !es.is_empty() {
                        let e = self.rng.choose(es.as_slice());
                        self.deal_damage(top_a, e, 0.70, DmgParams::skill(DmgType::Phys));
                    }
                }
                let es2 = self.enemies(u);
                if !es2.is_empty() {
                    let al2 = self.allies(u);
                    if let Some(top_i) = self.max_by_key(al2, |x| x.intel()) {
                        let e = self.rng.choose(es2.as_slice());
                        self.deal_damage(top_i, e, 0.70, DmgParams::skill(DmgType::Int));
                    }
                }
            }

            self._try_xianzhen_strike(u);

            if !self.u(u).has_ctrl(CtrlType::ShiCe)
                && !self.u(u).has_ctrl(CtrlType::ZhenShe)
                && self.u(u).alive()
            {
                self._do_active_phase(u);
            }

            if self.u(u).alive() {
                if hero == HeroId::LvMeng {
                    if self.u(u).atk() > self.u(u).intel() {
                        let es = self.enemies(u);
                        for &e in es.as_slice() {
                            let mut dp = DmgParams::innate(DmgType::Phys);
                            dp.extra_crit = if sk == 1 { 0.50 } else { 0.0 };
                            self.deal_damage(u, e, 0.76, dp);
                        }
                    } else {
                        let al = self.allies(u);
                        for &a in al.as_slice() {
                            self.apply_heal(u, a, 0.48, StatType::Int, false, 0.0);
                        }
                    }
                }
                if self.u(u).get_temp(BuffKind::HyyTarget) > 0.0 {
                    let al = self.allies(u);
                    for &a in al.as_slice() {
                        if self.u(a).hero == HeroId::HuangYueYing {
                            self.apply_heal(a, u, 1.00, StatType::Int, false, 0.0);
                        }
                    }
                }
                if self.u(u).has_treasure(TreasureId::DanXinShi) {
                    self.apply_heal(u, u, 0.498, StatType::Def, false, 0.0);
                }
                if self.u(u).has_treasure(TreasureId::BoYaJue) {
                    let al = self.allies(u);
                    if let Some(w) = self.max_by_key(al, |x| x.wounded) {
                        self.apply_heal(u, w, 0.728, StatType::Int, false, 0.0);
                    }
                }
                if self.u(u).has_treasure(TreasureId::ShangHanZaBingLun) && self.turn % 2 == 0 {
                    let al = self.allies(u);
                    for &a in al.as_slice() {
                        let bonus = if self.u(a).has_dot() || self.u(a).is_controlled() {
                            0.50
                        } else {
                            0.0
                        };
                        self.apply_heal(u, a, 0.85 + bonus, StatType::Int, false, 0.0);
                    }
                }
                if hero == HeroId::ZhouYu && sk == 1 {
                    let es = self.enemies(u);
                    for &e in es.as_slice() {
                        if self.u(e).has_dot_type(DotType::ZhuoShao) {
                            self.um(e).remove_dot(DotType::ZhuoShao);
                            self.deal_damage(u, e, 1.80, DmgParams::innate(DmgType::Int));
                        }
                    }
                }
            }
        }
    }

    pub fn _do_single_normal_attack(
        &mut self,
        u: URef,
        forced_target: Option<URef>,
        force_pursuit: bool,
    ) {
        let es = self.enemies(u);
        if es.is_empty() {
            return;
        }
        let al = self.allies(u);
        for &xs in al.as_slice() {
            if self.u(xs).hero == HeroId::XuSheng {
                let sc = 1.0 + self.u(xs).atk() / 400.0;
                if self.rng.random() < 0.50 {
                    self.um(u).add_temp(BuffKind::AtkFlat, 10.0 * sc, 1);
                }
                if self.rng.random() < 0.50 {
                    self.um(u).add_temp(BuffKind::DmgUp, 0.08 * sc, 1);
                }
            }
        }

        let tgt = if let Some(ft) = forced_target {
            if self.u(ft).alive() {
                ft
            } else {
                let picked = self.pick_targets(u, es, 1, true);
                if picked.is_empty() {
                    return;
                }
                picked.items[0]
            }
        } else if self.u(u).lock_target_idx >= 0 && self.u(u).lock_target_turns > 0 {
            let lidx = self.u(u).lock_target_idx as usize;
            es.as_slice()
                .iter()
                .copied()
                .find(|&e| e.idx == lidx)
                .unwrap_or_else(|| {
                    let p = self.pick_targets(u, es, 1, true);
                    p.items[0]
                })
        } else if self.u(u).has_ctrl(CtrlType::TiaoXin) && self.u(u).provoke_src >= 0 {
            let pidx = self.u(u).provoke_src as usize;
            es.as_slice()
                .iter()
                .copied()
                .find(|&e| e.idx == pidx)
                .unwrap_or_else(|| {
                    let p = self.pick_targets(u, es, 1, true);
                    p.items[0]
                })
        } else {
            let picked = self.pick_targets(u, es, 1, true);
            if picked.is_empty() {
                return;
            }
            picked.items[0]
        };

        if u.side != tgt.side {
            self.enemy_atk_counter[tgt.side] += 1;
            if self.enemy_atk_counter[tgt.side] % 8 == 0 {
                let defs = self.allies_by_side(tgt.side);
                for &defender in defs.as_slice() {
                    if self.u(defender).has_treasure(TreasureId::GuiNiuJinYin) {
                        let en_list = self.allies_by_side(u.side);
                        if !en_list.is_empty() {
                            let lucky = self.rng.choose(en_list.as_slice());
                            if self.rng.random() < 0.50 {
                                self.um(lucky).add_temp(BuffKind::DmgUpDebuff, 0.33, 1);
                            } else {
                                self.apply_ctrl(defender, lucky, CtrlType::QieZhan, 1);
                            }
                        }
                    }
                }
            }
        }

        let dodged = self._check_dodge(u, tgt);
        if !dodged {
            let mut flat_b = 0.0;
            if self.u(u).hero == HeroId::MaChao && self.u(u).sk == 1 {
                let al_now = self.allies(u);
                if let Some(top_i) = self.max_by_key(al_now, |x| x.intel()) {
                    flat_b = 50.0 * (1.0 + self.u(top_i).intel() / 200.0);
                }
            }
            let rate = 0.40 + self.u(u).atk_coeff_bonus;
            let dmg = self.deal_damage(u, tgt, rate, DmgParams::normal(flat_b));

            if dmg > 0.0 && self.u(tgt).alive() {
                if self.u(tgt).hero == HeroId::CaoRen && self.rng.random() < 0.22 {
                    if self.u(tgt).caoren_dr_stacks < 8 {
                        let d = self.u(tgt).defense();
                        let tu = self.um(tgt);
                        tu.caoren_dr_stacks += 1;
                        tu.dmg_down_perm += 0.05 * (1.0 + d / 720.0);
                    }
                    self.apply_heal(tgt, tgt, 0.40, StatType::Def, false, 0.0);
                }
                if self.u(tgt).hero == HeroId::WenChou && self.rng.random() < 0.12 {
                    let es_w = self.enemies(tgt);
                    if !es_w.is_empty() {
                        let mut no_p = Pool::new();
                        for &e in es_w.as_slice() {
                            if !self.u(e).has_ctrl(CtrlType::TiaoXin) {
                                no_p.push(e);
                            }
                        }
                        let pool = if no_p.is_empty() { es_w } else { no_p };
                        let e_t = self.rng.choose(pool.as_slice());
                        self.apply_dot(tgt, e_t, DotType::ShangSun, 1);
                        self.apply_ctrl(tgt, e_t, CtrlType::TiaoXin, 1);
                        if self.u(u).has_dot() {
                            self.apply_heal(tgt, tgt, 0.90, StatType::Def, false, 0.0);
                        }
                    }
                }
                if self.u(tgt).hero == HeroId::DaQiao && self.rng.random() < 0.20 {
                    self.apply_heal(tgt, tgt, 0.45, StatType::Def, false, 0.0);
                }
                if self.u(tgt).has_treasure(TreasureId::QingLuoSan)
                    && self.u(tgt).qingluo_used_turn != self.turn
                    && self.rng.random() < 0.16
                {
                    self.um(tgt).qingluo_used_turn = self.turn;
                    let al_t = self.allies(tgt);
                    if !al_t.is_empty() {
                        let a = self.rng.choose(al_t.as_slice());
                        let tdef = self.u(tgt).defense();
                        self.um(a)
                            .add_temp(BuffKind::DmgUp, 0.26 * (1.0 + tdef / 610.0), 1);
                        self.notify_buff_gained(a);
                    }
                }
            }

            let mut others = Pool::new();
            for &e in self.enemies(u).as_slice() {
                if e != tgt {
                    others.push(e);
                }
            }
            if self.u(u).hero == HeroId::MaChao && !others.is_empty() && dmg > 0.0 {
                let first_o = self.rng.choose(others.as_slice());
                self._apply_hp_loss(u, first_o, dmg * 0.55);
                let mut cat_mask = 0u8; // bit0=dot, bit1=spd_debuff, bit2=ctrl, bit3=abnormal, bit4=stat_debuff
                for ts in 0..2 {
                    for xidx in 0..3 {
                        let x = &self.teams[ts][xidx];
                        if x.alive() {
                            if x.has_dot() {
                                cat_mask |= 1 << 0;
                                if x.has_dot_type(DotType::NiShui) {
                                    cat_mask |= 1 << 1;
                                }
                            }
                            if x.is_controlled() {
                                cat_mask |= 1 << 2;
                            }
                            if x.hard_heal_turns > 0 || x.lianhuan_turns > 0 || x.yaoshi_turns > 0 {
                                cat_mask |= 1 << 3;
                            }
                            if (cat_mask & (1 << 4)) == 0 {
                                for i in 0..x.temp_len {
                                    if x.temp_buffs[i].turns > 0
                                        && x.temp_buffs[i].kind.is_machao_stat_debuff()
                                    {
                                        cat_mask |= 1 << 4;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
                for _ in 0..cat_mask.count_ones() {
                    let mut o_alive = Pool::new();
                    for &e in self.enemies(u).as_slice() {
                        if e != tgt {
                            o_alive.push(e);
                        }
                    }
                    if o_alive.is_empty() {
                        break;
                    }
                    let pick = self.rng.choose(o_alive.as_slice());
                    self._apply_hp_loss(u, pick, dmg * 0.30);
                }
            }
            if self.u(u).has_treasure(TreasureId::YouXiaShuangJi)
                && !others.is_empty()
                && dmg > 0.0
            {
                for &o in others.as_slice() {
                    self._apply_hp_loss(u, o, dmg * 0.35);
                }
            }
            if self.u(u).has_treasure(TreasureId::YunChenShuangQiang)
                && self.rng.random() < 0.28
            {
                let es_now = self.enemies(u);
                if !es_now.is_empty() {
                    let e = self.rng.choose(es_now.as_slice());
                    self.deal_damage(u, e, 0.30, DmgParams::skill(DmgType::Phys));
                }
            }
            if self.u(u).has_treasure(TreasureId::GuDingDao) {
                self.um(u).guding_atk_cnt += 1;
                if self.u(u).guding_atk_cnt % 5 == 0 {
                    let es_now = self.enemies(u);
                    if let Some(low) = self.min_by_key(es_now, |x| x.hp) {
                        self.deal_damage(u, low, 0.60, DmgParams::skill(DmgType::Phys));
                        let p = 0.35 * (1.0 + self.u(u).defense() / 500.0);
                        if self.rng.random() < p {
                            let lu = self.um(low);
                            lu.hard_heal_turns = lu.hard_heal_turns.max(1);
                        }
                    }
                }
            }
            if self.u(u).has_treasure(TreasureId::FeiJiangZiJinGuan) && self.rng.random() < 0.30 {
                let es_now = self.enemies(u);
                let picked = self.pick_targets(u, es_now, 1, true);
                if !picked.is_empty() {
                    self.deal_damage(u, picked.items[0], 0.80, DmgParams::skill(DmgType::Phys));
                }
            }
            if self.u(u).hero == HeroId::TaiShiCi && self.rng.random() < 0.20 {
                let es_now = self.enemies(u);
                if !es_now.is_empty() {
                    if self.u(u).sk == 1 {
                        let picked = self.pick_targets(u, es_now, 1, true);
                        if !picked.is_empty() {
                            self.um(picked.items[0])
                                .add_temp(BuffKind::DefPctDebuff, 0.33, 1);
                        }
                    } else {
                        let picked = self.pick_targets(u, es_now, 2, false);
                        for &e in picked.as_slice() {
                            self.um(e).add_temp(BuffKind::IntPctDebuff, 0.20, 1);
                        }
                    }
                }
            }
        }

        if !self.u(u).alive() || self.enemies(u).is_empty() {
            return;
        }

        let p_mod = self.u(u).pursuit_prob_perm + self.u(u).get_temp(BuffKind::PursuitProb);
        let hero = self.u(u).hero;
        let sk = self.u(u).sk;
        match hero {
            HeroId::XiaHouYuan => {
                if force_pursuit || self.rng.random() < (0.30 + p_mod).max(0.05) {
                    let r = 0.76 * if sk == 1 { 0.50 } else { 1.0 };
                    let es_now = self.enemies(u);
                    let ts = self.pick_targets(u, es_now, 2, false);
                    for &e in ts.as_slice() {
                        {
                            let eu = self.um(e);
                            eu.add_temp(BuffKind::IntPctDebuff, 0.24, 1);
                            eu.add_temp(BuffKind::DefPctDebuff, 0.24, 1);
                        }
                        self.deal_damage(u, e, r, DmgParams::innate(DmgType::Phys));
                    }
                }
            }
            HeroId::MaYunLu => {
                if force_pursuit || self.rng.random() < (0.30 + p_mod).max(0.05) {
                    let es_now = self.enemies(u);
                    let ts = self.pick_targets(u, es_now, 2, false);
                    for &e in ts.as_slice() {
                        let mut dp = DmgParams::innate(DmgType::Phys);
                        dp.extra_crit = 0.50;
                        self.deal_damage(u, e, 0.90, dp);
                    }
                    self._check_yunqi_bond(u);
                }
            }
            HeroId::TaiShiCi if self.u(u).taishici_extra_turn != self.turn => {
                if self.rng.random() < (0.30 + p_mod).max(0.05) {
                    self.um(u).taishici_extra_turn = self.turn;
                    for _ in 0..3 {
                        if self.u(u).alive() && !self.enemies(u).is_empty() {
                            self._do_single_normal_attack(u, None, false);
                        }
                    }
                }
            }
            HeroId::SunShangXiang => {
                if self.rng.random() < (0.25 + p_mod).max(0.05) {
                    let es_now = self.enemies(u);
                    let e1 = self.rng.choose(es_now.as_slice());
                    let bonus_m = sk == 1 && self.u(e1).gender == Gender::M;
                    let mult = if bonus_m { 1.80 } else { 1.0 };
                    if bonus_m {
                        self.um(u).add_temp(BuffKind::PhysCrit, 0.10, 1);
                    }
                    let steal_a = self.u(e1).atk() * 0.08 * mult;
                    let steal_d = self.u(e1).defense() * 0.08 * mult;
                    {
                        let eu = self.um(e1);
                        eu.add_temp(BuffKind::AtkDebuff, steal_a, 1);
                        eu.add_temp(BuffKind::DefDebuff, steal_d, 1);
                    }
                    {
                        let uu = self.um(u);
                        uu.add_temp(BuffKind::AtkFlat, steal_a, 1);
                        uu.add_temp(BuffKind::DefFlat, steal_d, 1);
                    }
                    self.deal_damage(u, e1, 1.10, DmgParams::innate(DmgType::Phys));
                    let es2 = self.enemies(u);
                    let picked = self.pick_targets(u, es2, 1, true);
                    if !picked.is_empty() {
                        self.deal_damage(u, picked.items[0], 1.10, DmgParams::innate(DmgType::Phys));
                    }
                }
            }
            HeroId::ChengPu => {
                if self.rng.random() < (0.20 + p_mod).max(0.05) {
                    let es_now = self.enemies(u);
                    let picked = self.pick_targets(u, es_now, 1, true);
                    if !picked.is_empty() {
                        self.deal_damage(u, picked.items[0], 2.45, DmgParams::innate(DmgType::Phys));
                        self.apply_heal(u, u, 2.45, StatType::Def, false, 0.0);
                    }
                }
            }
            HeroId::ZhangLu => {
                if self.rng.random() < (0.20 + p_mod).max(0.05) {
                    self.um(u).heal_out_perm += 0.05;
                    let mut al_now = self.allies(u);
                    self.sort_pool_asc(&mut al_now, |x| x.hp_ratio());
                    for &a in al_now.as_slice().iter().take(2) {
                        self.apply_heal(u, a, 1.00, StatType::Int, false, 0.0);
                    }
                }
            }
            _ => {}
        }

        let mut pursuit_fired = false;
        let tlen = self.u(u).treasure_len as usize;
        let ts = self.u(u).treasures;
        for i in 0..tlen {
            let t = ts[i];
            let tdef = self.data.treasure(t);
            if tdef.ttype != TreasureType::Pursuit {
                continue;
            }
            let prob = (tdef.prob + p_mod).max(0.05);
            if (force_pursuit && !pursuit_fired) || self.rng.random() < prob {
                pursuit_fired = true;
                self._cast_pursuit_treasure(u, t);
            }
        }
    }

    #[inline]
    pub fn sort_pool_asc<F: Fn(&Unit) -> f64>(&self, pool: &mut Pool, f: F) {
        let n = pool.len;
        for i in 1..n {
            let key = pool.items[i];
            let kv = f(self.u(key));
            let mut j = i;
            while j > 0 && f(self.u(pool.items[j - 1])) > kv {
                pool.items[j] = pool.items[j - 1];
                j -= 1;
            }
            pool.items[j] = key;
        }
    }

    #[inline]
    pub fn sort_pool_desc<F: Fn(&Unit) -> f64>(&self, pool: &mut Pool, f: F) {
        let n = pool.len;
        for i in 1..n {
            let key = pool.items[i];
            let kv = f(self.u(key));
            let mut j = i;
            while j > 0 && f(self.u(pool.items[j - 1])) < kv {
                pool.items[j] = pool.items[j - 1];
                j -= 1;
            }
            pool.items[j] = key;
        }
    }

    pub fn end_turn(&mut self, turn: i8) {
        for side in 0..2 {
            let units = self.allies_by_side(side);
            if units.is_empty() {
                continue;
            }
            if turn == 4 && self.has_bond(side, BondId::QiSiHuiSheng) {
                if let Some(t) = self.max_by_key(units, |x| x.wounded) {
                    let fval = self.u(t).max_hp * 0.12;
                    self.apply_heal(units.items[0], t, 0.0, StatType::Int, false, fval);
                }
            }
            if turn <= 3 && self.has_bond(side, BondId::CaiKanXiangPei) {
                if let Some(&z) = units
                    .as_slice()
                    .iter()
                    .find(|&&a| self.is_bond_member(a, BondId::CaiKanXiangPei))
                {
                    let es = self.enemies(z);
                    if let Some(low) = self.min_by_key(es, |x| x.hp) {
                        self.deal_damage(z, low, 0.25, DmgParams::skill(DmgType::Int));
                    }
                }
            }

            let has_dengai_sk1 = units
                .as_slice()
                .iter()
                .any(|&a| self.u(a).hero == HeroId::DengAi && self.u(a).sk == 1);
            for &u in units.as_slice() {
                if !self.u(u).alive() {
                    continue;
                }
                let hero = self.u(u).hero;
                let sk = self.u(u).sk;
                if hero == HeroId::HuangZhong {
                    let gain = if !self.u(u).has_debuff() { 2 } else { 1 };
                    let uu = self.um(u);
                    if sk == 1 {
                        uu.hz_stacks += gain;
                        uu.phys_dmg_up_perm += 0.28 * (gain as f64);
                    } else {
                        let add = (4 - uu.hz_stacks).min(gain);
                        if add > 0 {
                            uu.hz_stacks += add;
                            uu.phys_dmg_up_perm += 0.10 * (add as f64);
                        }
                    }
                }
                if self.u(u).dengai_tuntian > 0 {
                    let dec = if has_dengai_sk1 { 3 } else { 2 };
                    let uu = self.um(u);
                    uu.dengai_tuntian = (uu.dengai_tuntian - dec).max(0);
                }
                if self.u(u).has_treasure(TreasureId::LianHuanMiCe) {
                    let es = self.enemies(u);
                    if !es.is_empty() {
                        let mut ef = Pool::new();
                        let mut eb = Pool::new();
                        for &e in es.as_slice() {
                            if self.u(e).pos == Pos::Front {
                                ef.push(e);
                            } else {
                                eb.push(e);
                            }
                        }
                        let t1 = self.rng.choose(if ef.is_empty() { es.as_slice() } else { ef.as_slice() });
                        let t2 = self.rng.choose(if eb.is_empty() { es.as_slice() } else { eb.as_slice() });
                        for tgt in [t1, t2] {
                            if self.u(tgt).alive() {
                                let r = 0.588 * if self.u(tgt).has_debuff() { 1.42 } else { 1.0 };
                                self.deal_damage(u, tgt, r, DmgParams::skill(DmgType::Int));
                            }
                        }
                    }
                }
                if hero == HeroId::CaoRen && sk == 1 {
                    let al = self.allies(u);
                    if !al.is_empty() {
                        let a = self.rng.choose(al.as_slice());
                        self.apply_heal(u, a, 0.75, StatType::Def, true, 0.0);
                    }
                }
                if hero == HeroId::LiuBei && sk == 1 && turn % 2 == 0 {
                    let al = self.allies(u);
                    let mut others = Pool::new();
                    for &a in al.as_slice() {
                        if a != u && self.u(a).has_debuff() {
                            others.push(a);
                        }
                    }
                    if !others.is_empty() {
                        let pick = self.rng.choose(others.as_slice());
                        self.um(pick).cleanse(1, false);
                    }
                }
                if hero == HeroId::SiMaYi && sk == 1 && turn == 5 && !self.enemies(u).is_empty() {
                    let mut cleared = 0usize;
                    for ts in 0..2 {
                        for xidx in 0..3 {
                            if self.teams[ts][xidx].alive() {
                                cleared += self.teams[ts][xidx].cleanse(10, false);
                            }
                        }
                    }
                    for _ in 0..cleared.min(14) {
                        let es = self.enemies(u);
                        if es.is_empty() {
                            break;
                        }
                        let e = self.rng.choose(es.as_slice());
                        let d = self.deal_damage(u, e, 0.50, DmgParams::innate(DmgType::Int));
                        if d > 0.0 {
                            self.apply_heal(u, u, 0.0, StatType::Int, false, d * 0.50);
                        }
                    }
                }
                if self.u(u).has_treasure(TreasureId::ZhenJunYin) && turn == 2 {
                    let al = self.allies(u);
                    for &a in al.as_slice() {
                        self.apply_heal(u, a, 1.10, StatType::Def, false, 0.0);
                    }
                }
                if self.u(u).has_treasure(TreasureId::BiYueChai) && self.u(u).gender == Gender::F {
                    self.apply_heal(u, u, 1.15, StatType::Highest, false, 0.0);
                }
            }
        }

        // 状态衰减
        for side in 0..2 {
            for idx in 0..3 {
                let u_ref = URef { side, idx };
                if !self.u(u_ref).alive() {
                    continue;
                }
                let mut trigger_xiuzheng: Option<usize> = None;
                let mut trigger_lusu: Option<usize> = None;
                {
                    let u = &mut self.teams[side][idx];
                    // temp_buffs decay
                    let mut w = 0usize;
                    for i in 0..u.temp_len {
                        if u.temp_buffs[i].turns > 1 {
                            u.temp_buffs[w] = u.temp_buffs[i];
                            u.temp_buffs[w].turns -= 1;
                            w += 1;
                        }
                    }
                    u.temp_len = w;

                    // dots decay
                    let mut dw = 0usize;
                    let dcnt = u.dot_count as usize;
                    for i in 0..dcnt {
                        let di = u.dot_order[i] as usize;
                        if u.dots[di].turns <= 1 {
                            u.dots[di] = unit::DotSlot::EMPTY;
                        } else {
                            u.dots[di].turns -= 1;
                            u.dot_order[dw] = di as u8;
                            dw += 1;
                        }
                    }
                    u.dot_count = dw as u8;

                    // ctrls decay
                    let mut cw = 0usize;
                    let ccnt = u.ctrl_count as usize;
                    for i in 0..ccnt {
                        let ci = u.ctrl_order[i] as usize;
                        if u.ctrls[ci] <= 1 {
                            u.ctrls[ci] = 0;
                        } else {
                            u.ctrls[ci] -= 1;
                            u.ctrl_order[cw] = ci as u8;
                            cw += 1;
                        }
                    }
                    u.ctrl_count = cw as u8;

                    if u.shield_turns > 0 {
                        u.shield_turns -= 1;
                        if u.shield_turns == 0 {
                            u.shield = 0.0;
                        }
                    }
                    if u.resist_turns > 0 {
                        u.resist_turns -= 1;
                        if u.resist_turns == 0 {
                            u.resist_stacks = 0;
                            u.resist_from_zhoutai = 0;
                        }
                    }
                    if u.xiuzheng_turns > 0 {
                        u.xiuzheng_turns -= 1;
                        if u.xiuzheng_turns == 0 && u.xiuzheng_nuke_src >= 0 {
                            trigger_xiuzheng = Some(u.xiuzheng_nuke_src as usize);
                            u.xiuzheng_nuke_src = -1;
                        }
                    }
                    if u.lusu_buff_turns > 0 {
                        u.lusu_buff_turns -= 1;
                        if u.lusu_buff_turns == 0 && u.lusu_src_idx >= 0 {
                            trigger_lusu = Some(u.lusu_src_idx as usize);
                            u.lusu_src_idx = -1;
                        }
                    }

                    macro_rules! dec {
                        ($($f:ident),*) => {
                            $( if u.$f > 0 { u.$f -= 1; } )*
                        };
                    }
                    dec!(
                        xuming_turns,
                        tenacity_turns,
                        calm_turns,
                        keji_turns,
                        wuxie_turns,
                        bihuo_turns,
                        no_aid_turns,
                        hard_heal_turns,
                        immune_turns,
                        must_hit_turns,
                        lock_target_turns,
                        lianhuan_turns,
                        mafei_turns,
                        xianzhen_turns,
                        wusheng_turns,
                        yaoshi_turns
                    );
                }

                if let Some(fz_idx) = trigger_xiuzheng {
                    let mut es = self.enemies(u_ref);
                    if !es.is_empty() {
                        let fz = URef { side, idx: fz_idx };
                        let bonus = if self.u(fz).alive() {
                            self.u(fz).intel() / 800.0
                        } else {
                            0.0
                        };
                        let dmg_t = if self.u(u_ref).atk() >= self.u(u_ref).intel() {
                            DmgType::Phys
                        } else {
                            DmgType::Int
                        };
                        self.sort_pool_asc(&mut es, |x| x.hp_ratio());
                        for &e in es.as_slice().iter().take(2) {
                            self.deal_damage(u_ref, e, 3.00 * (1.0 + bonus), DmgParams::skill(dmg_t));
                        }
                    }
                }
                if let Some(ls_idx) = trigger_lusu {
                    let ls = URef { side, idx: ls_idx };
                    if self.u(ls).alive() {
                        self.apply_heal(ls, u_ref, 1.20, StatType::Highest, false, 0.0);
                        self.apply_heal(ls, ls, 1.20, StatType::Highest, false, 0.0);
                    }
                }
            }
        }
    }

    pub fn run(&mut self) -> BattleResult {
        self.setup_battle();
        for t in 1..=MAX_TURNS {
            self.start_turn(t);
            if self.side_alive_count(0) == 0 || self.side_alive_count(1) == 0 {
                break;
            }
            let mut order_keys = [(URef { side: 0, idx: 0 }, 0.0f64, 0.0f64); 6];
            let mut olen = 0usize;
            for side in 0..2 {
                for idx in 0..3 {
                    let r = URef { side, idx };
                    if self.u(r).alive() {
                        let sp = self.u(r).spd();
                        let tie = self.rng.random();
                        order_keys[olen] = (r, sp, tie);
                        olen += 1;
                    }
                }
            }
            // Insertion sort descending by (spd, tie)
            for i in 1..olen {
                let cur = order_keys[i];
                let mut j = i;
                while j > 0
                    && (order_keys[j - 1].1 < cur.1
                        || (order_keys[j - 1].1 == cur.1 && order_keys[j - 1].2 < cur.2))
                {
                    order_keys[j] = order_keys[j - 1];
                    j -= 1;
                }
                order_keys[j] = cur;
            }
            let mut order = Pool::new();
            for i in 0..olen {
                order.push(order_keys[i].0);
            }

            self.run_normal_phase(order);
            if self.side_alive_count(0) == 0 || self.side_alive_count(1) == 0 {
                break;
            }
            self.run_active_phase(order);
            if self.side_alive_count(0) == 0 || self.side_alive_count(1) == 0 {
                break;
            }
            self.end_turn(t);
            if self.side_alive_count(0) == 0 || self.side_alive_count(1) == 0 {
                break;
            }
        }

        let hp0: f64 = self.teams[0].iter().map(|u| u.hp.max(0.0)).sum();
        let hp1: f64 = self.teams[1].iter().map(|u| u.hp.max(0.0)).sum();
        let max0: f64 = self.teams[0].iter().map(|u| u.max_hp).sum();
        let max1: f64 = self.teams[1].iter().map(|u| u.max_hp).sum();
        let res = if hp0 > 0.5 && hp1 <= 0.5 {
            1
        } else if hp1 > 0.5 && hp0 <= 0.5 {
            -1
        } else {
            0
        };
        BattleResult {
            res,
            hp0_pct: hp0 / max0,
            hp1_pct: hp1 / max1,
            lost0: max0 - hp0,
            lost1: max1 - hp1,
            turns: self.turn,
        }
    }
}

pub fn simulate_matchup(
    data: &GameData,
    team0: &[UnitSpec; 3],
    team1: &[UnitSpec; 3],
    n: usize,
    seed: u64,
) -> MatchupResult {
    let mut rng = FastRng::seed_from_u64(seed);
    let mut wins = 0usize;
    let mut draws = 0usize;
    let mut losses = 0usize;
    let mut hp0_sum = 0.0;
    let mut hp1_sum = 0.0;
    let mut lost0_sum = 0.0;
    let mut lost1_sum = 0.0;
    for _ in 0..n {
        let r = BattleSim::new(data, team0, team1, &mut rng).run();
        match r.res {
            1 => wins += 1,
            -1 => losses += 1,
            _ => draws += 1,
        }
        hp0_sum += r.hp0_pct;
        hp1_sum += r.hp1_pct;
        lost0_sum += r.lost0;
        lost1_sum += r.lost1;
    }
    let nf = n as f64;
    let win_rate = (wins as f64) / nf;
    let draw_rate = (draws as f64) / nf;
    let loss_rate = (losses as f64) / nf;
    let hp_diff = (hp0_sum - hp1_sum) / nf;
    let score = win_rate + draw_rate * (0.5 + hp_diff).clamp(0.2, 0.8);
    let exchange = lost1_sum / lost0_sum.max(1.0);
    MatchupResult {
        win: win_rate,
        draw: draw_rate,
        loss: loss_rate,
        score,
        hp0: hp0_sum / nf,
        hp1: hp1_sum / nf,
        exchange,
    }
}
