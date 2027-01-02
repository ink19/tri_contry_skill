use super::*;
use crate::data::GameData;
use crate::ids::{
    BuffKind, CtrlType, DmgType, DotType, HeroId, LianhuanMode, Pos, Quality, StatType, TreasureId,
    Troop,
};
use crate::rng::FastRng;
use std::path::PathBuf;

fn load_game_data() -> GameData {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let data_dir = manifest_dir.join("..").join("data");
    let full_game = data_dir.join("game").join("full_game_data.json");
    let my_roster = data_dir.join("personal.example.json");
    GameData::load(&full_game, &my_roster).expect("failed to load game data json")
}

fn plain_spec(hero: HeroId, pos: Pos, sk: u8, troop: Troop) -> UnitSpec {
    UnitSpec {
        hero,
        pos,
        skill_idx: sk,
        treasures: [TreasureId::YunChenShuangQiang; 2],
        treasure_len: 0,
        troop,
        red_override: Some(1),
        level_override: Some(45),
        troops_override: Some(9500.0),
        quality_override: None,
    }
}

fn plain_teams() -> ([UnitSpec; 3], [UnitSpec; 3]) {
    let t0 = [
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Gong),
        plain_spec(HeroId::LiDian, Pos::Back, 1, Troop::Qiang),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    (t0, t1)
}

#[test]
fn lianhuan_share_dmg_propagates_35_percent() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();
    let mut rng = FastRng::seed_from_u64(42);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let src = URef { side: 0, idx: 0 };
    let tgt = URef { side: 1, idx: 0 };
    let linked = URef { side: 1, idx: 1 };
    let unlinked = URef { side: 1, idx: 2 };

    // Remove random dodge/crit interference
    sim.um(src).crit_rate_perm = -1.0;
    sim.um(tgt).dodge_perm = -1.0;
    sim.um(tgt).lianhuan_turns = 2;
    sim.um(tgt).lianhuan_mode = LianhuanMode::ShareDmg;
    sim.um(linked).lianhuan_turns = 2;
    sim.um(linked).lianhuan_mode = LianhuanMode::ShareDmg;
    sim.um(unlinked).lianhuan_turns = 0;

    let hp_tgt_before = sim.u(tgt).hp;
    let hp_linked_before = sim.u(linked).hp;
    let hp_unlinked_before = sim.u(unlinked).hp;

    let mut dp = DmgParams::skill(DmgType::Phys);
    dp.allow_lianhuan = true;
    let actual = sim.deal_damage(src, tgt, 1.0, dp);

    assert!(actual > 0.0, "primary hit should deal positive damage");
    assert!(
        (hp_tgt_before - sim.u(tgt).hp - actual).abs() < 1e-6,
        "target hp loss should equal actual damage"
    );
    let linked_lost = hp_linked_before - sim.u(linked).hp;
    assert!(
        (linked_lost - actual * 0.35).abs() < 1e-3,
        "linked ally should take 35% shared dmg: got {linked_lost}, expected {}",
        actual * 0.35
    );
    assert!(
        (hp_unlinked_before - sim.u(unlinked).hp).abs() < 1e-6,
        "unlinked ally must not take shared dmg"
    );
}

#[test]
fn lianhuan_suppress_reduces_combo_chance() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();

    let avg_normal_dmg = |suppress: bool| -> f64 {
        let mut total_lost = 0.0;
        let trials = 120usize;
        for seed in 1..=trials as u64 {
            let mut rng = FastRng::seed_from_u64(seed);
            let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
            let src = URef { side: 0, idx: 0 };
            let tgt = URef { side: 1, idx: 0 };
            // Isolate only src attacking tgt
            sim.um(URef { side: 0, idx: 1 }).hp = 0.0;
            sim.um(URef { side: 0, idx: 2 }).hp = 0.0;
            sim.um(URef { side: 1, idx: 1 }).hp = 0.0;
            sim.um(URef { side: 1, idx: 2 }).hp = 0.0;
            sim.um(src).combo_perm = 0.50;
            sim.um(src).crit_rate_perm = -1.0;
            sim.um(tgt).dodge_perm = -1.0;
            if suppress {
                sim.um(src).lianhuan_turns = 2;
                sim.um(src).lianhuan_mode = LianhuanMode::Suppress;
            }
            let before = sim.u(tgt).hp;
            let mut order = Pool::new();
            order.push(src);
            sim.run_normal_phase(order);
            total_lost += before - sim.u(tgt).hp;
        }
        total_lost / trials as f64
    };

    let avg_free = avg_normal_dmg(false);
    let avg_suppressed = avg_normal_dmg(true);
    // With combo_perm=0.50, Suppress drops combo chance by 0.50 to 0.0 (~1.0 vs ~1.5 hits).
    assert!(
        avg_free > avg_suppressed * 1.25,
        "Lianhuan Suppress should noticeably reduce combo damage: free={avg_free}, suppressed={avg_suppressed}"
    );
}

#[test]
fn wuxie_blocks_all_enemy_negative_routes() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();
    let mut rng = FastRng::seed_from_u64(7);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let src = URef { side: 0, idx: 0 };
    let tgt = URef { side: 1, idx: 0 };
    sim.um(tgt).wuxie_turns = 1;

    sim.apply_nonctrl_debuff(src, tgt, BuffKind::DmgDownDebuff, 0.20, 2);
    sim.apply_hard_heal(src, tgt, 2);
    sim.apply_dot(src, tgt, DotType::ZhuoShao, 2);
    sim.apply_ctrl(src, tgt, CtrlType::HunLuan, 2);

    assert_eq!(sim.u(tgt).get_temp(BuffKind::DmgDownDebuff), 0.0);
    assert_eq!(sim.u(tgt).hard_heal_turns, 0);
    assert!(!sim.u(tgt).has_dot_type(DotType::ZhuoShao));
    assert!(!sim.u(tgt).has_ctrl(CtrlType::HunLuan));

    // Once wuxie expires, all 4 routes apply normally.
    sim.um(tgt).wuxie_turns = 0;
    sim.apply_nonctrl_debuff(src, tgt, BuffKind::DmgDownDebuff, 0.20, 2);
    sim.apply_hard_heal(src, tgt, 2);
    sim.apply_dot(src, tgt, DotType::ZhuoShao, 2);
    sim.apply_ctrl(src, tgt, CtrlType::HunLuan, 2);

    assert!((sim.u(tgt).get_temp(BuffKind::DmgDownDebuff) - 0.20).abs() < 1e-6);
    assert_eq!(sim.u(tgt).hard_heal_turns, 2);
    assert!(sim.u(tgt).has_dot_type(DotType::ZhuoShao));
    assert!(sim.u(tgt).has_ctrl(CtrlType::HunLuan));
}

