//! 统一战斗效果入口（纯机制内核）：增益通知、非控制负面、重伤、DOT、控制、负面触发钩子、治疗。
//! 所有武将/宝物/缘分特判均通过生命周期钩子分发至 `heroes/`、`treasures/`、`bonds.rs`。

use super::{BattleSim, URef};
use crate::ids::{BuffKind, CtrlType, DotType, StatType};

impl<'a> BattleSim<'a> {
    #[inline]
    pub fn notify_buff_gained(&mut self, target: URef) {
        self._treasure_on_buff_gained(target);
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
        turns = self.ad(turns);
        self._hero_on_apply_debuff_duration(src, tgt, &mut turns);
        self.um(tgt).add_temp(kind, val, turns);
        self._on_debuff_applied(src, tgt, false);
    }

    pub fn apply_hard_heal(&mut self, src: URef, tgt: URef, mut turns: i8) {
        if !self.u(tgt).alive() || self.u(tgt).wuxie_turns > 0 {
            return;
        }
        turns = self.ad(turns);
        self._hero_on_apply_debuff_duration(src, tgt, &mut turns);
        let tu = self.um(tgt);
        tu.hard_heal_turns = tu.hard_heal_turns.max(turns);
        self._on_debuff_applied(src, tgt, false);
    }

    pub fn apply_dot(&mut self, src: URef, tgt: URef, dot: DotType, mut turns: i8) {
        if !self.u(tgt).alive() || self.u(tgt).wuxie_turns > 0 {
            return;
        }
        if self.u(tgt).immune_turns > 0 && self.rng.random() < 0.35 {
            return;
        }
        if self.in_active_phase || self.u(tgt).dot_ticked_turn == self.turn {
            turns += 1;
        }
        self._hero_on_apply_debuff_duration(src, tgt, &mut turns);
        let old_t = self.u(tgt).dots[dot as usize].turns;
        let new_t = old_t.max(turns);
        self.um(tgt)
            .set_dot(dot, new_t, src.side as u8, src.idx as u8);
        self._on_debuff_applied(src, tgt, true);
    }

    pub fn apply_ctrl(&mut self, src: URef, tgt: URef, ctrl: CtrlType, mut turns: i8) {
        if !self.u(tgt).alive() || self.u(tgt).calm_turns > 0 || self.u(tgt).wuxie_turns > 0 {
            return;
        }
        if self.u(tgt).immune_turns > 0 && self.rng.random() < 0.35 {
            return;
        }
        if self.in_active_phase
            && (ctrl == CtrlType::QieZhan
                || ctrl == CtrlType::TiaoXin
                || self.u(tgt).acted_active_turn == self.turn)
        {
            turns += 1;
        }
        self.um(tgt).set_ctrl(ctrl, turns);
        if ctrl == CtrlType::TiaoXin {
            self.um(tgt).provoke_src = src.idx as i8;
        }
        self._bond_on_ctrl_applied(src, tgt);
        self._on_debuff_applied(src, tgt, false);
    }

    pub fn _on_debuff_applied(&mut self, src: URef, tgt: URef, is_dot: bool) {
        self._hero_on_debuff_applied_all();
        self._treasure_on_debuff_applied(src, tgt);
        if is_dot && src.side != tgt.side {
            self._hero_on_dot_applied(src);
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
        self._hero_heal_rate_bonus(src, tgt, &mut rate);
        let su = self.u(src);
        let heal_out = 1.0 + su.heal_out_perm + su.get_temp(BuffKind::HealOut)
            - su.get_temp(BuffKind::HealOutDebuff);
        let tu = self.u(tgt);
        let mut heal_in = 1.0 + tu.heal_in_perm + tu.get_temp(BuffKind::HealIn)
            - tu.get_temp(BuffKind::HealInDebuff);
        if tu.hard_heal_turns > 0 {
            heal_in -= 0.50;
        }
        let heal_mult = heal_out.max(0.10) * heal_in.max(0.10);

        let raw = if fixed_val > 0.0 {
            fixed_val * heal_mult
        } else {
            let troop_base = su.hp.max(400.0).powf(0.15) * 90.0;
            let stat_scale = super::stat_scale(s);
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

        self._hero_after_heal(src, tgt);
        self._treasure_after_heal(src);
        actual
    }
}
