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
    format_team, print_available_rules, run_solve_global, run_solve_strict, HardRule, RuleSet,
    StrictConfig, StrictOutputJson,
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

#[derive(clap::Args, Clone, Debug)]
struct RuleArgs {
    /// 宽搜索一键预设：关闭阵营与输出白名单过滤，并加大候选池与轮数（保留御值上限，除非同时禁用 cost-cap）
    #[arg(long, default_value_t = false)]
    broad: bool,
    /// 不启用默认规则包（从空规则包起步，可配合 --enable-rule 按需开启）
    #[arg(long, default_value_t = false)]
    no_default_rules: bool,
    /// 显式开启指定硬性规则（可重复传参；支持 all / default 或 `list-rules` 中的规则名）
    #[arg(long = "enable-rule")]
    enable_rules: Vec<String>,
    /// 显式关闭指定硬性规则（可重复传参；支持 all / default 或 `list-rules` 中的规则名）
    #[arg(long = "disable-rule")]
    disable_rules: Vec<String>,
    /// 关闭御值上限过滤 (cost-cap)
    #[arg(long, default_value_t = false)]
    no_cost_cap: bool,
    /// 关闭阵营协同过滤（允许无阵营加成的混编队，兼容别名 --allow-mixed）
    #[arg(long, alias = "allow-mixed", default_value_t = false)]
    no_faction_filter: bool,
    /// 关闭输出位白名单过滤（跳过 is_carry_hero 检查，兼容别名 --allow-no-carry）
    #[arg(long, alias = "allow-no-carry", default_value_t = false)]
    no_carry_filter: bool,
}

impl RuleArgs {
    fn build_rule_set(&self) -> Result<RuleSet, String> {
        let mut rules = if self.no_default_rules {
            RuleSet::empty()
        } else {
            RuleSet::default_pack()
        };
        if self.broad {
            rules.set(HardRule::FactionSynergy, false);
            rules.set(HardRule::CarryHero, false);
        }
        if self.no_cost_cap {
            rules.set(HardRule::CostCap, false);
        }
        if self.no_faction_filter {
            rules.set(HardRule::FactionSynergy, false);
        }
        if self.no_carry_filter {
            rules.set(HardRule::CarryHero, false);
        }
        for key in &self.disable_rules {
            rules.apply_spec(key, false)?;
        }
        for key in &self.enable_rules {
            rules.apply_spec(key, true)?;
        }
        Ok(rules)
    }
}

#[derive(Subcommand)]
enum Commands {
    /// 列出全部可配置硬性筛选规则及是否属于默认规则包
    ListRules,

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
        #[command(flatten)]
        rule_args: RuleArgs,
        /// 覆盖每槽位初筛后进入精调的候选数 (0 = 默认)
        #[arg(long, default_value_t = 0)]
        refine_top: usize,
        /// 单队宝物坐标下降最大轮数 (0 = 默认 3)
        #[arg(long, default_value_t = 0)]
        opt_passes: usize,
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
        #[command(flatten)]
        rule_args: RuleArgs,
        /// Beam 每层展开候选数 (0 = 默认)
        #[arg(long, default_value_t = 0)]
        branch_expand: usize,
        /// Beam 每分支进入精调的候选数 (0 = 默认)
        #[arg(long, default_value_t = 0)]
        refine_k: usize,
        /// 单队宝物坐标下降最大轮数 (0 = 默认 3)
        #[arg(long, default_value_t = 0)]
        opt_passes: usize,
        /// 输出 JSON 路径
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
    if matches!(cli.command, Commands::ListRules) {
        print_available_rules();
        return;
    }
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
        Commands::ListRules => unreachable!(),

        Commands::SolveStrict {
            slots,
            n_screen,
            n_opt,
            n_ver,
            n_final,
            rule_args,
            refine_top,
            opt_passes,
            output,
        } => {
            let rules = rule_args.build_rule_set().unwrap_or_else(|e| {
                eprintln!("规则参数错误: {}", e);
                std::process::exit(2);
            });
            let cfg = StrictConfig {
                slots,
                n_screen,
                n_opt,
                n_ver,
                n_final,
                rules,
                use_default_pack: !rule_args.no_default_rules,
                refine_top: if refine_top > 0 {
                    refine_top
                } else if rule_args.broad {
                    120
                } else {
                    0
                },
                opt_passes: if opt_passes > 0 { opt_passes } else { 3 },
                branch_expand: 0,
                refine_k: 0,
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
            rule_args,
            branch_expand,
            refine_k,
            opt_passes,
            output,
        } => {
            let rules = rule_args.build_rule_set().unwrap_or_else(|e| {
                eprintln!("规则参数错误: {}", e);
                std::process::exit(2);
            });
            let cfg = StrictConfig {
                slots,
                n_screen,
                n_opt,
                n_ver,
                n_final,
                rules,
                use_default_pack: !rule_args.no_default_rules,
                refine_top: 0,
                opt_passes: if opt_passes > 0 { opt_passes } else { 3 },
                branch_expand: if branch_expand > 0 {
                    branch_expand
                } else if rule_args.broad {
                    24
                } else {
                    0
                },
                refine_k: if refine_k > 0 {
                    refine_k
                } else if rule_args.broad {
                    16
                } else {
                    0
                },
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
