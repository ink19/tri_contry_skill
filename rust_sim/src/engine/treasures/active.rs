//! 主动类宝物实现（49 件），每件宝物为一个零大小结构体并实现 [`TreasureBehavior`]。

use super::behavior::TreasureBehavior;
use super::tq;
use crate::engine::{stat_scale, BattleSim, DmgParams, Pool, URef};
use crate::ids::{BuffKind, CtrlType, DmgType, DotType, Gender, Pos, Quality, StatType, TreasureId};

/// 【青龙偃月刀】主动 45%: 准备1回合，对敌方全体施加溃逃2回合，并发动武力攻击(136%，受武力)；若目标已处溃逃则额外发动1次武力攻击(100%，受武力)
pub struct QingLongYanYueDao;
impl TreasureBehavior for QingLongYanYueDao {
    const IS_PREP: bool = true;
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            let already = sim.u(e).has_dot_type(DotType::KuiTao);
            sim.apply_dot(u, e, DotType::KuiTao, 2);
            sim.phys_hit_t(u, e, 1.36, 0.0, gj_bonus, from_jinfan);
            if already && sim.u(e).alive() {
                sim.phys_hit_t(u, e, 1.00, 0.0, gj_bonus, from_jinfan);
            }
        }
    }
}

/// 【方天画戟】主动 60%: 对随机敌3次武力攻击(50%，受武力，独立判定)，对武力低于自身全体额外1次(50%)
pub struct FangTianHuaJi;
impl TreasureBehavior for FangTianHuaJi {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        for _ in 0..3 {
            let es_now = sim.enemies(u);
            if !es_now.is_empty() {
                let e = sim.rng.choose(es_now.as_slice());
                sim.phys_hit_t(u, e, 0.50, 0.0, gj_bonus, from_jinfan);
            }
        }
        let es2 = sim.enemies(u);
        for &e in es2.as_slice() {
            if sim.u(e).atk() < sim.u(u).atk() {
                sim.phys_hit_t(u, e, 0.50, 0.0, gj_bonus, from_jinfan);
            }
        }
    }
}

/// 【丈八蛇矛】主动 50%: 对敌方全体发动1次武力攻击(58.4%，受武力)；若目标已处溃逃则使其陷入10.6%增伤减少(受武力)1回合
pub struct ZhangBaSheMao;
impl TreasureBehavior for ZhangBaSheMao {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        let uatk = sim.u(u).atk();
        for &e in es.as_slice() {
            sim.phys_hit_t(u, e, 0.584, 0.0, gj_bonus, from_jinfan);
            if sim.u(e).alive() && sim.u(e).has_dot_type(DotType::KuiTao) {
                sim.apply_nonctrl_debuff(
                    u,
                    e,
                    BuffKind::DmgUpDebuff,
                    0.106 * stat_scale(uatk),
                    1,
                );
            }
        }
    }
}

/// 【宣花斧】主动 60%: 对优先前排随机1敌武力攻击(200%，受武力)；已持续伤则免伤-20%2回合，否则挂伤损
pub struct XuanHuaFu;
impl TreasureBehavior for XuanHuaFu {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            let e = ts.items[0];
            sim.phys_hit_t(u, e, 2.00, 0.0, gj_bonus, from_jinfan);
            if sim.u(e).alive() {
                if sim.u(e).has_dot() {
                    sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.20, 2);
                } else {
                    sim.apply_dot(u, e, DotType::ShangSun, 2);
                }
            }
        }
    }
}

/// 【碧蛟长刀】主动 50%: 对随机2敌武力攻击(70%，受武力)并施加溃逃1回合；已溃逃则延长1回合
pub struct BiJiaoChangDao;
impl TreasureBehavior for BiJiaoChangDao {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.phys_hit_t(u, e, 0.70, 0.0, gj_bonus, from_jinfan);
            if sim.u(e).alive() {
                if sim.u(e).has_dot_type(DotType::KuiTao) {
                    let old_t = sim.u(e).dots[DotType::KuiTao as usize].turns;
                    sim.um(e)
                        .set_dot(DotType::KuiTao, old_t + 1, u.side as u8, u.idx as u8);
                } else {
                    sim.apply_dot(u, e, DotType::KuiTao, 1);
                }
            }
        }
    }
}

