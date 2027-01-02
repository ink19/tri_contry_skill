//! 被动与指挥类宝物实现（49 件），每件宝物为一个零大小结构体并实现 [`TreasureBehavior`]。

use super::behavior::TreasureBehavior;
use super::tq;
use crate::engine::{stat_scale, BattleSim, DmgParams, Pool, URef};
use crate::ids::{BuffKind, CtrlType, DmgType, DotType, Gender, Pos, Quality, StatType, TreasureId};

/// 【云尘双枪】被动 100%: 连击+25%，暴伤+20%；普攻后28%几率对随机1敌武力攻击(30%，受武力)
pub struct YunChenShuangQiang;
impl TreasureBehavior for YunChenShuangQiang {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let uu = sim.um(u);
        uu.combo_perm += 0.25;
        uu.crit_dmg_perm += 0.20;
    }
    fn on_normal_after_src(sim: &mut BattleSim, u: URef, _others: Pool, _dmg: f64) {
        if sim.rng.random() < 0.28 {
            let es_now = sim.enemies(u);
            if !es_now.is_empty() {
                let e = sim.rng.choose(es_now.as_slice());
                sim.deal_damage(u, e, 0.30, DmgParams::skill(DmgType::Phys));
            }
        }
    }
}

/// 【古锭刀】被动 100%: 连击+25%；每5次普攻额外对兵力最低敌武力攻击(60%，受武力)，35%(受统率)挂难愈1回合
pub struct GuDingDao;
impl TreasureBehavior for GuDingDao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).combo_perm += 0.25;
    }
    fn on_normal_after_src(sim: &mut BattleSim, u: URef, _others: Pool, _dmg: f64) {
        sim.um(u).guding_atk_cnt += 1;
        if sim.u(u).guding_atk_cnt % 5 == 0 {
            let es_now = sim.enemies(u);
            if let Some(low) = sim.min_by_key(es_now, |x| x.hp) {
                sim.deal_damage(u, low, 0.60, DmgParams::skill(DmgType::Phys));
                let p = (0.35 * stat_scale(sim.u(u).defense())).min(1.0);
                if sim.rng.random() < p {
                    sim.apply_hard_heal(u, low, 1);
                }
            }
        }
    }
}

/// 【游侠双戟】被动 100%: 连击+25%；普攻对其他敌方产生35%溅射伤害
pub struct YouXiaShuangJi;
impl TreasureBehavior for YouXiaShuangJi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).combo_perm += 0.25;
    }
    fn on_normal_after_src(sim: &mut BattleSim, u: URef, others: Pool, dmg: f64) {
        if !others.is_empty() && dmg > 0.0 {
            for &o in others.as_slice() {
                sim._apply_hp_loss(u, o, dmg * 0.35);
            }
        }
    }
}

/// 【飞将紫金冠】被动 100%: 连击+20%；普攻后30%几率额外对优先前排随机1敌武力攻击(80%，受武力)
pub struct FeiJiangZiJinGuan;
impl TreasureBehavior for FeiJiangZiJinGuan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).combo_perm += 0.20;
    }
    fn on_normal_after_src(sim: &mut BattleSim, u: URef, _others: Pool, _dmg: f64) {
        if sim.rng.random() < 0.30 {
            let es_now = sim.enemies(u);
            let picked = sim.pick_targets(u, es_now, 1, true);
            if !picked.is_empty() {
                sim.deal_damage(u, picked.items[0], 0.80, DmgParams::skill(DmgType::Phys));
            }
        }
    }
}

/// 【传国玉玺】被动 100%: 武力、智力、统率+20点；普攻阶段和主动阶段行动前均有30%几率清自身1层负面
pub struct ChuanGuoYuXi;
impl TreasureBehavior for ChuanGuoYuXi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let uu = sim.um(u);
        uu.perm_atk += 20.0;
        uu.perm_int += 20.0;
        uu.perm_def += 20.0;
    }
    fn before_action_cleanse(sim: &mut BattleSim, u: URef) {
        if sim.rng.random() < 0.30 {
            sim.um(u).cleanse(1, false);
        }
    }
}

/// 【通天冠】被动 100%: 自身武力、统率、智力+16/升紫22.5/升橙32点
pub struct TongTianGuan;
impl TreasureBehavior for TongTianGuan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let v = match tq(sim, TreasureId::TongTianGuan) {
            Quality::Orange => 32.0,
            Quality::Purple => 22.5,
            Quality::Blue => 16.0,
        };
        let uu = sim.um(u);
        uu.perm_atk += v;
        uu.perm_int += v;
        uu.perm_def += v;
    }
}

