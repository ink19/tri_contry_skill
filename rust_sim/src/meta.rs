use crate::data::GameData;
use crate::engine::{simulate_matchup, MatchupResult, UnitSpec};
use crate::ids::{HeroId, Pos, TreasureId, Troop};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct GauntletOpp {
    pub name: String,
    pub team: [UnitSpec; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EvalResult {
    pub avg_win: f64,
    pub avg_draw: f64,
    pub avg_loss: f64,
    pub avg_score: f64,
    pub avg_hp0: f64,
    pub avg_exchange: f64,
    pub per_opp: IndexMap<String, MatchupResult>,
}

pub fn build_official_gauntlet(red: u8) -> Vec<GauntletOpp> {
    use HeroId as H;
    use Pos as P;
    use TreasureId as T;
    use Troop as Tr;
    let u = |h, p, sk, t0, t1, tr| UnitSpec::new(h, p, sk, t0, t1, tr).with_red(red);

    vec![
        // ===== 多阵营 =====
        GauntletOpp {
            name: "吴神威枪(T0·全枪)".into(),
            team: [
                u(H::HuangGai, P::Front, 1, T::TaiPingYaoShu, T::QiCeJi, Tr::Qiang),
                u(H::SunQuan, P::Back, 2, T::JiuJieZhang, T::XiYuanXiaoWeiYin, Tr::Qiang),
                u(H::MaChao, P::Back, 2, T::YouXiaShuangJi, T::ZhongXingChangShuo, Tr::Qiang),
            ],
        },
        GauntletOpp {
            name: "妹妹队(T0.5·全弓)".into(),
            team: [
                u(H::HuangYueYing, P::Front, 2, T::FengHuangBuYao, T::BiYueChai, Tr::Gong),
                u(H::SunShangXiang, P::Back, 1, T::HongYuanGong, T::YunChenShuangQiang, Tr::Gong),
                u(H::DiaoChan, P::Back, 2, T::QiXingDeng, T::DunJiaTianShu, Tr::Gong),
            ],
        },
        // ===== 魏 =====
        GauntletOpp {
            name: "先登骑(T0.5·全骑)".into(),
            team: [
                u(H::ZhangLiao, P::Front, 2, T::XianDengHuFu, T::YaZiQiang, Tr::Qi),
                u(H::CaoCao, P::Back, 1, T::MaFeiSan, T::TunTianLing, Tr::Qi),
                u(H::XiaHouYuan, P::Back, 1, T::YiCongGong, T::HuBuGong, Tr::Qi),
            ],
        },
        GauntletOpp {
            name: "魏法盾(T0.5·全盾)".into(),
            team: [
                u(H::CaoCao, P::Front, 1, T::MaFeiSan, T::QiMuShuZhi, Tr::Dun),
                u(H::SiMaYi, P::Back, 2, T::KongQueYuShan, T::JinGuoSuYi, Tr::Dun),
                u(H::GuoJia, P::Back, 1, T::YuBei, T::ZhanGuoCe, Tr::Dun),
            ],
        },
        GauntletOpp {
            name: "肉肉盾(T1·全盾)".into(),
            team: [
                u(H::CaoRen, P::Front, 1, T::TaiQingDanJing, T::ZhenJunYin, Tr::Dun),
                u(H::SiMaYi, P::Back, 2, T::KongQueYuShan, T::JinGuoSuYi, Tr::Dun),
                u(H::CaoCao, P::Back, 1, T::MaFeiSan, T::QiMuShuZhi, Tr::Dun),
            ],
        },
        GauntletOpp {
            name: "魏爆枪(T1·2枪1盾)".into(),
            team: [
                u(H::ZhangLiao, P::Front, 2, T::XianDengHuFu, T::YaZiQiang, Tr::Qiang),
                u(H::XuChu, P::Back, 1, T::HuoYunDao, T::ZhenQiJi, Tr::Qiang),
                u(H::XunYu, P::Back, 2, T::TunTianLing, T::MaFeiSan, Tr::Dun),
            ],
        },
        // ===== 蜀 =====
        GauntletOpp {
            name: "蜀汉枪(T0.5·全枪)".into(),
            team: [
                u(H::ZhuGeLiang, P::Front, 2, T::BaiErBingFu, T::XieZhiGuan, Tr::Qiang),
                u(H::GuanYu, P::Back, 2, T::QingLongYanYueDao, T::YingWuZhanPao, Tr::Qiang),
                u(H::LiuBei, P::Back, 1, T::QiXingDeng, T::QuJiFuShui, Tr::Qiang),
            ],
        },
        GauntletOpp {
            name: "五虎枪(T0.5·全枪)".into(),
            team: [
                u(H::ZhaoYun, P::Front, 1, T::YuJuJian, T::XianDengHuFu, Tr::Qiang),
                u(H::GuanYu, P::Back, 1, T::ChuanGuoYuXi, T::YingWuZhanPao, Tr::Qiang),
                u(H::MaChao, P::Back, 2, T::YouXiaShuangJi, T::GuDingDao, Tr::Qiang),
            ],
        },
        GauntletOpp {
            name: "连环马(T0.5·2骑1枪)".into(),
            team: [
                u(H::ZhuGeLiang, P::Front, 2, T::XieZhiGuan, T::BaiErBingFu, Tr::Qiang),
                u(H::PangTong, P::Back, 1, T::TaiPingYaoShu, T::ZhiRenCaoMa, Tr::Qi),
                u(H::MaChao, P::Back, 2, T::YouXiaShuangJi, T::GuDingDao, Tr::Qi),
            ],
        },
        GauntletOpp {
            name: "西蜀枪(T0.5·全枪)".into(),
            team: [
                u(H::ZhuGeLiang, P::Front, 2, T::JiuJieZhang, T::XiYuanXiaoWeiYin, Tr::Qiang),
                u(H::GuanYu, P::Back, 1, T::ChuanGuoYuXi, T::YangYouJiGong, Tr::Qiang),
                u(H::FaZheng, P::Back, 1, T::MaFeiSan, T::TaiPingYaoShu, Tr::Qiang),
            ],
        },
        // ===== 吴 =====
        GauntletOpp {
            name: "虎臣弓(T0.5·全弓)".into(),
            team: [
                u(H::ZhouTai, P::Front, 1, T::XianFengKai, T::ZhaoWuKui, Tr::Gong),
                u(H::GanNing, P::Back, 1, T::ChuanGuoYuXi, T::TianXiangShan, Tr::Gong),
                u(H::TaiShiCi, P::Back, 1, T::KuangGeJi, T::YiCongGong, Tr::Gong),
            ],
        },
        GauntletOpp {
            name: "吴法盾(T0.5·全盾)".into(),
            team: [
                u(H::SunJian, P::Front, 2, T::HuangJinShuaiJia, T::SunZiCanPian, Tr::Dun),
                u(H::ZhouYu, P::Back, 2, T::FenTianQin, T::HanXinJian, Tr::Dun),
                u(H::LvMeng, P::Back, 2, T::TaiPingYaoShu, T::YeYanLing, Tr::Dun),
            ],
        },
        GauntletOpp {
            name: "都督盾(T0.5·全盾)".into(),
            team: [
                u(H::LvMeng, P::Front, 1, T::YinHuiBaiYi, T::XianDengHuFu, Tr::Dun),
                u(H::ZhouYu, P::Back, 2, T::FenTianQin, T::HanXinJian, Tr::Dun),
                u(H::LuSu, P::Back, 1, T::TaiPingYaoShu, T::MaFeiSan, Tr::Dun),
            ],
        },
        GauntletOpp {
            name: "赤壁弓(T1·全弓)".into(),
            team: [
                u(H::HuangGai, P::Front, 1, T::TaiPingYaoShu, T::QiCeJi, Tr::Gong),
                u(H::ZhouYu, P::Back, 1, T::FenTianQin, T::HanXinJian, Tr::Gong),
                u(H::SunQuan, P::Back, 1, T::JiuJieZhang, T::TianZiMian, Tr::Gong),
            ],
        },
        // ===== 群 =====
        GauntletOpp {
            name: "白马骑(T0.5·全骑)".into(),
            team: [
                u(H::GongSunZan, P::Front, 2, T::RiYueShuangDao, T::HuBuGong, Tr::Qi),
                u(H::DiaoChan, P::Back, 1, T::TunTianLing, T::DunJiaTianShu, Tr::Qi),
                u(H::YuanShao, P::Back, 2, T::FuBoChangBian, T::FuZhouTieBian, Tr::Qi),
            ],
        },
        GauntletOpp {
            name: "飞将骑(T1·全骑)".into(),
            team: [
                u(H::YuanShao, P::Front, 2, T::TianZiMian, T::ShiKuiShouDai, Tr::Qi),
                u(H::LvBu, P::Back, 1, T::FeiJiangZiJinGuan, T::HengJiangDao, Tr::Qi),
                u(H::DiaoChan, P::Back, 1, T::SuiXiangDaiGou, T::DunJiaTianShu, Tr::Qi),
            ],
        },
        GauntletOpp {
            name: "陷阵骑(T1·全骑)".into(),
            team: [
                u(H::GaoShun, P::Front, 1, T::BaiPiDaoLing, T::ShiKuiShouDai, Tr::Qi),
                u(H::LvBu, P::Back, 2, T::FangTianHuaJi, T::FeiJiangZiJinGuan, Tr::Qi),
                u(H::DiaoChan, P::Back, 1, T::SuiXiangDaiGou, T::DunJiaTianShu, Tr::Qi),
            ],
        },
        GauntletOpp {
            name: "三宝(T1·2弓1枪)".into(),
            team: [
                u(H::ZhangLiang, P::Front, 1, T::ChiJiZe, T::JiuJieZhang, Tr::Qiang),
                u(H::ZhangJiao, P::Back, 1, T::HuangXiPian, T::ZhiRenCaoMa, Tr::Gong),
                u(H::ZhangBaoQun, P::Back, 2, T::TaiPingYaoShu, T::QiCeJi, Tr::Gong),
            ],
        },
    ]
}

#[inline]
pub fn evaluate_team_fast_score(
    data: &GameData,
    team: &[UnitSpec; 3],
    gauntlet: &[GauntletOpp],
    n_per_opp: usize,
    seed: u64,
) -> f64 {
    let mut tot_score = 0.0;
    for (idx, opp) in gauntlet.iter().enumerate() {
        let r = simulate_matchup(data, team, &opp.team, n_per_opp, seed + (idx as u64) * 97);
        let hp_diff = r.hp0 - r.hp1;
        let draw_credit = r.draw * (0.12 + 0.35 * hp_diff).clamp(0.0, 0.28);
        let ex_bonus = 0.12 * (r.exchange.max(0.0) / 2.4).min(1.0);
        tot_score += 0.88 * (r.win + draw_credit) + ex_bonus;
    }
    tot_score / (gauntlet.len() as f64)
}

pub fn evaluate_team(
    data: &GameData,
    team: &[UnitSpec; 3],
    gauntlet: &[GauntletOpp],
    n_per_opp: usize,
    seed: u64,
) -> EvalResult {
    let mut per_opp = IndexMap::with_capacity(gauntlet.len());
    let mut tot_win = 0.0;
    let mut tot_draw = 0.0;
    let mut tot_score = 0.0;
    let mut tot_hp0 = 0.0;
    let mut tot_ex = 0.0;

    for (idx, opp) in gauntlet.iter().enumerate() {
        let mut r = simulate_matchup(data, team, &opp.team, n_per_opp, seed + (idx as u64) * 97);
        let hp_diff = r.hp0 - r.hp1;
        let draw_credit = r.draw * (0.12 + 0.35 * hp_diff).clamp(0.0, 0.28);
        let ex_bonus = 0.12 * (r.exchange.max(0.0) / 2.4).min(1.0);
        let combat_score = 0.88 * (r.win + draw_credit) + ex_bonus;
        r.score = combat_score;
        tot_win += r.win;
        tot_draw += r.draw;
        tot_score += combat_score;
        tot_hp0 += r.hp0;
        tot_ex += r.exchange.min(5.0);
        per_opp.insert(opp.name.clone(), r);
    }
    let k = gauntlet.len() as f64;
    EvalResult {
        avg_win: tot_win / k,
        avg_draw: tot_draw / k,
        avg_loss: 1.0 - (tot_win + tot_draw) / k,
        avg_score: tot_score / k,
        avg_hp0: tot_hp0 / k,
        avg_exchange: tot_ex / k,
        per_opp,
    }
}
