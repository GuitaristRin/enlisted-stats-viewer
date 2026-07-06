use std::f64::consts::PI;

use crate::i18n::{t, Lang};
use crate::metrics::PlayerMetrics;
use crate::models::PlayerOverview;

// ── Embedded fonts (NotoSansSC subset: ASCII + CJK + Kana) ──
const FONT_REGULAR_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Regular.woff2");
const FONT_BOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Bold.woff2");
fn font_tmp_regular() -> String {
    std::env::temp_dir().join("enlisted_noto_r.woff2").to_string_lossy().to_string()
}
fn font_tmp_bold() -> String {
    std::env::temp_dir().join("enlisted_noto_b.woff2").to_string_lossy().to_string()
}

// ── Number formatting helpers ──

pub fn fmt_num(n: i64) -> String {
    if n < 0 {
        return format!("-{}", fmt_num(-n));
    }
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

fn fmt_pct(v: f64) -> String {
    format!("{:.1}%", v * 100.0)
}

fn fmt_f2(v: f64) -> String {
    format!("{:.2}", v)
}

// ── Tier colour ──

fn tier_color(tier: &str) -> &'static str {
    match tier {
        "Gold" => "#FFD700",
        "Silver" => "#C0C0C0",
        "Bronze" => "#CD7F32",
        "Platinum" => "#4CE0B3",
        "Diamond" => "#6A9CF5",
        _ => "#5a6472",
    }
}

// ── Radar SVG ──

fn hex_point(cx: f64, cy: f64, r: f64, axis: usize) -> (f64, f64) {
    // axis 0 = top (-90°), clockwise
    let angle = -PI / 2.0 + (axis as f64) * PI / 3.0;
    (cx + r * angle.cos(), cy + r * angle.sin())
}

fn render_radar(metrics: &[f64; 6], lang: &Lang) -> String {
    let cx = 140.0_f64;
    let cy = 140.0_f64;
    let max_r = 100.0_f64;

    let mut svg = String::new();

    // Open SVG tag
    svg.push_str("<svg viewBox=\"0 0 280 280\" width=\"280\" height=\"280\" xmlns=\"http://www.w3.org/2000/svg\">\n");

    // Concentric hexagonal rings (20% … 100%)
    for ring in 1..=5usize {
        let r = max_r * (ring as f64 / 5.0);
        let pts: Vec<String> = (0..6)
            .map(|i| {
                let (x, y) = hex_point(cx, cy, r, i);
                format!("{:.2},{:.2}", x, y)
            })
            .collect();
        svg.push_str(&format!(
            "  <polygon points=\"{}\" fill=\"none\" stroke=\"#1e2a38\" stroke-width=\"1\"/>\n",
            pts.join(" ")
        ));
    }

    // Axis lines (dim)
    for i in 0..6 {
        let (x, y) = hex_point(cx, cy, max_r, i);
        svg.push_str(&format!(
            "  <line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" stroke=\"#1e2a38\" stroke-width=\"1\"/>\n",
            cx, cy, x, y
        ));
    }

    // Player polygon (gold fill, gold stroke)
    let poly_pts: Vec<String> = (0..6)
        .map(|i| {
            let r = max_r * metrics[i].clamp(0.0, 1.0);
            let (x, y) = hex_point(cx, cy, r, i);
            format!("{:.2},{:.2}", x, y)
        })
        .collect();
    svg.push_str(&format!(
        "  <polygon points=\"{}\" fill=\"{blue}\" fill-opacity=\"0.15\" stroke=\"{blue}\" stroke-width=\"1.5\"/>\n",
        poly_pts.join(" "),
        blue = BLUE_ACCENT,
    ));

    // Dots at each vertex
    for i in 0..6 {
        let r = max_r * metrics[i].clamp(0.0, 1.0);
        let (x, y) = hex_point(cx, cy, r, i);
        svg.push_str(&format!(
            "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"3.5\" fill=\"{blue}\"/>\n",
            x, y, blue = BLUE_ACCENT
        ));
    }

    // Labels outside at r=122
    let label_r = 122.0_f64;
    let label_keys = [
        "radar_kill_output",
        "radar_survivability",
        "radar_battle_impact",
        "radar_vehicle",
        "radar_support",
        "radar_versatility",
    ];
    for (i, key) in label_keys.iter().enumerate() {
        let (x, y) = hex_point(cx, cy, label_r, i);
        // text-anchor based on horizontal position
        let anchor = if x < cx - 5.0 {
            "end"
        } else if x > cx + 5.0 {
            "start"
        } else {
            "middle"
        };
        let label = t(lang, key);
        let words: Vec<&str> = label.split_whitespace().collect();
        if words.len() >= 2 {
            // Two-line label
            let mid = words.len() / 2 + words.len() % 2;
            let line1 = words[..mid].join(" ");
            let line2 = words[mid..].join(" ");
            let dy1 = if y < cy { "-0.6em" } else { "0em" };
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"{}\" font-family=\"'Noto Sans SC', sans-serif\" font-size=\"8\" fill=\"#5a6472\" letter-spacing=\"0.05em\" font-weight=\"bold\">\n",
                x, y, anchor
            ));
            svg.push_str(&format!(
                "    <tspan x=\"{:.2}\" dy=\"{}\">{}</tspan>\n",
                x, dy1, line1
            ));
            svg.push_str(&format!(
                "    <tspan x=\"{:.2}\" dy=\"1.1em\">{}</tspan>\n",
                x, line2
            ));
            svg.push_str("  </text>\n");
        } else {
            svg.push_str(&format!(
                "  <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"{}\" font-family=\"'Noto Sans SC', sans-serif\" font-size=\"8\" fill=\"#5a6472\" letter-spacing=\"0.05em\" font-weight=\"bold\">{}</text>\n",
                x, y, anchor, label
            ));
        }
    }

    svg.push_str("</svg>\n");
    svg
}

