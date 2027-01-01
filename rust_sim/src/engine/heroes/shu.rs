//! 蜀国武将：每位武将一个零大小结构体 + `impl HeroBehavior`，全部技能与被动钩子集中在一处。

use super::behavior::HeroBehavior;
use crate::engine::{BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::{BuffKind, CtrlType, DmgType, DotType, Faction, LianhuanMode, Pos, Quality, StatType};

/// 【关羽】自带:忠义愤 (sk1=一骑当千, sk2=单刀赴会)
pub struct GuanYu;
impl HeroBehavior for GuanYu {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, true))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 一骑当千 */ {
            sim.um(u).phys_dmg_up_perm += 0.12;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let dur2 = sim.ad(2);
        sim.um(u).wusheng_turns = dur2;
        for &e in es.as_slice() {
            sim.deal_damage(u, e, 3.20, DmgParams::innate(DmgType::Phys));
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        let sk = sim.u(u).sk;
        if sk == 1 /* 一骑当千 */ && turn == 2 {
            let es = sim.enemies(u);
            for &e in es.as_slice() {
                sim.apply_dot(u, e, DotType::NiShui, 3);
            }
        } else if sk == 2 /* 单刀赴会 */ && turn >= 2 && !sim.u(u).has_debuff() {
            let uu = sim.um(u);
            uu.add_temp(BuffKind::DmgUp, 0.27, 1);
            uu.add_temp(BuffKind::ActiveProb, 0.15, 1);
        }
    }
}

/// 【刘备】自带:蜀主剑 (sk1=携民渡江, sk2=以德服人)
pub struct LiuBei;
impl HeroBehavior for LiuBei {
    fn faction_bridge_2(
        u: &Unit,
        _units: &[Unit; 3],
        counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        if u.sk == 2 /* 以德服人 */
            && counts[Faction::Shu as usize] >= 2
            && counts[Faction::Qun as usize] == 1
        {
            return Some((0.10, None));
        }
        None
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        if sk == 1 /* 携民渡江 */ {
            sim.um(u).heal_out_perm += 0.12;
        } else if sk == 2 /* 以德服人 */ {
            for a in &mut sim.teams[side] {
                a.reflect_phys_perm += 0.06;
            }
        }
    }

    fn on_active_phase_ally(sim: &mut BattleSim, lb: URef, u: URef) {
        let al_now = sim.allies(u);
        let most_w = sim.max_by_key(al_now, |x| x.wounded);
        sim.apply_heal(lb, u, 0.60, StatType::Highest, false, 0.0);
        if most_w == Some(u) {
            sim.apply_heal(lb, u, 0.70, StatType::Highest, false, 0.0);
        } else if sim.rng.random() < 0.75 {
            sim.um(u).cleanse(1, false);
        }
    }

    fn on_end_turn(sim: &mut BattleSim, u: URef, turn: i8) {
        if sim.u(u).sk == 1 /* 携民渡江 */ && turn % 2 == 0 {
            let al = sim.allies(u);
            let mut others = Pool::new();
            for &a in al.as_slice() {
                if a != u && sim.u(a).has_debuff() {
                    others.push(a);
                }
            }
            if !others.is_empty() {
                let pick = sim.rng.choose(others.as_slice());
                sim.um(pick).cleanse(1, false);
            }
        }
    }
}

