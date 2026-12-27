# 《新三国·荣耀再起》Rust 战斗模拟与多队配将优化器

高性能纯 Rust 战斗模拟与多队配将优化工具，支持多核并行评估、逐队贪心封顶（`solve-strict`）、全局多队 Beam Search（`solve-global`）与基准回归校验（`verify-parity`）。

> 本仓库仅包含引擎代码与全服通用游戏数据；**个人卡池、配将报告与模拟输出目录 `personal/` 已默认加入 `.gitignore`，不会同步至 GitHub。**

## 目录结构

```text
tri_contry/
├── rust_sim/                    # 核心 Rust 模拟器与优化器（无外部运行时依赖）
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── src/
├── data/
│   ├── game/                    # 全服通用游戏数据（可公开）
│   │   ├── full_game_data.json  # 79 将（含 v1.0.7.278 真实 1 级四维与修正兵种）/ 113 宝 / 54 缘分
│   │   ├── 全量武将与宝物图鉴汇总（79将+192宝+54缘分）.md
│   │   └── 新三国荣耀再起_全图鉴汇总表_分享版_20261219.xlsx
│   └── personal.example.json    # 个人卡池 JSON 模板
├── docs/                        # 机制拆解规则与校准用公开战报
│   ├── game_rules_doc.txt
│   └── battle_logs/
└── personal/                    # 本地私有目录（已 .gitignore）
    ├── my_roster_data.json      # 个人卡池（从 data/personal.example.json 复制创建）
    ├── reports/                 # 个人配将报告与文档
    └── results/                 # 模拟输出 JSON
```

## 快速开始

### 1. 准备个人卡池文件

```bash
mkdir -p personal/results
cp data/personal.example.json personal/my_roster_data.json
# 编辑 personal/my_roster_data.json，填入你已拥有的武将、红度、等级与宝物
```

### 2. 编译 Release 二进制

```bash
cargo build --release --manifest-path rust_sim/Cargo.toml
```

### 3. 常用命令

默认在仓库根目录运行（也可通过 `--full-game` 与 `--my-roster` 显式指定路径）：

```bash
# 吞吐量基准测试
./rust_sim/target/release/tri_contry_sim bench --n-per-opp 500 --repeats 32

# 逐队封顶求解（默认输出至 personal/results/sim_results_strict_v42_rust.json）
./rust_sim/target/release/tri_contry_sim solve-strict \
  --slots 4 --n-screen 25 --n-opt 24 --n-ver 120 --n-final 250

# 全局多队 Beam Search（默认输出至 personal/results/sim_results_global_v42_rust.json）
./rust_sim/target/release/tri_contry_sim solve-global \
  --slots 4 --beam 6 --n-screen 20 --n-opt 20 --n-ver 100 --n-final 250

# 回归对比校验
./rust_sim/target/release/tri_contry_sim verify-parity \
  --baseline personal/results/sim_results_strict_v42_official18.json --n-per-opp 500
```

### 全局参数

- `--full-game <PATH>`：全量图鉴 JSON 路径（默认 `data/game/full_game_data.json`）
- `--my-roster <PATH>`：个人卡池 JSON 路径（默认 `personal/my_roster_data.json`）
- `--enemy-red <N>`：靶场敌方统一红度（默认 `1`）
- `--threads <N>`：并行线程数（默认 `0` = 自动全部核心）

## 数据说明

- `data/game/full_game_data.json` 已合入热更包 `v1.0.7.278` 校验确认的：
  - 79 名武将真实 1 级基础四维属性（`基础武力/智力/统率/先攻`）
  - 25 名武将修正后的兵种适性
  - 补全并实装缘分【魏之肱骨】（夏侯惇 + 夏侯渊）
  - 修正 6 件宝物发动概率（`镇泣戟 40%`、`铁脊蛇矛 35%`、`祛疾符水 60%`、`八面汉剑 60%`、`明月珰 38%/升橙59%`、`缚将索 28%/升紫35%/升橙50%`）
- `data/game/v1.0.7.278/` 收录补充导出的原始结构化数据（均为纯通用游戏配置，不含个人数据）：
  - `treasure_skills_113.json`：113 件宝物全品质×10 级参数与升阶加成（含原始 `%`）
  - `treasure_up_class_130.json`：130 条宝物升阶拓片消耗表
  - `low_quality_heroes_24.json`：24 名紫/蓝起步武将初始与升橙技能渲染
  - `global_cfg_736.json`：736 项全局常量表
- 仍待补齐的底层硬缺口：`hotall/byteconfig/` 二进制结算与 Buff 配置（`BuffEffectConfig.bytes` / `BattleBehaviorConfig.bytes` / `BattleConstConfig.bytes`）、210 条战法独立参数与发动概率、兵种进阶/战术语言文本（原包本身缺失）、以及核心伤害/成长公式曲线。
