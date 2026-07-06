# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run

```bash
cargo build --release
cargo run --release -- --id <player_name> [flags]
```

Generate a profile card (PNG):
```bash
./target/release/enlisted-stat --id <name> --card [--layout portrait|landscape] [--lang en|zh-CN|zh-TW] [--out output.png] [--scale 2.0]
```

Output JSON data (flags are string "true"/"false"):
```bash
./target/release/enlisted-stat --id <name> --overview true --weapons true --matches true --stats true --vehicles true --pretty true
```

There are no tests or linting configured beyond `cargo build`.

## Architecture

The pipeline for `--card` mode is linear:

```
api::fetch_html        → parser::parse_overview      → PlayerOverview
api::fetch_player_matches → (aggregated)             → stats: Vec<StatEntry>
api::fetch_player_tab_all("weapons") → parse_weapons → Vec<WeaponEntry>
                                    → parse_vehicles → Vec<VehicleEntry>
metrics::compute_metrics(overview, stats, weapons, vehicles) → PlayerMetrics
render::render_card(overview, metrics, lang, layout) → SVG string
render::generate_png_from_svg(svg, path, scale)      → PNG file
```

### Module responsibilities

- **`api.rs`** — HTTP fetches against `https://enlistedrollcall.com`. Two endpoints: `/api/player/{name}` (JSON) and `/player/{name}?tab=weapons&size=100&page=N` (HTML, paginated).
- **`parser.rs`** — HTML scraping with `scraper`. Parses overview cards, weapon/vehicle tables, and pagination. Also aggregates raw `MatchEntry.stats` JSON into `Vec<StatEntry>` via `compute_stats_from_matches`.
- **`models.rs`** — Plain data structs. `PlayerOverview` is from HTML. `MatchEntry` is from the JSON API. `FullOutput` wraps everything for JSON-mode output.
- **`metrics.rs`** — Derives `PlayerMetrics` (radar axes, spectrum bars, top weapon/vehicle, main class) from the four data sources. All scoring formulas live here.
- **`render.rs`** — Generates SVG from scratch (no template engine), then rasterises with `resvg`/`usvg`. Has two layout functions: `render_landscape` (1200×820) and `render_portrait` (540×1400). Font sizes differ between layouts — portrait uses larger sizes (14px section headers, 12px spectrum labels, 11px radar labels) vs landscape (13px/10px/10px).
- **`i18n.rs`** — Loads one of three JSON files (`en`, `zh-CN`, `zh-TW`) embedded at compile time. `t(lang, key)` falls back to the key string if missing.

### SVG / font rendering critical notes

- The `.ttf` files in `assets/fonts/` are **real OpenType/CFF** fonts extracted from system TTC files. The `.woff2` files in the same directory are unused stubs — do **not** replace the `.ttf` files with WOFF2 data. `ttf_parser` (used by `resvg`) cannot parse WOFF2 and will silently load 0 faces, producing an image with no text.
- The actual font family name embedded in those files is `"Noto Sans CJK SC"`, stored in the `FONT_FAMILY` constant. Both the SVG `font-family` attribute and `fontdb.set_sans_serif_family()` must use this exact string.
- If the fonts need to be regenerated: extract face index 2 from `/usr/share/fonts/noto-cjk/NotoSansCJK-{Regular,Bold}.ttc` using Python fonttools (`fonttools.subset` or `ttLib`).

### Spectrum bar layout

Each `render_spectrum_row` renders a two-line block (label row + gradient bar) centered vertically within `row_h`. `block_h=36` defines the content block; labels are at `y0+13`, bar at `y0+24`. Left label uses `text-anchor="start"`, right label uses `text-anchor="end"` pinned to the bar edges — label overflow is structurally impossible regardless of label length.

### Adding a new i18n key

Add the key to all three files in `i18n/` (`en.json`, `zh-CN.json`, `zh-TW.json`), then call `t(lang, "new_key")` in `render.rs`.
