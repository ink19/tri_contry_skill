//! 主动阶段与自带主动战法调度（纯调度内核）：准备释放、发动率判定、通用物/智打击封装。
//! 所有武将/宝物发动条件与效果均通过钩子分发至 `heroes/` 与 `treasures/`。

use super::{BattleSim, DmgParams, URef};
use crate::ids::{BuffKind, DmgType, LianhuanMode, TreasureType};

impl<'a> BattleSim<'a> {
    pub fn _do_active_phase(&mut self, u: URef) {
        let mut ap = self.u(u).active_prob_perm
            + self.u(u).get_temp(BuffKind::ActiveProb)
            + self._treasure_consume_active_prob_bonus(u)
            + self._hero_consume_active_prob_bonus(u);
        if self.u(u).lianhuan_turns > 0 && self.u(u).lianhuan_mode == LianhuanMode::Suppress {
            ap -= 0.25;
        }
        let has_taiqing = self._treasure_has_taiqing(u);
        let has_jinfan = self._treasure_has_jinfan(u);

        self._try_innate_active(u, ap, has_taiqing);

        let tlen = self.u(u).treasure_len as usize;
        let ts = self.u(u).treasures;
        for slot in 0..tlen {
            let t = ts[slot];
            let tdef = self.data.treasure(t);
            if tdef.ttype != TreasureType::Active {
                continue;
            }
            let needs_prep = has_jinfan || self._treasure_is_prep(t);
            if self.u(u).prep_t[slot] > 0 {
                self.um(u).prep_t[slot] -= 1;
                if self.u(u).prep_t[slot] <= 0 {
                    self._exec_active_treasure(u, t, has_jinfan);
                    self._on_active_treasure_cast(u);
                    self._on_prep_released(u, has_taiqing);
                }
                continue;
            }
            let prob = tdef.prob + ap + if needs_prep && has_taiqing { 0.10 } else { 0.0 };
            if self.rng.random() < prob.clamp(0.05, 0.98) {
                if needs_prep {
                    self.um(u).prep_t[slot] = 1;
                } else {
                    self._exec_active_treasure(u, t, false);
                    self._on_active_treasure_cast(u);
                }
            }
        }
    }

    #[inline]
    pub fn _on_prep_released(&mut self, u: URef, has_taiqing: bool) {
        self._treasure_on_prep_released(u, has_taiqing);
    }

    pub fn _try_innate_active(&mut self, u: URef, ap: f64, has_taiqing: bool) {
        if self.u(u).prep_innate > 0 {
            self.um(u).prep_innate -= 1;
            if self.u(u).prep_innate <= 0 {
                self._cast_innate_active(u);
                self._on_prep_released(u, has_taiqing);
            }
            return;
        }
        let Some((base_p, needs_prep)) = self._hero_innate_active_spec(u) else {
            return;
        };
        let prob = base_p
            + ap
            + self.u(u).innate_prob_perm
            + self.u(u).get_temp(BuffKind::InnateProb)
            + if needs_prep && has_taiqing { 0.10 } else { 0.0 };
        if self.rng.random() < prob.clamp(0.05, 0.98) {
            if needs_prep {
                self.um(u).prep_innate = 1;
            } else {
                self._cast_innate_active(u);
            }
        }
    }

    pub(super) fn phys_hit_t(
        &mut self,
        u: URef,
        tgt: URef,
        rate: f64,
        extra_dmg_up: f64,
        gj_bonus: f64,
        from_jinfan: bool,
    ) -> f64 {
        let mut dp = DmgParams::skill(DmgType::Phys);
        dp.extra_dmg_up = extra_dmg_up + gj_bonus + if from_jinfan { 0.36 } else { 0.0 };
        let d = self.deal_damage(u, tgt, rate, dp);
        if from_jinfan && d > 0.0 {
            let es_now = self.enemies(u);
            for &o in es_now.as_slice() {
                if o != tgt {
                    let mut sp = DmgParams::skill(DmgType::Phys);
                    sp.extra_dmg_up = gj_bonus;
                    self.deal_damage(u, o, rate * 0.36, sp);
                }
            }
        }
        d
    }

    #[inline]
    pub(super) fn int_hit_t(
        &mut self,
        u: URef,
        tgt: URef,
        rate: f64,
        extra_dmg_up: f64,
        gj_bonus: f64,
    ) -> f64 {
        let mut dp = DmgParams::skill(DmgType::Int);
        dp.extra_dmg_up = extra_dmg_up + gj_bonus;
        self.deal_damage(u, tgt, rate, dp)
    }
}
