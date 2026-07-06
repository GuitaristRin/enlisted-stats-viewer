use std::f64::consts::PI;

use crate::i18n::{t, Lang};
use crate::metrics::PlayerMetrics;
use crate::models::PlayerOverview;

// ── Embedded fonts ──
const FONT_REGULAR_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Regular.ttf");
const FONT_BOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Bold.ttf");

/// The actual font family name embedded in the Noto Sans CJK SC TTF files.
const FONT_FAMILY: &str = "Noto Sans CJK SC";

const BLUE_ACCENT: &str = "#60a5fa";
const PINK_ACCENT: &str = "#f472b6";
const BG_DARK: &str = "#0d1117";
const BG_CARD: &str = "#131820";
const BG_CELL: &str = "#161d27";
const BORDER: &str = "#1e2a38";
const TEXT_DIM: &str = "#5a6472";
const TEXT_MID: &str = "#8b949e";
const TEXT_BRIGHT: &str = "#e0e5eb";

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

// ── SVG escape ──

fn svg_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

// ── Spectrum gradients ──

const SPECTRUM_GRADIENTS: [(&str, &str); 6] = [
    ("#2460a0", "#4a9060"),
    ("#c04830", "#2878b0"),
    ("#2a7850", "#b03030"),
    ("#3060a0", "#b84020"),
    ("#6040a8", "#a07820"),
    ("#3068c0", "#b06828"),
];

// ── Helper: build SVG gradient string ──

fn gradient_def(id: &str, lc: &str, rc: &str) -> String {
    format!(
        "<linearGradient id=\"{id}\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0\">\
<stop offset=\"0%\" stop-color=\"{lc}\"/><stop offset=\"100%\" stop-color=\"{rc}\"/>\
</linearGradient>\n"
    )
}

// ── Helper: SVG rect ──

fn svg_rect(x: f64, y: f64, w: f64, h: f64, fill: &str, rx: f64) -> String {
    if rx > 0.0 {
        format!("<rect x=\"{x:.0}\" y=\"{y:.0}\" width=\"{w:.0}\" height=\"{h:.0}\" rx=\"{rx:.0}\" fill=\"{fill}\"/>")
    } else {
        format!("<rect x=\"{x:.0}\" y=\"{y:.0}\" width=\"{w:.0}\" height=\"{h:.0}\" fill=\"{fill}\"/>")
    }
}

// ── Helper: SVG text ──

fn svg_text(x: f64, y: f64, text: &str, font_size: f64, fill: &str, bold: bool, anchor: &str) -> String {
    let fw = if bold { " font-weight=\"bold\"" } else { "" };
    format!(
        "<text x=\"{x:.0}\" y=\"{y:.0}\" text-anchor=\"{anchor}\" font-family=\"{FONT_FAMILY}, sans-serif\" font-size=\"{font_size:.0}\" fill=\"{fill}\"{fw}>{}</text>",
        svg_escape(text)
    )
}

// ── Helper: SVG line ──

fn svg_line(x1: f64, y1: f64, x2: f64, y2: f64, stroke: &str) -> String {
    format!("<line x1=\"{x1:.0}\" y1=\"{y1:.0}\" x2=\"{x2:.0}\" y2=\"{y2:.0}\" stroke=\"{stroke}\" stroke-width=\"1\"/>")
}

// ── Section label ──

fn section_label(text: &str, x: f64, y: f64) -> String {
    format!(
        "{}{}",
        svg_text(x, y + 14.0, text, 13.0, PINK_ACCENT, true, "start"),
        svg_line(x, y + 22.0, x + 180.0, y + 22.0, PINK_ACCENT),
    )
}

// ===== RADAR =====

fn hex_point(cx: f64, cy: f64, r: f64, axis: usize) -> (f64, f64) {
    let angle = -PI / 2.0 + (axis as f64) * PI / 3.0;
    (cx + r * angle.cos(), cy + r * angle.sin())
}

