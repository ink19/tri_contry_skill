//! 宝物效果模块（`TreasureBehavior` trait + 零开销静态分发）：
//! - [`behavior`]：统一生命周期 trait 定义；
//! - [`active`]：49 件主动宝物；
//! - [`pursuit`]：13 件追击宝物；
//! - [`passive`]：49 件被动与指挥宝物；
//! - 本文件通过 `dispatch_treasure!` 与固定优先级钩子入口连接 `BattleSim` 内核，不含任何 `HeroId::` 分支。

pub mod active;
pub mod behavior;
pub mod passive;
pub mod pursuit;

use crate::engine::{BattleSim, DmgParams, Pool, URef, Unit};
use crate::ids::{Quality, TreasureId};
use behavior::TreasureBehavior;

#[inline]
pub(super) fn tq(sim: &BattleSim, tid: TreasureId) -> Quality {
    sim.data.treasure(tid).cur_quality
}

macro_rules! dispatch_treasure {
    ($tid:expr, $method:ident ( $($arg:expr),* ), default = $def:expr) => {
        match $tid {
            // === 主动宝物 (49) ===
            TreasureId::QingLongYanYueDao => active::QingLongYanYueDao::$method($($arg),*),
            TreasureId::FangTianHuaJi => active::FangTianHuaJi::$method($($arg),*),
            TreasureId::ZhangBaSheMao => active::ZhangBaSheMao::$method($($arg),*),
            TreasureId::XuanHuaFu => active::XuanHuaFu::$method($($arg),*),
            TreasureId::BiJiaoChangDao => active::BiJiaoChangDao::$method($($arg),*),
            TreasureId::HongYuanGong => active::HongYuanGong::$method($($arg),*),
            TreasureId::LongDanQiang => active::LongDanQiang::$method($($arg),*),
            TreasureId::YangYouJiGong => active::YangYouJiGong::$method($($arg),*),
            TreasureId::HuoYunDao => active::HuoYunDao::$method($($arg),*),
            TreasureId::ZhenQiJi => active::ZhenQiJi::$method($($arg),*),
            TreasureId::BaWangQiang => active::BaWangQiang::$method($($arg),*),
            TreasureId::SaLianHuanDao => active::SaLianHuanDao::$method($($arg),*),
            TreasureId::ShuangTouMao => active::ShuangTouMao::$method($($arg),*),
            TreasureId::BaoDiaoGong => active::BaoDiaoGong::$method($($arg),*),
            TreasureId::XiuJian => active::XiuJian::$method($($arg),*),
            TreasureId::TanMuGong => active::TanMuGong::$method($($arg),*),
            TreasureId::MeiJianDao => active::MeiJianDao::$method($($arg),*),
            TreasureId::TieTaiGong => active::TieTaiGong::$method($($arg),*),
            TreasureId::KongQueYuShan => active::KongQueYuShan::$method($($arg),*),
            TreasureId::YuBei => active::YuBei::$method($($arg),*),
            TreasureId::HanXinJian => active::HanXinJian::$method($($arg),*),
            TreasureId::YeYanLing => active::YeYanLing::$method($($arg),*),
            TreasureId::HongHuYuShan => active::HongHuYuShan::$method($($arg),*),
            TreasureId::ShuangRenKuangJian => active::ShuangRenKuangJian::$method($($arg),*),
            TreasureId::ShuFaJiuShi => active::ShuFaJiuShi::$method($($arg),*),
            TreasureId::ZuoShiChunQiu => active::ZuoShiChunQiu::$method($($arg),*),
            TreasureId::ZhanGuoCe => active::ZhanGuoCe::$method($($arg),*),
            TreasureId::XuanBaiQiZi => active::XuanBaiQiZi::$method($($arg),*),
            TreasureId::ShangShu => active::ShangShu::$method($($arg),*),
            TreasureId::BaMianHanJian => active::BaMianHanJian::$method($($arg),*),
            TreasureId::HuangJinShuaiJia => active::HuangJinShuaiJia::$method($($arg),*),
            TreasureId::JieYue => active::JieYue::$method($($arg),*),
            TreasureId::YaZiQiang => active::YaZiQiang::$method($($arg),*),
            TreasureId::FenTianQin => active::FenTianQin::$method($($arg),*),
            TreasureId::SuiXiangDaiGou => active::SuiXiangDaiGou::$method($($arg),*),
            TreasureId::BaiPiDaoLing => active::BaiPiDaoLing::$method($($arg),*),
            TreasureId::XiangYuDao => active::XiangYuDao::$method($($arg),*),
            TreasureId::FuBoChangBian => active::FuBoChangBian::$method($($arg),*),
            TreasureId::FuZhouTieBian => active::FuZhouTieBian::$method($($arg),*),
            TreasureId::ZhiRenCaoMa => active::ZhiRenCaoMa::$method($($arg),*),
            TreasureId::MingYueDang => active::MingYueDang::$method($($arg),*),
            TreasureId::FuJiangSuo => active::FuJiangSuo::$method($($arg),*),
            TreasureId::TunTianLing => active::TunTianLing::$method($($arg),*),
            TreasureId::QiMuShuZhi => active::QiMuShuZhi::$method($($arg),*),
            TreasureId::WoLongDan => active::WoLongDan::$method($($arg),*),
            TreasureId::QuJiFuShui => active::QuJiFuShui::$method($($arg),*),
            TreasureId::MaFeiSan => active::MaFeiSan::$method($($arg),*),
            TreasureId::ShiJing => active::ShiJing::$method($($arg),*),
            TreasureId::QingTongJue => active::QingTongJue::$method($($arg),*),
            // === 追击宝物 (13) ===
            TreasureId::HengJiangDao => pursuit::HengJiangDao::$method($($arg),*),
            TreasureId::HuTouZhanJinQiang => pursuit::HuTouZhanJinQiang::$method($($arg),*),
            TreasureId::TieJiSheMao => pursuit::TieJiSheMao::$method($($arg),*),
            TreasureId::YiCongGong => pursuit::YiCongGong::$method($($arg),*),
            TreasureId::DingBeiQiang => pursuit::DingBeiQiang::$method($($arg),*),
            TreasureId::JieTouDaDao => pursuit::JieTouDaDao::$method($($arg),*),
            TreasureId::HuBuGong => pursuit::HuBuGong::$method($($arg),*),
            TreasureId::QuHuCe => pursuit::QuHuCe::$method($($arg),*),
            TreasureId::KuangGeJi => pursuit::KuangGeJi::$method($($arg),*),
            TreasureId::TianXiangShan => pursuit::TianXiangShan::$method($($arg),*),
            TreasureId::BoZhangNu => pursuit::BoZhangNu::$method($($arg),*),
            TreasureId::RiYueShuangDao => pursuit::RiYueShuangDao::$method($($arg),*),
            TreasureId::GangBian => pursuit::GangBian::$method($($arg),*),
            // === 被动/指挥宝物 (49) ===
            TreasureId::YunChenShuangQiang => passive::YunChenShuangQiang::$method($($arg),*),
            TreasureId::GuDingDao => passive::GuDingDao::$method($($arg),*),
            TreasureId::YouXiaShuangJi => passive::YouXiaShuangJi::$method($($arg),*),
            TreasureId::FeiJiangZiJinGuan => passive::FeiJiangZiJinGuan::$method($($arg),*),
            TreasureId::ChuanGuoYuXi => passive::ChuanGuoYuXi::$method($($arg),*),
            TreasureId::TongTianGuan => passive::TongTianGuan::$method($($arg),*),
            TreasureId::PiXiuGuan => passive::PiXiuGuan::$method($($arg),*),
            TreasureId::TianZiMian => passive::TianZiMian::$method($($arg),*),
            TreasureId::XiYuanXiaoWeiYin => passive::XiYuanXiaoWeiYin::$method($($arg),*),
            TreasureId::XianFengKai => passive::XianFengKai::$method($($arg),*),
            TreasureId::DanXinShi => passive::DanXinShi::$method($($arg),*),
            TreasureId::QingLuoSan => passive::QingLuoSan::$method($($arg),*),
            TreasureId::ZhaoWuKui => passive::ZhaoWuKui::$method($($arg),*),
            TreasureId::ZhongXingChangShuo => passive::ZhongXingChangShuo::$method($($arg),*),
            TreasureId::QinWangZhao => passive::QinWangZhao::$method($($arg),*),
            TreasureId::WuDuDuYin => passive::WuDuDuYin::$method($($arg),*),
            TreasureId::FengHuangBuYao => passive::FengHuangBuYao::$method($($arg),*),
            TreasureId::BaiErBingFu => passive::BaiErBingFu::$method($($arg),*),
            TreasureId::HuangXiPian => passive::HuangXiPian::$method($($arg),*),
            TreasureId::TaiPingYaoShu => passive::TaiPingYaoShu::$method($($arg),*),
            TreasureId::XieZhiGuan => passive::XieZhiGuan::$method($($arg),*),
            TreasureId::ZhenJunYin => passive::ZhenJunYin::$method($($arg),*),
            TreasureId::XianDengHuFu => passive::XianDengHuFu::$method($($arg),*),
            TreasureId::BiYueChai => passive::BiYueChai::$method($($arg),*),
            TreasureId::YinHuiBaiYi => passive::YinHuiBaiYi::$method($($arg),*),
            TreasureId::ZaShi => passive::ZaShi::$method($($arg),*),
            TreasureId::TaiQingDanJing => passive::TaiQingDanJing::$method($($arg),*),
            TreasureId::JinFanLing => passive::JinFanLing::$method($($arg),*),
            TreasureId::YingWuZhanPao => passive::YingWuZhanPao::$method($($arg),*),
            TreasureId::SunZiCanPian => passive::SunZiCanPian::$method($($arg),*),
            TreasureId::LangJiangYin => passive::LangJiangYin::$method($($arg),*),
            TreasureId::DunJiaTianShu => passive::DunJiaTianShu::$method($($arg),*),
            TreasureId::YuJuJian => passive::YuJuJian::$method($($arg),*),
            TreasureId::ChiJiZe => passive::ChiJiZe::$method($($arg),*),
            TreasureId::TianRenLu => passive::TianRenLu::$method($($arg),*),
            TreasureId::QiXingDeng => passive::QiXingDeng::$method($($arg),*),
            TreasureId::ShiKuiShouDai => passive::ShiKuiShouDai::$method($($arg),*),
            TreasureId::MaShuo => passive::MaShuo::$method($($arg),*),
            TreasureId::BoYaJue => passive::BoYaJue::$method($($arg),*),
            TreasureId::ShangHanZaBingLun => passive::ShangHanZaBingLun::$method($($arg),*),
            TreasureId::GuiNiuJinYin => passive::GuiNiuJinYin::$method($($arg),*),
            TreasureId::LianHuanMiCe => passive::LianHuanMiCe::$method($($arg),*),
            TreasureId::CangZhuBi => passive::CangZhuBi::$method($($arg),*),
            TreasureId::QiCeJi => passive::QiCeJi::$method($($arg),*),
            TreasureId::QingMangMoE => passive::QingMangMoE::$method($($arg),*),
            TreasureId::JiuJieZhang => passive::JiuJieZhang::$method($($arg),*),
            TreasureId::YanXinJing => passive::YanXinJing::$method($($arg),*),
            TreasureId::JinGuoSuYi => passive::JinGuoSuYi::$method($($arg),*),
            TreasureId::DaHanZongQinPu => passive::DaHanZongQinPu::$method($($arg),*),
            // 暂未实现的宝物：BiXuePei（碧血佩）/ XinYueJi（新月戟）
            TreasureId::BiXuePei | TreasureId::XinYueJi => $def,
        }
    };
}

