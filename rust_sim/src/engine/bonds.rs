//! 缘分羁绊效果（`BondBehavior` trait + 零开销静态分发）：战前缘分初始化与战中生命周期钩子。
//!
//! 每条已实现缘分对应一个零大小结构体（ZST）并实现 [`BondBehavior`]；
//! 核心阶段通过 `BattleSim::_bond_*` 严格按原固定优先级顺序调用，确保 RNG 与浮点舍入零漂移。

use super::{BattleSim, DmgParams, Pool, URef};
use crate::ids::{BondId, BuffKind, DmgType, DotType, Faction, Pos, StatType};

/// 缘分行为 trait（默认空实现；各缘分只需覆写自身用到的钩子）。
#[allow(unused_variables)]
pub trait BondBehavior {
    /// 战前初始化（`matched` 为生效缘分成员的槽位下标切片）。
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {}
    /// 战斗首回合建场阶段（用于对敌方施加开局减益等）。
    fn setup_battle(sim: &mut BattleSim, side: usize) {}
    /// 每回合开始阶段。
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {}
    /// 每回合结束阶段。
    fn end_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {}
    /// 施加控制后触发（分别以 src/tgt 作为 `actor` 调用）。
    fn on_ctrl_applied(sim: &mut BattleSim, actor: URef) {}
    /// 闪避后触发。
    fn on_dodge(sim: &mut BattleSim, defender: URef) {}
    /// 伤害管线前段（`dmg_up` / `dmg_down`）。
    fn dmg_mods_a(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64, dmg_down: &mut f64) {}
    /// 伤害管线中段（`dmg_up`）。
    fn dmg_mods_b(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64) {}
    /// 技能伤害分摊（如桃园结义）。
    fn taoyuan_share(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, raw_dmg: &mut f64) {}
    /// 技能伤害后触发（如定军斩将、武圣遗风）。
    fn after_skill_dmg(sim: &mut BattleSim, src: URef, tgt: URef) {}
    /// 致死前免死抢救（返回 true 表示拦截本次击溃）。
    fn prevent_death(sim: &mut BattleSim, tgt: URef) -> bool {
        false
    }
    /// 击溃敌方后触发。
    fn on_kill(sim: &mut BattleSim, killer: URef) {}
    /// 造成/受到伤害后触发（如魏之肱骨）。
    fn after_damage(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, actual: f64) {}
    /// 自带宝物造成武力伤害后触发（云起龙骧）。
    fn on_yunqi_heal(sim: &mut BattleSim, u: URef) {}
}

