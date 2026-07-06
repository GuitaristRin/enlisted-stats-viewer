use anyhow::Result;
use scraper::{Html, Selector};
use std::collections::HashMap;

use crate::models::{MatchEntry, PlayerOverview, StatEntry, VehicleEntry, WeaponEntry};

// ── helpers ──

fn sel(s: &str) -> Selector {
    Selector::parse(s).expect("invalid selector")
}

fn parse_i32(s: &str) -> i32 {
    s.trim().replace(',', "").replace(['W', 'L', '✗'], "").trim().parse().unwrap_or(0)
}

fn parse_i64(s: &str) -> i64 {
    s.trim().replace(',', "").parse().unwrap_or(0)
}

fn parse_f64(s: &str) -> f64 {
    s.trim().replace(',', "").parse().unwrap_or(0.0)
}

/// Extract only the immediate text of a Node (not children's text).
fn immediate_text(el: &scraper::ElementRef) -> String {
    el.children()
        .filter_map(|n| match n.value() {
            scraper::node::Node::Text(t) => Some(t.text.to_string()),
            _ => None,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

// ── Overview cards (default player page) ──

pub fn parse_overview(html: &str) -> Result<PlayerOverview> {
    let doc = Html::parse_document(html);
    let cards_s = sel(".cards");

    let mut name = String::new();
    let mut platform = String::new();
    let mut elo = 0;
    let mut rating = 0;
    let mut elo_tier = String::new();
    let mut peak_elo = 0;
    let mut matches = 0;
    let mut kills = 0;
    let mut kd = 0.0;
    let mut kpm = 0.0;
    let mut spm = 0.0;
    let mut wins = 0;
    let mut losses = 0;
    let mut desertions = 0;
    let mut vehicle_kills = 0;
    let mut infantry_kills = 0;
    let mut squad_deaths = 0;

    for cards in doc.select(&cards_s) {
        for card in cards.select(&sel(".card")) {
            // Iterate direct children of the card div to correctly separate <b> value from <span> label
            let mut b_val = String::new();
            let mut b_text_full = String::new();
            let mut label = String::new();

            for child in card.children() {
                if let Some(el) = scraper::ElementRef::wrap(child) {
                    match el.value().name() {
                        "b" => {
                            b_val = immediate_text(&el);
                            // Full b text includes child spans (e.g. tier-tag), keep for elo detection
                            b_text_full = el.text().collect::<String>();
                        }
                        "span" => {
                            label = el.text().collect::<String>().trim().to_string();
                        }
                        _ => {}
                    }
                }
            }

            if b_val.is_empty() {
                continue;
            }

            // Detect card type by label
            if label.contains("player") && label.len() < 30 {
                name = b_val;
                platform = label.replace("player", "").trim().to_string();
                continue;
            }

            if label.contains("elo") || label.contains("Elo") || label.contains("±") || label.contains("rated") {
                elo = parse_i32(&b_val);
                elo_tier = extract_elo_tier(&b_text_full);
                if let Some(peak_str) = label.split("peak").nth(1) {
                    peak_elo = peak_str.trim().split_whitespace().next().map(parse_i32).unwrap_or(0);
                }
                if let Some(after) = label.split("ladder rating").nth(1) {
                    let digits: String = after.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
                    rating = digits.parse().unwrap_or(0);
                }
                continue;
            }

            match label.as_str() {
                "matches" => matches = parse_i32(&b_val),
                "kills" => kills = parse_i32(&b_val),
                "K/D" => kd = parse_f64(&b_val),
                _ => {
                    if label.contains("kills / min") {
                        kpm = parse_f64(&b_val);
                    } else if label.contains("score / min") {
                        spm = parse_f64(&b_val);
                    } else if label.contains("kills w/ infantry") {
                        infantry_kills = parse_i32(&b_val);
                    } else if label.contains("kills w/ vehicles") {
                        vehicle_kills = parse_i32(&b_val);
                    } else if label.contains("squad deaths") {
                        squad_deaths = parse_i32(&b_val);
                    } else if label.contains("wins / losses") {
                        if let Some(w) = b_val.split('W').next() {
                            wins = parse_i32(w);
                        }
                        if let Some(l_part) = b_val.split('W').nth(1) {
                            // l_part looks like " / 23L"; extract only ascii digits
                            let digits: String = l_part.chars().filter(|c| c.is_ascii_digit()).collect();
                            losses = digits.parse().unwrap_or(0);
                        }
                    } else if label.contains("desertions") {
                        desertions = parse_i32(b_val.split('(').next().unwrap_or("0"));
                    }
                }
            }
        }
    }

    Ok(PlayerOverview {
        name,
        platform,
        elo,
        rating,
        elo_tier,
        peak_elo,
        matches,
        kills,
        kd,
        kills_per_min: kpm,
        score_per_min: spm,
        wins,
        losses,
        desertions,
        vehicle_kills,
        infantry_kills,
        squad_deaths,
    })
}

fn extract_elo_tier(raw: &str) -> String {
    if raw.contains("Bronze") { "Bronze".into() }
    else if raw.contains("Silver") { "Silver".into() }
    else if raw.contains("Gold") { "Gold".into() }
    else if raw.contains("Platinum") { "Platinum".into() }
    else if raw.contains("Diamond") { "Diamond".into() }
    else { String::new() }
}

// ── Pager total ──

/// Parse the total item count from a pager line like "1&ndash;100 of 161 weapons".
/// Anchors on "&ndash;" (only appears in the pager) to avoid false matches in CSS/prose.
pub fn parse_pager_total(html: &str) -> usize {
    if let Some(ndash_pos) = html.find("&ndash;") {
        let after = &html[ndash_pos..];
        if let Some(of_pos) = after.find(" of ") {
            let rest = &after[of_pos + 4..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(n) = digits.parse::<usize>() {
                return n;
            }
        }
    }
    0
}

// ── Weapons table (player page with ?tab=weapons) ──

pub fn parse_weapons(pages: &[String]) -> Result<Vec<WeaponEntry>> {
    let mut weapons = Vec::new();

    for html in pages {
        let doc = Html::parse_document(html);
        for row in doc.select(&sel("table.lead tbody tr, table tbody tr")) {
            let row_html = row.inner_html();
            if row_html.contains("/vehicle/") {
                continue;
            }
            if !row_html.contains("/weapon/") {
                continue;
            }

            let cells: Vec<String> = row
                .select(&sel("td"))
                .map(|c| c.text().collect::<String>().trim().to_string())
                .collect();

            if cells.len() >= 6 {
                let name = cells.get(1).cloned().unwrap_or_default();
                let zero = "0".to_string();
                let kills = parse_i32(cells.get(2).unwrap_or(&zero));
                let matches_played = parse_i32(cells.get(3).unwrap_or(&zero));
                let kills_per_match = parse_f64(cells.get(4).unwrap_or(&zero));
                let best_match = parse_i32(cells.get(5).unwrap_or(&zero));

                weapons.push(WeaponEntry {
                    rank: (weapons.len() + 1) as i32,
                    name,
                    kills,
                    matches_played,
                    kills_per_match,
                    best_match,
                });
            }
        }
    }

    Ok(weapons)
}

// ── Vehicles table (always shown in full; only parse the first page) ──

pub fn parse_vehicles(pages: &[String]) -> Result<Vec<VehicleEntry>> {
    let html = match pages.first() {
        Some(h) => h,
        None => return Ok(vec![]),
    };
    let doc = Html::parse_document(html);
    let mut vehicles = Vec::new();

    for row in doc.select(&sel("table.lead tbody tr, table tbody tr")) {
        let row_html = row.inner_html();
        if !row_html.contains("/vehicle/") {
            continue;
        }

        let cells: Vec<String> = row
            .select(&sel("td"))
            .map(|c| c.text().collect::<String>().trim().to_string())
            .collect();

        if cells.len() >= 7 {
            vehicles.push(VehicleEntry {
                name: cells[0].clone(),
                kills: parse_i32(&cells[1]),
                cannon_kills: parse_i32(&cells[2]),
                mg_kills: parse_i32(&cells[3]),
                bomb_kills: parse_i32(&cells[4]),
                rocket_kills: parse_i32(&cells[5]),
                sorties: parse_i32(&cells[6]),
            });
        }
    }

    Ok(vehicles)
}

// ── Aggregated stats from JSON matches (replaces HTML scraping) ──

/// Aggregate per-match stats across all matches, mirroring the site's "All stats" table.
/// Sorted by total descending to match the site's default view.
pub fn compute_stats_from_matches(matches: &[MatchEntry]) -> Vec<StatEntry> {
    let mut totals: HashMap<String, i64> = HashMap::new();
    let mut counts: HashMap<String, i32> = HashMap::new();
    let mut bests: HashMap<String, i64> = HashMap::new();

    for m in matches {
        if let Some(obj) = m.stats.as_object() {
            for (key, val) in obj {
                let n = match val.as_i64() {
                    Some(v) => v,
                    None => continue,
                };
                *totals.entry(key.clone()).or_insert(0) += n;
                *counts.entry(key.clone()).or_insert(0) += 1;
                let best = bests.entry(key.clone()).or_insert(0);
                if n > *best {
                    *best = n;
                }
            }
        }
    }

    let mut stats: Vec<StatEntry> = totals
        .into_iter()
        .map(|(key, total)| StatEntry {
            matches_with: *counts.get(&key).unwrap_or(&0),
            best_match: *bests.get(&key).unwrap_or(&0),
            key,
            total,
        })
        .collect();

    stats.sort_by(|a, b| b.total.cmp(&a.total));
    stats
}

// ── Aggregated stats table (?tab=stats, kept as fallback) ──

pub fn parse_stats(pages: &[String]) -> Result<Vec<StatEntry>> {
    let mut stats = Vec::new();

    for html in pages {
        let doc = Html::parse_document(html);
        for row in doc.select(&sel("table.wide tbody tr, div.scroll table tbody tr")) {
            let cells: Vec<String> = row
                .select(&sel("td"))
                .map(|c| c.text().collect::<String>().trim().to_string())
                .collect();

            // Stats rows have exactly 4 columns; vehicle rows (also in this tab) have 7 — skip them.
            if cells.len() == 4 {
                stats.push(StatEntry {
                    key: cells[0].clone(),
                    matches_with: parse_i32(&cells[1]),
                    total: parse_i64(&cells[2]),
                    best_match: parse_i64(&cells[3]),
                });
            }
        }
    }

    Ok(stats)
}

// ── Player page validation ──
pub fn is_player_page(html: &str) -> bool {
    !html.contains("Not found")
}