/// 【诸葛亮】自带:卧龙铛 (sk1=奇门遁甲, sk2=观星知命)
pub struct ZhuGeLiang;
impl HeroBehavior for ZhuGeLiang {
    fn faction_bonus_3(units: &[Unit; 3], counts: &[u8; 4]) -> Option<(f64, Option<usize>)> {
        for u in units {
            if u.hero == crate::ids::HeroId::ZhuGeLiang
                && u.sk == 1 /* 奇门遁甲 */
                && counts[Faction::Wei as usize] == 1
                && counts[Faction::Qun as usize] == 1
                && counts[Faction::Shu as usize] == 1
            {
                return Some((0.10, None));
            }
        }
        None
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        if sk == 1 /* 奇门遁甲 */ {
            for a in &mut sim.teams[side] {
                a.base_int *= 1.04;
            }
        } else if sk == 2 /* 观星知命 */ {
            let add = sim.u(u).intel() * 0.33;
            sim.um(u).perm_def += add;
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        if sim.u(u).sk == 2 /* 观星知命 */ && turn == 3 {
            let uu = sim.um(u);
            uu.xuming_turns = uu.xuming_turns.max(2);
        }
    }

    #[inline]
    fn on_int_skill_dmg_down_ally(a: &Unit, dmg_down: &mut f64) {
        // 卧龙铛：智力技能免伤（v4.3 校准斜率 /730）
        *dmg_down += 0.16 * (1.0 + a.intel() / 730.0);
    }

    #[inline]
    fn on_after_phys_skill_ally(sim: &mut BattleSim, a: URef, src: URef) {
        // 卧龙铛：受敌方武力技能伤害时 50% 几率智力反击 120%
        if sim.rng.random() < 0.50 {
            let mut dp = DmgParams::innate(DmgType::Int);
            dp.allow_zhuge = false;
            sim.deal_damage(a, src, 1.20, dp);
        }
    }
}

/// 【马超】自带:玉狮银盔 (sk1=铁骑突袭, sk2=血战八方)
pub struct MaChao;
impl HeroBehavior for MaChao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).atk_coeff_bonus += 0.20;
    }

    #[inline]
    fn normal_attack_flat_bonus(sim: &BattleSim, u: URef) -> f64 {
        if sim.u(u).sk == 1 /* 铁骑突袭 */ {
            let al_now = sim.allies(u);
            if let Some(top_i) = sim.max_by_key(al_now, |x| x.intel()) {
                return 50.0 * (1.0 + sim.u(top_i).intel() / 200.0);
            }
        }
        0.0
    }

    fn on_normal_after_src(sim: &mut BattleSim, u: URef, tgt: URef, others: Pool, dmg: f64) {
        if !others.is_empty() && dmg > 0.0 {
            let first_o = sim.rng.choose(others.as_slice());
            sim._apply_hp_loss(u, first_o, dmg * 0.55);
            let mut cat_mask = 0u8; // bit0=dot, bit1=spd_debuff, bit2=ctrl, bit3=abnormal, bit4=stat_debuff
            for ts in 0..2 {
                for xidx in 0..3 {
                    let x = &sim.teams[ts][xidx];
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
                for &e in sim.enemies(u).as_slice() {
                    if e != tgt {
                        o_alive.push(e);
                    }
                }
                if o_alive.is_empty() {
                    break;
                }
                let pick = sim.rng.choose(o_alive.as_slice());
                sim._apply_hp_loss(u, pick, dmg * 0.30);
            }
        }
    }

    fn on_raw_dmg_mods_src(
        sim: &mut BattleSim,
        src: URef,
        _tgt: URef,
        p: DmgParams,
        raw_dmg: &mut f64,
    ) {
        if sim.u(src).sk == 2 /* 血战八方 */ && matches!(p.dmg_type, DmgType::Phys | DmgType::Special)
        {
            let conv = *raw_dmg * 0.15;
            *raw_dmg *= 0.85;
            let al = sim.allies(src);
            if let Some(best_w) = sim.max_by_key(al, |x| x.wounded) {
                sim.apply_heal(src, best_w, 0.0, StatType::Int, false, conv * 5.0 * 0.45);
            }
        }
    }
}

/// 【庞统】自带:昭烈袍 (sk1=雏凤清声, sk2=西川三计)
pub struct PangTong;
impl HeroBehavior for PangTong {
    #[inline]
    fn innate_active_spec(sim: &BattleSim, u: URef) -> Option<(f64, bool)> {
        Some((0.60, sim.u(u).sk == 2 /* 西川三计 */))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let sk = sim.u(u).sk;
        let dur1 = sim.ad(1);
        let mode = if sk == 1 /* 雏凤清声 */ {
            LianhuanMode::Suppress
        } else {
            LianhuanMode::ShareDmg
        };
        let deb = 0.18 * (1.0 + sim.u(u).intel() / 765.0);
        for &e in es.as_slice() {
            if sim.u(e).alive() && sim.u(e).wuxie_turns == 0 {
                let eu = sim.um(e);
                eu.lianhuan_turns = dur1;
                eu.lianhuan_mode = mode;
            }
            sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, deb, 1);
            if sk == 2 /* 西川三计 */ {
                sim.deal_damage(u, e, 2.40, DmgParams::innate(DmgType::Int));
            }
        }
    }
}

