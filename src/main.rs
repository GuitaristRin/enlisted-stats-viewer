mod api;
mod models;
mod parser;

use anyhow::{Context, Result};
use clap::Parser;
use models::FullOutput;

#[derive(Parser)]
#[command(name = "enlisted-stat", version, about = "Enlisted Roll Call data fetcher")]
struct Cli {
    /// Player name (URL-encoded automatically)
    #[arg(long, short)]
    id: String,

    /// Fetch match history (from /api/player/{name} JSON)
    #[arg(long, default_value = "false")]
    matches: String,

    /// Fetch weapon kill rankings (from ?tab=weapons HTML)
    #[arg(long, default_value = "false")]
    weapons: String,

    /// Fetch aggregated stats totals (from ?tab=stats HTML)
    #[arg(long, default_value = "false")]
    stats: String,

    /// Fetch player overview cards (elo, K/D, kills, etc. from default page)
    #[arg(long, default_value = "false")]
    overview: String,

    /// Fetch vehicle kill breakdown (from default or weapons tab page)
    #[arg(long, default_value = "false")]
    vehicles: String,

    /// Pretty-print JSON output (default: compact)
    #[arg(long, default_value = "false")]
    pretty: String,
}

fn is_true(s: &str) -> bool {
    matches!(s.to_uppercase().as_str(), "TRUE" | "1" | "YES" | "Y")
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let id = &cli.id;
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

    // ── Matches (from JSON API) ──
    if fetch_matches {
        let data = api::fetch_player_matches(id)?;
        if !fetch_overview {
            output.player = data.player;
        }
        output.matches = Some(data.matches);
    }

    // ── Weapons (from ?tab=weapons) ──
    if fetch_weapons {
        let html = api::fetch_player_tab(id, "weapons")
            .context("Failed to fetch weapons tab")?;
        let weapons = parser::parse_weapons(&html).context("Failed to parse weapons")?;
        output.weapons = Some(weapons);
    }

    // ── Vehicles (from weapons tab) ──
    if fetch_vehicles {
        let html = api::fetch_player_tab(id, "weapons")
            .context("Failed to fetch page for vehicles")?;
        let vehicles = parser::parse_vehicles(&html).context("Failed to parse vehicles")?;
        output.vehicles = Some(vehicles);
    }

    // ── Aggregated stats (from ?tab=stats) ──
    if fetch_stats {
        let html =
            api::fetch_player_tab(id, "stats").context("Failed to fetch stats tab")?;
        let stats = parser::parse_stats(&html).context("Failed to parse stats")?;
        output.stats = Some(stats);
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