macro_rules! dispatch_bond {
    ($bid:expr, $method:ident ( $($arg:expr),* ), default = $def:expr) => {
        match $bid {
            BondId::SanFenTianXia => SanFenTianXia::$method($($arg),*),
            BondId::TaoYuanJieYi => TaoYuanJieYi::$method($($arg),*),
            BondId::WuHuShangJiang => WuHuShangJiang::$method($($arg),*),
            BondId::ChiBiGongCheng => ChiBiGongCheng::$method($($arg),*),
            BondId::DongWuDuDu => DongWuDuDu::$method($($arg),*),
            BondId::JiangBiaoHuChen => JiangBiaoHuChen::$method($($arg),*),
            BondId::SunShiJiangShan => SunShiJiangShan::$method($($arg),*),
            BondId::JiangDongErQiao => JiangDongErQiao::$method($($arg),*),
            BondId::WanGongYinYu => WanGongYinYu::$method($($arg),*),
            BondId::QinSeHeMing => QinSeHeMing::$method($($arg),*),
            BondId::YingXiongMeiRen => YingXiongMeiRen::$method($($arg),*),
            BondId::GanDanXiangZhao => GanDanXiangZhao::$method($($arg),*),
            BondId::DaDiZhiBi => DaDiZhiBi::$method($($arg),*),
            BondId::GanLuLiangYuan => GanLuLiangYuan::$method($($arg),*),
            BondId::MouQuXiChuan => MouQuXiChuan::$method($($arg),*),
            BondId::XiShuZhiZhi => XiShuZhiZhi::$method($($arg),*),
            BondId::CaiKanXiangPei => CaiKanXiangPei::$method($($arg),*),
            BondId::DingJunZhanJiang => DingJunZhanJiang::$method($($arg),*),
            BondId::WuShengYiFeng => WuShengYiFeng::$method($($arg),*),
            BondId::XianFuYiLie => XianFuYiLie::$method($($arg),*),
            BondId::LieDanChengSi => LieDanChengSi::$method($($arg),*),
            BondId::YunQiLongXiang => YunQiLongXiang::$method($($arg),*),
            BondId::ChiQiXiLiang => ChiQiXiLiang::$method($($arg),*),
            BondId::ZuoBangYouBi => ZuoBangYouBi::$method($($arg),*),
            BondId::MaShiErChang => MaShiErChang::$method($($arg),*),
            BondId::JinGuoYingHao => JinGuoYingHao::$method($($arg),*),
            BondId::JinGuoZhiShi => JinGuoZhiShi::$method($($arg),*),
            BondId::GuaGuLiaoDu => GuaGuLiaoDu::$method($($arg),*),
            BondId::YingXiongXiangXi => YingXiongXiangXi::$method($($arg),*),
            BondId::BaiMaXiaoQi => BaiMaXiaoQi::$method($($arg),*),
            BondId::QunXiongGeJu => QunXiongGeJu::$method($($arg),*),
            BondId::HuangTianDangLi => HuangTianDangLi::$method($($arg),*),
            BondId::FeiJiangYuYi => FeiJiangYuYi::$method($($arg),*),
            BondId::CaoShiJiaZu => CaoShiJiaZu::$method($($arg),*),
            BondId::CaoWeiZhiNang => CaoWeiZhiNang::$method($($arg),*),
            BondId::WuZiLiangJiang => WuZiLiangJiang::$method($($arg),*),
            BondId::BeiDingWuHuan => BeiDingWuHuan::$method($($arg),*),
            BondId::HuBenHuZhu => HuBenHuZhu::$method($($arg),*),
            BondId::LangGuLongYin => LangGuLongYin::$method($($arg),*),
            BondId::TaoHuiTongMou => TaoHuiTongMou::$method($($arg),*),
            BondId::ShiZuChenFu => ShiZuChenFu::$method($($arg),*),
            BondId::XiangDeYiZhang => XiangDeYiZhang::$method($($arg),*),
            BondId::XunJieWuLun => XunJieWuLun::$method($($arg),*),
            BondId::QuRongDangDi => QuRongDangDi::$method($($arg),*),
            BondId::HeBeiShuangXiong => HeBeiShuangXiong::$method($($arg),*),
            BondId::YouFengLaiYi => YouFengLaiYi::$method($($arg),*),
            BondId::BiaoMianFuZi => BiaoMianFuZi::$method($($arg),*),
            BondId::LangBeiWeiJian => LangBeiWeiJian::$method($($arg),*),
            BondId::CaiShiFuNv => CaiShiFuNv::$method($($arg),*),
            BondId::QiSiHuiSheng => QiSiHuiSheng::$method($($arg),*),
            BondId::WeiZhiGongGu => WeiZhiGongGu::$method($($arg),*),
            // 暂未实现的缘分：NeiWaiZhiZuo / JiShiFaSheng / SiShiSanGong
            BondId::NeiWaiZhiZuo | BondId::JiShiFaSheng | BondId::SiShiSanGong => $def,
        }
    };
}

// ============================================================================
// 51 条已实现缘分结构体与 BondBehavior 实现
// ============================================================================

/// 【三分天下】3人: 全队武力或智力最高者增伤+20%，否则免伤+10%
pub struct SanFenTianXia;
impl BondBehavior for SanFenTianXia {
    fn prebattle(sim: &mut BattleSim, side: usize, _matched: &[usize]) {
        let all = sim.allies_by_side(side);
        let top_a = sim.max_by_key(all, |x| x.atk());
        let top_i = sim.max_by_key(all, |x| x.intel());
        for idx in 0..3 {
            let r = URef { side, idx };
            if Some(r) == top_a || Some(r) == top_i {
                sim.teams[side][idx].dmg_up_perm += 0.20;
            } else {
                sim.teams[side][idx].dmg_down_perm += 0.10;
            }
        }
    }
}

/// 【桃园结义】3人: 缘分武将免伤+3%，每回合首次受技能伤分摊给其他缘分武将
pub struct TaoYuanJieYi;
impl BondBehavior for TaoYuanJieYi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].dmg_down_perm += 0.03;
        }
    }

    fn taoyuan_share(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, raw_dmg: &mut f64) {
        if p.is_skill && !p.is_dot && sim.is_bond_member(tgt, BondId::TaoYuanJieYi) {
            let mut bond_u = Pool::new();
            for idx in 0..3 {
                let r = URef {
                    side: tgt.side,
                    idx,
                };
                if sim.u(r).alive() && sim.is_bond_member(r, BondId::TaoYuanJieYi) {
                    bond_u.push(r);
                }
            }
            if bond_u.len > 1 && sim.u(tgt).taoyuan_shared_turn != sim.turn {
                sim.um(tgt).taoyuan_shared_turn = sim.turn;
                let share = *raw_dmg * 0.40 / ((bond_u.len - 1) as f64);
                *raw_dmg *= 0.60;
                for &bu in bond_u.as_slice() {
                    if bu != tgt {
                        sim._apply_hp_loss(src, bu, share);
                    }
                }
            }
        }
    }
}