/// 宝物提供的同阵营加成判定（供 `check_faction_bonus` 调用）。
#[inline]
pub fn treasure_faction_bonus(units: &[Unit; 3]) -> Option<(f64, Option<usize>)> {
    for u in units {
        // 【凤凰步摇】指挥 100%: 3阵营不同获同阵营100%加成
        if u.has_treasure(TreasureId::FengHuangBuYao) {
            return Some((0.10, None));
        }
    }
    None
}

impl<'a> BattleSim<'a> {
    pub fn _apply_treasure_prebattle(&mut self, u: URef) {
        let tlen = self.u(u).treasure_len as usize;
        let ts = self.u(u).treasures;
        for i in 0..tlen {
            dispatch_treasure!(ts[i], prebattle(self, u), default = ());
        }
    }

    pub fn _cast_pursuit_treasure(&mut self, u: URef, t: TreasureId) {
        if self.enemies(u).is_empty() {
            return;
        }
        dispatch_treasure!(t, cast_pursuit(self, u), default = ());
    }

    pub fn _on_active_treasure_cast(&mut self, u: URef) {
        if !self.u(u).alive() || self.enemies(u).is_empty() {
            return;
        }
        self._hero_on_active_treasure_cast(u);
    }

    pub fn _exec_active_treasure(&mut self, u: URef, t: TreasureId, from_jinfan: bool) {
        if self.enemies(u).is_empty() || self.allies(u).is_empty() {
            return;
        }
        let gj_bonus = self._hero_active_treasure_dmg_bonus(u);
        dispatch_treasure!(t, exec_active(self, u, gj_bonus, from_jinfan), default = ());
    }