#[test]
fn xiangong_speed_determines_first_action_order() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();

    // Fast unit with huge attack should kill a fragile slow unit before the slow unit ever hits.
    let mut rng = FastRng::seed_from_u64(1);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
    let fast = URef { side: 0, idx: 0 };
    let slow = URef { side: 1, idx: 0 };

    // Keep only the 1v1 duel
    sim.um(URef { side: 0, idx: 1 }).hp = 0.0;
    sim.um(URef { side: 0, idx: 2 }).hp = 0.0;
    sim.um(URef { side: 1, idx: 1 }).hp = 0.0;
    sim.um(URef { side: 1, idx: 2 }).hp = 0.0;

    // Give both overwhelming attack and fragile hp; only xiangong (spd) separates them.
    sim.um(fast).hp = 100.0;
    sim.um(slow).hp = 100.0;
    sim.um(fast).perm_atk = 5000.0;
    sim.um(slow).perm_atk = 5000.0;
    sim.um(fast).perm_spd = 300.0;
    sim.um(slow).perm_spd = 0.0;
    sim.um(fast).dodge_perm = -1.0;
    sim.um(slow).dodge_perm = -1.0;

    let res = sim.run();
    assert_eq!(res.res, 1, "higher xiangong/spd side should strike first and win");
    assert_eq!(res.turns, 1);
    assert!(sim.u(fast).alive() && !sim.u(slow).alive());
}

#[test]
fn hard_heal_halves_incoming_healing_until_expired() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();
    let mut rng = FastRng::seed_from_u64(99);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let src = URef { side: 1, idx: 0 };
    let tgt = URef { side: 0, idx: 0 };
    sim.um(tgt).hp = 5000.0;
    sim.um(tgt).wounded = 4000.0;

    let baseline_heal = sim.apply_heal(tgt, tgt, 1.0, StatType::Int, false, 1000.0);
    assert!((baseline_heal - 1000.0).abs() < 1e-6);

    sim.um(tgt).hp = 5000.0;
    sim.um(tgt).wounded = 4000.0;
    sim.apply_hard_heal(src, tgt, 1);
    assert_eq!(sim.u(tgt).hard_heal_turns, 1);

    let reduced_heal = sim.apply_heal(tgt, tgt, 1.0, StatType::Int, false, 1000.0);
    assert!(
        (reduced_heal - 500.0).abs() < 1e-6,
        "hard_heal should halve heal_in (-50%): got {reduced_heal}"
    );

    // After end_turn ticks it down, healing returns to full.
    sim.end_turn(1);
    assert_eq!(sim.u(tgt).hard_heal_turns, 0);
    sim.um(tgt).hp = 5000.0;
    sim.um(tgt).wounded = 4000.0;
    let restored_heal = sim.apply_heal(tgt, tgt, 1.0, StatType::Int, false, 1000.0);
    assert!((restored_heal - 1000.0).abs() < 1e-6);
}

#[test]
fn active_phase_duration_extends_across_turn_boundary() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();
    let mut rng = FastRng::seed_from_u64(123);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let src = URef { side: 0, idx: 0 };
    let tgt = URef { side: 1, idx: 0 };
    sim.turn = 1;

    // Outside active phase: ad(1) == 1
    sim.in_active_phase = false;
    assert_eq!(sim.ad(1), 1);
    sim.apply_nonctrl_debuff(src, tgt, BuffKind::DmgDownDebuff, 0.15, 1);
    sim.end_turn(1);
    assert_eq!(
        sim.u(tgt).get_temp(BuffKind::DmgDownDebuff),
        0.0,
        "1-turn debuff applied before active phase should expire at end of turn 1"
    );

    // Inside active phase: ad(1) == 2, so it survives end_turn(2) into turn 3
    sim.turn = 2;
    sim.in_active_phase = true;
    assert_eq!(sim.ad(1), 2);
    sim.apply_nonctrl_debuff(src, tgt, BuffKind::DmgDownDebuff, 0.15, 1);
    sim.apply_dot(src, tgt, DotType::ZhuoShao, 1);
    sim.apply_ctrl(src, tgt, CtrlType::QieZhan, 1);
    sim.in_active_phase = false;

    sim.end_turn(2);
    assert!(
        (sim.u(tgt).get_temp(BuffKind::DmgDownDebuff) - 0.15).abs() < 1e-6,
        "active-phase debuff must persist into next turn"
    );
    assert_eq!(
        sim.u(tgt).dots[DotType::ZhuoShao as usize].turns,
        1,
        "active-phase DOT must persist into next turn"
    );
    assert_eq!(
        sim.u(tgt).ctrls[CtrlType::QieZhan as usize],
        1,
        "active-phase QieZhan must persist into next turn"
    );
}

#[test]
fn report_matchup_xishu_vs_zhulvhua_matches_v43_expectation() {
    let data = load_game_data();
    let xishu = [
        UnitSpec::new(
            HeroId::ZhuGeLiang,
            Pos::Front,
            2,
            TreasureId::ShuangRenKuangJian,
            TreasureId::DaHanZongQinPu,
            Troop::Gong,
        ),
        UnitSpec::new(
            HeroId::FaZheng,
            Pos::Back,
            2,
            TreasureId::TunTianLing,
            TreasureId::LianHuanMiCe,
            Troop::Gong,
        ),
        UnitSpec::new(
            HeroId::PangTong,
            Pos::Back,
            2,
            TreasureId::KongQueYuShan,
            TreasureId::HanXinJian,
            Troop::Gong,
        ),
    ];
    let zhulvhua = [
        UnitSpec::new(
            HeroId::ZhuGeLiang,
            Pos::Front,
            2,
            TreasureId::BaMianHanJian,
            TreasureId::XianFengKai,
            Troop::Gong,
        ),
        UnitSpec::new(
            HeroId::LvBu,
            Pos::Back,
            2,
            TreasureId::YunChenShuangQiang,
            TreasureId::TieJiSheMao,
            Troop::Gong,
        ),
        UnitSpec::new(
            HeroId::HuaTuo,
            Pos::Back,
            2,
            TreasureId::SuiXiangDaiGou,
            TreasureId::LangJiangYin,
            Troop::Gong,
        ),
    ];

    // Determinism check: identical seed produces bit-identical metrics.
    let r1 = simulate_matchup(&data, &xishu, &zhulvhua, 200, 20261224);
    let r2 = simulate_matchup(&data, &xishu, &zhulvhua, 200, 20261224);
    assert_eq!(r1.score.to_bits(), r2.score.to_bits());
    assert_eq!(r1.win.to_bits(), r2.win.to_bits());

    // Sanity band aligned with v4.3: 西蜀之智 (全弓 T0) decisively beats 无将缘 诸吕华 (全弓).
    // (For exact seed=12345, n=800 on v4.3: score=0.920, win=0.882.)
    let r = simulate_matchup(&data, &xishu, &zhulvhua, 800, 12345);
    assert!(
        r.score >= 0.80 && r.win >= 0.75,
        "unexpected score band for 西蜀之智 vs 诸吕华: score={:.3}, win={:.3}",
        r.score,
        r.win
    );
    assert!(
        r.exchange > 1.20,
        "西蜀之智 should hold clear exchange advantage vs 诸吕华: {:.3}",
        r.exchange
    );
}

