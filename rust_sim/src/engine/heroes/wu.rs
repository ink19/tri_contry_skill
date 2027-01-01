//! 吴国武将：每位武将一个零大小结构体 + `impl HeroBehavior`，全部技能与被动钩子集中在一处。

use super::behavior::HeroBehavior;
use crate::engine::{BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::{BuffKind, CtrlType, DmgType, DotType, Faction, Gender, Pos, Quality, StatType};

/// 【孙坚】自带:烈虎披风 (sk1=吴室雄风, sk2=魂佑江东)
pub struct SunJian;
impl HeroBehavior for SunJian {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        let sk = sim.u(u).sk;
        let sc = 1.0 + sim.u(u).defense() / 720.0;
        for a in &mut sim.teams[side] {
            a.crit_rate_perm += 0.15 * sc;
            a.crit_dmg_perm += 0.15 * sc;
        }
        if sk == 1 /* 吴室雄风 */ {
            for a in &mut sim.teams[side] {
                if a.is_sun() {
                    a.dmg_up_perm += 0.11;
                }
            }
        } else if sk == 2 /* 魂佑江东 */ {
            let delta = if sim.has_xianren { -0.10 } else { 0.20 };
            sim.um(u).dmg_down_perm += delta;
        }
    }

    #[inline]
    fn on_crit_ally(sim: &mut BattleSim, a: URef) {
        if sim.rng.random() < 0.45 {
            sim.apply_heal(a, a, 0.80, StatType::Def, false, 0.0);
        }
    }
}

/// 【孙权】自带:射虎珏 (sk1=投鞭断流, sk2=孙刘之好)
pub struct SunQuan;
impl HeroBehavior for SunQuan {
    fn faction_bridge_2(
        u: &Unit,
        _units: &[Unit; 3],
        counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        if u.sk == 2 /* 孙刘之好 */
            && counts[Faction::Wu as usize] >= 2
            && counts[Faction::Shu as usize] == 1
        {
            return Some((0.10, None));
        }
        None
    }

    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        let dur1 = sim.ad(1);
        let sc = 1.0 + sim.u(u).highest_stat() / 450.0;
        for &a in al.as_slice() {
            {
                let au = sim.um(a);
                au.resist_stacks += 2;
                au.resist_turns = au.resist_turns.max(dur1);
            }
            let ai = sim.u(a).intel();
            let aa = sim.u(a).atk();
            let ad = sim.u(a).defense();
            if ai >= aa && ai >= ad {
                sim.um(a).add_temp(BuffKind::ActiveProb, 0.05 * sc, dur1);
            } else if aa >= ad {
                sim.um(a).add_temp(BuffKind::Combo, 0.15 * sc, dur1);
            } else {
                sim.apply_heal(u, u, 0.85, StatType::Highest, false, 0.0);
            }
            sim.notify_buff_gained(a);
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, units: Pool, turn: i8) {
        let sk = sim.u(u).sk;
        if sk == 1 /* 投鞭断流 */ {
            let my_hp: f64 = units.as_slice().iter().map(|&a| sim.u(a).hp).sum();
            let es = sim.enemies(u);
            let en_hp: f64 = es.as_slice().iter().map(|&e| sim.u(e).hp).sum();
            let b = 0.10
                * (1.0 + sim.u(u).highest_stat() / 400.0)
                * if my_hp < en_hp { 2.0 } else { 1.0 };
            for &a in units.as_slice() {
                sim.um(a).add_temp(BuffKind::CritRate, b, 1);
            }
        } else if sk == 2 /* 孙刘之好 */ && turn == 1 {
            let k = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
            let mut dst = [URef { side: 0, idx: 0 }; 2];
            let cnt = sim.rng.sample_copy(units.as_slice(), k, &mut dst);
            for i in 0..cnt {
                let au = sim.um(dst[i]);
                au.resist_stacks += 1;
                au.resist_turns = 1;
            }
        }
    }
}

