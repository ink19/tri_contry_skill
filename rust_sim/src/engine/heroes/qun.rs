//! 群国武将：每位武将一个零大小结构体 + `impl HeroBehavior`，全部技能与被动钩子集中在一处。

use super::behavior::HeroBehavior;
use crate::engine::{stat_scale, BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::{
    BuffKind, CtrlType, DmgType, DotType, Faction, Gender, HeroId, Pos, Quality, StatType, Troop,
};

/// 【吕布】自带:红锦百花袍 (sk1=辕门射戟, sk2=虎牢神威)
pub struct LvBu;
impl HeroBehavior for LvBu {
    fn on_first_turn_normal(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 辕门射戟 */ {
            let es = sim.enemies(u);
            if !es.is_empty() {
                let mut backs = Pool::new();
                for &e in es.as_slice() {
                    if sim.u(e).pos == Pos::Back {
                        backs.push(e);
                    }
                }
                let bp = if backs.is_empty() { es } else { backs };
                let t = sim.rng.choose(bp.as_slice());
                {
                    let uu = sim.um(u);
                    uu.lock_target_idx = t.idx as i8;
                    uu.lock_target_turns = 1;
                }
                sim._do_single_normal_attack(u, Some(t), true);
            }
        }
    }

    #[inline]
    fn after_skill_dmg_src(sim: &mut BattleSim, src: URef, tgt: URef) {
        if sim.u(src).sk == 2 /* 虎牢神威 */ && (sim.u(src).huolao_hit_mask & (1u8 << tgt.idx)) == 0
        {
            let su = sim.um(src);
            su.huolao_hit_mask |= 1u8 << tgt.idx;
            su.add_temp(BuffKind::DmgUp, 0.17, 1);
        }
    }

    #[inline]
    fn reset_turn_state(u: &mut Unit) {
        u.huolao_hit_mask = 0;
    }

    #[inline]
    fn on_after_phys_hit_src(sim: &mut BattleSim, src: URef, tgt: URef) {
        if sim.rng.random() < 0.50 {
            let mult = 1.0 + ((sim.u(src).lvbu_stacks as f64) * 0.20).min(2.0);
            sim.um(src).lvbu_stacks = (sim.u(src).lvbu_stacks + 1).min(10);
            let mut dp = DmgParams::innate(DmgType::Phys);
            dp.allow_lvbu = false;
            sim.deal_damage(src, tgt, 0.44 * mult, dp);
        }
    }
}

/// 【袁绍】自带:思召剑 (sk1=布衣之雄, sk2=悍夫争命)
pub struct YuanShao;
impl HeroBehavior for YuanShao {
    fn faction_bonus_3(units: &[Unit; 3], _counts: &[u8; 4]) -> Option<(f64, Option<usize>)> {
        for u in units {
            if u.hero == HeroId::YuanShao && u.sk == 1 /* 布衣之雄 */ {
                return Some((0.08, None));
            }
        }
        None
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.u(u).sk == 1 /* 布衣之雄 */ {
            for a in &mut sim.teams[side] {
                a.lifesteal_phys_perm += 0.05;
                a.lifesteal_int_perm += 0.05;
            }
        }
    }

    fn setup_battle(sim: &mut BattleSim, u: URef, _side: usize, _opp_side: usize) {
        if sim.u(u).sk == 2 /* 悍夫争命 */ {
            let u_def = sim.u(u).defense();
            for ts in 0..2 {
                for xidx in 0..3 {
                    let xr = URef {
                        side: ts,
                        idx: xidx,
                    };
                    if sim.u(xr).intel() > u_def {
                        sim.apply_ctrl(u, xr, CtrlType::HunLuan, 2);
                    }
                }
            }
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        let uu = sim.um(u);
        uu.yuanshao_phys_ord = (uu.yuanshao_phys_ord + 2).min(6);
        uu.yuanshao_int_ord = (uu.yuanshao_int_ord + 2).min(6);
    }

    #[inline]
    fn on_skill_dmg_up_ally(
        sim: &mut BattleSim,
        a_ref: URef,
        dmg_type: DmgType,
        dmg_up: &mut f64,
    ) {
        if dmg_type == DmgType::Phys && sim.u(a_ref).yuanshao_phys_ord > 0 {
            let hs = sim.u(a_ref).highest_stat();
            sim.um(a_ref).yuanshao_phys_ord -= 1;
            *dmg_up += 0.20 * (1.0 + hs / 450.0);
        } else if dmg_type == DmgType::Int && sim.u(a_ref).yuanshao_int_ord > 0 {
            let hs = sim.u(a_ref).highest_stat();
            sim.um(a_ref).yuanshao_int_ord -= 1;
            *dmg_up += 0.20 * (1.0 + hs / 450.0);
        }
    }
}

/// 【华佗】自带:灵枢九针 (sk1=仁心博采, sk2=悬壶济世)
pub struct HuaTuo;
impl HeroBehavior for HuaTuo {
    fn faction_bridge_2(
        u: &Unit,
        units: &[Unit; 3],
        counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        if u.sk == 2 /* 悬壶济世 */ && counts[Faction::Qun as usize] >= 2 {
            let other = units.iter().find(|x| x.faction != Faction::Qun).map(|x| x.idx);
            return Some((0.10, other));
        }
        None
    }

    fn on_faction_bridge(team: &mut [Unit; 3], bridge_idx: usize) {
        if team.iter().any(|u| u.hero == HeroId::HuaTuo && u.sk == 2 /* 悬壶济世 */) {
            team[bridge_idx].dmg_down_perm += 0.05;
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, units: Pool, _turn: i8) {
        // 战报校准：统一 stat_scale(intel) = 0.5 + intel / 360.0
        if let Some(t) = sim.max_by_key(units, |x| x.wounded) {
            sim.apply_heal(u, t, 1.50, StatType::Int, false, 0.0);
            let intel = sim.u(u).intel();
            sim.um(t)
                .add_temp(BuffKind::DmgUp, 0.16 * stat_scale(intel), 2);
            if sim.rng.random() < 0.75 {
                let tu = sim.um(t);
                tu.calm_turns = tu.calm_turns.max(1);
                tu.clear_ctrls();
            }
            if sim.rng.random() < 0.75 {
                let tu = sim.um(t);
                tu.keji_turns = tu.keji_turns.max(1);
            }
            sim.notify_buff_gained(t);
        }
    }

    fn after_heal(sim: &mut BattleSim, src: URef, tgt: URef) {
        if sim.u(src).sk == 1 /* 仁心博采 */ && sim.rng.random() < 0.24 {
            let a = sim.u(tgt).atk();
            let i = sim.u(tgt).intel();
            let d = sim.u(tgt).defense();
            let dur2 = sim.ad(2);
            if a >= i && a >= d {
                sim.um(tgt).add_temp(BuffKind::AtkFlat, 18.0, dur2);
            } else if i >= d {
                sim.um(tgt).add_temp(BuffKind::IntFlat, 18.0, dur2);
            } else {
                sim.um(tgt).add_temp(BuffKind::DefFlat, 18.0, dur2);
            }
            sim.notify_buff_gained(tgt);
        }
    }
}

/// 【貂蝉】自带:惊鸿披帛 (sk1=玉碎朱砂, sk2=芳魂永烈)
pub struct DiaoChan;
impl HeroBehavior for DiaoChan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        if sk == 1 /* 玉碎朱砂 */ {
            let val = 0.12 * (1.0 + sim.u(u).intel() / 500.0);
            let u_pos = sim.u(u).pos;
            sim.um(u).dmg_down_perm += val;
            let mut males = Pool::new();
            for aidx in 0..3 {
                let ar = URef { side, idx: aidx };
                if ar != u && sim.u(ar).pos == u_pos && sim.u(ar).gender == Gender::M {
                    males.push(ar);
                }
            }
            if !males.is_empty() {
                let pick = sim.rng.choose(males.as_slice());
                sim.um(pick).dmg_down_perm += val;
            }
        } else if sk == 2 /* 芳魂永烈 */ {
            sim.um(u).heal_out_perm += 0.12;
            for ts in 0..2 {
                for x in &mut sim.teams[ts] {
                    x.heal_in_perm += 0.12;
                }
            }
        }
    }

    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        if sim.turn % 2 == 0 && !sim.enemies(u).is_empty() {
            let al = sim.allies(u);
            if let Some(low_i) = sim.min_by_key(al, |x| x.intel()) {
                sim.apply_heal(u, low_i, 3.80, StatType::Int, false, 0.0);
                let u_int = sim.u(u).intel();
                let dur1 = sim.ad(1);
                sim.um(low_i)
                    .add_temp(BuffKind::DmgDown, 0.33 * stat_scale(u_int), dur1);
                let es = sim.enemies(u);
                let mut males = Pool::new();
                for &e in es.as_slice() {
                    if sim.u(e).gender == Gender::M {
                        males.push(e);
                    }
                }
                if !males.is_empty() && sim.u(low_i).alive() {
                    let duel_e = sim.rng.choose(males.as_slice());
                    for _ in 0..4 {
                        if sim.u(low_i).alive() && sim.u(duel_e).alive() {
                            sim._do_single_normal_attack(low_i, Some(duel_e), false);
                        }
                        if sim.u(low_i).alive() && sim.u(duel_e).alive() {
                            sim._do_single_normal_attack(duel_e, Some(low_i), false);
                        }
                    }
                } else if sim.u(low_i).alive() {
                    for _ in 0..2 {
                        if sim.u(low_i).alive() && !sim.enemies(low_i).is_empty() {
                            sim._do_single_normal_attack(low_i, None, false);
                        }
                    }
                }
            }
        }
    }
}

