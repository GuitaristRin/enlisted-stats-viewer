# enlisted-stats-viewer

[English](#english) · 中文如下

一个命令行工具，用于从 [enlistedrollcall.com](https://enlistedrollcall.com) 抓取并可视化《Enlisted》玩家战绩。可输出结构化 JSON，或生成可分享的 PNG 玩家资料卡。

## 特性

- 抓取玩家概览（ELO、K/D、胜率、阶级、平台等）
- 以 JSON 导出原始对局历史、武器击杀排行、载具击杀分布，以及聚合统计
- 生成**玩家资料卡**（PNG），包含：
  - 战斗雷达图（6 轴）
  - 打法风格光谱条（6 组对立维度）
  - 关键数据网格
- 两种卡片版式：`landscape`（1200×820）与 `portrait`（540×1400）
- 多语言标签：`zh-CN`（默认）、`zh-TW`、`en`
- 纯 Rust 实现——无需浏览器，无需外部渲染器

## 安装

```bash
git clone https://github.com/GuitaristRin/enlisted-stats-viewer
cd enlisted-stats-viewer
cargo build --release
```

编译产物位于 `./target/release/enlisted-stat`（Windows 下为 `enlisted-stat.exe`）。字体与多语言文案在编译时内嵌，单个可执行文件即可独立运行。

## 用法

### 生成资料卡（PNG）

```bash
enlisted-stat --id <玩家名> --card
```

可选参数：

| 参数 | 默认值 | 说明 |
|---|---|---|
| `--id` | *(必填)* | 玩家名（与 enlistedrollcall.com 一致，自动 URL 编码）|
| `--card` | — | 渲染 PNG 资料卡 |
| `--layout` | `landscape` | `landscape` 或 `portrait` |
| `--lang` | `zh-CN` | `zh-CN`、`zh-TW` 或 `en` |
| `--out` | `{玩家名}.png` | 输出文件路径 |
| `--scale` | `2.0` | 像素密度倍数（2.0 = 2 倍清晰）|

> 提示：玩家名以 `-` 开头时（如 `--BLACK--`）需使用 `--id=--BLACK--` 或 `--id --BLACK--`（已支持连字符开头的取值）。

### JSON 输出

各数据源按需开启（值为字符串 `"true"` / `"false"`）：

```bash
enlisted-stat --id <玩家名> --overview true --weapons true --matches true --stats true --vehicles true --pretty true
```

| 参数 | 说明 |
|---|---|
| `--overview` | ELO、评级、K/D、胜率、击杀、平台等 |
| `--matches` | `/api/player/{id}` 完整对局历史 |
| `--weapons` | 武器击杀排行（`?tab=weapons` 全部分页）|
| `--vehicles` | 载具击杀分布（与 `--weapons` 同一请求）|
| `--stats` | 由对局历史聚合的 87 项统计总量 |
| `--pretty` | 美化 JSON 输出（默认：单行紧凑）|

## 依赖

| Crate | 用途 |
|---|---|
| `ureq` | HTTP 客户端 |
| `scraper` | HTML 解析 |
| `resvg` / `usvg` | SVG → PNG 栅格化 |
| `clap` | 命令行参数解析 |
| `serde` / `serde_json` | JSON 序列化 |

## 许可证

MIT——详见 [LICENSE](LICENSE)。

---

## English

A command-line tool to fetch and visualise Enlisted player statistics from [enlistedrollcall.com](https://enlistedrollcall.com). Outputs either structured JSON or a shareable PNG profile card.

### Features

- Player overview (ELO, K/D, win rate, tier, platform, …)
- JSON export of match history, weapon kill rankings, vehicle kill breakdown, and aggregated stats
- **Player profile card** (PNG): combat radar (6 axes), play-style spectrum bars (6 bipolar dimensions), key-stats grid
- Two layouts: `landscape` (1200×820), `portrait` (540×1400)
- Multilingual labels: `zh-CN` (default), `zh-TW`, `en`
- Pure Rust — no browser or external renderer required

### Build

```bash
git clone https://github.com/GuitaristRin/enlisted-stats-viewer
cd enlisted-stats-viewer
cargo build --release
```

Binary: `./target/release/enlisted-stat` (`enlisted-stat.exe` on Windows). Fonts and i18n strings are embedded at compile time, so the single binary is fully self-contained.

### Usage

```bash
# Profile card
enlisted-stat --id <player_name> --card

# JSON (each source opt-in)
enlisted-stat --id <player_name> --overview true --weapons true --matches true --stats true --vehicles true --pretty true
```

| Flag | Default | Description |
|---|---|---|
| `--id` | *(required)* | Player name (URL-encoded automatically) |
| `--card` | — | Render PNG profile card |
| `--layout` | `landscape` | `landscape` or `portrait` |
| `--lang` | `zh-CN` | `zh-CN`, `zh-TW`, or `en` |
| `--out` | `{player}.png` | Output file path |
| `--scale` | `2.0` | Pixel-density multiplier |

> Note: IDs beginning with `-` (e.g. `--BLACK--`) are supported — use `--id=--BLACK--` or `--id --BLACK--`.

### License

MIT — see [LICENSE](LICENSE).
