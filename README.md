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
│       ├── data.rs / ids.rs / rng.rs / meta.rs / optimizer.rs / main.rs  # optimizer.rs 含 3 个配装/协同单元测试
│       └── engine/
│           ├── mod.rs / unit.rs / effects.rs / damage.rs / phases.rs / skills.rs  # 纯内核（零实体分支）
│           ├── heroes/          # HeroBehavior trait + 79 名武将 ZST 实现
│           ├── treasures/       # TreasureBehavior trait + 111 件宝物 ZST 实现
│           ├── bonds.rs         # BondBehavior trait + 51 条缘分 ZST 实现（含【魏之肱骨】）
│           ├── tests.rs         # 15 个核心机制/交互/数据校验单元测试
│           └── INDEX.md         # 武将 / 宝物 / 缘分源码行号索引
├── data/
│   ├── game/                    # 全服通用游戏数据（可公开）
│   │   ├── full_game_data.json  # 79 将（含 v1.0.7.278 真实 1 级四维与修正兵种）/ 113 宝 / 54 缘分
│   │   ├── v1.0.7.278/          # 75 份结构化热更配置与 70 张核心解码 ByteConfig 表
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

#### 附：从录屏视频提取个人卡池（推荐 Prompt）

录制一段完整滑动浏览**武将列表**与**宝物列表**的游戏视频，连同下方 Prompt 发给支持视频理解的多模态模型，将生成的 JSON 保存到 `personal/my_roster_data.json`（可选字段 `quality` 用于区分蓝/紫/橙与升金/升橙）：

````text
请逐帧仔细检查我上传的《新三国·荣耀再起》录屏视频（包含滑动浏览武将列表和宝物列表的过程），提取我已拥有的全部武将与通用宝物，并严格按以下 JSON 格式输出到代码块中（不要遗漏滚动过程中短暂出现的条目，也不要重复计数）：

```json
{
  "meta": {
    "source": "从视频提取",
    "cost_cap": 18
  },
  "owned_heroes": [
    { "name": "赵云", "red": 0, "level": 41 },
    { "name": "牛金", "red": 0, "level": 41, "quality": "橙" }
  ],
  "owned_treasures": [
    { "name": "古锭刀", "level": 10 },
    { "name": "缚将索", "level": 10, "quality": "紫" },
    { "name": "战国策", "level": 10, "quality": "橙" }
  ]
}
```

识别与填写规则：
1. **武将（`owned_heroes`）**：
   - `name`：填写准确简体中文武将名（注意区分易混字，如 `张宝` 与 `张苞`、`张角` 与 `张梁`、`曹洪` 与 `曹彰`）。
   - `red`：红度/进阶星数（白板无红填 `0`，1 红填 `1`，满红按实际点亮的红星/红点数量填写）。
   - `level`：武将当前等级（整数；若未显示则填 `41` 并标注待核对）。
   - `quality`（可选）：按卡面品质边框颜色填写 `"蓝"` / `"紫"` / `"橙"`（金色边框填 `"橙"`）。尤其注意初始为蓝/紫但**已升紫或升橙（升金）**的武将必须准确标出；初始即为橙色且未变动的武将可省略该字段。
   - **仅记录已拥有武将**，跳过灰暗/带锁/未获取的图鉴条目。
2. **宝物（`owned_treasures`）**：
   - `name`：填写准确简体中文宝物名（注意如 `马矟` 不要误写为 `马槊`）。
   - `level`：宝物当前等级（整数 1–10；若未显示则填 `10` 并标注待核对）。
   - `quality`（可选）：按宝物边框颜色填写 `"蓝"` / `"紫"` / `"橙"`（金色边框填 `"橙"`）。尤其注意初始为蓝/紫但**已升紫或升橙（升金）**的宝物必须准确标出；初始即为橙色的宝物可省略该字段。
   - **仅提取通用/可装备宝物**，跳过武将自带专属宝物（若有无法确认归属的，单独列在待核对清单中）以及未拥有的条目。
   - 若视频中同一件宝物在多个武将身上或多次滑过，按去重处理（模拟器每件宝物按 1 份计）。
3. **御值上限（`meta.cost_cap`）**：若视频中可见当前队伍御值上限请填写真实值，否则默认填 `18` 并提醒我手动核对。
4. **严谨去噪**：
   - 在 JSON 代码块之后，请附上一份简短的**「待人工核对清单」**，列出视频中因模糊、遮挡、滚动过快而无法 100% 确认名字、红度、等级或品质（是否升金）的条目及大致时间点。
   - 不要凭空猜测或补全视频中未出现的武将/宝物；若不确定某条数值，优先列入待核对清单。