/// 【貔貅罐】被动 100%: 最高属性+20/升橙41点，兵力首次低于50%/升橙67%时获镇定2回合
pub struct PiXiuGuan;
impl TreasureBehavior for PiXiuGuan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let v = if tq(sim, TreasureId::PiXiuGuan) == Quality::Orange {
            41.0
        } else {
            20.0
        };
        let a = sim.u(u).atk();
        let ii = sim.u(u).intel();
        let d = sim.u(u).defense();
        let uu = sim.um(u);
        if a >= ii && a >= d {
            uu.perm_atk += v;
        } else if ii >= d {
            uu.perm_int += v;
        } else {
            uu.perm_def += v;
        }
    }
    fn on_hp_threshold(sim: &mut BattleSim, u: URef, r: f64) {
        let thr = if tq(sim, TreasureId::PiXiuGuan) == Quality::Orange {
            0.67
        } else {
            0.50
        };
        if !sim.u(u).pixiu_triggered && r < thr {
            {
                let uu = sim.um(u);
                uu.pixiu_triggered = true;
                uu.calm_turns = uu.calm_turns.max(2);
                uu.clear_ctrls();
            }
            sim.notify_buff_gained(u);
        }
    }
}

/// 【天子冕】被动 100%: 统率+30点；受到低于自身8%最大可携带兵力的技能伤时下次受技能伤-20%，否则恢复伤兵(50%，受统率)
pub struct TianZiMian;
impl TreasureBehavior for TianZiMian {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).perm_def += 30.0;
    }
    fn on_damaged(sim: &mut BattleSim, _src: URef, tgt: URef, p: DmgParams, actual: f64) {
        if p.is_skill {
            if actual < sim.u(tgt).max_hp * 0.08 {
                sim.um(tgt).tianzimi_next_dr = true;
            } else {
                sim.apply_heal(tgt, tgt, 0.50, StatType::Def, false, 0.0);
            }
        }
    }
}

/// 【西园校尉印】被动 100%: 统率+12%；主动前指挥武最高与智最高友方分别武力/智力攻击(70%)
pub struct XiYuanXiaoWeiYin;
impl TreasureBehavior for XiYuanXiaoWeiYin {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).base_def *= 1.12;
    }
    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {
        if !sim.enemies(u).is_empty() {
            let al = sim.allies(u);
            if let Some(top_a) = sim.max_by_key(al, |x| x.atk()) {
                let es = sim.enemies(u);
                if !es.is_empty() {
                    let e = sim.rng.choose(es.as_slice());
                    sim.deal_damage(top_a, e, 0.70, DmgParams::skill(DmgType::Phys));
                }
            }
            let es2 = sim.enemies(u);
            if !es2.is_empty() {
                let al2 = sim.allies(u);
                if let Some(top_i) = sim.max_by_key(al2, |x| x.intel()) {
                    let e = sim.rng.choose(es2.as_slice());
                    sim.deal_damage(top_i, e, 0.70, DmgParams::skill(DmgType::Int));
                }
            }
        }
    }
}

/// 【先锋铠】被动 100%: 处前排时统率+15/升橙28.5点，每回合开始50%/升橙80%获1-2层抵御1回合
pub struct XianFengKai;
impl TreasureBehavior for XianFengKai {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        if sim.u(u).pos == Pos::Front {
            let d = if tq(sim, TreasureId::XianFengKai) == Quality::Orange {
                28.5
            } else {
                15.0
            };
            sim.um(u).perm_def += d;
        }
    }
    fn start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        let p = if tq(sim, TreasureId::XianFengKai) == Quality::Orange {
            0.80
        } else {
            0.50
        };
        if sim.rng.random() < p {
            let add = if sim.rng.gen_range(2) == 0 { 1 } else { 2 };
            let uu = sim.um(u);
            uu.resist_stacks += add;
            uu.resist_turns = 1;
        }
    }
}

/// 【丹心石】被动 100%: 自身承疗+13.2%/升橙19.4%，主动阶段行动后恢复伤兵(49.8%/升橙73%，受统率)
pub struct DanXinShi;
impl TreasureBehavior for DanXinShi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let hi = if tq(sim, TreasureId::DanXinShi) == Quality::Orange {
            0.194
        } else {
            0.132
        };
        sim.um(u).heal_in_perm += hi;
    }
    fn on_active_phase_post(sim: &mut BattleSim, u: URef) {
        let hr = if tq(sim, TreasureId::DanXinShi) == Quality::Orange {
            0.73
        } else {
            0.498
        };
        sim.apply_heal(u, u, hr, StatType::Def, false, 0.0);
    }
}

/// 【青罗伞】被动 100%: 承疗+20%，受普攻后16%使随机1友获26%增伤(受统率)1回合(每回合限1次)
pub struct QingLuoSan;
impl TreasureBehavior for QingLuoSan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).heal_in_perm += 0.20;
    }
    fn on_normal_hit_tgt(sim: &mut BattleSim, tgt: URef) {
        if sim.u(tgt).qingluo_used_turn != sim.turn && sim.rng.random() < 0.16 {
            sim.um(tgt).qingluo_used_turn = sim.turn;
            let al_t = sim.allies(tgt);
            if !al_t.is_empty() {
                let a = sim.rng.choose(al_t.as_slice());
                let tdef = sim.u(tgt).defense();
                sim.um(a)
                    .add_temp(BuffKind::DmgUp, 0.26 * stat_scale(tdef), 1);
                sim.notify_buff_gained(a);
            }
        }
    }
}