/// 【五虎上将】3人: 前2回合前排随机1友武免+50%，3回合后后排随机1友招降+60%
pub struct WuHuShangJiang;
impl BondBehavior for WuHuShangJiang {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {
        if !sim.has_bond(side, BondId::WuHuShangJiang) {
            return;
        }
        if turn <= 2 {
            let mut fs = Pool::new();
            for &a in units.as_slice() {
                if sim.u(a).pos == Pos::Front {
                    fs.push(a);
                }
            }
            let fp = if fs.is_empty() { units } else { fs };
            let t = sim.rng.choose(fp.as_slice());
            sim.um(t).add_temp(BuffKind::PhysDmgDown, 0.50, 1);
        } else {
            let mut bs = Pool::new();
            for &a in units.as_slice() {
                if sim.u(a).pos == Pos::Back {
                    bs.push(a);
                }
            }
            let bp = if bs.is_empty() { units } else { bs };
            let t = sim.rng.choose(bp.as_slice());
            sim.um(t).add_temp(BuffKind::LifestealPhys, 0.60, 1);
        }
    }
}

/// 【赤壁功成】3人: 对魏国武将造成伤害+13%
pub struct ChiBiGongCheng;
impl BondBehavior for ChiBiGongCheng {
    fn dmg_mods_b(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64) {
        if sim.has_bond(src.side, BondId::ChiBiGongCheng) && sim.u(tgt).faction == Faction::Wei {
            *dmg_up += 0.13;
        }
    }
}

/// 【东吴都督】3人: 首回合智力最高友方使随机2敌灼烧2回合；第3回合伤兵最多友方获40%盾甲2回合
pub struct DongWuDuDu;
impl BondBehavior for DongWuDuDu {
    fn prebattle(sim: &mut BattleSim, side: usize, _matched: &[usize]) {
        let all = sim.allies_by_side(side);
        if let Some(top_i) = sim.max_by_key(all, |x| x.intel()) {
            let opps = sim.allies_by_side(1 - side);
            let mut dst = [URef { side: 0, idx: 0 }; 2];
            let cnt = sim.rng.sample_copy(opps.as_slice(), 2, &mut dst);
            for i in 0..cnt {
                sim.apply_dot(top_i, dst[i], DotType::ZhuoShao, 2);
            }
        }
    }

    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {
        if sim.has_bond(side, BondId::DongWuDuDu) && turn == 3 {
            if let Some(t) = sim.max_by_key(units, |x| x.wounded) {
                let tu = sim.um(t);
                tu.shield += tu.max_hp * 0.40;
                tu.shield_turns = 2;
            }
        }
    }
}

/// 【江表虎臣】3人: 每回合首次造成或受到控制后恢复自身兵力(150%，受最高属性)
pub struct JiangBiaoHuChen;
impl BondBehavior for JiangBiaoHuChen {
    fn on_ctrl_applied(sim: &mut BattleSim, actor: URef) {
        if sim.is_bond_member(actor, BondId::JiangBiaoHuChen)
            && sim.u(actor).first_ctrl_turn != sim.turn
        {
            sim.um(actor).first_ctrl_turn = sim.turn;
            sim.apply_heal(actor, actor, 1.50, StatType::Highest, false, 0.0);
        }
    }
}

/// 【孙氏江山】3人: 缘分武将武力和统率+3%
pub struct SunShiJiangShan;
impl BondBehavior for SunShiJiangShan {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].base_atk *= 1.03;
            sim.teams[side][idx].base_def *= 1.03;
        }
    }
}

/// 【江东二乔】2人: 进战获得500点盾甲2回合
pub struct JiangDongErQiao;
impl BondBehavior for JiangDongErQiao {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            let u = &mut sim.teams[side][idx];
            u.shield += 500.0;
            u.shield_turns = u.shield_turns.max(2);
        }
    }
}