#[test]
fn simayi_t5_cleanses_and_counterattacks_with_lifesteal() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::SiMaYi, Pos::Front, 1, Troop::Gong),
        plain_spec(HeroId::CaoRen, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Qiang),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    let mut rng = FastRng::seed_from_u64(11);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let smy = URef { side: 0, idx: 0 };
    let e0 = URef { side: 1, idx: 0 };
    let e1 = URef { side: 1, idx: 1 };
    let e2 = URef { side: 1, idx: 2 };

    // Remove dodge/crit noise and give Sima Yi room to heal.
    sim.um(smy).hp = 5000.0;
    sim.um(smy).wounded = 4000.0;
    sim.um(smy).crit_rate_perm = -1.0;
    for e in [e0, e1, e2] {
        sim.um(e).dodge_perm = -1.0;
    }

    // Seed debuffs on both sides.
    sim.um(smy).add_temp(BuffKind::DmgDownDebuff, 0.10, 3);
    sim.um(e0).add_temp(BuffKind::DefDebuff, 20.0, 3);
    sim.um(e1).add_temp(BuffKind::IntDebuff, 20.0, 3);
    sim.um(e2).add_temp(BuffKind::AtkDebuff, 20.0, 3);

    let enemy_hp_before: f64 = [e0, e1, e2].iter().map(|&e| sim.u(e).hp).sum();

    // Should NOT fire on turn 4.
    sim.turn = 4;
    sim._hero_end_turn(smy, 4);
    assert!(sim.u(smy).get_temp(BuffKind::DmgDownDebuff) > 0.0);

    // Must cleanse all debuffs on turn 5, counterattack enemies, and heal Sima Yi.
    sim.turn = 5;
    sim._hero_end_turn(smy, 5);
    assert_eq!(sim.u(smy).get_temp(BuffKind::DmgDownDebuff), 0.0);
    assert_eq!(sim.u(e0).get_temp(BuffKind::DefDebuff), 0.0);
    assert_eq!(sim.u(e1).get_temp(BuffKind::IntDebuff), 0.0);
    assert_eq!(sim.u(e2).get_temp(BuffKind::AtkDebuff), 0.0);

    let enemy_hp_after: f64 = [e0, e1, e2].iter().map(|&e| sim.u(e).hp).sum();
    let dmg_dealt = enemy_hp_before - enemy_hp_after;
    assert!(dmg_dealt > 0.0, "SiMaYi T5 should counterattack enemies");
    assert!(
        sim.u(smy).hp > 5000.0,
        "SiMaYi T5 should heal from counterattack damage: hp={}",
        sim.u(smy).hp
    );
}

#[test]
fn machao_splash_scales_with_distinct_debuff_categories() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::MaChao, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::CaoRen, Pos::Back, 1, Troop::Qiang),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Gong),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];

    let measure_splash = |add_cats: bool| -> f64 {
        let mut rng = FastRng::seed_from_u64(33);
        let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
        let mc = URef { side: 0, idx: 0 };
        let tgt = URef { side: 1, idx: 0 };
        let o1 = URef { side: 1, idx: 1 };
        let o2 = URef { side: 1, idx: 2 };
        let mut others = Pool::new();
        others.push(o1);
        others.push(o2);
        if add_cats {
            // 3 distinct categories: DOT (bit0), ctrl (bit2), stat_debuff (bit4)
            sim.um(tgt).set_dot(DotType::ZhuoShao, 2, 0, 0);
            sim.um(tgt).set_ctrl(CtrlType::QieZhan, 2);
            sim.um(tgt).add_temp(BuffKind::DefDebuff, 20.0, 2);
        }
        let before: f64 = [o1, o2].iter().map(|&o| sim.u(o).hp).sum();
        sim._hero_on_normal_after_src(mc, tgt, others, 1000.0);
        let after: f64 = [o1, o2].iter().map(|&o| sim.u(o).hp).sum();
        before - after
    };

    let base_splash = measure_splash(false);
    let boosted_splash = measure_splash(true);
    assert!(
        (base_splash - 550.0).abs() < 1e-6,
        "0 categories should splash 55%: got {base_splash}"
    );
    assert!(
        (boosted_splash - (550.0 + 3.0 * 300.0)).abs() < 1e-6,
        "3 categories should splash 55% + 3*30% = 1450: got {boosted_splash}"
    );
}

#[test]
fn diaochan_even_turn_heals_and_triggers_male_duel() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::DiaoChan, Pos::Back, 1, Troop::Gong),
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi), // lowest int male ally
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Qiang),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang), // male enemy
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    let mut rng = FastRng::seed_from_u64(55);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let dc = URef { side: 0, idx: 0 };
    let ally = URef { side: 0, idx: 1 };
    let e0 = URef { side: 1, idx: 0 };
    let e1 = URef { side: 1, idx: 1 };
    let e2 = URef { side: 1, idx: 2 };

    // Ensure ally is strictly lowest int on side 0 and hurt enough to observe heal.
    sim.um(dc).perm_int = 200.0;
    sim.um(URef { side: 0, idx: 2 }).perm_int = 150.0;
    sim.um(ally).perm_int = -100.0;
    sim.um(ally).hp = 5000.0;
    sim.um(ally).wounded = 4000.0;
    for u in [ally, e0, e1, e2] {
        sim.um(u).dodge_perm = -1.0;
    }

    // Odd turn: no trigger.
    sim.turn = 1;
    sim._hero_on_active_phase_pre(dc);
    assert!((sim.u(ally).hp - 5000.0).abs() < 1e-6);
    assert_eq!(sim.u(ally).get_temp(BuffKind::DmgDown), 0.0);

    // Even turn: heal + DmgDown + male duel exchanges.
    sim.turn = 2;
    sim.in_active_phase = true;
    let enemy_hp_before: f64 = [e0, e1, e2].iter().map(|&e| sim.u(e).hp).sum();
    sim._hero_on_active_phase_pre(dc);
    let enemy_hp_after: f64 = [e0, e1, e2].iter().map(|&e| sim.u(e).hp).sum();

    assert!(sim.u(ally).hp > 5000.0, "DiaoChan should heal lowest-int ally on even turn");
    assert!(
        sim.u(ally).get_temp(BuffKind::DmgDown) > 0.30,
        "DiaoChan should grant DmgDown to lowest-int ally"
    );
    assert!(
        enemy_hp_after < enemy_hp_before,
        "DiaoChan even-turn duel should deal damage to male enemy"
    );
}