/// 【红鸢弓】主动 50%: 对敌方前排和后排各随机1支发动武力攻击(90%，受武力)；只要1目标为异性则获60%连击1回合
pub struct HongYuanGong;
impl TreasureBehavior for HongYuanGong {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        let (t1, t2) = if sim.u(u).has_ctrl(CtrlType::HunLuan) {
            let ts_hy = sim.pick_targets(u, es, 2, false);
            (
                if ts_hy.len >= 1 {
                    Some(ts_hy.items[0])
                } else {
                    None
                },
                if ts_hy.len >= 2 {
                    Some(ts_hy.items[1])
                } else {
                    None
                },
            )
        } else {
            let mut ef = Pool::new();
            let mut eb = Pool::new();
            for &e in es.as_slice() {
                if sim.u(e).pos == Pos::Front {
                    ef.push(e);
                } else {
                    eb.push(e);
                }
            }
            let x1 = sim
                .rng
                .choose(if ef.is_empty() { es.as_slice() } else { ef.as_slice() });
            let x2 = sim
                .rng
                .choose(if eb.is_empty() { es.as_slice() } else { eb.as_slice() });
            (Some(x1), Some(x2))
        };
        if let Some(x1) = t1 {
            sim.phys_hit_t(u, x1, 0.90, 0.0, gj_bonus, from_jinfan);
        }
        if let Some(x2) = t2 {
            if sim.u(x2).alive() {
                sim.phys_hit_t(u, x2, 0.90, 0.0, gj_bonus, from_jinfan);
            }
        }
        let ug = sim.u(u).gender;
        let diff_g = t1.map_or(false, |x| sim.u(x).gender != ug)
            || t2.map_or(false, |x| sim.u(x).gender != ug);
        if diff_g {
            let dur1 = sim.ad(1);
            sim.um(u).add_temp(BuffKind::Combo, 0.60, dur1);
            sim.notify_buff_gained(u);
        }
    }
}

/// 【龙胆枪】主动 40%: 获15%兵力招降(受武智统和)2回合，并对随机2敌武力攻击(110%，受武力)
pub struct LongDanQiang;
impl TreasureBehavior for LongDanQiang {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let sc = stat_scale((sim.u(u).atk() + sim.u(u).intel() + sim.u(u).defense()) / 3.0);
        let dur2 = sim.ad(2);
        sim.um(u).add_temp(BuffKind::LifestealPhys, 0.15 * sc, dur2);
        sim.notify_buff_gained(u);
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.phys_hit_t(u, e, 1.10, 0.0, gj_bonus, from_jinfan);
        }
    }
}

/// 【养由基弓】主动 60%: 准备1回合，获15%武力暴击(叠3层)，分别对武力最低和兵力最低目标武力攻击(200%，受武力)
pub struct YangYouJiGong;
impl TreasureBehavior for YangYouJiGong {
    const IS_PREP: bool = true;
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        if sim.u(u).yangyouji_stacks < 3 {
            let uu = sim.um(u);
            uu.yangyouji_stacks += 1;
            uu.phys_crit_perm += 0.15;
        }
        let es = sim.enemies(u);
        if let Some(low_a) = sim.min_by_key(es, |x| x.atk()) {
            sim.phys_hit_t(u, low_a, 2.00, 0.0, gj_bonus, from_jinfan);
        }
        let es2 = sim.enemies(u);
        if let Some(low_h) = sim.min_by_key(es2, |x| x.hp) {
            sim.phys_hit_t(u, low_h, 2.00, 0.0, gj_bonus, from_jinfan);
        }
    }
}

/// 【火云刀】主动 50%: 转移自身全部减益给随机1敌并武力攻击(220%，受武力)
pub struct HuoYunDao;
impl TreasureBehavior for HuoYunDao {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        let e = sim.rng.choose(es.as_slice());
        let dcnt = sim.u(u).dot_count as usize;
        let mut snap = [(0u8, 0i8, 0u8, 0u8); DotType::COUNT];
        for i in 0..dcnt {
            let di = sim.u(u).dot_order[i];
            let sl = sim.u(u).dots[di as usize];
            snap[i] = (di, sl.turns, sl.src_side, sl.src_idx);
        }
        sim.um(u).clear_dots();
        for i in 0..dcnt {
            let (di, turns, ss, si) = snap[i];
            sim.um(e)
                .set_dot(DotType::ALL[di as usize], turns, ss, si);
        }
        sim.phys_hit_t(u, e, 2.20, 0.0, gj_bonus, from_jinfan);
    }
}

/// 【镇泣戟】主动 50%: 使兵力比最低敌方统率-42.4点2回合，并发动武力攻击(243.8%，受武力)
pub struct ZhenQiJi;
impl TreasureBehavior for ZhenQiJi {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        if let Some(e) = sim.min_by_key(es, |x| x.hp_ratio()) {
            sim.apply_nonctrl_debuff(u, e, BuffKind::DefDebuff, 42.4, 2);
            sim.phys_hit_t(u, e, 2.438, 0.0, gj_bonus, from_jinfan);
        }
    }
}