/// 【弯弓饮羽】2人: 兵力招降+6.5%
pub struct WanGongYinYu;
impl BondBehavior for WanGongYinYu {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].lifesteal_phys_perm += 0.065;
        }
    }
}

/// 【琴瑟和鸣】2人: 智力+8点
pub struct QinSeHeMing;
impl BondBehavior for QinSeHeMing {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_int += 8.0;
        }
    }
}

/// 【英雄美人】2人: 统率+8点
pub struct YingXiongMeiRen;
impl BondBehavior for YingXiongMeiRen {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_def += 8.0;
        }
    }
}

/// 【肝胆相照】2人: 武力+6点
pub struct GanDanXiangZhao;
impl BondBehavior for GanDanXiangZhao {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_atk += 6.0;
        }
    }
}

/// 【大帝之壁】2人: 统率+8点
pub struct DaDiZhiBi;
impl BondBehavior for DaDiZhiBi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_def += 8.0;
        }
    }
}

/// 【甘露良缘】2人: 受到的持续伤害-60%
pub struct GanLuLiangYuan;
impl BondBehavior for GanLuLiangYuan {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].dot_dmg_down_perm += 0.60;
        }
    }
}

/// 【谋取西川】3人: 智力+3%
pub struct MouQuXiChuan;
impl BondBehavior for MouQuXiChuan {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].base_int *= 1.03;
        }
    }
}

/// 【西蜀之智】3人: 每回合开始伤兵最多缘分武将获1层抵御1回合
pub struct XiShuZhiZhi;
impl BondBehavior for XiShuZhiZhi {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, _turn: i8) {
        if !sim.has_bond(side, BondId::XiShuZhiZhi) {
            return;
        }
        let mut ms = Pool::new();
        for &a in units.as_slice() {
            if sim.is_bond_member(a, BondId::XiShuZhiZhi) {
                ms.push(a);
            }
        }
        if let Some(t) = sim.max_by_key(ms, |x| x.wounded) {
            let tu = sim.um(t);
            tu.resist_stacks = tu.resist_stacks.max(1);
            tu.resist_turns = 1;
        }
    }
}

/// 【才堪相配】2人: 前3回合每回合结束对兵力最低敌方智力攻击(25%，受智力)
pub struct CaiKanXiangPei;
impl BondBehavior for CaiKanXiangPei {
    fn end_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {
        if turn > 3 || !sim.has_bond(side, BondId::CaiKanXiangPei) {
            return;
        }
        if let Some(&z) = units
            .as_slice()
            .iter()
            .find(|&&a| sim.is_bond_member(a, BondId::CaiKanXiangPei))
        {
            let es = sim.enemies(z);
            if let Some(low) = sim.min_by_key(es, |x| x.hp) {
                sim.deal_damage(z, low, 0.25, DmgParams::skill(DmgType::Int));
            }
        }
    }
}

/// 【定军斩将】2人: 技能伤害后若敌方兵力比<12%直接击溃
pub struct DingJunZhanJiang;
impl BondBehavior for DingJunZhanJiang {
    fn after_skill_dmg(sim: &mut BattleSim, src: URef, tgt: URef) {
        if sim.u(tgt).alive()
            && sim.u(tgt).hp_ratio() < 0.12
            && sim.is_bond_member(src, BondId::DingJunZhanJiang)
        {
            let kill_dmg = sim.u(tgt).hp + sim.u(tgt).shield + 10.0;
            sim._apply_hp_loss(src, tgt, kill_dmg);
        }
    }
}

/// 【武圣遗风】2人: 技能击中溃逃目标时每回合首次回血(80%，受武力)
pub struct WuShengYiFeng;
impl BondBehavior for WuShengYiFeng {
    fn after_skill_dmg(sim: &mut BattleSim, src: URef, tgt: URef) {
        if sim.u(tgt).has_dot_type(DotType::KuiTao)
            && sim.is_bond_member(src, BondId::WuShengYiFeng)
            && sim.u(src).wusheng_heal_turn != sim.turn
        {
            sim.um(src).wusheng_heal_turn = sim.turn;
            sim.apply_heal(src, src, 0.80, StatType::Atk, false, 0.0);
        }
    }
}

/// 【先父遗烈】2人: 兵力招降+12%
pub struct XianFuYiLie;
impl BondBehavior for XianFuYiLie {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].lifesteal_phys_perm += 0.12;
        }
    }
}

/// 【烈胆承嗣】2人: 武力+6点
pub struct LieDanChengSi;
impl BondBehavior for LieDanChengSi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_atk += 6.0;
        }
    }
}