#[test]
fn zhangbao_extends_debuff_adds_yaoshi_and_blocks_nondot() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::ZhangBaoQun, Pos::Back, 2, Troop::Gong),
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Qiang),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    let mut rng = FastRng::seed_from_u64(77);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let zb = URef { side: 0, idx: 0 };
    let tgt = URef { side: 1, idx: 0 };
    sim.um(tgt).dodge_perm = -1.0;
    sim.um(zb).crit_rate_perm = -1.0;

    // 1. Duration +1 and yaoshi_turns set via debuff hook.
    sim.turn = 1;
    sim.in_active_phase = false;
    sim.apply_nonctrl_debuff(zb, tgt, BuffKind::DmgDownDebuff, 0.10, 1);
    let dur = (0..sim.u(tgt).temp_len)
        .find(|&i| sim.u(tgt).temp_buffs[i].kind == BuffKind::DmgDownDebuff)
        .map(|i| sim.u(tgt).temp_buffs[i].turns)
        .unwrap_or(0);
    assert_eq!(dur, 2, "ZhangBao should extend enemy debuff duration by +1");
    assert_eq!(sim.u(tgt).yaoshi_turns, 2, "ZhangBao should apply yaoshi matching extended dur");

    // 2. Non-DOT direct damage is blocked (returns 0), while DOT tick deals 2.20x rate.
    let hp_before = sim.u(tgt).hp;
    let non_dot = sim.deal_damage(zb, tgt, 1.5, DmgParams::skill(DmgType::Int));
    assert_eq!(non_dot, 0.0, "ZhangBao must not deal direct non-DOT damage");
    assert!((sim.u(tgt).hp - hp_before).abs() < 1e-6);

    // Compare actual run_normal_phase DOT tick damage: ZhangBao sk=2 (2.20x) vs no-ZhangBao team.
    let mut rng_base = FastRng::seed_from_u64(77);
    let mut sim_base = BattleSim::new(&data, &plain_teams().0, &t1, &mut rng_base);
    let zb_int = sim.u(zb).intel();
    sim_base.um(URef { side: 0, idx: 0 }).base_int = zb_int;
    sim_base.um(URef { side: 0, idx: 0 }).perm_int = 0.0;
    sim_base.um(URef { side: 0, idx: 0 }).crit_rate_perm = -1.0;

    let mut order = Pool::new();
    order.push(tgt);

    sim.turn = 2;
    sim.um(tgt).hp = 9000.0;
    sim.um(tgt).yaoshi_turns = 0;
    sim.um(tgt).set_ctrl(CtrlType::QieZhan, 2);
    sim.um(tgt).clear_dots();
    sim.um(tgt).set_dot(DotType::YaoShu, 2, 0, 0);
    sim.run_normal_phase(order);
    let dot_zb = 9000.0 - sim.u(tgt).hp;

    sim_base.turn = 2;
    sim_base.um(tgt).hp = 9000.0;
    sim_base.um(tgt).dodge_perm = -1.0;
    sim_base.um(tgt).yaoshi_turns = 0;
    sim_base.um(tgt).set_ctrl(CtrlType::QieZhan, 2);
    sim_base.um(tgt).clear_dots();
    sim_base.um(tgt).set_dot(DotType::YaoShu, 2, 0, 0);
    sim_base.run_normal_phase(order);
    let dot_plain = 9000.0 - sim_base.u(tgt).hp;

    assert!(
        dot_zb > dot_plain * 2.0,
        "ZhangBao sk=2 DOT tick should be ~2.2x: zb={dot_zb}, plain={dot_plain}"
    );
}

#[test]
fn zhangbao_heifeng_only_boosts_self_and_yaoshi_has_no_extra_dot_vuln() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::ZhangBaoQun, Pos::Back, 2, Troop::Gong),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Qiang),
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];

    let ally = URef { side: 0, idx: 1 };
    let tgt = URef { side: 1, idx: 0 };
    let mut order = Pool::new();
    order.push(tgt);

    // 1. Even with ZhangBao sk=2 alive in team 0, ally's DOT tick must stay at 1.00x (0.65),
    //    NOT inherit ZhangBao's 2.20x multiplier (matches game_rules_doc: Li Ru poison / 0.60 hit == 1.0833).
    let mut rng_tick = FastRng::seed_from_u64(314);
    let mut rng_ref = FastRng::seed_from_u64(314);
    let mut sim_tick = BattleSim::new(&data, &t0, &t1, &mut rng_tick);
    let mut sim_ref = BattleSim::new(&data, &t0, &t1, &mut rng_ref);
    for sim in [&mut sim_tick, &mut sim_ref] {
        sim.turn = 2;
        sim.um(ally).crit_rate_perm = -1.0;
        sim.um(tgt).dodge_perm = -1.0;
        sim.um(tgt).hp = 9000.0;
        sim.um(tgt).yaoshi_turns = 2;
        sim.um(tgt).keji_turns = 0;
        sim.um(tgt).set_ctrl(CtrlType::QieZhan, 2);
        sim.um(tgt).clear_dots();
    }
    sim_tick.um(tgt).set_dot(DotType::ZhongDu, 2, 0, 1);
    sim_tick.run_normal_phase(order);
    let ally_dot_dmg = 9000.0 - sim_tick.u(tgt).hp;

    // 2. With yaoshi_turns > 0 and keji_turns == 0, DOT must match 0.65/0.60 vs a non-DOT int hit
    //    on the same target (no extra +25% DOT vulnerability).
    let ref_dot_065 = sim_ref.deal_damage(ally, tgt, 0.65, DmgParams::dot(DmgType::Int));
    assert!(
        (ally_dot_dmg - ref_dot_065).abs() < 1e-6,
        "Ally DOT with ZhangBao alive must stay at 0.65x: tick={ally_dot_dmg}, ref={ref_dot_065}"
    );
    let mut rng_sk = FastRng::seed_from_u64(314);
    let mut sim_sk = BattleSim::new(&data, &t0, &t1, &mut rng_sk);
    sim_sk.turn = 2;
    sim_sk.um(ally).crit_rate_perm = -1.0;
    sim_sk.um(tgt).dodge_perm = -1.0;
    sim_sk.um(tgt).hp = 9000.0;
    sim_sk.um(tgt).yaoshi_turns = 2;
    sim_sk.um(tgt).keji_turns = 0;
    let skill_060 = sim_sk.deal_damage(ally, tgt, 0.60, DmgParams::skill(DmgType::Int));
    let ratio = ally_dot_dmg / skill_060;
    assert!(
        (ratio - 0.65 / 0.60).abs() < 1e-6,
        "Yaoshi must not add extra +25% DOT vuln: ratio={ratio}, expected={}",
        0.65 / 0.60
    );
}