/// 【周瑜】自带:赤霄笛 (sk1=火舞横江, sk2=拒吞万军)
pub struct ZhouYu;
impl HeroBehavior for ZhouYu {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 2 /* 拒吞万军 */ {
            sim.um(u).int_dmg_up_perm += 0.20;
        }
    }

    fn on_active_phase_post(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 火舞横江 */ {
            let es = sim.enemies(u);
            for &e in es.as_slice() {
                if sim.u(e).has_dot_type(DotType::ZhuoShao) {
                    sim.um(e).remove_dot(DotType::ZhuoShao);
                    sim.deal_damage(u, e, 1.80, DmgParams::innate(DmgType::Int));
                }
            }
        }
    }

    fn on_active_treasure_cast(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        let es = sim.enemies(u);
        let ts = if sk == 2 {
            let mut unburned = Pool::new();
            let mut burned = Pool::new();
            for &e in es.as_slice() {
                if !sim.u(e).has_dot_type(DotType::ZhuoShao) {
                    unburned.push(e);
                } else {
                    burned.push(e);
                }
            }
            let mut out = Pool::new();
            let n1 = sim.rng.sample_copy(unburned.as_slice(), 2, &mut out.items);
            out.len = n1;
            let need = es.len.min(2).saturating_sub(n1);
            if need > 0 {
                let n2 = sim
                    .rng
                    .sample_copy(burned.as_slice(), need, &mut out.items[n1..]);
                out.len = n1 + n2;
            }
            out
        } else {
            sim.pick_targets(u, es, 2, false)
        };
        for &e in ts.as_slice() {
            let mut dp = DmgParams::innate(DmgType::Int);
            dp.extra_crit = if sim.u(e).has_dot() { 0.50 } else { 0.0 };
            sim.deal_damage(u, e, 1.46, dp);
            if sim.u(e).alive() && sk != 1 && sim.rng.random() < 0.50 {
                sim.apply_dot(u, e, DotType::ZhuoShao, if sk == 2 { 2 } else { 1 });
            }
        }
    }
}

/// 【周泰】自带:衔钢槊 (sk1=不惜躯命)
pub struct ZhouTai;
impl HeroBehavior for ZhouTai {
    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        let mut stacks = 1i16;
        if sim.rng.random() < 0.75 {
            stacks += 1;
        }
        if sim.rng.random() < 0.50 {
            stacks += 1;
        }
        let dur1 = sim.ad(1);
        let uu = sim.um(u);
        uu.add_temp(BuffKind::AidChance, 0.40, dur1);
        uu.resist_stacks += stacks;
        uu.resist_from_zhoutai += stacks;
        uu.resist_turns = uu.resist_turns.max(dur1);
    }

    #[inline]
    fn on_resist_consumed_ally(sim: &mut BattleSim, a: URef, al: Pool) {
        if sim.u(a).sk == 1 /* 不惜躯命 */ {
            let heal_t = sim.rng.choose(al.as_slice());
            sim.apply_heal(a, heal_t, 0.32, StatType::Def, false, 0.0);
        }
    }
}

/// 【孙策】自带:赤锋剑 (sk1=鹰扬虎视, sk2=神兵东驱)
pub struct SunCe;
impl HeroBehavior for SunCe {
    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        let es = sim.enemies(u);
        if !es.is_empty() {
            let ts = if sk == 1 {
                let mut fs = Pool::new();
                for &e in es.as_slice() {
                    if sim.u(e).pos == Pos::Front {
                        fs.push(e);
                    }
                }
                if fs.is_empty() { es } else { fs }
            } else {
                sim.pick_targets(u, es, 1, true)
            };
            let r = 1.64 * if sk == 1 { 0.85 } else { 1.0 };
            for &e in ts.as_slice() {
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.armor_pierce = 0.60;
                dp.extra_crit = if sim.u(e).has_dot() { 0.60 } else { 0.0 };
                sim.deal_damage(u, e, r, dp);
            }
            if sk == 2 {
                let lr = sim.u(u).lost_ratio();
                sim.apply_heal(u, u, 0.0, StatType::Int, false, 260.0 * (1.0 + lr));
            }
        }
    }

    #[inline]
    fn on_raw_dmg_mods_tgt(sim: &BattleSim, tgt: URef, p: DmgParams, raw_dmg: &mut f64) {
        if p.is_skill && sim.u(tgt).sk == 2 /* 神兵东驱 */ {
            *raw_dmg = (*raw_dmg - 50.0 * (1.0 + sim.u(tgt).lost_ratio())).max(10.0);
        }
    }
}