fn render_radar(
    metrics: &[f64; 6],
    lang: &Lang,
    cx: f64, cy: f64,
    max_r: f64,
    label_r: f64,
    font_size: f64,
) -> String {
    let mut svg = String::new();

    // Concentric hexagonal rings
    for ring in 1..=5usize {
        let r = max_r * (ring as f64 / 5.0);
        let pts: Vec<String> = (0..6)
            .map(|i| { let (x, y) = hex_point(cx, cy, r, i); format!("{x:.2},{y:.2}") })
            .collect();
        svg.push_str(&format!("<polygon points=\"{}\" fill=\"none\" stroke=\"{BORDER}\" stroke-width=\"0.8\"/>\n", pts.join(" ")));
    }

    // Axis lines
    for i in 0..6 {
        let (x, y) = hex_point(cx, cy, max_r, i);
        svg.push_str(&format!("<line x1=\"{cx:.2}\" y1=\"{cy:.2}\" x2=\"{x:.2}\" y2=\"{y:.2}\" stroke=\"{BORDER}\" stroke-width=\"0.8\"/>\n"));
    }

    // Player data polygon fill
    let poly_pts: Vec<String> = (0..6)
        .map(|i| {
            let r = max_r * metrics[i].clamp(0.0, 1.0);
            let (x, y) = hex_point(cx, cy, r, i);
            format!("{x:.2},{y:.2}")
        })
        .collect();
    svg.push_str(&format!(
        "<polygon points=\"{}\" fill=\"{BLUE_ACCENT}\" fill-opacity=\"0.12\" stroke=\"{BLUE_ACCENT}\" stroke-width=\"1.5\" stroke-opacity=\"0.6\"/>\n",
        poly_pts.join(" "),
    ));

    // Glow polygon
    svg.push_str(&format!(
        "<polygon points=\"{}\" fill=\"none\" stroke=\"{BLUE_ACCENT}\" stroke-width=\"3\" stroke-opacity=\"0.15\"/>\n",
        poly_pts.join(" "),
    ));

    // Dots at vertices
    for i in 0..6 {
        let r = max_r * metrics[i].clamp(0.0, 1.0);
        let (x, y) = hex_point(cx, cy, r, i);
        svg.push_str(&format!("<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"3\" fill=\"{BLUE_ACCENT}\"/>\n"));
        svg.push_str(&format!("<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"5\" fill=\"{BLUE_ACCENT}\" fill-opacity=\"0.2\"/>\n"));
    }

    // Axis labels
    let label_keys = [
        "radar_kill_output", "radar_survivability", "radar_battle_impact",
        "radar_vehicle", "radar_support", "radar_versatility",
    ];
    for (i, key) in label_keys.iter().enumerate() {
        let (x, y) = hex_point(cx, cy, label_r, i);
        let anchor = if x < cx - 5.0 { "end" } else if x > cx + 5.0 { "start" } else { "middle" };
        let label = t(lang, key);
        let words: Vec<&str> = label.split_whitespace().collect();
        let fw = " font-weight=\"bold\"";
        if words.len() >= 2 {
            let mid = words.len() / 2 + words.len() % 2;
            let line1 = words[..mid].join(" ");
            let line2 = words[mid..].join(" ");
            let dy1 = if y < cy { "-0.6em" } else { "0em" };
            svg.push_str(&format!(
                "<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"{anchor}\" font-family=\"{FONT_FAMILY}, sans-serif\" font-size=\"{font_size:.0}\" fill=\"{TEXT_MID}\" letter-spacing=\"0.05em\"{fw}>\n\
                 <tspan x=\"{x:.2}\" dy=\"{dy1}\">{}</tspan>\n\
                 <tspan x=\"{x:.2}\" dy=\"1.1em\">{}</tspan>\n\
                 </text>\n",
                svg_escape(&line1), svg_escape(&line2),
            ));
        } else {
            svg.push_str(&format!(
                "<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"{anchor}\" font-family=\"{FONT_FAMILY}, sans-serif\" font-size=\"{font_size:.0}\" fill=\"{TEXT_MID}\" letter-spacing=\"0.05em\"{fw}>{}</text>\n",
                svg_escape(label),
            ));
        }
    }

    svg
}

// ===== SPECTRUM =====