#[test]
fn kongque_yushan_respects_wuxie_and_stacks() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::ZhangBaoQun, Pos::Back, 2, Troop::Gong),
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Qiang),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    let mut rng = FastRng::seed_from_u64(88);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let zb = URef { side: 0, idx: 0 };
    let e0 = URef { side: 1, idx: 0 };
    let e1 = URef { side: 1, idx: 1 };
    let e2 = URef { side: 1, idx: 2 };
    // Leave only e0 alive so KongQueYuShan deterministically targets e0.
    sim.um(e1).hp = 0.0;
    sim.um(e2).hp = 0.0;

    // Blocked when wuxie is active.
    sim.um(e0).wuxie_turns = 1;
    sim._exec_active_treasure(zb, TreasureId::KongQueYuShan, false);
    assert_eq!(sim.u(e0).kongque_debuff, 0, "wuxie must block KongQueYuShan debuff");
    assert_eq!(sim.u(e0).yaoshi_turns, 0, "wuxie must block ZhangBao yaoshi hook");

    // Once wuxie expires, stacks up to cap 3 and triggers ZhangBao yaoshi hook.
    sim.um(e0).wuxie_turns = 0;
    for _ in 0..4 {
        sim.um(e0).hp = 9500.0;
        sim._exec_active_treasure(zb, TreasureId::KongQueYuShan, false);
    }
    assert_eq!(sim.u(e0).kongque_debuff, 3, "KongQueYuShan should cap at 3 stacks");
    assert!(sim.u(e0).yaoshi_turns >= 2, "ZhangBao special debuff hook should set yaoshi_turns");
}

#[test]
fn qiceji_triggers_once_per_target_without_recursion() {
    let data = load_game_data();
    let mut t0 = [
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Gong),
        plain_spec(HeroId::LiDian, Pos::Back, 1, Troop::Qiang),
    ];
    t0[0].treasures[0] = TreasureId::QiCeJi;
    t0[0].treasure_len = 1;
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];

    // Pick a seed where the 75% roll succeeds and check no recursion + per-target limit.
    let mut saw_trigger = false;
    for seed in 1..=20u64 {
        let mut rng = FastRng::seed_from_u64(seed);
        let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
        let src = URef { side: 0, idx: 0 };
        let tgt = URef { side: 1, idx: 0 };
        sim.turn = 1;

        sim.apply_nonctrl_debuff(src, tgt, BuffKind::DefDebuff, 10.0, 1);
        assert_eq!(
            sim.u(src).qice_used_turn[tgt.idx],
            1,
            "QiCeJi must mark target used for this turn"
        );
        let heal_in_after_first = sim.u(tgt).get_temp(BuffKind::HealInDebuff);
        if heal_in_after_first > 0.0 {
            saw_trigger = true;
            // Second debuff on same target in same turn must NOT re-trigger QiCeJi.
            sim.apply_nonctrl_debuff(src, tgt, BuffKind::AtkDebuff, 10.0, 1);
            assert!(
                (sim.u(tgt).get_temp(BuffKind::HealInDebuff) - heal_in_after_first).abs() < 1e-6,
                "QiCeJi must trigger at most once per target per turn"
            );
            assert!(sim.u(tgt).has_dot(), "QiCeJi should apply a DOT on trigger");
            break;
        }
    }
    assert!(saw_trigger, "QiCeJi should trigger within 20 seeds (p=0.75)");
}

#[test]
fn dot_base_rate_matches_official_065() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();
    let mut rng_tick = FastRng::seed_from_u64(2026);
    let mut rng_ref = FastRng::seed_from_u64(2026);
    let mut sim_tick = BattleSim::new(&data, &t0, &t1, &mut rng_tick);
    let mut sim_ref = BattleSim::new(&data, &t0, &t1, &mut rng_ref);

    let tgt = URef { side: 1, idx: 0 };
    for sim in [&mut sim_tick, &mut sim_ref] {
        sim.turn = 2;
        sim.um(URef { side: 0, idx: 0 }).crit_rate_perm = -1.0;
        sim.um(tgt).dodge_perm = -1.0;
        sim.um(tgt).hp = 9000.0;
        sim.um(tgt).yaoshi_turns = 0;
        sim.um(tgt).set_ctrl(CtrlType::QieZhan, 2);
        sim.um(tgt).clear_dots();
    }

    sim_tick.um(tgt).set_dot(DotType::ZhuoShao, 2, 0, 0);
    let mut order = Pool::new();
    order.push(tgt);
    sim_tick.run_normal_phase(order);
    let tick_dmg = 9000.0 - sim_tick.u(tgt).hp;

    let ref_dmg = sim_ref.deal_damage(URef { side: 0, idx: 0 }, tgt, 0.65, DmgParams::dot(DmgType::Int));
    assert!(tick_dmg > 0.0);
    assert!(
        (tick_dmg - ref_dmg).abs() < 1e-6,
        "DOT tick should match official 0.65 rate: tick={tick_dmg}, ref={ref_dmg}"
    );
}