/// 【云起龙骧】2人: 自带宝物造成武力伤后40%几率给另一方恢复(36%，受武力)
pub struct YunQiLongXiang;
impl BondBehavior for YunQiLongXiang {
    fn on_yunqi_heal(sim: &mut BattleSim, u: URef) {
        if sim.is_bond_member(u, BondId::YunQiLongXiang) {
            let mut partner = None;
            for idx in 0..3 {
                let r = URef { side: u.side, idx };
                if r != u && sim.is_bond_member(r, BondId::YunQiLongXiang) && sim.u(r).alive() {
                    partner = Some(r);
                    break;
                }
            }
            if let Some(p) = partner {
                if sim.rng.random() < 0.40 {
                    sim.apply_heal(u, p, 0.36, StatType::Atk, false, 0.0);
                }
            }
        }
    }
}

/// 【驰骑西凉】3人: 统率和先攻+15点
pub struct ChiQiXiLiang;
impl BondBehavior for ChiQiXiLiang {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_def += 15.0;
            sim.teams[side][idx].perm_spd += 15.0;
        }
    }
}

/// 【左膀右臂】2人: 武力+6点
pub struct ZuoBangYouBi;
impl BondBehavior for ZuoBangYouBi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_atk += 6.0;
        }
    }
}

/// 【马氏二常】2人: 智力+6点
pub struct MaShiErChang;
impl BondBehavior for MaShiErChang {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_int += 6.0;
        }
    }
}

/// 【巾帼英豪】2人: 对异性伤害+12%
pub struct JinGuoYingHao;
impl BondBehavior for JinGuoYingHao {
    fn dmg_mods_a(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64, _dmg_down: &mut f64) {
        if sim.u(src).gender != sim.u(tgt).gender && sim.is_bond_member(src, BondId::JinGuoYingHao)
        {
            *dmg_up += 0.12;
        }
    }
}

/// 【巾帼智士】2人: 受异性伤害-8%
pub struct JinGuoZhiShi;
impl BondBehavior for JinGuoZhiShi {
    fn dmg_mods_a(sim: &BattleSim, src: URef, tgt: URef, _dmg_up: &mut f64, dmg_down: &mut f64) {
        if sim.u(src).gender != sim.u(tgt).gender && sim.is_bond_member(tgt, BondId::JinGuoZhiShi)
        {
            *dmg_down += 0.08;
        }
    }
}

/// 【刮骨疗毒】2人: 全队免伤和承疗+5%
pub struct GuaGuLiaoDu;
impl BondBehavior for GuaGuLiaoDu {
    fn prebattle(sim: &mut BattleSim, side: usize, _matched: &[usize]) {
        for u in &mut sim.teams[side] {
            u.dmg_down_perm += 0.05;
            u.heal_in_perm += 0.05;
        }
    }
}

/// 【英雄相惜】2人: 统率+8点
pub struct YingXiongXiangXi;
impl BondBehavior for YingXiongXiangXi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_def += 8.0;
        }
    }
}

/// 【白马骁骑】2人: 闪避后50%几率恢复兵力(20%，受武力)
pub struct BaiMaXiaoQi;
impl BondBehavior for BaiMaXiaoQi {
    fn on_dodge(sim: &mut BattleSim, defender: URef) {
        if sim.is_bond_member(defender, BondId::BaiMaXiaoQi) && sim.rng.random() < 0.50 {
            sim.apply_heal(defender, defender, 0.20, StatType::Atk, false, 0.0);
        }
    }
}

/// 【群雄割据】3人: 前2回合敌方主动概率-10%，追击概率-7%
pub struct QunXiongGeJu;
impl BondBehavior for QunXiongGeJu {
    fn setup_battle(sim: &mut BattleSim, side: usize) {
        let opp_side = 1 - side;
        if sim.has_bond(side, BondId::QunXiongGeJu) {
            for idx in 0..3 {
                let e = &mut sim.teams[opp_side][idx];
                e.add_temp(BuffKind::ActiveProb, -0.10, 2);
                e.add_temp(BuffKind::PursuitProb, -0.07, 2);
            }
        }
    }
}

/// 【黄天当立】3人: 每回合开始随机1友主动概率+12%1回合
pub struct HuangTianDangLi;
impl BondBehavior for HuangTianDangLi {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, _turn: i8) {
        if sim.has_bond(side, BondId::HuangTianDangLi) {
            let t = sim.rng.choose(units.as_slice());
            sim.um(t).add_temp(BuffKind::ActiveProb, 0.12, 1);
        }
    }
}

