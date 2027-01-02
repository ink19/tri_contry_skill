pub mod bonds;
pub mod damage;
pub mod effects;
pub mod heroes;
pub mod phases;
pub mod skills;
pub mod treasures;
pub mod unit;

#[cfg(test)]
mod tests;

pub use unit::{build_unit, Pool, URef, Unit, UnitSpec, UnitSpecJson, MAX_TURNS};

use crate::data::GameData;
use crate::ids::{BondId, CtrlType, DmgType, Pos, Troop};
use crate::rng::FastRng;
use serde::{Deserialize, Serialize};

#[inline]
pub fn troop_counter(src: Troop, tgt: Troop) -> (f64, f64) {
    match (src, tgt) {
        (Troop::Qiang, Troop::Qi) => (1.05, 0.95),
        (Troop::Qi, Troop::Gong) => (1.05, 0.95),
        (Troop::Gong, Troop::Qiang) => (1.05, 0.95),
        (Troop::Qi, Troop::Qiang) => (0.95, 1.05),
        (Troop::Gong, Troop::Qi) => (0.95, 1.05),
        (Troop::Qiang, Troop::Gong) => (0.95, 1.05),
        _ => (1.0, 1.0),
    }
}

/// 战报校准的统一属性缩放系数：`0.5 + stat / 360.0`（等价 `1.0 + (stat - 180.0) / 360.0`）。
///
/// 经 `game_rules_doc.txt`、`battle_log_2.txt`、`battle_log_5.txt` 交叉校验（误差 `<= 0.05%`）：
/// - `stat == 180` 时系数为 `1.0`；
/// - `stat < 180` 时会衰减至基础值以下（匹配【郎将印】实机“统率降低，有所衰减”）；
/// - 下限钳制在 `0.10`，避免极端减益翻转符号。
#[inline]
pub fn stat_scale(stat: f64) -> f64 {
    (0.5 + stat / 360.0).max(0.10)
}

pub fn check_faction_bonus(units: &[Unit; 3]) -> (f64, Option<usize>) {
    let mut counts = [0u8; 4];
    for u in units {
        counts[u.faction as usize] += 1;
    }
    let distinct = counts.iter().filter(|&&c| c > 0).count();
    if distinct == 1 {
        return (0.10, None);
    }
    if distinct == 3 {
        if let Some(res) = treasures::treasure_faction_bonus(units) {
            return res;
        }
    }
    if let Some(res) = heroes::hero_faction_bonus(units, &counts, distinct) {
        return res;
    }
    (0.0, None)
}

#[derive(Copy, Clone, Debug)]
pub struct DmgParams {
    pub dmg_type: DmgType,
    pub is_skill: bool,
    pub is_innate: bool,
    pub is_dot: bool,
    pub extra_crit: f64,
    pub extra_crit_dmg: f64,
    pub armor_pierce: f64,
    pub extra_dmg_up: f64,
    pub flat_bonus: f64,
    pub can_aid: bool,
    pub allow_lvbu: bool,
    pub allow_zhuge: bool,
    pub allow_lianhuan: bool,
    pub use_def_as_atk: bool,
}

impl DmgParams {
    #[inline]
    pub fn skill(dmg_type: DmgType) -> Self {
        Self {
            dmg_type,
            is_skill: true,
            is_innate: false,
            is_dot: false,
            extra_crit: 0.0,
            extra_crit_dmg: 0.0,
            armor_pierce: 0.0,
            extra_dmg_up: 0.0,
            flat_bonus: 0.0,
            can_aid: true,
            allow_lvbu: true,
            allow_zhuge: true,
            allow_lianhuan: true,
            use_def_as_atk: false,
        }
    }

    #[inline]
    pub fn innate(dmg_type: DmgType) -> Self {
        let mut p = Self::skill(dmg_type);
        p.is_innate = true;
        p
    }

    #[inline]
    pub fn normal(flat_bonus: f64) -> Self {
        Self {
            dmg_type: DmgType::Phys,
            is_skill: false,
            is_innate: false,
            is_dot: false,
            extra_crit: 0.0,
            extra_crit_dmg: 0.0,
            armor_pierce: 0.0,
            extra_dmg_up: 0.0,
            flat_bonus,
            can_aid: true,
            allow_lvbu: true,
            allow_zhuge: true,
            allow_lianhuan: true,
            use_def_as_atk: false,
        }
    }