#[test]
fn weizhigonggu_heals_on_phys_or_int_damage() {
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::XiaHouDun, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::XiaHouYuan, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::CaoRen, Pos::Back, 1, Troop::Qi),
    ];
    let t1 = [
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];

    let mut healed_count = 0usize;
    for seed in 1..=60u64 {
        let mut rng = FastRng::seed_from_u64(seed);
        let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
        sim.setup_battle();
        let xhd = URef { side: 0, idx: 0 };
        let enemy = URef { side: 1, idx: 0 };
        assert!(sim.is_bond_member(xhd, crate::ids::BondId::WeiZhiGongGu));
        sim.um(xhd).hp = 5000.0;
        sim.um(xhd).wounded = 4000.0;
        sim.um(enemy).dodge_perm = -1.0;

        let dmg = sim.deal_damage(xhd, enemy, 0.30, DmgParams::normal(0.0));
        assert!(dmg > 0.0);
        if sim.u(xhd).hp > 5000.0 {
            healed_count += 1;
        }
    }
    assert!(
        healed_count > 0 && healed_count < 60,
        "WeiZhiGongGu should probabilistically heal (~15%): healed {healed_count}/60"
    );
}

#[test]
fn initial_qualities_and_treasure_prob_table_loaded() {
    let data = load_game_data();
    assert_eq!(data.hero(HeroId::ZhaoYun).initial_quality, Quality::Orange);
    assert_eq!(data.hero(HeroId::MaDai).initial_quality, Quality::Purple);
    assert_eq!(data.hero(HeroId::NiuJin).initial_quality, Quality::Blue);
    assert_eq!(data.hero(HeroId::NiuJin).cost, 1);

    let myd = data.treasure(TreasureId::MingYueDang);
    assert_eq!(myd.initial_quality, Quality::Purple);
    assert!((myd.prob_by_q[Quality::Purple as usize] - 0.38).abs() < 1e-6);
    assert!((myd.prob_by_q[Quality::Orange as usize] - 0.59).abs() < 1e-6);

    let fjs = data.treasure(TreasureId::FuJiangSuo);
    assert_eq!(fjs.initial_quality, Quality::Blue);
    assert!((fjs.prob_by_q[Quality::Blue as usize] - 0.28).abs() < 1e-6);
    assert!((fjs.prob_by_q[Quality::Purple as usize] - 0.35).abs() < 1e-6);
    assert!((fjs.prob_by_q[Quality::Orange as usize] - 0.50).abs() < 1e-6);

    // 马矟 (full_game) vs 马槊 (treasure_skills_113) alias matching
    let ms = data.treasure(TreasureId::MaShuo);
    assert_eq!(ms.initial_quality, Quality::Blue);
    assert!((ms.prob_by_q[Quality::Orange as usize] - 1.0).abs() < 1e-6);
}

#[test]
fn hero_promotion_updates_cost_stats_and_madai_skill() {
    let mut data = load_game_data();
    // 蓝→紫→橙：牛金御值 1 -> 2 -> 4，基础武力 66 -> 74 -> 82
    assert_eq!(data.hero(HeroId::NiuJin).cost, 1);
    data.set_hero_quality(HeroId::NiuJin, Quality::Purple);
    assert_eq!(data.hero(HeroId::NiuJin).cost, 2);
    assert!((data.hero(HeroId::NiuJin).b_atk - 74.0).abs() < 1e-6);
    data.set_hero_quality(HeroId::NiuJin, Quality::Orange);
    assert_eq!(data.hero(HeroId::NiuJin).cost, 4);
    assert!((data.hero(HeroId::NiuJin).b_atk - 82.0).abs() < 1e-6);

    // 紫将不可降级至蓝
    data.set_hero_quality(HeroId::MaDai, Quality::Blue);
    assert_eq!(data.hero(HeroId::MaDai).cur_quality, Quality::Purple);

    // 马岱紫档 vs 升橙档：概率 40%->50%、连击 25%->35%、抵御 1->2
    let t0_p = [
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi),
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    let t0_o = [
        plain_spec(HeroId::MaDai, Pos::Back, 1, Troop::Qi).with_quality(Quality::Orange),
        plain_spec(HeroId::GuanPing, Pos::Front, 1, Troop::Qiang),
        plain_spec(HeroId::MaLiang, Pos::Back, 1, Troop::Gong),
    ];
    let (_, t1) = plain_teams();
    let mut rng1 = FastRng::seed_from_u64(7);
    let mut sim_p = BattleSim::new(&data, &t0_p, &t1, &mut rng1);
    let mut rng2 = FastRng::seed_from_u64(7);
    let mut sim_o = BattleSim::new(&data, &t0_o, &t1, &mut rng2);

    let md = URef { side: 0, idx: 0 };
    assert_eq!(sim_p._hero_innate_active_spec(md), Some((0.40, false)));
    assert_eq!(sim_o._hero_innate_active_spec(md), Some((0.50, false)));
    sim_p._cast_innate_active(md);
    sim_o._cast_innate_active(md);
    assert_eq!(sim_p.u(md).resist_stacks, 1);
    assert_eq!(sim_o.u(md).resist_stacks, 2);
    assert!((sim_p.u(md).get_temp(BuffKind::Combo) - 0.25).abs() < 1e-6);
    assert!((sim_o.u(md).get_temp(BuffKind::Combo) - 0.35).abs() < 1e-6);
}

#[test]
fn treasure_gold_upgrade_changes_prob_and_effects() {
    let data_blue = load_game_data();
    let mut data_purple = load_game_data();
    let mut data_gold = load_game_data();

    data_purple.set_treasure_quality(TreasureId::TongTianGuan, Quality::Purple);
    data_gold.set_treasure_quality(TreasureId::TongTianGuan, Quality::Orange);
    data_gold.set_treasure_quality(TreasureId::SunZiCanPian, Quality::Orange);
    data_gold.set_treasure_quality(TreasureId::FuJiangSuo, Quality::Orange);
    assert!((data_blue.treasure(TreasureId::FuJiangSuo).prob - 0.28).abs() < 1e-6);
    assert!((data_gold.treasure(TreasureId::FuJiangSuo).prob - 0.50).abs() < 1e-6);

    let (mut t0, t1) = plain_teams();
    t0[0].treasures = [TreasureId::TongTianGuan, TreasureId::SunZiCanPian];
    t0[0].treasure_len = 2;

    let mut rng_b = FastRng::seed_from_u64(99);
    let mut sim_b = BattleSim::new(&data_blue, &t0, &t1, &mut rng_b);
    sim_b.setup_battle();
    let mut rng_p = FastRng::seed_from_u64(99);
    let mut sim_p = BattleSim::new(&data_purple, &t0, &t1, &mut rng_p);
    sim_p.setup_battle();
    let mut rng_o = FastRng::seed_from_u64(99);
    let mut sim_o = BattleSim::new(&data_gold, &t0, &t1, &mut rng_o);
    sim_o.setup_battle();

    let u0 = URef { side: 0, idx: 0 };
    let e0 = URef { side: 1, idx: 0 };
    // 通天冠蓝 +16.0 / 紫 +22.5 (+6.5) / 橙 +32.0 (+16.0)（扣除队友李典同源加成）
    assert!((sim_p.u(u0).perm_atk - sim_b.u(u0).perm_atk - 6.5).abs() < 1e-6);
    assert!((sim_o.u(u0).perm_atk - sim_b.u(u0).perm_atk - 16.0).abs() < 1e-6);
    // 孙子残篇紫 -30 vs 橙 -48
    assert!((sim_p.u(e0).get_temp(BuffKind::IntDebuff) - 30.0).abs() < 1e-6);
    assert!((sim_o.u(e0).get_temp(BuffKind::IntDebuff) - 48.0).abs() < 1e-6);
}