/// 【昭武盔】被动 100%: 统率+(11%/升橙13%武力)，敌施疗时50%陷入11%/升橙13%免伤减少(受武力)1回合
pub struct ZhaoWuKui;
impl TreasureBehavior for ZhaoWuKui {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let r = if tq(sim, TreasureId::ZhaoWuKui) == Quality::Orange {
            0.13
        } else {
            0.11
        };
        let add = sim.u(u).atk() * r;
        sim.um(u).perm_def += add;
    }
    fn after_heal(sim: &mut BattleSim, e: URef, src: URef) {
        if sim.rng.random() < 0.50 {
            let r = if tq(sim, TreasureId::ZhaoWuKui) == Quality::Orange {
                0.13
            } else {
                0.11
            };
            let eatk = sim.u(e).atk();
            sim.apply_nonctrl_debuff(
                e,
                src,
                BuffKind::DmgDownDebuff,
                r * stat_scale(eatk),
                1,
            );
        }
    }
}

/// 【重型长槊】被动 100%: 普攻系数+10%/升紫13.4%/升橙18.6%(受队内最高统率)
pub struct ZhongXingChangShuo;
impl TreasureBehavior for ZhongXingChangShuo {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let base_c = match tq(sim, TreasureId::ZhongXingChangShuo) {
            Quality::Orange => 0.186,
            Quality::Purple => 0.134,
            Quality::Blue => 0.10,
        };
        let top_d = sim.teams[u.side]
            .iter()
            .map(|a| a.defense())
            .fold(0.0f64, f64::max);
        sim.um(u).atk_coeff_bonus += base_c * stat_scale(top_d);
    }
}

/// 【勤王诏】指挥 100%: 自身增伤+11.2%/升橙16%，友方免伤+5.6%/升橙8%
pub struct QinWangZhao;
impl TreasureBehavior for QinWangZhao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let (up, dn) = if tq(sim, TreasureId::QinWangZhao) == Quality::Orange {
            (0.16, 0.08)
        } else {
            (0.112, 0.056)
        };
        sim.um(u).dmg_up_perm += up;
        for a in &mut sim.teams[u.side] {
            a.dmg_down_perm += dn;
        }
    }
}

/// 【吴都督印】指挥 100%: 友方增伤+13%(受统率)、暴击+13%(受统率)，但免伤-13%
pub struct WuDuDuYin;
impl TreasureBehavior for WuDuDuYin {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let sc = stat_scale(sim.u(u).defense());
        for aidx in 0..3 {
            if aidx != u.idx {
                let a = &mut sim.teams[u.side][aidx];
                a.dmg_up_perm += 0.13 * sc;
                a.crit_rate_perm += 0.13 * sc;
                a.dmg_down_perm -= 0.13;
            }
        }
    }
}

/// 【凤凰步摇】指挥 100%: 3阵营不同获同阵营100%加成；全女性时武/统/智最高分别增伤/免伤/施疗+17%
pub struct FengHuangBuYao;
impl TreasureBehavior for FengHuangBuYao {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.teams[side].iter().all(|a| a.gender == Gender::F) {
            let all = sim.allies_by_side(side);
            if let Some(ta) = sim.max_by_key(all, |x| x.atk()) {
                sim.um(ta).dmg_up_perm += 0.17;
            }
            if let Some(td) = sim.max_by_key(all, |x| x.defense()) {
                sim.um(td).dmg_down_perm += 0.17;
            }
            if let Some(ti) = sim.max_by_key(all, |x| x.intel()) {
                sim.um(ti).heal_out_perm += 0.17;
            }
        }
    }
}

/// 【白毦兵符】指挥 100%: 进战处前排时前排反刃和承疗+18%，单前排时效果提高80%(即+32.4%)
pub struct BaiErBingFu;
impl TreasureBehavior for BaiErBingFu {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let side = u.side;
        if sim.u(u).pos == Pos::Front {
            let n_front = sim.teams[side]
                .iter()
                .filter(|a| a.pos == Pos::Front)
                .count();
            let bonus = if n_front == 1 { 0.324 } else { 0.18 };
            for a in &mut sim.teams[side] {
                if a.pos == Pos::Front {
                    a.reflect_phys_perm += bonus;
                    a.heal_in_perm += bonus;
                }
            }
        }
    }
}

/// 【皇羲篇】指挥 100%: 友方武力和智力-25点，自身统率和先攻+25点，主动概率+15%
pub struct HuangXiPian;
impl TreasureBehavior for HuangXiPian {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        for aidx in 0..3 {
            if aidx != u.idx {
                let a = &mut sim.teams[u.side][aidx];
                a.perm_atk -= 25.0;
                a.perm_int -= 25.0;
            }
        }
        let uu = sim.um(u);
        uu.perm_def += 25.0;
        uu.perm_spd += 25.0;
        uu.active_prob_perm += 0.15;
    }
}

