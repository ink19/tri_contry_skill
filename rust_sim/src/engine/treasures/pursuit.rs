//! 追击类宝物实现（13 件），每件宝物为一个零大小结构体并实现 [`TreasureBehavior`]。

use super::behavior::TreasureBehavior;
use super::tq;
use crate::engine::{stat_scale, BattleSim, DmgParams, URef};
use crate::ids::{BuffKind, CtrlType, DmgType, DotType, Quality, StatType, TreasureId};

/// 【横江刀】追击 30%: 普攻后对随机目标武力攻击(40%，受武力)；控制下伤+200%，否则70%挂怯战1回合
pub struct HengJiangDao;
impl TreasureBehavior for HengJiangDao {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if es.is_empty() {
            return;
        }
        let e = sim.rng.choose(es.as_slice());
        let ctrl = sim.u(e).is_controlled();
        let r = 0.40 * if ctrl { 3.0 } else { 1.0 };
        sim.deal_damage(u, e, r, DmgParams::skill(DmgType::Phys));
        if !sim.u(e).is_controlled() && sim.rng.random() < 0.70 {
            sim.apply_ctrl(u, e, CtrlType::QieZhan, 1);
        }
    }
}

/// 【虎头湛金枪】追击 20%: 普攻后获15%武力暴击(受武力)1回合，并随机1敌武力攻击(120%，受武力)
pub struct HuTouZhanJinQiang;
impl TreasureBehavior for HuTouZhanJinQiang {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if es.is_empty() {
            return;
        }
        let add = 0.15 * stat_scale(sim.u(u).atk());
        sim.um(u).add_temp(BuffKind::PhysCrit, add, 1);
        let e = sim.rng.choose(es.as_slice());
        sim.deal_damage(u, e, 1.20, DmgParams::skill(DmgType::Phys));
    }
}

/// 【铁脊蛇矛】追击 30%: 普攻后对兵力比最高敌武力攻击(70%，受武力)；已持续伤则增伤-8%(受武力)1回合，否则挂伤损
pub struct TieJiSheMao;
impl TreasureBehavior for TieJiSheMao {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if let Some(e) = sim.max_by_key(es, |x| x.hp_ratio()) {
            sim.deal_damage(u, e, 0.70, DmgParams::skill(DmgType::Phys));
            if sim.u(e).has_dot() {
                let uatk = sim.u(u).atk();
                sim.apply_nonctrl_debuff(
                    u,
                    e,
                    BuffKind::DmgUpDebuff,
                    0.08 * stat_scale(uatk),
                    1,
                );
            } else {
                sim.apply_dot(u, e, DotType::ShangSun, 1);
            }
        }
    }
}

/// 【义从弓】追击 30%: 普攻后随机1敌免伤-16%1回合，并武力攻击(75%，受武力)
pub struct YiCongGong;
impl TreasureBehavior for YiCongGong {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if es.is_empty() {
            return;
        }
        let e = sim.rng.choose(es.as_slice());
        sim.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.16, 1);
        sim.deal_damage(u, e, 0.75, DmgParams::skill(DmgType::Phys));
    }
}

/// 【定北枪】追击 20%: 普攻后对随机2敌武力攻击(82%，受武力)；若已处伤损则附加50%暴击
pub struct DingBeiQiang;
impl TreasureBehavior for DingBeiQiang {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 2, false);
        for &e in ts.as_slice() {
            let mut dp = DmgParams::skill(DmgType::Phys);
            dp.extra_crit = if sim.u(e).has_dot_type(DotType::ShangSun) {
                0.50
            } else {
                0.0
            };
            sim.deal_damage(u, e, 0.82, dp);
        }
    }
}

/// 【截头大刀】追击 25%: 普攻后对优先前排随机1敌武力攻击(130%，受武力)，双方兵力越接近增伤越多(0%-60%)
pub struct JieTouDaDao;
impl TreasureBehavior for JieTouDaDao {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            let e = ts.items[0];
            let bonus = 0.60 * (1.0 - (sim.u(u).hp_ratio() - sim.u(e).hp_ratio()).abs());
            let mut dp = DmgParams::skill(DmgType::Phys);
            dp.extra_dmg_up = bonus;
            sim.deal_damage(u, e, 1.30, dp);
        }
    }
}