/// 【飞将羽翼】3人: 武最高偶数回合主动+20%，统最高奇数回合援护+50%
pub struct FeiJiangYuYi;
impl BondBehavior for FeiJiangYuYi {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {
        if !sim.has_bond(side, BondId::FeiJiangYuYi) {
            return;
        }
        if turn % 2 == 0 {
            if let Some(t) = sim.max_by_key(units, |x| x.atk()) {
                sim.um(t).add_temp(BuffKind::ActiveProb, 0.20, 1);
            }
        } else if let Some(t) = sim.max_by_key(units, |x| x.defense()) {
            sim.um(t).add_temp(BuffKind::AidChance, 0.50, 1);
        }
    }
}

/// 【曹氏家族】3人: 武力和统率+3%
pub struct CaoShiJiaZu;
impl BondBehavior for CaoShiJiaZu {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].base_atk *= 1.03;
            sim.teams[side][idx].base_def *= 1.03;
        }
    }
}

/// 【曹魏智囊】3人: 每回合伤兵最多缘分武将获1层抵御1回合
pub struct CaoWeiZhiNang;
impl BondBehavior for CaoWeiZhiNang {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, _turn: i8) {
        if !sim.has_bond(side, BondId::CaoWeiZhiNang) {
            return;
        }
        let mut ms = Pool::new();
        for &a in units.as_slice() {
            if sim.is_bond_member(a, BondId::CaoWeiZhiNang) {
                ms.push(a);
            }
        }
        if let Some(t) = sim.max_by_key(ms, |x| x.wounded) {
            let tu = sim.um(t);
            tu.resist_stacks = tu.resist_stacks.max(1);
            tu.resist_turns = 1;
        }
    }
}

/// 【五子良将】3人: 第3回合开始获20%(受已损兵力比)闪避2回合
pub struct WuZiLiangJiang;
impl BondBehavior for WuZiLiangJiang {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {
        if sim.has_bond(side, BondId::WuZiLiangJiang) && turn == 3 {
            for &a in units.as_slice() {
                if sim.is_bond_member(a, BondId::WuZiLiangJiang) {
                    let lr = sim.u(a).lost_ratio();
                    sim.um(a).add_temp(BuffKind::Dodge, 0.20 * (1.0 + lr), 2);
                }
            }
        }
    }
}

/// 【北定乌桓】2人: 击溃敌方后恢复兵力(200%，受最高属性及已损兵力比)
pub struct BeiDingWuHuan;
impl BondBehavior for BeiDingWuHuan {
    fn on_kill(sim: &mut BattleSim, killer: URef) {
        if sim.is_bond_member(killer, BondId::BeiDingWuHuan) {
            sim.apply_heal(killer, killer, 2.00, StatType::Highest, true, 0.0);
        }
    }
}

/// 【虎贲护主】3人: 武力免伤+8%
pub struct HuBenHuZhu;
impl BondBehavior for HuBenHuZhu {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].phys_dmg_down_perm += 0.08;
        }
    }
}

/// 【狼顾龙吟】2人: 每回合获8%兵力策反(受已损兵力比)1回合
pub struct LangGuLongYin;
impl BondBehavior for LangGuLongYin {
    fn start_turn(sim: &mut BattleSim, side: usize, units: Pool, _turn: i8) {
        if sim.has_bond(side, BondId::LangGuLongYin) {
            for &a in units.as_slice() {
                if sim.is_bond_member(a, BondId::LangGuLongYin) {
                    let lr = sim.u(a).lost_ratio();
                    sim.um(a)
                        .add_temp(BuffKind::LifestealInt, 0.08 * (1.0 + lr), 1);
                }
            }
        }
    }
}

/// 【韬晦同谋】2人: 进战获坚韧(免疫暴击)2回合
pub struct TaoHuiTongMou;
impl BondBehavior for TaoHuiTongMou {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            let u = &mut sim.teams[side][idx];
            u.tenacity_turns = u.tenacity_turns.max(2);
        }
    }
}

/// 【士族沉浮】2人: 智力免伤+6%
pub struct ShiZuChenFu;
impl BondBehavior for ShiZuChenFu {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].int_dmg_down_perm += 0.06;
        }
    }
}

/// 【相得益彰】2人: 武力+6点
pub struct XiangDeYiZhang;
impl BondBehavior for XiangDeYiZhang {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_atk += 6.0;
        }
    }
}