/// 【太平要术】指挥 100%: 我方全体智力和统率+5点；首回合开始使随机2-3敌陷入妖术和中毒2回合
pub struct TaiPingYaoShu;
impl TreasureBehavior for TaiPingYaoShu {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        for a in &mut sim.teams[u.side] {
            a.perm_int += 5.0;
            a.perm_def += 5.0;
        }
    }
    fn setup_battle(sim: &mut BattleSim, u: URef, opp_side: usize) {
        let opps = sim.allies_by_side(opp_side);
        let k = if sim.rng.gen_range(2) == 0 { 2 } else { 3 };
        let mut dst = [URef { side: 0, idx: 0 }; 3];
        let cnt = sim.rng.sample_copy(opps.as_slice(), k, &mut dst);
        for i in 0..cnt {
            sim.apply_dot(u, dst[i], DotType::YaoShu, 2);
            sim.apply_dot(u, dst[i], DotType::ZhongDu, 2);
        }
    }
}

/// 【獬豸冠】指挥 100%: 免伤+12%；第3回合起武力最高友方获22武力(受统率)，智力最高获12%施疗(受统率)
pub struct XieZhiGuan;
impl TreasureBehavior for XieZhiGuan {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).dmg_down_perm += 0.12;
    }
    fn start_turn(sim: &mut BattleSim, u: URef, units: Pool, turn: i8) {
        if turn == 3 {
            let sc = stat_scale(sim.u(u).defense());
            if let Some(top_a) = sim.max_by_key(units, |x| x.atk()) {
                sim.um(top_a).perm_atk += 22.0 * sc;
            }
            if let Some(top_i) = sim.max_by_key(units, |x| x.intel()) {
                sim.um(top_i).heal_out_perm += 0.12 * sc;
            }
        }
    }
}

/// 【镇军印】指挥 100%: 首回合全体获20%免伤(受统率)但增伤-20%2回合，第2回合结束全体回血(110%，受统率)
pub struct ZhenJunYin;
impl TreasureBehavior for ZhenJunYin {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let sc = stat_scale(sim.u(u).defense());
        for a in &mut sim.teams[u.side] {
            a.add_temp(BuffKind::DmgDown, 0.20 * sc, 2);
            // Intentional self-side trade-off (not an enemy debuff)
            a.add_temp(BuffKind::DmgUpDebuff, 0.20, 2);
        }
    }
    fn end_turn(sim: &mut BattleSim, u: URef, turn: i8) {
        if turn == 2 {
            let al = sim.allies(u);
            for &a in al.as_slice() {
                sim.apply_heal(u, a, 1.10, StatType::Def, false, 0.0);
            }
        }
    }
}

/// 【先登虎符】被动 100%: 闪避+15%；闪避后50%几率恢复伤兵(23%，受最高属性及已损兵力比)
pub struct XianDengHuFu;
impl TreasureBehavior for XianDengHuFu {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).dodge_perm += 0.15;
    }
    fn on_dodge(sim: &mut BattleSim, defender: URef) {
        if sim.rng.random() < 0.50 {
            sim.apply_heal(defender, defender, 0.23, StatType::Highest, true, 0.0);
        }
    }
}

/// 【闭月钗】被动 100%: 闪避+15%；女性穿戴时每回合结束恢复兵力(115%，受最高属性)
pub struct BiYueChai;
impl TreasureBehavior for BiYueChai {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).dodge_perm += 0.15;
    }
    fn end_turn(sim: &mut BattleSim, u: URef, _turn: i8) {
        if sim.u(u).gender == Gender::F {
            sim.apply_heal(u, u, 1.15, StatType::Highest, false, 0.0);
        }
    }
}

/// 【隐晦白衣】被动 100%: 闪避+15%，触发闪避后智/武+6点(可各叠9次整场)
pub struct YinHuiBaiYi;
impl TreasureBehavior for YinHuiBaiYi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        sim.um(u).dodge_perm += 0.15;
    }
    fn on_dodge(sim: &mut BattleSim, defender: URef) {
        if sim.u(defender).yinhui_stacks < 9 {
            let du = sim.um(defender);
            du.yinhui_stacks += 1;
            du.perm_atk += 6.0;
            du.perm_int += 6.0;
        }
    }
}

/// 【杂诗】指挥 100%: 首回合使2友获6%/升紫8%/升橙10.8%智力增伤(受智力，不可清除)
pub struct ZaShi;
impl TreasureBehavior for ZaShi {
    fn prebattle(sim: &mut BattleSim, u: URef) {
        let base_v = match tq(sim, TreasureId::ZaShi) {
            Quality::Orange => 0.108,
            Quality::Purple => 0.08,
            Quality::Blue => 0.06,
        };
        let all = sim.allies_by_side(u.side);
        let mut dst = [URef { side: 0, idx: 0 }; 2];
        let cnt = sim.rng.sample_copy(all.as_slice(), 2, &mut dst);
        let add = base_v * stat_scale(sim.u(u).intel());
        for i in 0..cnt {
            sim.um(dst[i]).int_dmg_up_perm += add;
        }
    }
}

/// 【太清丹经】被动 100%: 释放准备宝物后为伤兵最多友方恢复兵力(160%，受智力)
pub struct TaiQingDanJing;
impl TreasureBehavior for TaiQingDanJing {
    fn on_prep_released(sim: &mut BattleSim, u: URef) {
        let al = sim.allies(u);
        if let Some(w) = sim.max_by_key(al, |x| x.wounded) {
            sim.apply_heal(u, w, 1.60, StatType::Int, false, 0.0);
        }
    }
}

