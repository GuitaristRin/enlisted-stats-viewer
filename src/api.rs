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

/// Fetch one page of a player tab (100 rows per page).
pub fn fetch_player_tab_page(name: &str, tab: &str, page: usize) -> Result<String> {
    let encoded = encode(name);
    let path = format!("/player/{encoded}?tab={tab}&size=100&page={page}");
    fetch_html(&path)
}

/// Fetch all pages of a player tab and return each page's HTML in order.
pub fn fetch_player_tab_all(name: &str, tab: &str) -> Result<Vec<String>> {
    let first = fetch_player_tab_page(name, tab, 1)?;
    let total = crate::parser::parse_pager_total(&first);
    let pages = total.div_ceil(100).max(1);

    let mut result = vec![first];
    for page in 2..=pages {
        result.push(fetch_player_tab_page(name, tab, page)
            .with_context(|| format!("Failed to fetch {tab} page {page}"))?);
    }
    Ok(result)
}