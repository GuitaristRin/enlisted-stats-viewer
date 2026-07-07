mod api;
mod i18n;
mod metrics;
mod models;
mod parser;
mod render;

use anyhow::{Context, Result};
use clap::Parser;
use models::FullOutput;

#[derive(Parser)]
#[command(
    name = "enlisted-stat",
    version,
    about = "Fetch and visualise Enlisted player stats from enlistedrollcall.com"
)]
struct Cli {
    /// Player name as shown on enlistedrollcall.com (URL-encoded automatically)
    #[arg(long, short, allow_hyphen_values = true)]
    id: String,

    /// Include per-match history in JSON output (source: /api/player/{id})
    #[arg(long, default_value = "false")]
    matches: String,

    /// Include weapon kill rankings in JSON output (fetches all pages of ?tab=weapons)
    #[arg(long, default_value = "false")]
    weapons: String,

    /// Include aggregated stats totals in JSON output (computed from match JSON, 87 keys)
    #[arg(long, default_value = "false")]
    stats: String,

    /// Include player overview in JSON output (ELO, rating, K/D, win rate, kills, etc.)
    #[arg(long, default_value = "false")]
    overview: String,

    /// Include vehicle kill breakdown in JSON output (fetches ?tab=weapons, same request as --weapons)
    #[arg(long, default_value = "false")]
    vehicles: String,

    /// Pretty-print JSON output [default: compact single line]
    #[arg(long, default_value = "false")]
    pretty: String,

    /// Render a player profile card and save as PNG (fetches all data automatically)
    #[arg(long)]
    card: bool,

    /// Language for card labels: en | zh-CN | zh-TW [default: zh-CN]
    #[arg(long, default_value = "zh-CN")]
    lang: String,

    /// Card layout: landscape | portrait [default: landscape]
    #[arg(long, default_value = "landscape")]
    layout: String,

    /// Output file path for --card [default: {player}.png]
    #[arg(long)]
    out: Option<String>,

    /// PNG pixel-density scale factor for --card; 1.0 = screen resolution, 2.0 = 2× crisp [default: 2.0]
    #[arg(long, default_value = "2.0")]
    scale: f64,
}

fn is_true(s: &str) -> bool {
    matches!(s.to_uppercase().as_str(), "TRUE" | "1" | "YES" | "Y")
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let id = &cli.id;

    // ── Card mode ──
    if cli.card {
        return run_card(id, &cli.lang, &cli.layout, cli.out.as_deref(), cli.scale);
    }

    let fetch_matches = is_true(&cli.matches);
    let fetch_weapons = is_true(&cli.weapons);
    let fetch_stats = is_true(&cli.stats);
    let fetch_overview = is_true(&cli.overview);
    let fetch_vehicles = is_true(&cli.vehicles);
    let pretty = is_true(&cli.pretty);

    let mut output = FullOutput {
        player: id.clone(),
        overview: None,
        matches: None,
        weapons: None,
        vehicles: None,
        stats: None,
    };

    // ── Overview (from default player page) ──
    if fetch_overview {
        let html = api::fetch_html(&format!("/player/{}", urlencoding::encode(id)))
            .context("Failed to fetch player page for overview")?;

        if !parser::is_player_page(&html) {
            anyhow::bail!("Player \"{id}\" not found on Enlisted Roll Call");
        }

        let overview = parser::parse_overview(&html).context("Failed to parse overview")?;
        output.player = overview.name.clone();
        output.overview = Some(overview);
    }

    // ── Matches + Stats (both from /api/player JSON) ──
    // Stats is derived by aggregating per-match stats, so both paths share one fetch.
    if fetch_matches || fetch_stats {
        let data = api::fetch_player_matches(id)?;
        if !fetch_overview {
            output.player = data.player.clone();
        }
        if fetch_stats {
            output.stats = Some(parser::compute_stats_from_matches(&data.matches));
        }
        if fetch_matches {
            output.matches = Some(data.matches);
        }
    }

    // ── Weapons / Vehicles (from ?tab=weapons HTML, all pages) ──
    if fetch_weapons || fetch_vehicles {
        let pages = api::fetch_player_tab_all(id, "weapons")
            .context("Failed to fetch weapons tab")?;
        if fetch_weapons {
            let weapons = parser::parse_weapons(&pages).context("Failed to parse weapons")?;
            output.weapons = Some(weapons);
        }
        if fetch_vehicles {
            let vehicles = parser::parse_vehicles(&pages).context("Failed to parse vehicles")?;
            output.vehicles = Some(vehicles);
        }
    }

    // ── Output ──
    let json = if pretty {
        serde_json::to_string_pretty(&output)
    } else {
        serde_json::to_string(&output)
    }
    .context("Failed to serialize output")?;

    println!("{json}");

    Ok(())
}

fn run_card(id: &str, lang_code: &str, layout: &str, out: Option<&str>, scale: f64) -> Result<()> {
    let lang = i18n::load_lang(lang_code);

    // 1. Fetch overview
    let html = api::fetch_html(&format!("/player/{}", urlencoding::encode(id)))
        .context("Failed to fetch player page for overview")?;

    if !parser::is_player_page(&html) {
        anyhow::bail!("Player \"{id}\" not found on Enlisted Roll Call");
    }

    let overview = parser::parse_overview(&html).context("Failed to parse overview")?;
    let player_name = overview.name.clone();

    // 2. Fetch match data → stats
    let match_data = api::fetch_player_matches(id)?;
    let stats = parser::compute_stats_from_matches(&match_data.matches);

    // 3. Fetch weapons + vehicles
    let pages = api::fetch_player_tab_all(id, "weapons")
        .context("Failed to fetch weapons tab")?;
    let weapons = parser::parse_weapons(&pages).context("Failed to parse weapons")?;
    let vehicles = parser::parse_vehicles(&pages).context("Failed to parse vehicles")?;

    // 4. Compute metrics
    let metrics = metrics::compute_metrics(&overview, &stats, &weapons, &vehicles);

    // Debug: print metrics as JSON to stderr
    let r = &metrics.radar;
    let s = &metrics.spectrum;
    eprintln!("METRICS\t{}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}",
        player_name,
        overview.kills, overview.kd, overview.kills_per_min,
        r.firepower, r.survivability, r.battle_impact, r.vehicle_affinity, r.team_support, r.versatility,
        s.infantry_vehicle, s.close_long, s.def_off,
        s.cautious_reckless, s.solo_team, s.precision_suppression);

    // 5. Render SVG
    let svg_out = render::render_card(&overview, &metrics, &lang, layout);

    // 6. Export PNG via resvg (pure Rust, no browser needed)
    let path = out
        .map(|s| s.to_string())
        .unwrap_or_else(|| format!("{}.png", player_name));

    render::generate_png_from_svg(&svg_out, &path, scale as f32)
        .with_context(|| format!("Failed to generate PNG at {path}"))?;

    eprintln!("{path}");

    Ok(())
}
