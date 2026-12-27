use crate::data::GameData;
use crate::engine::{UnitSpec, UnitSpecJson};
use crate::ids::{Faction, HeroId, Pos, RoleClass, TreasureId, Troop};
use crate::meta::{evaluate_team, evaluate_team_fast_score, EvalResult, GauntletOpp};
use indexmap::IndexMap;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::time::Instant;

use HeroId as H;
use TreasureId as T;

pub const CANDIDATE_HEROES_38: [HeroId; 38] = [
    // 6御 (8)
    H::CaoCao, H::LiuBei, H::ZhuGeLiang, H::ZhouTai, H::LvBu, H::GuanYu, H::SiMaYi, H::MaChao,
    // 5御 (16)
    H::ZhaoYun, H::ZhangFei, H::CaoRen, H::XunYu, H::HuaTuo, H::PangTong, H::FaZheng, H::HuangZhong,
    H::XiaHouDun, H::XiaHouYuan, H::DengAi, H::SunJian, H::GongSunZan, H::GaoShun, H::ZhangBaoQun, H::ZhangLiang,
    // 4御 (14)
    H::ZhangChunHua, H::XuChu, H::LiDian, H::YuJin, H::XuHuang,
    H::GuanYinPing, H::ChenDao, H::MaYunLu, H::MaDai,
    H::DaQiao, H::XiaoQiao, H::YanLiang, H::WenChou, H::LiRu,
];

pub const OWNED_TANK_TREASURES: &[TreasureId] = &[
    T::BaiErBingFu, T::XianFengKai, T::BaMianHanJian, T::HuangJinShuaiJia, T::ChiJiZe, T::QingLuoSan,
    T::DanXinShi, T::JieYue, T::DaHanZongQinPu, T::PiXiuGuan, T::GuiNiuJinYin, T::LangJiangYin,
    T::SunZiCanPian, T::QinWangZhao, T::FengHuangBuYao, T::YinHuiBaiYi, T::ZhaoWuKui, T::ChuanGuoYuXi,
];

pub const OWNED_PHYS_TREASURES: &[TreasureId] = &[
    T::FangTianHuaJi, T::ShuangRenKuangJian, T::YunChenShuangQiang, T::QingLongYanYueDao, T::ChuanGuoYuXi, T::GuDingDao,
    T::HuTouZhanJinQiang, T::HengJiangDao, T::LongDanQiang, T::XuanHuaFu, T::BaiPiDaoLing, T::YuJuJian,
    T::ZhangBaSheMao, T::BiJiaoChangDao, T::HongYuanGong, T::JinFanLing, T::TieJiSheMao, T::PiXiuGuan,
    T::QingMangMoE, T::SaLianHuanDao, T::ShuangTouMao, T::ZhongXingChangShuo, T::WuDuDuYin, T::XiangYuDao,
    T::SunZiCanPian, T::TongTianGuan, T::BaoDiaoGong, T::BoZhangNu, T::RiYueShuangDao,
];

pub const OWNED_INT_TREASURES: &[TreasureId] = &[
    T::SunZiCanPian, T::KongQueYuShan, T::LianHuanMiCe, T::HanXinJian, T::ShuangRenKuangJian, T::FenTianQin,
    T::QiCeJi, T::YuBei, T::CangZhuBi, T::FengHuangBuYao, T::LangJiangYin, T::ChuanGuoYuXi,
    T::PiXiuGuan, T::ShuFaJiuShi, T::ZuoShiChunQiu, T::XuanBaiQiZi, T::JinGuoSuYi, T::HuangXiPian,
    T::WuDuDuYin, T::TongTianGuan, T::ZhanGuoCe, T::ZaShi,
];

pub const OWNED_HEAL_SUP_TREASURES: &[TreasureId] = &[
    T::SunZiCanPian, T::SuiXiangDaiGou, T::BaMianHanJian, T::LangJiangYin, T::TunTianLing, T::CangZhuBi,
    T::QiMuShuZhi, T::BoYaJue, T::FengHuangBuYao, T::BaiPiDaoLing, T::WuDuDuYin, T::GuiNiuJinYin,
    T::QinWangZhao, T::ShiJing, T::QiCeJi, T::XuanBaiQiZi, T::ChuanGuoYuXi, T::HuangXiPian,
    T::QingLuoSan, T::QingTongJue, T::JinGuoSuYi,
];

const CORE_DIVERSITY_HEROES: &[HeroId] = &[
    H::CaoCao, H::SiMaYi, H::ZhuGeLiang, H::LvBu, H::PangTong, H::FaZheng,
    H::GuanYu, H::ZhaoYun, H::MaChao, H::ZhangFei, H::LiuBei, H::HuaTuo,
    H::SunJian, H::ZhouTai, H::XunYu,
];

pub fn get_common_troops(data: &GameData, names: [HeroId; 3]) -> Vec<Troop> {
    let mut out = Vec::new();
    for tr in [Troop::Qiang, Troop::Qi, Troop::Gong, Troop::Dun] {
        if names.iter().all(|&h| data.hero(h).has_troop(tr)) {
            out.push(tr);
        }
    }
    out
}