5. （可选补充）如果我同时提供了 `data/game/full_game_data.json`，请以其中的标准武将名与宝物名做拼写校验。
````

### 2. 测试与编译 Release 二进制

```bash
cargo test --manifest-path rust_sim/Cargo.toml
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

## 优化器筛选规则与搜索边界

可用 `./rust_sim/target/release/tri_contry_sim list-rules` 查看全部可开关硬性规则。

### 1. 可开关硬性过滤（默认全部开启）

| 规则名 (`key`) | 默认行为与约束 |
| :--- | :--- |
| `cost-cap` | 3 人总御 `<= data.cost_cap` |
| `faction-synergy` | 仅保留有阵营协同的三人组：同阵营；2 阵营跨阵营桥梁（荀彧 2 魏、刘备 2 蜀+1 群、曹操/华佗 2 群、孙权/鲁肃 2 吴+1 蜀）；3 阵营各异时保留诸葛亮（1 魏 1 蜀 1 群）、袁绍（免凤凰步摇），以及满足 **全女性** 或 **高御主力（≥2 名 5 御及以上且总御 ≥15）** 且残池含【凤凰步摇】的队伍（注：引擎里凤凰步摇的 10% 阵营加成不限性别，全女性额外触发武/统/智最高 `+17%` 效果；低御非全女 3 阵营队为初筛剪枝而非引擎限制） |
| `carry-hero` | 队内至少 1 名 `is_carry_hero` 认定的输出核心（`RoleClass` 为 `Phys`/`Int`、`role` 含 `"攻击"`，或 `诸葛亮` / `吕蒙`）；纯肉/辅/奶反伤或异常流默认会被过滤 |

**固定资源约束（不可通过 CLI 关闭）**：仅搜索个人卡池内的武将与宝物；每件宝物按 1 份计；单队内与跨队间武将、宝物均互斥。

### 2. 规则开关与搜索规模参数

- `--broad`：宽搜索一键预设，自动关闭 `faction-synergy` 与 `carry-hero`（保留 `cost-cap`）；在未显式指定时，将 `solve-strict` 的 `--refine-top` 设为 `120`，将 `solve-global` 的 `--branch-expand` 设为 `24`、`--refine-k` 设为 `16`（`--opt-passes` 仍默认 `3`，如需更多轮次请显式传入）。
- `--no-default-rules`：从空规则包起步，可配合 `--enable-rule` 按需开启。
- `--enable-rule <KEY>` / `--disable-rule <KEY>`：显式开/关指定规则，支持重复传参及 `all` / `default`。
- 快捷开关：`--no-cost-cap`、`--no-faction-filter`（别名 `--allow-mixed`）、`--no-carry-filter`（别名 `--allow-no-carry`）。
- 搜索规模参数：
  - `solve-strict`：`--refine-top <N>`（`0` = 按槽位默认 `60 / 50 / 40 / 32 / 28`）、`--opt-passes <N>`（`0` = 默认 `3`）。
  - `solve-global`：`--beam <N>`（默认 `6`）、`--branch-expand <N>`（`0` = 第 1 队 `beam * 4` / 后续队 `16`）、`--refine-k <N>`（`0` = 第 1 队 `beam * 3` / 后续队 `8`）、`--opt-passes <N>`（`0` = 默认 `3`）。

```bash
# 查看规则清单
./rust_sim/target/release/tri_contry_sim list-rules

# 宽搜索（放开阵营协同与输出白名单，保留御值上限）
./rust_sim/target/release/tri_contry_sim solve-strict --slots 4 --broad --opt-passes 4

# 仅放开阵营混编并加大 Beam 展开规模
./rust_sim/target/release/tri_contry_sim solve-global \
  --slots 4 --beam 8 --disable-rule faction-synergy --branch-expand 24 --refine-k 16