/// 【霸王枪】主动 55%: 对优先前排武力攻击(140%，受武力)并挂伤损1回合；若仅1目标伤+100%
pub struct BaWangQiang;
impl TreasureBehavior for BaWangQiang {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        let mut fs = Pool::new();
        for &e in es.as_slice() {
            if sim.u(e).pos == Pos::Front {
                fs.push(e);
            }
        }
        let pool = if fs.is_empty() { es } else { fs };
        let bonus = if pool.len == 1 { 1.00 } else { 0.0 };
        for &e in pool.as_slice() {
            sim.phys_hit_t(u, e, 1.40, bonus, gj_bonus, from_jinfan);
            sim.apply_dot(u, e, DotType::ShangSun, 1);
        }
    }
}

/// 【卅炼环刀】主动 43%/升橙50%: 对优先前排随机1敌武力攻击(179.2%/升橙225%，受武力)，获39.2%/升橙49%连击1回合
pub struct SaLianHuanDao;
impl TreasureBehavior for SaLianHuanDao {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let (rate, combo) = if tq(sim, TreasureId::SaLianHuanDao) == Quality::Orange {
            (2.25, 0.49)
        } else {
            (1.792, 0.392)
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            sim.phys_hit_t(u, ts.items[0], rate, 0.0, gj_bonus, from_jinfan);
        }
        let dur1 = sim.ad(1);
        sim.um(u).add_temp(BuffKind::Combo, combo, dur1);
        sim.notify_buff_gained(u);
    }
}

/// 【双头矛】主动 43%/升橙50%: 获22.2/升橙27.5武力1回合，对持续伤害敌方武力攻击(110.8%/升橙138%，受武力)
pub struct ShuangTouMao;
impl TreasureBehavior for ShuangTouMao {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let (atk_b, rate) = if tq(sim, TreasureId::ShuangTouMao) == Quality::Orange {
            (27.5, 1.38)
        } else {
            (22.2, 1.108)
        };
        let dur1 = sim.ad(1);
        sim.um(u).add_temp(BuffKind::AtkFlat, atk_b, dur1);
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            if sim.u(e).has_dot() {
                sim.phys_hit_t(u, e, rate, 0.0, gj_bonus, from_jinfan);
            }
        }
    }
}

/// 【宝雕弓】主动 43%/升橙50%: 对优先前排武力攻击(168%/升橙205%，受武力)
pub struct BaoDiaoGong;
impl TreasureBehavior for BaoDiaoGong {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let rate = if tq(sim, TreasureId::BaoDiaoGong) == Quality::Orange {
            2.05
        } else {
            1.68
        };
        let es = sim.enemies(u);
        let mut fs = Pool::new();
        for &e in es.as_slice() {
            if sim.u(e).pos == Pos::Front {
                fs.push(e);
            }
        }
        let pool = if fs.is_empty() { es } else { fs };
        for &e in pool.as_slice() {
            sim.phys_hit_t(u, e, rate, 0.0, gj_bonus, from_jinfan);
        }
    }
}

/// 【袖箭】主动 51%/升橙60%: 对随机1敌武力攻击(60.6%/升橙110%，受武力)并挂怯战1回合
pub struct XiuJian;
impl TreasureBehavior for XiuJian {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let rate = if tq(sim, TreasureId::XiuJian) == Quality::Orange {
            1.10
        } else {
            0.606
        };
        let es = sim.enemies(u);
        let e = sim.rng.choose(es.as_slice());
        sim.phys_hit_t(u, e, rate, 0.0, gj_bonus, from_jinfan);
        sim.apply_ctrl(u, e, CtrlType::QieZhan, 1);
    }
}

/// 【檀木弓】主动 36%/升紫40%/升橙50%: 对随机2敌武力攻击(80%/93%/112%，受武力)
pub struct TanMuGong;
impl TreasureBehavior for TanMuGong {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let rate = match tq(sim, TreasureId::TanMuGong) {
            Quality::Orange => 1.12,
            Quality::Purple => 0.93,
            Quality::Blue => 0.80,
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.phys_hit_t(u, e, rate, 0.0, gj_bonus, from_jinfan);
        }
    }
}

/// 【眉尖刀】主动 29%/升紫32%/升橙40%: 对随机2敌武力攻击(30%/38.5%/51%，受武力)并挂伤损1回合
pub struct MeiJianDao;
impl TreasureBehavior for MeiJianDao {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let rate = match tq(sim, TreasureId::MeiJianDao) {
            Quality::Orange => 0.51,
            Quality::Purple => 0.385,
            Quality::Blue => 0.30,
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.phys_hit_t(u, e, rate, 0.0, gj_bonus, from_jinfan);
            sim.apply_dot(u, e, DotType::ShangSun, 1);
        }
    }
}

