//! 魏国武将：每位武将一个零大小结构体 + `impl HeroBehavior`，全部技能与被动钩子集中在一处。

use super::behavior::HeroBehavior;
use crate::engine::{BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::{
    BuffKind, CtrlType, DmgType, DotType, Faction, HeroId, Pos, Quality, StatType, TreasureId,
};

/// 【曹操】自带:青衿氅 (sk1=横槊赋诗, sk2=奉天令臣)
pub struct CaoCao;
impl HeroBehavior for CaoCao {
    fn faction_bridge_2(
        u: &Unit,
        _units: &[Unit; 3],
        counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        if u.sk == 2 /* 奉天令臣 */ && counts[Faction::Qun as usize] >= 2 {
            return Some((0.10, Some(u.idx)));
        }
        None
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        let n_front = sim.teams[side]
            .iter()
            .filter(|a| a.pos == Pos::Front)
            .count() as f64;
        let n_back = sim.teams[side]
            .iter()
            .filter(|a| a.pos == Pos::Back)
            .count() as f64;
        let scale =
            (1.0 + sim.u(u).highest_stat() / 830.0) * if sk == 1 /* 横槊赋诗 */ { 1.20 } else { 1.0 };
        for a in &mut sim.teams[side] {
            a.dmg_down_perm += 0.06 * n_front * scale;
            a.dmg_up_perm += 0.09 * n_back * scale;
        }
        if sk == 1 /* 横槊赋诗 */ {
            let uu = sim.um(u);
            uu.bihuo_turns = 1;
            uu.no_aid_turns = 3;
        } else if sk == 2 /* 奉天令臣 */ {
            for a in &mut sim.teams[side] {
                a.reflect_int_perm += 0.06;
            }
        }
    }
}

/// 【司马懿】自带:麈尾扇 (sk1=指洛为誓, sk2=韬晦却辱)
pub struct SiMaYi;
impl HeroBehavior for SiMaYi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.u(u).sk == 2 /* 韬晦却辱 */ {
            let mask = TreasureId::FengHuangBuYao.bit()
                | TreasureId::BiYueChai.bit()
                | TreasureId::JinGuoSuYi.bit()
                | TreasureId::HongYuanGong.bit();
            if sim.teams[side]
                .iter()
                .any(|a| (a.treasure_mask & mask) != 0)
            {
                let uu = sim.um(u);
                uu.phys_dmg_down_perm += 0.25;
                uu.penetration_perm += 0.15;
            }
        }
    }

    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        // 麈尾扇：偶数回合主动阶段前对随机 2 敌智力攻击 136%
        if sim.turn % 2 == 0 {
            let es = sim.enemies(u);
            let ts = sim.pick_targets(u, es, 2, false);
            for &e in ts.as_slice() {
                sim.deal_damage(u, e, 1.36, DmgParams::innate(DmgType::Int));
            }
        }
    }

    fn on_end_turn(sim: &mut BattleSim, u: URef, turn: i8) {
        // sk1=指洛为誓：第 5 回合结束驱散敌我全体负面并按清除数反击
        if sim.u(u).sk == 1 /* 指洛为誓 */ && turn == 5 && !sim.enemies(u).is_empty() {
            let mut cleared = 0usize;
            for ts in 0..2 {
                for xidx in 0..3 {
                    if sim.teams[ts][xidx].alive() {
                        cleared += sim.teams[ts][xidx].cleanse(10, false);
                    }
                }
            }
            for _ in 0..cleared.min(14) {
                let es = sim.enemies(u);
                if es.is_empty() {
                    break;
                }
                let e = sim.rng.choose(es.as_slice());
                let d = sim.deal_damage(u, e, 0.50, DmgParams::innate(DmgType::Int));
                if d > 0.0 {
                    sim.apply_heal(u, u, 0.0, StatType::Int, false, d * 0.50);
                }
            }
        }
    }

    #[inline]
    fn on_debuff_applied_unit(sim: &mut BattleSim, r: URef) {
        // 麈尾扇：每回合首次施加负面后叠 10% 策反或 10% 智暴（各上限 6 层）
        if sim.u(r).sima_debuff_turn != sim.turn {
            let roll = sim.rng.random();
            let cur_turn = sim.turn;
            let u = sim.um(r);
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

/// 【张辽】自带:沥泉枪 (sk1=勇者得前, sk2=持麾若定)
pub struct ZhangLiao;
impl HeroBehavior for ZhangLiao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        let uu = sim.um(u);
        uu.dodge_perm += 0.35;
        if sk == 1 /* 勇者得前 */ {
            uu.dot_dmg_down_perm += 0.65;
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        if sim.u(u).sk == 1 /* 勇者得前 */ {
            let uu = sim.um(u);
            uu.zhangliao_poshi = (uu.zhangliao_poshi + 1).min(6);
        }
    }

    fn on_dodge(sim: &mut BattleSim, defender: URef) {
        if sim.u(defender).zhangliao_dodge_cnt < 4 {
            let es = sim.enemies(defender);
            if !es.is_empty() {
                sim.um(defender).zhangliao_dodge_cnt += 1;
                let e_ret = sim.rng.choose(es.as_slice());
                let higher = sim.u(e_ret).hp_ratio() > sim.u(defender).hp_ratio();
                let du = sim.um(defender);
                if higher {
                    du.zhangliao_poshi = (du.zhangliao_poshi + 1).min(6);
                } else {
                    du.zhangliao_poshi = (du.zhangliao_poshi - 1).max(0);
                }
                sim.deal_damage(defender, e_ret, 0.45, DmgParams::innate(DmgType::Phys));
            }
        }
    }

    #[inline]
    fn reset_turn_state(u: &mut Unit) {
        u.zhangliao_dodge_cnt = 0;
    }

    #[inline]
    fn dmg_state_mods_src(u: &Unit, p: DmgParams, dmg_up: &mut f64) {
        if p.dmg_type == DmgType::Phys {
            *dmg_up += (u.zhangliao_poshi as f64) * 0.08;
        }
    }

    #[inline]
    fn prevent_death(sim: &mut BattleSim, tgt: URef) -> bool {
        if sim.u(tgt).sk == 2 /* 持麾若定 */ && !sim.u(tgt).zhangliao_undying {
            let tu = sim.um(tgt);
            tu.zhangliao_undying = true;
            tu.hp = 1.0;
            tu.add_temp(BuffKind::PhysDmgUp, 0.15, 1);
            tu.add_temp(BuffKind::LifestealPhys, 0.35, 1);
            return true;
        }
        false
    }
}

/// 【典韦】自带:逐虎戟 (sk1=逐虎过涧, sk2=咒虎甲兵)
pub struct DianWei;
impl HeroBehavior for DianWei {
    fn on_start_turn(sim: &mut BattleSim, u: URef, units: Pool, _turn: i8) {
        if sim.u(u).sk == 2 /* 咒虎甲兵 */ {
            if sim.min_by_key(units, |x| x.hp) == Some(u) {
                sim.apply_heal(u, u, 0.60, StatType::Atk, true, 0.0);
            } else {
                sim.um(u).add_temp(BuffKind::AidChance, 0.30, 1);
            }
        }
    }

    #[inline]
    fn on_team_hp_loss(a: &mut Unit, stacks: i8) {
        if stacks > a.dianwei_zhongyong {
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

    #[inline]
    fn dmg_state_mods_src(u: &Unit, p: DmgParams, dmg_up: &mut f64) {
        if p.dmg_type == DmgType::Phys {
            *dmg_up += (u.dianwei_zhongyong as f64) * 0.15;
        }
    }

    fn on_ally_killed(sim: &mut BattleSim, a: URef) {
        if sim.u(a).sk == 1 /* 逐虎过涧 */ && !sim.u(a).dianwei_triggered {
            sim.um(a).dianwei_triggered = true;
            let es = sim.enemies(a);
            let ts = sim.pick_targets(a, es, 2, false);
            for &e in ts.as_slice() {
                sim.apply_ctrl(a, e, CtrlType::ZhenShe, 1);
                sim.apply_dot(a, e, DotType::KuiTao, 2);
            }
        }
    }
}

/// 【邓艾】自带:济河论 (sk1=积谷强兵)
pub struct DengAi;
impl HeroBehavior for DengAi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        for a in &mut sim.teams[side] {
            a.dengai_tuntian = 10;
        }
    }

    fn setup_battle(sim: &mut BattleSim, u: URef, _side: usize, opp_side: usize) {
        if sim.u(u).sk == 1 /* 积谷强兵 */ {
            for eidx in 0..3 {
                sim.apply_nonctrl_debuff(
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
    }

    #[inline]
    fn reduces_tuntian_decay(u: &Unit) -> bool {
        u.sk == 1 /* 积谷强兵 */
    }
}

/// 【李典】自带:愍侯剑 (sk1=) 紫/升橙: 武力+16/30.5(受统率), 兵力招降+8%/15.2%(受统率)
pub struct LiDian;
impl HeroBehavior for LiDian {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let is_org = sim.u(u).quality == Quality::Orange;
        let sc = 1.0 + sim.u(u).defense() / 500.0;
        let (atk_b, ls_b) = if is_org { (30.5, 0.152) } else { (16.0, 0.08) };
        for a in &mut sim.teams[side] {
            a.perm_atk += atk_b * sc;
            a.lifesteal_phys_perm += ls_b * sc;
        }
    }
}

/// 【夏侯渊】自带:虎步鹖冠 (sk1=千里袭人, sk2=虎步关右)
pub struct XiaHouYuan;
impl HeroBehavior for XiaHouYuan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        if sk == 1 /* 千里袭人 */ {
            sim.um(u).combo_perm += 0.50;
        } else if sk == 2 /* 虎步关右 */ {
            sim.um(u).phys_crit_perm += 0.60;
        }
    }

    #[inline]
    fn override_combo(sim: &BattleSim, u: URef, combo_p: &mut f64) {
        if sim.u(u).sk == 2 /* 虎步关右 */ {
            *combo_p = 0.0;
        }
    }

    fn on_pursuit_innate(sim: &mut BattleSim, u: URef, p_mod: f64, force_pursuit: bool) {
        let sk = sim.u(u).sk;
        if force_pursuit || sim.rng.random() < (0.30 + p_mod).max(0.05) {
            let r = 0.76 * if sk == 1 /* 千里袭人 */ { 0.50 } else { 1.0 };
            let es_now = sim.enemies(u);
            let ts = sim.pick_targets(u, es_now, 2, false);
            for &e in ts.as_slice() {
                sim.apply_nonctrl_debuff(u, e, BuffKind::IntPctDebuff, 0.24, 1);
                sim.apply_nonctrl_debuff(u, e, BuffKind::DefPctDebuff, 0.24, 1);
                sim.deal_damage(u, e, r, DmgParams::innate(DmgType::Phys));
            }
        }
    }
}

/// 【郭嘉】自带:游龙珏 (sk1=十胜十败, sk2=遗计定辽)
pub struct GuoJia;
impl HeroBehavior for GuoJia {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.55, false))
    }

    #[inline]
    fn active_treasure_dmg_bonus(sim: &BattleSim, u: URef) -> f64 {
        if sim.u(u).sk == 2 /* 遗计定辽 */ { 0.33 } else { 0.0 }
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 2 /* 遗计定辽 */ {
            let uu = sim.um(u);
            uu.perm_def -= 20.0;
            uu.perm_spd -= 20.0;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            let p = if sim.u(e).has_debuff() { 0.65 } else { 0.40 };
            sim.deal_damage(u, e, 0.55, DmgParams::innate(DmgType::Int));
            if sim.u(e).alive() && sim.rng.random() < p {
                sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                sim.apply_ctrl(u, e, CtrlType::QieZhan, 1);
            }
        }
    }

    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 十胜十败 */ {
            let es = sim.enemies(u);
            if !es.is_empty() {
                let mut no_dot = Pool::new();
                for &e in es.as_slice() {
                    if !sim.u(e).has_dot() {
                        no_dot.push(e);
                    }
                }
                let pool = if no_dot.is_empty() { es } else { no_dot };
                let tgt = sim.rng.choose(pool.as_slice());
                let d = sim
                    .rng
                    .choose(&[DotType::ZhuoShao, DotType::ZhongDu, DotType::KuiTao]);
                sim.apply_dot(u, tgt, d, 1);
            }
        }
    }

    #[inline]
    fn on_controlled_dmg_up_ally(a: &Unit, dmg_up: &mut f64) {
        if a.sk == 1 /* 十胜十败 */ {
            *dmg_up += 0.04;
        }
    }
}