```

### 3. 代码固化的启发式剪枝边界（无 CLI 开关）

即便关闭上述硬性规则并加大参数，以下内置启发式仍会收窄搜索空间（位于 `rust_sim/src/optimizer.rs`）：

- **初筛单模板评估**（`choose_default_spec`）：每个三人组在初筛时仅评估 **1 套**默认站位/兵种/战法/贪心宝物组合。多共有兵种未命中纯法盾或预设弓/骑名单时直接取 `common_tr.first()`；宝物分配固定优先 `张宝(群)` / `周瑜` / `司马懿`，【凤凰步摇】固定优先塞给队内首个 `Heal` / `Tank` / `Sup`。
- **单队精调为单步坐标下降**（`optimize_single_team_with_passes`）：
  - 逐项微调站位（6 种）、兵种、专属战法与单个宝物槽，不做多维联合切换；
  - 换宝时排除队友已占用的宝物，无法在同队两人之间直接对调宝物；
  - 宝物粗筛用低样本 `n_fast = max(n_eval / 2, 10)`，仅保留 `rf >= fast_base - 0.002` 的 **Top-5** 进入精评，且采纳阈值固定为 `+0.004` / `+0.003`，高波动或小幅正收益搭配可能被跳过。
- **跨队截断与偏置**：
  - `solve-strict` 锁定前队后永不回溯；
  - `solve-global` 每层仅从**满宝物池**预初筛结果 `base_screened` 按顺序取前 `branch_expand * 3` 组进行残池重筛，依赖冷门低配宝物的阵容可能进不了重筛；
  - `solve-global` 按无序武将集合 `used_h` 去重（同组武将不同分队/配宝仅留加权分最高者），且多队权重写死为 `[1.30, 1.15, 1.00, 0.90, 0.80, 0.70]`（偏向保证前排队伍强度）。

## 数据与校准说明

- **引擎架构与机制校准（v4.3+ 解耦重构版）**：
  - 纯内核零 `HeroId::` / `TreasureId::` / `BondId::` 逻辑分支，零编译告警、生产代码零 `.unwrap()`，内置 18 个单元测试（引擎 15 个 + 优化器 3 个）；
  - 统一 `apply_nonctrl_debuff` / `apply_hard_heal` / `apply_dot` / `apply_ctrl` 路由，孔雀羽扇受**无懈**拦截；
  - 支持主动阶段跨回合持续时长（`ad()`）及战报校准的统一属性缩放公式 `stat_scale(s) = (0.5 + s / 360.0).max(0.10)`（等价 `1.0 + (s - 180.0) / 360.0`，覆盖全部宝物、武将受属性影响系数与治疗属性缩放，匹配 `game_rules_doc.txt` / `battle_log_2.txt` / `battle_log_5.txt`）；已修复【覆舟铁鞭】统率攻击、【狮盔兽带】负面路由（`PhysDmgDownDebuff`），并将 15 件混入 1 阶数值的宝物统一回退至 0 阶（`base_lv10`）基准。
- **`data/game/full_game_data.json` 已合入热更包 `v1.0.7.278` 校验确认的**：
  - 79 名武将真实 1 级基础四维属性（`基础武力/智力/统率/先攻`）
  - 25 名武将修正后的兵种适性
  - 补全并实装缘分【魏之肱骨】（夏侯惇 + 夏侯渊）
  - 修正 6 件宝物发动概率（`镇泣戟 40%`、`铁脊蛇矛 35%`、`祛疾符水 60%`、`八面汉剑 60%`、`明月珰 38%/升橙59%`、`缚将索 28%/升紫35%/升橙50%`）
  - **持续伤害（DOT）基础倍率由 `0.58` 校准为官方 `0.65`**（`DamageEffectConfig` 灼烧/中毒/溃逃/伤损均为 `0.65`，并与 `game_rules_doc.txt` 4 组实机对照误差 `<0.25%` 吻合）
- `data/game/v1.0.7.278/` 收录全量提取的通用游戏配置（不含个人数据与音频/UI 噪声表）：
  - `treasure_skills_113.json`：113 件宝物全品质×10 级参数与升阶加成（含原始 `%`）
  - `treasure_up_class_130.json`：130 条宝物升阶拓片消耗表
  - `low_quality_heroes_24.json`：24 名紫/蓝起步武将初始与升橙技能渲染
  - `global_cfg_736.json`：736 项全局常量表
  - `byteconfig/`：79 张非空 ByteConfig 全部解码后的核心战斗表（`BattleBehaviorConfig_719`、`BuffEffectConfig_814`、`BattleConstConfig`、`skill_parameter_cfg_768`、`type_hash_dict_26`、`byteconfig_index_181`、`missing_config_level_var_191.csv` 及 `tables/` 下 64 张战斗逻辑/效果表）
- 已确认的静态边界：原始 C# 属性名、`libil2cpp.so` 原生伤害公式代码、188 个未随包下发的 `ConfigLevelVar` ID 以及兵种进阶/战术缺失文本均不在当前热更包中。
