//! 武将行为特征（Trait）：所有生命周期钩子均有默认空实现。
//! 每个武将只需定义零大小结构体（ZST）并实现自己用到的钩子，通过 `heroes/mod.rs`
//! 中的 `dispatch_hero!` 宏做零开销静态分发（无虚表、无堆分配、无散落 `if hero ==`）。

use crate::engine::{BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::DmgType;

pub trait HeroBehavior {
    // === 阵营加成与发动配置 ===

    /// 3 阵营各异时的跨阵营“同阵营加成”判定。
    #[inline]
    fn faction_bonus_3(_units: &[Unit; 3], _counts: &[u8; 4]) -> Option<(f64, Option<usize>)> {
        None
    }

    /// 2 阵营组合时的跨阵营“同阵营加成”判定。
    #[inline]
    fn faction_bridge_2(
        _u: &Unit,
        _units: &[Unit; 3],
        _counts: &[u8; 4],
    ) -> Option<(f64, Option<usize>)> {
        None
    }

    /// 跨阵营桥梁生效时，给桥梁武将的额外常驻加成（例如荀彧/华佗）。
    #[inline]
    fn on_faction_bridge(_team: &mut [Unit; 3], _bridge_idx: usize) {}

    /// 自带主动战法的基础发动率与是否需要准备 1 回合。
    #[inline]
    fn innate_active_spec(_sim: &BattleSim, _u: URef) -> Option<(f64, bool)> {
        None
    }

    // === 备战 / 自带主动 ===

    #[inline]
    fn prebattle(_sim: &mut BattleSim, _u: URef) {}

    #[inline]
    fn setup_battle(_sim: &mut BattleSim, _u: URef, _side: usize, _opp_side: usize) {}

    #[inline]
    fn cast_innate_active(_sim: &mut BattleSim, _u: URef) {}

    // === 回合阶段钩子 ===

    #[inline]
    fn on_start_turn(_sim: &mut BattleSim, _u: URef, _units: Pool, _turn: i8) {}

    #[inline]
    fn on_end_turn(_sim: &mut BattleSim, _u: URef, _turn: i8) {}

    /// 休整回血时是否同时驱散全部负面（法正 sk2）。
    #[inline]
    fn cleanses_on_xiuzheng(_u: &Unit) -> bool {
        false
    }

    /// 持续伤害结算倍率修正（仅作用于施加者自身施加的持续伤害，例如张宝 sk2【黑风妖术】）。
    #[inline]
    fn dot_tick_rate_mult(_u: &Unit) -> f64 {
        1.0
    }

    /// 是否使全队屯田每回合额外衰减 1 层（邓艾 sk1）。
    #[inline]
    fn reduces_tuntian_decay(_u: &Unit) -> bool {
        false
    }

    // === 普攻 / 追击 / 主动阶段钩子 ===

    #[inline]
    fn on_normal_phase_start(_sim: &mut BattleSim, _u: URef) {}

    #[inline]
    fn on_first_turn_normal(_sim: &mut BattleSim, _u: URef) {}

    #[inline]
    fn override_combo(_sim: &BattleSim, _u: URef, _combo_p: &mut f64) {}

    #[inline]
    fn on_before_normal_attack_ally(_sim: &mut BattleSim, _ally: URef, _actor: URef) {}

    #[inline]
    fn normal_attack_flat_bonus(_sim: &BattleSim, _u: URef) -> f64 {
        0.0
    }

    #[inline]
    fn on_normal_hit_tgt(_sim: &mut BattleSim, _attacker: URef, _tgt: URef) {}

    #[inline]
    fn on_normal_after_src(
        _sim: &mut BattleSim,
        _u: URef,
        _tgt: URef,
        _others: Pool,
        _dmg: f64,
    ) {
    }

    #[inline]
    fn on_pursuit_innate(_sim: &mut BattleSim, _u: URef, _p_mod: f64, _force_pursuit: bool) {}

    #[inline]
    fn on_active_phase_ally(_sim: &mut BattleSim, _ally: URef, _actor: URef) {}

    #[inline]
    fn on_active_phase_pre(_sim: &mut BattleSim, _u: URef) {}

    #[inline]
    fn on_active_phase_post(_sim: &mut BattleSim, _u: URef) {}

    #[inline]
    fn on_hyy_target_post(_sim: &mut BattleSim, _ally: URef, _actor: URef) {}

    // === 统一效果钩子 ===

    #[inline]
    fn on_apply_debuff_duration(_sim: &mut BattleSim, _src: URef, _tgt: URef, _turns: &mut i8) {}

    #[inline]
    fn on_debuff_applied_unit(_sim: &mut BattleSim, _r: URef) {}

    #[inline]
    fn on_dot_applied_ally(_sim: &mut BattleSim, _ally: URef, _dur2: i8) {}

    #[inline]
    fn heal_rate_bonus(_sim: &BattleSim, _src: URef, _tgt: URef, _rate: &mut f64) {}

    #[inline]
    fn after_heal(_sim: &mut BattleSim, _src: URef, _tgt: URef) {}

    // === 伤害链 / 闪避 / 血线 / 阵亡钩子 ===

    #[inline]
    fn dodge_bonus(_a: &Unit, _src_has_dot: bool) -> f64 {
        0.0
    }

    #[inline]
    fn on_dodge(_sim: &mut BattleSim, _defender: URef) {}

    #[inline]
    fn can_deal_damage(_sim: &BattleSim, _src: URef, _is_dot: bool) -> bool {
        true
    }

    #[inline]
    fn on_resist_consumed_ally(_sim: &mut BattleSim, _ally: URef, _al: Pool) {}

    #[inline]
    fn on_skill_dmg_up_ally(
        _sim: &mut BattleSim,
        _ally: URef,
        _dmg_type: DmgType,
        _dmg_up: &mut f64,
    ) {
    }

    #[inline]
    fn on_int_skill_dmg_down_ally(_a: &Unit, _dmg_down: &mut f64) {}

    #[inline]
    fn on_dmg_mods_src_a(_sim: &BattleSim, _src: URef, _tgt: URef, _dmg_up: &mut f64) {}

    #[inline]
    fn on_dmg_mods_tgt_b(_sim: &BattleSim, _src: URef, _tgt: URef, _dmg_down: &mut f64) {}

    #[inline]
    fn on_controlled_dmg_up_ally(_a: &Unit, _dmg_up: &mut f64) {}

    #[inline]
    fn on_dmg_mods_tgt_c(_sim: &BattleSim, _src: URef, _tgt: URef, _dmg_down: &mut f64) {}

    #[inline]
    fn on_dmg_mods_src_c(_sim: &BattleSim, _src: URef, _tgt: URef, _dmg_up: &mut f64) {}

    #[inline]
    fn on_crit_mods(
        _sim: &BattleSim,
        _src: URef,
        _tgt: URef,
        _p: DmgParams,
        _crit_p: &mut f64,
        _crit_d: &mut f64,
    ) {
    }

    #[inline]
    fn on_crit_ally(_sim: &mut BattleSim, _ally: URef) {}

    #[inline]
    fn on_raw_dmg_mods_tgt(_sim: &BattleSim, _tgt: URef, _p: DmgParams, _raw_dmg: &mut f64) {}

    #[inline]
    fn on_raw_dmg_mods_src(
        _sim: &mut BattleSim,
        _src: URef,
        _tgt: URef,
        _p: DmgParams,
        _raw_dmg: &mut f64,
    ) {
    }

    #[inline]
    fn after_skill_dmg_src(_sim: &mut BattleSim, _src: URef, _tgt: URef) {}

    #[inline]
    fn on_damaged(_sim: &mut BattleSim, _src: URef, _tgt: URef, _p: DmgParams) {}

    #[inline]
    fn on_after_phys_skill_ally(_sim: &mut BattleSim, _ally: URef, _src: URef) {}

    #[inline]
    fn on_after_phys_hit_src(_sim: &mut BattleSim, _src: URef, _tgt: URef) {}

    #[inline]
    fn on_team_hp_loss(_a: &mut Unit, _stacks: i8) {}

    #[inline]
    fn prevent_death(_sim: &mut BattleSim, _tgt: URef) -> bool {
        false
    }

    #[inline]
    fn on_hp_threshold(_sim: &mut BattleSim, _u: URef, _r: f64) {}

    #[inline]
    fn on_ally_killed(_sim: &mut BattleSim, _ally: URef) {}

    #[inline]
    fn on_any_killed(_sim: &mut BattleSim, _r: URef) {}

    // === 宝物联动与状态收口钩子 ===

    /// 释放主动宝物后的额外联动（周瑜、关银屏）。
    #[inline]
    fn on_active_treasure_cast(_sim: &mut BattleSim, _u: URef) {}

    /// 主动宝物伤害加成（郭嘉 sk2）。
    #[inline]
    fn active_treasure_dmg_bonus(_sim: &BattleSim, _u: URef) -> f64 {
        0.0
    }

    /// 特殊宝物（孔雀羽扇/郎将印）施加负面时的武将附加效果（张宝妖术）。
    #[inline]
    fn on_apply_special_debuff(_sim: &mut BattleSim, _tgt: URef, _dur: i8) {}

    /// 消费并清零武将自带的下次主动概率加成（关银屏）。
    #[inline]
    fn consume_active_prob_bonus(_u: &mut Unit) -> f64 {
        0.0
    }

    /// 每回合初重置武将专属计数（吕布/张辽/公孙瓒）。
    #[inline]
    fn reset_turn_state(_u: &mut Unit) {}

    /// 伤害公式中依赖攻击者自身武将状态的增伤（张辽破势/典韦忠勇/赵云龙胆）。
    #[inline]
    fn dmg_state_mods_src(_u: &Unit, _p: DmgParams, _dmg_up: &mut f64) {}

    /// 暴击率中依赖攻击者武将状态的加成（甘宁锐气）。
    #[inline]
    fn crit_state_mods_src(_u: &Unit, _p: DmgParams, _crit_p: &mut f64) {}

    /// 武/智/统实时通用加成（赵云 sk2 云龙层数每层 +15 点）。
    #[inline]
    fn stat_bonus_all(_u: &Unit) -> f64 {
        0.0
    }
}