const BLUE_ACCENT: &str = "#60a5fa";
const PINK_ACCENT: &str = "#f472b6";

const SPECTRUM_GRADIENTS: [(&str, &str); 6] = [
    ("#2460a0", "#4a9060"),  // infantry (blue) → vehicle (green)
    ("#c04830", "#2878b0"),  // close (orange-red) → long range (steel blue)
    ("#2a7850", "#b03030"),  // defensive (green) → offensive (red)
    ("#3060a0", "#b84020"),  // conservative (blue) → aggressive (orange-red)
    ("#6040a8", "#a07820"),  // solo (purple) → team (gold)
    ("#3068c0", "#b06828"),  // precision (blue) → suppression (amber)
];

// ── Spectrum row ──

fn render_spectrum_row(left: &str, right: &str, pos: f64, lc: &str, rc: &str) -> String {
    let pct = pos.clamp(0.0, 1.0) * 100.0;
    format!(
        "<div class=\"spec-row\">\
<span class=\"spec-label spec-left\">{left}</span>\
<div class=\"spec-bar-wrap\">\
<div class=\"spec-bar\" style=\"background: linear-gradient(to right, {lc}, {rc});\"></div>\
<div class=\"spec-diamond\" style=\"left: calc({pct:.1}% - 5px)\"></div>\
</div>\
<span class=\"spec-label spec-right\">{right}</span>\
</div>"
    )
}

// ── Stats cell ──

fn stat_cell(label: &str, value: &str, sub: &str, full_width: bool, large: bool) -> String {
    let cls = if full_width { " stat-full" } else { "" };
    let val_cls = if large { "stat-val stat-val-large" } else { "stat-val" };
    let sub_html = if sub.is_empty() {
        String::new()
    } else {
        format!("<div class=\"stat-sub\">{}</div>", sub)
    };
    format!(
        "<div class=\"stat-cell{cls}\"><div class=\"stat-label\">{label}</div><div class=\"{val_cls}\">{value}</div>{sub_html}</div>",
        cls = cls,
        label = label,
        val_cls = val_cls,
        value = value,
        sub_html = sub_html,
    )
}

// ── CSS (shared) ──