/// 【迅捷无伦】2人: 先攻+6点
pub struct XunJieWuLun;
impl BondBehavior for XunJieWuLun {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_spd += 6.0;
        }
    }
}

/// 【驱戎荡狄】2人: 武力+6点
pub struct QuRongDangDi;
impl BondBehavior for QuRongDangDi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_atk += 6.0;
        }
    }
}

/// 【河北双雄】2人: 对持续伤目标伤害+5%，受其伤害-5%
pub struct HeBeiShuangXiong;
impl BondBehavior for HeBeiShuangXiong {
    fn dmg_mods_a(sim: &BattleSim, src: URef, tgt: URef, dmg_up: &mut f64, dmg_down: &mut f64) {
        if sim.is_bond_member(src, BondId::HeBeiShuangXiong) && sim.u(tgt).has_dot() {
            *dmg_up += 0.05;
        }
        if sim.is_bond_member(tgt, BondId::HeBeiShuangXiong) && sim.u(src).has_dot() {
            *dmg_down += 0.05;
        }
    }
}

/// 【有凤来仪】2人: 同排首个被击溃前恢复15%伤兵并获另一方75%当前兵力盾甲
pub struct YouFengLaiYi;
impl BondBehavior for YouFengLaiYi {
    fn prevent_death(sim: &mut BattleSim, tgt: URef) -> bool {
        if !sim.is_bond_member(tgt, BondId::YouFengLaiYi) {
            return false;
        }
        let tgt_pos = sim.u(tgt).pos;
        let mut partner = None;
        for idx in 0..3 {
            let r = URef {
                side: tgt.side,
                idx,
            };
            if r != tgt
                && sim.is_bond_member(r, BondId::YouFengLaiYi)
                && sim.u(r).alive()
                && sim.u(r).pos == tgt_pos
            {
                partner = Some(r);
                break;
            }
        }
        if let Some(p_ref) = partner {
            if !sim.u(tgt).youfeng_triggered && !sim.u(p_ref).youfeng_triggered {
                let p_hp = sim.u(p_ref).hp;
                sim.um(p_ref).youfeng_triggered = true;
                let tu = sim.um(tgt);
                tu.youfeng_triggered = true;
                tu.hp = (tu.wounded * 0.15).max(1.0);
                tu.wounded *= 0.85;
                tu.shield += p_hp * 0.75;
                tu.shield_turns = tu.shield_turns.max(2);
                return true;
            }
        }
        false
    }
}

/// 【表面父子】2人: 武力免伤+12%，智力免伤-5%
pub struct BiaoMianFuZi;
impl BondBehavior for BiaoMianFuZi {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].phys_dmg_down_perm += 0.12;
            sim.teams[side][idx].int_dmg_down_perm -= 0.05;
        }
    }
}

/// 【狼狈为奸】2人: 武力+6点
pub struct LangBeiWeiJian;
impl BondBehavior for LangBeiWeiJian {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_atk += 6.0;
        }
    }
}

/// 【蔡氏父女】2人: 智力+6点
pub struct CaiShiFuNv;
impl BondBehavior for CaiShiFuNv {
    fn prebattle(sim: &mut BattleSim, side: usize, matched: &[usize]) {
        for &idx in matched {
            sim.teams[side][idx].perm_int += 6.0;
        }
    }
}

/// 【起死回生】2人: 第4回合结束恢复伤兵最多友方12%兵力
pub struct QiSiHuiSheng;
impl BondBehavior for QiSiHuiSheng {
    fn end_turn(sim: &mut BattleSim, side: usize, units: Pool, turn: i8) {
        if turn == 4 && sim.has_bond(side, BondId::QiSiHuiSheng) {
            if let Some(t) = sim.max_by_key(units, |x| x.wounded) {
                let fval = sim.u(t).max_hp * 0.12;
                sim.apply_heal(units.items[0], t, 0.0, StatType::Int, false, fval);
            }
        }
    }
}

/// 【魏之肱骨】2人: 造成和受到武力或智力伤害后有15%几率恢复自身兵力(20%，受武力)
pub struct WeiZhiGongGu;
impl BondBehavior for WeiZhiGongGu {
    fn after_damage(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, actual: f64) {
        if actual > 0.0 && !p.is_dot && matches!(p.dmg_type, DmgType::Phys | DmgType::Int) {
            if sim.u(src).alive()
                && sim.is_bond_member(src, BondId::WeiZhiGongGu)
                && sim.rng.random() < 0.15
            {
                sim.apply_heal(src, src, 0.20, StatType::Atk, false, 0.0);
            }
            if sim.u(tgt).alive()
                && sim.is_bond_member(tgt, BondId::WeiZhiGongGu)
                && sim.rng.random() < 0.15
            {
                sim.apply_heal(tgt, tgt, 0.20, StatType::Atk, false, 0.0);
            }
        }
    }
}