    // === 宝物生命周期钩子（严格保留原固定优先级顺序，确保 RNG 零漂移） ===

    #[inline]
    pub(super) fn _treasure_is_prep(&self, t: TreasureId) -> bool {
        match t {
            TreasureId::QingLongYanYueDao => active::QingLongYanYueDao::IS_PREP,
            TreasureId::HuangJinShuaiJia => active::HuangJinShuaiJia::IS_PREP,
            TreasureId::QiMuShuZhi => active::QiMuShuZhi::IS_PREP,
            TreasureId::YangYouJiGong => active::YangYouJiGong::IS_PREP,
            TreasureId::MaFeiSan => active::MaFeiSan::IS_PREP,
            TreasureId::ZhanGuoCe => active::ZhanGuoCe::IS_PREP,
            _ => false,
        }
    }

    #[inline]
    pub(super) fn _treasure_has_taiqing(&self, u: URef) -> bool {
        self.u(u).has_treasure(TreasureId::TaiQingDanJing)
    }

    #[inline]
    pub(super) fn _treasure_has_jinfan(&self, u: URef) -> bool {
        self.u(u).has_treasure(TreasureId::JinFanLing)
    }

    #[inline]
    pub(super) fn _treasure_on_prep_released(&mut self, u: URef, has_taiqing: bool) {
        if has_taiqing {
            passive::TaiQingDanJing::on_prep_released(self, u);
        }
        if self.u(u).has_treasure(TreasureId::YingWuZhanPao) {
            passive::YingWuZhanPao::on_prep_released(self, u);
        }
    }