/// 【铁胎弓】主动 43%/升紫48%/升橙60%: 获12%/14%/16.8%武力增伤1回合，并对随机1敌武力攻击(75%/87%/106%，受武力)
pub struct TieTaiGong;
impl TreasureBehavior for TieTaiGong {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let (buff, rate) = match tq(sim, TreasureId::TieTaiGong) {
            Quality::Orange => (0.168, 1.06),
            Quality::Purple => (0.14, 0.87),
            Quality::Blue => (0.12, 0.75),
        };
        let dur1 = sim.ad(1);
        sim.um(u).add_temp(BuffKind::PhysDmgUp, buff, dur1);
        let es = sim.enemies(u);
        let e = sim.rng.choose(es.as_slice());
        sim.phys_hit_t(u, e, rate, 0.0, gj_bonus, from_jinfan);
    }
}

/// 【孔雀羽扇】主动 50%: 使随机2敌智力免伤-12.72%(整场，叠3层)，分别智力攻击(95.4%，受智力)
pub struct KongQueYuShan;
impl TreasureBehavior for KongQueYuShan {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        let dur2 = sim.ad(2);
        for &e in ts.as_slice() {
            if sim.u(e).alive() && sim.u(e).wuxie_turns == 0 {
                sim.um(e).kongque_debuff = (sim.u(e).kongque_debuff + 1).min(3);
                sim._hero_on_apply_special_debuff(u, e, dur2);
                sim._on_debuff_applied(u, e, false);
            }
            sim.int_hit_t(u, e, 0.954, 0.0, gj_bonus);
        }
    }
}

/// 【玉杯】主动 40%: 对随机2敌智力攻击(70%，受智力)；目标处控制则伤+140%，否则70%挂失策1回合
pub struct YuBei;
impl TreasureBehavior for YuBei {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            let ctrl = sim.u(e).is_controlled();
            sim.int_hit_t(
                u,
                e,
                0.70 * if ctrl { 2.40 } else { 1.0 },
                0.0,
                gj_bonus,
            );
            if !ctrl && sim.u(e).alive() && sim.rng.random() < 0.70 {
                sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
            }
        }
    }
}

/// 【韩信剑】主动 60%: 对敌方全体发动1次智力攻击(70%，受智力)；若目标处灼烧或中毒则伤害+60%
pub struct HanXinJian;
impl TreasureBehavior for HanXinJian {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            let bonus = if sim.u(e).has_dot_type(DotType::ZhuoShao)
                || sim.u(e).has_dot_type(DotType::ZhongDu)
            {
                0.60
            } else {
                0.0
            };
            sim.int_hit_t(u, e, 0.70, bonus, gj_bonus);
        }
    }
}

/// 【夜研铃】主动 40%: 对随机2敌智力攻击(120%，受智力)，并为伤兵最多友方恢复伤兵(150%，受智力)
pub struct YeYanLing;
impl TreasureBehavior for YeYanLing {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let al = sim.allies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.int_hit_t(u, e, 1.20, 0.0, gj_bonus);
        }
        if let Some(w) = sim.max_by_key(al, |x| x.wounded) {
            sim.apply_heal(u, w, 1.50, StatType::Int, false, 0.0);
        }
    }
}

/// 【鸿鹄羽扇】主动 40%: 获8%智力提高2回合，并对随机2敌智力攻击(140%，受智力)
pub struct HongHuYuShan;
impl TreasureBehavior for HongHuYuShan {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let dur2 = sim.ad(2);
        sim.um(u).add_temp(BuffKind::IntPct, 0.08, dur2);
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            sim.int_hit_t(u, e, 1.40, 0.0, gj_bonus);
        }
    }
}

/// 【双刃狂剑】主动 60%: 对敌全体发动1次武力(60%)+1次智力(60%)攻击
pub struct ShuangRenKuangJian;
impl TreasureBehavior for ShuangRenKuangJian {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            sim.phys_hit_t(u, e, 0.60, 0.0, gj_bonus, from_jinfan);
            if sim.u(e).alive() {
                sim.int_hit_t(u, e, 0.60, 0.0, gj_bonus);
            }
        }
    }
}

/// 【书法九势】主动 43%/升橙50%: 对敌全体智力攻击(78.4%/升橙93%，受智力)，40%挂28%/升橙33.5%承疗减少1回合
pub struct ShuFaJiuShi;
impl TreasureBehavior for ShuFaJiuShi {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let (rate, deb) = if tq(sim, TreasureId::ShuFaJiuShi) == Quality::Orange {
            (0.93, 0.335)
        } else {
            (0.784, 0.28)
        };
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            sim.int_hit_t(u, e, rate, 0.0, gj_bonus);
            if sim.u(e).alive() && sim.rng.random() < 0.40 {
                sim.apply_nonctrl_debuff(u, e, BuffKind::HealInDebuff, deb, 1);
            }
        }
    }
}