/// 【虎步弓】追击 30%: 普攻后对随机1支敌方部队发动1次武力攻击(伤害率89.2%，受武力)，若其为敌方武力最高，则额外发动1次(89.2%，受武力)
pub struct HuBuGong;
impl TreasureBehavior for HuBuGong {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if es.is_empty() {
            return;
        }
        let e = sim.rng.choose(es.as_slice());
        let top_a = sim.max_by_key(es, |x| x.atk());
        sim.deal_damage(u, e, 0.892, DmgParams::skill(DmgType::Phys));
        if top_a == Some(e) && sim.u(e).alive() {
            sim.deal_damage(u, e, 0.892, DmgParams::skill(DmgType::Phys));
        }
    }
}

/// 【驱虎策】追击 20%: 普攻后对随机1敌智力攻击(66%，受智力)，50%几率挂混乱1回合
pub struct QuHuCe;
impl TreasureBehavior for QuHuCe {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let es = sim.enemies(u);
        if es.is_empty() {
            return;
        }
        let e = sim.rng.choose(es.as_slice());
        sim.deal_damage(u, e, 0.66, DmgParams::skill(DmgType::Int));
        if sim.rng.random() < 0.50 {
            sim.apply_ctrl(u, e, CtrlType::HunLuan, 1);
        }
    }
}

/// 【狂歌戟】追击 25%: 普攻后对1支伤兵最多友方释放2层抵御1回合；若已有抵御则改为恢复兵力(180%，受武力)
pub struct KuangGeJi;
impl TreasureBehavior for KuangGeJi {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        if let Some(best) = sim.max_by_key(al, |x| x.wounded) {
            if sim.u(best).resist_stacks > 0 {
                sim.apply_heal(u, best, 1.80, StatType::Atk, false, 0.0);
            } else {
                let bu = sim.um(best);
                bu.resist_stacks += 2;
                bu.resist_turns = 1;
            }
        }
    }
}

/// 【天香扇】追击 35%: 普攻后驱散敌方随机1支优先前排1个强化状态，自带宝物获16.6%主动概率增加1回合
pub struct TianXiangShan;
impl TreasureBehavior for TianXiangShan {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        sim.um(u).add_temp(BuffKind::InnateProb, 0.166, 1);
    }
}

/// 【擘张弩】追击 21%/升橙25%: 普攻后对随机1敌武力攻击(76.4%/升橙93%，受武力)；目标无负面则伤+60%
pub struct BoZhangNu;
impl TreasureBehavior for BoZhangNu {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let base_r = if tq(sim, TreasureId::BoZhangNu) == Quality::Orange {
            0.93
        } else {
            0.764
        };
        let es = sim.enemies(u);
        if es.is_empty() {
            return;
        }
        let e = sim.rng.choose(es.as_slice());
        let r = base_r * if !sim.u(e).has_debuff() { 1.60 } else { 1.0 };
        sim.deal_damage(u, e, r, DmgParams::skill(DmgType::Phys));
    }
}

/// 【日月双刀】追击 17%/升橙20%: 普攻后对优先前排随机1敌武力(145.6%/升橙182%)+智力(145.6%/升橙182%)攻击
pub struct RiYueShuangDao;
impl TreasureBehavior for RiYueShuangDao {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let r = if tq(sim, TreasureId::RiYueShuangDao) == Quality::Orange {
            1.82
        } else {
            1.456
        };
        let es = sim.enemies(u);
        let ts = sim.pick_targets(u, es, 1, true);
        if !ts.is_empty() {
            let e = ts.items[0];
            sim.deal_damage(u, e, r, DmgParams::skill(DmgType::Phys));
            if sim.u(e).alive() {
                sim.deal_damage(u, e, r, DmgParams::skill(DmgType::Int));
            }
        }
    }
}

/// 【钢鞭】追击 25%/升紫28%/升橙35%: 普攻后对随机目标1-2次武力攻击(36%/42%/50%，受武力)
pub struct GangBian;
impl TreasureBehavior for GangBian {
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {
        let r = match tq(sim, TreasureId::GangBian) {
            Quality::Orange => 0.50,
            Quality::Purple => 0.42,
            Quality::Blue => 0.36,
        };
        let hits = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
        for _ in 0..hits {
            let es_now = sim.enemies(u);
            if !es_now.is_empty() {
                let e = sim.rng.choose(es_now.as_slice());
                sim.deal_damage(u, e, r, DmgParams::skill(DmgType::Phys));
            }
        }
    }
}