/// 【荀彧】自带:令君香囊 (sk1=持正守节, sk2=机鉴先识)
pub struct XunYu;
impl HeroBehavior for XunYu {
    fn faction_bridge_2(
        u: &Unit,
        units: &[Unit; 3],
        counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        if u.sk == 1 /* 持正守节 */ && counts[Faction::Wei as usize] >= 2 {
            let other = units.iter().find(|x| x.faction != Faction::Wei).map(|x| x.idx);
            return Some((0.10, other));
        }
        None
    }

    fn on_faction_bridge(team: &mut [Unit; 3], bridge_idx: usize) {
        if team.iter().any(|u| u.hero == HeroId::XunYu && u.sk == 1 /* 持正守节 */) {
            team[bridge_idx].dmg_up_perm += 0.066;
        }
    }

    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        let dur1 = sim.ad(1);
        for &a in al.as_slice() {
            sim.apply_heal(u, a, 1.70, StatType::Int, false, 0.0);
            {
                let au = sim.um(a);
                au.keji_turns = au.keji_turns.max(dur1);
                au.tenacity_turns = au.tenacity_turns.max(dur1);
            }
            sim.notify_buff_gained(a);
        }
    }

    #[inline]
    fn heal_rate_bonus(sim: &BattleSim, src: URef, tgt: URef, rate: &mut f64) {
        if sim.u(src).sk == 2 /* 机鉴先识 */ && sim.u(tgt).defense() > sim.u(src).defense() {
            *rate += 0.16;
        }
    }
}