/// 【锦帆铃】被动 100%: 瞬发主动宝物改为准备1回合，生效时判定见 `skills.rs`
pub struct JinFanLing;
impl TreasureBehavior for JinFanLing {}

/// 【鹦鹉战袍】被动 100%: 释放准备宝物后额外获2层抵御1回合，并使下次主动宝物概率+12%
pub struct YingWuZhanPao;
impl TreasureBehavior for YingWuZhanPao {
    fn on_prep_released(sim: &mut BattleSim, u: URef) {
        let dur1 = sim.ad(1);
        let uu = sim.um(u);
        uu.resist_stacks += 2;
        uu.resist_turns = uu.resist_turns.max(dur1);
        uu.yingwu_next_prob = 0.12;
    }
}

/// 【孙子残篇】指挥 100%: 战斗首回合使敌方全体陷入30/升橙48点智力减少和30/升橙48点统率减少，均持续2回合
pub struct SunZiCanPian;
impl TreasureBehavior for SunZiCanPian {
    fn setup_battle(sim: &mut BattleSim, u: URef, opp_side: usize) {
        let deb = if tq(sim, TreasureId::SunZiCanPian) == Quality::Orange {
            48.0
        } else {
            30.0
        };
        for eidx in 0..3 {
            let e = URef {
                side: opp_side,
                idx: eidx,
            };
            sim.apply_nonctrl_debuff(u, e, BuffKind::IntDebuff, deb, 2);
            sim.apply_nonctrl_debuff(u, e, BuffKind::DefDebuff, deb, 2);
        }
    }
}

/// 【郎将印】指挥 100%: 前排随机1敌统率-25点、承疗-25%(受统率)；后排随机1敌武力-25点、施疗-25%(受统率)
pub struct LangJiangYin;
impl TreasureBehavior for LangJiangYin {
    fn setup_battle(sim: &mut BattleSim, u: URef, opp_side: usize) {
        let scale = stat_scale(sim.u(u).defense());
        let mut ef = Pool::new();
        let mut eb = Pool::new();
        let mut all_opps = Pool::new();
        for eidx in 0..3 {
            let er = URef {
                side: opp_side,
                idx: eidx,
            };
            all_opps.push(er);
            if sim.u(er).pos == Pos::Front {
                ef.push(er);
            } else {
                eb.push(er);
            }
        }
        let ef_pool = if ef.is_empty() { all_opps } else { ef };
        let eb_pool = if eb.is_empty() { all_opps } else { eb };
        let t1 = sim.rng.choose(ef_pool.as_slice());
        {
            let tu = sim.um(t1);
            tu.perm_def -= 25.0;
            tu.heal_in_perm -= 0.25 * scale;
        }
        sim._hero_on_apply_special_debuff(u, t1, 3);
        let t2 = sim.rng.choose(eb_pool.as_slice());
        {
            let tu = sim.um(t2);
            tu.perm_atk -= 25.0;
            tu.heal_out_perm -= 0.25 * scale;
        }
        sim._hero_on_apply_special_debuff(u, t2, 3);
    }
}

/// 【遁甲天书】指挥 100%: 首回合使随机2敌陷入12%增伤减少(受智力)2回合；第3回合起武力最高友方造成武力伤时为兵力最低友方回血
pub struct DunJiaTianShu;
impl TreasureBehavior for DunJiaTianShu {
    fn setup_battle(sim: &mut BattleSim, u: URef, opp_side: usize) {
        let opps = sim.allies_by_side(opp_side);
        let mut dst = [URef { side: 0, idx: 0 }; 2];
        let cnt = sim.rng.sample_copy(opps.as_slice(), 2, &mut dst);
        let intel = sim.u(u).intel();
        for i in 0..cnt {
            sim.apply_nonctrl_debuff(
                u,
                dst[i],
                BuffKind::DmgUpDebuff,
                0.12 * stat_scale(intel),
                2,
            );
        }
    }
    fn after_damage_src(sim: &mut BattleSim, src: URef, p: DmgParams, actual: f64) {
        if sim.turn >= 3 && p.dmg_type == DmgType::Phys && actual > 0.0 {
            let al = sim.allies(src);
            if let Some(top_a) = sim.max_by_key(al, |x| x.atk()) {
                if top_a == src
                    && al
                        .as_slice()
                        .iter()
                        .any(|&a| sim.u(a).has_treasure(TreasureId::DunJiaTianShu))
                {
                    if let Some(low_hp) = sim.min_by_key(al, |x| x.hp) {
                        sim.apply_heal(src, low_hp, 0.0, StatType::Int, false, actual * 0.20);
                    }
                }
            }
        }
    }
}

