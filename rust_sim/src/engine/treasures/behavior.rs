//! 宝物行为 trait（默认空实现；每件宝物只需覆写自身用到的生命周期钩子）。

use crate::engine::{BattleSim, DmgParams, Pool, URef};

#[allow(unused_variables)]
pub trait TreasureBehavior {
    /// 是否为需要准备 1 回合的主动宝物。
    const IS_PREP: bool = false;

    /// 战前静态属性与开局增益初始化。
    fn prebattle(sim: &mut BattleSim, u: URef) {}
    /// 战斗首回合建场阶段（对敌方施加开局减益等）。
    fn setup_battle(sim: &mut BattleSim, u: URef, opp_side: usize) {}
    /// 每回合开始阶段。
    fn start_turn(sim: &mut BattleSim, u: URef, units: Pool, turn: i8) {}
    /// 每回合结束阶段。
    fn end_turn(sim: &mut BattleSim, u: URef, turn: i8) {}
    /// 行动前净化判定（普攻/主动前）。
    fn before_action_cleanse(sim: &mut BattleSim, u: URef) {}
    /// 冲锋成功后触发。
    fn on_charge_success(sim: &mut BattleSim, u: URef, t_c: URef) {}
    /// 主动阶段行动前触发。
    fn on_active_phase_pre(sim: &mut BattleSim, u: URef) {}
    /// 主动阶段行动后触发。
    fn on_active_phase_post(sim: &mut BattleSim, u: URef) {}
    /// 释放准备宝物后触发。
    fn on_prep_released(sim: &mut BattleSim, u: URef) {}
    /// 主动宝物主体释放。
    fn exec_active(sim: &mut BattleSim, u: URef, gj_bonus: f64, from_jinfan: bool) {}
    /// 追击宝物主体释放。
    fn cast_pursuit(sim: &mut BattleSim, u: URef) {}
    /// 敌方累计普攻满 8 次触发。
    fn on_enemy_normal_attack_counter(sim: &mut BattleSim, defender: URef, attacker: URef) {}
    /// 受到普攻命中后触发。
    fn on_normal_hit_tgt(sim: &mut BattleSim, tgt: URef) {}
    /// 普攻后对自身触发（溅射、追打、计数等）。
    fn on_normal_after_src(sim: &mut BattleSim, u: URef, others: Pool, dmg: f64) {}
    /// 友方获得增益后触发（`u` 为宝物持有者，`target` 为获益友方）。
    fn on_buff_gained(sim: &mut BattleSim, u: URef, target: URef) {}
    /// 施加负面后触发（`src` 为宝物持有者，`tgt` 为目标）。
    fn on_debuff_applied(sim: &mut BattleSim, src: URef, tgt: URef) {}
    /// 敌方施疗后触发（`e` 为宝物持有者，`src` 为施疗敌方）。
    fn after_heal(sim: &mut BattleSim, e: URef, src: URef) {}
    /// 闪避后触发。
    fn on_dodge(sim: &mut BattleSim, defender: URef) {}
    /// 伤害管线前段（进攻方增伤）。
    fn dmg_mods_src_a(sim: &BattleSim, src: URef, tgt: URef, p: DmgParams, dmg_up: &mut f64) {}
    /// 伤害管线中段（受击方免伤）。
    fn dmg_mods_tgt_b(sim: &BattleSim, tgt: URef, p: DmgParams, dmg_down: &mut f64) {}
    /// 造成伤害后触发（团队级效果如遁甲天书）。
    fn after_damage_src(sim: &mut BattleSim, src: URef, p: DmgParams, actual: f64) {}
    /// 受到伤害后触发。
    fn on_damaged(sim: &mut BattleSim, src: URef, tgt: URef, p: DmgParams, actual: f64) {}
    /// 兵力比例阈值触发。
    fn on_hp_threshold(sim: &mut BattleSim, u: URef, r: f64) {}
}