fn render_spectrum_row(
    left: &str, right: &str, pos: f64,
    x: f64, y: f64,
    label_w: f64,
    bar_w: f64,
    grad_id: &str,
) -> String {
    let bar_x = x + label_w + 8.0;
    let label_right_x = bar_x + bar_w + 8.0;
    let diamond_size = 10.0;
    let diamond_x = bar_x + (pos.clamp(0.0, 1.0) * bar_w) - diamond_size / 2.0;
    let diamond_y = y + 2.0;
    let text_y = y + 11.0;

    format!(
        "{lbl_l}{bar}{diamond}{lbl_r}",
        lbl_l = svg_text(x + label_w, text_y, left, 11.0, TEXT_MID, true, "end"),
        bar = format!("<rect x=\"{bar_x:.0}\" y=\"{y:.0}\" width=\"{bar_w:.0}\" height=\"5\" rx=\"2.5\" fill=\"url(#{grad_id})\" opacity=\"0.8\"/>"),
        diamond = format!(
            "<polygon points=\"{dx:.1},{dy:.1} {dx2:.1},{dy2:.1} {dx:.1},{dy3:.1} {dx4:.1},{dy2:.1}\" fill=\"{PINK_ACCENT}\"/>",
            dx = diamond_x + diamond_size / 2.0, dy = diamond_y,
            dx2 = diamond_x + diamond_size, dy2 = diamond_y + diamond_size / 2.0,
            dy3 = diamond_y + diamond_size,
            dx4 = diamond_x,
        ),
        lbl_r = svg_text(label_right_x, text_y, right, 11.0, TEXT_MID, true, "start"),
    )
}

// ===== STAT CELL =====

fn stat_cell(label: &str, value: &str, sub: &str, x: f64, y: f64, w: f64, h: f64, color: Option<&str>) -> String {
    let label_y = y + 18.0;
    let val_y = y + 42.0;
    let val_color = color.unwrap_or(TEXT_BRIGHT);
    let mut html = String::new();
    html.push_str(&svg_rect(x, y, w, h, BG_CELL, 4.0));
    html.push_str(&svg_text(x + 12.0, label_y, label, 11.0, TEXT_DIM, false, "start"));
    html.push_str(&svg_text(x + 12.0, val_y, value, 18.0, val_color, true, "start"));
    if !sub.is_empty() {
        html.push_str(&svg_text(x + w - 12.0, val_y, &sub, 11.0, TEXT_DIM, false, "end"));
    }
    html
}

// ===== HEADER =====

fn render_header(overview: &PlayerOverview, lang: &Lang, card_w: f64, header_h: f64) -> String {
    let tc = tier_color(&overview.elo_tier);
    let pad = 28.0;
    let right_x = card_w - pad;

    format!(
        "{bg}{brand}{name}{tier_badge}{elo_val}{platform}",
        bg = svg_rect(0.0, 0.0, card_w, header_h, BG_DARK, 0.0),
        brand = svg_text(pad, 26.0, t(lang, "brand"), 10.0, TEXT_DIM, false, "start"),
        name = svg_text(pad, 58.0, &overview.name, 28.0, TEXT_BRIGHT, true, "start"),
        tier_badge = format!(
            "<text x=\"{rx:.0}\" y=\"38\" text-anchor=\"end\" font-family=\"{FONT_FAMILY}, sans-serif\" font-size=\"12\" font-weight=\"bold\" fill=\"{tc}\">{tier}</text>",
            rx = right_x, tc = tc, tier = svg_escape(&overview.elo_tier),
        ),
        elo_val = svg_text(right_x, 62.0, &fmt_num(overview.elo as i64), 22.0, BLUE_ACCENT, true, "end"),
        platform = svg_text(right_x, 26.0, &overview.platform, 10.0, TEXT_DIM, false, "end"),
    )
}

// ===== FOOTER =====

fn render_footer(lang: &Lang, timestamp: &str, card_w: f64, footer_h: f64, y: f64) -> String {
    format!(
        "<g transform=\"translate(0,{y:.0})\">{bg}{line}{source}{ts}</g>",
        bg = svg_rect(0.0, 0.0, card_w, footer_h, BG_DARK, 0.0),
        line = svg_line(0.0, 0.0, card_w, 0.0, BORDER),
        source = svg_text(28.0, 26.0, t(lang, "footer_source"), 10.0, TEXT_DIM, false, "start"),
        ts = svg_text(card_w - 28.0, 26.0, timestamp, 10.0, TEXT_DIM, false, "end"),
    )
}