/// 【公孙瓒】自带:破虏犁 (sk1=弓锐箭疾, sk2=威震边疆)
pub struct GongSunZan;
impl HeroBehavior for GongSunZan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        let uu = sim.um(u);
        uu.dodge_perm += 0.25;
        if sk == 1 /* 弓锐箭疾 */ && uu.troop == Troop::Gong {
            uu.dodge_perm += 0.10;
            uu.phys_crit_perm += 0.076;
        } else if sk == 2 /* 威震边疆 */ && uu.troop == Troop::Qi {
            uu.lifesteal_phys_perm += 0.12;
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        if sim.u(u).sk == 2 /* 威震边疆 */
            && sim.u(u).troop == Troop::Qi
            && sim.rng.random() < 0.50
        {
            sim.um(u).must_hit_turns = 1;
        }
    }

    #[inline]
    fn reset_turn_state(u: &mut Unit) {
        u.gongsun_dodge_cnt = 0;
    }

    fn on_dodge(sim: &mut BattleSim, defender: URef) {
        if sim.u(defender).gongsun_dodge_cnt < 3
            && !sim.u(defender).has_ctrl(CtrlType::QieZhan)
            && !sim.enemies(defender).is_empty()
        {
            sim.um(defender).gongsun_dodge_cnt += 1;
            sim._do_single_normal_attack(defender, None, false);
        }
    }
}

