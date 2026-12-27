mod data;
mod engine;
mod ids;
mod meta;
mod optimizer;
mod rng;

use clap::{Parser, Subcommand};
use data::GameData;
use engine::UnitSpec;
use meta::{build_official_gauntlet, evaluate_team};
use optimizer::{
    format_team, run_solve_global, run_solve_strict, StrictConfig, StrictOutputJson,
};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Parser)]
#[command(name = "tri_contry_sim")]
#[command(about = "《新三国·荣耀再起》高性能 Rust 战斗模拟与多队配将优化器")]
struct Cli {
    /// 全量图鉴 JSON 路径
    #[arg(long, default_value = "data/game/full_game_data.json")]
    full_game: PathBuf,

    /// 个人卡池 JSON 路径
    #[arg(long, default_value = "personal/my_roster_data.json")]
    my_roster: PathBuf,

    /// 靶场敌方统一红度 (默认 1 红)
    #[arg(long, default_value_t = 1)]
    enemy_red: u8,

    /// 并行线程数 (0 = 自动全部核心)
    #[arg(long, default_value_t = 0)]
    threads: usize,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 零妥协逐队封顶求解器（输出标准 JSON）
    SolveStrict {
        /// 求解队数 (默认 4，可设为 5)
        #[arg(long, default_value_t = 4)]
        slots: usize,
        /// 初筛每个对手模拟场数 (默认 25 = 450场/队)
        #[arg(long, default_value_t = 25)]
        n_screen: usize,
        /// 坐标下降精调每个对手场数 (默认 24)
        #[arg(long, default_value_t = 24)]
        n_opt: usize,
        /// 精调后复核每个对手场数 (默认 120 = 2160场/队)
        #[arg(long, default_value_t = 120)]
        n_ver: usize,
        /// 最终锁定每队复核场数 (默认 250 = 4500场/队)
        #[arg(long, default_value_t = 250)]
        n_final: usize,
        /// 搜索全部已拥有武将（默认仅搜索核心候选）
        #[arg(long)]
        all_heroes: bool,
        /// 坐标下降遍历全部剩余已拥有宝物（默认按定位过滤）
        #[arg(long)]
        full_treasures: bool,
        /// 输出 JSON 路径
        #[arg(
            short,
            long,
            default_value = "personal/results/sim_results_strict_v42_rust.json"
        )]
        output: PathBuf,
    },

    /// 全局多队共存 Beam Search 优化器（突破逐队贪心局部最优）
    SolveGlobal {
        /// 求解队数 (默认 4 或 5)
        #[arg(long, default_value_t = 4)]
        slots: usize,
        /// Beam 宽度 (默认 6)
        #[arg(long, default_value_t = 6)]
        beam: usize,
        #[arg(long, default_value_t = 20)]
        n_screen: usize,
        #[arg(long, default_value_t = 20)]
        n_opt: usize,
        #[arg(long, default_value_t = 100)]
        n_ver: usize,
        #[arg(long, default_value_t = 250)]
        n_final: usize,
        #[arg(long)]
        all_heroes: bool,
        #[arg(long)]
        full_treasures: bool,
        #[arg(
            short,
            long,
            default_value = "personal/results/sim_results_global_v42_rust.json"
        )]
        output: PathBuf,
    },

    /// 基准回归校验：读取已有结果 JSON，用当前引擎高样本量重跑并逐队对比差值
    VerifyParity {
        /// 基准结果 JSON 路径
        #[arg(
            long,
            default_value = "personal/results/sim_results_strict_v42_official18.json"
        )]
        baseline: PathBuf,
        /// 每个对手模拟场数 (默认 500 = 9000场/队)
        #[arg(long, default_value_t = 500)]
        n_per_opp: usize,
    },

    /// 性能基准测试：单核与满核吞吐量 (battles/sec)
    Bench {
        /// 每个对手模拟场数 (默认 500 = 9000场)
        #[arg(long, default_value_t = 500)]
        n_per_opp: usize,
        /// 并行评估次数 (默认 32)
        #[arg(long, default_value_t = 32)]
        repeats: usize,
    },
}