/// 【左氏春秋】主动 51%/升橙60%: 随机2敌8.96%/升橙11.2%免伤减少(受智力)1回合，并智力攻击(56%/升橙70%，受智力)
pub struct ZuoShiChunQiu;
impl TreasureBehavior for ZuoShiChunQiu {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let (deb_base, rate) = if tq(sim, TreasureId::ZuoShiChunQiu) == Quality::Orange {
            (0.112, 0.70)
        } else {
            (0.0896, 0.56)
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        let u_int = sim.u(u).intel();
        for &e in ts.as_slice() {
            sim.apply_nonctrl_debuff(
                u,
                e,
                BuffKind::DmgDownDebuff,
                deb_base * stat_scale(u_int),
                1,
            );
            sim.int_hit_t(u, e, rate, 0.0, gj_bonus);
        }
    }
}

/// 【战国策】主动 43%/升橙50%: 准备1回合，获10/升橙13.4先攻2回合，对处控制下敌方智力攻击(250%/升橙335%，受智力)
pub struct ZhanGuoCe;
impl TreasureBehavior for ZhanGuoCe {
    const IS_PREP: bool = true;
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let (spd, rate) = if tq(sim, TreasureId::ZhanGuoCe) == Quality::Orange {
            (13.4, 3.35)
        } else {
            (10.0, 2.50)
        };
        let dur2 = sim.ad(2);
        sim.um(u).add_temp(BuffKind::SpdFlat, spd, dur2);
        let es = sim.enemies(u);
        for &e in es.as_slice() {
            if sim.u(e).is_controlled() {
                sim.int_hit_t(u, e, rate, 0.0, gj_bonus);
            }
        }
    }
}

/// 【玄白棋子】主动 43%/升橙50%: 50%对随机2敌智力攻击(133%/升橙162%，受智力)；50%为随机2友恢复伤兵(166.2%/升橙205%，受智力)
pub struct XuanBaiQiZi;
impl TreasureBehavior for XuanBaiQiZi {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let (dmg_r, heal_r) = if tq(sim, TreasureId::XuanBaiQiZi) == Quality::Orange {
            (1.62, 2.05)
        } else {
            (1.33, 1.662)
        };
        if sim.rng.random() < 0.50 {
            let es = sim.enemies(u);
            let ts = sim.pick_targets(u, es, 2, false);
            for &e in ts.as_slice() {
                sim.int_hit_t(u, e, dmg_r, 0.0, gj_bonus);
            }
        } else {
            let al = sim.allies(u);
            let mut dst = [URef { side: 0, idx: 0 }; 2];
            let cnt = sim.rng.sample_copy(al.as_slice(), 2, &mut dst);
            for i in 0..cnt {
                sim.apply_heal(u, dst[i], heal_r, StatType::Int, false, 0.0);
            }
        }
    }
}

/// 【尚书】主动 36%/升紫40%/升橙50%: 对随机2敌智力攻击(50%/58%/70%，受智力)并挂10%/12%/15%智力增伤减少(受智力)1回合
pub struct ShangShu;
impl TreasureBehavior for ShangShu {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let (rate, deb_base) = match tq(sim, TreasureId::ShangShu) {
            Quality::Orange => (0.70, 0.15),
            Quality::Purple => (0.58, 0.12),
            Quality::Blue => (0.50, 0.10),
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        let u_int = sim.u(u).intel();
        for &e in ts.as_slice() {
            sim.int_hit_t(u, e, rate, 0.0, gj_bonus);
            sim.apply_nonctrl_debuff(
                u,
                e,
                BuffKind::IntDmgUpDebuff,
                deb_base * stat_scale(u_int),
                1,
            );
        }
    }
}

/// 【八面汉剑】主动 50%: 使自身获50%援护1回合，并指挥武力最高友方对随机敌发动4次武力攻击(39.2%，受武力，独立目标)
pub struct BaMianHanJian;
impl TreasureBehavior for BaMianHanJian {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let dur1 = sim.ad(1);
        sim.um(u).add_temp(BuffKind::AidChance, 0.50, dur1);
        sim.notify_buff_gained(u);
        let al = sim.allies(u);
        if let Some(top_a) = sim.max_by_key(al, |x| x.atk()) {
            for _ in 0..4 {
                let es_now = sim.enemies(u);
                if !es_now.is_empty() && sim.u(top_a).alive() {
                    let e = sim.rng.choose(es_now.as_slice());
                    sim.deal_damage(top_a, e, 0.392, DmgParams::skill(DmgType::Phys));
                }
            }
        }
    }
}