fn css(width: u32) -> String {
    format!(
        "@font-face {{ font-family: 'Noto Sans SC'; font-weight: 400; src: url('file://{reg}') format('woff2'); }}\n\
@font-face {{ font-family: 'Noto Sans SC'; font-weight: 700; src: url('file://{bold}') format('woff2'); }}\n\
* {{ box-sizing: border-box; margin: 0; padding: 0; }}\n\
body {{ background: #04050a; display: flex; justify-content: center; align-items: flex-start; min-height: 100vh; padding: 12px 16px; font-family: 'Noto Sans SC', sans-serif; color: #c8cdd5; }}\n\
.card {{\n\
  background: #131820;\n\
  border: 1px solid #1e2a38;\n\
  width: {width}px;\n\
  position: relative;\n\
  clip-path: polygon(0 0, calc(100% - 36px) 0, 100% 36px, 100% 100%, 0 100%);\n\
}}\n\
.card::after {{\n\
  content: '';\n\
  position: absolute;\n\
  top: 0; left: 0; bottom: 0;\n\
  width: 3px;\n\
  background: {blue};\n\
}}\n\
.card::before {{\n\
  content: '';\n\
  position: absolute;\n\
  top: 0; left: 0; right: 0;\n\
  height: 2px;\n\
  background: linear-gradient(to right, {blue} 40%, {pink});\n\
  z-index: 1;\n\
}}\n\
.header {{\n\
  display: flex;\n\
  justify-content: space-between;\n\
  align-items: center;\n\
  padding: 20px 24px 16px 28px;\n\
  border-bottom: 1px solid #1e2a38;\n\
  background: #0f1419;\n\
}}\n\
.header-left .brand {{ font-size: 9px; letter-spacing: 0.2em; color: #5a6472; text-transform: uppercase; margin-bottom: 6px; }}\n\
.header-left .player-name {{ font-size: 28px; font-weight: bold; color: #e0e5eb; letter-spacing: 0.05em; text-transform: uppercase; }}\n\
.header-right {{ display: flex; flex-direction: column; align-items: flex-end; gap: 6px; }}\n\
.platform-tag {{ font-size: 10px; letter-spacing: 0.15em; color: #5a6472; border: 1px solid #1e2a38; padding: 2px 8px; text-transform: uppercase; }}\n\
.tier-badge {{ font-size: 11px; font-weight: bold; letter-spacing: 0.1em; padding: 3px 10px; border-width: 1px; border-style: solid; text-transform: uppercase; }}\n\
.header-elo {{ font-size: 22px; font-weight: bold; color: {blue}; letter-spacing: 0.05em; }}\n\
.section-label {{ font-size: 9px; letter-spacing: 0.25em; color: {pink}; text-transform: uppercase; padding: 10px 16px 6px; border-bottom: 1px solid #1e2a38; background: #0f1419; }}\n\
.radar-wrap {{ display: flex; flex-direction: column; align-items: center; padding: 16px 8px; }}\n\
.spectrum-wrap {{ padding: 14px 20px; display: flex; flex-direction: column; gap: 10px; }}\n\
.spec-row {{ display: flex; align-items: center; gap: 8px; }}\n\
.spec-label {{ font-size: 9px; letter-spacing: 0.1em; color: #5a6472; text-transform: uppercase; width: 82px; flex-shrink: 0; }}\n\
.spec-left {{ text-align: right; }}\n\
.spec-right {{ text-align: left; }}\n\
.spec-bar-wrap {{ flex: 1; position: relative; height: 16px; display: flex; align-items: center; }}\n\
.spec-bar {{ width: 100%; height: 4px; border-radius: 2px; }}\n\
.spec-diamond {{\n\
  position: absolute;\n\
  width: 10px; height: 10px;\n\
  background: {pink};\n\
  clip-path: polygon(50% 0, 100% 50%, 50% 100%, 0 50%);\n\
  top: 50%; transform: translateY(-50%);\n\
  filter: drop-shadow(0 0 3px rgba(0,0,0,0.9));\n\
}}\n\
.stats-wrap {{ display: grid; grid-template-columns: 1fr 1fr; gap: 1px; background: #1e2a38; }}\n\
.stat-cell {{ background: #131820; padding: 10px 14px; }}\n\
.stat-full {{ grid-column: 1 / -1; }}\n\
.stat-label {{ font-size: 9px; letter-spacing: 0.15em; color: #5a6472; text-transform: uppercase; margin-bottom: 4px; }}\n\
.stat-val {{ font-size: 18px; font-weight: bold; color: #e0e5eb; }}\n\
.stat-val-large {{ font-size: 32px; color: {blue}; }}\n\
.stat-sub {{ font-size: 10px; color: #5a6472; margin-top: 2px; letter-spacing: 0.05em; }}\n\
.footer {{\n\
  display: flex;\n\
  justify-content: space-between;\n\
  align-items: center;\n\
  padding: 10px 24px 10px 28px;\n\
  border-top: 1px solid #1e2a38;\n\
  background: #0f1419;\n\
  font-size: 9px;\n\
  color: #5a6472;\n\
  letter-spacing: 0.1em;\n\
}}\n",
        width = width,
        reg = font_tmp_regular(),
        bold = font_tmp_bold(),
        blue = BLUE_ACCENT,
        pink = PINK_ACCENT,
    )
}