    pub(super) fn _treasure_setup_battle(&mut self, u: URef, opp_side: usize) {
        if self.u(u).has_treasure(TreasureId::SunZiCanPian) {
            passive::SunZiCanPian::setup_battle(self, u, opp_side);
        }
        if self.u(u).has_treasure(TreasureId::LangJiangYin) {
            passive::LangJiangYin::setup_battle(self, u, opp_side);
        }
        if self.u(u).has_treasure(TreasureId::TaiPingYaoShu) {
            passive::TaiPingYaoShu::setup_battle(self, u, opp_side);
        }
        if self.u(u).has_treasure(TreasureId::DunJiaTianShu) {
            passive::DunJiaTianShu::setup_battle(self, u, opp_side);
        }
    }

    pub(super) fn _treasure_start_turn(&mut self, u: URef, units: Pool, turn: i8) {
        if self.u(u).has_treasure(TreasureId::XianFengKai) {
            passive::XianFengKai::start_turn(self, u, units, turn);
        }
        if self.u(u).has_treasure(TreasureId::YuJuJian) {
            passive::YuJuJian::start_turn(self, u, units, turn);
        }
        if self.u(u).has_treasure(TreasureId::ChiJiZe) {
            passive::ChiJiZe::start_turn(self, u, units, turn);
        }
        if self.u(u).has_treasure(TreasureId::TianRenLu) {
            passive::TianRenLu::start_turn(self, u, units, turn);
        }
        if self.u(u).has_treasure(TreasureId::XieZhiGuan) {
            passive::XieZhiGuan::start_turn(self, u, units, turn);
        }
        if self.u(u).has_treasure(TreasureId::QiXingDeng) {
            passive::QiXingDeng::start_turn(self, u, units, turn);
        }
    }