/// 【黄金帅甲】主动 60%: 准备1回合，使自身获24.2%免伤增加(受统率)和55%援护，持续2回合
pub struct HuangJinShuaiJia;
impl TreasureBehavior for HuangJinShuaiJia {
    const IS_PREP: bool = true;
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let dr = 0.242 * stat_scale(sim.u(u).defense());
        let dur2 = sim.ad(2);
        {
            let uu = sim.um(u);
            uu.add_temp(BuffKind::DmgDown, dr, dur2);
            uu.add_temp(BuffKind::AidChance, 0.55, dur2);
        }
        sim.notify_buff_gained(u);
    }
}

/// 【节钺】主动 50%: 使1-2敌挑衅、免伤-30%1回合；若已控则自身承疗+25%(受统率)2回合
pub struct JieYue;
impl TreasureBehavior for JieYue {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let k = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
        let ts = sim.pick_targets(u, es, k, false);
        let u_def = sim.u(u).defense();
        let dur2 = sim.ad(2);
        for &e in ts.as_slice() {
            let was_ctrl = sim.u(e).is_controlled();
            sim.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
            sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.30, 1);
            if was_ctrl {
                sim.um(u)
                    .add_temp(BuffKind::HealIn, 0.25 * stat_scale(u_def), dur2);
            }
        }
    }
}

/// 【睚眦枪】主动 50%: 获20%反刃反计2回合，使随机1-2敌挑衅1回合(不受内讧、混乱影响)
pub struct YaZiQiang;
impl TreasureBehavior for YaZiQiang {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let dur2 = sim.ad(2);
        {
            let uu = sim.um(u);
            uu.add_temp(BuffKind::ReflectPhys, 0.20, dur2);
            uu.add_temp(BuffKind::ReflectInt, 0.20, dur2);
        }
        let es = sim.enemies(u);
        let k = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
        let ts = sim.pick_targets(u, es, k, false);
        for &e in ts.as_slice() {
            sim.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
        }
    }
}

/// 【焚天琴】主动 55%: 对随机1-2敌施加灼烧2回合；若目标已处灼烧则获22.6%智力暴击和暴击伤害2回合
pub struct FenTianQin;
impl TreasureBehavior for FenTianQin {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let k = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
        let ts = sim.pick_targets(u, es, k, false);
        let dur2 = sim.ad(2);
        for &e in ts.as_slice() {
            if sim.u(e).has_dot_type(DotType::ZhuoShao) {
                {
                    let uu = sim.um(u);
                    uu.add_temp(BuffKind::IntCrit, 0.226, dur2);
                    uu.add_temp(BuffKind::CritDmg, 0.226, dur2);
                }
                sim.notify_buff_gained(u);
            }
            sim.apply_dot(u, e, DotType::ZhuoShao, 2);
        }
    }
}

/// 【燧象带钩】主动 50%: 令武力最高友方对随机2敌武力攻击(92%，受其武力+携带者智力)
pub struct SuiXiangDaiGou;
impl TreasureBehavior for SuiXiangDaiGou {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        let es = sim.enemies(u);
        if let Some(top_a) = sim.max_by_key(al, |x| x.atk()) {
            let ts = sim.pick_targets(u, es, 2, false);
            let r = 0.92 * stat_scale(sim.u(u).intel());
            for &e in ts.as_slice() {
                if sim.u(top_a).alive() {
                    sim.deal_damage(top_a, e, r, DmgParams::skill(DmgType::Phys));
                }
            }
        }
    }
}

/// 【百辟刀令】主动 50%: 自身和武力最高友方获10%武力提高、30%武力增伤增加，持续1回合
pub struct BaiPiDaoLing;
impl TreasureBehavior for BaiPiDaoLing {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        if let Some(top_a) = sim.max_by_key(al, |x| x.atk()) {
            let dur1 = sim.ad(1);
            let targets: &[URef] = if top_a == u { &[u] } else { &[u, top_a] };
            for &a in targets {
                {
                    let au = sim.um(a);
                    au.add_temp(BuffKind::AtkPct, 0.10, dur1);
                    au.add_temp(BuffKind::PhysDmgUp, 0.30, dur1);
                }
                sim.notify_buff_gained(a);
            }
        }
    }
}

