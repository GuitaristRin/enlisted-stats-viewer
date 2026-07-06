use anyhow::{Context, Result};
use urlencoding::encode;

use crate::models::PlayerApiResponse;

const BASE: &str = "https://enlistedrollcall.com";
const UA: &str = "enlisted-stat/0.1";

/// Fetch player match data from the JSON API.
pub fn fetch_player_matches(name: &str) -> Result<PlayerApiResponse> {
    let encoded = encode(name);
    let url = format!("{BASE}/api/player/{encoded}");
    let body = ureq::get(&url)
        .set("User-Agent", UA)
        .call()
        .context("HTTP request to /api/player failed")?
        .into_string()
        .context("Failed to read response body")?;
    let data: PlayerApiResponse =
        serde_json::from_str(&body).context("Failed to parse /api/player JSON")?;
    Ok(data)
}

/// Fetch raw HTML from any enlistedrollcall.com path.
pub fn fetch_html(path: &str) -> Result<String> {
    let url = format!("{BASE}{path}");
    let body = ureq::get(&url)
        .set("User-Agent", UA)
        .call()
        .with_context(|| format!("HTTP request to {path} failed"))?
        .into_string()
        .context("Failed to read response body")?;
    Ok(body)
}

/// Fetch a player page with tab parameter as HTML.
pub fn fetch_player_tab(name: &str, tab: &str) -> Result<String> {
    let encoded = encode(name);
    let path = format!("/player/{encoded}?tab={tab}");
    fetch_html(&path)
}