/// 【甘宁】自带:缚蛟索 (sk1=裹甲衔枚, sk2=言笑解惧)
pub struct GanNing;
impl HeroBehavior for GanNing {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.u(u).sk == 2 /* 言笑解惧 */ {
            let u_atk = sim.u(u).atk();
            if (0..3).any(|idx| idx != u.idx && sim.teams[side][idx].atk() > u_atk) {
                sim.um(u).dmg_up_perm += 0.27;
            }
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        sim.um(u).ganning_ruiqi = (sim.u(u).ganning_ruiqi + 3).min(6);
        for _ in 0..3 {
            let es_now = sim.enemies(u);
            if es_now.is_empty() {
                break;
            }
            let ts = sim.pick_targets(u, es_now, 1, true);
            if !ts.is_empty() {
                sim.deal_damage(u, ts.items[0], 1.70, DmgParams::innate(DmgType::Phys));
            }
        }
    }

    #[inline]
    fn crit_state_mods_src(u: &Unit, p: DmgParams, crit_p: &mut f64) {
        if p.dmg_type == DmgType::Phys {
            *crit_p += (u.ganning_ruiqi as f64) * 0.12;
        }
    }

    fn on_any_killed(sim: &mut BattleSim, r: URef) {
        if sim.u(r).sk == 1 /* 裹甲衔枚 */ && !sim.u(r).ganning_triggered {
            let uu = sim.um(r);
            uu.ganning_triggered = true;
            uu.cleanse(99, false);
            sim._cast_innate_active(r);
        }
    }
}

/// 【鲁肃】自带:榻上策 (sk1=鸱视乌林, sk2=盟约同舟)
pub struct LuSu;
impl HeroBehavior for LuSu {
    fn faction_bridge_2(
        u: &Unit,
        _units: &[Unit; 3],
        counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        if u.sk == 2 /* 盟约同舟 */
            && counts[Faction::Wu as usize] >= 2
            && counts[Faction::Shu as usize] == 1
        {
            return Some((0.10, None));
        }
        None
    }

    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 2 /* 盟约同舟 */ {
            sim.um(u).dmg_down_perm += 0.06;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        let dur2 = sim.ad(2);
        let mut others = Pool::new();
        for &a in al.as_slice() {
            if a != u {
                others.push(a);
            }
        }
        if let (Some(t_a), Some(t_i), Some(t_d)) = (
            sim.max_by_key(others, |x| x.atk()),
            sim.max_by_key(others, |x| x.intel()),
            sim.max_by_key(others, |x| x.defense()),
        ) {
            let ua = sim.u(u).atk() * 0.27;
            let ui = sim.u(u).intel() * 0.27;
            let ud = sim.u(u).defense() * 0.27;
            sim.um(t_a).add_temp(BuffKind::AtkFlat, ua, dur2);
            sim.um(t_i).add_temp(BuffKind::IntFlat, ui, dur2);
            sim.um(t_d).add_temp(BuffKind::DefFlat, ud, dur2);
            let mut seen_mask = 0u8;
            for tx in [t_a, t_i, t_d] {
                if (seen_mask & (1u8 << tx.idx)) == 0 {
                    seen_mask |= 1u8 << tx.idx;
                    {
                        let tu = sim.um(tx);
                        tu.lusu_buff_turns = dur2;
                        tu.lusu_src_idx = u.idx as i8;
                    }
                    sim.notify_buff_gained(tx);
                }
            }
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, units: Pool, _turn: i8) {
        if sim.u(u).sk == 1 /* 鸱视乌林 */ && sim.rng.random() < 0.80 {
            if let Some(t) = sim.max_by_key(units, |x| x.wounded) {
                let tu = sim.um(t);
                tu.resist_stacks += 1;
                tu.resist_turns = 1;
            }
        }
    }
}

/// 【黄盖】自带:焚江雷 (sk1=陆拔山岳, sk2=水断虬龙)
pub struct HuangGai;
impl HeroBehavior for HuangGai {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let deb = 0.076 * (1.0 + sim.u(u).defense() / 500.0);
        for &e in es.as_slice() {
            sim.apply_nonctrl_debuff(u, e, BuffKind::DmgUpDebuff, deb, 2);
            if !sim.u(e).has_dot_type(DotType::ZhuoShao) {
                sim.apply_dot(u, e, DotType::ZhuoShao, 2);
            }
            if sim.u(u).hp_ratio() < 0.50 {
                let dur = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
                sim.apply_ctrl(u, e, CtrlType::HunLuan, dur);
            }
        }
    }