/// 【项羽刀】主动 50%: 自身获70点武力和统率、20%免伤，陷入混乱1回合
pub struct XiangYuDao;
impl TreasureBehavior for XiangYuDao {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let dur1 = sim.ad(1);
        {
            let uu = sim.um(u);
            uu.add_temp(BuffKind::AtkFlat, 70.0, dur1);
            uu.add_temp(BuffKind::DefFlat, 70.0, dur1);
            uu.add_temp(BuffKind::DmgDown, 0.20, dur1);
        }
        sim.notify_buff_gained(u);
        sim.apply_ctrl(u, u, CtrlType::HunLuan, 1);
    }
}

/// 【伏波长鞭】主动 50%: 使敌方前排全部陷入10%统率降低(受统率)1回合，并为伤兵最多2友方恢复兵力(110%，受统率)
pub struct FuBoChangBian;
impl TreasureBehavior for FuBoChangBian {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let al = sim.allies(u);
        let mut fs = Pool::new();
        for &e in es.as_slice() {
            if sim.u(e).pos == Pos::Front {
                fs.push(e);
            }
        }
        let pool = if fs.is_empty() { es } else { fs };
        let u_def = sim.u(u).defense();
        for &e in pool.as_slice() {
            sim.apply_nonctrl_debuff(
                u,
                e,
                BuffKind::DefPctDebuff,
                0.10 * stat_scale(u_def),
                1,
            );
        }
        let mut al_s = al;
        sim.sort_pool_desc(&mut al_s, |x| x.wounded);
        for &a in al_s.as_slice().iter().take(2) {
            sim.apply_heal(u, a, 1.10, StatType::Def, false, 0.0);
        }
    }
}

/// 【覆舟铁鞭】主动 45%: 对随机1优先前排友方武力攻击(126%，受统率)，使随机2敌30%(受统率)挂失策和怯战1回合
pub struct FuZhouTieBian;
impl TreasureBehavior for FuZhouTieBian {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        let es = sim.enemies(u);
        let mut af = Pool::new();
        for &a in al.as_slice() {
            if sim.u(a).pos == Pos::Front {
                af.push(a);
            }
        }
        let pool = if af.is_empty() { al } else { af };
        if !pool.is_empty() {
            let pick = sim.rng.choose(pool.as_slice());
            let mut dp = DmgParams::skill(DmgType::Phys);
            dp.use_def_as_atk = true;
            sim.deal_damage(u, pick, 1.26, dp);
        }
        let p = (0.30 * stat_scale(sim.u(u).defense())).min(0.90);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            if sim.rng.random() < p {
                sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                sim.apply_ctrl(u, e, CtrlType::QieZhan, 1);
            }
        }
    }
}

/// 【纸人草马】主动 40%: 对随机2敌挂2回合中毒+1回合灼烧；若已有持续伤则智力攻击(57.6%，受智力)并挂1回合妖术
pub struct ZhiRenCaoMa;
impl TreasureBehavior for ZhiRenCaoMa {
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            let had = sim.u(e).has_dot();
            sim.apply_dot(u, e, DotType::ZhongDu, 2);
            sim.apply_dot(u, e, DotType::ZhuoShao, 1);
            if had {
                sim.int_hit_t(u, e, 0.576, 0.0, gj_bonus);
                sim.apply_dot(u, e, DotType::YaoShu, 1);
            }
        }
    }
}

/// 【明月珰】主动 38%/升橙59%: 分别使敌方1男1女陷入失策1回合
pub struct MingYueDang;
impl TreasureBehavior for MingYueDang {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        let mut ms = Pool::new();
        let mut fs = Pool::new();
        for &e in es.as_slice() {
            if sim.u(e).gender == Gender::M {
                ms.push(e);
            } else {
                fs.push(e);
            }
        }
        if !ms.is_empty() {
            let e = sim.rng.choose(ms.as_slice());
            sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
        }
        if !fs.is_empty() {
            let e = sim.rng.choose(fs.as_slice());
            sim.apply_ctrl(u, e, CtrlType::ShiCe, 1);
        }
    }
}

/// 【缚将索】主动 28%/升紫35%/升橙50%: 使武力最高敌方陷入怯战1回合
pub struct FuJiangSuo;
impl TreasureBehavior for FuJiangSuo {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let es = sim.enemies(u);
        if let Some(e) = sim.max_by_key(es, |x| x.atk()) {
            sim.apply_ctrl(u, e, CtrlType::QieZhan, 1);
        }
    }
}