    #[inline]
    pub(super) fn _treasure_before_action_cleanse(&mut self, u: URef) {
        if self.u(u).has_treasure(TreasureId::ChuanGuoYuXi) {
            passive::ChuanGuoYuXi::before_action_cleanse(self, u);
        }
    }

    pub(super) fn _treasure_on_charge_success(&mut self, u: URef, t_c: URef) {
        if self.u(u).has_treasure(TreasureId::ShiKuiShouDai) {
            passive::ShiKuiShouDai::on_charge_success(self, u, t_c);
        }
        if self.u(u).has_treasure(TreasureId::MaShuo) {
            passive::MaShuo::on_charge_success(self, u, t_c);
        }
    }

    pub(super) fn _treasure_on_active_phase_pre(&mut self, u: URef) {
        if self.u(u).has_treasure(TreasureId::XiYuanXiaoWeiYin) {
            passive::XiYuanXiaoWeiYin::on_active_phase_pre(self, u);
        }
    }

    pub(super) fn _treasure_on_active_phase_post(&mut self, u: URef) {
        if self.u(u).has_treasure(TreasureId::DanXinShi) {
            passive::DanXinShi::on_active_phase_post(self, u);
        }
        if self.u(u).has_treasure(TreasureId::BoYaJue) {
            passive::BoYaJue::on_active_phase_post(self, u);
        }
        if self.u(u).has_treasure(TreasureId::ShangHanZaBingLun) {
            passive::ShangHanZaBingLun::on_active_phase_post(self, u);
        }
    }

    pub(super) fn _treasure_on_enemy_normal_attack_counter(&mut self, attacker: URef, target: URef) {
        let defs = self.allies_by_side(target.side);
        for &defender in defs.as_slice() {
            if self.u(defender).has_treasure(TreasureId::GuiNiuJinYin) {
                passive::GuiNiuJinYin::on_enemy_normal_attack_counter(self, defender, attacker);
            }
        }
    }

    pub(super) fn _treasure_on_normal_hit_tgt(&mut self, tgt: URef) {
        if self.u(tgt).has_treasure(TreasureId::QingLuoSan) {
            passive::QingLuoSan::on_normal_hit_tgt(self, tgt);
        }
    }

    pub(super) fn _treasure_on_normal_after_src(&mut self, u: URef, others: Pool, dmg: f64) {
        if self.u(u).has_treasure(TreasureId::YouXiaShuangJi) {
            passive::YouXiaShuangJi::on_normal_after_src(self, u, others, dmg);
        }
        if self.u(u).has_treasure(TreasureId::YunChenShuangQiang) {
            passive::YunChenShuangQiang::on_normal_after_src(self, u, others, dmg);
        }
        if self.u(u).has_treasure(TreasureId::GuDingDao) {
            passive::GuDingDao::on_normal_after_src(self, u, others, dmg);
        }
        if self.u(u).has_treasure(TreasureId::FeiJiangZiJinGuan) {
            passive::FeiJiangZiJinGuan::on_normal_after_src(self, u, others, dmg);
        }
    }

    pub(super) fn _treasure_end_turn(&mut self, u: URef, turn: i8) {
        if self.u(u).has_treasure(TreasureId::LianHuanMiCe) {
            passive::LianHuanMiCe::end_turn(self, u, turn);
        }
        if self.u(u).has_treasure(TreasureId::ZhenJunYin) {
            passive::ZhenJunYin::end_turn(self, u, turn);
        }
        if self.u(u).has_treasure(TreasureId::BiYueChai) {
            passive::BiYueChai::end_turn(self, u, turn);
        }
    }

    pub(super) fn _treasure_on_buff_gained(&mut self, target: URef) {
        let al = self.allies(target);
        for &u in al.as_slice() {
            if self.u(u).has_treasure(TreasureId::CangZhuBi) {
                passive::CangZhuBi::on_buff_gained(self, u, target);
            }
        }
    }

    pub(super) fn _treasure_on_debuff_applied(&mut self, src: URef, tgt: URef) {
        if self.u(src).has_treasure(TreasureId::QiCeJi) {
            passive::QiCeJi::on_debuff_applied(self, src, tgt);
        }
    }

