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

fn section_label(text: &str, x: f64, y: f64, underline_w: f64, font_size: f64) -> String {
    let text_y = y + font_size + 1.0;
    let line_y = text_y + 8.0;
    format!(
        "{}{}",
        svg_text(x, text_y, text, font_size, PINK_ACCENT, true, "start"),
        svg_line(x, line_y, x + underline_w, line_y, PINK_ACCENT),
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
//
// Two-line layout within each row:
//   [LEFT label ←            → RIGHT label]   (y + label_offset)
//   [====gradient bar with ◆ diamond========]  (y + bar_offset)
//
// Labels use start/end anchors pinned to bar edges — no overflow possible.

fn render_spectrum_row(
    left: &str, right: &str, pos: f64,
    x: f64, y: f64, row_h: f64, bar_w: f64,
    grad_id: &str, font_size: f64,
) -> String {
    // Label+bar block centered within the row height.
    let block_h   = 36.0_f64;
    let y0        = y + (row_h - block_h) / 2.0;
    let label_y   = y0 + 13.0;
    let bar_top   = y0 + 24.0;
    let bar_h     = 6.0;
    let bar_cy    = bar_top + bar_h / 2.0;
    let d_sz      = 14.0;
    let d_cx      = x + pos.clamp(0.0, 1.0) * bar_w;

    format!(
        "{lbl_l}{lbl_r}{bar}{diamond}",
        lbl_l  = svg_text(x,       label_y, left,  font_size, TEXT_MID, true, "start"),
        lbl_r  = svg_text(x+bar_w, label_y, right, font_size, TEXT_MID, true, "end"),
        bar    = format!(
            "<rect x=\"{x:.1}\" y=\"{bt:.1}\" width=\"{bar_w:.1}\" height=\"{bar_h}\" rx=\"3\" fill=\"url(#{grad_id})\" opacity=\"0.85\"/>",
            bt = bar_top,
        ),
        diamond = format!(
            "<polygon points=\"{cx:.1},{t:.1} {r:.1},{m:.1} {cx:.1},{b:.1} {l:.1},{m:.1}\" fill=\"{PINK_ACCENT}\"/>",
            cx = d_cx,
            t  = bar_cy - d_sz / 2.0,
            r  = d_cx + d_sz / 2.0,
            m  = bar_cy,
            b  = bar_cy + d_sz / 2.0,
            l  = d_cx - d_sz / 2.0,
        ),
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

fn render_footer(lang: &Lang, card_w: f64, footer_h: f64, y: f64) -> String {
    let github = "github.com/GuitaristRin/enlisted-stats-viewer";
    format!(
        "<g transform=\"translate(0,{y:.0})\">{bg}{line}{source}{gh}</g>",
        bg = svg_rect(0.0, 0.0, card_w, footer_h, BG_DARK, 0.0),
        line = svg_line(0.0, 0.0, card_w, 0.0, BORDER),
        source = svg_text(28.0, 26.0, t(lang, "footer_source"), 10.0, TEXT_DIM, false, "start"),
        gh = svg_text(card_w - 28.0, 26.0, github, 10.0, TEXT_DIM, false, "end"),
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
    let w         = 1200.0_f64;
    let h         = 820.0_f64;
    let header_h  = 80.0_f64;
    let footer_h  = 36.0_f64;

    // ── Column widths ──
    // Radar wider so labels have breathing room; spectrum wider for balanced bars.
    let col_radar_w    = 420.0_f64;
    let col_spectrum_w = 320.0_f64;
    let col_stats_w    = w - col_radar_w - col_spectrum_w; // 460

    let content_top    = header_h + 12.0;          // 92
    let content_bottom = h - footer_h - 8.0;       // 776
    let content_h      = content_bottom - content_top; // 684
    let section_lbl_h  = 36.0_f64;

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

    // Background + accent bars
    svg.push_str(&svg_rect(0.0, 0.0, w, h, BG_CARD, 0.0));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"{w:.0}\" height=\"3\" fill=\"url(#top-grad)\"/>"));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"4\" height=\"{h:.0}\" fill=\"{BLUE_ACCENT}\"/>"));

    // Header
    svg.push_str(&render_header(overview, lang, w, header_h));
    svg.push_str(&svg_line(0.0, header_h, w, header_h, BORDER));

    // ══════════════════════════════════
    // ── RADAR column (0 .. 420) ──
    // ══════════════════════════════════
    let radar_pad = 20.0_f64;
    let radar_ul_w = col_radar_w - radar_pad * 2.0; // 380

    svg.push_str(&format!("<g transform=\"translate({radar_pad:.0},{content_top:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_radar"), 0.0, 0.0, radar_ul_w, 13.0));
    svg.push_str("</g>\n");

    // Radar centered in column, with enough room for labels.
    // label_r = max_r + 30; ensure cx + label_r + longest_label ≤ col_radar_w.
    // Longest right-side label: "SURVIVABILITY" ≈ 80px at font 10.
    // cx + label_r*sin60 + 80 ≤ 420  →  label_r ≤ 126
    let radar_cx    = col_radar_w / 2.0;                            // 210
    let radar_cy    = content_top + section_lbl_h + (content_h - section_lbl_h) / 2.0; // ≈ 452
    // max_r=112: axis-1 label at x=335, "SURVIVABILITY"(80px) → 415 < 420. ✓
    let radar_max_r = 112.0_f64;
    let radar_lbl_r = 144.0_f64;

    svg.push_str(&render_radar(
        &metrics.radar.as_array(), lang,
        radar_cx, radar_cy,
        radar_max_r, radar_lbl_r,
        10.0,
    ));

    // Vertical divider 1
    let div1_x = col_radar_w;
    svg.push_str(&svg_line(div1_x, header_h, div1_x, h - footer_h, BORDER));

    // ══════════════════════════════════
    // ── STATS column (420 .. 880) ──
    // ══════════════════════════════════
    let stats_pad    = 20.0_f64;
    let stats_x      = div1_x + stats_pad;             // 440
    let col_inner_w  = col_stats_w - stats_pad * 2.0;  // 420
    let half_w       = (col_inner_w - 8.0) / 2.0;      // 206

    let stats_ul_w   = col_inner_w; // underline spans full inner width

    svg.push_str(&format!("<g transform=\"translate({stats_x:.0},{content_top:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_stats"), 0.0, 0.0, stats_ul_w, 13.0));
    svg.push_str("</g>\n");

    let tc               = tier_color(&overview.elo_tier);
    let win_rate_str     = fmt_pct(metrics.win_rate);
    let top_weapon_sub   = format!("{} kills", fmt_num(metrics.top_weapon_kills as i64));
    let top_vehicle_sub  = format!("{} kills", fmt_num(metrics.top_vehicle_kills as i64));
    let main_class_label = t(lang, &metrics.main_class.name);
    let main_class_sub   = fmt_pct(metrics.main_class.pct);

    let x0     = stats_x;
    let x1     = x0 + half_w + 8.0;
    let row_h  = 56.0_f64;
    let gap    = 6.0_f64;
    let mut y  = content_top + section_lbl_h;

    // ELO hero cell
    svg.push_str(&stat_cell(t(lang, "stat_elo"), &fmt_num(overview.elo as i64), "", x0, y, col_inner_w, 66.0, Some(BLUE_ACCENT)));
    y += 66.0 + gap;

    // Rating | Tier
    svg.push_str(&stat_cell(t(lang, "stat_rating"), &fmt_num(overview.rating as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_tier"), &overview.elo_tier, "", x1, y, half_w, row_h, Some(tc)));
    y += row_h + gap;

    // Matches | Win Rate
    svg.push_str(&stat_cell(t(lang, "stat_matches"), &fmt_num(overview.matches as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_win_rate"), &win_rate_str, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // K/D | KPM
    svg.push_str(&stat_cell(t(lang, "stat_kd"), &fmt_f2(overview.kd), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_kpm"), &fmt_f2(overview.kills_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Total Kills | Infantry Kills
    svg.push_str(&stat_cell(t(lang, "stat_kills"), &fmt_num(overview.kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_infantry_kills"), &fmt_num(overview.infantry_kills as i64), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Vehicle Kills | Score/Min
    svg.push_str(&stat_cell(t(lang, "stat_vehicle_kills"), &fmt_num(overview.vehicle_kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_spm"), &fmt_f2(overview.score_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Peak ELO | Platform
    svg.push_str(&stat_cell(t(lang, "stat_peak_elo"), &fmt_num(overview.peak_elo as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_platform"), &overview.platform, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Full-width cells
    let fw_h = 50.0_f64;
    let fw_gap = 5.0_f64;
    svg.push_str(&stat_cell(t(lang, "stat_top_weapon"),  &svg_escape(t(lang, &metrics.top_weapon_name)),  &top_weapon_sub,  x0, y, col_inner_w, fw_h, None));
    y += fw_h + fw_gap;
    svg.push_str(&stat_cell(t(lang, "stat_top_vehicle"), &svg_escape(t(lang, &metrics.top_vehicle_name)), &top_vehicle_sub, x0, y, col_inner_w, fw_h, None));
    y += fw_h + fw_gap;
    svg.push_str(&stat_cell(t(lang, "stat_main_class"), &main_class_label, &main_class_sub, x0, y, col_inner_w, fw_h, None));

    // Vertical divider 2
    let div2_x = col_radar_w + col_stats_w; // 880
    svg.push_str(&svg_line(div2_x, header_h, div2_x, h - footer_h, BORDER));

    // ══════════════════════════════════
    // ── SPECTRUM column (880 .. 1200) ──
    // ══════════════════════════════════
    let spec_pad     = 16.0_f64;
    let spec_x       = div2_x + spec_pad;                               // 896
    let spec_bar_w   = w - spec_x - spec_pad;                           // 288
    let spec_ul_w    = spec_bar_w;

    svg.push_str(&format!("<g transform=\"translate({spec_x:.0},{content_top:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_spectrum"), 0.0, 0.0, spec_ul_w, 13.0));
    svg.push_str("</g>\n");

    let spec = &metrics.spectrum;
    let pairs = [
        (t(lang, "spec_infantry"), t(lang, "spec_vehicle"),       spec.infantry_vehicle,        "spec-0"),
        (t(lang, "spec_close"),    t(lang, "spec_long"),           spec.close_long,              "spec-1"),
        (t(lang, "spec_defense"),  t(lang, "spec_offense"),        spec.def_off,                 "spec-2"),
        (t(lang, "spec_conservative"), t(lang, "spec_aggressive"), spec.cautious_reckless,       "spec-3"),
        (t(lang, "spec_solo"),     t(lang, "spec_team"),           spec.solo_team,               "spec-4"),
        (t(lang, "spec_precision"),t(lang, "spec_suppression"),    spec.precision_suppression,   "spec-5"),
    ];

    // Rows fill the full column height below the section label.
    let spec_avail  = content_h - section_lbl_h;
    let row_h_spec  = spec_avail / 6.0;
    let spec_row_y0 = content_top + section_lbl_h;

    for (i, (left, right, pos, gid)) in pairs.iter().enumerate() {
        let row_y = spec_row_y0 + (i as f64) * row_h_spec;
        svg.push_str(&render_spectrum_row(
            left, right, *pos,
            spec_x, row_y, row_h_spec, spec_bar_w, gid, 10.0,
        ));
    }

    // Footer
    svg.push_str(&render_footer(lang, w, footer_h, h - footer_h));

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
    let w        = 540.0_f64;
    let h        = 1400.0_f64;
    let header_h = 80.0_f64;
    let footer_h = 36.0_f64;
    let pad      = 20.0_f64;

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

    // Background + accent bars
    svg.push_str(&svg_rect(0.0, 0.0, w, h, BG_CARD, 0.0));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"{w:.0}\" height=\"3\" fill=\"url(#top-grad)\"/>"));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"4\" height=\"{h:.0}\" fill=\"{BLUE_ACCENT}\"/>"));

    // Header
    svg.push_str(&render_header(overview, lang, w, header_h));
    svg.push_str(&svg_line(0.0, header_h, w, header_h, BORDER));

    let col_inner_w = w - pad * 2.0; // 500
    let half_w      = (col_inner_w - 6.0) / 2.0; // 247
    let x0          = pad;
    let x1          = x0 + half_w + 6.0;

    // ══════════════════════════════════
    // ── STATS section ──
    // ══════════════════════════════════
    let mut y = header_h + 12.0; // 92
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{y:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_stats"), 0.0, 0.0, col_inner_w, 14.0));
    svg.push_str("</g>\n");
    y += 32.0; // 124

    let tc           = tier_color(&overview.elo_tier);
    let win_rate_str = fmt_pct(metrics.win_rate);
    let main_class_label = t(lang, &metrics.main_class.name);
    let main_class_sub   = fmt_pct(metrics.main_class.pct);
    let top_weapon_sub   = format!("{} kills", fmt_num(metrics.top_weapon_kills as i64));
    let top_vehicle_sub  = format!("{} kills", fmt_num(metrics.top_vehicle_kills as i64));

    let row_h = 50.0_f64;
    let gap   = 4.0_f64;

    // ELO hero cell
    svg.push_str(&stat_cell(t(lang, "stat_elo"), &fmt_num(overview.elo as i64), "", x0, y, col_inner_w, 58.0, Some(BLUE_ACCENT)));
    y += 58.0 + gap;

    // Rating | Tier
    svg.push_str(&stat_cell(t(lang, "stat_rating"), &fmt_num(overview.rating as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_tier"), &overview.elo_tier, "", x1, y, half_w, row_h, Some(tc)));
    y += row_h + gap;

    // Matches | Win Rate
    svg.push_str(&stat_cell(t(lang, "stat_matches"), &fmt_num(overview.matches as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_win_rate"), &win_rate_str, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // K/D | KPM
    svg.push_str(&stat_cell(t(lang, "stat_kd"), &fmt_f2(overview.kd), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_kpm"), &fmt_f2(overview.kills_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Kills | Infantry Kills
    svg.push_str(&stat_cell(t(lang, "stat_kills"), &fmt_num(overview.kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_infantry_kills"), &fmt_num(overview.infantry_kills as i64), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Vehicle Kills | Score/Min
    svg.push_str(&stat_cell(t(lang, "stat_vehicle_kills"), &fmt_num(overview.vehicle_kills as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_spm"), &fmt_f2(overview.score_per_min), "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Peak ELO | Platform
    svg.push_str(&stat_cell(t(lang, "stat_peak_elo"), &fmt_num(overview.peak_elo as i64), "", x0, y, half_w, row_h, None));
    svg.push_str(&stat_cell(t(lang, "stat_platform"), &overview.platform, "", x1, y, half_w, row_h, None));
    y += row_h + gap;

    // Full-width cells
    let fw_h   = 46.0_f64;
    let fw_gap = 4.0_f64;
    svg.push_str(&stat_cell(t(lang, "stat_top_weapon"),  &svg_escape(t(lang, &metrics.top_weapon_name)),  &top_weapon_sub,  x0, y, col_inner_w, fw_h, None));
    y += fw_h + fw_gap;
    svg.push_str(&stat_cell(t(lang, "stat_top_vehicle"), &svg_escape(t(lang, &metrics.top_vehicle_name)), &top_vehicle_sub, x0, y, col_inner_w, fw_h, None));
    y += fw_h + fw_gap;
    svg.push_str(&stat_cell(t(lang, "stat_main_class"), &main_class_label, &main_class_sub, x0, y, col_inner_w, fw_h, None));
    y += fw_h + 14.0;

    // ══════════════════════════════════
    // ── RADAR section ──
    // ══════════════════════════════════
    svg.push_str(&svg_line(0.0, y, w, y, BORDER));
    y += 14.0;
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{y:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_radar"), 0.0, 0.0, col_inner_w, 14.0));
    svg.push_str("</g>\n");
    y += 32.0;

    // Radar: max_r=95, label_r=120 ensures labels stay inside 540px wide card.
    // cx=270 (center), label_r*sin60=104 → rightmost label at 374+~78=452 < 520. ✓
    let radar_area_h = 300.0_f64;
    let radar_cx     = w / 2.0;  // 270
    let radar_cy     = y + radar_area_h / 2.0;
    svg.push_str(&render_radar(
        &metrics.radar.as_array(), lang,
        radar_cx, radar_cy,
        95.0, 120.0,
        11.0,
    ));
    y += radar_area_h + 10.0;

    // ══════════════════════════════════
    // ── SPECTRUM section ──
    // ══════════════════════════════════
    svg.push_str(&svg_line(0.0, y, w, y, BORDER));
    y += 14.0;
    svg.push_str(&format!("<g transform=\"translate({pad:.0},{y:.0})\">"));
    svg.push_str(&section_label(t(lang, "section_spectrum"), 0.0, 0.0, col_inner_w, 14.0));
    svg.push_str("</g>\n");
    y += 32.0;

    // Remaining height from here to footer, divided among 6 rows.
    let footer_top  = h - footer_h; // 1364
    let spec_avail  = footer_top - y - 6.0; // leave 6px bottom breathing room
    let row_h_spec  = (spec_avail / 6.0).max(28.0);

    let spec = &metrics.spectrum;
    let pairs = [
        (t(lang, "spec_infantry"), t(lang, "spec_vehicle"),       spec.infantry_vehicle,      "spec-0"),
        (t(lang, "spec_close"),    t(lang, "spec_long"),           spec.close_long,            "spec-1"),
        (t(lang, "spec_defense"),  t(lang, "spec_offense"),        spec.def_off,               "spec-2"),
        (t(lang, "spec_conservative"), t(lang, "spec_aggressive"), spec.cautious_reckless,     "spec-3"),
        (t(lang, "spec_solo"),     t(lang, "spec_team"),           spec.solo_team,             "spec-4"),
        (t(lang, "spec_precision"),t(lang, "spec_suppression"),    spec.precision_suppression, "spec-5"),
    ];
    for (i, (left, right, pos, gid)) in pairs.iter().enumerate() {
        let row_y = y + (i as f64) * row_h_spec;
        svg.push_str(&render_spectrum_row(
            left, right, *pos,
            x0, row_y, row_h_spec, col_inner_w, gid, 12.0,
        ));
    }

    // Footer
    svg.push_str(&render_footer(lang, w, footer_h, h - footer_h));

    svg.push_str("</svg>\n");
    svg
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

pub fn generate_png_bytes_from_svg(svg: &str, scale: f32) -> anyhow::Result<Vec<u8>> {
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
    Ok(pixmap.encode_png()?)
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