/// 【于禁】自带:肃军刀 (sk1=讨暴坚垒)
pub struct YuJin;
impl HeroBehavior for YuJin {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.40, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let dur1 = sim.ad(1);
        sim.um(u).add_temp(BuffKind::DmgDown, 0.25, dur1);
        for &e in es.as_slice() {
            sim.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
        }
        sim.apply_heal(u, u, 2.30, StatType::Def, false, 0.0);
    }

    #[inline]
    fn on_dmg_mods_tgt_c(sim: &BattleSim, src: URef, tgt: URef, dmg_down: &mut f64) {
        if sim.u(tgt).sk == 1 /* 讨暴坚垒 */ && sim.u(src).has_ctrl(CtrlType::TiaoXin) {
            *dmg_down += 0.33;
        }
    }
}

/// 【徐晃】自带:亚夫剑 (sk1=橐弓戢戈)
pub struct XuHuang;
impl HeroBehavior for XuHuang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            let e = ts.items[0];
            let ctrl = sim.u(e).is_controlled();
            sim.deal_damage(u, e, 2.75, DmgParams::innate(DmgType::Phys));
            if ctrl {
                let es2 = sim.enemies(u);
                for &o in es2.as_slice() {
                    if o != e {
                        sim.deal_damage(u, o, 2.75 * 0.70, DmgParams::innate(DmgType::Phys));
                    }
                }
            }
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        if sim.u(u).sk == 1 /* 橐弓戢戈 */ && !sim.u(u).has_positive_buff() {
            sim.um(u).add_temp(BuffKind::DmgUp, 0.27, 1);
        }
    }
}