/// 【张飞】自带:吞山铠 (sk1=据水断桥, sk2=独退曹兵)
pub struct ZhangFei;
impl HeroBehavior for ZhangFei {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if sim.u(u).sk == 2 /* 独退曹兵 */ {
            let ts = sim.pick_targets(u, es, 1, true);
            if !ts.is_empty() {
                let t = ts.items[0];
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.armor_pierce = 0.60;
                sim.deal_damage(u, t, 4.55, dp);
                if sim.u(t).alive() {
                    sim.apply_dot(u, t, DotType::KuiTao, 1);
                }
            }
        } else {
            for &e in es.as_slice() {
                let had = sim.u(e).has_dot();
                sim.deal_damage(u, e, 0.65, DmgParams::innate(DmgType::Phys));
                if sim.u(e).alive() {
                    sim.apply_dot(u, e, DotType::KuiTao, 1);
                    if had {
                        sim.apply_nonctrl_debuff(u, e, BuffKind::AtkPctDebuff, 0.22, 1);
                        sim.apply_nonctrl_debuff(u, e, BuffKind::IntPctDebuff, 0.22, 1);
                    }
                }
            }
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        if sim.u(u).sk == 1 /* 据水断桥 */ && turn == 1 {
            let es = sim.enemies(u);
            if !es.is_empty() {
                let e = sim.rng.choose(es.as_slice());
                sim.apply_dot(u, e, DotType::KuiTao, 2);
                let dur = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
                if sim.u(u).atk() > sim.u(e).highest_stat() {
                    sim.apply_ctrl(u, e, CtrlType::ShiCe, dur);
                } else {
                    sim.apply_ctrl(u, e, CtrlType::QieZhan, dur);
                }
            }
        }
    }
}

/// 【法正】自带:蜀科 (sk1=睹事知机, sk2=奇画策算)
pub struct FaZheng;
impl HeroBehavior for FaZheng {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, true))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 2 /* 奇画策算 */ {
            sim.um(u).dmg_down_perm -= 0.06;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        let sk = sim.u(u).sk;
        let dur2 = sim.ad(2);
        let mut backs = Pool::new();
        let mut others = Pool::new();
        for &a in al.as_slice() {
            if a != u {
                others.push(a);
                if sim.u(a).pos == Pos::Back {
                    backs.push(a);
                }
            }
        }
        let pool = if backs.is_empty() { others } else { backs };
        if !pool.is_empty() {
            let partner_opt = if sk == 1 /* 睹事知机 */ {
                sim.max_by_key(pool, |x| x.atk())
            } else {
                Some(sim.rng.choose(pool.as_slice()))
            };
            if let Some(partner) = partner_opt {
                {
                    let pu = sim.um(partner);
                    pu.xiuzheng_turns = dur2;
                    pu.xiuzheng_nuke_src = u.idx as i8;
                }
                sim.notify_buff_gained(partner);
            }
        }
        sim.um(u).xiuzheng_turns = dur2;
        sim.notify_buff_gained(u);
    }

    #[inline]
    fn cleanses_on_xiuzheng(u: &Unit) -> bool {
        u.sk == 2 /* 奇画策算 */
    }
}

/// 【赵云】自带:明光铠 (sk1=龙胆银枪, sk2=枪出如龙)
pub struct ZhaoYun;
impl HeroBehavior for ZhaoYun {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 龙胆银枪 */ {
            sim.um(u).add_temp(BuffKind::Dodge, 0.15, 1);
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        for _ in 0..7 {
            let es_now = sim.enemies(u);
            if es_now.is_empty() {
                break;
            }
            let e = sim.rng.choose(es_now.as_slice());
            sim.um(u).yunlong_stacks = (sim.u(u).yunlong_stacks + 1).min(12);
            sim.deal_damage(u, e, 0.35, DmgParams::innate(DmgType::Phys));
        }
        sim._check_yunqi_bond(u);
    }

