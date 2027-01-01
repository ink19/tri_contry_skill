//! 战斗回合阶段流程（纯内核）：备战初始化、回合初、陷阵追击、普攻阶段、主动阶段、回合末、主循环。
//! 所有武将/宝物/缘分特判均通过生命周期钩子分发至 `heroes/`、`treasures/`、`bonds.rs`。

use super::{check_faction_bonus, unit, BattleResult, BattleSim, DmgParams, Pool, URef, MAX_TURNS};
use crate::ids::{BuffKind, CtrlType, DmgType, DotType, LianhuanMode, Pos, TreasureType, Troop};

impl<'a> BattleSim<'a> {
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
                    self._hero_on_faction_bridge(side, bidx);
                }
            }

            // Active bonds (data-driven from self.data.bonds)
            let team_heroes = [
                self.teams[side][0].hero,
                self.teams[side][1].hero,
                self.teams[side][2].hero,
            ];
            let mut active_bonds = [None; 16];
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
                        active_bonds[active_cnt] = Some((b.id, mask));
                        active_cnt += 1;
                    }
                }
            }
            for i in 0..active_cnt {
                if let Some((bid, mask)) = active_bonds[i] {
                    self._apply_bond_prebattle(side, bid, mask);
                }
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
            self._bond_setup_battle(side);
            for idx in 0..3 {
                let u = URef { side, idx };
                self._treasure_setup_battle(u, opp_side);
                self._hero_setup_battle(u, side, opp_side);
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
            self._bond_start_turn(side, units, turn);

            for &u in units.as_slice() {
                {
                    let uu = self.um(u);
                    uu.hurt_this_turn = false;
                    uu.xianzhen_hits_turn = 0;
                }
                self._hero_reset_turn_state(u);
                self._hero_start_turn(u, units, turn);
                self._treasure_start_turn(u, units, turn);
                self._hero_start_turn_delayed_state(u, units);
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
                self.apply_nonctrl_debuff(u, e, BuffKind::DmgUpDebuff, 0.08, 2);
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
                        // 张宝【黑风妖术】仅加成自身施加的 DOT（实机战报中张宝在队时李儒中毒/双刃狂剑智伤 = 1.0833 == 0.65/0.60）
                        let rate = 0.65 * self._hero_dot_tick_rate_mult(src_u);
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
                    let cur_turn = self.turn;
                    self.um(u).dot_ticked_turn = cur_turn;
                    if !self.u(u).alive() {
                        continue;
                    }
                    self._hero_on_normal_phase_start(u);
                }

                if self.turn == 1 && atk_round == 1 {
                    if self.u(u).troop == Troop::Dun {
                        let uu = self.um(u);
                        uu.shield += uu.max_hp * 0.02;
                        uu.shield_turns = uu.shield_turns.max(2);
                    }
                    self._try_xianzhen_strike(u);
                    self._hero_on_first_turn_normal(u);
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
                if atk_round == 1 {
                    self._treasure_before_action_cleanse(u);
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
                                self._treasure_on_charge_success(u, t_c);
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
                if self.u(u).lianhuan_turns > 0
                    && self.u(u).lianhuan_mode == LianhuanMode::Suppress
                {
                    combo_p -= 0.50;
                }
                self._hero_combo_override(u, &mut combo_p);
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
        self.in_active_phase = true;
        self._run_active_phase_body(order);
        self.in_active_phase = false;
    }

    fn _run_active_phase_body(&mut self, order: Pool) {
        for &u in order.as_slice() {
            if !self.u(u).alive() || self.enemies(u).is_empty() {
                continue;
            }
            let cur_turn = self.turn;
            self.um(u).acted_active_turn = cur_turn;
            if self.u(u).has_ctrl(CtrlType::ZhenShe) {
                continue;
            }
            self._treasure_before_action_cleanse(u);
            self._hero_on_active_phase_allies(u);
            self._hero_on_active_phase_pre(u);
            self._treasure_on_active_phase_pre(u);
            self._try_xianzhen_strike(u);

            if !self.u(u).has_ctrl(CtrlType::ShiCe)
                && !self.u(u).has_ctrl(CtrlType::ZhenShe)
                && self.u(u).alive()
            {
                self._do_active_phase(u);
            }

            if self.u(u).alive() {
                self._hero_on_active_phase_post_all(u);
                self._treasure_on_active_phase_post(u);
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
        self._hero_before_normal_attack_allies(u);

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
                self._treasure_on_enemy_normal_attack_counter(u, tgt);
            }
        }

        let dodged = self._check_dodge(u, tgt);
        if !dodged {
            let flat_b = self._hero_normal_attack_flat_bonus(u);
            let rate = 0.40 + self.u(u).atk_coeff_bonus;
            let dmg = self.deal_damage(u, tgt, rate, DmgParams::normal(flat_b));

            if dmg > 0.0 && self.u(tgt).alive() {
                self._hero_on_normal_hit_tgt(u, tgt);
                self._treasure_on_normal_hit_tgt(tgt);
            }

            let mut others = Pool::new();
            for &e in self.enemies(u).as_slice() {
                if e != tgt {
                    others.push(e);
                }
            }
            self._hero_on_normal_after_src(u, tgt, others, dmg);
            self._treasure_on_normal_after_src(u, others, dmg);
        }

        if !self.u(u).alive() || self.enemies(u).is_empty() {
            return;
        }

        let p_mod = self.u(u).pursuit_prob_perm + self.u(u).get_temp(BuffKind::PursuitProb);
        self._hero_pursuit_innate(u, p_mod, force_pursuit);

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

    pub fn end_turn(&mut self, turn: i8) {
        for side in 0..2 {
            let units = self.allies_by_side(side);
            if units.is_empty() {
                continue;
            }
            self._bond_end_turn(side, units, turn);
            let has_dengai_sk1 = self._hero_has_dengai_sk1(units);
            for &u in units.as_slice() {
                if !self.u(u).alive() {
                    continue;
                }
                self._hero_end_turn(u, turn);
                self._hero_end_turn_tuntian_decay(u, has_dengai_sk1);
                self._treasure_end_turn(u, turn);
            }
        }

        // 状态衰减
        for side in 0..2 {
            for idx in 0..3 {
                let u_ref = URef { side, idx };
                if !self.u(u_ref).alive() {
                    continue;
                }
                let (trigger_xiuzheng, trigger_lusu);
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
                            BattleSim::_hero_clear_resist_state(u);
                        }
                    }
                    let delayed = BattleSim::_hero_end_turn_delayed_decay(u);
                    trigger_xiuzheng = delayed.0;
                    trigger_lusu = delayed.1;
                    BattleSim::_treasure_end_turn_unit_decay(u);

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
                        xianzhen_turns,
                        wusheng_turns,
                        yaoshi_turns
                    );
                }

                self._hero_end_turn_delayed_fire(side, u_ref, trigger_xiuzheng, trigger_lusu);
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
