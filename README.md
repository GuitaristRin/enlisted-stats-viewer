# enlisted-stats-viewer

A command-line tool to fetch and visualise Enlisted player statistics from [enlistedrollcall.com](https://enlistedrollcall.com). Outputs either structured JSON or a shareable PNG profile card.

## Features

- Fetch player overview (ELO, K/D, win rate, tier, platform, etc.)
- Export raw match history, weapon kill rankings, vehicle kill breakdown, and aggregated stats as JSON
- Generate a **player profile card** (PNG) with:
  - Combat radar chart (6 axes)
  - Play style spectrum bars (6 bipolar dimensions)
  - Key stats grid
- Two card layouts: `landscape` (1200×820) and `portrait` (540×1400)
- Multilingual labels: `en`, `zh-CN`, `zh-TW`
- Pure Rust — no browser, no external renderer required

## Installation

```bash
git clone https://github.com/GuitaristRin/enlisted-stats-viewer
cd enlisted-stats-viewer
cargo build --release
```

The binary will be at `./target/release/enlisted-stat`.

## Usage

### Profile card (PNG)

```bash
enlisted-stat --id <player_name> --card
```

Options:

| Flag | Default | Description |
|---|---|---|
| `--id` | *(required)* | Player name as shown on enlistedrollcall.com |
| `--card` | — | Render PNG profile card |
| `--layout` | `landscape` | `landscape` or `portrait` |
| `--lang` | `en` | `en`, `zh-CN`, or `zh-TW` |
| `--out` | `{player}.png` | Output file path |
| `--scale` | `2.0` | Pixel-density multiplier (2.0 = 2× crisp) |

### JSON output

Each data source is opt-in:

```bash
enlisted-stat --id <player_name> --overview true --weapons true --matches true --stats true --vehicles true --pretty true
```

| Flag | Description |
|---|---|
| `--overview` | ELO, rating, K/D, win rate, kills, platform, etc. |
| `--matches` | Full per-match history from `/api/player/{id}` |
| `--weapons` | Weapon kill rankings (all pages of `?tab=weapons`) |
| `--vehicles` | Vehicle kill breakdown (same request as `--weapons`) |
| `--stats` | 87-key aggregated stats totals computed from match history |
| `--pretty` | Pretty-print JSON (default: compact single line) |

## Dependencies

| Crate | Purpose |
|---|---|
| `ureq` | HTTP client |
| `scraper` | HTML parsing |
| `resvg` / `usvg` | SVG → PNG rasterisation |
| `clap` | CLI argument parsing |
| `serde` / `serde_json` | JSON serialisation |

## License

MIT — see [LICENSE](LICENSE).