// ── Layout CSS ──

fn css_landscape() -> &'static str {
    ".body-grid { display: grid; grid-template-columns: 360px 1fr; }\n\
.left-col { display: flex; flex-direction: column; border-right: 1px solid #1e2a38; padding-right: 0; }\n\
.left-col .col { border-bottom: 1px solid #1e2a38; }\n\
.left-col .col:last-child { border-bottom: none; }\n"
}

fn css_portrait() -> &'static str {
    ".body-grid { display: flex; flex-direction: column; }\n\
.col { border-bottom: 1px solid #1e2a38; }\n\
.col:last-child { border-bottom: none; }\n\
.stats-wrap.compact { grid-template-columns: 1fr 1fr 1fr; }\n\
.stats-wrap.compact .stat-cell { padding: 8px 10px; }\n\
.stats-wrap.compact .stat-val { font-size: 16px; }\n\
.stats-wrap.compact .stat-val-large { font-size: 24px; }\n\
.stats-wrap.compact .stat-label { font-size: 10px; margin-bottom: 3px; }\n\
.stats-wrap.compact .stat-sub { font-size: 10px; }\n\
.stats-wrap.compact .stat-full { grid-column: 1 / -1; }\n\
.radar-wrap svg { width: 200px; height: 200px; }\n\
.radar-wrap { padding: 10px 4px; }\n\
.spectrum-wrap { padding: 10px 14px; gap: 6px; }\n\
.spec-label { font-size: 9px; width: 64px; }\n\
.spec-diamond { width: 8px; height: 8px; }\n\
.spec-bar { height: 3px; }\n"
}

// ── HTML escape ──

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// ── Header HTML ──

fn render_header(overview: &PlayerOverview, lang: &Lang) -> String {
    let tc = tier_color(&overview.elo_tier);
    format!(
        "<div class=\"header\">\
<div class=\"header-left\">\
<div class=\"brand\">{brand}</div>\
<div class=\"player-name\">{name}</div>\
</div>\
<div class=\"header-right\">\
<div class=\"platform-tag\">{platform}</div>\
<div class=\"tier-badge\" style=\"color:{tc};border-color:{tc}\">{tier}</div>\
<div class=\"header-elo\">{elo}</div>\
</div>\
</div>",
        brand = t(lang, "brand"),
        name = html_escape(&overview.name),
        platform = html_escape(&overview.platform),
        tc = tc,
        tier = html_escape(&overview.elo_tier),
        elo = fmt_num(overview.elo as i64),
    )
}

// ── Footer HTML ──

fn render_footer(lang: &Lang, timestamp: &str) -> String {
    format!(
        "<div class=\"footer\"><span>{source}</span><span>{ts}</span></div>",
        source = t(lang, "footer_source"),
        ts = timestamp,
    )
}

// ── Radar section HTML ──

fn render_radar_section(metrics: &PlayerMetrics, lang: &Lang) -> String {
    let svg = render_radar(&metrics.radar.as_array(), lang);
    format!(
        "<div class=\"col\"><div class=\"section-label\">{label}</div><div class=\"radar-wrap\">{svg}</div></div>",
        label = t(lang, "section_radar"),
        svg = svg,
    )
}

// ── Spectrum section HTML ──

fn render_spectrum_section(metrics: &PlayerMetrics, lang: &Lang) -> String {
    let s = &metrics.spectrum;
    let g = &SPECTRUM_GRADIENTS;
    let mut rows = String::new();
    rows.push_str(&render_spectrum_row(t(lang, "spec_infantry"), t(lang, "spec_vehicle"), s.infantry_vehicle, g[0].0, g[0].1));
    rows.push_str(&render_spectrum_row(t(lang, "spec_close"), t(lang, "spec_long"), s.close_long, g[1].0, g[1].1));
    rows.push_str(&render_spectrum_row(t(lang, "spec_defense"), t(lang, "spec_offense"), s.def_off, g[2].0, g[2].1));
    rows.push_str(&render_spectrum_row(t(lang, "spec_conservative"), t(lang, "spec_aggressive"), s.cautious_reckless, g[3].0, g[3].1));
    rows.push_str(&render_spectrum_row(t(lang, "spec_solo"), t(lang, "spec_team"), s.solo_team, g[4].0, g[4].1));
    rows.push_str(&render_spectrum_row(t(lang, "spec_precision"), t(lang, "spec_suppression"), s.precision_suppression, g[5].0, g[5].1));
    format!(
        "<div class=\"col\"><div class=\"section-label\">{label}</div><div class=\"spectrum-wrap\">{rows}</div></div>",
        label = t(lang, "section_spectrum"),
        rows = rows,
    )
}