/// 【屯田令】主动 45%: 恢复随机2友兵力(130%，受智力)；目标兵力≥50%则获10%增伤(受智力)2回合
pub struct TunTianLing;
impl TreasureBehavior for TunTianLing {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        let mut dst = [URef { side: 0, idx: 0 }; 2];
        let cnt = sim.rng.sample_copy(al.as_slice(), 2, &mut dst);
        let u_int = sim.u(u).intel();
        let dur2 = sim.ad(2);
        for i in 0..cnt {
            let a = dst[i];
            sim.apply_heal(u, a, 1.30, StatType::Int, false, 0.0);
            if sim.u(a).hp_ratio() >= 0.50 {
                sim.um(a)
                    .add_temp(BuffKind::DmgUp, 0.10 * stat_scale(u_int), dur2);
                sim.notify_buff_gained(a);
            }
        }
    }
}

/// 【漆木书帙】主动 50%: 准备1回合，驱散我方全体2个负面，并为伤兵最多友方恢复伤兵(322%，受智力)
pub struct QiMuShuZhi;
impl TreasureBehavior for QiMuShuZhi {
    const IS_PREP: bool = true;
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        for &a in al.as_slice() {
            sim.um(a).cleanse(2, false);
        }
        if let Some(w) = sim.max_by_key(al, |x| x.wounded) {
            sim.apply_heal(u, w, 3.22, StatType::Int, false, 0.0);
        }
    }
}

/// 【卧龙丹】主动 50%: 伤兵最多2友获15%承疗增加2回合，并恢复兵力(100%，受智力)
pub struct WoLongDan;
impl TreasureBehavior for WoLongDan {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        let mut al_s = al;
        sim.sort_pool_desc(&mut al_s, |x| x.wounded);
        let dur2 = sim.ad(2);
        for &a in al_s.as_slice().iter().take(2) {
            sim.um(a).add_temp(BuffKind::HealIn, 0.15, dur2);
            sim.apply_heal(u, a, 1.00, StatType::Int, false, 0.0);
            sim.notify_buff_gained(a);
        }
    }
}

/// 【祛疾符水】主动 50%: 清除我方全体1个持续伤害或异常状态；若无则恢复兵力(117.8%，受智力)
pub struct QuJiFuShui;
impl TreasureBehavior for QuJiFuShui {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        for &a in al.as_slice() {
            if sim.um(a).cleanse(1, true) == 0 {
                sim.apply_heal(u, a, 1.178, StatType::Int, false, 0.0);
            }
        }
    }
}

/// 【麻沸散】主动 50%: 准备1回合，对2友施加麻沸2回合，其中伤兵较多者承疗+15%(受智力)2回合并恢复(240%，受智力)
pub struct MaFeiSan;
impl TreasureBehavior for MaFeiSan {
    const IS_PREP: bool = true;
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let al = sim.allies(u);
        let mut al_s = al;
        sim.sort_pool_desc(&mut al_s, |x| x.wounded);
        let dur2 = sim.ad(2);
        for &a in al_s.as_slice().iter().take(2) {
            let au = sim.um(a);
            au.mafei_turns = au.mafei_turns.max(dur2);
        }
        if !al_s.is_empty() {
            let t0 = al_s.items[0];
            let hi = 0.15 * stat_scale(sim.u(u).intel());
            sim.um(t0).add_temp(BuffKind::HealIn, hi, dur2);
            sim.apply_heal(u, t0, 2.40, StatType::Int, false, 0.0);
        }
    }
}

/// 【诗经】主动 43%/升橙50%: 为伤兵最多2友恢复伤兵(121.8%/升橙148%，受智力)
pub struct ShiJing;
impl TreasureBehavior for ShiJing {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let hr = if tq(sim, TreasureId::ShiJing) == Quality::Orange {
            1.48
        } else {
            1.218
        };
        let al = sim.allies(u);
        let mut al_s = al;
        sim.sort_pool_desc(&mut al_s, |x| x.wounded);
        for &a in al_s.as_slice().iter().take(2) {
            sim.apply_heal(u, a, hr, StatType::Int, false, 0.0);
        }
    }
}

/// 【青铜爵】主动 32.5%/升紫36%/升橙45%: 为随机2友恢复伤兵(100%/116%/140%，受智力)
pub struct QingTongJue;
impl TreasureBehavior for QingTongJue {
    fn exec_active(sim: &mut BattleSim, u: URef, _gj_bonus: f64, _from_jinfan: bool) {
        let hr = match tq(sim, TreasureId::QingTongJue) {
            Quality::Orange => 1.40,
            Quality::Purple => 1.16,
            Quality::Blue => 1.00,
        };
        let al = sim.allies(u);
        let mut dst = [URef { side: 0, idx: 0 }; 2];
        let cnt = sim.rng.sample_copy(al.as_slice(), 2, &mut dst);
        for i in 0..cnt {
            sim.apply_heal(u, dst[i], hr, StatType::Int, false, 0.0);
        }
    }
}