/// 【张角】自带:黄天法袍 (sk1=荧惑守心, sk2=沸反盈天)
pub struct ZhangJiao;
impl HeroBehavior for ZhangJiao {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let sk = sim.u(u).sk;
        for &e in es.as_slice() {
            let had = sim.u(e).has_dot_type(DotType::YaoShu);
            sim.deal_damage(u, e, 0.88, DmgParams::innate(DmgType::Int));
            if sim.u(e).alive() {
                if had {
                    let g_rate = 1.20 * if sk == 1 /* 荧惑守心 */ { 1.80 } else { 1.0 };
                    sim.deal_damage(u, e, g_rate, DmgParams::innate(DmgType::Int));
                } else if sk != 1 /* 荧惑守心 */ && sim.rng.random() < 0.65 {
                    sim.apply_dot(u, e, DotType::YaoShu, 2);
                }
            }
        }
    }

    #[inline]
    fn on_dmg_mods_src_c(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64) {
        if sim.u(src).sk == 2 /* 沸反盈天 */ && sim.u(tgt).has_dot_type(DotType::YaoShu) {
            *dmg_up += 0.30;
        }
    }
}

/// 【张宝】自带:太平幡 (sk1=驱雷役电, sk2=黑风妖术)
pub struct ZhangBaoQun;
impl HeroBehavior for ZhangBaoQun {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 驱雷役电 */ {
            let uu = sim.um(u);
            uu.perm_int += 13.0;
            uu.perm_def += 13.0;
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        if sim.u(u).sk == 1 /* 驱雷役电 */ && turn % 2 == 0 {
            let es = sim.enemies(u);
            if !es.is_empty() {
                let mut no_ys = Pool::new();
                for &e in es.as_slice() {
                    if !sim.u(e).has_dot_type(DotType::YaoShu) {
                        no_ys.push(e);
                    }
                }
                let pool = if no_ys.is_empty() { es } else { no_ys };
                let tgt = sim.rng.choose(pool.as_slice());
                sim.apply_dot(u, tgt, DotType::YaoShu, 1);
            }
        }
    }

