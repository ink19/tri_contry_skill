//! 武将模块入口：`HeroBehavior` Trait + `dispatch_hero!` 零开销静态分发宏。
//! 每位武将的所有技能、被动与生命周期钩子均封装在 `wei.rs` / `shu.rs` / `wu.rs` / `qun.rs`
//! 中对应的 `impl HeroBehavior for <Hero>` 块内，彻底消除散落的 `if hero == ...`。

pub mod behavior;
pub mod qun;
pub mod shu;
pub mod wei;
pub mod wu;

use crate::engine::heroes::behavior::HeroBehavior;
use crate::engine::{BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::{BuffKind, DmgType, Gender, HeroId, StatType};

/// 将 `HeroId` 静态分发到对应武将零大小结构体的 `HeroBehavior` 实现（零虚表、零堆分配）。
macro_rules! dispatch_hero {
    ($hero:expr, $method:ident ( $($arg:expr),* $(,)? ), default = $def:expr) => {
        match $hero {
            // 魏
            HeroId::CaoCao => wei::CaoCao::$method($($arg),*),
            HeroId::SiMaYi => wei::SiMaYi::$method($($arg),*),
            HeroId::ZhangLiao => wei::ZhangLiao::$method($($arg),*),
            HeroId::DianWei => wei::DianWei::$method($($arg),*),
            HeroId::DengAi => wei::DengAi::$method($($arg),*),
            HeroId::LiDian => wei::LiDian::$method($($arg),*),
            HeroId::XiaHouYuan => wei::XiaHouYuan::$method($($arg),*),
            HeroId::GuoJia => wei::GuoJia::$method($($arg),*),
            HeroId::XunYu => wei::XunYu::$method($($arg),*),
            HeroId::YuJin => wei::YuJin::$method($($arg),*),
            HeroId::XuHuang => wei::XuHuang::$method($($arg),*),
            HeroId::XuChu => wei::XuChu::$method($($arg),*),
            HeroId::XiaHouDun => wei::XiaHouDun::$method($($arg),*),
            HeroId::CaoRen => wei::CaoRen::$method($($arg),*),
            HeroId::ZhangChunHua => wei::ZhangChunHua::$method($($arg),*),
            HeroId::LeJin => wei::LeJin::$method($($arg),*),
            HeroId::CaoHong => wei::CaoHong::$method($($arg),*),
            HeroId::CaoZhang => wei::CaoZhang::$method($($arg),*),
            HeroId::NiuJin => wei::NiuJin::$method($($arg),*),
            HeroId::ChenQun => wei::ChenQun::$method($($arg),*),
            // 蜀
            HeroId::GuanYu => shu::GuanYu::$method($($arg),*),
            HeroId::LiuBei => shu::LiuBei::$method($($arg),*),
            HeroId::ZhuGeLiang => shu::ZhuGeLiang::$method($($arg),*),
            HeroId::MaChao => shu::MaChao::$method($($arg),*),
            HeroId::PangTong => shu::PangTong::$method($($arg),*),
            HeroId::ZhangFei => shu::ZhangFei::$method($($arg),*),
            HeroId::FaZheng => shu::FaZheng::$method($($arg),*),
            HeroId::ZhaoYun => shu::ZhaoYun::$method($($arg),*),
            HeroId::HuangZhong => shu::HuangZhong::$method($($arg),*),
            HeroId::HuangYueYing => shu::HuangYueYing::$method($($arg),*),
            HeroId::ChenDao => shu::ChenDao::$method($($arg),*),
            HeroId::MaYunLu => shu::MaYunLu::$method($($arg),*),
            HeroId::GuanYinPing => shu::GuanYinPing::$method($($arg),*),
            HeroId::MengDa => shu::MengDa::$method($($arg),*),
            HeroId::GuanPing => shu::GuanPing::$method($($arg),*),
            HeroId::MaDai => shu::MaDai::$method($($arg),*),
            HeroId::ZhangBaoShu => shu::ZhangBaoShu::$method($($arg),*),
            HeroId::MaLiang => shu::MaLiang::$method($($arg),*),
            HeroId::MaSu => shu::MaSu::$method($($arg),*),
            // 吴
            HeroId::SunJian => wu::SunJian::$method($($arg),*),
            HeroId::SunQuan => wu::SunQuan::$method($($arg),*),
            HeroId::ZhouYu => wu::ZhouYu::$method($($arg),*),
            HeroId::ZhouTai => wu::ZhouTai::$method($($arg),*),
            HeroId::SunCe => wu::SunCe::$method($($arg),*),
            HeroId::GanNing => wu::GanNing::$method($($arg),*),
            HeroId::LuSu => wu::LuSu::$method($($arg),*),
            HeroId::HuangGai => wu::HuangGai::$method($($arg),*),
            HeroId::LvMeng => wu::LvMeng::$method($($arg),*),
            HeroId::TaiShiCi => wu::TaiShiCi::$method($($arg),*),
            HeroId::SunShangXiang => wu::SunShangXiang::$method($($arg),*),
            HeroId::DaQiao => wu::DaQiao::$method($($arg),*),
            HeroId::XiaoQiao => wu::XiaoQiao::$method($($arg),*),
            HeroId::ChengPu => wu::ChengPu::$method($($arg),*),
            HeroId::ZhangZhao => wu::ZhangZhao::$method($($arg),*),
            HeroId::XuSheng => wu::XuSheng::$method($($arg),*),
            HeroId::DingFeng => wu::DingFeng::$method($($arg),*),
            HeroId::LingCao => wu::LingCao::$method($($arg),*),
            HeroId::HanDang => wu::HanDang::$method($($arg),*),
            HeroId::PanZhang => wu::PanZhang::$method($($arg),*),
            HeroId::ZhuGeJin => wu::ZhuGeJin::$method($($arg),*),
            // 群
            HeroId::LvBu => qun::LvBu::$method($($arg),*),
            HeroId::YuanShao => qun::YuanShao::$method($($arg),*),
            HeroId::HuaTuo => qun::HuaTuo::$method($($arg),*),
            HeroId::DiaoChan => qun::DiaoChan::$method($($arg),*),
            HeroId::GongSunZan => qun::GongSunZan::$method($($arg),*),
            HeroId::ZhangJiao => qun::ZhangJiao::$method($($arg),*),
            HeroId::ZhangBaoQun => qun::ZhangBaoQun::$method($($arg),*),
            HeroId::ZhangLiang => qun::ZhangLiang::$method($($arg),*),
            HeroId::GaoShun => qun::GaoShun::$method($($arg),*),
            HeroId::WenChou => qun::WenChou::$method($($arg),*),
            HeroId::LiRu => qun::LiRu::$method($($arg),*),
            HeroId::CaiYan => qun::CaiYan::$method($($arg),*),
            HeroId::YanLiang => qun::YanLiang::$method($($arg),*),
            HeroId::ZhangLu => qun::ZhangLu::$method($($arg),*),
            HeroId::GuanHai => qun::GuanHai::$method($($arg),*),
            HeroId::GaoLan => qun::GaoLan::$method($($arg),*),
            HeroId::ShenPei => qun::ShenPei::$method($($arg),*),
            HeroId::ZhangYan => qun::ZhangYan::$method($($arg),*),
            HeroId::HuCheEr => qun::HuCheEr::$method($($arg),*),
        }
    };
}

/// 武将提供的跨阵营“同阵营加成”判定（供 `check_faction_bonus` 调用）。
pub fn hero_faction_bonus(
    units: &[Unit; 3],
    counts: &[u8; 4],
    distinct: usize,
) -> Option<(f64, Option<usize>)> {
    if distinct == 3 {
        // 严格保持原检查顺序：诸葛亮优先于袁绍
        if let Some(r) = shu::ZhuGeLiang::faction_bonus_3(units, counts) {
            return Some(r);
        }
        if let Some(r) = qun::YuanShao::faction_bonus_3(units, counts) {
            return Some(r);
        }
    }
    if distinct == 2 {
        for u in units {
            let res = dispatch_hero!(u.hero, faction_bridge_2(u, units, counts), default = None);
            if res.is_some() {
                return res;
            }
        }
    }
    None
}

impl<'a> BattleSim<'a> {
    // === 备战 / 主动发动率 / 自带主动 ===

    #[inline]
    pub fn _apply_hero_prebattle(&mut self, u: URef) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, prebattle(self, u), default = ());
    }

    #[inline]
    pub fn _cast_innate_active(&mut self, u: URef) {
        if self.enemies(u).is_empty() || self.allies(u).is_empty() {
            return;
        }
        let hero = self.u(u).hero;
        dispatch_hero!(hero, cast_innate_active(self, u), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_faction_bridge(&mut self, side: usize, bridge_idx: usize) {
        wei::XunYu::on_faction_bridge(&mut self.teams[side], bridge_idx);
        qun::HuaTuo::on_faction_bridge(&mut self.teams[side], bridge_idx);
    }

    #[inline]
    pub(super) fn _hero_innate_active_spec(&self, u: URef) -> Option<(f64, bool)> {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, innate_active_spec(self, u), default = None)
    }

    // === 战斗阶段钩子 ===

    #[inline]
    pub(super) fn _hero_setup_battle(&mut self, u: URef, side: usize, opp_side: usize) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, setup_battle(self, u, side, opp_side), default = ());
    }

    #[inline]
    pub(super) fn _hero_start_turn(&mut self, u: URef, units: Pool, turn: i8) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_start_turn(self, u, units, turn), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_xiuzheng_heal_cleanse(&mut self, u: URef, units: Pool) {
        let cleanse = units.as_slice().iter().any(|&a| {
            let au = self.u(a);
            dispatch_hero!(au.hero, cleanses_on_xiuzheng(au), default = false)
        });
        if cleanse {
            self.um(u).cleanse(99, false);
        }
    }

    #[inline]
    pub(super) fn _hero_dot_tick_rate_mult(&self, src_side: usize) -> f64 {
        for idx in 0..3 {
            let x = &self.teams[src_side][idx];
            if x.alive() {
                let m = dispatch_hero!(x.hero, dot_tick_rate_mult(x), default = 1.0);
                if m != 1.0 {
                    return m;
                }
            }
        }
        1.0
    }

    #[inline]
    pub(super) fn _hero_on_normal_phase_start(&mut self, u: URef) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_normal_phase_start(self, u), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_first_turn_normal(&mut self, u: URef) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_first_turn_normal(self, u), default = ());
    }

    #[inline]
    pub(super) fn _hero_combo_override(&self, u: URef, combo_p: &mut f64) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, override_combo(self, u, combo_p), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_active_phase_allies(&mut self, u: URef) {
        let al = self.allies(u);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_active_phase_ally(self, a, u), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_on_active_phase_pre(&mut self, u: URef) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_active_phase_pre(self, u), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_active_phase_post(&mut self, u: URef) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_active_phase_post(self, u), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_hyy_target_post(&mut self, u: URef) {
        let al = self.allies(u);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_hyy_target_post(self, a, u), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_before_normal_attack_allies(&mut self, u: URef) {
        let al = self.allies(u);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_before_normal_attack_ally(self, a, u), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_normal_attack_flat_bonus(&self, u: URef) -> f64 {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, normal_attack_flat_bonus(self, u), default = 0.0)
    }

    #[inline]
    pub(super) fn _hero_on_normal_hit_tgt(&mut self, attacker: URef, tgt: URef) {
        let hero = self.u(tgt).hero;
        dispatch_hero!(hero, on_normal_hit_tgt(self, attacker, tgt), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_normal_after_src(&mut self, u: URef, tgt: URef, others: Pool, dmg: f64) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_normal_after_src(self, u, tgt, others, dmg), default = ());
    }

    #[inline]
    pub(super) fn _hero_pursuit_innate(&mut self, u: URef, p_mod: f64, force_pursuit: bool) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_pursuit_innate(self, u, p_mod, force_pursuit), default = ());
    }

    #[inline]
    pub(super) fn _hero_has_dengai_sk1(&self, units: Pool) -> bool {
        units.as_slice().iter().any(|&a| {
            let au = self.u(a);
            dispatch_hero!(au.hero, reduces_tuntian_decay(au), default = false)
        })
    }

    #[inline]
    pub(super) fn _hero_end_turn(&mut self, u: URef, turn: i8) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_end_turn(self, u, turn), default = ());
    }

    // === 统一效果钩子 ===

    #[inline]
    pub(super) fn _hero_on_apply_debuff_duration(&mut self, src: URef, tgt: URef, turns: &mut i8) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, on_apply_debuff_duration(self, src, tgt, turns), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_debuff_applied_all(&mut self) {
        for side in 0..2 {
            for idx in 0..3 {
                let r = URef { side, idx };
                if self.u(r).alive() {
                    let hero = self.u(r).hero;
                    dispatch_hero!(hero, on_debuff_applied_unit(self, r), default = ());
                }
            }
        }
    }

    #[inline]
    pub(super) fn _hero_on_dot_applied(&mut self, src: URef) {
        let al = self.allies(src);
        let dur2 = self.ad(2);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_dot_applied_ally(self, a, dur2), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_heal_rate_bonus(&self, src: URef, tgt: URef, rate: &mut f64) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, heal_rate_bonus(self, src, tgt, rate), default = ());
    }

    #[inline]
    pub(super) fn _hero_after_heal(&mut self, src: URef, tgt: URef) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, after_heal(self, src, tgt), default = ());
    }

    // === 伤害链钩子 ===

    #[inline]
    pub(super) fn _hero_dodge_bonus(&self, tgt: URef, src_has_dot: bool) -> f64 {
        let mut bonus = 0.0;
        for idx in 0..3 {
            let a = &self.teams[tgt.side][idx];
            if a.alive() {
                bonus += dispatch_hero!(a.hero, dodge_bonus(a, src_has_dot), default = 0.0);
            }
        }
        bonus
    }

    #[inline]
    pub(super) fn _hero_on_dodge(&mut self, defender: URef) {
        let hero = self.u(defender).hero;
        dispatch_hero!(hero, on_dodge(self, defender), default = ());
    }

    #[inline]
    pub(super) fn _hero_can_deal_damage(&self, src: URef, is_dot: bool) -> bool {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, can_deal_damage(self, src, is_dot), default = true)
    }

    #[inline]
    pub(super) fn _hero_on_resist_consumed(&mut self, tgt: URef) {
        let al = self.allies(tgt);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_resist_consumed_ally(self, a, al), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_on_skill_dmg_up_allies(
        &mut self,
        src: URef,
        dmg_type: DmgType,
        dmg_up: &mut f64,
    ) {
        for idx in 0..3 {
            let a_ref = URef {
                side: src.side,
                idx,
            };
            if self.u(a_ref).alive() {
                let hero = self.u(a_ref).hero;
                dispatch_hero!(hero, on_skill_dmg_up_ally(self, a_ref, dmg_type, dmg_up), default = ());
            }
        }
    }

    #[inline]
    pub(super) fn _hero_on_int_skill_dmg_down_allies(&self, tgt_side: usize, dmg_down: &mut f64) {
        for idx in 0..3 {
            let a = &self.teams[tgt_side][idx];
            if a.alive() {
                dispatch_hero!(a.hero, on_int_skill_dmg_down_ally(a, dmg_down), default = ());
            }
        }
    }

    #[inline]
    pub(super) fn _hero_dmg_mods_a(&self, src: URef, tgt: URef, dmg_up: &mut f64) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, on_dmg_mods_src_a(self, src, tgt, dmg_up), default = ());
    }

    #[inline]
    pub(super) fn _hero_dmg_mods_b(&self, src: URef, tgt: URef, dmg_down: &mut f64) {
        let hero = self.u(tgt).hero;
        dispatch_hero!(hero, on_dmg_mods_tgt_b(self, src, tgt, dmg_down), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_controlled_dmg_up(&self, src_side: usize, dmg_up: &mut f64) {
        for idx in 0..3 {
            let a = &self.teams[src_side][idx];
            if a.alive() {
                dispatch_hero!(a.hero, on_controlled_dmg_up_ally(a, dmg_up), default = ());
            }
        }
    }

    #[inline]
    pub(super) fn _hero_dmg_mods_c(
        &self,
        src: URef,
        tgt: URef,
        dmg_up: &mut f64,
        dmg_down: &mut f64,
    ) {
        let tgt_hero = self.u(tgt).hero;
        dispatch_hero!(tgt_hero, on_dmg_mods_tgt_c(self, src, tgt, dmg_down), default = ());
        let src_hero = self.u(src).hero;
        dispatch_hero!(src_hero, on_dmg_mods_src_c(self, src, tgt, dmg_up), default = ());
    }

    #[inline]
    pub(super) fn _hero_crit_mods(
        &self,
        src: URef,
        tgt: URef,
        p: DmgParams,
        crit_p: &mut f64,
        crit_d: &mut f64,
    ) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, on_crit_mods(self, src, tgt, p, crit_p, crit_d), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_crit(&mut self, src: URef) {
        let al = self.allies(src);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_crit_ally(self, a), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_raw_dmg_mods(
        &mut self,
        src: URef,
        tgt: URef,
        p: DmgParams,
        raw_dmg: &mut f64,
    ) {
        let tgt_hero = self.u(tgt).hero;
        dispatch_hero!(tgt_hero, on_raw_dmg_mods_tgt(self, tgt, p, raw_dmg), default = ());
        let src_hero = self.u(src).hero;
        dispatch_hero!(src_hero, on_raw_dmg_mods_src(self, src, tgt, p, raw_dmg), default = ());
    }

    #[inline]
    pub(super) fn _hero_after_skill_dmg_src(&mut self, src: URef, tgt: URef) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, after_skill_dmg_src(self, src, tgt), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_damaged(&mut self, src: URef, tgt: URef, p: DmgParams) {
        let hero = self.u(tgt).hero;
        dispatch_hero!(hero, on_damaged(self, src, tgt, p), default = ());
    }

    #[inline]
    pub(super) fn _hero_after_phys_skill_hit(&mut self, src: URef, tgt: URef) {
        let al = self.allies_by_side(tgt.side);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_after_phys_skill_ally(self, a, src), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_after_phys_hit_src(&mut self, src: URef, tgt: URef) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, on_after_phys_hit_src(self, src, tgt), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_team_hp_loss(&mut self, side: usize, stacks: i8) {
        for idx in 0..3 {
            let a = &mut self.teams[side][idx];
            if a.alive() {
                dispatch_hero!(a.hero, on_team_hp_loss(a, stacks), default = ());
            }
        }
    }

    #[inline]
    pub(super) fn _hero_prevent_death(&mut self, tgt: URef) -> bool {
        let hero = self.u(tgt).hero;
        dispatch_hero!(hero, prevent_death(self, tgt), default = false)
    }

    #[inline]
    pub(super) fn _hero_hp_threshold(&mut self, u: URef, r: f64) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_hp_threshold(self, u, r), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_ally_killed(&mut self, victim: URef) {
        let al = self.allies(victim);
        for &a in al.as_slice() {
            let hero = self.u(a).hero;
            dispatch_hero!(hero, on_ally_killed(self, a), default = ());
        }
    }

    #[inline]
    pub(super) fn _hero_on_any_killed(&mut self, victim: URef) {
        for side in 0..2 {
            for idx in 0..3 {
                let r = URef { side, idx };
                if r != victim && self.u(r).alive() {
                    let hero = self.u(r).hero;
                    dispatch_hero!(hero, on_any_killed(self, r), default = ());
                }
            }
        }
    }

    // === 宝物联动与跨目标武将状态收口 ===

    #[inline]
    pub(super) fn _hero_on_active_treasure_cast(&mut self, u: URef) {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, on_active_treasure_cast(self, u), default = ());
    }

    #[inline]
    pub(super) fn _hero_active_treasure_dmg_bonus(&self, u: URef) -> f64 {
        let hero = self.u(u).hero;
        dispatch_hero!(hero, active_treasure_dmg_bonus(self, u), default = 0.0)
    }

    #[inline]
    pub(super) fn _hero_on_apply_special_debuff(&mut self, src: URef, tgt: URef, dur: i8) {
        let hero = self.u(src).hero;
        dispatch_hero!(hero, on_apply_special_debuff(self, tgt, dur), default = ());
    }

    #[inline]
    pub(super) fn _hero_consume_active_prob_bonus(&mut self, u: URef) -> f64 {
        let uu = self.um(u);
        dispatch_hero!(uu.hero, consume_active_prob_bonus(uu), default = 0.0)
    }

    #[inline]
    pub(super) fn _hero_reset_turn_state(&mut self, u: URef) {
        let uu = self.um(u);
        dispatch_hero!(uu.hero, reset_turn_state(uu), default = ());
    }

    #[inline]
    pub(super) fn _hero_on_resist_block(&mut self, tgt: URef) {
        if self.u(tgt).resist_from_zhoutai > 0 {
            self.um(tgt).resist_from_zhoutai -= 1;
            self._hero_on_resist_consumed(tgt);
        }
    }

    #[inline]
    pub(super) fn _hero_dmg_state_mods_src(&self, src: URef, p: DmgParams, dmg_up: &mut f64) {
        let su = self.u(src);
        dispatch_hero!(su.hero, dmg_state_mods_src(su, p, dmg_up), default = ());
        if su.dengai_tuntian > 0 {
            *dmg_up += (su.dengai_tuntian as f64) * 0.01;
        }
    }

    #[inline]
    pub(super) fn _hero_dmg_state_mods_tgt(
        &self,
        src: URef,
        tgt: URef,
        p: DmgParams,
        dmg_down: &mut f64,
    ) {
        let tu = self.u(tgt);
        if tu.dengai_tuntian > 0 {
            *dmg_down += (tu.dengai_tuntian as f64) * 0.01;
        }
        if !p.is_skill && !p.is_dot && tu.resist_from_zhoutai > 0 {
            *dmg_down += 0.40;
        }
        let hyy_dr = tu.get_temp(BuffKind::HyyMaleDr);
        if hyy_dr > 0.0 && self.u(src).gender == Gender::M {
            *dmg_down += hyy_dr;
        }
    }

    #[inline]
    pub(super) fn _hero_crit_state_mods_src(&self, src: URef, p: DmgParams, crit_p: &mut f64) {
        let su = self.u(src);
        dispatch_hero!(su.hero, crit_state_mods_src(su, p, crit_p), default = ());
    }

    #[inline]
    pub(super) fn _hero_hit_state_heal_tgt(&mut self, tgt: URef, p: DmgParams) {
        // 邓艾屯田受击概率回血
        if self.u(tgt).dengai_tuntian > 0 && !p.is_dot && self.rng.random() < 0.28 {
            self.apply_heal(tgt, tgt, 0.65, StatType::Def, false, 0.0);
        }
    }

    #[inline]
    pub(super) fn _hero_start_turn_delayed_state(&mut self, u: URef, units: Pool) {
        if self.u(u).xiuzheng_turns > 0 {
            self.apply_heal(u, u, 0.75, StatType::Int, false, 0.0);
            self._hero_on_xiuzheng_heal_cleanse(u, units);
        }
    }

    #[inline]
    pub(super) fn _hero_on_active_phase_post_all(&mut self, u: URef) {
        self._hero_on_active_phase_post(u);
        if self.u(u).get_temp(BuffKind::HyyTarget) > 0.0 {
            self._hero_on_hyy_target_post(u);
        }
    }

    #[inline]
    pub(super) fn _hero_end_turn_tuntian_decay(&mut self, u: URef, has_dengai_sk1: bool) {
        if self.u(u).dengai_tuntian > 0 {
            let dec = if has_dengai_sk1 { 3 } else { 2 };
            let uu = self.um(u);
            uu.dengai_tuntian = (uu.dengai_tuntian - dec).max(0);
        }
    }

    #[inline]
    pub(super) fn _hero_clear_resist_state(u: &mut Unit) {
        u.resist_from_zhoutai = 0;
    }

    #[inline]
    pub(super) fn _hero_end_turn_delayed_decay(u: &mut Unit) -> (Option<usize>, Option<usize>) {
        let mut trigger_xiuzheng: Option<usize> = None;
        let mut trigger_lusu: Option<usize> = None;
        if u.xiuzheng_turns > 0 {
            u.xiuzheng_turns -= 1;
            if u.xiuzheng_turns == 0 && u.xiuzheng_nuke_src >= 0 {
                trigger_xiuzheng = Some(u.xiuzheng_nuke_src as usize);
                u.xiuzheng_nuke_src = -1;
            }
        }
        if u.lusu_buff_turns > 0 {
            u.lusu_buff_turns -= 1;
            if u.lusu_buff_turns == 0 && u.lusu_src_idx >= 0 {
                trigger_lusu = Some(u.lusu_src_idx as usize);
                u.lusu_src_idx = -1;
            }
        }
        (trigger_xiuzheng, trigger_lusu)
    }

    pub(super) fn _hero_end_turn_delayed_fire(
        &mut self,
        side: usize,
        u_ref: URef,
        trigger_xiuzheng: Option<usize>,
        trigger_lusu: Option<usize>,
    ) {
        if let Some(fz_idx) = trigger_xiuzheng {
            let mut es = self.enemies(u_ref);
            if !es.is_empty() {
                let fz = URef { side, idx: fz_idx };
                let bonus = if self.u(fz).alive() {
                    self.u(fz).intel() / 800.0
                } else {
                    0.0
                };
                let dmg_t = if self.u(u_ref).atk() >= self.u(u_ref).intel() {
                    DmgType::Phys
                } else {
                    DmgType::Int
                };
                self.sort_pool_asc(&mut es, |x| x.hp_ratio());
                for &e in es.as_slice().iter().take(2) {
                    self.deal_damage(u_ref, e, 3.00 * (1.0 + bonus), DmgParams::skill(dmg_t));
                }
            }
        }
        if let Some(ls_idx) = trigger_lusu {
            let ls = URef { side, idx: ls_idx };
            if self.u(ls).alive() {
                self.apply_heal(ls, u_ref, 1.20, StatType::Highest, false, 0.0);
                self.apply_heal(ls, ls, 1.20, StatType::Highest, false, 0.0);
            }
        }
    }
}

/// 武将武/智/统实时通用加成静态分发（供 `Unit::atk/intel/defense` 调用）。
#[inline]
pub(super) fn hero_stat_bonus_all(u: &Unit) -> f64 {
    dispatch_hero!(u.hero, stat_bonus_all(u), default = 0.0)
}