    #[inline]
    fn dmg_state_mods_src(u: &Unit, _p: DmgParams, dmg_up: &mut f64) {
        if u.yunlong_stacks > 0 {
            *dmg_up += (u.yunlong_stacks as f64) * 0.04;
        }
    }

    #[inline]
    fn stat_bonus_all(u: &Unit) -> f64 {
        if u.sk == 2 {
            (u.yunlong_stacks as f64) * 15.0
        } else {
            0.0
        }
    }

    fn on_hp_threshold(sim: &mut BattleSim, u: URef, r: f64) {
        if sim.u(u).sk == 1 /* 龙胆银枪 */ {
            let uu = sim.um(u);
            for &(th, bit, add) in &[(0.80, 1u8, 2i8), (0.60, 2u8, 2i8), (0.30, 4u8, 3i8)] {
                if r < th && (uu.yunlong_thresh_mask & bit) == 0 {
                    uu.yunlong_thresh_mask |= bit;
                    uu.yunlong_stacks = (uu.yunlong_stacks + add).min(12);
                }
            }
        }
    }
}

/// 【黄忠】自带:八宝麒麟弓 (sk1=摧峰登难, sk2=百步穿杨)
pub struct HuangZhong;
impl HeroBehavior for HuangZhong {
    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk != 1 /* 摧峰登难 */ && sim.u(u).hz_stacks >= 4 {
            let es = sim.enemies(u);
            let ts = sim.pick_targets(u, es, 2, false);
            for &e in ts.as_slice() {
                sim.deal_damage(u, e, 2.20, DmgParams::innate(DmgType::Phys));
                if sim.u(e).alive() && sim.rng.random() < 0.75 {
                    sim.apply_hard_heal(u, e, 1);
                }
            }
        }
    }

    fn on_end_turn(sim: &mut BattleSim, u: URef, _turn: i8) {
        let sk = sim.u(u).sk;
        let gain = if !sim.u(u).has_debuff() { 2 } else { 1 };
        let uu = sim.um(u);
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

    #[inline]
    fn on_dmg_mods_src_a(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64) {
        if sim.u(src).sk == 2 /* 百步穿杨 */ && sim.u(tgt).has_dot() {
            *dmg_up += 0.20;
        }
    }
}

/// 【黄月英】自带:天工簪 (sk1=冰心玉壶, sk2=机巧慧心)
pub struct HuangYueYing;
impl HeroBehavior for HuangYueYing {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        let mut fronts = Pool::new();
        let mut all_u = Pool::new();
        for aidx in 0..3 {
            let ar = URef { side, idx: aidx };
            all_u.push(ar);
            if sim.u(ar).pos == Pos::Front {
                fronts.push(ar);
            }
        }
        let t = if sk == 2 /* 机巧慧心 */ && sim.u(u).pos == Pos::Front {
            u
        } else {
            let fp = if fronts.is_empty() { all_u } else { fronts };
            sim.rng.choose(fp.as_slice())
        };
        let ui = sim.u(u).intel();
        let tu = sim.um(t);
        tu.perm_int += ui * 0.12;
        tu.perm_def += ui * 0.12;
        tu.add_temp(BuffKind::HyyMaleDr, 0.12 * (1.0 + ui / 500.0), 8);
        tu.add_temp(BuffKind::HyyTarget, 1.0, 8);
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, units: Pool, _turn: i8) {
        if sim.u(u).pos == Pos::Front {
            let sk = sim.u(u).sk;
            if sk == 1 /* 冰心玉壶 */ {
                let t = units
                    .as_slice()
                    .iter()
                    .copied()
                    .find(|&a| sim.u(a).get_temp(BuffKind::HyyTarget) > 0.0)
                    .unwrap_or(units.items[0]);
                sim.um(t).add_temp(BuffKind::AidChance, 0.25, 1);
            } else if sk == 2 /* 机巧慧心 */ {
                let uu = sim.um(u);
                uu.add_temp(BuffKind::AidChance, 0.25, 1);
                uu.add_temp(BuffKind::PhysDmgDown, 0.12, 1);
            }
        }
    }

    #[inline]
    fn on_hyy_target_post(sim: &mut BattleSim, a: URef, u: URef) {
        sim.apply_heal(a, u, 1.00, StatType::Int, false, 0.0);
    }
}