    #[inline]
    fn dot_tick_rate_mult(u: &Unit) -> f64 {
        if u.sk == 2 /* 黑风妖术 */ { 2.20 } else { 1.0 }
    }

    #[inline]
    fn on_apply_debuff_duration(sim: &mut BattleSim, _src: URef, tgt: URef, turns: &mut i8) {
        *turns += 1;
        let t_now = *turns;
        let tu = sim.um(tgt);
        if tu.yaoshi_turns < t_now {
            tu.yaoshi_turns = t_now;
        }
    }

    #[inline]
    fn on_apply_special_debuff(sim: &mut BattleSim, tgt: URef, dur: i8) {
        let tu = sim.um(tgt);
        tu.yaoshi_turns = tu.yaoshi_turns.max(dur);
    }

    #[inline]
    fn can_deal_damage(_sim: &BattleSim, _src: URef, is_dot: bool) -> bool {
        is_dot
    }
}

/// 【张梁】自带:伏魔刀 (sk1=祈禳之术, sk2=集军成方)
pub struct ZhangLiang;
impl HeroBehavior for ZhangLiang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let dur1 = sim.ad(1);
        sim.um(u).wuxie_turns = sim.u(u).wuxie_turns.max(dur1);
        let cnt = es
            .as_slice()
            .iter()
            .filter(|&&e| sim.u(e).has_dot_type(DotType::YaoShu))
            .count()
            .max(1);
        sim.apply_heal(u, u, 1.00 * (cnt as f64), StatType::Def, false, 0.0);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
            sim.apply_nonctrl_debuff(u, e, BuffKind::AtkPctDebuff, 0.15, 1);
            sim.apply_nonctrl_debuff(u, e, BuffKind::IntPctDebuff, 0.15, 1);
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        if sim.u(u).sk == 1 /* 祈禳之术 */ {
            let mut cnt = 0;
            for ts in 0..2 {
                for xidx in 0..3 {
                    let x = &sim.teams[ts][xidx];
                    if x.alive() && x.has_dot_type(DotType::YaoShu) {
                        cnt += 1;
                    }
                }
            }
            if cnt > 0 {
                sim.um(u)
                    .add_temp(BuffKind::DmgDown, 0.08 * (cnt as f64), 1);
            }
        }
    }

    #[inline]
    fn on_dmg_mods_tgt_c(sim: &BattleSim, src: URef, tgt: URef, dmg_down: &mut f64) {
        if sim.u(tgt).sk == 2 /* 集军成方 */ && sim.u(src).spd() < sim.u(tgt).spd() {
            *dmg_down += 0.14;
        }
    }
}

/// 【高顺】自带:攒鳞甲 (sk1=形兵之极)
pub struct GaoShun;
impl HeroBehavior for GaoShun {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        if sim.u(u).pos == Pos::Front {
            let mut other_f = Pool::new();
            for aidx in 0..3 {
                let ar = URef { side, idx: aidx };
                if ar != u && sim.u(ar).pos == Pos::Front {
                    other_f.push(ar);
                }
            }
            let mut chosen = Pool::new();
            chosen.push(u);
            if !other_f.is_empty() {
                chosen.push(sim.rng.choose(other_f.as_slice()));
            }
            let atk_b = sim.u(u).atk() * 0.06;
            let def_b = sim.u(u).defense() * 0.06;
            for &a in chosen.as_slice() {
                let au = sim.um(a);
                au.xianzhen_turns = 4;
                if sk == 1 /* 形兵之极 */ {
                    au.xianzhen_atk_bonus = atk_b;
                    au.xianzhen_def_bonus = def_b;
                }
            }
        }
    }
}