fn main() {
    let cli = Cli::parse();
    if cli.threads > 0 {
        rayon::ThreadPoolBuilder::new()
            .num_threads(cli.threads)
            .build_global()
            .expect("Failed to configure rayon thread pool");
    }

    let data = GameData::load(&cli.full_game, &cli.my_roster).unwrap_or_else(|e| {
        eprintln!("加载数据失败: {}", e);
        std::process::exit(1);
    });
    let gauntlet = build_official_gauntlet(cli.enemy_red);

    match cli.command {
        Commands::SolveStrict {
            slots,
            n_screen,
            n_opt,
            n_ver,
            n_final,
            all_heroes,
            full_treasures,
            output,
        } => {
            let cfg = StrictConfig {
                slots,
                n_screen,
                n_opt,
                n_ver,
                n_final,
                all_heroes,
                full_treasures,
            };
            let out = run_solve_strict(&data, &gauntlet, &cfg);
            let json = serde_json::to_string_pretty(&out).expect("Failed to serialize JSON");
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).expect("Failed to create output directory");
                }
            }
            fs::write(&output, json).expect("Failed to write output JSON");
            println!("\n结果已保存至 {}", output.display());
        }

        Commands::SolveGlobal {
            slots,
            beam,
            n_screen,
            n_opt,
            n_ver,
            n_final,
            all_heroes,
            full_treasures,
            output,
        } => {
            let cfg = StrictConfig {
                slots,
                n_screen,
                n_opt,
                n_ver,
                n_final,
                all_heroes,
                full_treasures,
            };
            let out = run_solve_global(&data, &gauntlet, &cfg, beam);
            let json = serde_json::to_string_pretty(&out).expect("Failed to serialize JSON");
            if let Some(parent) = output.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).expect("Failed to create output directory");
                }
            }
            fs::write(&output, json).expect("Failed to write output JSON");
            println!("\n结果已保存至 {}", output.display());
        }

        Commands::VerifyParity {
            baseline,
            n_per_opp,
        } => {
            let s = fs::read_to_string(&baseline).expect("Failed to read baseline JSON");
            let base: StrictOutputJson =
                serde_json::from_str(&s).expect("Failed to parse baseline JSON");
            println!(
                "========== 【Rust vs Python 引擎精准对齐校验 (n={}/对手 = {}场/队)】 ==========",
                n_per_opp,
                n_per_opp * gauntlet.len()
            );
            let t0 = Instant::now();
            for item in &base.locked_teams {
                let tm: [UnitSpec; 3] = [
                    UnitSpec::from_json(&item.team[0], &data).unwrap(),
                    UnitSpec::from_json(&item.team[1], &data).unwrap(),
                    UnitSpec::from_json(&item.team[2], &data).unwrap(),
                ];
                let r = evaluate_team(&data, &tm, &gauntlet, n_per_opp, 77777 + item.slot as u64);
                let py = &item.res;
                println!("\n[第 {} 队] {}", item.slot, format_team(&data, &tm));
                println!(
                    "  Python: 战力={:5.2}% | 胜={:5.2}% 平={:5.2}% | 剩={:5.2}% | 战损={:.3}",
                    py.avg_score * 100.0,
                    py.avg_win * 100.0,
                    py.avg_draw * 100.0,
                    py.avg_hp0 * 100.0,
                    py.avg_exchange
                );
                println!(
                    "  Rust  : 战力={:5.2}% | 胜={:5.2}% 平={:5.2}% | 剩={:5.2}% | 战损={:.3}",
                    r.avg_score * 100.0,
                    r.avg_win * 100.0,
                    r.avg_draw * 100.0,
                    r.avg_hp0 * 100.0,
                    r.avg_exchange
                );
                println!(
                    "  差值  : 战力={:+.2}% | 胜={:+.2}% 平={:+.2}% | 剩={:+.2}% | 战损={:+.3}",
                    (r.avg_score - py.avg_score) * 100.0,
                    (r.avg_win - py.avg_win) * 100.0,
                    (r.avg_draw - py.avg_draw) * 100.0,
                    (r.avg_hp0 - py.avg_hp0) * 100.0,
                    r.avg_exchange - py.avg_exchange
                );
                // Show max per-opp win diff
                let mut max_opp_diff = 0.0f64;
                let mut max_opp_name = String::new();
                for (oname, py_m) in &py.per_opp {
                    if let Some(rs_m) = r.per_opp.get(oname) {
                        let d = (rs_m.win - py_m.win).abs();
                        if d > max_opp_diff {
                            max_opp_diff = d;
                            max_opp_name = format!(
                                "{} (Py={:.1}%, Rs={:.1}%)",
                                oname,
                                py_m.win * 100.0,
                                rs_m.win * 100.0
                            );
                        }
                    }
                }
                println!("  最大单对手胜率差: {:.2}% -> {}", max_opp_diff * 100.0, max_opp_name);
            }
            let total_battles = base.locked_teams.len() * n_per_opp * gauntlet.len();
            let dt = t0.elapsed().as_secs_f64();
            println!(
                "\n单线程总计模拟 {} 场，耗时 {:.3}s ({:.0} battles/sec)",
                total_battles,
                dt,
                (total_battles as f64) / dt
            );
        }

        Commands::Bench { n_per_opp, repeats } => {
            use ids::{HeroId as H, Pos as P, TreasureId as T, Troop as Tr};
            use rayon::prelude::*;
            let sample_team = [
                UnitSpec::new(H::ZhaoYun, P::Front, 2, T::ShuangRenKuangJian, T::DaHanZongQinPu, Tr::Qi),
                UnitSpec::new(H::MaChao, P::Back, 1, T::LangJiangYin, T::GuDingDao, Tr::Qi),
                UnitSpec::new(H::GuanYu, P::Back, 1, T::QingLongYanYueDao, T::SunZiCanPian, Tr::Qi),
            ];
            let single_battles = n_per_opp * gauntlet.len();
            let t1 = Instant::now();
            let r1 = evaluate_team(&data, &sample_team, &gauntlet, n_per_opp, 12345);
            let dt1 = t1.elapsed().as_secs_f64();
            println!(
                "单核基准: {} 场耗时 {:.4}s => {:.0} battles/sec (score={:.2}%)",
                single_battles,
                dt1,
                (single_battles as f64) / dt1,
                r1.avg_score * 100.0
            );

            let par_battles = repeats * single_battles;
            let t2 = Instant::now();
            let scores: Vec<f64> = (0..repeats)
                .into_par_iter()
                .map(|i| {
                    evaluate_team(&data, &sample_team, &gauntlet, n_per_opp, 12345 + i as u64)
                        .avg_score
                })
                .collect();
            let dt2 = t2.elapsed().as_secs_f64();
            let mean_sc = scores.iter().sum::<f64>() / (scores.len() as f64);
            println!(
                "多核({}线程)基准: {} 场耗时 {:.4}s => {:.0} battles/sec (mean_score={:.2}%)",
                rayon::current_num_threads(),
                par_battles,
                dt2,
                (par_battles as f64) / dt2,
                mean_sc * 100.0
            );
        }
    }
}