// ============================================================================
// BattleSim 缘分生命周期调度入口（严格保留原固定调用顺序）
// ============================================================================

impl<'a> BattleSim<'a> {
    pub fn _apply_bond_prebattle(&mut self, side: usize, bid: BondId, mask: u8) {
        let mut matched_idx = [0usize; 3];
        let mut mlen = 0usize;
        for idx in 0..3 {
            if (mask & (1u8 << idx)) != 0 {
                matched_idx[mlen] = idx;
                mlen += 1;
            }
        }
        let matched = &matched_idx[..mlen];
        dispatch_bond!(bid, prebattle(self, side, matched), default = ());
    }

    pub fn _check_yunqi_bond(&mut self, u: URef) {
        YunQiLongXiang::on_yunqi_heal(self, u);
    }

    pub(super) fn _bond_setup_battle(&mut self, side: usize) {
        QunXiongGeJu::setup_battle(self, side);
    }

    pub(super) fn _bond_start_turn(&mut self, side: usize, units: Pool, turn: i8) {
        WuHuShangJiang::start_turn(self, side, units, turn);
        XiShuZhiZhi::start_turn(self, side, units, turn);
        CaoWeiZhiNang::start_turn(self, side, units, turn);
        DongWuDuDu::start_turn(self, side, units, turn);
        LangGuLongYin::start_turn(self, side, units, turn);
        HuangTianDangLi::start_turn(self, side, units, turn);
        FeiJiangYuYi::start_turn(self, side, units, turn);
        WuZiLiangJiang::start_turn(self, side, units, turn);
    }

    pub(super) fn _bond_end_turn(&mut self, side: usize, units: Pool, turn: i8) {
        QiSiHuiSheng::end_turn(self, side, units, turn);
        CaiKanXiangPei::end_turn(self, side, units, turn);
    }

    #[inline]
    pub(super) fn _bond_on_ctrl_applied(&mut self, src: URef, tgt: URef) {
        JiangBiaoHuChen::on_ctrl_applied(self, src);
        JiangBiaoHuChen::on_ctrl_applied(self, tgt);
    }

    #[inline]
    pub(super) fn _bond_on_dodge(&mut self, defender: URef) {
        BaiMaXiaoQi::on_dodge(self, defender);
    }

    #[inline]
    pub(super) fn _bond_dmg_mods_a(
        &self,
        src: URef,
        tgt: URef,
        dmg_up: &mut f64,
        dmg_down: &mut f64,
    ) {
        HeBeiShuangXiong::dmg_mods_a(self, src, tgt, dmg_up, dmg_down);
        JinGuoYingHao::dmg_mods_a(self, src, tgt, dmg_up, dmg_down);
        JinGuoZhiShi::dmg_mods_a(self, src, tgt, dmg_up, dmg_down);
    }

    #[inline]
    pub(super) fn _bond_dmg_mods_b(&self, src: URef, tgt: URef, dmg_up: &mut f64) {
        ChiBiGongCheng::dmg_mods_b(self, src, tgt, dmg_up);
    }

    pub(super) fn _bond_taoyuan_share(
        &mut self,
        src: URef,
        tgt: URef,
        p: DmgParams,
        raw_dmg: &mut f64,
    ) {
        TaoYuanJieYi::taoyuan_share(self, src, tgt, p, raw_dmg);
    }

    #[inline]
    pub(super) fn _bond_after_skill_dmg(&mut self, src: URef, tgt: URef) {
        DingJunZhanJiang::after_skill_dmg(self, src, tgt);
        WuShengYiFeng::after_skill_dmg(self, src, tgt);
    }

    #[inline]
    pub(super) fn _bond_after_damage(
        &mut self,
        src: URef,
        tgt: URef,
        p: DmgParams,
        actual: f64,
    ) {
        WeiZhiGongGu::after_damage(self, src, tgt, p, actual);
    }

    pub(super) fn _bond_prevent_death(&mut self, tgt: URef) -> bool {
        YouFengLaiYi::prevent_death(self, tgt)
    }

    #[inline]
    pub(super) fn _bond_on_kill(&mut self, killer: URef) {
        BeiDingWuHuan::on_kill(self, killer);
    }
}