/// 【文丑】自带:烈鍪盔 (sk1=折节盈矜)
pub struct WenChou;
impl HeroBehavior for WenChou {
    fn on_normal_hit_tgt(sim: &mut BattleSim, attacker: URef, tgt: URef) {
        if sim.rng.random() < 0.12 {
            let es_w = sim.enemies(tgt);
            if !es_w.is_empty() {
                let mut no_p = Pool::new();
                for &e in es_w.as_slice() {
                    if !sim.u(e).has_ctrl(CtrlType::TiaoXin) {
                        no_p.push(e);
                    }
                }
                let pool = if no_p.is_empty() { es_w } else { no_p };
                let e_t = sim.rng.choose(pool.as_slice());
                sim.apply_dot(tgt, e_t, DotType::ShangSun, 1);
                sim.apply_ctrl(tgt, e_t, CtrlType::TiaoXin, 1);
                if sim.u(attacker).has_dot() {
                    sim.apply_heal(tgt, tgt, 0.90, StatType::Def, false, 0.0);
                }
            }
        }
    }

    #[inline]
    fn on_dot_applied_ally(sim: &mut BattleSim, a: URef, dur2: i8) {
        if sim.u(a).sk == 1 /* 折节盈矜 */ && sim.u(a).get_temp(BuffKind::WenchouT) < 1.0 {
            let au = sim.um(a);
            au.add_temp(BuffKind::WenchouT, 1.0, 1);
            au.add_temp(BuffKind::DmgDown, 0.04, dur2);
        }
    }
}

/// 【李儒】自带:鸩羽笔 (sk1=阴枭架策, sk2=郿坞献计)
pub struct LiRu;
impl HeroBehavior for LiRu {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn setup_battle(sim: &mut BattleSim, u: URef, side: usize, opp_side: usize) {
        if sim.u(u).sk == 2 /* 郿坞献计 */ {
            let steal = 5.0 * (1.0 + sim.u(u).intel() / 350.0);
            for eidx in 0..3 {
                sim.teams[opp_side][eidx].perm_def -= steal;
            }
            let mut fronts = Pool::new();
            let mut all_u = Pool::new();
            for aidx in 0..3 {
                let ar = URef { side, idx: aidx };
                all_u.push(ar);
                if sim.u(ar).pos == Pos::Front {
                    fronts.push(ar);
                }
            }
            let fp = if fronts.is_empty() { all_u } else { fronts };
            let pick = sim.rng.choose(fp.as_slice());
            sim.um(pick).perm_def += steal * 3.0;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        let es = sim.enemies(u);
        if let Some(w) = sim.max_by_key(al, |x| x.wounded) {
            sim.apply_heal(u, w, 2.00, StatType::Int, false, 0.0);
        }
        for &e in es.as_slice() {
            sim.apply_dot(u, e, DotType::ZhongDu, 2);
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        if sim.u(u).sk == 1 /* 阴枭架策 */ && turn % 2 == 0 {
            let es = sim.enemies(u);
            for &e in es.as_slice() {
                if sim.u(e).has_dot() {
                    sim.deal_damage(u, e, 0.90, DmgParams::skill(DmgType::Int));
                }
            }
        }
    }
}

/// 【蔡琰】自带:悲愤诗 (sk1=文音双绝)
pub struct CaiYan;
impl HeroBehavior for CaiYan {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let dur = if sim.u(u).sk == 1 /* 文音双绝 */ { 2 } else { 1 };
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.deal_damage(u, e, 1.50, DmgParams::innate(DmgType::Int));
            if sim.u(e).alive() {
                let k = if sim.u(e).atk() >= sim.u(e).intel() {
                    BuffKind::AtkDebuff
                } else {
                    BuffKind::IntDebuff
                };
                sim.apply_nonctrl_debuff(u, e, k, 100.0, dur);
            }
        }
    }
}

/// 【颜良】自带:万军刀 (sk1=刚猛破敌)
pub struct YanLiang;
impl HeroBehavior for YanLiang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 刚猛破敌 */ {
            let uu = sim.um(u);
            uu.dmg_up_perm += 0.22;
            uu.innate_prob_perm -= 0.10;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            let had = sim.u(e).has_dot();
            sim.deal_damage(u, e, 0.75, DmgParams::innate(DmgType::Phys));
            if sim.u(e).alive() {
                if sim.rng.random() < 0.65 {
                    sim.apply_dot(u, e, DotType::ShangSun, 2);
                }
                if had {
                    sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.15, 1);
                }
            }
        }
    }
}