#[test]
fn roster_json_optional_quality_field_parses_and_clamps() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let full_game = manifest_dir
        .join("..")
        .join("data")
        .join("game")
        .join("full_game_data.json");
    let tmp_roster = std::env::temp_dir().join("tri_contry_quality_test_roster.json");
    let content = r#"{
        "meta": { "cost_cap": 18 },
        "owned_heroes": [
            { "name": "牛金", "red": 0, "level": 41, "quality": "金" },
            { "name": "马岱", "red": 0, "level": 41, "quality": "蓝" },
            { "name": "赵云", "red": 0, "level": 41 }
        ],
        "owned_treasures": [
            { "name": "缚将索", "level": 10, "quality": "紫" },
            { "name": "战国策", "level": 10, "quality": "橙" },
            { "name": "古锭刀", "level": 10 }
        ]
    }"#;
    std::fs::write(&tmp_roster, content).expect("write temp roster");
    let data = GameData::load(&full_game, &tmp_roster).expect("load roster with quality");
    let _ = std::fs::remove_file(&tmp_roster);

    assert_eq!(data.hero(HeroId::NiuJin).cur_quality, Quality::Orange);
    assert_eq!(data.hero(HeroId::NiuJin).cost, 4);
    assert_eq!(data.hero(HeroId::MaDai).cur_quality, Quality::Purple); // clamped >= initial
    assert_eq!(data.hero(HeroId::ZhaoYun).cur_quality, Quality::Orange);

    assert_eq!(
        data.treasure(TreasureId::FuJiangSuo).cur_quality,
        Quality::Purple
    );
    assert!((data.treasure(TreasureId::FuJiangSuo).prob - 0.35).abs() < 1e-6);
    assert_eq!(
        data.treasure(TreasureId::ZhanGuoCe).cur_quality,
        Quality::Orange
    );
    assert!((data.treasure(TreasureId::ZhanGuoCe).prob - 0.50).abs() < 1e-6);
    assert_eq!(
        data.treasure(TreasureId::GuDingDao).cur_quality,
        Quality::Orange
    );
}

#[test]
fn stat_scale_matches_battle_logs_and_langjiangyin_attenuates() {
    // Verified against game_rules_doc.txt, battle_log_2.txt, and battle_log_5.txt (<= 0.05%).
    assert!((0.12 * stat_scale(199.1) - 0.126).abs() < 0.001); // 遁甲天书 (log_doc)
    assert!((0.12 * stat_scale(282.7) - 0.154).abs() < 0.001); // 遁甲天书 (log2)
    assert!((0.126 * stat_scale(348.9) - 0.185).abs() < 0.001); // 遁甲天书 step1 (log5)
    assert!((0.16 * stat_scale(199.1) - 0.169).abs() < 0.001); // 灵枢九针 (log_doc)
    assert!((0.16 * stat_scale(372.9) - 0.246).abs() < 0.001); // 灵枢九针 (log5)
    assert!((0.08 * stat_scale(363.4) - 0.121).abs() < 0.001); // 铁脊蛇矛 (log5)
    assert!((0.1352 * stat_scale(215.4) - 0.149).abs() < 0.001); // 吴都督印 step1 (log_doc)
    assert!((0.25 * stat_scale(154.1) - 0.232).abs() < 0.001); // 郎将印衰减 (log5)

    // Extreme negative stat clamps safely above zero.
    assert!((stat_scale(-1000.0) - 0.10).abs() < 1e-9);

    // End-to-end LangJiangYin attenuation check when holder defense < 180.
    let data = load_game_data();
    let (mut t0, t1) = plain_teams();
    t0[0].treasures[0] = TreasureId::LangJiangYin;
    t0[0].treasure_len = 1;
    let mut rng = FastRng::seed_from_u64(7);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
    let holder = URef { side: 0, idx: 0 };
    sim.um(holder).base_def = 154.1;
    sim.um(holder).perm_def = 0.0;
    sim._treasure_setup_battle(holder, 1);

    let total_heal_in_debuff: f64 = sim.teams[1].iter().map(|u| -u.heal_in_perm).sum();
    assert!(
        (total_heal_in_debuff - 0.232).abs() < 0.002,
        "LangJiangYin should attenuate below 25% when def=154.1: got {total_heal_in_debuff}"
    );
}

#[test]
fn fuzhoutiebian_scales_phys_attack_with_defense_not_atk() {
    let data = load_game_data();
    let (t0, t1) = plain_teams();
    let measure = |atk: f64, def: f64| -> f64 {
        let mut rng = FastRng::seed_from_u64(42);
        let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
        let src = URef { side: 0, idx: 0 };
        let ally = URef { side: 0, idx: 1 };
        let front_only = URef { side: 0, idx: 2 };
        sim.um(src).pos = Pos::Back;
        sim.um(ally).pos = Pos::Front;
        sim.um(front_only).pos = Pos::Back;
        sim.um(src).base_atk = atk;
        sim.um(src).perm_atk = 0.0;
        sim.um(src).base_def = def;
        sim.um(src).perm_def = 0.0;
        sim.um(src).crit_rate_perm = -1.0;
        sim.um(ally).dodge_perm = -1.0;
        sim.um(ally).hp = 9000.0;
        sim._exec_active_treasure(src, TreasureId::FuZhouTieBian, false);
        9000.0 - sim.u(ally).hp
    };

    let low_def_high_atk = measure(450.0, 120.0);
    let high_def_low_atk = measure(120.0, 450.0);
    assert!(
        high_def_low_atk > low_def_high_atk * 1.4,
        "FuZhouTieBian must scale damage with defense, not atk: low_def_high_atk={low_def_high_atk}, high_def_low_atk={high_def_low_atk}"
    );
}