    pub(super) fn _treasure_after_heal(&mut self, src: URef) {
        let es = self.enemies(src);
        for &e in es.as_slice() {
            if self.u(e).has_treasure(TreasureId::ZhaoWuKui) {
                passive::ZhaoWuKui::after_heal(self, e, src);
            }
        }
    }

    pub(super) fn _treasure_on_dodge(&mut self, defender: URef) {
        if self.u(defender).has_treasure(TreasureId::XianDengHuFu) {
            passive::XianDengHuFu::on_dodge(self, defender);
        }
        if self.u(defender).has_treasure(TreasureId::YinHuiBaiYi) {
            passive::YinHuiBaiYi::on_dodge(self, defender);
        }
    }

    #[inline]
    pub(super) fn _treasure_dmg_mods_a(&self, src: URef, tgt: URef, p: DmgParams, dmg_up: &mut f64) {
        if self.u(src).has_treasure(TreasureId::QingMangMoE) {
            passive::QingMangMoE::dmg_mods_src_a(self, src, tgt, p, dmg_up);
        }
    }

    #[inline]
    pub(super) fn _treasure_dmg_mods_b(&self, tgt: URef, p: DmgParams, dmg_down: &mut f64) {
        if self.u(tgt).has_treasure(TreasureId::JiuJieZhang) {
            passive::JiuJieZhang::dmg_mods_tgt_b(self, tgt, p, dmg_down);
        }
    }

    pub(super) fn _treasure_after_damage_src(&mut self, src: URef, p: DmgParams, actual: f64) {
        passive::DunJiaTianShu::after_damage_src(self, src, p, actual);
    }

    pub(super) fn _treasure_on_damaged(
        &mut self,
        src: URef,
        tgt: URef,
        p: DmgParams,
        actual: f64,
    ) {
        if self.u(tgt).has_treasure(TreasureId::YanXinJing) {
            passive::YanXinJing::on_damaged(self, src, tgt, p, actual);
        }
        if self.u(tgt).has_treasure(TreasureId::JinGuoSuYi) {
            passive::JinGuoSuYi::on_damaged(self, src, tgt, p, actual);
        }
        if self.u(tgt).has_treasure(TreasureId::JiuJieZhang) {
            passive::JiuJieZhang::on_damaged(self, src, tgt, p, actual);
        }
        if self.u(tgt).has_treasure(TreasureId::TianZiMian) {
            passive::TianZiMian::on_damaged(self, src, tgt, p, actual);
        }
    }

    pub(super) fn _treasure_hp_threshold(&mut self, u: URef, r: f64) {
        if self.u(u).has_treasure(TreasureId::PiXiuGuan) {
            passive::PiXiuGuan::on_hp_threshold(self, u, r);
        }
        if self.u(u).has_treasure(TreasureId::DaHanZongQinPu) {
            passive::DaHanZongQinPu::on_hp_threshold(self, u, r);
        }
    }

    // === 宝物专属状态读写收口（供内核阶段与伤害管线调用） ===

    #[inline]
    pub(super) fn _treasure_consume_active_prob_bonus(&mut self, u: URef) -> f64 {
        let uu = self.um(u);
        let b = uu.yingwu_next_prob;
        uu.yingwu_next_prob = 0.0;
        b
    }

    #[inline]
    pub(super) fn _treasure_int_dmg_down_state_tgt(&self, tgt: URef, dmg_down: &mut f64) {
        let tu = self.u(tgt);
        if tu.keji_turns <= 0 && tu.kongque_debuff > 0 {
            *dmg_down -= (tu.kongque_debuff as f64) * 0.1272;
        }
    }

    #[inline]
    pub(super) fn _treasure_dmg_state_mods_tgt(
        &mut self,
        tgt: URef,
        p: DmgParams,
        dmg_down: &mut f64,
    ) {
        if p.is_skill && self.u(tgt).tianzimi_next_dr {
            *dmg_down += 0.20;
            self.um(tgt).tianzimi_next_dr = false;
        }
        if self.u(tgt).mafei_turns > 0 {
            *dmg_down += 0.18;
        }
    }

    #[inline]
    pub(super) fn _treasure_end_turn_unit_decay(u: &mut Unit) {
        if u.mafei_turns > 0 {
            u.mafei_turns -= 1;
        }
    }
}