/// 【陈到】自带:白毦兜鍪 (sk1=因形用权, sk2=白毦先锋)
pub struct ChenDao;
impl HeroBehavior for ChenDao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        if sk == 1 /* 因形用权 */ {
            sim.um(u).heal_in_perm += 0.28;
        } else if sk == 2 /* 白毦先锋 */ {
            sim.um(u).reflect_phys_perm += 0.20;
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        sim.um(u).add_temp(BuffKind::AidChance, 0.35, 1);
    }

    fn on_damaged(sim: &mut BattleSim, _src: URef, tgt: URef, p: DmgParams) {
        if matches!(p.dmg_type, DmgType::Phys | DmgType::Int) && sim.rng.random() < 0.20 {
            sim.apply_heal(tgt, tgt, 0.44, StatType::Def, true, 0.0);
        }
    }
}

/// 【马云禄】自带:白狼绦 (sk1=红妆武弁, sk2=蛾眉不让)
pub struct MaYunLu;
impl HeroBehavior for MaYunLu {
    fn on_start_turn(sim: &mut BattleSim, u: URef, units: Pool, turn: i8) {
        if sim.u(u).sk == 1 /* 红妆武弁 */ && (turn == 3 || turn == 6) {
            if let Some(top_a) = sim.max_by_key(units, |x| x.atk()) {
                sim.um(top_a).add_temp(BuffKind::ExtraNormalAtks, 3.0, 1);
            }
        }
    }

    fn on_pursuit_innate(sim: &mut BattleSim, u: URef, p_mod: f64, force_pursuit: bool) {
        if force_pursuit || sim.rng.random() < (0.30 + p_mod).max(0.05) {
            let es_now = sim.enemies(u);
            let ts = sim.pick_targets(u, es_now, 2, false);
            for &e in ts.as_slice() {
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.extra_crit = 0.50;
                sim.deal_damage(u, e, 0.90, dp);
            }
            sim._check_yunqi_bond(u);
        }
    }

    #[inline]
    fn on_crit_mods(
        sim: &BattleSim,
        src: URef,
        tgt: URef,
        _p: DmgParams,
        _crit_p: &mut f64,
        crit_d: &mut f64,
    ) {
        if sim.u(src).sk == 2 /* 蛾眉不让 */ && sim.u(tgt).has_dot() {
            *crit_d += 0.46;
        }
    }
}

/// 【关银屏】自带:眉心坠 (sk1=剑胆琴心, sk2=将门武继)
pub struct GuanYinPing;
impl HeroBehavior for GuanYinPing {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.u(u).sk == 2 /* 将门武继 */ {
            for a in &mut sim.teams[side] {
                if a.is_guan() {
                    a.dmg_up_perm += 0.11;
                }
            }
        }
    }

    #[inline]
    fn consume_active_prob_bonus(u: &mut Unit) -> f64 {
        let v = u.gyp_next_prob;
        u.gyp_next_prob = 0.0;
        v
    }

    fn on_active_treasure_cast(sim: &mut BattleSim, u: URef) {
        if sim.u(u).gyp_used_turn != sim.turn {
            sim.um(u).gyp_used_turn = sim.turn;
            let sk = sim.u(u).sk;
            let es = sim.enemies(u);
            let ts = sim.pick_targets(u, es, 2, false);
            for &e in ts.as_slice() {
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.extra_dmg_up = if sk == 1 && sim.u(e).has_dot_type(DotType::KuiTao) {
                    0.55
                } else {
                    0.0
                };
                sim.deal_damage(u, e, 1.30, dp);
                if sim.u(e).has_dot() {
                    sim.um(u).gyp_next_prob = 0.15;
                }
            }
        }
    }
}