/// 【张鲁】自带:天师冠 (sk1=) 紫/升橙: 施疗+5%/8%, 恢复率100%/160%
pub struct ZhangLu;
impl HeroBehavior for ZhangLu {
    fn on_pursuit_innate(sim: &mut BattleSim, u: URef, p_mod: f64, _force_pursuit: bool) {
        if sim.rng.random() < (0.20 + p_mod).max(0.05) {
            let is_org = sim.u(u).quality == Quality::Orange;
            let (ho, hr) = if is_org { (0.08, 1.60) } else { (0.05, 1.00) };
            sim.um(u).heal_out_perm += ho;
            let mut al_now = sim.allies(u);
            sim.sort_pool_asc(&mut al_now, |x| x.hp_ratio());
            for &a in al_now.as_slice().iter().take(2) {
                sim.apply_heal(u, a, hr, StatType::Int, false, 0.0);
            }
        }
    }
}

/// 【管亥】自带:棘皮铠 (sk1=) 紫/升橙: 连击+25%/50%, 兵力招降+20%/40%
pub struct GuanHai;
impl HeroBehavior for GuanHai {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let uu = sim.um(u);
        if is_org {
            uu.combo_perm += 0.50;
            uu.lifesteal_phys_perm += 0.40;
        } else {
            uu.combo_perm += 0.25;
            uu.lifesteal_phys_perm += 0.20;
        }
    }
}

/// 【高览】自带:裂胆槊 (sk1=) 紫/升橙: 武力+15%/25.5%, 武力增伤+20%/34%, 智力免伤-15%
pub struct GaoLan;
impl HeroBehavior for GaoLan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let uu = sim.um(u);
        if is_org {
            uu.base_atk *= 1.255;
            uu.phys_dmg_up_perm += 0.34;
        } else {
            uu.base_atk *= 1.15;
            uu.phys_dmg_up_perm += 0.20;
        }
        uu.int_dmg_down_perm -= 0.15;
    }
}

/// 【审配】自带:蝶形佩 (sk1=) 紫/升橙: 武力免伤30%/75%(受统率), 援护20%/26.5%
pub struct ShenPei;
impl HeroBehavior for ShenPei {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (dr_base, aid_per) = if is_org { (0.75, 0.265) } else { (0.30, 0.20) };
        let es = sim.enemies(u);
        let dur1 = sim.ad(1);
        let dr = dr_base * (1.0 + sim.u(u).defense() / 500.0);
        sim.um(u).add_temp(BuffKind::PhysDmgDown, dr, dur1);
        let ur = sim.u(u).hp_ratio();
        let cnt = es
            .as_slice()
            .iter()
            .filter(|&&e| sim.u(e).hp_ratio() > ur)
            .count();
        if cnt > 0 {
            sim.um(u)
                .add_temp(BuffKind::AidChance, aid_per * (cnt as f64), dur1);
        }
    }
}

/// 【张燕】自带:飞燕刀 (sk1=) 紫/升橙: 伤害率100%/220%(控制或妖术+50%)
pub struct ZhangYan;
impl HeroBehavior for ZhangYan {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let base_r = if sim.u(u).quality == Quality::Orange {
            2.20
        } else {
            1.00
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            let r = if sim.u(e).is_controlled() || sim.u(e).has_dot_type(DotType::YaoShu) {
                base_r * 1.50
            } else {
                base_r
            };
            sim.deal_damage(u, e, r, DmgParams::innate(DmgType::Phys));
        }
    }
}

/// 【胡车儿】自带:双环流星锤 (sk1=) 蓝/升橙: 夺取武智8/29.5(受武力)
pub struct HuCheEr;
impl HeroBehavior for HuCheEr {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let base_v = if sim.u(u).quality == Quality::Orange {
            29.5
        } else {
            8.0
        };
        let es = sim.enemies(u);
        let al = sim.allies(u);
        let dur2 = sim.ad(2);
        let e = sim.rng.choose(es.as_slice());
        let v = base_v * (1.0 + sim.u(u).atk() / 400.0);
        sim.apply_nonctrl_debuff(u, e, BuffKind::AtkDebuff, v, 2);
        sim.apply_nonctrl_debuff(u, e, BuffKind::IntDebuff, v, 2);
        if let Some(ta) = sim.max_by_key(al, |x| x.atk()) {
            sim.um(ta).add_temp(BuffKind::AtkFlat, v, dur2);
        }
        if let Some(ti) = sim.max_by_key(al, |x| x.intel()) {
            sim.um(ti).add_temp(BuffKind::IntFlat, v, dur2);
        }
    }
}