    fn on_start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        if sim.u(u).sk == 1 /* 陆拔山岳 */ {
            let uu = sim.um(u);
            uu.hp = (uu.hp * 0.94).max(1.0);
            let es = sim.enemies(u);
            for &e in es.as_slice() {
                if sim.u(e).has_dot() {
                    sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.26, 1);
                }
            }
        }
    }

    #[inline]
    fn on_dmg_mods_tgt_c(sim: &BattleSim, _src: URef, tgt: URef, dmg_down: &mut f64) {
        if sim.u(tgt).sk == 2 /* 水断虬龙 */ {
            *dmg_down += 0.13 * (1.0 + sim.u(tgt).lost_ratio());
        }
    }
}

/// 【吕蒙】自带:知止剑 (sk1=吴下阿蒙, sk2=刮目相看)
pub struct LvMeng;
impl HeroBehavior for LvMeng {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 吴下阿蒙 */ {
            let add = sim.u(u).intel() * 0.16;
            sim.um(u).perm_atk += add;
        }
    }

    #[inline]
    fn dodge_bonus(_a: &Unit, src_has_dot: bool) -> f64 {
        if src_has_dot { 0.25 } else { 0.15 }
    }

    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 2 /* 刮目相看 */ {
            if sim.turn % 2 == 1 {
                let dur1 = sim.ad(1);
                let v = sim.u(u).atk() * 0.08;
                sim.um(u).add_temp(BuffKind::IntFlat, v, dur1);
            } else {
                let p = 0.33 * (1.0 + sim.u(u).intel() / 500.0);
                let es = sim.enemies(u);
                for &e in es.as_slice() {
                    if sim.rng.random() < p {
                        sim.apply_nonctrl_debuff(u, e, BuffKind::Injured, 1.0, 1);
                    }
                }
            }
        }
    }

    fn on_active_phase_post(sim: &mut BattleSim, u: URef) {
        let sk = sim.u(u).sk;
        if sim.u(u).atk() > sim.u(u).intel() {
            let es = sim.enemies(u);
            for &e in es.as_slice() {
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.extra_crit = if sk == 1 { 0.50 } else { 0.0 };
                sim.deal_damage(u, e, 0.76, dp);
            }
        } else {
            let al = sim.allies(u);
            for &a in al.as_slice() {
                sim.apply_heal(u, a, 0.48, StatType::Int, false, 0.0);
            }
        }
    }
}

/// 【太史慈】自带:七尺具剑 (sk1=猎挽天狼, sk2=神射破谋)
pub struct TaiShiCi;
impl HeroBehavior for TaiShiCi {
    fn on_normal_after_src(sim: &mut BattleSim, u: URef, _tgt: URef, _others: Pool, _dmg: f64) {
        if sim.rng.random() < 0.20 {
            let es_now = sim.enemies(u);
            if !es_now.is_empty() {
                if sim.u(u).sk == 1 {
                    let picked = sim.pick_targets(u, es_now, 1, true);
                    if !picked.is_empty() {
                        sim.apply_nonctrl_debuff(
                            u,
                            picked.items[0],
                            BuffKind::DefPctDebuff,
                            0.33,
                            1,
                        );
                    }
                } else {
                    let picked = sim.pick_targets(u, es_now, 2, false);
                    for &e in picked.as_slice() {
                        sim.apply_nonctrl_debuff(u, e, BuffKind::IntPctDebuff, 0.20, 1);
                    }
                }
            }
        }
    }