    #[inline]
    pub fn dot(dmg_type: DmgType) -> Self {
        Self {
            dmg_type,
            is_skill: false,
            is_innate: false,
            is_dot: true,
            extra_crit: 0.0,
            extra_crit_dmg: 0.0,
            armor_pierce: 0.0,
            extra_dmg_up: 0.0,
            flat_bonus: 0.0,
            can_aid: true,
            allow_lvbu: true,
            allow_zhuge: true,
            allow_lianhuan: true,
            use_def_as_atk: false,
        }
    }
}

#[allow(dead_code)]
#[derive(Copy, Clone, Debug)]
pub struct BattleResult {
    pub res: i8,
    pub hp0_pct: f64,
    pub hp1_pct: f64,
    pub lost0: f64,
    pub lost1: f64,
    pub turns: i8,
}

#[derive(Copy, Clone, Debug, Serialize, Deserialize)]
pub struct MatchupResult {
    pub win: f64,
    pub draw: f64,
    pub loss: f64,
    pub score: f64,
    pub hp0: f64,
    pub hp1: f64,
    pub exchange: f64,
}

pub struct BattleSim<'a> {
    pub data: &'a GameData,
    pub rng: &'a mut FastRng,
    pub teams: [[Unit; 3]; 2],
    pub bond_mask: [u64; 2],
    pub bond_members: [[u8; BondId::COUNT]; 2],
    pub enemy_atk_counter: [u32; 2],
    pub team_lost_hp: [f64; 2],
    pub turn: i8,
    pub in_active_phase: bool,
    pub has_xianren: bool,
}

impl<'a> BattleSim<'a> {
    pub fn new(
        data: &'a GameData,
        team0: &[UnitSpec; 3],
        team1: &[UnitSpec; 3],
        rng: &'a mut FastRng,
    ) -> Self {
        let t0 = [
            build_unit(&team0[0], data, 0, 0),
            build_unit(&team0[1], data, 0, 1),
            build_unit(&team0[2], data, 0, 2),
        ];
        let t1 = [
            build_unit(&team1[0], data, 1, 0),
            build_unit(&team1[1], data, 1, 1),
            build_unit(&team1[2], data, 1, 2),
        ];
        let has_xianren = t0.iter().any(|u| u.is_xianren()) || t1.iter().any(|u| u.is_xianren());
        Self {
            data,
            rng,
            teams: [t0, t1],
            bond_mask: [0; 2],
            bond_members: [[0; BondId::COUNT]; 2],
            enemy_atk_counter: [0; 2],
            team_lost_hp: [0.0; 2],
            turn: 0,
            in_active_phase: false,
            has_xianren,
        }
    }

    #[inline]
    pub fn ad(&self, turns: i8) -> i8 {
        if self.in_active_phase { turns + 1 } else { turns }
    }

    #[inline]
    pub fn u(&self, r: URef) -> &Unit {
        &self.teams[r.side][r.idx]
    }

    #[inline]
    pub fn um(&mut self, r: URef) -> &mut Unit {
        &mut self.teams[r.side][r.idx]
    }

    #[inline]
    pub fn has_bond(&self, side: usize, b: BondId) -> bool {
        (self.bond_mask[side] & b.bit()) != 0
    }

    #[inline]
    pub fn is_bond_member(&self, r: URef, b: BondId) -> bool {
        (self.bond_members[r.side][b as usize] & (1u8 << r.idx)) != 0
    }

    #[inline]
    pub fn allies_by_side(&self, side: usize) -> Pool {
        let mut p = Pool::new();
        for idx in 0..3 {
            if self.teams[side][idx].alive() {
                p.push(URef { side, idx });
            }
        }
        p
    }

    #[inline]
    pub fn allies(&self, r: URef) -> Pool {
        self.allies_by_side(r.side)
    }

    #[inline]
    pub fn enemies(&self, r: URef) -> Pool {
        self.allies_by_side(1 - r.side)
    }

    #[inline]
    pub fn side_alive_count(&self, side: usize) -> usize {
        (0..3).filter(|&i| self.teams[side][i].alive()).count()
    }

    #[inline]
    pub fn max_by_key<F: Fn(&Unit) -> f64>(&self, pool: Pool, f: F) -> Option<URef> {
        if pool.is_empty() {
            return None;
        }
        let mut best = pool.items[0];
        let mut best_v = f(self.u(best));
        for &r in &pool.as_slice()[1..] {
            let v = f(self.u(r));
            if v > best_v {
                best_v = v;
                best = r;
            }
        }
        Some(best)
    }

