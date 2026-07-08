pub mod api;
pub mod i18n;
pub mod metrics;
pub mod models;
pub mod parser;
pub mod render;

use anyhow::{Context, Result};

pub fn generate_card(id: &str, lang_code: &str, layout: &str, out: &str, scale: f32) -> Result<()> {
    let lang = i18n::load_lang(lang_code);

    let html = api::fetch_html(&format!("/player/{}", urlencoding::encode(id)))
        .context("Failed to fetch player page")?;

    if !parser::is_player_page(&html) {
        anyhow::bail!("Player \"{}\" not found on Enlisted Roll Call", id);
    }

    let overview = parser::parse_overview(&html).context("Failed to parse overview")?;

    let match_data = api::fetch_player_matches(id)?;
    let stats = parser::compute_stats_from_matches(&match_data.matches);

    let pages = api::fetch_player_tab_all(id, "weapons")
        .context("Failed to fetch weapons tab")?;
    let weapons = parser::parse_weapons(&pages).context("Failed to parse weapons")?;
    let vehicles = parser::parse_vehicles(&pages).context("Failed to parse vehicles")?;

    let metrics = metrics::compute_metrics(&overview, &stats, &weapons, &vehicles);
    let svg = render::render_card(&overview, &metrics, &lang, layout);

    render::generate_png_from_svg(&svg, out, scale)
        .with_context(|| format!("Failed to generate PNG at {}", out))?;

    Ok(())
}

pub fn generate_card_bytes(id: &str, lang_code: &str, layout: &str, scale: f32) -> Result<Vec<u8>> {
    let lang = i18n::load_lang(lang_code);

    let html = api::fetch_html(&format!("/player/{}", urlencoding::encode(id)))
        .context("Failed to fetch player page")?;

    if !parser::is_player_page(&html) {
        anyhow::bail!("Player \"{}\" not found on Enlisted Roll Call", id);
    }

    let overview = parser::parse_overview(&html).context("Failed to parse overview")?;

    let match_data = api::fetch_player_matches(id)?;
    let stats = parser::compute_stats_from_matches(&match_data.matches);

    let pages = api::fetch_player_tab_all(id, "weapons")
        .context("Failed to fetch weapons tab")?;
    let weapons = parser::parse_weapons(&pages).context("Failed to parse weapons")?;
    let vehicles = parser::parse_vehicles(&pages).context("Failed to parse vehicles")?;

    let metrics = metrics::compute_metrics(&overview, &stats, &weapons, &vehicles);
    let svg = render::render_card(&overview, &metrics, &lang, layout);

    render::generate_png_bytes_from_svg(&svg, scale)
        .context("Failed to render PNG bytes")
}