#[test]
fn hero_stat_scale_matches_liru_and_xiaoqiao_logs() {
    // 李儒 郿坞献计: game_rules_doc.txt int=333.3 -> steal=7.1
    assert!((5.0 * stat_scale(333.3) - 7.1).abs() < 0.05);
    // 小乔 合欢结: battle_log_5.txt int≈300 -> dr_debuff=36%
    assert!((0.27 * stat_scale(300.0) - 0.36).abs() < 0.002);
    // 小乔 晓风残月: battle_log_5.txt int≈290 -> prob_bonus=6.5%
    assert!((0.05 * stat_scale(290.0) - 0.065).abs() < 0.002);

    // Verify LiRu setup_battle actually uses unified stat_scale.
    let data = load_game_data();
    let t0 = [
        plain_spec(HeroId::LiRu, Pos::Back, 2, Troop::Gong),
        plain_spec(HeroId::CaoRen, Pos::Front, 1, Troop::Qi),
        plain_spec(HeroId::YuJin, Pos::Back, 1, Troop::Qiang),
    ];
    let t1 = plain_teams().1;
    let mut rng = FastRng::seed_from_u64(19);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
    let lr = URef { side: 0, idx: 0 };
    let e0 = URef { side: 1, idx: 0 };
    let def_before = sim.u(e0).perm_def;
    sim.um(lr).base_int = 333.3;
    sim.um(lr).perm_int = 0.0;
    sim._hero_setup_battle(lr, 0, 1);
    let stolen = def_before - sim.u(e0).perm_def;
    assert!(
        (stolen - 7.13).abs() < 0.05,
        "LiRu steal at int=333.3 should match log (~7.1): got {stolen}"
    );
}

#[test]
fn shikuishoudai_debuff_respects_wuxie_cleanse_and_increases_phys_dmg() {
    assert!(BuffKind::PhysDmgDownDebuff.is_debuff());
    assert!(BuffKind::PhysDmgDownDebuff.is_keji_blocked());

    let data = load_game_data();
    let (mut t0, t1) = plain_teams();
    t0[0].treasures[0] = TreasureId::ShiKuiShouDai;
    t0[0].treasure_len = 1;
    let mut rng = FastRng::seed_from_u64(23);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);
    let src = URef { side: 0, idx: 0 };
    let tgt = URef { side: 1, idx: 0 };
    sim.um(src).crit_rate_perm = -1.0;
    sim.um(tgt).dodge_perm = -1.0;

    // 1. Blocked by wuxie.
    sim.um(tgt).wuxie_turns = 1;
    sim._treasure_on_charge_success(src, tgt);
    assert_eq!(sim.u(tgt).get_temp(BuffKind::PhysDmgDownDebuff), 0.0);

    // 2. Applies cleanly once wuxie expires and increases physical damage taken.
    sim.um(tgt).wuxie_turns = 0;
    let base_dmg = sim.deal_damage(src, tgt, 1.0, DmgParams::skill(DmgType::Phys));
    sim._treasure_on_charge_success(src, tgt);
    assert!(sim.u(tgt).get_temp(BuffKind::PhysDmgDownDebuff) > 0.0);
    let debuffed_dmg = sim.deal_damage(src, tgt, 1.0, DmgParams::skill(DmgType::Phys));
    assert!(
        debuffed_dmg > base_dmg * 1.04,
        "PhysDmgDownDebuff should raise phys damage taken: base={base_dmg}, debuffed={debuffed_dmg}"
    );

    // 3. Cleansable by cleanse(..., false).
    let removed = sim.um(tgt).cleanse(4, false);
    assert!(removed >= 1);
    assert_eq!(sim.u(tgt).get_temp(BuffKind::PhysDmgDownDebuff), 0.0);
}

#[test]
fn heal_formula_matches_battle_logs_and_treasures_use_base_lv10() {
    let data = load_game_data();
    let (mut t0, t1) = plain_teams();
    t0[0].treasures[0] = TreasureId::TaiPingYaoShu;
    t0[0].treasures[1] = TreasureId::XieZhiGuan;
    t0[0].treasure_len = 2;
    let mut rng = FastRng::seed_from_u64(31);
    let mut sim = BattleSim::new(&data, &t0, &t1, &mut rng);

    let src = URef { side: 0, idx: 0 };
    let tgt = URef { side: 0, idx: 1 };

    // Verify 4 clean full-HP battle-log heal points match within ±3% using stat_scale.
    let cases = [
        (7838.0, 348.9, 3.80, 0.00, 1904.0), // log5 貂蝉 惊鸿披帛
        (7853.0, 348.9, 1.50, 0.00, 779.0),  // log5 貂蝉 夜研铃
        (8189.0, 372.9, 1.50, 0.00, 806.0),  // log5 华佗 灵枢九针
        (7700.0, 282.7, 0.728, 0.10, 350.0), // log2 华佗 博雅爵 (+10% 虚怀若谷)
    ];
    for (hp, intel, rate, heal_out, expected) in cases {
        sim.um(src).hp = hp;
        sim.um(src).base_int = intel;
        sim.um(src).perm_int = 0.0;
        sim.um(src).heal_out_perm = heal_out;
        sim.um(tgt).hp = 3000.0;
        sim.um(tgt).wounded = 6000.0;
        sim.um(tgt).heal_in_perm = 0.0;
        let actual = sim.apply_heal(src, tgt, rate, StatType::Int, false, 0.0);
        let rel = (actual - expected).abs() / expected;
        assert!(
            rel < 0.03,
            "heal mismatch for hp={hp}, int={intel}, rate={rate}: got={actual:.1}, expected={expected}"
        );
    }

    // Verify base_lv10 normalization on TaiPingYaoShu (+5), XieZhiGuan (+12%), KongQueYuShan (-12%).
    let mut rng2 = FastRng::seed_from_u64(32);
    let mut sim2 = BattleSim::new(&data, &t0, &t1, &mut rng2);
    let u0 = URef { side: 0, idx: 0 };
    sim2.um(u0).perm_int = 0.0;
    sim2.um(u0).perm_def = 0.0;
    sim2.um(u0).dmg_down_perm = 0.0;
    sim2._apply_treasure_prebattle(u0);
    assert!((sim2.u(u0).perm_int - 5.0).abs() < 1e-6);
    assert!((sim2.u(u0).perm_def - 5.0).abs() < 1e-6);
    assert!((sim2.u(u0).dmg_down_perm - 0.12).abs() < 1e-6);

    let e0 = URef { side: 1, idx: 0 };
    sim2.um(e0).kongque_debuff = 1;
    let mut dd = 0.0;
    sim2._treasure_int_dmg_down_state_tgt(e0, &mut dd);
    assert!((dd - (-0.12)).abs() < 1e-6);
}