/// 【许褚】自带:狼牙锤 (sk1=倒拖蛮牛, sk2=虎痴咆哮)
pub struct XuChu;
impl HeroBehavior for XuChu {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let dur2 = sim.ad(2);
        {
            let uu = sim.um(u);
            // Intentional self-cost debuff (not an enemy debuff)
            uu.add_temp(BuffKind::DefPctDebuff, 0.20, dur2);
            uu.add_temp(BuffKind::AtkFlat, 45.0, dur2);
            uu.add_temp(BuffKind::PhysCrit, 0.55, dur2);
        }
        sim.notify_buff_gained(u);
    }

    #[inline]
    fn on_crit_mods(
        sim: &BattleSim,
        src: URef,
        _tgt: URef,
        p: DmgParams,
        crit_p: &mut f64,
        crit_d: &mut f64,
    ) {
        if p.is_skill && sim.u(src).sk == 1 /* 倒拖蛮牛 */ && sim.u(src).first_skill_dmg_turn != sim.turn {
            *crit_p += 0.20;
            *crit_d += 0.36;
        }
    }

    #[inline]
    fn on_raw_dmg_mods_src(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, _raw_dmg: &mut f64) {
        if p.is_skill && sim.u(src).sk == 2 /* 虎痴咆哮 */ && sim.rng.random() < 0.40 {
            sim.apply_nonctrl_debuff(src, tgt, BuffKind::DmgDownDebuff, 0.11, 2);
        }
    }
}