// ── Stats section HTML ──

fn render_stats_section(overview: &PlayerOverview, metrics: &PlayerMetrics, lang: &Lang, compact: bool) -> String {
    let win_rate_str = fmt_pct(metrics.win_rate);
    let top_weapon_sub = format!("{} kills", fmt_num(metrics.top_weapon_kills as i64));
    let main_class_label = t(lang, &metrics.main_class.name);
    let main_class_sub = fmt_pct(metrics.main_class.pct);
    let tc = tier_color(&overview.elo_tier);

    let mut cells = String::new();
    cells.push_str(&stat_cell(t(lang, "stat_elo"), &fmt_num(overview.elo as i64), "", true, true));
    cells.push_str(&stat_cell(t(lang, "stat_rating"), &fmt_num(overview.rating as i64), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_tier"), &format!("<span style=\"color:{tc}\">{}</span>", html_escape(&overview.elo_tier)), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_platform"), &html_escape(&overview.platform), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_matches"), &fmt_num(overview.matches as i64), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_win_rate"), &win_rate_str, "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_kd"), &fmt_f2(overview.kd), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_kpm"), &fmt_f2(overview.kills_per_min), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_spm"), &fmt_f2(overview.score_per_min), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_kills"), &fmt_num(overview.kills as i64), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_infantry_kills"), &fmt_num(overview.infantry_kills as i64), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_vehicle_kills"), &fmt_num(overview.vehicle_kills as i64), "", false, false));
    cells.push_str(&stat_cell(t(lang, "stat_peak_elo"), &fmt_num(overview.peak_elo as i64), "", false, false));
    // Padding cell if odd count so top_weapon full-width aligns correctly
    // (current count before full-width = 11, which is odd — add an empty pad)
    // Actually, with grid-column 1/-1 the full-width cells always start at column 1, so no padding needed.
    cells.push_str(&stat_cell(t(lang, "stat_top_weapon"), &html_escape(&metrics.top_weapon_name), &top_weapon_sub, true, false));
    let top_vehicle_sub = format!("{} kills", fmt_num(metrics.top_vehicle_kills as i64));
    cells.push_str(&stat_cell(t(lang, "stat_top_vehicle"), &html_escape(&metrics.top_vehicle_name), &top_vehicle_sub, true, false));
    cells.push_str(&stat_cell(t(lang, "stat_main_class"), main_class_label, &main_class_sub, true, false));

    let wrap_cls = if compact { "stats-wrap compact" } else { "stats-wrap" };
    format!(
        "<div class=\"col\"><div class=\"section-label\">{label}</div><div class=\"{wrap}\">{cells}</div></div>",
        label = t(lang, "section_stats"),
        wrap = wrap_cls,
        cells = cells,
    )
}

// ── Timestamp ──

fn now_utc_string() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, mo, d, h, mi, s) = secs_to_ymd_hms(secs);
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", y, mo, d, h, mi, s)
}

