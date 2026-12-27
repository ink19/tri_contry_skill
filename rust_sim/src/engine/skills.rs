use super::{BattleSim, DmgParams, Pool, URef};
use crate::ids::{
    BondId, BuffKind, CtrlType, DmgType, DotType, Gender, HeroId, Pos, StatType, TreasureId,
    TreasureType, Troop,
};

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
        match bid {
            BondId::SanFenTianXia => {
                let all = self.allies_by_side(side);
                let top_a = self.max_by_key(all, |x| x.atk());
                let top_i = self.max_by_key(all, |x| x.intel());
                for idx in 0..3 {
                    let r = URef { side, idx };
                    if Some(r) == top_a || Some(r) == top_i {
                        self.teams[side][idx].dmg_up_perm += 0.20;
                    } else {
                        self.teams[side][idx].dmg_down_perm += 0.10;
                    }
                }
            }
            BondId::TaoYuanJieYi => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].dmg_down_perm += 0.03;
                }
            }
            BondId::GuaGuLiaoDu => {
                for u in &mut self.teams[side] {
                    u.dmg_down_perm += 0.05;
                    u.heal_in_perm += 0.05;
                }
            }
            BondId::CaoShiJiaZu | BondId::SunShiJiangShan => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].base_atk *= 1.03;
                    self.teams[side][idx].base_def *= 1.03;
                }
            }
            BondId::MouQuXiChuan => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].base_int *= 1.03;
                }
            }
            BondId::ChiQiXiLiang => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].perm_def += 15.0;
                    self.teams[side][idx].perm_spd += 15.0;
                }
            }
            BondId::ZuoBangYouBi
            | BondId::LieDanChengSi
            | BondId::GanDanXiangZhao
            | BondId::XiangDeYiZhang
            | BondId::QuRongDangDi
            | BondId::LangBeiWeiJian => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].perm_atk += 6.0;
                }
            }
            BondId::YingXiongXiangXi | BondId::DaDiZhiBi | BondId::YingXiongMeiRen => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].perm_def += 8.0;
                }
            }
            BondId::QinSeHeMing => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].perm_int += 8.0;
                }
            }
            BondId::MaShiErChang | BondId::CaiShiFuNv => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].perm_int += 6.0;
                }
            }
            BondId::XunJieWuLun => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].perm_spd += 6.0;
                }
            }
            BondId::HuBenHuZhu => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].phys_dmg_down_perm += 0.08;
                }
            }
            BondId::ShiZuChenFu => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].int_dmg_down_perm += 0.06;
                }
            }
            BondId::TaoHuiTongMou => {
                for &idx in &matched_idx[..mlen] {
                    let u = &mut self.teams[side][idx];
                    u.tenacity_turns = u.tenacity_turns.max(2);
                }
            }
            BondId::JiangDongErQiao => {
                for &idx in &matched_idx[..mlen] {
                    let u = &mut self.teams[side][idx];
                    u.shield += 500.0;
                    u.shield_turns = u.shield_turns.max(2);
                }
            }
            BondId::WanGongYinYu => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].lifesteal_phys_perm += 0.065;
                }
            }
            BondId::XianFuYiLie => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].lifesteal_phys_perm += 0.12;
                }
            }
            BondId::GanLuLiangYuan => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].dot_dmg_down_perm += 0.60;
                }
            }
            BondId::BiaoMianFuZi => {
                for &idx in &matched_idx[..mlen] {
                    self.teams[side][idx].phys_dmg_down_perm += 0.12;
                    self.teams[side][idx].int_dmg_down_perm -= 0.05;
                }
            }
            BondId::DongWuDuDu => {
                let all = self.allies_by_side(side);
                if let Some(top_i) = self.max_by_key(all, |x| x.intel()) {
                    let opps = self.allies_by_side(1 - side);
                    let mut dst = [URef { side: 0, idx: 0 }; 2];
                    let cnt = self.rng.sample_copy(opps.as_slice(), 2, &mut dst);
                    for i in 0..cnt {
                        self.apply_dot(top_i, dst[i], DotType::ZhuoShao, 2);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn _apply_hero_prebattle(&mut self, u: URef) {
        let side = u.side;
        let hero = self.u(u).hero;
        let sk = self.u(u).sk;
        match hero {
            HeroId::CaoCao => {
                let n_front = self.teams[side]
                    .iter()
                    .filter(|a| a.pos == Pos::Front)
                    .count() as f64;
                let n_back = self.teams[side]
                    .iter()
                    .filter(|a| a.pos == Pos::Back)
                    .count() as f64;
                let scale = (1.0 + self.u(u).highest_stat() / 830.0)
                    * if sk == 1 { 1.20 } else { 1.0 };
                for a in &mut self.teams[side] {
                    a.dmg_down_perm += 0.06 * n_front * scale;
                    a.dmg_up_perm += 0.09 * n_back * scale;
                }
                if sk == 1 {
                    let uu = self.um(u);
                    uu.bihuo_turns = 1;
                    uu.no_aid_turns = 3;
                } else if sk == 2 {
                    for a in &mut self.teams[side] {
                        a.reflect_int_perm += 0.06;
                    }
                }
            }
            HeroId::SiMaYi => {
                if sk == 2 {
                    let mask = TreasureId::FengHuangBuYao.bit()
                        | TreasureId::BiYueChai.bit()
                        | TreasureId::JinGuoSuYi.bit()
                        | TreasureId::HongYuanGong.bit();
                    if self.teams[side]
                        .iter()
                        .any(|a| (a.treasure_mask & mask) != 0)
                    {
                        let uu = self.um(u);
                        uu.phys_dmg_down_perm += 0.25;
                        uu.penetration_perm += 0.15;
                    }
                }
            }
            HeroId::ZhangLiao => {
                let uu = self.um(u);
                uu.dodge_perm += 0.35;
                if sk == 1 {
                    uu.dot_dmg_down_perm += 0.65;
                }
            }
            HeroId::GuanYu => {
                if sk == 1 {
                    self.um(u).phys_dmg_up_perm += 0.12;
                }
            }
            HeroId::LiuBei => {
                if sk == 1 {
                    self.um(u).heal_out_perm += 0.12;
                } else if sk == 2 {
                    for a in &mut self.teams[side] {
                        a.reflect_phys_perm += 0.06;
                    }
                }
            }
            HeroId::ZhuGeLiang => {
                if sk == 1 {
                    for a in &mut self.teams[side] {
                        a.base_int *= 1.04;
                    }
                } else if sk == 2 {
                    let add = self.u(u).intel() * 0.33;
                    self.um(u).perm_def += add;
                }
            }
            HeroId::MaChao => {
                self.um(u).atk_coeff_bonus += 0.20;
            }
            HeroId::ZhaoYun => {
                if sk == 1 {
                    self.um(u).add_temp(BuffKind::Dodge, 0.15, 1);
                }
            }
            HeroId::DengAi => {
                for a in &mut self.teams[side] {
                    a.dengai_tuntian = 10;
                }
            }
            HeroId::LiDian => {
                let sc = 1.0 + self.u(u).defense() / 500.0;
                for a in &mut self.teams[side] {
                    a.perm_atk += 30.5 * sc;
                    a.lifesteal_phys_perm += 0.152 * sc;
                }
            }
            HeroId::HuangYueYing => {
                let mut fronts = Pool::new();
                let mut all_u = Pool::new();
                for aidx in 0..3 {
                    let ar = URef { side, idx: aidx };
                    all_u.push(ar);
                    if self.u(ar).pos == Pos::Front {
                        fronts.push(ar);
                    }
                }
                let t = if sk == 2 && self.u(u).pos == Pos::Front {
                    u
                } else {
                    let fp = if fronts.is_empty() { all_u } else { fronts };
                    self.rng.choose(fp.as_slice())
                };
                let ui = self.u(u).intel();
                let tu = self.um(t);
                tu.perm_int += ui * 0.12;
                tu.perm_def += ui * 0.12;
                tu.add_temp(BuffKind::HyyMaleDr, 0.12 * (1.0 + ui / 500.0), 8);
                tu.add_temp(BuffKind::HyyTarget, 1.0, 8);
            }
            HeroId::ChenDao => {
                if sk == 1 {
                    self.um(u).heal_in_perm += 0.28;
                } else if sk == 2 {
                    self.um(u).reflect_phys_perm += 0.20;
                }
            }
            HeroId::GuanYinPing => {
                if sk == 2 {
                    for a in &mut self.teams[side] {
                        if a.is_guan() {
                            a.dmg_up_perm += 0.11;
                        }
                    }
                }
            }
            HeroId::SunJian => {
                let sc = 1.0 + self.u(u).defense() / 720.0;
                for a in &mut self.teams[side] {
                    a.crit_rate_perm += 0.15 * sc;
                    a.crit_dmg_perm += 0.15 * sc;
                }
                if sk == 1 {
                    for a in &mut self.teams[side] {
                        if a.is_sun() {
                            a.dmg_up_perm += 0.11;
                        }
                    }
                } else if sk == 2 {
                    let delta = if self.has_xianren { -0.10 } else { 0.20 };
                    self.um(u).dmg_down_perm += delta;
                }
            }
            HeroId::DingFeng => {
                let uu = self.um(u);
                uu.combo_perm += 0.40;
                uu.atk_coeff_bonus += 0.375;
            }
            HeroId::GuanHai => {
                let uu = self.um(u);
                uu.combo_perm += 0.25;
                uu.lifesteal_phys_perm += 0.20;
            }
            HeroId::GaoLan => {
                let uu = self.um(u);
                uu.base_atk *= 1.15;
                uu.phys_dmg_up_perm += 0.20;
                uu.int_dmg_down_perm -= 0.15;
            }
            HeroId::XiaHouYuan => {
                if sk == 1 {
                    self.um(u).combo_perm += 0.50;
                } else if sk == 2 {
                    self.um(u).phys_crit_perm += 0.60;
                }
            }
            HeroId::GuoJia => {
                if sk == 2 {
                    let uu = self.um(u);
                    uu.perm_def -= 20.0;
                    uu.perm_spd -= 20.0;
                }
            }
            HeroId::ZhouYu => {
                if sk == 2 {
                    self.um(u).int_dmg_up_perm += 0.20;
                }
            }
            HeroId::GanNing => {
                if sk == 2 {
                    let u_atk = self.u(u).atk();
                    if (0..3).any(|idx| idx != u.idx && self.teams[side][idx].atk() > u_atk) {
                        self.um(u).dmg_up_perm += 0.27;
                    }
                }
            }
            HeroId::LuSu => {
                if sk == 2 {
                    self.um(u).dmg_down_perm += 0.06;
                }
            }
            HeroId::FaZheng => {
                if sk == 2 {
                    self.um(u).dmg_down_perm -= 0.06;
                }
            }
            HeroId::YanLiang => {
                if sk == 1 {
                    let uu = self.um(u);
                    uu.dmg_up_perm += 0.22;
                    uu.innate_prob_perm -= 0.10;
                }
            }
            HeroId::ZhangBaoQun => {
                if sk == 1 {
                    let uu = self.um(u);
                    uu.perm_int += 13.0;
                    uu.perm_def += 13.0;
                }
            }
            HeroId::GongSunZan => {
                let uu = self.um(u);
                uu.dodge_perm += 0.25;
                if sk == 1 && uu.troop == Troop::Gong {
                    uu.dodge_perm += 0.10;
                    uu.phys_crit_perm += 0.076;
                } else if sk == 2 && uu.troop == Troop::Qi {
                    uu.lifesteal_phys_perm += 0.12;
                }
            }
            HeroId::ChengPu => {
                if sk == 1 {
                    let add = self.u(u).defense() * 0.10;
                    self.um(u).perm_atk += add;
                }
            }
            HeroId::LvMeng => {
                if sk == 1 {
                    let add = self.u(u).intel() * 0.16;
                    self.um(u).perm_atk += add;
                }
            }
            HeroId::YuanShao => {
                if sk == 1 {
                    for a in &mut self.teams[side] {
                        a.lifesteal_phys_perm += 0.05;
                        a.lifesteal_int_perm += 0.05;
                    }
                }
            }
            HeroId::DiaoChan => {
                if sk == 1 {
                    let val = 0.12 * (1.0 + self.u(u).intel() / 500.0);
                    let u_pos = self.u(u).pos;
                    self.um(u).dmg_down_perm += val;
                    let mut males = Pool::new();
                    for aidx in 0..3 {
                        let ar = URef { side, idx: aidx };
                        if ar != u && self.u(ar).pos == u_pos && self.u(ar).gender == Gender::M {
                            males.push(ar);
                        }
                    }
                    if !males.is_empty() {
                        let pick = self.rng.choose(males.as_slice());
                        self.um(pick).dmg_down_perm += val;
                    }
                } else if sk == 2 {
                    self.um(u).heal_out_perm += 0.12;
                    for ts in 0..2 {
                        for x in &mut self.teams[ts] {
                            x.heal_in_perm += 0.12;
                        }
                    }
                }
            }
            HeroId::DaQiao => {
                if sk == 2 {
                    let add = 0.10 * (1.0 + self.u(u).intel() / 500.0);
                    for a in &mut self.teams[side] {
                        if a.gender == Gender::F {
                            a.heal_in_perm += add;
                        }
                    }
                }
            }
            HeroId::XiaoQiao => {
                if sk == 1 {
                    let add = 0.15 * (1.0 + self.u(u).intel() / 500.0);
                    self.um(u).dmg_down_perm += add;
                }
            }
            HeroId::GaoShun => {
                if self.u(u).pos == Pos::Front {
                    let mut other_f = Pool::new();
                    for aidx in 0..3 {
                        let ar = URef { side, idx: aidx };
                        if ar != u && self.u(ar).pos == Pos::Front {
                            other_f.push(ar);
                        }
                    }
                    let mut chosen = Pool::new();
                    chosen.push(u);
                    if !other_f.is_empty() {
                        chosen.push(self.rng.choose(other_f.as_slice()));
                    }
                    let atk_b = self.u(u).atk() * 0.06;
                    let def_b = self.u(u).defense() * 0.06;
                    for &a in chosen.as_slice() {
                        let au = self.um(a);
                        au.xianzhen_turns = 4;
                        if sk == 1 {
                            au.xianzhen_atk_bonus = atk_b;
                            au.xianzhen_def_bonus = def_b;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    pub fn _apply_treasure_prebattle(&mut self, u: URef) {
        let side = u.side;
        let tlen = self.u(u).treasure_len as usize;
        let ts = self.u(u).treasures;
        for i in 0..tlen {
            match ts[i] {
                TreasureId::YunChenShuangQiang => {
                    let uu = self.um(u);
                    uu.combo_perm += 0.25;
                    uu.crit_dmg_perm += 0.20;
                }
                TreasureId::GuDingDao | TreasureId::YouXiaShuangJi => {
                    self.um(u).combo_perm += 0.25;
                }
                TreasureId::FeiJiangZiJinGuan => {
                    self.um(u).combo_perm += 0.20;
                }
                TreasureId::ChuanGuoYuXi => {
                    let uu = self.um(u);
                    uu.perm_atk += 20.0;
                    uu.perm_int += 20.0;
                    uu.perm_def += 20.0;
                }
                TreasureId::TongTianGuan => {
                    let uu = self.um(u);
                    uu.perm_atk += 25.1;
                    uu.perm_int += 25.1;
                    uu.perm_def += 25.1;
                }
                TreasureId::PiXiuGuan => {
                    let a = self.u(u).atk();
                    let ii = self.u(u).intel();
                    let d = self.u(u).defense();
                    let uu = self.um(u);
                    if a >= ii && a >= d {
                        uu.perm_atk += 41.0;
                    } else if ii >= d {
                        uu.perm_int += 41.0;
                    } else {
                        uu.perm_def += 41.0;
                    }
                }
                TreasureId::TianZiMian => {
                    self.um(u).perm_def += 30.0;
                }
                TreasureId::XiYuanXiaoWeiYin => {
                    self.um(u).base_def *= 1.12;
                }
                TreasureId::XianFengKai => {
                    if self.u(u).pos == Pos::Front {
                        self.um(u).perm_def += 28.5;
                    }
                }
                TreasureId::DanXinShi => {
                    self.um(u).heal_in_perm += 0.132;
                }
                TreasureId::QingLuoSan => {
                    self.um(u).heal_in_perm += 0.20;
                }
                TreasureId::ZhaoWuKui => {
                    let add = self.u(u).atk() * 0.11;
                    self.um(u).perm_def += add;
                }
                TreasureId::ZhongXingChangShuo => {
                    let top_d = self.teams[side]
                        .iter()
                        .map(|a| a.defense())
                        .fold(0.0f64, f64::max);
                    self.um(u).atk_coeff_bonus += 0.15 * (1.0 + top_d / 400.0);
                }
                TreasureId::QinWangZhao => {
                    self.um(u).dmg_up_perm += 0.112;
                    for a in &mut self.teams[side] {
                        a.dmg_down_perm += 0.056;
                    }
                }
                TreasureId::WuDuDuYin => {
                    let sc = 1.0 + self.u(u).defense() / 1500.0;
                    for aidx in 0..3 {
                        if aidx != u.idx {
                            let a = &mut self.teams[side][aidx];
                            a.dmg_up_perm += 0.13 * sc;
                            a.crit_rate_perm += 0.13 * sc;
                            a.dmg_down_perm -= 0.13;
                        }
                    }
                }
                TreasureId::FengHuangBuYao => {
                    if self.teams[side].iter().all(|a| a.gender == Gender::F) {
                        let all = self.allies_by_side(side);
                        if let Some(ta) = self.max_by_key(all, |x| x.atk()) {
                            self.um(ta).dmg_up_perm += 0.17;
                        }
                        if let Some(td) = self.max_by_key(all, |x| x.defense()) {
                            self.um(td).dmg_down_perm += 0.17;
                        }
                        if let Some(ti) = self.max_by_key(all, |x| x.intel()) {
                            self.um(ti).heal_out_perm += 0.17;
                        }
                    }
                }
                TreasureId::BaiErBingFu => {
                    if self.u(u).pos == Pos::Front {
                        let n_front = self.teams[side]
                            .iter()
                            .filter(|a| a.pos == Pos::Front)
                            .count();
                        let bonus = if n_front == 1 { 0.324 } else { 0.18 };
                        for a in &mut self.teams[side] {
                            if a.pos == Pos::Front {
                                a.reflect_phys_perm += bonus;
                                a.heal_in_perm += bonus;
                            }
                        }
                    }
                }
                TreasureId::HuangXiPian => {
                    for aidx in 0..3 {
                        if aidx != u.idx {
                            let a = &mut self.teams[side][aidx];
                            a.perm_atk -= 25.0;
                            a.perm_int -= 25.0;
                        }
                    }
                    let uu = self.um(u);
                    uu.perm_def += 25.0;
                    uu.perm_spd += 25.0;
                    uu.active_prob_perm += 0.15;
                }
                TreasureId::TaiPingYaoShu => {
                    for a in &mut self.teams[side] {
                        a.perm_int += 6.2;
                        a.perm_def += 6.2;
                    }
                }
                TreasureId::XieZhiGuan => {
                    self.um(u).dmg_down_perm += 0.1272;
                }
                TreasureId::ZhenJunYin => {
                    let sc = 1.0 + self.u(u).defense() / 720.0;
                    for a in &mut self.teams[side] {
                        a.add_temp(BuffKind::DmgDown, 0.20 * sc, 2);
                        a.add_temp(BuffKind::DmgUpDebuff, 0.20, 2);
                    }
                }
                TreasureId::XianDengHuFu | TreasureId::BiYueChai | TreasureId::YinHuiBaiYi => {
                    self.um(u).dodge_perm += 0.15;
                }
                TreasureId::ZaShi => {
                    let all = self.allies_by_side(side);
                    let mut dst = [URef { side: 0, idx: 0 }; 2];
                    let cnt = self.rng.sample_copy(all.as_slice(), 2, &mut dst);
                    let add = 0.092 * (1.0 + self.u(u).intel() / 500.0);
                    for i in 0..cnt {
                        self.um(dst[i]).int_dmg_up_perm += add;
                    }
                }
                _ => {}
            }
        }
    }

    pub fn _cast_pursuit_treasure(&mut self, u: URef, t: TreasureId) {
        let es = self.enemies(u);
        if es.is_empty() {
            return;
        }
        match t {
            TreasureId::HengJiangDao => {
                let e = self.rng.choose(es.as_slice());
                let ctrl = self.u(e).is_controlled();
                let r = 0.40 * if ctrl { 3.0 } else { 1.0 };
                self.deal_damage(u, e, r, DmgParams::skill(DmgType::Phys));
                if !self.u(e).is_controlled() && self.rng.random() < 0.70 {
                    self.apply_ctrl(u, e, CtrlType::QieZhan, 1);
                }
            }
            TreasureId::HuTouZhanJinQiang => {
                let add = 0.15 * (1.0 + self.u(u).atk() / 500.0);
                self.um(u).add_temp(BuffKind::PhysCrit, add, 1);
                let e = self.rng.choose(es.as_slice());
                self.deal_damage(u, e, 1.20, DmgParams::skill(DmgType::Phys));
            }
            TreasureId::TieJiSheMao => {
                let e = self.max_by_key(es, |x| x.hp_ratio()).unwrap();
                self.deal_damage(u, e, 0.70, DmgParams::skill(DmgType::Phys));
                if self.u(e).has_dot() {
                    let uatk = self.u(u).atk();
                    self.apply_nonctrl_debuff(
                        u,
                        e,
                        BuffKind::DmgUpDebuff,
                        0.08 * (1.0 + uatk / 450.0),
                        1,
                    );
                } else {
                    self.apply_dot(u, e, DotType::ShangSun, 1);
                }
            }
            TreasureId::YiCongGong => {
                let e = self.rng.choose(es.as_slice());
                self.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.16, 1);
                self.deal_damage(u, e, 0.75, DmgParams::skill(DmgType::Phys));
            }
            TreasureId::DingBeiQiang => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    let mut dp = DmgParams::skill(DmgType::Phys);
                    dp.extra_crit = if self.u(e).has_dot_type(DotType::ShangSun) {
                        0.50
                    } else {
                        0.0
                    };
                    self.deal_damage(u, e, 0.82, dp);
                }
            }
            TreasureId::JieTouDaDao => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    let e = ts.items[0];
                    let bonus = 0.60 * (1.0 - (self.u(u).hp_ratio() - self.u(e).hp_ratio()).abs());
                    let mut dp = DmgParams::skill(DmgType::Phys);
                    dp.extra_dmg_up = bonus;
                    self.deal_damage(u, e, 1.30, dp);
                }
            }
            TreasureId::HuBuGong => {
                let e = self.rng.choose(es.as_slice());
                let top_a = self.max_by_key(es, |x| x.atk());
                self.deal_damage(u, e, 0.892, DmgParams::skill(DmgType::Phys));
                if top_a == Some(e) && self.u(e).alive() {
                    self.deal_damage(u, e, 0.892, DmgParams::skill(DmgType::Phys));
                }
            }
            TreasureId::QuHuCe => {
                let e = self.rng.choose(es.as_slice());
                self.deal_damage(u, e, 0.66, DmgParams::skill(DmgType::Int));
                if self.rng.random() < 0.50 {
                    self.apply_ctrl(u, e, CtrlType::HunLuan, 1);
                }
            }
            TreasureId::KuangGeJi => {
                let al = self.allies(u);
                if let Some(best) = self.max_by_key(al, |x| x.wounded) {
                    if self.u(best).resist_stacks > 0 {
                        self.apply_heal(u, best, 1.80, StatType::Atk, false, 0.0);
                    } else {
                        let bu = self.um(best);
                        bu.resist_stacks += 2;
                        bu.resist_turns = 1;
                    }
                }
            }
            TreasureId::TianXiangShan => {
                self.um(u).add_temp(BuffKind::InnateProb, 0.166, 1);
            }
            TreasureId::BoZhangNu => {
                let e = self.rng.choose(es.as_slice());
                let r = 0.764 * if !self.u(e).has_debuff() { 1.60 } else { 1.0 };
                self.deal_damage(u, e, r, DmgParams::skill(DmgType::Phys));
            }
            TreasureId::RiYueShuangDao => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    let e = ts.items[0];
                    self.deal_damage(u, e, 1.456, DmgParams::skill(DmgType::Phys));
                    if self.u(e).alive() {
                        self.deal_damage(u, e, 1.456, DmgParams::skill(DmgType::Int));
                    }
                }
            }
            TreasureId::GangBian => {
                let hits = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                for _ in 0..hits {
                    let es_now = self.enemies(u);
                    if !es_now.is_empty() {
                        let e = self.rng.choose(es_now.as_slice());
                        self.deal_damage(u, e, 0.468, DmgParams::skill(DmgType::Phys));
                    }
                }
            }
            _ => {}
        }
    }

    pub fn _check_yunqi_bond(&mut self, u: URef) {
        if self.is_bond_member(u, BondId::YunQiLongXiang) {
            let mut partner = None;
            for idx in 0..3 {
                let r = URef { side: u.side, idx };
                if r != u && self.is_bond_member(r, BondId::YunQiLongXiang) && self.u(r).alive() {
                    partner = Some(r);
                    break;
                }
            }
            if let Some(p) = partner {
                if self.rng.random() < 0.40 {
                    self.apply_heal(u, p, 0.36, StatType::Atk, false, 0.0);
                }
            }
        }
    }

    pub fn _on_active_treasure_cast(&mut self, u: URef) {
        if !self.u(u).alive() || self.enemies(u).is_empty() {
            return;
        }
        let hero = self.u(u).hero;
        let sk = self.u(u).sk;
        if hero == HeroId::ZhouYu {
            let es = self.enemies(u);
            let ts = if sk == 2 {
                let mut unburned = Pool::new();
                let mut burned = Pool::new();
                for &e in es.as_slice() {
                    if !self.u(e).has_dot_type(DotType::ZhuoShao) {
                        unburned.push(e);
                    } else {
                        burned.push(e);
                    }
                }
                let mut out = Pool::new();
                let n1 = self.rng.sample_copy(unburned.as_slice(), 2, &mut out.items);
                out.len = n1;
                let need = es.len.min(2).saturating_sub(n1);
                if need > 0 {
                    let n2 = self
                        .rng
                        .sample_copy(burned.as_slice(), need, &mut out.items[n1..]);
                    out.len = n1 + n2;
                }
                out
            } else {
                self.pick_targets(u, es, 2, false)
            };
            for &e in ts.as_slice() {
                let mut dp = DmgParams::innate(DmgType::Int);
                dp.extra_crit = if self.u(e).has_dot() { 0.50 } else { 0.0 };
                self.deal_damage(u, e, 1.46, dp);
                if self.u(e).alive() && sk != 1 && self.rng.random() < 0.50 {
                    self.apply_dot(u, e, DotType::ZhuoShao, if sk == 2 { 2 } else { 1 });
                }
            }
        } else if hero == HeroId::GuanYinPing && self.u(u).gyp_used_turn != self.turn {
            self.um(u).gyp_used_turn = self.turn;
            let es = self.enemies(u);
            let ts = self.pick_targets(u, es, 2, false);
            for &e in ts.as_slice() {
                let mut dp = DmgParams::innate(DmgType::Phys);
                dp.extra_dmg_up = if sk == 1 && self.u(e).has_dot_type(DotType::KuiTao) {
                    0.55
                } else {
                    0.0
                };
                self.deal_damage(u, e, 1.30, dp);
                if self.u(e).has_dot() {
                    self.um(u).gyp_next_prob = 0.15;
                }
            }
        }
    }

    pub fn _do_active_phase(&mut self, u: URef) {
        let mut ap = self.u(u).active_prob_perm
            + self.u(u).get_temp(BuffKind::ActiveProb)
            + self.u(u).yingwu_next_prob
            + self.u(u).gyp_next_prob;
        if self.u(u).lianhuan_turns > 0 && self.u(u).lianhuan_mode == 1 {
            ap -= 0.25;
        }
        {
            let uu = self.um(u);
            uu.yingwu_next_prob = 0.0;
            uu.gyp_next_prob = 0.0;
        }
        let has_taiqing = self.u(u).has_treasure(TreasureId::TaiQingDanJing);
        let has_jinfan = self.u(u).has_treasure(TreasureId::JinFanLing);

        self._try_innate_active(u, ap, has_taiqing);

        let tlen = self.u(u).treasure_len as usize;
        let ts = self.u(u).treasures;
        for slot in 0..tlen {
            let t = ts[slot];
            let tdef = self.data.treasure(t);
            if tdef.ttype != TreasureType::Active {
                continue;
            }
            let needs_prep = has_jinfan
                || matches!(
                    t,
                    TreasureId::QingLongYanYueDao
                        | TreasureId::HuangJinShuaiJia
                        | TreasureId::QiMuShuZhi
                        | TreasureId::YangYouJiGong
                        | TreasureId::MaFeiSan
                        | TreasureId::ZhanGuoCe
                );
            if self.u(u).prep_t[slot] > 0 {
                self.um(u).prep_t[slot] -= 1;
                if self.u(u).prep_t[slot] <= 0 {
                    self._exec_active_treasure(u, t, has_jinfan);
                    self._on_active_treasure_cast(u);
                    self._on_prep_released(u, has_taiqing);
                }
                continue;
            }
            let prob =
                tdef.prob + ap + if needs_prep && has_taiqing { 0.10 } else { 0.0 };
            if self.rng.random() < prob.clamp(0.05, 0.98) {
                if needs_prep {
                    self.um(u).prep_t[slot] = 1;
                } else {
                    self._exec_active_treasure(u, t, false);
                    self._on_active_treasure_cast(u);
                }
            }
        }
    }

    pub fn _on_prep_released(&mut self, u: URef, has_taiqing: bool) {
        if has_taiqing {
            let al = self.allies(u);
            if let Some(w) = self.max_by_key(al, |x| x.wounded) {
                self.apply_heal(u, w, 1.60, StatType::Int, false, 0.0);
            }
        }
        if self.u(u).has_treasure(TreasureId::YingWuZhanPao) {
            let uu = self.um(u);
            uu.resist_stacks += 2;
            uu.resist_turns = uu.resist_turns.max(1);
            uu.yingwu_next_prob = 0.12;
        }
    }

    pub fn _try_innate_active(&mut self, u: URef, ap: f64, has_taiqing: bool) {
        if self.u(u).prep_innate > 0 {
            self.um(u).prep_innate -= 1;
            if self.u(u).prep_innate <= 0 {
                self._cast_innate_active(u);
                self._on_prep_released(u, has_taiqing);
            }
            return;
        }
        let hero = self.u(u).hero;
        let sk = self.u(u).sk;
        let cfg = match hero {
            HeroId::GuoJia => Some((0.55, false)),
            HeroId::XunYu => Some((0.50, false)),
            HeroId::YuJin => Some((0.40, false)),
            HeroId::XuHuang => Some((0.50, false)),
            HeroId::XuChu => Some((0.60, false)),
            HeroId::CaoZhang => Some((0.50, false)),
            HeroId::CaoHong => Some((0.50, true)),
            HeroId::NiuJin => Some((0.50, false)),
            HeroId::ChenQun => Some((0.50, false)),
            HeroId::GuanYu => Some((0.50, true)),
            HeroId::GuanPing => Some((0.55, false)),
            HeroId::PangTong => Some((0.60, sk == 2)),
            HeroId::ZhangFei => Some((0.60, false)),
            HeroId::FaZheng => Some((0.60, true)),
            HeroId::ZhaoYun => Some((0.50, false)),
            HeroId::MaDai => Some((0.50, false)),
            HeroId::ZhangBaoShu => Some((0.55, false)),
            HeroId::MaLiang => Some((0.50, false)),
            HeroId::MaSu => Some((0.60, false)),
            HeroId::SunQuan => Some((0.50, false)),
            HeroId::GanNing => Some((0.50, false)),
            HeroId::LuSu => Some((0.50, false)),
            HeroId::HuangGai => Some((0.50, false)),
            HeroId::LingCao => Some((0.60, false)),
            HeroId::XiaoQiao => Some((0.50, sk != 1)),
            HeroId::ZhangZhao => Some((0.50, false)),
            HeroId::HanDang => Some((0.50, false)),
            HeroId::PanZhang => Some((0.50, false)),
            HeroId::ZhuGeJin => Some((0.40, false)),
            HeroId::ZhangJiao => Some((0.60, false)),
            HeroId::ZhangLiang => Some((0.50, false)),
            HeroId::LiRu => Some((0.60, false)),
            HeroId::CaiYan => Some((0.50, false)),
            HeroId::YanLiang => Some((0.50, false)),
            HeroId::ShenPei => Some((0.60, false)),
            HeroId::ZhangYan => Some((0.50, false)),
            HeroId::HuCheEr => Some((0.50, false)),
            _ => None,
        };
        let Some((base_p, needs_prep)) = cfg else {
            return;
        };
        let mut prob = base_p
            + ap
            + self.u(u).innate_prob_perm
            + self.u(u).get_temp(BuffKind::InnateProb)
            + if needs_prep && has_taiqing { 0.10 } else { 0.0 };
        if hero == HeroId::XiaoQiao && sk == 2 {
            prob += 0.05 * (1.0 + self.u(u).intel() / 300.0);
        }
        if self.rng.random() < prob.clamp(0.05, 0.98) {
            if needs_prep {
                self.um(u).prep_innate = 1;
            } else {
                self._cast_innate_active(u);
            }
        }
    }

    pub fn _cast_innate_active(&mut self, u: URef) {
        let es = self.enemies(u);
        let al = self.allies(u);
        if es.is_empty() || al.is_empty() {
            return;
        }
        let hero = self.u(u).hero;
        let sk = self.u(u).sk;
        match hero {
            HeroId::GuanYu => {
                self.um(u).wusheng_turns = 2;
                for &e in es.as_slice() {
                    self.deal_damage(u, e, 3.20, DmgParams::innate(DmgType::Phys));
                }
            }
            HeroId::ZhaoYun => {
                for _ in 0..7 {
                    let es_now = self.enemies(u);
                    if es_now.is_empty() {
                        break;
                    }
                    let e = self.rng.choose(es_now.as_slice());
                    self.um(u).yunlong_stacks = (self.u(u).yunlong_stacks + 1).min(12);
                    self.deal_damage(u, e, 0.35, DmgParams::innate(DmgType::Phys));
                }
                self._check_yunqi_bond(u);
            }
            HeroId::ZhangFei => {
                if sk == 2 {
                    let ts = self.pick_targets(u, es, 1, true);
                    if !ts.is_empty() {
                        let t = ts.items[0];
                        let mut dp = DmgParams::innate(DmgType::Phys);
                        dp.armor_pierce = 0.60;
                        self.deal_damage(u, t, 4.55, dp);
                        if self.u(t).alive() {
                            self.apply_dot(u, t, DotType::KuiTao, 1);
                        }
                    }
                } else {
                    for &e in es.as_slice() {
                        let had = self.u(e).has_dot();
                        self.deal_damage(u, e, 0.65, DmgParams::innate(DmgType::Phys));
                        if self.u(e).alive() {
                            self.apply_dot(u, e, DotType::KuiTao, 1);
                            if had {
                                let eu = self.um(e);
                                eu.add_temp(BuffKind::AtkPctDebuff, 0.22, 1);
                                eu.add_temp(BuffKind::IntPctDebuff, 0.22, 1);
                            }
                        }
                    }
                }
            }
            HeroId::XunYu => {
                for &a in al.as_slice() {
                    self.apply_heal(u, a, 1.70, StatType::Int, false, 0.0);
                    {
                        let au = self.um(a);
                        au.keji_turns = au.keji_turns.max(1);
                        au.tenacity_turns = au.tenacity_turns.max(1);
                    }
                    self.notify_buff_gained(a);
                }
            }
            HeroId::GuoJia => {
                for &e in es.as_slice() {
                    let p = if self.u(e).has_debuff() { 0.65 } else { 0.40 };
                    self.deal_damage(u, e, 0.55, DmgParams::innate(DmgType::Int));
                    if self.u(e).alive() && self.rng.random() < p {
                        self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                        self.apply_ctrl(u, e, CtrlType::QieZhan, 1);
                    }
                }
            }
            HeroId::PangTong => {
                let mode = if sk == 1 { 1 } else { 0 };
                let deb = 0.18 * (1.0 + self.u(u).intel() / 500.0);
                for &e in es.as_slice() {
                    {
                        let eu = self.um(e);
                        eu.lianhuan_turns = 1;
                        eu.lianhuan_mode = mode;
                    }
                    self.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, deb, 1);
                    if sk == 2 {
                        self.deal_damage(u, e, 2.40, DmgParams::innate(DmgType::Int));
                    }
                }
            }
            HeroId::FaZheng => {
                let mut backs = Pool::new();
                let mut others = Pool::new();
                for &a in al.as_slice() {
                    if a != u {
                        others.push(a);
                        if self.u(a).pos == Pos::Back {
                            backs.push(a);
                        }
                    }
                }
                let pool = if backs.is_empty() { others } else { backs };
                if !pool.is_empty() {
                    let partner = if sk == 1 {
                        self.max_by_key(pool, |x| x.atk()).unwrap()
                    } else {
                        self.rng.choose(pool.as_slice())
                    };
                    {
                        let pu = self.um(partner);
                        pu.xiuzheng_turns = 2;
                        pu.xiuzheng_nuke_src = u.idx as i8;
                    }
                    self.notify_buff_gained(partner);
                }
                self.um(u).xiuzheng_turns = 2;
                self.notify_buff_gained(u);
            }
            HeroId::SunQuan => {
                let sc = 1.0 + self.u(u).highest_stat() / 450.0;
                for &a in al.as_slice() {
                    {
                        let au = self.um(a);
                        au.resist_stacks += 2;
                        au.resist_turns = au.resist_turns.max(1);
                    }
                    let ai = self.u(a).intel();
                    let aa = self.u(a).atk();
                    let ad = self.u(a).defense();
                    if ai >= aa && ai >= ad {
                        self.um(a).add_temp(BuffKind::ActiveProb, 0.05 * sc, 1);
                    } else if aa >= ad {
                        self.um(a).add_temp(BuffKind::Combo, 0.15 * sc, 1);
                    } else {
                        self.apply_heal(u, u, 0.85, StatType::Highest, false, 0.0);
                    }
                    self.notify_buff_gained(a);
                }
            }
            HeroId::GanNing => {
                self.um(u).ganning_ruiqi = (self.u(u).ganning_ruiqi + 3).min(6);
                for _ in 0..3 {
                    let es_now = self.enemies(u);
                    if es_now.is_empty() {
                        break;
                    }
                    let ts = self.pick_targets(u, es_now, 1, true);
                    if !ts.is_empty() {
                        self.deal_damage(u, ts.items[0], 1.70, DmgParams::innate(DmgType::Phys));
                    }
                }
            }
            HeroId::LuSu => {
                let mut others = Pool::new();
                for &a in al.as_slice() {
                    if a != u {
                        others.push(a);
                    }
                }
                if !others.is_empty() {
                    let t_a = self.max_by_key(others, |x| x.atk()).unwrap();
                    let t_i = self.max_by_key(others, |x| x.intel()).unwrap();
                    let t_d = self.max_by_key(others, |x| x.defense()).unwrap();
                    let ua = self.u(u).atk() * 0.27;
                    let ui = self.u(u).intel() * 0.27;
                    let ud = self.u(u).defense() * 0.27;
                    self.um(t_a).add_temp(BuffKind::AtkFlat, ua, 2);
                    self.um(t_i).add_temp(BuffKind::IntFlat, ui, 2);
                    self.um(t_d).add_temp(BuffKind::DefFlat, ud, 2);
                    let mut seen_mask = 0u8;
                    for tx in [t_a, t_i, t_d] {
                        if (seen_mask & (1u8 << tx.idx)) == 0 {
                            seen_mask |= 1u8 << tx.idx;
                            {
                                let tu = self.um(tx);
                                tu.lusu_buff_turns = 2;
                                tu.lusu_src_idx = u.idx as i8;
                            }
                            self.notify_buff_gained(tx);
                        }
                    }
                }
            }
            HeroId::HuangGai => {
                let deb = 0.076 * (1.0 + self.u(u).defense() / 500.0);
                for &e in es.as_slice() {
                    self.apply_nonctrl_debuff(u, e, BuffKind::DmgUpDebuff, deb, 2);
                    if !self.u(e).has_dot_type(DotType::ZhuoShao) {
                        self.apply_dot(u, e, DotType::ZhuoShao, 2);
                    }
                    if self.u(u).hp_ratio() < 0.50 {
                        let dur = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                        self.apply_ctrl(u, e, CtrlType::HunLuan, dur);
                    }
                }
            }
            HeroId::ZhangJiao => {
                for &e in es.as_slice() {
                    let had = self.u(e).has_dot_type(DotType::YaoShu);
                    self.deal_damage(u, e, 0.88, DmgParams::innate(DmgType::Int));
                    if self.u(e).alive() {
                        if had {
                            let g_rate = 1.20 * if sk == 1 { 1.80 } else { 1.0 };
                            self.deal_damage(u, e, g_rate, DmgParams::innate(DmgType::Int));
                        } else if sk != 1 && self.rng.random() < 0.65 {
                            self.apply_dot(u, e, DotType::YaoShu, 2);
                        }
                    }
                }
            }
            HeroId::ZhangLiang => {
                self.um(u).wuxie_turns = self.u(u).wuxie_turns.max(1);
                let cnt = es
                    .as_slice()
                    .iter()
                    .filter(|&&e| self.u(e).has_dot_type(DotType::YaoShu))
                    .count()
                    .max(1);
                self.apply_heal(u, u, 1.00 * (cnt as f64), StatType::Def, false, 0.0);
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
                    let eu = self.um(e);
                    eu.add_temp(BuffKind::AtkPctDebuff, 0.15, 1);
                    eu.add_temp(BuffKind::IntPctDebuff, 0.15, 1);
                }
            }
            HeroId::YanLiang => {
                for &e in es.as_slice() {
                    let had = self.u(e).has_dot();
                    self.deal_damage(u, e, 0.75, DmgParams::innate(DmgType::Phys));
                    if self.u(e).alive() {
                        if self.rng.random() < 0.65 {
                            self.apply_dot(u, e, DotType::ShangSun, 2);
                        }
                        if had {
                            self.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.15, 1);
                        }
                    }
                }
            }
            HeroId::LiRu => {
                if let Some(w) = self.max_by_key(al, |x| x.wounded) {
                    self.apply_heal(u, w, 2.00, StatType::Int, false, 0.0);
                }
                for &e in es.as_slice() {
                    self.apply_dot(u, e, DotType::ZhongDu, 2);
                }
            }
            HeroId::CaiYan => {
                let dur = if sk == 1 { 2 } else { 1 };
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.deal_damage(u, e, 1.50, DmgParams::innate(DmgType::Int));
                    if self.u(e).alive() {
                        let k = if self.u(e).atk() >= self.u(e).intel() {
                            BuffKind::AtkDebuff
                        } else {
                            BuffKind::IntDebuff
                        };
                        self.apply_nonctrl_debuff(u, e, k, 100.0, dur);
                    }
                }
            }
            HeroId::YuJin => {
                self.um(u).add_temp(BuffKind::DmgDown, 0.25, 1);
                for &e in es.as_slice() {
                    self.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
                }
                self.apply_heal(u, u, 2.30, StatType::Def, false, 0.0);
            }
            HeroId::XuHuang => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    let e = ts.items[0];
                    let ctrl = self.u(e).is_controlled();
                    self.deal_damage(u, e, 2.75, DmgParams::innate(DmgType::Phys));
                    if ctrl {
                        let es2 = self.enemies(u);
                        for &o in es2.as_slice() {
                            if o != e {
                                self.deal_damage(
                                    u,
                                    o,
                                    2.75 * 0.70,
                                    DmgParams::innate(DmgType::Phys),
                                );
                            }
                        }
                    }
                }
            }
            HeroId::XuChu => {
                {
                    let uu = self.um(u);
                    uu.add_temp(BuffKind::DefPctDebuff, 0.20, 2);
                    uu.add_temp(BuffKind::AtkFlat, 45.0, 2);
                    uu.add_temp(BuffKind::PhysCrit, 0.55, 2);
                }
                self.notify_buff_gained(u);
            }
            HeroId::MaDai => {
                for &a in al.as_slice() {
                    {
                        let au = self.um(a);
                        au.add_temp(BuffKind::Combo, 0.35, 1);
                        au.resist_stacks += 2;
                        au.resist_turns = au.resist_turns.max(1);
                    }
                    self.notify_buff_gained(a);
                }
            }
            HeroId::GuanPing => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    let had = self.u(e).has_debuff();
                    self.deal_damage(u, e, 1.90, DmgParams::innate(DmgType::Phys));
                    if self.u(e).alive() {
                        self.apply_nonctrl_debuff(u, e, BuffKind::AtkDebuff, 84.0, 1);
                        if had {
                            self.apply_dot(u, e, DotType::KuiTao, 1);
                        }
                    }
                }
            }
            HeroId::LingCao => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.deal_damage(u, e, 0.94, DmgParams::innate(DmgType::Phys));
                    if self.u(e).alive() {
                        self.deal_damage(u, e, 0.94, DmgParams::innate(DmgType::Int));
                    }
                    if self.u(e).alive()
                        && (self.u(u).atk() > self.u(e).atk()
                            || self.u(u).intel() > self.u(e).intel())
                    {
                        let dt = if self.u(u).atk() >= self.u(u).intel() {
                            DmgType::Phys
                        } else {
                            DmgType::Int
                        };
                        self.deal_damage(u, e, 0.94, DmgParams::innate(dt));
                    }
                }
            }
            HeroId::XiaoQiao => {
                let dur = if sk == 2 { 2 } else { 1 };
                let ts = self.pick_targets(u, es, 2, false);
                let u_int = self.u(u).intel();
                for &e in ts.as_slice() {
                    let ctrl = self.u(e).is_controlled();
                    if sk != 1 {
                        self.deal_damage(u, e, 3.00, DmgParams::innate(DmgType::Int));
                    }
                    if self.u(e).alive() {
                        self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                        if ctrl {
                            self.apply_nonctrl_debuff(
                                u,
                                e,
                                BuffKind::DmgDownDebuff,
                                0.27 * (1.0 + u_int / 500.0),
                                dur,
                            );
                        }
                    }
                }
            }
            HeroId::ZhangZhao => {
                let a = self.rng.choose(al.as_slice());
                let val = 50.0 * (1.0 + self.u(u).intel() / 500.0);
                let aa = self.u(a).atk();
                let ai = self.u(a).intel();
                let ad = self.u(a).defense();
                {
                    let au = self.um(a);
                    if aa >= ai && aa >= ad {
                        au.add_temp(BuffKind::AtkFlat, val, 2);
                    } else if ai >= ad {
                        au.add_temp(BuffKind::IntFlat, val, 2);
                    } else {
                        au.add_temp(BuffKind::DefFlat, val, 2);
                    }
                    au.add_temp(BuffKind::DmgDown, 0.12, 2);
                }
                self.notify_buff_gained(a);
            }
            HeroId::CaoHong => {
                let uu = self.um(u);
                uu.add_temp(BuffKind::AidChance, 0.65, 2);
                uu.shield += uu.max_hp * 0.80;
                uu.shield_turns = uu.shield_turns.max(2);
            }
            HeroId::HanDang => {
                self.um(u).add_temp(BuffKind::PhysCrit, 0.25, 2);
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    self.deal_damage(u, ts.items[0], 2.80, DmgParams::innate(DmgType::Phys));
                }
            }
            HeroId::ZhangBaoShu => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    let had = self.u(e).has_dot();
                    self.deal_damage(u, e, 0.90, DmgParams::innate(DmgType::Phys));
                    if self.u(e).alive() {
                        self.apply_dot(u, e, DotType::KuiTao, 1);
                        if had {
                            self.um(e).add_temp(BuffKind::AtkDebuff, 40.0, 1);
                        }
                    }
                }
            }
            HeroId::CaoZhang => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.deal_damage(u, e, 0.90, DmgParams::innate(DmgType::Phys));
                    if self.u(e).alive() && self.rng.random() < 0.65 {
                        self.apply_ctrl(u, e, CtrlType::QieZhan, 1);
                    }
                }
            }
            HeroId::NiuJin => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    self.deal_damage(u, ts.items[0], 2.75, DmgParams::innate(DmgType::Phys));
                }
            }
            HeroId::ChenQun => {
                let mut dst = [URef { side: 0, idx: 0 }; 2];
                let cnt = self.rng.sample_copy(al.as_slice(), 2, &mut dst);
                for i in 0..cnt {
                    self.apply_heal(u, dst[i], 0.60, StatType::Int, false, 0.0);
                    let au = self.um(dst[i]);
                    au.resist_stacks += 1;
                    au.resist_turns = 1;
                }
            }
            HeroId::MaLiang => {
                let e = self.rng.choose(es.as_slice());
                let deb = 0.12 * (1.0 + self.u(u).intel() / 500.0);
                self.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, deb, 2);
                self.deal_damage(u, e, 1.30, DmgParams::innate(DmgType::Int));
            }
            HeroId::MaSu => {
                let mut dst = [URef { side: 0, idx: 0 }; 2];
                let cnt = self.rng.sample_copy(al.as_slice(), 2, &mut dst);
                for i in 0..cnt {
                    self.apply_heal(u, dst[i], 0.80, StatType::Int, false, 0.0);
                    if self.rng.random() < 0.50 {
                        self.um(dst[i]).cleanse(1, false);
                    }
                }
            }
            HeroId::ShenPei => {
                let dr = 0.30 * (1.0 + self.u(u).defense() / 500.0);
                self.um(u).add_temp(BuffKind::PhysDmgDown, dr, 1);
                let ur = self.u(u).hp_ratio();
                let cnt = es
                    .as_slice()
                    .iter()
                    .filter(|&&e| self.u(e).hp_ratio() > ur)
                    .count();
                if cnt > 0 {
                    self.um(u)
                        .add_temp(BuffKind::AidChance, 0.20 * (cnt as f64), 1);
                }
            }
            HeroId::ZhangYan => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    let r = if self.u(e).is_controlled() || self.u(e).has_dot_type(DotType::YaoShu)
                    {
                        1.50
                    } else {
                        1.00
                    };
                    self.deal_damage(u, e, r, DmgParams::innate(DmgType::Phys));
                }
            }
            HeroId::PanZhang => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    let e = ts.items[0];
                    {
                        let eu = self.um(e);
                        eu.add_temp(BuffKind::AtkPctDebuff, 0.116, 1);
                        eu.add_temp(BuffKind::DefPctDebuff, 0.116, 1);
                    }
                    let r = 0.84 * (1.0 + self.u(u).defense() / 500.0);
                    self.deal_damage(u, e, r, DmgParams::innate(DmgType::Phys));
                }
            }
            HeroId::ZhuGeJin => {
                if let Some(t) = self.max_by_key(al, |x| x.wounded) {
                    self.um(t).add_temp(BuffKind::DmgDown, 0.12, 2);
                }
            }
            HeroId::HuCheEr => {
                let e = self.rng.choose(es.as_slice());
                let v = 16.6 * (1.0 + self.u(u).atk() / 400.0);
                {
                    let eu = self.um(e);
                    eu.add_temp(BuffKind::AtkDebuff, v, 2);
                    eu.add_temp(BuffKind::IntDebuff, v, 2);
                }
                if let Some(ta) = self.max_by_key(al, |x| x.atk()) {
                    self.um(ta).add_temp(BuffKind::AtkFlat, v, 2);
                }
                if let Some(ti) = self.max_by_key(al, |x| x.intel()) {
                    self.um(ti).add_temp(BuffKind::IntFlat, v, 2);
                }
            }
            _ => {}
        }
    }

    #[inline]
    fn phys_hit_t(
        &mut self,
        u: URef,
        tgt: URef,
        rate: f64,
        extra_dmg_up: f64,
        gj_bonus: f64,
        from_jinfan: bool,
    ) -> f64 {
        let mut dp = DmgParams::skill(DmgType::Phys);
        dp.extra_dmg_up = extra_dmg_up + gj_bonus + if from_jinfan { 0.36 } else { 0.0 };
        let d = self.deal_damage(u, tgt, rate, dp);
        if from_jinfan && d > 0.0 {
            let es_now = self.enemies(u);
            for &o in es_now.as_slice() {
                if o != tgt {
                    let mut sp = DmgParams::skill(DmgType::Phys);
                    sp.extra_dmg_up = gj_bonus;
                    self.deal_damage(u, o, rate * 0.36, sp);
                }
            }
        }
        d
    }

    #[inline]
    fn int_hit_t(
        &mut self,
        u: URef,
        tgt: URef,
        rate: f64,
        extra_dmg_up: f64,
        gj_bonus: f64,
    ) -> f64 {
        let mut dp = DmgParams::skill(DmgType::Int);
        dp.extra_dmg_up = extra_dmg_up + gj_bonus;
        self.deal_damage(u, tgt, rate, dp)
    }

    pub fn _exec_active_treasure(&mut self, u: URef, t: TreasureId, from_jinfan: bool) {
        let es = self.enemies(u);
        let al = self.allies(u);
        if es.is_empty() || al.is_empty() {
            return;
        }
        let gj_bonus = if self.u(u).hero == HeroId::GuoJia && self.u(u).sk == 2 {
            0.33
        } else {
            0.0
        };

        match t {
            TreasureId::QingLongYanYueDao => {
                for &e in es.as_slice() {
                    let already = self.u(e).has_dot_type(DotType::KuiTao);
                    self.apply_dot(u, e, DotType::KuiTao, 2);
                    self.phys_hit_t(u, e, 1.36, 0.0, gj_bonus, from_jinfan);
                    if already && self.u(e).alive() {
                        self.phys_hit_t(u, e, 1.00, 0.0, gj_bonus, from_jinfan);
                    }
                }
            }
            TreasureId::FangTianHuaJi => {
                for _ in 0..3 {
                    let es_now = self.enemies(u);
                    if !es_now.is_empty() {
                        let e = self.rng.choose(es_now.as_slice());
                        self.phys_hit_t(u, e, 0.50, 0.0, gj_bonus, from_jinfan);
                    }
                }
                let es2 = self.enemies(u);
                for &e in es2.as_slice() {
                    if self.u(e).atk() < self.u(u).atk() {
                        self.phys_hit_t(u, e, 0.50, 0.0, gj_bonus, from_jinfan);
                    }
                }
            }
            TreasureId::ZhangBaSheMao => {
                let uatk = self.u(u).atk();
                for &e in es.as_slice() {
                    self.phys_hit_t(u, e, 0.584, 0.0, gj_bonus, from_jinfan);
                    if self.u(e).alive() && self.u(e).has_dot_type(DotType::KuiTao) {
                        self.apply_nonctrl_debuff(
                            u,
                            e,
                            BuffKind::DmgUpDebuff,
                            0.106 * (1.0 + uatk / 450.0),
                            1,
                        );
                    }
                }
            }
            TreasureId::XuanHuaFu => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    let e = ts.items[0];
                    self.phys_hit_t(u, e, 2.00, 0.0, gj_bonus, from_jinfan);
                    if self.u(e).alive() {
                        if self.u(e).has_dot() {
                            self.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.20, 2);
                        } else {
                            self.apply_dot(u, e, DotType::ShangSun, 2);
                        }
                    }
                }
            }
            TreasureId::BiJiaoChangDao => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.phys_hit_t(u, e, 0.70, 0.0, gj_bonus, from_jinfan);
                    if self.u(e).alive() {
                        if self.u(e).has_dot_type(DotType::KuiTao) {
                            let old_t = self.u(e).dots[DotType::KuiTao as usize].turns;
                            self.um(e)
                                .set_dot(DotType::KuiTao, old_t + 1, u.side as u8, u.idx as u8);
                        } else {
                            self.apply_dot(u, e, DotType::KuiTao, 1);
                        }
                    }
                }
            }
            TreasureId::HongYuanGong => {
                let (t1, t2) = if self.u(u).has_ctrl(CtrlType::HunLuan) {
                    let ts_hy = self.pick_targets(u, es, 2, false);
                    (
                        if ts_hy.len >= 1 { Some(ts_hy.items[0]) } else { None },
                        if ts_hy.len >= 2 { Some(ts_hy.items[1]) } else { None },
                    )
                } else {
                    let mut ef = Pool::new();
                    let mut eb = Pool::new();
                    for &e in es.as_slice() {
                        if self.u(e).pos == Pos::Front {
                            ef.push(e);
                        } else {
                            eb.push(e);
                        }
                    }
                    let x1 = self.rng.choose(if ef.is_empty() { es.as_slice() } else { ef.as_slice() });
                    let x2 = self.rng.choose(if eb.is_empty() { es.as_slice() } else { eb.as_slice() });
                    (Some(x1), Some(x2))
                };
                if let Some(x1) = t1 {
                    self.phys_hit_t(u, x1, 0.90, 0.0, gj_bonus, from_jinfan);
                }
                if let Some(x2) = t2 {
                    if self.u(x2).alive() {
                        self.phys_hit_t(u, x2, 0.90, 0.0, gj_bonus, from_jinfan);
                    }
                }
                let ug = self.u(u).gender;
                let diff_g = t1.map_or(false, |x| self.u(x).gender != ug)
                    || t2.map_or(false, |x| self.u(x).gender != ug);
                if diff_g {
                    self.um(u).add_temp(BuffKind::Combo, 0.60, 1);
                    self.notify_buff_gained(u);
                }
            }
            TreasureId::LongDanQiang => {
                let sc = 1.0 + (self.u(u).atk() + self.u(u).intel() + self.u(u).defense()) / 1200.0;
                self.um(u).add_temp(BuffKind::LifestealPhys, 0.15 * sc, 2);
                self.notify_buff_gained(u);
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.phys_hit_t(u, e, 1.10, 0.0, gj_bonus, from_jinfan);
                }
            }
            TreasureId::YangYouJiGong => {
                if self.u(u).yangyouji_stacks < 3 {
                    let uu = self.um(u);
                    uu.yangyouji_stacks += 1;
                    uu.phys_crit_perm += 0.15;
                }
                if let Some(low_a) = self.min_by_key(es, |x| x.atk()) {
                    self.phys_hit_t(u, low_a, 2.00, 0.0, gj_bonus, from_jinfan);
                }
                let es2 = self.enemies(u);
                if let Some(low_h) = self.min_by_key(es2, |x| x.hp) {
                    self.phys_hit_t(u, low_h, 2.00, 0.0, gj_bonus, from_jinfan);
                }
            }
            TreasureId::HuoYunDao => {
                let e = self.rng.choose(es.as_slice());
                let dcnt = self.u(u).dot_count as usize;
                let mut snap = [(0u8, 0i8, 0u8, 0u8); DotType::COUNT];
                for i in 0..dcnt {
                    let di = self.u(u).dot_order[i];
                    let sl = self.u(u).dots[di as usize];
                    snap[i] = (di, sl.turns, sl.src_side, sl.src_idx);
                }
                self.um(u).clear_dots();
                for i in 0..dcnt {
                    let (di, turns, ss, si) = snap[i];
                    self.um(e).set_dot(DotType::ALL[di as usize], turns, ss, si);
                }
                self.phys_hit_t(u, e, 2.20, 0.0, gj_bonus, from_jinfan);
            }
            TreasureId::ZhenQiJi => {
                if let Some(e) = self.min_by_key(es, |x| x.hp_ratio()) {
                    self.apply_nonctrl_debuff(u, e, BuffKind::DefDebuff, 42.4, 2);
                    self.phys_hit_t(u, e, 2.438, 0.0, gj_bonus, from_jinfan);
                }
            }
            TreasureId::BaWangQiang => {
                let mut fs = Pool::new();
                for &e in es.as_slice() {
                    if self.u(e).pos == Pos::Front {
                        fs.push(e);
                    }
                }
                let pool = if fs.is_empty() { es } else { fs };
                let bonus = if pool.len == 1 { 1.00 } else { 0.0 };
                for &e in pool.as_slice() {
                    self.phys_hit_t(u, e, 1.40, bonus, gj_bonus, from_jinfan);
                    self.apply_dot(u, e, DotType::ShangSun, 1);
                }
            }
            TreasureId::SaLianHuanDao => {
                let ts = self.pick_targets(u, es, 1, true);
                if !ts.is_empty() {
                    self.phys_hit_t(u, ts.items[0], 1.792, 0.0, gj_bonus, from_jinfan);
                }
                self.um(u).add_temp(BuffKind::Combo, 0.392, 1);
                self.notify_buff_gained(u);
            }
            TreasureId::ShuangTouMao => {
                self.um(u).add_temp(BuffKind::AtkFlat, 22.2, 1);
                for &e in es.as_slice() {
                    if self.u(e).has_dot() {
                        self.phys_hit_t(u, e, 1.108, 0.0, gj_bonus, from_jinfan);
                    }
                }
            }
            TreasureId::BaoDiaoGong => {
                let mut fs = Pool::new();
                for &e in es.as_slice() {
                    if self.u(e).pos == Pos::Front {
                        fs.push(e);
                    }
                }
                let pool = if fs.is_empty() { es } else { fs };
                for &e in pool.as_slice() {
                    self.phys_hit_t(u, e, 1.68, 0.0, gj_bonus, from_jinfan);
                }
            }
            TreasureId::XiuJian => {
                let e = self.rng.choose(es.as_slice());
                self.phys_hit_t(u, e, 0.606, 0.0, gj_bonus, from_jinfan);
                self.apply_ctrl(u, e, CtrlType::QieZhan, 1);
            }
            TreasureId::TanMuGong => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.phys_hit_t(u, e, 1.034, 0.0, gj_bonus, from_jinfan);
                }
            }
            TreasureId::MeiJianDao => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.phys_hit_t(u, e, 0.443, 0.0, gj_bonus, from_jinfan);
                    self.apply_dot(u, e, DotType::ShangSun, 1);
                }
            }
            TreasureId::TieTaiGong => {
                self.um(u).add_temp(BuffKind::PhysDmgUp, 0.1484, 1);
                let e = self.rng.choose(es.as_slice());
                self.phys_hit_t(u, e, 0.922, 0.0, gj_bonus, from_jinfan);
            }
            TreasureId::KongQueYuShan => {
                let ts = self.pick_targets(u, es, 2, false);
                let is_zb = self.u(u).hero == HeroId::ZhangBaoQun;
                for &e in ts.as_slice() {
                    {
                        let eu = self.um(e);
                        eu.kongque_debuff = (eu.kongque_debuff + 1).min(3);
                        if is_zb {
                            eu.yaoshi_turns = eu.yaoshi_turns.max(2);
                        }
                    }
                    self._on_debuff_applied(u, e, false);
                    self.int_hit_t(u, e, 0.954, 0.0, gj_bonus);
                }
            }
            TreasureId::YuBei => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    let ctrl = self.u(e).is_controlled();
                    self.int_hit_t(
                        u,
                        e,
                        0.70 * if ctrl { 2.40 } else { 1.0 },
                        0.0,
                        gj_bonus,
                    );
                    if !ctrl && self.u(e).alive() && self.rng.random() < 0.70 {
                        self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                    }
                }
            }
            TreasureId::HanXinJian => {
                for &e in es.as_slice() {
                    let bonus = if self.u(e).has_dot_type(DotType::ZhuoShao)
                        || self.u(e).has_dot_type(DotType::ZhongDu)
                    {
                        0.60
                    } else {
                        0.0
                    };
                    self.int_hit_t(u, e, 0.70, bonus, gj_bonus);
                }
            }
            TreasureId::YeYanLing => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.int_hit_t(u, e, 1.20, 0.0, gj_bonus);
                }
                if let Some(w) = self.max_by_key(al, |x| x.wounded) {
                    self.apply_heal(u, w, 1.50, StatType::Int, false, 0.0);
                }
            }
            TreasureId::HongHuYuShan => {
                self.um(u).add_temp(BuffKind::IntPct, 0.08, 2);
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    self.int_hit_t(u, e, 1.40, 0.0, gj_bonus);
                }
            }
            TreasureId::ShuangRenKuangJian => {
                for &e in es.as_slice() {
                    self.phys_hit_t(u, e, 0.60, 0.0, gj_bonus, from_jinfan);
                    if self.u(e).alive() {
                        self.int_hit_t(u, e, 0.60, 0.0, gj_bonus);
                    }
                }
            }
            TreasureId::ShuFaJiuShi => {
                for &e in es.as_slice() {
                    self.int_hit_t(u, e, 0.784, 0.0, gj_bonus);
                    if self.u(e).alive() && self.rng.random() < 0.40 {
                        self.apply_nonctrl_debuff(u, e, BuffKind::HealInDebuff, 0.28, 1);
                    }
                }
            }
            TreasureId::ZuoShiChunQiu => {
                let ts = self.pick_targets(u, es, 2, false);
                let u_int = self.u(u).intel();
                for &e in ts.as_slice() {
                    self.apply_nonctrl_debuff(
                        u,
                        e,
                        BuffKind::DmgDownDebuff,
                        0.0896 * (1.0 + u_int / 500.0),
                        1,
                    );
                    self.int_hit_t(u, e, 0.56, 0.0, gj_bonus);
                }
            }
            TreasureId::ZhanGuoCe => {
                self.um(u).add_temp(BuffKind::SpdFlat, 13.4, 2);
                for &e in es.as_slice() {
                    if self.u(e).is_controlled() {
                        self.int_hit_t(u, e, 3.35, 0.0, gj_bonus);
                    }
                }
            }
            TreasureId::XuanBaiQiZi => {
                if self.rng.random() < 0.50 {
                    let ts = self.pick_targets(u, es, 2, false);
                    for &e in ts.as_slice() {
                        self.int_hit_t(u, e, 1.33, 0.0, gj_bonus);
                    }
                } else {
                    let mut dst = [URef { side: 0, idx: 0 }; 2];
                    let cnt = self.rng.sample_copy(al.as_slice(), 2, &mut dst);
                    for i in 0..cnt {
                        self.apply_heal(u, dst[i], 1.662, StatType::Int, false, 0.0);
                    }
                }
            }
            TreasureId::ShangShu => {
                let ts = self.pick_targets(u, es, 2, false);
                let u_int = self.u(u).intel();
                for &e in ts.as_slice() {
                    self.int_hit_t(u, e, 0.598, 0.0, gj_bonus);
                    self.apply_nonctrl_debuff(
                        u,
                        e,
                        BuffKind::IntDmgUpDebuff,
                        0.1236 * (1.0 + u_int / 500.0),
                        1,
                    );
                }
            }
            TreasureId::BaMianHanJian => {
                self.um(u).add_temp(BuffKind::AidChance, 0.50, 1);
                self.notify_buff_gained(u);
                if let Some(top_a) = self.max_by_key(al, |x| x.atk()) {
                    for _ in 0..4 {
                        let es_now = self.enemies(u);
                        if !es_now.is_empty() && self.u(top_a).alive() {
                            let e = self.rng.choose(es_now.as_slice());
                            self.deal_damage(top_a, e, 0.392, DmgParams::skill(DmgType::Phys));
                        }
                    }
                }
            }
            TreasureId::HuangJinShuaiJia => {
                let dr = 0.242 * (1.0 + self.u(u).defense() / 600.0);
                {
                    let uu = self.um(u);
                    uu.add_temp(BuffKind::DmgDown, dr, 2);
                    uu.add_temp(BuffKind::AidChance, 0.55, 2);
                }
                self.notify_buff_gained(u);
            }
            TreasureId::JieYue => {
                let k = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                let ts = self.pick_targets(u, es, k, false);
                let u_def = self.u(u).defense();
                for &e in ts.as_slice() {
                    let was_ctrl = self.u(e).is_controlled();
                    self.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
                    self.apply_nonctrl_debuff(u, e, BuffKind::DmgDownDebuff, 0.30, 1);
                    if was_ctrl {
                        self.um(u)
                            .add_temp(BuffKind::HealIn, 0.25 * (1.0 + u_def / 600.0), 2);
                    }
                }
            }
            TreasureId::YaZiQiang => {
                {
                    let uu = self.um(u);
                    uu.add_temp(BuffKind::ReflectPhys, 0.20, 2);
                    uu.add_temp(BuffKind::ReflectInt, 0.20, 2);
                }
                let k = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                let ts = self.pick_targets(u, es, k, false);
                for &e in ts.as_slice() {
                    self.apply_ctrl(u, e, CtrlType::TiaoXin, 1);
                }
            }
            TreasureId::FenTianQin => {
                let k = if self.rng.gen_range(2) == 0 { 1 } else { 2 };
                let ts = self.pick_targets(u, es, k, false);
                for &e in ts.as_slice() {
                    if self.u(e).has_dot_type(DotType::ZhuoShao) {
                        {
                            let uu = self.um(u);
                            uu.add_temp(BuffKind::IntCrit, 0.226, 2);
                            uu.add_temp(BuffKind::CritDmg, 0.226, 2);
                        }
                        self.notify_buff_gained(u);
                    }
                    self.apply_dot(u, e, DotType::ZhuoShao, 2);
                }
            }
            TreasureId::SuiXiangDaiGou => {
                if let Some(top_a) = self.max_by_key(al, |x| x.atk()) {
                    let ts = self.pick_targets(u, es, 2, false);
                    let r = 0.92 * (1.0 + self.u(u).intel() / 800.0);
                    for &e in ts.as_slice() {
                        if self.u(top_a).alive() {
                            self.deal_damage(top_a, e, r, DmgParams::skill(DmgType::Phys));
                        }
                    }
                }
            }
            TreasureId::BaiPiDaoLing => {
                if let Some(top_a) = self.max_by_key(al, |x| x.atk()) {
                    let targets: &[URef] = if top_a == u { &[u] } else { &[u, top_a] };
                    for &a in targets {
                        {
                            let au = self.um(a);
                            au.add_temp(BuffKind::AtkPct, 0.10, 1);
                            au.add_temp(BuffKind::PhysDmgUp, 0.30, 1);
                        }
                        self.notify_buff_gained(a);
                    }
                }
            }
            TreasureId::XiangYuDao => {
                {
                    let uu = self.um(u);
                    uu.add_temp(BuffKind::AtkFlat, 70.0, 1);
                    uu.add_temp(BuffKind::DefFlat, 70.0, 1);
                    uu.add_temp(BuffKind::DmgDown, 0.20, 1);
                }
                self.notify_buff_gained(u);
                self.apply_ctrl(u, u, CtrlType::HunLuan, 1);
            }
            TreasureId::FuBoChangBian => {
                let mut fs = Pool::new();
                for &e in es.as_slice() {
                    if self.u(e).pos == Pos::Front {
                        fs.push(e);
                    }
                }
                let pool = if fs.is_empty() { es } else { fs };
                let u_def = self.u(u).defense();
                for &e in pool.as_slice() {
                    self.apply_nonctrl_debuff(
                        u,
                        e,
                        BuffKind::DefPctDebuff,
                        0.10 * (1.0 + u_def / 500.0),
                        1,
                    );
                }
                let mut al_s = al;
                self.sort_pool_desc(&mut al_s, |x| x.wounded);
                for &a in al_s.as_slice().iter().take(2) {
                    self.apply_heal(u, a, 1.10, StatType::Def, false, 0.0);
                }
            }
            TreasureId::FuZhouTieBian => {
                let mut af = Pool::new();
                for &a in al.as_slice() {
                    if self.u(a).pos == Pos::Front {
                        af.push(a);
                    }
                }
                let pool = if af.is_empty() { al } else { af };
                if !pool.is_empty() {
                    let pick = self.rng.choose(pool.as_slice());
                    self.deal_damage(u, pick, 1.26, DmgParams::skill(DmgType::Phys));
                }
                let p = (0.30 * (1.0 + self.u(u).defense() / 600.0)).min(0.90);
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    if self.rng.random() < p {
                        self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                        self.apply_ctrl(u, e, CtrlType::QieZhan, 1);
                    }
                }
            }
            TreasureId::ZhiRenCaoMa => {
                let ts = self.pick_targets(u, es, 2, false);
                for &e in ts.as_slice() {
                    let had = self.u(e).has_dot();
                    self.apply_dot(u, e, DotType::ZhongDu, 2);
                    self.apply_dot(u, e, DotType::ZhuoShao, 1);
                    if had {
                        self.int_hit_t(u, e, 0.576, 0.0, gj_bonus);
                        self.apply_dot(u, e, DotType::YaoShu, 1);
                    }
                }
            }
            TreasureId::MingYueDang => {
                let mut ms = Pool::new();
                let mut fs = Pool::new();
                for &e in es.as_slice() {
                    if self.u(e).gender == Gender::M {
                        ms.push(e);
                    } else {
                        fs.push(e);
                    }
                }
                if !ms.is_empty() {
                    let e = self.rng.choose(ms.as_slice());
                    self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                }
                if !fs.is_empty() {
                    let e = self.rng.choose(fs.as_slice());
                    self.apply_ctrl(u, e, CtrlType::ShiCe, 1);
                }
            }
            TreasureId::FuJiangSuo => {
                if let Some(e) = self.max_by_key(es, |x| x.atk()) {
                    self.apply_ctrl(u, e, CtrlType::QieZhan, 1);
                }
            }
            TreasureId::TunTianLing => {
                let mut dst = [URef { side: 0, idx: 0 }; 2];
                let cnt = self.rng.sample_copy(al.as_slice(), 2, &mut dst);
                let u_int = self.u(u).intel();
                for i in 0..cnt {
                    let a = dst[i];
                    self.apply_heal(u, a, 1.30, StatType::Int, false, 0.0);
                    if self.u(a).hp_ratio() >= 0.50 {
                        self.um(a)
                            .add_temp(BuffKind::DmgUp, 0.10 * (1.0 + u_int / 500.0), 2);
                        self.notify_buff_gained(a);
                    }
                }
            }
            TreasureId::QiMuShuZhi => {
                for &a in al.as_slice() {
                    self.um(a).cleanse(2, false);
                }
                if let Some(w) = self.max_by_key(al, |x| x.wounded) {
                    self.apply_heal(u, w, 3.22, StatType::Int, false, 0.0);
                }
            }
            TreasureId::WoLongDan => {
                let mut al_s = al;
                self.sort_pool_desc(&mut al_s, |x| x.wounded);
                for &a in al_s.as_slice().iter().take(2) {
                    self.um(a).add_temp(BuffKind::HealIn, 0.15, 2);
                    self.apply_heal(u, a, 1.00, StatType::Int, false, 0.0);
                    self.notify_buff_gained(a);
                }
            }
            TreasureId::QuJiFuShui => {
                for &a in al.as_slice() {
                    if self.um(a).cleanse(1, true) == 0 {
                        self.apply_heal(u, a, 1.178, StatType::Int, false, 0.0);
                    }
                }
            }
            TreasureId::MaFeiSan => {
                let mut al_s = al;
                self.sort_pool_desc(&mut al_s, |x| x.wounded);
                for &a in al_s.as_slice().iter().take(2) {
                    self.um(a).mafei_turns = 2;
                }
                if !al_s.is_empty() {
                    let t0 = al_s.items[0];
                    let hi = 0.15 * (1.0 + self.u(u).intel() / 500.0);
                    self.um(t0).add_temp(BuffKind::HealIn, hi, 2);
                    self.apply_heal(u, t0, 2.40, StatType::Int, false, 0.0);
                }
            }
            TreasureId::ShiJing => {
                let mut al_s = al;
                self.sort_pool_desc(&mut al_s, |x| x.wounded);
                for &a in al_s.as_slice().iter().take(2) {
                    self.apply_heal(u, a, 1.218, StatType::Int, false, 0.0);
                }
            }
            TreasureId::QingTongJue => {
                let mut dst = [URef { side: 0, idx: 0 }; 2];
                let cnt = self.rng.sample_copy(al.as_slice(), 2, &mut dst);
                for i in 0..cnt {
                    self.apply_heal(u, dst[i], 1.194, StatType::Int, false, 0.0);
                }
            }
            _ => {}
        }
    }
}