/// 【玉具剑】被动 100%: 每回合50%几率获36%武力增伤和兵力招降(受已损兵力比)1回合
pub struct YuJuJian;
impl TreasureBehavior for YuJuJian {
    fn start_turn(sim: &mut BattleSim, u: URef, _units: Pool, _turn: i8) {
        if sim.rng.random() < 0.50 {
            let lr = sim.u(u).lost_ratio();
            {
                let uu = sim.um(u);
                uu.add_temp(BuffKind::PhysDmgUp, 0.36, 1);
                uu.add_temp(BuffKind::LifestealPhys, 0.36 * (0.5 + lr), 1);
            }
            sim.notify_buff_gained(u);
        }
    }
}

/// 【赤罽帻】被动 100%: 偶数回合分别70%使敌方武力和智力最高(可重复)挑衅并增伤-13%(受统率)1回合；已挑衅额外-13%
pub struct ChiJiZe;
impl TreasureBehavior for ChiJiZe {
    fn start_turn(sim: &mut BattleSim, u: URef, _units: Pool, turn: i8) {
        if turn % 2 == 0 {
            let es = sim.enemies(u);
            if let (Some(t1), Some(t2)) = (
                sim.max_by_key(es, |x| x.atk()),
                sim.max_by_key(es, |x| x.intel()),
            ) {
                let u_def = sim.u(u).defense();
                for tgt in [t1, t2] {
                    if sim.rng.random() < 0.70 {
                        let extra = if sim.u(tgt).has_ctrl(CtrlType::TiaoXin) {
                            0.13
                        } else {
                            0.0
                        };
                        sim.apply_ctrl(u, tgt, CtrlType::TiaoXin, 1);
                        sim.apply_nonctrl_debuff(
                            u,
                            tgt,
                            BuffKind::DmgUpDebuff,
                            (0.13 + extra) * stat_scale(u_def),
                            1,
                        );
                    }
                }
            }
        }
    }
}

/// 【天人橹】被动 100%: 每回合开始时，2支友方获得50%携带者自身的任意免伤效果，持续1回合
pub struct TianRenLu;
impl TreasureBehavior for TianRenLu {
    fn start_turn(sim: &mut BattleSim, u: URef, units: Pool, _turn: i8) {
        let my_dr = (sim.u(u).dmg_down_perm + sim.u(u).get_temp(BuffKind::DmgDown)).max(0.0);
        if my_dr > 0.0 {
            let mut dst = [URef { side: 0, idx: 0 }; 2];
            let cnt = sim.rng.sample_copy(units.as_slice(), 2, &mut dst);
            for i in 0..cnt {
                sim.um(dst[i]).add_temp(BuffKind::DmgDown, my_dr * 0.50, 1);
            }
        }
    }
}

/// 【七星灯】被动 100%: 每回合行动前恢复伤兵最多友方兵力(80%，受智力)，并获1回合续命
pub struct QiXingDeng;
impl TreasureBehavior for QiXingDeng {
    fn start_turn(sim: &mut BattleSim, u: URef, units: Pool, _turn: i8) {
        if let Some(t) = sim.max_by_key(units, |x| x.wounded) {
            sim.apply_heal(u, t, 0.80, StatType::Int, false, 0.0);
            let tu = sim.um(t);
            tu.xuming_turns = tu.xuming_turns.max(1);
        }
    }
}

/// 【狮盔兽带】被动 100%: 首次冲锋后使目标武免-5%(受武力)，另2敌武力高挂混乱否则怯战1回合
pub struct ShiKuiShouDai;
impl TreasureBehavior for ShiKuiShouDai {
    fn on_charge_success(sim: &mut BattleSim, u: URef, t_c: URef) {
        if sim.u(t_c).alive() {
            let uatk = sim.u(u).atk();
            sim.apply_nonctrl_debuff(
                u,
                t_c,
                BuffKind::PhysDmgDownDebuff,
                0.05 * stat_scale(uatk),
                2,
            );
            let es2 = sim.enemies(u);
            for &o in es2.as_slice() {
                if o != t_c {
                    let c = if sim.u(o).atk() > sim.u(o).intel() {
                        CtrlType::HunLuan
                    } else {
                        CtrlType::QieZhan
                    };
                    sim.apply_ctrl(u, o, c, 1);
                }
            }
        }
    }
}

/// 【马矟】被动 100%: 冲锋成功后额外武力攻击(20%/升紫84%/升橙180%，受武力)并挂失策2回合
pub struct MaShuo;
impl TreasureBehavior for MaShuo {
    fn on_charge_success(sim: &mut BattleSim, u: URef, t_c: URef) {
        let rate = match tq(sim, TreasureId::MaShuo) {
            Quality::Orange => 1.80,
            Quality::Purple => 0.84,
            Quality::Blue => 0.20,
        };
        if sim.u(t_c).alive() {
            sim.deal_damage(u, t_c, rate, DmgParams::skill(DmgType::Phys));
            sim.apply_ctrl(u, t_c, CtrlType::ShiCe, 2);
        }
    }
}