pub fn can_have_faction_synergy(data: &GameData, names: [HeroId; 3]) -> (bool, bool) {
    let mut cnt = [0u8; 4];
    for &n in &names {
        cnt[data.hero(n).faction as usize] += 1;
    }
    let distinct = cnt.iter().filter(|&&c| c > 0).count();
    if distinct == 1 {
        return (true, false);
    }
    if distinct == 3 {
        if names.contains(&H::ZhuGeLiang)
            && cnt[Faction::Wei as usize] == 1
            && cnt[Faction::Qun as usize] == 1
            && cnt[Faction::Shu as usize] == 1
        {
            return (true, false);
        }
        let core_cnt = names
            .iter()
            .filter(|&&n| {
                matches!(
                    n,
                    H::CaoCao
                        | H::LiuBei
                        | H::ZhuGeLiang
                        | H::ZhouTai
                        | H::LvBu
                        | H::GuanYu
                        | H::SiMaYi
                        | H::MaChao
                        | H::HuaTuo
                        | H::SunJian
                )
            })
            .count();
        if core_cnt >= 2 {
            return (true, true);
        }
        return (false, false);
    }
    if names.contains(&H::XunYu) && cnt[Faction::Wei as usize] == 2 {
        return (true, false);
    }
    if names.contains(&H::LiuBei)
        && cnt[Faction::Shu as usize] == 2
        && cnt[Faction::Qun as usize] == 1
    {
        return (true, false);
    }
    if names.contains(&H::CaoCao) && cnt[Faction::Qun as usize] == 2 {
        return (true, false);
    }
    if names.contains(&H::HuaTuo) && cnt[Faction::Qun as usize] == 2 {
        return (true, false);
    }
    (false, false)
}

fn is_carry_hero(data: &GameData, h: HeroId) -> bool {
    matches!(data.hero(h).role_class, RoleClass::Phys | RoleClass::Int)
        || matches!(
            h,
            H::ZhuGeLiang
                | H::MaChao
                | H::ZhaoYun
                | H::GuanYu
                | H::ZhangFei
                | H::LvBu
                | H::SiMaYi
                | H::HuangZhong
                | H::PangTong
                | H::YanLiang
                | H::XuChu
                | H::XiaHouYuan
                | H::XiaHouDun
                | H::XuHuang
        )
}