    fn on_pursuit_innate(sim: &mut BattleSim, u: URef, p_mod: f64, _force_pursuit: bool) {
        if sim.u(u).taishici_extra_turn != sim.turn && sim.rng.random() < (0.30 + p_mod).max(0.05)
        {
            sim.um(u).taishici_extra_turn = sim.turn;
            for _ in 0..3 {
                if sim.u(u).alive() && !sim.enemies(u).is_empty() {
                    sim._do_single_normal_attack(u, None, false);
                }
            }
        }
    }
}

/// 【孙尚香】自带:枭姬铃 (sk1=明珠步障, sk2=凌云枭姬)
pub struct SunShangXiang;
impl HeroBehavior for SunShangXiang {
    fn on_pursuit_innate(sim: &mut BattleSim, u: URef, p_mod: f64, _force_pursuit: bool) {
        let sk = sim.u(u).sk;
        if sim.rng.random() < (0.25 + p_mod).max(0.05) {
            let es_now = sim.enemies(u);
            let e1 = sim.rng.choose(es_now.as_slice());
            let bonus_m = sk == 1 /* 明珠步障 */ && sim.u(e1).gender == Gender::M;
            let mult = if bonus_m { 1.80 } else { 1.0 };
            if bonus_m {
                sim.um(u).add_temp(BuffKind::PhysCrit, 0.10, 1);
            }
            let steal_a = sim.u(e1).atk() * 0.08 * mult;
            let steal_d = sim.u(e1).defense() * 0.08 * mult;
            let can_steal = sim.u(e1).alive() && sim.u(e1).wuxie_turns == 0;
            sim.apply_nonctrl_debuff(u, e1, BuffKind::AtkDebuff, steal_a, 1);
            sim.apply_nonctrl_debuff(u, e1, BuffKind::DefDebuff, steal_d, 1);
            if can_steal {
                let uu = sim.um(u);
                uu.add_temp(BuffKind::AtkFlat, steal_a, 1);
                uu.add_temp(BuffKind::DefFlat, steal_d, 1);
            }
            sim.deal_damage(u, e1, 1.10, DmgParams::innate(DmgType::Phys));
            let es2 = sim.enemies(u);
            let picked = sim.pick_targets(u, es2, 1, true);
            if !picked.is_empty() {
                sim.deal_damage(u, picked.items[0], 1.10, DmgParams::innate(DmgType::Phys));
            }
        }
    }

    #[inline]
    fn on_crit_mods(
        sim: &BattleSim,
        src: URef,
        tgt: URef,
        _p: DmgParams,
        crit_p: &mut f64,
        crit_d: &mut f64,
    ) {
        if sim.u(src).sk == 2 /* 凌云枭姬 */ && sim.u(tgt).is_controlled() {
            *crit_p += 0.22;
            *crit_d += 0.22;
        }
    }
}

/// 【大乔】自带:玉骨伞 (sk1=流绪微梦, sk2=瑶林琼树)
pub struct DaQiao;
impl HeroBehavior for DaQiao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.u(u).sk == 2 /* 瑶林琼树 */ {
            let add = 0.10 * (1.0 + sim.u(u).intel() / 500.0);
            for a in &mut sim.teams[side] {
                if a.gender == Gender::F {
                    a.heal_in_perm += add;
                }
            }
        }
    }

    fn on_normal_hit_tgt(sim: &mut BattleSim, _attacker: URef, tgt: URef) {
        if sim.rng.random() < 0.20 {
            sim.apply_heal(tgt, tgt, 0.45, StatType::Def, false, 0.0);
        }
    }

    #[inline]
    fn on_dmg_mods_tgt_b(sim: &BattleSim, src: URef, tgt: URef, dmg_down: &mut f64) {
        if sim.u(tgt).sk == 1 /* 流绪微梦 */ && sim.u(src).gender == Gender::M {
            *dmg_down += 0.13 * (1.0 + sim.u(tgt).intel() / 500.0);
        }
    }

    fn on_damaged(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams) {
        if p.is_skill && sim.u(src).alive() && sim.rng.random() < 0.50 {
            let c = sim.rng.choose(&[CtrlType::ShiCe, CtrlType::QieZhan]);
            sim.apply_ctrl(tgt, src, c, 1);
        }
    }
}