/// 【夏侯惇】自带:忠侯剑 (sk1=拔矢啖睛, sk2=刚烈不屈)
pub struct XiaHouDun;
impl HeroBehavior for XiaHouDun {
    fn on_damaged(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams) {
        if matches!(p.dmg_type, DmgType::Phys | DmgType::Int) && sim.u(src).alive() {
            if sim.u(tgt).sk != 2 && sim.rng.random() < 0.20 {
                let deb = if sim.u(tgt).sk == 1 && sim.u(tgt).defense() > sim.u(src).defense() {
                    0.25
                } else {
                    0.15
                };
                let tatk = sim.u(tgt).atk();
                sim.apply_nonctrl_debuff(
                    tgt,
                    src,
                    BuffKind::DmgUpDebuff,
                    deb * (1.0 + tatk / 500.0),
                    1,
                );
            }
            if sim.rng.random() < 0.20 {
                let r = 0.72 * if sim.u(tgt).sk == 2 { 1.40 } else { 1.0 };
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.allow_zhuge = false;
                let d_ret = sim.deal_damage(tgt, src, r, dp);
                if sim.u(tgt).sk == 2 && d_ret > 0.0 {
                    sim.apply_heal(tgt, tgt, 0.0, StatType::Int, false, d_ret * 1.50 * 0.45);
                }
            }
        }
    }
}

/// 【曹仁】自带:雁翅刀 (sk1=福泽三军)
pub struct CaoRen;
impl HeroBehavior for CaoRen {
    fn on_normal_phase_start(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if !es.is_empty() {
            let mut backs = Pool::new();
            for &e in es.as_slice() {
                if sim.u(e).pos == Pos::Back {
                    backs.push(e);
                }
            }
            let bp = if backs.is_empty() { es } else { backs };
            let tgt = sim.rng.choose(bp.as_slice());
            sim.apply_ctrl(u, tgt, CtrlType::TiaoXin, 1);
        }
    }

    fn on_normal_hit_tgt(sim: &mut BattleSim, _attacker: URef, tgt: URef) {
        if sim.rng.random() < 0.22 {
            if sim.u(tgt).caoren_dr_stacks < 8 {
                let d = sim.u(tgt).defense();
                let tu = sim.um(tgt);
                tu.caoren_dr_stacks += 1;
                tu.dmg_down_perm += 0.05 * (1.0 + d / 720.0);
            }
            sim.apply_heal(tgt, tgt, 0.40, StatType::Def, false, 0.0);
        }
    }

    fn on_end_turn(sim: &mut BattleSim, u: URef, _turn: i8) {
        if sim.u(u).sk == 1 /* 福泽三军 */ {
            let al = sim.allies(u);
            if !al.is_empty() {
                let a = sim.rng.choose(al.as_slice());
                sim.apply_heal(u, a, 0.75, StatType::Def, true, 0.0);
            }
        }
    }
}