/// 【博雅爵】被动 100%: 主动阶段行动后为伤兵最多友方恢复伤兵(72.8%/升橙108%，受智力)
pub struct BoYaJue;
impl TreasureBehavior for BoYaJue {
    fn on_active_phase_post(sim: &mut BattleSim, u: URef) {
        let hr = if tq(sim, TreasureId::BoYaJue) == Quality::Orange {
            1.08
        } else {
            0.728
        };
        let al = sim.allies(u);
        if let Some(w) = sim.max_by_key(al, |x| x.wounded) {
            sim.apply_heal(u, w, hr, StatType::Int, false, 0.0);
        }
    }
}

/// 【伤寒杂病论】被动 100%: 偶数回合主动后为全体恢复兵力(85%，受智力)；若处持续伤或异常则额外恢复(50%，受智力)
pub struct ShangHanZaBingLun;
impl TreasureBehavior for ShangHanZaBingLun {
    fn on_active_phase_post(sim: &mut BattleSim, u: URef) {
        if sim.turn % 2 == 0 {
            let al = sim.allies(u);
            for &a in al.as_slice() {
                let bonus = if sim.u(a).has_dot() || sim.u(a).is_controlled() {
                    0.50
                } else {
                    0.0
                };
                sim.apply_heal(u, a, 0.85 + bonus, StatType::Int, false, 0.0);
            }
        }
    }
}

/// 【龟钮金印】指挥 100%: 敌方每累计发动8次普攻，使随机1敌陷入33%增伤减少或怯战1回合
pub struct GuiNiuJinYin;
impl TreasureBehavior for GuiNiuJinYin {
    fn on_enemy_normal_attack_counter(sim: &mut BattleSim, defender: URef, attacker: URef) {
        let en_list = sim.allies_by_side(attacker.side);
        if !en_list.is_empty() {
            let lucky = sim.rng.choose(en_list.as_slice());
            if sim.rng.random() < 0.50 {
                sim.apply_nonctrl_debuff(
                    defender,
                    lucky,
                    BuffKind::DmgUpDebuff,
                    0.33,
                    1,
                );
            } else {
                sim.apply_ctrl(defender, lucky, CtrlType::QieZhan, 1);
            }
        }
    }
}

/// 【连环秘策】被动 100%: 回合结束对前排和后排各随机1敌智力攻击(56%，受智力)；目标有减益则伤+40%
pub struct LianHuanMiCe;
impl TreasureBehavior for LianHuanMiCe {
    fn end_turn(sim: &mut BattleSim, u: URef, _turn: i8) {
        let es = sim.enemies(u);
        if !es.is_empty() {
            let mut ef = Pool::new();
            let mut eb = Pool::new();
            for &e in es.as_slice() {
                if sim.u(e).pos == Pos::Front {
                    ef.push(e);
                } else {
                    eb.push(e);
                }
            }
            let t1 = sim
                .rng
                .choose(if ef.is_empty() { es.as_slice() } else { ef.as_slice() });
            let t2 = sim
                .rng
                .choose(if eb.is_empty() { es.as_slice() } else { eb.as_slice() });
            for tgt in [t1, t2] {
                if sim.u(tgt).alive() {
                    let r = 0.56 * if sim.u(tgt).has_debuff() { 1.40 } else { 1.0 };
                    sim.deal_damage(u, tgt, r, DmgParams::skill(DmgType::Int));
                }
            }
        }
    }
}

/// 【苍竹璧】被动 100%: 我方部队受到增益后恢复伤兵(40%，受智力)并获1回合随机免疫(每目标每回合最多1次)
pub struct CangZhuBi;
impl TreasureBehavior for CangZhuBi {
    fn on_buff_gained(sim: &mut BattleSim, u: URef, target: URef) {
        if sim.u(u).cangzhu_used_turn[target.idx] != sim.turn {
            sim.um(u).cangzhu_used_turn[target.idx] = sim.turn;
            sim.apply_heal(u, target, 0.40, StatType::Int, false, 0.0);
            let dur = sim.ad(1);
            let tgt = sim.um(target);
            if tgt.immune_turns < dur {
                tgt.immune_turns = dur;
            }
        }
    }
}

/// 【奇策集】被动 100%: 敌方每回合首次受自身施加负面后，75%陷入40%承疗减少(受智力)和随机持续伤害1回合
pub struct QiCeJi;
impl TreasureBehavior for QiCeJi {
    fn on_debuff_applied(sim: &mut BattleSim, src: URef, tgt: URef) {
        if src.side != tgt.side && sim.u(src).qice_used_turn[tgt.idx] != sim.turn {
            sim.um(src).qice_used_turn[tgt.idx] = sim.turn;
            if sim.rng.random() < 0.75 {
                // Intentionally direct add_temp/set_dot inside _on_debuff_applied to avoid recursion.
                let intel = sim.u(src).intel();
                let dur = sim.ad(1);
                sim.um(tgt)
                    .add_temp(BuffKind::HealInDebuff, 0.40 * stat_scale(intel), dur);
                let d = sim.rng.choose(&[
                    DotType::KuiTao,
                    DotType::ZhuoShao,
                    DotType::ZhongDu,
                    DotType::ShangSun,
                ]);
                if !sim.u(tgt).has_dot_type(d) {
                    let dot_t = if sim.in_active_phase || sim.u(tgt).dot_ticked_turn == sim.turn {
                        2
                    } else {
                        1
                    };
                    sim.um(tgt).set_dot(d, dot_t, src.side as u8, src.idx as u8);
                }
            }
        }
    }
}