    #[inline]
    pub fn min_by_key<F: Fn(&Unit) -> f64>(&self, pool: Pool, f: F) -> Option<URef> {
        if pool.is_empty() {
            return None;
        }
        let mut best = pool.items[0];
        let mut best_v = f(self.u(best));
        for &r in &pool.as_slice()[1..] {
            let v = f(self.u(r));
            if v < best_v {
                best_v = v;
                best = r;
            }
        }
        Some(best)
    }

    pub fn pick_targets(
        &mut self,
        src: URef,
        pool: Pool,
        k: usize,
        prefer_front: bool,
    ) -> Pool {
        let mut out = Pool::new();
        if pool.is_empty() || k == 0 {
            return out;
        }
        if self.u(src).has_ctrl(CtrlType::HunLuan) {
            let mut all_alive = Pool::new();
            for side in 0..2 {
                for idx in 0..3 {
                    let r = URef { side, idx };
                    if self.u(r).alive() && r != src {
                        all_alive.push(r);
                    }
                }
            }
            if all_alive.is_empty() {
                return out;
            }
            out.len = self
                .rng
                .sample_copy(all_alive.as_slice(), k, &mut out.items);
            return out;
        }

        if prefer_front {
            let mut fronts = Pool::new();
            let mut backs = Pool::new();
            for &r in pool.as_slice() {
                if self.u(r).pos == Pos::Front {
                    fronts.push(r);
                } else {
                    backs.push(r);
                }
            }
            if !fronts.is_empty() {
                let n1 = self.rng.sample_copy(fronts.as_slice(), k, &mut out.items);
                out.len = n1;
                if n1 < k && !backs.is_empty() {
                    let n2 = self.rng.sample_copy(
                        backs.as_slice(),
                        k - n1,
                        &mut out.items[n1..],
                    );
                    out.len = n1 + n2;
                }
                return out;
            }
        }

        out.len = self.rng.sample_copy(pool.as_slice(), k, &mut out.items);
        out
    }

    #[inline]
    pub fn sort_pool_asc<F: Fn(&Unit) -> f64>(&self, pool: &mut Pool, f: F) {
        let n = pool.len;
        for i in 1..n {
            let key = pool.items[i];
            let kv = f(self.u(key));
            let mut j = i;
            while j > 0 && f(self.u(pool.items[j - 1])) > kv {
                pool.items[j] = pool.items[j - 1];
                j -= 1;
            }
            pool.items[j] = key;
        }
    }

    #[inline]
    pub fn sort_pool_desc<F: Fn(&Unit) -> f64>(&self, pool: &mut Pool, f: F) {
        let n = pool.len;
        for i in 1..n {
            let key = pool.items[i];
            let kv = f(self.u(key));
            let mut j = i;
            while j > 0 && f(self.u(pool.items[j - 1])) < kv {
                pool.items[j] = pool.items[j - 1];
                j -= 1;
            }
            pool.items[j] = key;
        }
    }
}

pub fn simulate_matchup(
    data: &GameData,
    team0: &[UnitSpec; 3],
    team1: &[UnitSpec; 3],
    n: usize,
    seed: u64,
) -> MatchupResult {
    let mut rng = FastRng::seed_from_u64(seed);
    let mut wins = 0usize;
    let mut draws = 0usize;
    let mut losses = 0usize;
    let mut hp0_sum = 0.0;
    let mut hp1_sum = 0.0;
    let mut lost0_sum = 0.0;
    let mut lost1_sum = 0.0;
    for _ in 0..n {
        let r = BattleSim::new(data, team0, team1, &mut rng).run();
        match r.res {
            1 => wins += 1,
            -1 => losses += 1,
            _ => draws += 1,
        }
        hp0_sum += r.hp0_pct;
        hp1_sum += r.hp1_pct;
        lost0_sum += r.lost0;
        lost1_sum += r.lost1;
    }
    let nf = n as f64;
    let win_rate = (wins as f64) / nf;
    let draw_rate = (draws as f64) / nf;
    let loss_rate = (losses as f64) / nf;
    let hp_diff = (hp0_sum - hp1_sum) / nf;
    let score = win_rate + draw_rate * (0.5 + hp_diff).clamp(0.2, 0.8);
    let exchange = lost1_sum / lost0_sum.max(1.0);
    MatchupResult {
        win: win_rate,
        draw: draw_rate,
        loss: loss_rate,
        score,
        hp0: hp0_sum / nf,
        hp1: hp1_sum / nf,
        exchange,
    }
}