/// 【张春华】自带:九星笄 (sk1=相夫教子)
pub struct ZhangChunHua;
impl HeroBehavior for ZhangChunHua {
    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        let al = sim.allies(u);
        let sima = al
            .as_slice()
            .iter()
            .copied()
            .find(|&a| sim.u(a).hero == HeroId::SiMaYi);
        let t_h = if let Some(sm) = sima {
            if sim.turn <= 3 && sk == 1 {
                sm
            } else {
                sim.rng.choose(al.as_slice())
            }
        } else {
            sim.rng.choose(al.as_slice())
        };
        let rate = 1.10 * if sk == 1 { 1.33 } else { 1.0 };
        sim.apply_heal(u, t_h, rate, StatType::Int, false, 0.0);
        if sk == 1 {
            let dur2 = sim.ad(2);
            sim.um(t_h).add_temp(BuffKind::DmgDown, 0.06, dur2);
            sim.notify_buff_gained(t_h);
        }
        let es = sim.enemies(u);
        if !es.is_empty() {
            let er = sim.rng.choose(es.as_slice());
            sim.apply_hard_heal(u, er, 1);
        }
    }
}

/// 【乐进】自带:贯石枪 (sk1=) 紫/升橙: 伤害率85%/240%, 失策概率75%/100%
pub struct LeJin;
impl HeroBehavior for LeJin {
    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        if turn <= 4 {
            let is_org = sim.u(u).quality == Quality::Orange;
            let (rate, ctrl_p) = if is_org { (2.40, 1.00) } else { (0.85, 0.75) };
            let es = sim.enemies(u);
            if !es.is_empty() {
                let ts = sim.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    let e = ts.items[0];
                    sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Phys));
                    if sim.u(e).alive() && sim.rng.random() < ctrl_p {
                        sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                    }
                }
            }
        }
    }
}

/// 【曹洪】自带:赎龙盔 (sk1=) 紫/升橙: 援护65%/98%, 盾甲80%/144%
pub struct CaoHong;
impl HeroBehavior for CaoHong {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, true))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (aid, sh) = if is_org { (0.98, 1.44) } else { (0.65, 0.80) };
        let dur2 = sim.ad(2);
        let uu = sim.um(u);
        uu.add_temp(BuffKind::AidChance, aid, dur2);
        uu.shield += uu.max_hp * sh;
        uu.shield_turns = uu.shield_turns.max(dur2);
    }
}

/// 【曹彰】自带:朔风烈弓 (sk1=) 紫/升橙: 伤害率90%/205%, 怯战概率65%/100%
pub struct CaoZhang;
impl HeroBehavior for CaoZhang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (rate, ctrl_p) = if is_org { (2.05, 1.00) } else { (0.90, 0.65) };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Phys));
            if sim.u(e).alive() && sim.rng.random() < ctrl_p {
                sim.apply_ctrl(u, e, CtrlType::QieZhan, 1);
            }
        }
    }
}

/// 【牛金】自带:断马刀 (sk1=) 蓝/升橙: 伤害率120%/500%
pub struct NiuJin;
impl HeroBehavior for NiuJin {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let rate = if sim.u(u).quality == Quality::Orange {
            5.00
        } else {
            1.20
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            sim.deal_damage(u, ts.items[0], rate, DmgParams::innate(DmgType::Phys));
        }
    }
}

/// 【陈群】自带:魏律 (sk1=) 紫/升橙: 恢复率60%/114%, 抵御1/2层
pub struct ChenQun;
impl HeroBehavior for ChenQun {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (heal_rate, stacks) = if is_org { (1.14, 2) } else { (0.60, 1) };
        let al = sim.allies(u);
        let dur1 = sim.ad(1);
        let mut dst = [URef { side: 0, idx: 0 }; 2];
        let cnt = sim.rng.sample_copy(al.as_slice(), 2, &mut dst);
        for i in 0..cnt {
            sim.apply_heal(u, dst[i], heal_rate, StatType::Int, false, 0.0);
            let au = sim.um(dst[i]);
            au.resist_stacks += stacks;
            au.resist_turns = au.resist_turns.max(dur1);
        }
    }
}