/// 【青芒魔厄】对处负面目标造成武力伤+22.2%/升橙33%
pub struct QingMangMoE;
impl TreasureBehavior for QingMangMoE {
    fn dmg_mods_src_a(sim: &BattleSim, _src: URef, tgt: URef, p: DmgParams, dmg_up: &mut f64) {
        if p.dmg_type == DmgType::Phys && sim.u(tgt).has_debuff() {
            *dmg_up += if tq(sim, TreasureId::QingMangMoE) == Quality::Orange {
                0.33
            } else {
                0.222
            };
        }
    }
}

/// 【九节杖】被动 100%: 受技能伤降5%；受技能伤75%使攻击者获妖术/溃逃/伤损/失策/怯战之一1回合
pub struct JiuJieZhang;
impl TreasureBehavior for JiuJieZhang {
    fn dmg_mods_tgt_b(_sim: &BattleSim, _tgt: URef, p: DmgParams, dmg_down: &mut f64) {
        if p.is_skill {
            *dmg_down += 0.05;
        }
    }
    fn on_damaged(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, _actual: f64) {
        if p.is_skill && sim.rng.random() < 0.75 {
            match sim.rng.gen_range(5) {
                0 => sim.apply_dot(tgt, src, DotType::YaoShu, 1),
                1 => sim.apply_dot(tgt, src, DotType::KuiTao, 1),
                2 => sim.apply_dot(tgt, src, DotType::ShangSun, 1),
                3 => sim.apply_ctrl(tgt, src, CtrlType::ShiCe, 1),
                _ => sim.apply_ctrl(tgt, src, CtrlType::QieZhan, 1),
            }
        }
    }
}

/// 【掩心镜】被动 100%: 受武/智伤害后20%几率恢复兵力(18%/升紫25%/升橙35%，受统率)
pub struct YanXinJing;
impl TreasureBehavior for YanXinJing {
    fn on_damaged(sim: &mut BattleSim, _src: URef, tgt: URef, p: DmgParams, _actual: f64) {
        if matches!(p.dmg_type, DmgType::Phys | DmgType::Int) && sim.rng.random() < 0.20 {
            let hr = match tq(sim, TreasureId::YanXinJing) {
                Quality::Orange => 0.35,
                Quality::Purple => 0.25,
                Quality::Blue => 0.18,
            };
            sim.apply_heal(tgt, tgt, hr, StatType::Def, false, 0.0);
        }
    }
}

/// 【巾帼素衣】被动 100%: 受武/智伤20%获4%增伤(叠6层)，满层对敌全体男性智力攻击(250%，受智力)
pub struct JinGuoSuYi;
impl TreasureBehavior for JinGuoSuYi {
    fn on_damaged(sim: &mut BattleSim, _src: URef, tgt: URef, p: DmgParams, _actual: f64) {
        if matches!(p.dmg_type, DmgType::Phys | DmgType::Int)
            && sim.rng.random() < 0.20
            && sim.u(tgt).jinguo_stacks < 6
        {
            let reached_6 = {
                let tu = sim.um(tgt);
                tu.jinguo_stacks += 1;
                tu.dmg_up_perm += 0.04;
                tu.jinguo_stacks == 6
            };
            if reached_6 {
                let es = sim.enemies(tgt);
                for &e in es.as_slice() {
                    if sim.u(e).gender == Gender::M {
                        sim.deal_damage(tgt, e, 2.50, DmgParams::skill(DmgType::Int));
                    }
                }
            }
        }
    }
}

/// 【大汉宗亲谱】被动 100%: 当前兵力比首次低于66%/33%时获32.8%/升橙45%增伤和25%/升橙37.5%当前伤兵盾甲2回合
pub struct DaHanZongQinPu;
impl TreasureBehavior for DaHanZongQinPu {
    fn on_hp_threshold(sim: &mut BattleSim, u: URef, r: f64) {
        let (dmg_up, sh_r) = if tq(sim, TreasureId::DaHanZongQinPu) == Quality::Orange {
            (0.45, 0.375)
        } else {
            (0.328, 0.25)
        };
        if !sim.u(u).zongqin_66 && r < 0.66 {
            {
                let uu = sim.um(u);
                uu.zongqin_66 = true;
                uu.add_temp(BuffKind::DmgUp, dmg_up, 2);
                uu.shield += (uu.max_hp - uu.hp) * sh_r;
                uu.shield_turns = uu.shield_turns.max(2);
            }
            sim.notify_buff_gained(u);
        }
        if !sim.u(u).zongqin_33 && r < 0.33 {
            {
                let uu = sim.um(u);
                uu.zongqin_33 = true;
                uu.add_temp(BuffKind::DmgUp, dmg_up, 2);
                uu.shield += (uu.max_hp - uu.hp) * sh_r;
                uu.shield_turns = uu.shield_turns.max(2);
            }
            sim.notify_buff_gained(u);
        }
    }
}
