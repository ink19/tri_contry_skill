//! 伤害结算链（纯机制内核）：闪避、抵御、基础伤害公式、双曲线免伤、暴击、护盾吸收、反刃/反计、血线与阵亡流程。
//! 不包含任何 `HeroId::` / `TreasureId::` / `BondId::` 分支，也不直接读写具体武将/宝物专属状态字段。

use super::{troop_counter, BattleSim, DmgParams, URef};
use crate::ids::{BuffKind, CtrlType, DmgType, LianhuanMode, StatType, Troop};

impl<'a> BattleSim<'a> {
    #[inline]
    pub fn _trigger_dodge_effects(&mut self, _attacker: URef, defender: URef) {
        self._treasure_on_dodge(defender);
        self._bond_on_dodge(defender);
        self._hero_on_dodge(defender);
    }

    pub fn _check_dodge(&mut self, src: URef, tgt: URef) -> bool {
        if self.u(src).must_hit_turns > 0 {
            return false;
        }
        let mut dodge_p = self.u(tgt).dodge_perm + self.u(tgt).get_temp(BuffKind::Dodge);
        let src_has_dot = self.u(src).has_dot();
        dodge_p += self._hero_dodge_bonus(tgt, src_has_dot);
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
        if !self._hero_can_deal_damage(src, p.is_dot) {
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
            self._hero_on_resist_block(tgt);
            return 0.0;
        }

        // 基础伤害公式
        let troop_base = match p.dmg_type {
            DmgType::Phys => {
                let a_stat = if p.use_def_as_atk {
                    self.u(src).defense()
                } else {
                    self.u(src).atk()
                };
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
                dmg_up += su.phys_dmg_up_perm + su.get_temp(BuffKind::PhysDmgUp);
            }
            DmgType::Int => {
                let su = self.u(src);
                dmg_up += su.int_dmg_up_perm
                    + su.get_temp(BuffKind::IntDmgUp)
                    - su.get_temp(BuffKind::IntDmgUpDebuff);
            }
            DmgType::Special => {}
        }
        self._hero_dmg_state_mods_src(src, p, &mut dmg_up);
        if self.u(src).wusheng_turns > 0 {
            dmg_up += 0.10;
        }
        if p.is_skill && !p.is_dot {
            self._hero_on_skill_dmg_up_allies(src, p.dmg_type, &mut dmg_up);
        }

        let mut dmg_down = self.u(tgt).dmg_down_perm
            + self.u(tgt).get_temp(BuffKind::DmgDown)
            - self.u(tgt).get_temp(BuffKind::DmgDownDebuff);
        match p.dmg_type {
            DmgType::Phys => {
                let tu = self.u(tgt);
                dmg_down += tu.phys_dmg_down_perm + tu.get_temp(BuffKind::PhysDmgDown)
                    - tu.get_temp(BuffKind::PhysDmgDownDebuff);
            }
            DmgType::Int => {
                let tu = self.u(tgt);
                dmg_down += tu.int_dmg_down_perm + tu.get_temp(BuffKind::IntDmgDown);
                self._treasure_int_dmg_down_state_tgt(tgt, &mut dmg_down);
            }
            DmgType::Special => {}
        }
        if p.is_dot {
            dmg_down += self.u(tgt).dot_dmg_down_perm;
            // 实机战报 game_rules_doc 验证：第3回合无克己且带【妖蚀】的吕布/华佗，李儒中毒与双刃狂剑智伤比值仍为 1.0837/1.0827 == 0.65/0.60，【妖蚀】不额外提供 +25% DOT 易伤（仅减智/统 33.6）
        }
        if self.u(tgt).bihuo_turns > 0 {
            dmg_down += 0.35;
        }
        self._hero_dmg_state_mods_tgt(src, tgt, p, &mut dmg_down);
        if p.is_skill && p.dmg_type == DmgType::Int && !p.is_dot && src.side != tgt.side {
            self._hero_on_int_skill_dmg_down_allies(tgt.side, &mut dmg_down);
        }

        // 条件增/免伤钩子（严格保持原调用顺序）
        self._treasure_dmg_mods_a(src, tgt, p, &mut dmg_up);
        self._hero_dmg_mods_a(src, tgt, &mut dmg_up);
        self._bond_dmg_mods_a(src, tgt, &mut dmg_up, &mut dmg_down);
        self._hero_dmg_mods_b(src, tgt, &mut dmg_down);
        self._bond_dmg_mods_b(src, tgt, &mut dmg_up);
        if self.u(tgt).is_controlled() {
            self._hero_on_controlled_dmg_up(src.side, &mut dmg_up);
        }
        self._hero_dmg_mods_c(src, tgt, &mut dmg_up, &mut dmg_down);
        self._treasure_dmg_mods_b(tgt, p, &mut dmg_down);
        self._treasure_dmg_state_mods_tgt(tgt, p, &mut dmg_down);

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
                crit_p += su.phys_crit_perm + su.get_temp(BuffKind::PhysCrit);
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
        self._hero_crit_state_mods_src(src, p, &mut crit_p);
        self._hero_crit_mods(src, tgt, p, &mut crit_p, &mut crit_d);

        let mut crit_mult = 1.0;
        let mut did_crit = false;
        if self.u(tgt).tenacity_turns <= 0 && self.rng.random() < crit_p.clamp(0.0, 1.0) {
            crit_mult = 1.0 + crit_d;
            did_crit = true;
        }
        if did_crit && !p.is_dot {
            self._hero_on_crit(src);
        }

        let mut raw_dmg =
            (troop_base * rate + p.flat_bonus) * tc_atk * tc_def * dmg_mod * crit_mult;
        self._hero_raw_dmg_mods(src, tgt, p, &mut raw_dmg);
        self._bond_taoyuan_share(src, tgt, p, &mut raw_dmg);

        let actual = self._apply_hp_loss(src, tgt, raw_dmg);
        self.um(src).dealt_dmg += actual;
        self.um(tgt).hurt_this_turn = true;

        // 【受伤】+25%独立追伤
        if actual > 0.0 && self.u(tgt).alive() && self.u(tgt).get_temp(BuffKind::Injured) > 0.0 {
            let extra_inj = self._apply_hp_loss(src, tgt, actual * 0.25);
            self.um(src).dealt_dmg += extra_inj;
        }

        if actual > 0.0 && self.u(tgt).alive() {
            self._hero_hit_state_heal_tgt(tgt, p);
        }

        // 【连环】35%传导
        if p.allow_lianhuan
            && actual > 0.0
            && self.u(tgt).lianhuan_turns > 0
            && self.u(tgt).lianhuan_mode == LianhuanMode::ShareDmg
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
            self._bond_after_skill_dmg(src, tgt);
            self._hero_after_skill_dmg_src(src, tgt);
        }