fn secs_to_ymd_hms(mut s: u64) -> (u64, u64, u64, u64, u64, u64) {
    let sec = s % 60; s /= 60;
    let min = s % 60; s /= 60;
    let hour = s % 24; s /= 24;
    let mut year = 1970u64;
    loop {
        let leap = is_leap(year);
        let days_in_year = if leap { 366 } else { 365 };
        if s < days_in_year { break; }
        s -= days_in_year;
        year += 1;
    }
    let leap = is_leap(year);
    let days_in_month = [31u64, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let mut month = 1u64;
    for (i, &dim) in days_in_month.iter().enumerate() {
        if s < dim { month = i as u64 + 1; break; }
        s -= dim;
    }
    (year, month, s + 1, hour, min, sec)
}

fn is_leap(y: u64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

// ── PNG export via headless browser (Chrome/Edge/Chromium) ──

fn is_exe_available(name: &str) -> bool {
    std::process::Command::new(name)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

/// Find a headless-capable browser by trying common names and Windows install paths.
fn find_browser() -> Option<String> {
    let candidates: &[&str] = if cfg!(target_os = "windows") {
        &[
            "msedge",
            "chrome",
            "chromium",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        ]
    } else {
        &["chromium", "google-chrome", "chromium-browser", "chrome", "msedge"]
    };
    for c in candidates {
        if is_exe_available(c) { return Some(c.to_string()); }
        // On Windows the exe might not be in PATH — check existence directly
        if cfg!(target_os = "windows") && std::path::Path::new(c).exists() {
            return Some(c.to_string());
        }
    }
    None
}

pub fn generate_png_from_html(html: &str, out_path: &str, width: u32, scale: f64) -> anyhow::Result<()> {
    let tmp_dir = std::env::temp_dir();
    let tmp_html = tmp_dir.join("enlisted_card_tmp.html");
    let tmp_png  = tmp_dir.join("enlisted_card_tmp.png");
    let tmp_html_s = tmp_html.to_string_lossy().to_string();
    let tmp_png_s  = tmp_png.to_string_lossy().to_string();

    // Write embedded fonts to temp paths so Chromium can load them via file://
    let font_r = font_tmp_regular();
    let font_b = font_tmp_bold();
    std::fs::write(&font_r, FONT_REGULAR_BYTES)
        .map_err(|e| anyhow::anyhow!("Failed to write temp font (regular): {}", e))?;
    std::fs::write(&font_b, FONT_BOLD_BYTES)
        .map_err(|e| anyhow::anyhow!("Failed to write temp font (bold): {}", e))?;

    std::fs::write(&tmp_html_s, html)
        .map_err(|e| anyhow::anyhow!("Failed to write temp HTML: {}", e))?;

    let win_h: u32 = if width >= 900 { 1000 } else { 1200 };
    let browser = find_browser().ok_or_else(|| anyhow::anyhow!("No headless browser found (install Chrome, Edge, or Chromium)"))?;
    let status = std::process::Command::new(&browser)
        .args([
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            "--hide-scrollbars",
            &format!("--window-size={},{}", width + 24, win_h),
            &format!("--force-device-scale-factor={}", scale),
            &format!("--screenshot={}", tmp_png_s),
            &format!("file:///{}", tmp_html_s.replace('\\', "/")),
        ])
        .status()
        .map_err(|e| anyhow::anyhow!("Failed to launch {}: {}", browser, e))?;

    if !status.success() {
        let _ = std::fs::remove_file(&tmp_html_s);
        anyhow::bail!("{} exited with {}", browser, status);
    }

    std::fs::copy(&tmp_png_s, out_path)
        .map_err(|e| anyhow::anyhow!("Failed to copy screenshot to {}: {}", out_path, e))?;

    let _ = std::fs::remove_file(&tmp_html_s);
    let _ = std::fs::remove_file(&tmp_png_s);
    let _ = std::fs::remove_file(&font_r);
    let _ = std::fs::remove_file(&font_b);

    Ok(())
}

// ── Main render entry point ──

pub fn render_card(
    overview: &PlayerOverview,
    metrics: &PlayerMetrics,
    lang: &Lang,
    layout: &str,
) -> String {
    let landscape = layout != "portrait";
    let width: u32 = if landscape { 1200 } else { 540 };

    let timestamp = now_utc_string();

    let base_css = css(width);
    let layout_css = if landscape { css_landscape() } else { css_portrait() };

    let header = render_header(overview, lang);
    let footer = render_footer(lang, &timestamp);

    let body = if landscape {
        format!(
            "<div class=\"body-grid\"><div class=\"left-col\">{radar}{spectrum}</div>{stats}</div>",
            radar = render_radar_section(metrics, lang),
            spectrum = render_spectrum_section(metrics, lang),
            stats = render_stats_section(overview, metrics, lang, false),
        )
    } else {
        format!(
            "<div class=\"body-grid\">{stats}{radar}{spectrum}</div>",
            stats = render_stats_section(overview, metrics, lang, true),
            radar = render_radar_section(metrics, lang),
            spectrum = render_spectrum_section(metrics, lang),
        )
    };

    format!(
        "<!DOCTYPE html>\n\
<html lang=\"en\">\n\
<head>\n\
<meta charset=\"UTF-8\">\n\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\n\
<title>{title} \u{2014} {player}</title>\n\
<style>\n\
{base_css}\n\
{layout_css}\n\
</style>\n\
</head>\n\
<body>\n\
<div class=\"card\">\n\
{header}\n\
{body}\n\
{footer}\n\
</div>\n\
</body>\n\
</html>\n",
        title = t(lang, "title"),
        player = html_escape(&overview.name),
        base_css = base_css,
        layout_css = layout_css,
        header = header,
        body = body,
        footer = footer,
    )
}