// ===== LANDSCAPE LAYOUT =====
//
//  ┌──────────────────────────────────────────────────┐
//  │  HEADER (name, tier, elo)                        │ 80px
//  ├──────────┬───────────────────────┬───────────────┤
//  │  RADAR   │     STATISTICS        │   SPECTRUM    │
//  │          │  (2-col grid)         │  (6 bars)     │
//  │          │                       │               │
//  │          │                       │               │
//  ├──────────┴───────────────────────┴───────────────┤
//  │  FOOTER                                         │ 36px
//  └──────────────────────────────────────────────────┘
//
// Width: 1200, Height: 820

fn render_landscape(overview: &PlayerOverview, metrics: &PlayerMetrics, lang: &Lang) -> String {
    let w = 1200.0;
    let h = 820.0;
    let header_h = 80.0;
    let footer_h = 36.0;
    let pad = 24.0;

    // Three columns: radar | stats | spectrum
    let col_radar_w = 380.0;
    let col_spectrum_w = 320.0;
    let col_stats_w = w - col_radar_w - col_spectrum_w;

    let content_top = header_h + 12.0;
    let content_bottom = h - footer_h - 8.0;

    let mut svg = String::new();

    // SVG open + defs
    svg.push_str(&format!(
        "<svg viewBox=\"0 0 {w:.0} {h:.0}\" xmlns=\"http://www.w3.org/2000/svg\">\n<defs>\n"
    ));
    svg.push_str(&gradient_def("top-grad", BLUE_ACCENT, PINK_ACCENT));
    for (i, (lc, rc)) in SPECTRUM_GRADIENTS.iter().enumerate() {
        svg.push_str(&gradient_def(&format!("spec-{i}"), lc, rc));
    }
    svg.push_str("</defs>\n");

    // Background
    svg.push_str(&svg_rect(0.0, 0.0, w, h, BG_CARD, 0.0));
    // Top accent bar
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"{w:.0}\" height=\"3\" fill=\"url(#top-grad)\"/>"));
    // Left accent bar
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"4\" height=\"{h:.0}\" fill=\"{BLUE_ACCENT}\"/>"));

    // Header
    svg.push_str(&render_header(overview, lang, w, header_h));
    svg.push_str(&svg_line(0.0, header_h, w, header_h, BORDER));

    // ── RADAR column ──
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{content_top:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_radar"), 0.0, 0.0));
    svg.push_str("</g>\n");

    let radar_cx = pad + col_radar_w / 2.0;
    let radar_cy = content_top + 40.0 + (content_bottom - content_top - 40.0) / 2.0;
    let radar_max_r = (content_bottom - content_top - 80.0).min(col_radar_w - 80.0) / 2.0;
    let radar_svg = render_radar(
        &metrics.radar.as_array(), lang,
        radar_cx, radar_cy,
        radar_max_r,
        radar_max_r + 28.0,
        11.0,
    );
    svg.push_str(&radar_svg);

    // Vertical divider 1
    let div1_x = col_radar_w;
    svg.push_str(&svg_line(div1_x, header_h, div1_x, h - footer_h, BORDER));

    // ── STATS column ──
    let stats_x = div1_x + pad;
    svg.push_str(&format!("<g transform=\"translate({stats_x:.0},{content_top:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_stats"), 0.0, 0.0));
    svg.push_str("</g>\n");

    let stats_content_y = content_top + 36.0;
    let col_inner_w = col_stats_w - pad * 2.0;
    let half_w = (col_inner_w - 8.0) / 2.0;
    let x0 = stats_x;
    let x1 = x0 + half_w + 8.0;

    let tc = tier_color(&overview.elo_tier);
    let win_rate_str = fmt_pct(metrics.win_rate);
    let top_weapon_sub = format!("{} kills", fmt_num(metrics.top_weapon_kills as i64));
    let main_class_label = t(lang, &metrics.main_class.name);
    let main_class_sub = fmt_pct(metrics.main_class.pct);

    let mut y = stats_content_y;
    let row_h = 56.0;
    let gap = 6.0;

    // ELO - full width hero cell
    svg.push_str(&stat_cell(t(lang, "stat_elo"), &fmt_num(overview.elo as i64), "", x0, y, col_inner_w, 64.0, Some(BLUE_ACCENT)));
    y += 64.0 + gap;

    // Row: Rating, Tier
    svg.push_str(&stat_cell(t(lang, "stat_rating"), &fmt_num(overview.rating as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_tier"), &overview.elo_tier, "", x1, y, half_w, row_h, Some(tc)));
    y += row_h + gap;

    // Row: Matches, Win Rate
    svg.push_str(&stat_cell(t(lang, "stat_matches"), &fmt_num(overview.matches as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_win_rate"), &win_rate_str, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: K/D, KPM
    svg.push_str(&stat_cell(t(lang, "stat_kd"), &fmt_f2(overview.kd), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_kpm"), &fmt_f2(overview.kills_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: Kills, Infantry Kills
    svg.push_str(&stat_cell(t(lang, "stat_kills"), &fmt_num(overview.kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_infantry_kills"), &fmt_num(overview.infantry_kills as i64), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: Vehicle Kills, SPM
    svg.push_str(&stat_cell(t(lang, "stat_vehicle_kills"), &fmt_num(overview.vehicle_kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_spm"), &fmt_f2(overview.score_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: Peak ELO, Platform
    svg.push_str(&stat_cell(t(lang, "stat_peak_elo"), &fmt_num(overview.peak_elo as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_platform"), &overview.platform, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Full-width: Top Weapon
    svg.push_str(&stat_cell(t(lang, "stat_top_weapon"), &svg_escape(&metrics.top_weapon_name), &top_weapon_sub, x0, y, col_inner_w, 48.0, None));
    y += 48.0 + gap - 4.0;

    // Full-width: Top Vehicle
    let top_vehicle_sub = format!("{} kills", fmt_num(metrics.top_vehicle_kills as i64));
    svg.push_str(&stat_cell(t(lang, "stat_top_vehicle"), &svg_escape(&metrics.top_vehicle_name), &top_vehicle_sub, x0, y, col_inner_w, 48.0, None));
    y += 48.0 + gap - 4.0;

    // Full-width: Main Class
    svg.push_str(&stat_cell(t(lang, "stat_main_class"), &main_class_label, &main_class_sub, x0, y, col_inner_w, 48.0, None));

    // Vertical divider 2
    let div2_x = col_radar_w + col_stats_w;
    svg.push_str(&svg_line(div2_x, header_h, div2_x, h - footer_h, BORDER));

    // ── SPECTRUM column ──
    let spec_x = div2_x + pad;
    svg.push_str(&format!("<g transform=\"translate({spec_x:.0},{content_top:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_spectrum"), 0.0, 0.0));
    svg.push_str("</g>\n");

    let spec = &metrics.spectrum;
    let pairs = [
        (t(lang, "spec_infantry"), t(lang, "spec_vehicle"), spec.infantry_vehicle, "spec-0"),
        (t(lang, "spec_close"), t(lang, "spec_long"), spec.close_long, "spec-1"),
        (t(lang, "spec_defense"), t(lang, "spec_offense"), spec.def_off, "spec-2"),
        (t(lang, "spec_conservative"), t(lang, "spec_aggressive"), spec.cautious_reckless, "spec-3"),
        (t(lang, "spec_solo"), t(lang, "spec_team"), spec.solo_team, "spec-4"),
        (t(lang, "spec_precision"), t(lang, "spec_suppression"), spec.precision_suppression, "spec-5"),
    ];
    let bar_y_start = content_top + 36.0;
    let row_h_spec = 32.0;
    let spec_bar_w = col_spectrum_w - pad * 2.0 - 160.0;
    for (i, (left, right, pos, gid)) in pairs.iter().enumerate() {
        let row_y = bar_y_start + (i as f64) * row_h_spec;
        svg.push_str(&render_spectrum_row(
            left, right, *pos,
            spec_x, row_y,
            70.0, spec_bar_w, gid,
        ));
    }

    // Footer
    let ts = now_utc_string();
    svg.push_str(&render_footer(lang, &ts, w, footer_h, h - footer_h));

    svg.push_str("</svg>\n");
    svg
}

// ===== PORTRAIT LAYOUT =====
//
//  ┌─────────────────────┐
//  │  HEADER             │ 80px
//  ├─────────────────────┤
//  │  STATISTICS         │
//  │  (2-col compact)    │
//  ├─────────────────────┤
//  │  RADAR              │
//  │  (centered hex)     │
//  ├─────────────────────┤
//  │  SPECTRUM           │
//  │  (6 bars)           │
//  ├─────────────────────┤
//  │  FOOTER             │ 36px
//  └─────────────────────┘
//
// Width: 540, Height: 1280

fn render_portrait(overview: &PlayerOverview, metrics: &PlayerMetrics, lang: &Lang) -> String {
    let w = 540.0;
    let h = 1280.0;
    let header_h = 80.0;
    let footer_h = 36.0;
    let pad = 20.0;

    let mut svg = String::new();

    // SVG open + defs
    svg.push_str(&format!(
        "<svg viewBox=\"0 0 {w:.0} {h:.0}\" xmlns=\"http://www.w3.org/2000/svg\">\n<defs>\n"
    ));
    svg.push_str(&gradient_def("top-grad", BLUE_ACCENT, PINK_ACCENT));
    for (i, (lc, rc)) in SPECTRUM_GRADIENTS.iter().enumerate() {
        svg.push_str(&gradient_def(&format!("spec-{i}"), lc, rc));
    }
    svg.push_str("</defs>\n");

    // Background
    svg.push_str(&svg_rect(0.0, 0.0, w, h, BG_CARD, 0.0));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"{w:.0}\" height=\"3\" fill=\"url(#top-grad)\"/>"));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"4\" height=\"{h:.0}\" fill=\"{BLUE_ACCENT}\"/>"));

    // Header
    svg.push_str(&render_header(overview, lang, w, header_h));
    svg.push_str(&svg_line(0.0, header_h, w, header_h, BORDER));

    // ── STATS section ──
    let mut y = header_h + 12.0;
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{y:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_stats"), 0.0, 0.0));
    svg.push_str("</g>\n");
    y += 32.0;

    let col_inner_w = w - pad * 2.0;
    let half_w = (col_inner_w - 6.0) / 2.0;
    let x0 = pad;
    let x1 = x0 + half_w + 6.0;

    let tc = tier_color(&overview.elo_tier);
    let win_rate_str = fmt_pct(metrics.win_rate);
    let top_weapon_sub = format!("{} kills", fmt_num(metrics.top_weapon_kills as i64));
    let main_class_label = t(lang, &metrics.main_class.name);
    let main_class_sub = fmt_pct(metrics.main_class.pct);

    let row_h = 50.0;
    let gap = 4.0;

    // ELO - full width
    svg.push_str(&stat_cell(t(lang, "stat_elo"), &fmt_num(overview.elo as i64), "", x0, y, col_inner_w, 56.0, Some(BLUE_ACCENT)));
    y += 56.0 + gap;

    // Row: Rating, Tier
    svg.push_str(&stat_cell(t(lang, "stat_rating"), &fmt_num(overview.rating as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_tier"), &overview.elo_tier, "", x1, y, half_w, row_h, Some(tc)));
    y += row_h + gap;

    // Row: Matches, Win Rate
    svg.push_str(&stat_cell(t(lang, "stat_matches"), &fmt_num(overview.matches as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_win_rate"), &win_rate_str, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: K/D, KPM
    svg.push_str(&stat_cell(t(lang, "stat_kd"), &fmt_f2(overview.kd), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_kpm"), &fmt_f2(overview.kills_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: Kills, Infantry Kills
    svg.push_str(&stat_cell(t(lang, "stat_kills"), &fmt_num(overview.kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_infantry_kills"), &fmt_num(overview.infantry_kills as i64), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: Vehicle Kills, SPM
    svg.push_str(&stat_cell(t(lang, "stat_vehicle_kills"), &fmt_num(overview.vehicle_kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_spm"), &fmt_f2(overview.score_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Row: Peak ELO, Platform
    svg.push_str(&stat_cell(t(lang, "stat_peak_elo"), &fmt_num(overview.peak_elo as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_platform"), &overview.platform, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Full-width: Top Weapon, Top Vehicle, Main Class
    svg.push_str(&stat_cell(t(lang, "stat_top_weapon"), &svg_escape(&metrics.top_weapon_name), &top_weapon_sub, x0, y, col_inner_w, 44.0, None));
    y += 44.0 + gap;
    let top_vehicle_sub = format!("{} kills", fmt_num(metrics.top_vehicle_kills as i64));
    svg.push_str(&stat_cell(t(lang, "stat_top_vehicle"), &svg_escape(&metrics.top_vehicle_name), &top_vehicle_sub, x0, y, col_inner_w, 44.0, None));
    y += 44.0 + gap;
    svg.push_str(&stat_cell(t(lang, "stat_main_class"), &main_class_label, &main_class_sub, x0, y, col_inner_w, 44.0, None));
    y += 44.0 + 12.0;

    // ── RADAR section ──
    svg.push_str(&svg_line(0.0, y, w, y, BORDER));
    y += 12.0;
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{y:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_radar"), 0.0, 0.0));
    svg.push_str("</g>\n");
    y += 30.0;

    let radar_area_h = 300.0;
    let radar_cx = w / 2.0;
    let radar_cy = y + radar_area_h / 2.0;
    let radar_max_r = 110.0;
    svg.push_str(&render_radar(
        &metrics.radar.as_array(), lang,
        radar_cx, radar_cy,
        radar_max_r,
        radar_max_r + 25.0,
        10.0,
    ));
    y += radar_area_h + 8.0;

    // ── SPECTRUM section ──
    svg.push_str(&svg_line(0.0, y, w, y, BORDER));
    y += 12.0;
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{y:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_spectrum"), 0.0, 0.0));
    svg.push_str("</g>\n");
    y += 30.0;

    let spec = &metrics.spectrum;
    let pairs = [
        (t(lang, "spec_infantry"), t(lang, "spec_vehicle"), spec.infantry_vehicle, "spec-0"),
        (t(lang, "spec_close"), t(lang, "spec_long"), spec.close_long, "spec-1"),
        (t(lang, "spec_defense"), t(lang, "spec_offense"), spec.def_off, "spec-2"),
        (t(lang, "spec_conservative"), t(lang, "spec_aggressive"), spec.cautious_reckless, "spec-3"),
        (t(lang, "spec_solo"), t(lang, "spec_team"), spec.solo_team, "spec-4"),
        (t(lang, "spec_precision"), t(lang, "spec_suppression"), spec.precision_suppression, "spec-5"),
    ];
    let row_h_spec = 28.0;
    let spec_bar_w = col_inner_w - 140.0;
    for (i, (left, right, pos, gid)) in pairs.iter().enumerate() {
        let row_y = y + (i as f64) * row_h_spec;
        svg.push_str(&render_spectrum_row(
            left, right, *pos,
            pad, row_y,
            60.0, spec_bar_w, gid,
        ));
    }

    // Footer
    let ts = now_utc_string();
    svg.push_str(&render_footer(lang, &ts, w, footer_h, h - footer_h));

    svg.push_str("</svg>\n");
    svg
}

// ===== TIMESTAMP =====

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

// ===== PNG EXPORT =====

pub fn generate_png_from_svg(svg: &str, out_path: &str, scale: f32) -> anyhow::Result<()> {
    let mut fontdb = resvg::usvg::fontdb::Database::new();
    fontdb.load_font_data(FONT_REGULAR_BYTES.to_vec());
    fontdb.load_font_data(FONT_BOLD_BYTES.to_vec());
    fontdb.set_sans_serif_family(FONT_FAMILY);

    let mut opt = resvg::usvg::Options::default();
    *opt.fontdb_mut() = fontdb;
    opt.font_family = FONT_FAMILY.to_string();

    let tree = resvg::usvg::Tree::from_str(svg, &opt)?;
    let size = tree.size();

    let w = (size.width() as f32 * scale) as u32;
    let h = (size.height() as f32 * scale) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)
        .ok_or_else(|| anyhow::anyhow!("Failed to create pixmap {}x{}", w, h))?;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);

    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.save_png(out_path)?;
    Ok(())
}

// ===== MAIN RENDER ENTRY =====

pub fn render_card(
    overview: &PlayerOverview,
    metrics: &PlayerMetrics,
    lang: &Lang,
    layout: &str,
) -> String {
    match layout {
        "portrait" => render_portrait(overview, metrics, lang),
        _ => render_landscape(overview, metrics, lang),
    }
}