        // 招降/策反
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

        self._treasure_after_damage_src(src, p, actual);
        self._bond_after_damage(src, tgt, p, actual);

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
            self._hero_on_damaged(src, tgt, p);
            self._treasure_on_damaged(src, tgt, p, actual);
            self._check_hp_thresholds(tgt);
        }

        if p.allow_zhuge
            && p.is_skill
            && p.dmg_type == DmgType::Phys
            && !p.is_dot
            && self.u(src).alive()
            && src.side != tgt.side
        {
            self._hero_after_phys_skill_hit(src, tgt);
        }

        if p.allow_lvbu
            && self.u(src).alive()
            && self.u(tgt).alive()
            && p.dmg_type == DmgType::Phys
            && !p.is_innate
        {
            self._hero_after_phys_hit_src(src, tgt);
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
            self._hero_on_team_hp_loss(tgt.side, stacks);
        }

        if self.u(tgt).hp <= 0.5 {
            if self.u(tgt).xuming_turns > 0 {
                self.um(tgt).hp = 1.0;
            } else if !self._hero_prevent_death(tgt) {
                self._bond_prevent_death(tgt);
            }
        }
        actual
    }

    #[inline]
    pub fn _check_hp_thresholds(&mut self, u: URef) {
        let r = self.u(u).hp_ratio();
        self._hero_hp_threshold(u, r);
        self._treasure_hp_threshold(u, r);
    }

    #[inline]
    pub fn _on_unit_killed(&mut self, killer: URef, victim: URef) {
        self._bond_on_kill(killer);
        self._hero_on_ally_killed(victim);
        self._hero_on_any_killed(victim);
    }
}