/// 【孟达】自带:环首剑 (sk1=) 蓝/升橙: 武力增伤+16%/72%
pub struct MengDa;
impl HeroBehavior for MengDa {
    fn on_normal_phase_start(sim: &mut BattleSim, u: URef) {
        if sim.side_alive_count(u.side) >= sim.side_alive_count(1 - u.side) {
            let v = if sim.u(u).quality == Quality::Orange {
                0.72
            } else {
                0.16
            };
            sim.um(u).add_temp(BuffKind::PhysDmgUp, v, 1);
        }
    }
}

/// 【关平】自带:关刀 (sk1=) 紫/升橙: 伤害率90%/190%, 降武40/84
pub struct GuanPing;
impl HeroBehavior for GuanPing {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.55, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (rate, atk_deb) = if is_org { (1.90, 84.0) } else { (0.90, 40.0) };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            let had = sim.u(e).has_debuff();
            sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Phys));
            if sim.u(e).alive() {
                sim.apply_nonctrl_debuff(u, e, BuffKind::AtkDebuff, atk_deb, 1);
                if had {
                    sim.apply_dot(u, e, DotType::KuiTao, 1);
                }
            }
        }
    }
}

/// 【马岱】自带:厚格剑 (sk1=) 紫/升橙: 概率40%/50%, 连击25%/35%, 抵御1/2层
pub struct MaDai;
impl HeroBehavior for MaDai {
    #[inline]
    fn innate_active_spec(sim: &BattleSim, u: URef) -> Option<(f64, bool)> {
        let prob = if sim.u(u).quality == Quality::Orange {
            0.50
        } else {
            0.40
        };
        Some((prob, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (combo, stacks) = if is_org { (0.35, 2) } else { (0.25, 1) };
        let al = sim.allies(u);
        let dur1 = sim.ad(1);
        for &a in al.as_slice() {
            {
                let au = sim.um(a);
                au.add_temp(BuffKind::Combo, combo, dur1);
                au.resist_stacks += stacks;
                au.resist_turns = au.resist_turns.max(dur1);
            }
            sim.notify_buff_gained(a);
        }
    }
}

/// 【张苞】自带:虎翼旗 (sk1=) 紫/升橙: 伤害率90%/190%, 降武40/84
pub struct ZhangBaoShu;
impl HeroBehavior for ZhangBaoShu {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.55, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (rate, atk_deb) = if is_org { (1.90, 84.0) } else { (0.90, 40.0) };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            let had = sim.u(e).has_dot();
            sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Phys));
            if sim.u(e).alive() {
                sim.apply_dot(u, e, DotType::KuiTao, 1);
                if had {
                    sim.apply_nonctrl_debuff(u, e, BuffKind::AtkDebuff, atk_deb, 1);
                }
            }
        }
    }
}

/// 【马良】自带:经纬卷 (sk1=) 紫/升橙: 免伤减少12%/18%(受智力), 智力伤害130%/390%
pub struct MaLiang;
impl HeroBehavior for MaLiang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (deb_base, rate) = if is_org { (0.18, 3.90) } else { (0.12, 1.30) };
        let es = sim.enemies(u);
        let e = sim.rng.choose(es.as_slice());
        let deb = deb_base * (1.0 + sim.u(u).intel() / 500.0);
        sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, deb, 2);
        sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Int));
    }
}

/// 【马谡】自带:空节剑 (sk1=) 紫/升橙: 恢复率80%/144%, 净化概率50%/90%
pub struct MaSu;
impl HeroBehavior for MaSu {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (heal_rate, cleanse_p) = if is_org { (1.44, 0.90) } else { (0.80, 0.50) };
        let al = sim.allies(u);
        let mut dst = [URef { side: 0, idx: 0 }; 2];
        let cnt = sim.rng.sample_copy(al.as_slice(), 2, &mut dst);
        for i in 0..cnt {
            sim.apply_heal(u, dst[i], heal_rate, StatType::Int, false, 0.0);
            if sim.rng.random() < cleanse_p {
                sim.um(dst[i]).cleanse(1, false);
            }
        }
    }
}