/// 【小乔】自带:合欢结 (sk1=春树暮云, sk2=晓风残月)
pub struct XiaoQiao;
impl HeroBehavior for XiaoQiao {
    #[inline]
    fn innate_active_spec(sim: &BattleSim, u: URef) -> Option<(f64, bool)> {
        let sk = sim.u(u).sk;
        let mut p = 0.50;
        if sk == 2 /* 晓风残月 */ {
            p += 0.05 * (1.0 + sim.u(u).intel() / 300.0);
        }
        Some((p, sk != 1 /* 春树暮云 */))
    }

    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 春树暮云 */ {
            let add = 0.15 * (1.0 + sim.u(u).intel() / 500.0);
            sim.um(u).dmg_down_perm += add;
        }
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let sk = sim.u(u).sk;
        let dur = if sk == 2 /* 晓风残月 */ { 2 } else { 1 };
        let ts = sim.pick_targets(u, es, 2, false);
        let u_int = sim.u(u).intel();
        for &e in ts.as_slice() {
            let ctrl = sim.u(e).is_controlled();
            if sk != 1 /* 春树暮云 */ {
                sim.deal_damage(u, e, 3.00, DmgParams::innate(DmgType::Int));
            }
            if sim.u(e).alive() {
                sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                if ctrl {
                    sim.apply_nonctrl_debuff(
                        u,
                        e,
                        BuffKind::DmgDownDebuff,
                        0.27 * (1.0 + u_int / 500.0),
                        dur,
                    );
                }
            }
        }
    }
}

/// 【程普】自带:镇军佩 (sk1=后勇勃发)
pub struct ChengPu;
impl HeroBehavior for ChengPu {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 后勇勃发 */ {
            let add = sim.u(u).defense() * 0.10;
            sim.um(u).perm_atk += add;
        }
    }

    fn on_pursuit_innate(sim: &mut BattleSim, u: URef, p_mod: f64, _force_pursuit: bool) {
        if sim.rng.random() < (0.20 + p_mod).max(0.05) {
            let es_now = sim.enemies(u);
            let picked = sim.pick_targets(u, es_now, 1, true);
            if !picked.is_empty() {
                sim.deal_damage(u, picked.items[0], 2.45, DmgParams::innate(DmgType::Phys));
                sim.apply_heal(u, u, 2.45, StatType::Def, false, 0.0);
            }
        }
    }
}

/// 【张昭】自带:刚谏笏 (sk1=匡谬正俗)
pub struct ZhangZhao;
impl HeroBehavior for ZhangZhao {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        let dur2 = sim.ad(2);
        let a = sim.rng.choose(al.as_slice());
        let val = 50.0 * (1.0 + sim.u(u).intel() / 500.0);
        let aa = sim.u(a).atk();
        let ai = sim.u(a).intel();
        let ad = sim.u(a).defense();
        {
            let au = sim.um(a);
            if aa >= ai && aa >= ad {
                au.add_temp(BuffKind::AtkFlat, val, dur2);
            } else if ai >= ad {
                au.add_temp(BuffKind::IntFlat, val, dur2);
            } else {
                au.add_temp(BuffKind::DefFlat, val, dur2);
            }
            au.add_temp(BuffKind::DmgDown, 0.12, dur2);
        }
        sim.notify_buff_gained(a);
    }

    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        if sim.u(u).sk == 1 /* 匡谬正俗 */ && !sim.u(u).hurt_this_turn {
            let dur1 = sim.ad(1);
            sim.um(u).add_temp(BuffKind::HealOut, 0.35, dur1);
        }
    }
}