pub fn choose_default_spec(
    data: &GameData,
    names: [HeroId; 3],
    need_fenghuang: bool,
    allowed_mask: u128,
) -> [UnitSpec; 3] {
    let front_score = |n: HeroId| -> f64 {
        let h = data.hero(n);
        let mut s = h.g_def * 10.0;
        if h.role.contains("宜前排") {
            s += 25.0;
        } else if h.role.contains("宜均衡") {
            s += 12.0;
        }
        if matches!(
            n,
            H::ZhouTai
                | H::CaoRen
                | H::SunJian
                | H::ChenDao
                | H::WenChou
                | H::GaoShun
                | H::CaoCao
                | H::ZhaoYun
                | H::LiuBei
                | H::ZhuGeLiang
                | H::YuJin
                | H::DaQiao
                | H::ZhangLiang
        ) {
            s += 15.0;
        }
        if matches!(
            n,
            H::LvBu
                | H::GuanYu
                | H::ZhangFei
                | H::SiMaYi
                | H::HuangZhong
                | H::PangTong
                | H::HuaTuo
                | H::XunYu
                | H::FaZheng
                | H::LiRu
                | H::XiaoQiao
                | H::ZhangBaoQun
        ) {
            s -= 15.0;
        }
        s
    };

    let mut ordered = names;
    ordered.sort_by(|&a, &b| front_score(b).partial_cmp(&front_score(a)).unwrap());
    let front_hero = ordered[0];

    let mut cnt = [0u8; 4];
    for &n in &names {
        cnt[data.hero(n).faction as usize] += 1;
    }
    let distinct = cnt.iter().filter(|&&c| c > 0).count();

    let pick_skill = |n: HeroId| -> u8 {
        if n == H::XunYu && cnt[Faction::Wei as usize] == 2 && distinct == 2 {
            return 1;
        }
        if n == H::LiuBei
            && cnt[Faction::Shu as usize] == 2
            && cnt[Faction::Qun as usize] == 1
        {
            return 2;
        }
        if n == H::CaoCao && cnt[Faction::Qun as usize] == 2 {
            return 2;
        }
        if n == H::HuaTuo && cnt[Faction::Qun as usize] == 2 && distinct == 2 {
            return 2;
        }
        if n == H::ZhuGeLiang && distinct == 3 {
            return 1;
        }
        if n == H::ZhuGeLiang {
            return 2;
        }
        if n == H::SiMaYi && need_fenghuang {
            return 2;
        }
        match n {
            H::ZhangBaoQun | H::ZhaoYun | H::PangTong | H::LvBu | H::SunJian => 2,
            _ => 1,
        }
    };

    let has_phys = names.iter().any(|&n| {
        data.hero(n).role_class == RoleClass::Phys
            || matches!(
                n,
                H::LvBu
                    | H::GuanYu
                    | H::ZhangFei
                    | H::MaChao
                    | H::ZhaoYun
                    | H::HuangZhong
                    | H::XiaHouYuan
                    | H::YanLiang
            )
    });

    let mut used_mask = 0u128;
    let mut t_slots: [Vec<TreasureId>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    if need_fenghuang && (allowed_mask & T::FengHuangBuYao.bit()) != 0 {
        let fh_idx = ordered
            .iter()
            .position(|&n| {
                matches!(
                    data.hero(n).role_class,
                    RoleClass::Heal | RoleClass::Tank | RoleClass::Sup
                )
            })
            .unwrap_or(0);
        t_slots[fh_idx].push(T::FengHuangBuYao);
        used_mask |= T::FengHuangBuYao.bit();
    }

    let mut take_best = |cands: &[TreasureId], k: usize| -> Vec<TreasureId> {
        let mut res = Vec::with_capacity(k);
        for &t in cands {
            if (allowed_mask & t.bit()) != 0 && (used_mask & t.bit()) == 0 {
                res.push(t);
                used_mask |= t.bit();
                if res.len() == k {
                    return res;
                }
            }
        }
        for list in [
            OWNED_PHYS_TREASURES,
            OWNED_INT_TREASURES,
            OWNED_TANK_TREASURES,
            OWNED_HEAL_SUP_TREASURES,
        ] {
            for &t in list {
                if (allowed_mask & t.bit()) != 0 && (used_mask & t.bit()) == 0 {
                    res.push(t);
                    used_mask |= t.bit();
                    if res.len() == k {
                        return res;
                    }
                }
            }
        }
        // Fallback: any remaining allowed treasure
        for &t in &data.owned_treasures {
            if (allowed_mask & t.bit()) != 0 && (used_mask & t.bit()) == 0 {
                res.push(t);
                used_mask |= t.bit();
                if res.len() == k {
                    return res;
                }
            }
        }
        res
    };

    let mut assign_idx = [0usize, 1, 2];
    assign_idx.sort_by_key(|&i| {
        let n = ordered[i];
        let r = data.hero(n).role_class;
        if n == H::ZhangBaoQun {
            0
        } else if matches!(r, RoleClass::Phys | RoleClass::Int) && n != front_hero {
            1
        } else if n == front_hero {
            2
        } else {
            3
        }
    });

    for &idx in &assign_idx {
        let n = ordered[idx];
        let need = 2usize.saturating_sub(t_slots[idx].len());
        if need == 0 {
            continue;
        }
        let r = data.hero(n).role_class;
        let pref: &[TreasureId] = match n {
            H::ZhangBaoQun => &[
                T::SunZiCanPian, T::KongQueYuShan, T::LangJiangYin, T::FenTianQin,
                T::QiCeJi, T::ShuFaJiuShi, T::ZuoShiChunQiu, T::LianHuanMiCe,
            ],
            H::LvBu => &[
                T::FangTianHuaJi, T::ShuangRenKuangJian, T::YunChenShuangQiang, T::HuTouZhanJinQiang,
                T::GuDingDao, T::BiJiaoChangDao, T::XuanHuaFu, T::ChuanGuoYuXi, T::BaiPiDaoLing, T::LongDanQiang,
            ],
            H::MaChao => &[
                T::YunChenShuangQiang, T::XianFengKai, T::GuDingDao, T::HuTouZhanJinQiang,
                T::HengJiangDao, T::FangTianHuaJi, T::ChuanGuoYuXi, T::ZhongXingChangShuo, T::LongDanQiang,
            ],
            H::GuanYu => &[
                T::QingLongYanYueDao, T::ChuanGuoYuXi, T::FangTianHuaJi, T::XuanHuaFu,
                T::LongDanQiang, T::ZhangBaSheMao, T::BaiPiDaoLing, T::PiXiuGuan, T::YuJuJian,
            ],
            H::LiRu => &[
                T::HanXinJian, T::ShuangRenKuangJian, T::LianHuanMiCe, T::KongQueYuShan,
                T::YuBei, T::ShuFaJiuShi, T::QiCeJi, T::SunZiCanPian,
            ],
            H::ZhaoYun if n == front_hero => &[
                T::XianFengKai, T::BaiErBingFu, T::DaHanZongQinPu, T::LongDanQiang,
                T::FangTianHuaJi, T::GuDingDao, T::BaMianHanJian, T::ChuanGuoYuXi,
            ],
            H::ZhaoYun => &[
                T::FangTianHuaJi, T::GuDingDao, T::LongDanQiang, T::YunChenShuangQiang,
                T::ChuanGuoYuXi, T::YuJuJian,
            ],
            H::ZhangFei => &[
                T::BaiPiDaoLing, T::FangTianHuaJi, T::XuanHuaFu, T::ZhangBaSheMao,
                T::LongDanQiang, T::ChuanGuoYuXi, T::YuJuJian, T::QingLongYanYueDao, T::PiXiuGuan,
            ],
            H::SiMaYi => &[
                T::LianHuanMiCe, T::KongQueYuShan, T::QiCeJi, T::FenTianQin,
                T::HanXinJian, T::YuBei, T::JinGuoSuYi, T::PiXiuGuan, T::ChuanGuoYuXi,
            ],
            H::PangTong => &[
                T::KongQueYuShan, T::HanXinJian, T::LianHuanMiCe, T::QiCeJi,
                T::YuBei, T::FenTianQin, T::SunZiCanPian, T::ShuFaJiuShi,
            ],
            H::ZhouTai | H::CaoRen | H::ChenDao | H::SunJian | H::GaoShun | H::YuJin | H::DaQiao | H::ZhangLiang => {
                if has_phys {
                    &[
                        T::BaMianHanJian, T::XianFengKai, T::SunZiCanPian, T::BaiErBingFu,
                        T::HuangJinShuaiJia, T::LangJiangYin, T::ChiJiZe, T::GuiNiuJinYin, T::QingLuoSan, T::DaHanZongQinPu,
                    ]
                } else {
                    &[
                        T::XianFengKai, T::BaiErBingFu, T::HuangJinShuaiJia, T::SunZiCanPian,
                        T::LangJiangYin, T::ChiJiZe, T::GuiNiuJinYin, T::QingLuoSan, T::DanXinShi, T::JieYue,
                    ]
                }
            }
            H::CaoCao => {
                if has_phys {
                    &[
                        T::BaMianHanJian, T::SunZiCanPian, T::XianFengKai, T::LangJiangYin,
                        T::BaiErBingFu, T::HuangJinShuaiJia, T::GuiNiuJinYin, T::ChiJiZe, T::TunTianLing,
                    ]
                } else {
                    &[
                        T::SunZiCanPian, T::XianFengKai, T::LangJiangYin, T::BaiErBingFu,
                        T::HuangJinShuaiJia, T::ChiJiZe, T::CangZhuBi, T::TunTianLing, T::QiCeJi,
                    ]
                }
            }
            H::LiuBei | H::HuaTuo | H::XunYu | H::FaZheng | H::ZhangChunHua | H::MaDai | H::LiDian => {
                if has_phys {
                    &[
                        T::SuiXiangDaiGou, T::SunZiCanPian, T::TunTianLing, T::CangZhuBi,
                        T::BaMianHanJian, T::QiMuShuZhi, T::BoYaJue, T::BaiPiDaoLing, T::LangJiangYin, T::ShiJing,
                    ]
                } else {
                    &[
                        T::TunTianLing, T::CangZhuBi, T::SunZiCanPian, T::LangJiangYin,
                        T::QiMuShuZhi, T::BoYaJue, T::QiCeJi, T::ShiJing, T::XuanBaiQiZi,
                    ]
                }
            }
            H::ZhuGeLiang => &[
                T::KongQueYuShan, T::BaiErBingFu, T::XianFengKai, T::SuiXiangDaiGou,
                T::SunZiCanPian, T::CangZhuBi, T::QiCeJi, T::LianHuanMiCe, T::LangJiangYin, T::YuBei,
            ],
            _ => match r {
                RoleClass::Phys => OWNED_PHYS_TREASURES,
                RoleClass::Int => OWNED_INT_TREASURES,
                RoleClass::Heal => OWNED_HEAL_SUP_TREASURES,
                _ => OWNED_TANK_TREASURES,
            },
        };
        let picked = take_best(pref, need);
        t_slots[idx].extend(picked);
    }

    let common_tr = get_common_troops(data, names);
    let def_tr = common_tr.first().copied();

    let mut out = [UnitSpec::new(
        ordered[0],
        Pos::Front,
        1,
        T::YunChenShuangQiang,
        T::GuDingDao,
        Troop::Qiang,
    ); 3];
    for i in 0..3 {
        let n = ordered[i];
        let pos = if n == front_hero { Pos::Front } else { Pos::Back };
        let tr = def_tr.unwrap_or_else(|| data.hero(n).troops[0]);
        let mut spec = UnitSpec::new(
            n,
            pos,
            pick_skill(n),
            t_slots[i].get(0).copied().unwrap_or(T::ChuanGuoYuXi),
            t_slots[i].get(1).copied().unwrap_or(T::SunZiCanPian),
            tr,
        );
        spec.treasure_len = t_slots[i].len().min(2) as u8;
        out[i] = spec;
    }
    out
}

fn push_unique(vec: &mut Vec<TreasureId>, items: &[TreasureId], allowed_mask: u128) {
    for &t in items {
        if (allowed_mask & t.bit()) != 0 && !vec.contains(&t) {
            vec.push(t);
        }
    }
}

pub fn optimize_single_team(
    data: &GameData,
    init_team: [UnitSpec; 3],
    allowed_mask: u128,
    gauntlet: &[GauntletOpp],
    n_eval: usize,
    seed: u64,
    full_treasures: bool,
) -> ([UnitSpec; 3], f64) {
    let mut best = init_team;
    let mut best_score = evaluate_team_fast_score(data, &best, gauntlet, n_eval, seed);

    // 1. 6 种站位 (1前2后 & 2前1后)
    let pos_patterns = [
        [Pos::Front, Pos::Back, Pos::Back],
        [Pos::Back, Pos::Front, Pos::Back],
        [Pos::Back, Pos::Back, Pos::Front],
        [Pos::Front, Pos::Front, Pos::Back],
        [Pos::Front, Pos::Back, Pos::Front],
        [Pos::Back, Pos::Front, Pos::Front],
    ];
    for pat in pos_patterns {
        if (0..3).all(|i| best[i].pos == pat[i]) {
            continue;
        }
        let mut cand = best;
        for i in 0..3 {
            cand[i].pos = pat[i];
        }
        let sc = evaluate_team_fast_score(data, &cand, gauntlet, n_eval, seed);
        if sc > best_score + 0.006 {
            best = cand;
            best_score = sc;
        }
    }

    // 2. 全军同兵种 + 单将兵种微调
    let common_trs = get_common_troops(data, [best[0].hero, best[1].hero, best[2].hero]);
    for tr in common_trs {
        if best.iter().all(|u| u.troop == tr) {
            continue;
        }
        let mut cand = best;
        for u in &mut cand {
            u.troop = tr;
        }
        let sc = evaluate_team_fast_score(data, &cand, gauntlet, n_eval, seed);
        if sc > best_score + 0.005 {
            best = cand;
            best_score = sc;
        }
    }
    for i in 0..3 {
        let h = data.hero(best[i].hero);
        if h.troop_count <= 1 {
            continue;
        }
        for &tr in h.troops_slice() {
            if tr == best[i].troop {
                continue;
            }
            let mut cand = best;
            cand[i].troop = tr;
            let sc = evaluate_team_fast_score(data, &cand, gauntlet, n_eval, seed);
            if sc > best_score + 0.005 {
                best = cand;
                best_score = sc;
            }
        }
    }

    // 3. 橙色专属战法
    for i in 0..3 {
        if !data.hero(best[i].hero).has_sk2() {
            continue;
        }
        let mut cand = best;
        cand[i].skill_idx = if best[i].skill_idx == 1 { 2 } else { 1 };
        let sc = evaluate_team_fast_score(data, &cand, gauntlet, n_eval, seed);
        if sc > best_score + 0.005 {
            best = cand;
            best_score = sc;
        }
    }

    // 4. 宝物两级坐标下降 (2轮)
    let n_fast = (n_eval / 3).max(6);
    for _pass in 0..2 {
        let mut improved = false;
        for i in 0..3 {
            let u = best[i];
            let mut cands_t = Vec::with_capacity(48);
            if full_treasures {
                push_unique(&mut cands_t, &data.owned_treasures, allowed_mask);
            } else if u.hero == H::ZhangBaoQun {
                push_unique(
                    &mut cands_t,
                    &[
                        T::SunZiCanPian, T::KongQueYuShan, T::LangJiangYin, T::FenTianQin,
                        T::QiCeJi, T::ShuFaJiuShi, T::ZuoShiChunQiu, T::LianHuanMiCe,
                        T::CangZhuBi, T::GuiNiuJinYin, T::FengHuangBuYao, T::QinWangZhao, T::WuDuDuYin,
                    ],
                    allowed_mask,
                );
            } else if u.pos == Pos::Front {
                push_unique(&mut cands_t, OWNED_TANK_TREASURES, allowed_mask);
                push_unique(&mut cands_t, &OWNED_HEAL_SUP_TREASURES[..8], allowed_mask);
                push_unique(&mut cands_t, &OWNED_PHYS_TREASURES[..6], allowed_mask);
            } else {
                match data.hero(u.hero).role_class {
                    RoleClass::Phys => {
                        push_unique(&mut cands_t, &OWNED_PHYS_TREASURES[..20], allowed_mask);
                        push_unique(
                            &mut cands_t,
                            &[T::SunZiCanPian, T::LangJiangYin, T::WuDuDuYin, T::FengHuangBuYao],
                            allowed_mask,
                        );
                    }
                    RoleClass::Int => {
                        push_unique(&mut cands_t, &OWNED_INT_TREASURES[..16], allowed_mask);
                        push_unique(
                            &mut cands_t,
                            &[T::FengHuangBuYao, T::CangZhuBi, T::TunTianLing, T::SuiXiangDaiGou],
                            allowed_mask,
                        );
                    }
                    _ => {
                        push_unique(&mut cands_t, &OWNED_HEAL_SUP_TREASURES[..16], allowed_mask);
                        push_unique(&mut cands_t, &OWNED_TANK_TREASURES[..8], allowed_mask);
                        push_unique(&mut cands_t, &OWNED_INT_TREASURES[..6], allowed_mask);
                    }
                }
            }

            for slot in 0..2 {
                let mut used_other = 0u128;
                for j in 0..3 {
                    for s in 0..2 {
                        if !(j == i && s == slot) {
                            used_other |= best[j].treasures[s].bit();
                        }
                    }
                }
                let mut cur_t = best[i].treasures[slot];
                let mut fast_base = evaluate_team_fast_score(data, &best, gauntlet, n_fast, seed);
                for &t in &cands_t {
                    if t == cur_t || (used_other & t.bit()) != 0 {
                        continue;
                    }
                    let mut cand = best;
                    cand[i].treasures[slot] = t;
                    let rf = evaluate_team_fast_score(data, &cand, gauntlet, n_fast, seed);
                    if rf > fast_base + 0.006 {
                        let r = evaluate_team_fast_score(data, &cand, gauntlet, n_eval, seed);
                        if r > best_score + 0.006 {
                            best = cand;
                            best_score = r;
                            fast_base = rf;
                            cur_t = t;
                            improved = true;
                        }
                    }
                }
            }
        }
        if !improved {
            break;
        }
    }

    // 5. 二次战法确认
    for i in 0..3 {
        if !data.hero(best[i].hero).has_sk2() {
            continue;
        }
        let mut cand = best;
        cand[i].skill_idx = if best[i].skill_idx == 1 { 2 } else { 1 };
        let sc = evaluate_team_fast_score(data, &cand, gauntlet, n_eval, seed);
        if sc > best_score + 0.005 {
            best = cand;
            best_score = sc;
        }
    }

    (best, best_score)
}

pub fn format_team(data: &GameData, team: &[UnitSpec; 3]) -> String {
    let cost: u8 = team.iter().map(|u| data.hero(u.hero).cost).sum();
    let same_tag = if team[0].troop == team[1].troop && team[1].troop == team[2].troop {
        format!("全{}", team[0].troop.as_str())
    } else {
        "混编".to_string()
    };
    let parts: Vec<String> = team
        .iter()
        .map(|u| {
            let h = data.hero(u.hero);
            let sk = h.skill_name(u.skill_idx);
            let ts: Vec<&str> = (0..u.treasure_len as usize)
                .map(|k| u.treasures[k].name())
                .collect();
            format!(
                "{}({}/{}/{})[{}]",
                u.hero.name(),
                u.pos.zh_short(),
                u.troop.as_str(),
                sk,
                ts.join("+")
            )
        })
        .collect();
    format!("[{}御·{}] {}", cost, same_tag, parts.join(" | "))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunnerUpEntry {
    pub rank: usize,
    pub team: Vec<UnitSpecJson>,
    pub res: EvalResult,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LockedTeamEntry {
    pub slot: usize,
    pub team: Vec<UnitSpecJson>,
    pub res: EvalResult,
    pub lv41_cnt: usize,
    pub need_up_treasures: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StrictOutputJson {
    pub version: String,
    pub locked_teams: Vec<LockedTeamEntry>,
    pub runners_up: IndexMap<String, Vec<RunnerUpEntry>>,
}

#[derive(Clone, Debug)]
pub struct StrictConfig {
    pub slots: usize,
    pub n_screen: usize,
    pub n_opt: usize,
    pub n_ver: usize,
    pub n_final: usize,
    pub all_heroes: bool,
    pub full_treasures: bool,
}

fn generate_valid_triples(
    data: &GameData,
    heroes: &[HeroId],
    rem_t_mask: u128,
) -> Vec<([HeroId; 3], bool)> {
    let mut triples = Vec::new();
    let n = heroes.len();
    for i in 0..n {
        let h0 = heroes[i];
        let c0 = data.hero(h0).cost;
        for j in (i + 1)..n {
            let h1 = heroes[j];
            let c01 = c0 + data.hero(h1).cost;
            if c01 >= data.cost_cap {
                continue;
            }
            for k in (j + 1)..n {
                let h2 = heroes[k];
                if c01 + data.hero(h2).cost > data.cost_cap {
                    continue;
                }
                let comb = [h0, h1, h2];
                let (ok, need_fh) = can_have_faction_synergy(data, comb);
                if !ok {
                    continue;
                }
                if need_fh && (rem_t_mask & T::FengHuangBuYao.bit()) == 0 {
                    continue;
                }
                if !comb.iter().any(|&h| is_carry_hero(data, h)) {
                    continue;
                }
                triples.push((comb, need_fh));
            }
        }
    }
    triples
}

pub fn run_solve_strict(
    data: &GameData,
    gauntlet: &[GauntletOpp],
    cfg: &StrictConfig,
) -> StrictOutputJson {
    let t0 = Instant::now();
    let base_heroes: Vec<HeroId> = if cfg.all_heroes {
        data.owned_heroes.clone()
    } else {
        CANDIDATE_HEROES_38
            .iter()
            .copied()
            .filter(|&h| data.hero(h).owned)
            .collect()
    };

    let mut used_h = [false; HeroId::COUNT];
    let mut used_t_mask = 0u128;
    let mut locked_teams = Vec::new();
    let mut runners_up = IndexMap::new();

    for slot_num in 1..=cfg.slots {
        let n_refine_top = match slot_num {
            1 => 28,
            2 => 24,
            3 => 20,
            4 => 16,
            _ => 14,
        };
        let base_seed = (slot_num as u64) * 30000;
        let rem_heroes: Vec<HeroId> = base_heroes
            .iter()
            .copied()
            .filter(|&h| !used_h[h as usize])
            .collect();
        let rem_t_mask = data.owned_treasure_mask & !used_t_mask;
        let rem_t_cnt = rem_t_mask.count_ones();
        let triples = generate_valid_triples(data, &rem_heroes, rem_t_mask);

        println!(
            "\n==================== 【正在严格求解第 {} 队（不动前 {} 队任何1将1宝）】 ====================",
            slot_num,
            slot_num - 1
        );
        println!(
            "  剩余合法候选三人组: {} 组 | 剩余可用宝物: {} 件 | 初筛 n={}/对手 ({}场/队)",
            triples.len(),
            rem_t_cnt,
            cfg.n_screen,
            cfg.n_screen * gauntlet.len()
        );

        let mut screened: Vec<(f64, [HeroId; 3], [UnitSpec; 3])> = triples
            .par_iter()
            .enumerate()
            .map(|(i, &(comb, need_fh))| {
                let spec = choose_default_spec(data, comb, need_fh, rem_t_mask);
                let sc = evaluate_team_fast_score(
                    data,
                    &spec,
                    gauntlet,
                    cfg.n_screen,
                    base_seed + i as u64,
                );
                (sc, comb, spec)
            })
            .collect();
        screened.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

        if screened.is_empty() {
            println!("  剩余卡池已无合法三人组，提前结束！");
            break;
        }

        // Select top N + ensure remaining core diversity
        let mut selected: Vec<([HeroId; 3], [UnitSpec; 3])> = Vec::new();
        for &(_, comb, spec) in screened.iter().take(n_refine_top) {
            selected.push((comb, spec));
        }
        for &core in CORE_DIVERSITY_HEROES {
            if used_h[core as usize] {
                continue;
            }
            if !selected.iter().any(|(c, _)| c.contains(&core)) {
                if let Some(&(_, comb, spec)) = screened
                    .iter()
                    .find(|(_, c, _)| c.contains(&core) && !selected.iter().any(|(sc, _)| sc == c))
                {
                    selected.push((comb, spec));
                }
            }
        }

        println!(
            "  初筛完成 ({:.2}s)，正在并行精调 {} 支最强候选 (精调 n={}, 复核 {}场/队)...",
            t0.elapsed().as_secs_f64(),
            selected.len(),
            cfg.n_opt,
            cfg.n_ver * gauntlet.len()
        );

        let mut refined: Vec<(f64, [HeroId; 3], [UnitSpec; 3], EvalResult)> = selected
            .par_iter()
            .enumerate()
            .map(|(idx, &(comb, init_spec))| {
                let (opt_team, _) = optimize_single_team(
                    data,
                    init_spec,
                    rem_t_mask,
                    gauntlet,
                    cfg.n_opt,
                    base_seed + 5000 + idx as u64,
                    cfg.full_treasures,
                );
                let ver_res = evaluate_team(
                    data,
                    &opt_team,
                    gauntlet,
                    cfg.n_ver,
                    base_seed + 9000 + idx as u64,
                );
                (ver_res.avg_score, comb, opt_team, ver_res)
            })
            .collect();
        refined.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

        let show_k = if slot_num == 1 { 8 } else { 6 }.min(refined.len());
        println!(
            "  --- 第 {} 队候选 Top {}（v4.2 官山18强严苛实战评分，{}场复核） ---",
            slot_num,
            show_k,
            cfg.n_ver * gauntlet.len()
        );
        for (rk, (sc, _, tm, r)) in refined.iter().take(show_k).enumerate() {
            println!(
                "    #{} 战力={:.1}% | 胜={:.1}% 平={:.1}% 败={:.1}% | 剩={:.1}% | 战损={:.2}",
                rk + 1,
                sc * 100.0,
                r.avg_win * 100.0,
                r.avg_draw * 100.0,
                r.avg_loss * 100.0,
                r.avg_hp0 * 100.0,
                r.avg_exchange
            );
            println!("       {}", format_team(data, tm));
        }

        let win_tm = refined[0].2;
        let win_r = evaluate_team(data, &win_tm, gauntlet, cfg.n_final, base_seed + 20000);
        println!(
            "  >>> 锁定【第 {} 队】({}场终核)：战力={:.1}% | 胜={:.1}% 平={:.1}% | 均剩={:.1}% | 战损={:.2}",
            slot_num,
            cfg.n_final * gauntlet.len(),
            win_r.avg_score * 100.0,
            win_r.avg_win * 100.0,
            win_r.avg_draw * 100.0,
            win_r.avg_hp0 * 100.0,
            win_r.avg_exchange
        );
        println!("      {}", format_team(data, &win_tm));
        for (k, v) in &win_r.per_opp {
            println!(
                "      vs {:18}: 胜={:5.1}% 平={:5.1}% 败={:5.1}% | 战损={:.2}",
                k,
                v.win * 100.0,
                v.draw * 100.0,
                v.loss * 100.0,
                v.exchange
            );
        }

        for u in &win_tm {
            used_h[u.hero as usize] = true;
            for ti in 0..u.treasure_len as usize {
                used_t_mask |= u.treasures[ti].bit();
            }
        }

        let lv41_cnt = win_tm
            .iter()
            .filter(|u| data.hero(u.hero).roster_level >= 40)
            .count();
        let need_up_treasures: Vec<String> = win_tm
            .iter()
            .flat_map(|u| {
                (0..u.treasure_len as usize)
                    .map(move |k| u.treasures[k])
                    .filter(|&t| data.treasure(t).cur_level < 10)
                    .map(|t| t.name().to_string())
            })
            .collect();

        locked_teams.push(LockedTeamEntry {
            slot: slot_num,
            team: win_tm.iter().map(|u| u.to_json()).collect(),
            res: win_r,
            lv41_cnt,
            need_up_treasures,
        });

        let runner_list: Vec<RunnerUpEntry> = refined
            .into_iter()
            .take(show_k)
            .enumerate()
            .map(|(i, (_, _, tm, rr))| RunnerUpEntry {
                rank: i + 1,
                team: tm.iter().map(|u| u.to_json()).collect(),
                res: rr,
            })
            .collect();
        runners_up.insert(format!("slot_{}", slot_num), runner_list);
    }

    println!(
        "\n========== 【v4.2 Rust 高速引擎 · 零妥协逐队封顶总览（总耗时 {:.2}s）】 ==========",
        t0.elapsed().as_secs_f64()
    );
    for item in &locked_teams {
        let tm: [UnitSpec; 3] = [
            UnitSpec::from_json(&item.team[0], data).unwrap(),
            UnitSpec::from_json(&item.team[1], data).unwrap(),
            UnitSpec::from_json(&item.team[2], data).unwrap(),
        ];
        println!(
            "  第{}队: 战力={:.1}% | 胜={:.1}% 平={:.1}% | 战损={:.2} | 升宝{}件 | {}",
            item.slot,
            item.res.avg_score * 100.0,
            item.res.avg_win * 100.0,
            item.res.avg_draw * 100.0,
            item.res.avg_exchange,
            item.need_up_treasures.len(),
            format_team(data, &tm)
        );
    }

    StrictOutputJson {
        version: "v4.2_strict_one_by_one_official18_rust".to_string(),
        locked_teams,
        runners_up,
    }
}

/// Global Beam-Search Multi-Team Coexistence Optimizer (leverages Rust speed to avoid greedy local optima).
pub fn run_solve_global(
    data: &GameData,
    gauntlet: &[GauntletOpp],
    cfg: &StrictConfig,
    beam_width: usize,
) -> StrictOutputJson {
    let t0 = Instant::now();
    let base_heroes: Vec<HeroId> = if cfg.all_heroes {
        data.owned_heroes.clone()
    } else {
        CANDIDATE_HEROES_38
            .iter()
            .copied()
            .filter(|&h| data.hero(h).owned)
            .collect()
    };

    let weights = [1.30, 1.15, 1.00, 0.90, 0.80, 0.70];

    // Step 1: Pre-screen all legal triples once with full pool for fast branch candidate ranking
    let all_triples = generate_valid_triples(data, &base_heroes, data.owned_treasure_mask);
    println!(
        "【全局多队联合优化 Beam={} Slots={}】初筛全量 {} 组三人组 (n={}/对手)...",
        beam_width,
        cfg.slots,
        all_triples.len(),
        cfg.n_screen
    );
    let mut base_screened: Vec<(f64, [HeroId; 3], bool, [UnitSpec; 3])> = all_triples
        .par_iter()
        .enumerate()
        .map(|(i, &(comb, need_fh))| {
            let spec = choose_default_spec(data, comb, need_fh, data.owned_treasure_mask);
            let sc = evaluate_team_fast_score(
                data,
                &spec,
                gauntlet,
                cfg.n_screen,
                100000 + i as u64,
            );
            (sc, comb, need_fh, spec)
        })
        .collect();
    base_screened.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    println!(
        "  全量初筛完成 ({:.2}s)！开始 Beam Search 联合展开...",
        t0.elapsed().as_secs_f64()
    );

    #[derive(Clone)]
    struct BeamState {
        teams: Vec<([UnitSpec; 3], f64)>,
        used_h: [bool; HeroId::COUNT],
        used_t_mask: u128,
        weighted_score: f64,
    }

    let mut beam = vec![BeamState {
        teams: Vec::new(),
        used_h: [false; HeroId::COUNT],
        used_t_mask: 0,
        weighted_score: 0.0,
    }];

    for slot_num in 1..=cfg.slots {
        let w = weights.get(slot_num - 1).copied().unwrap_or(0.75);
        let branch_expand = if slot_num == 1 { beam_width * 3 } else { 10 };
        let refine_k = if slot_num == 1 { beam_width * 2 } else { 4 };

        let mut next_beam: Vec<BeamState> = Vec::new();
        for (b_idx, st) in beam.iter().enumerate() {
            let rem_t_mask = data.owned_treasure_mask & !st.used_t_mask;
            let cands_raw: Vec<([HeroId; 3], bool)> = base_screened
                .iter()
                .filter(|(_, comb, need_fh, _)| {
                    !comb.iter().any(|&h| st.used_h[h as usize])
                        && (!need_fh || (rem_t_mask & T::FengHuangBuYao.bit()) != 0)
                })
                .take(branch_expand * 3)
                .map(|&(_, c, nf, _)| (c, nf))
                .collect();

            let mut rescreened: Vec<(f64, [HeroId; 3], [UnitSpec; 3])> = cands_raw
                .par_iter()
                .enumerate()
                .map(|(i, &(comb, need_fh))| {
                    let spec = choose_default_spec(data, comb, need_fh, rem_t_mask);
                    let sc = evaluate_team_fast_score(
                        data,
                        &spec,
                        gauntlet,
                        cfg.n_screen,
                        200000 + (slot_num as u64) * 10000 + (b_idx as u64) * 500 + i as u64,
                    );
                    (sc, comb, spec)
                })
                .collect();
            rescreened.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());

            let refined_branches: Vec<([UnitSpec; 3], f64)> = rescreened
                .iter()
                .take(refine_k)
                .collect::<Vec<_>>()
                .par_iter()
                .enumerate()
                .map(|(i, &&(_, _, spec))| {
                    let (opt_tm, _) = optimize_single_team(
                        data,
                        spec,
                        rem_t_mask,
                        gauntlet,
                        cfg.n_opt,
                        300000 + (slot_num as u64) * 10000 + (b_idx as u64) * 100 + i as u64,
                        cfg.full_treasures,
                    );
                    let ver_sc = evaluate_team_fast_score(
                        data,
                        &opt_tm,
                        gauntlet,
                        cfg.n_ver,
                        400000 + (slot_num as u64) * 10000 + (b_idx as u64) * 100 + i as u64,
                    );
                    (opt_tm, ver_sc)
                })
                .collect();

            for (tm, sc) in refined_branches {
                let mut nst = st.clone();
                for u in &tm {
                    nst.used_h[u.hero as usize] = true;
                    for ti in 0..u.treasure_len as usize {
                        nst.used_t_mask |= u.treasures[ti].bit();
                    }
                }
                nst.teams.push((tm, sc));
                nst.weighted_score += w * sc;
                next_beam.push(nst);
            }
        }

        // Deduplicate by unordered hero set signature and keep top `beam_width`
        next_beam.sort_by(|a, b| b.weighted_score.partial_cmp(&a.weighted_score).unwrap());
        let mut kept: Vec<BeamState> = Vec::new();
        for cand in next_beam {
            if kept.len() >= beam_width {
                break;
            }
            let same_as_kept = kept.iter().any(|k| k.used_h == cand.used_h);
            if !same_as_kept {
                kept.push(cand);
            }
        }
        println!(
            "  第 {} 队展开完成 ({:.2}s)，保留 Top {} 全局分支，当前最高加权={:.4}",
            slot_num,
            t0.elapsed().as_secs_f64(),
            kept.len(),
            kept.first().map(|x| x.weighted_score).unwrap_or(0.0)
        );
        beam = kept;
    }

    let best = beam.into_iter().next().expect("No global solution found");
    let mut locked_teams = Vec::new();
    let mut runners_up = IndexMap::new();

    println!(
        "\n========== 【v4.2 Rust 全局多队联合最优解（总耗时 {:.2}s，{}场终核）】 ==========",
        t0.elapsed().as_secs_f64(),
        cfg.n_final * gauntlet.len()
    );
    for (idx, (tm, _)) in best.teams.iter().enumerate() {
        let slot = idx + 1;
        let r = evaluate_team(data, tm, gauntlet, cfg.n_final, 500000 + (slot as u64) * 1000);
        let lv41_cnt = tm
            .iter()
            .filter(|u| data.hero(u.hero).roster_level >= 40)
            .count();
        let need_up_treasures: Vec<String> = tm
            .iter()
            .flat_map(|u| {
                (0..u.treasure_len as usize)
                    .map(move |k| u.treasures[k])
                    .filter(|&t| data.treasure(t).cur_level < 10)
                    .map(|t| t.name().to_string())
            })
            .collect();
        println!(
            "  第{}队: 战力={:.1}% | 胜={:.1}% 平={:.1}% | 均剩={:.1}% | 战损={:.2} | 升宝{}件 | {}",
            slot,
            r.avg_score * 100.0,
            r.avg_win * 100.0,
            r.avg_draw * 100.0,
            r.avg_hp0 * 100.0,
            r.avg_exchange,
            need_up_treasures.len(),
            format_team(data, tm)
        );
        locked_teams.push(LockedTeamEntry {
            slot,
            team: tm.iter().map(|u| u.to_json()).collect(),
            res: r,
            lv41_cnt,
            need_up_treasures,
        });
        runners_up.insert(format!("slot_{}", slot), Vec::new());
    }

    StrictOutputJson {
        version: "v4.2_global_beam_official18_rust".to_string(),
        locked_teams,
        runners_up,
    }
}