/// 【徐盛】自带:断江刀 (sk1=) 紫/升橙: 武力+5/10(受武力), 增伤+4%/8%(受武力)
pub struct XuSheng;
impl HeroBehavior for XuSheng {
    fn on_before_normal_attack_ally(sim: &mut BattleSim, xs: URef, u: URef) {
        let is_org = sim.u(xs).quality == Quality::Orange;
        let (atk_b, dmg_b) = if is_org { (10.0, 0.08) } else { (5.0, 0.04) };
        let sc = 1.0 + sim.u(xs).atk() / 400.0;
        if sim.rng.random() < 0.50 {
            sim.um(u).add_temp(BuffKind::AtkFlat, atk_b * sc, 1);
        }
        if sim.rng.random() < 0.50 {
            sim.um(u).add_temp(BuffKind::DmgUp, dmg_b * sc, 1);
        }
    }
}

/// 【丁奉】自带:裁江刀 (sk1=) 紫/升橙: 连击+20%/40%, 普攻系数+15%/37.5%
pub struct DingFeng;
impl HeroBehavior for DingFeng {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let uu = sim.um(u);
        if is_org {
            uu.combo_perm += 0.40;
            uu.atk_coeff_bonus += 0.375;
        } else {
            uu.combo_perm += 0.20;
            uu.atk_coeff_bonus += 0.15;
        }
    }
}

/// 【凌操】自带:贯鳞枪 (sk1=) 紫/升橙: 伤害率40%/94%
pub struct LingCao;
impl HeroBehavior for LingCao {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.60, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let rate = if sim.u(u).quality == Quality::Orange {
            0.94
        } else {
            0.40
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Phys));
            if sim.u(e).alive() {
                sim.deal_damage(u, e, rate, DmgParams::innate(DmgType::Int));
            }
            if sim.u(e).alive()
                && (sim.u(u).atk() > sim.u(e).atk() || sim.u(u).intel() > sim.u(e).intel())
            {
                let dt = if sim.u(u).atk() >= sim.u(u).intel() {
                    DmgType::Phys
                } else {
                    DmgType::Int
                };
                sim.deal_damage(u, e, rate, DmgParams::innate(dt));
            }
        }
    }
}

/// 【韩当】自带:解烦兜鍪 (sk1=) 紫/升橙: 武力暴击25%/37.5%, 伤害率280%/560%
pub struct HanDang;
impl HeroBehavior for HanDang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (crit, rate) = if is_org { (0.375, 5.60) } else { (0.25, 2.80) };
        let es = sim.enemies(u);
        let dur2 = sim.ad(2);
        sim.um(u).add_temp(BuffKind::PhysCrit, crit, dur2);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            sim.deal_damage(u, ts.items[0], rate, DmgParams::innate(DmgType::Phys));
        }
    }
}

/// 【潘璋】自带:固陵刀 (sk1=) 蓝/升橙: 夺取武统5%/21.5%, 伤害率35%/158%(额外受统率)
pub struct PanZhang;
impl HeroBehavior for PanZhang {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.50, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let is_org = sim.u(u).quality == Quality::Orange;
        let (steal, rate_base) = if is_org { (0.215, 1.58) } else { (0.05, 0.35) };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            let e = ts.items[0];
            sim.apply_nonctrl_debuff(u, e, BuffKind::AtkPctDebuff, steal, 1);
            sim.apply_nonctrl_debuff(u, e, BuffKind::DefPctDebuff, steal, 1);
            let r = rate_base * (1.0 + sim.u(u).defense() / 500.0);
            sim.deal_damage(u, e, r, DmgParams::innate(DmgType::Phys));
        }
    }
}

/// 【诸葛瑾】自带:止戈珏 (sk1=) 紫/升橙: 免伤增加6%(引擎含养晦拟合0.12)/39.5%
pub struct ZhuGeJin;
impl HeroBehavior for ZhuGeJin {
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        Some((0.40, false))
    }

    fn cast_innate_active(sim: &mut BattleSim, u: URef) {
        let dr = if sim.u(u).quality == Quality::Orange {
            0.395
        } else {
            0.12
        };
        let al = sim.allies(u);
        let dur2 = sim.ad(2);
        if let Some(t) = sim.max_by_key(al, |x| x.wounded) {
            sim.um(t).add_temp(BuffKind::DmgDown, dr, dur2);
        }
    }
}
