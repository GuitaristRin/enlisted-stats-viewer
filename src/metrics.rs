use crate::models::{PlayerOverview, StatEntry, VehicleEntry, WeaponEntry};

// ── Radar axes (0.0–1.0) ──

#[derive(Debug, Clone)]
pub struct RadarMetrics {
    pub firepower: f64,
    pub survivability: f64,
    pub battle_impact: f64,
    pub vehicle_affinity: f64,
    pub team_support: f64,
    pub versatility: f64,
}

impl RadarMetrics {
    /// Values in clockwise order starting from top (axis 0).
    pub fn as_array(&self) -> [f64; 6] {
        [
            self.firepower,
            self.survivability,
            self.battle_impact,
            self.vehicle_affinity,
            self.team_support,
            self.versatility,
        ]
    }
}

// ── Spectrum bars (0.0–1.0 bipolar position) ──

#[derive(Debug, Clone)]
pub struct SpectrumMetrics {
    /// 0 = infantry, 1 = vehicle
    pub infantry_vehicle: f64,
    /// 0 = close range, 1 = long range
    pub close_long: f64,
    /// 0 = defensive, 1 = offensive
    pub def_off: f64,
    /// 0 = cautious, 1 = reckless
    pub cautious_reckless: f64,
    /// 0 = solo, 1 = team
    pub solo_team: f64,
    /// 0 = precision, 1 = suppression
    pub precision_suppression: f64,
}

// ── Main class result ──

#[derive(Debug, Clone)]
pub struct MainClass {
    pub name: String,   // i18n key like "class_rifleman"
    pub pct: f64,       // 0.0–1.0
}

// ── All derived metrics ──

#[derive(Debug, Clone)]
pub struct PlayerMetrics {
    pub radar: RadarMetrics,
    pub spectrum: SpectrumMetrics,
    pub main_class: MainClass,
    pub top_weapon_name: String,
    pub top_weapon_kills: i32,
    pub top_vehicle_name: String,
    pub top_vehicle_kills: i32,
    pub win_rate: f64,
}

// ── Helper: stat lookup ──

/// Classify a weapon name into a "long-range weight" (0.0 = very close, 1.0 = very long).
fn weapon_long_range_weight(name: &str) -> f64 {
    let n = name.to_lowercase();

    // ── Sniper / scoped rifles → long range ──
    if n.contains("sniper") || n.contains("scout") || n.contains("scoped")
        || n.contains("瞄准") || n.contains("狙")
    {
        return 0.95;
    }

    // ── Shotguns → very close ──
    if n.contains("shotgun") || n.contains("霰弹") || n.contains("auto-5")
        || n.contains("winchester")
    {
        return 0.05;
    }

    // ── SMGs → close range ──
    if n.contains("submachine") || n.contains("smg") || n.contains("冲锋")
        || n.contains("mp ") || n.contains("ppsh") || n.contains("pps")
        || n.contains("thompson") || n.contains("sten") || n.contains("owen")
        || n.contains("austen") || n.contains("lanchester") || n.contains("nambu")
        || n.contains("type 10") || n.contains("type 2") || n.contains("beretta m")
        || n.contains("maschinenpistole") || n.contains("m3 ") || n.contains("grease")
        || n.contains("carl gustaf") || n.contains("kp ")
    {
        return 0.10;
    }

    // ── LMGs / MGs → short-medium suppressive (was 0.65, corrected down) ──
    if n.contains("machine gun") || n.contains("lmg") || n.contains("机关枪")
        || n.contains("机枪") || n.contains("dp-") || n.contains("bar ")
        || n.contains("bren") || n.contains("m1919") || n.contains("m1918")
        || n.contains("m1941") || n.contains("mg34") || n.contains("mg42")
        || n.contains("mg 34") || n.contains("mg 42")
        || n.contains("maschinengewehr") || n.contains("mg ")
        || n.contains("type 11") || n.contains("type 96") || n.contains("type 99")
    {
        return 0.30;
    }

    // ── Assault / auto rifles → short-medium ──
    if n.contains("assault") || n.contains("stg") || n.contains("sturmgewehr")
        || n.contains("突") || n.contains("fg42") || n.contains("fg 42")
        || n.contains("m2 carbine") || n.contains("avt") || n.contains("自动")
        || n.contains("m1918")
    {
        return 0.20;
    }

    // ── Semi-auto rifles → medium ──
    if n.contains("garand") || n.contains("svt") || n.contains("g43")
        || n.contains("g 43") || n.contains("gew") || n.contains("mondragon")
        || n.contains("m1 carbine") || n.contains("m1a1")
    {
        return 0.40;
    }

    // ── Standard rifles (bolt-action) → medium-long ──
    if n.contains("rifle") || n.contains("mauser") || n.contains("mosin")
        || n.contains("enfield") || n.contains("springfield")
        || n.contains("carcano") || n.contains("arisk")
        || n.contains("vz.") || n.contains("mannlicher")
        || n.contains("mas ") || n.contains("lebel") || n.contains("berthier")
        || n.contains("fucile") || n.contains("m38") || n.contains("mas-")
        || n.contains("type 38") || n.contains("有坂") || n.contains("ross")
        || n.contains("krag") || n.contains("kar") || n.contains("步枪")
        || n.contains("m1903")
    {
        return 0.75;
    }

    // ── Pistols / revolvers → very close ──
    if n.contains("pistol") || n.contains("手枪") || n.contains("revolver")
        || n.contains("pistole") || n.contains("nagant") || n.contains("colt")
        || n.contains("webley") || n.contains("luger") || n.contains("browning hp")
        || n.contains("tt-") || n.contains("ppk") || n.contains("m1911")
    {
        return 0.05;
    }

    // ── Default (grenades, equipment, etc.) → medium-close ──
    0.30
}

fn stat(stats: &[StatEntry], key: &str) -> f64 {
    stats
        .iter()
        .find(|s| s.key == key)
        .map(|s| s.total as f64)
        .unwrap_or(0.0)
}

// ── Sharp saturation helper: x² / (x² + k²) ──
// Creates sharper differentiation than linear x/(x+k).
// At x=k the output is 0.5; below k it drops faster, above k it rises faster.
fn sharpen(x: f64, k: f64) -> f64 {
    if x <= 0.0 { 0.0 } else {
        let x2 = x * x;
        let k2 = k * k;
        x2 / (x2 + k2)
    }
}

// ── Compute ──

pub fn compute_metrics(
    overview: &PlayerOverview,
    stats: &[StatEntry],
    weapons: &[WeaponEntry],
    vehicles: &[VehicleEntry],
) -> PlayerMetrics {
    let matches_f = overview.matches.max(1) as f64;
    let total_kills = overview.kills.max(1) as f64;
    let kd = overview.kd;
    let spm = overview.score_per_min;
    let win_rate = if overview.matches > 0 {
        overview.wins as f64 / overview.matches as f64
    } else {
        0.0
    };

    let veh_kills = overview.vehicle_kills as f64;
    let veh_count = vehicles.len() as f64;

    let assists = stat(stats, "assists");
    let deaths = stat(stats, "deaths");
    let deaths_per_match = deaths / matches_f;

    let bkp = stat(stats, "best_possessed_infantry_killstreak");
    let bkp_per_match = bkp / matches_f;

    let weapons_used = weapons.len() as f64;

    // ── Main class ──
    let class_keys = [
        ("kills_by_rifle_kind",       "class_rifleman"),
        ("kills_by_engineer_kind",    "class_engineer"),
        ("kills_by_radioman_kind",    "class_radioman"),
        ("kills_by_anti_tank_kind",   "class_anti_tank"),
        ("kills_by_tanker_kind",      "class_tanker"),
        ("kills_by_mgun_kind",        "class_mgunner"),
        ("kills_by_sniper_kind",      "class_sniper"),
        ("kills_by_assault_kind",     "class_assaulter"),
        ("kills_by_mortarman_kind",   "class_mortarman"),
    ];

    let class_values: Vec<(f64, &str)> = class_keys
        .iter()
        .map(|(k, label)| (stat(stats, k), *label))
        .collect();

    let class_sum: f64 = class_values.iter().map(|(v, _)| v).sum();
    let (max_val, max_label) = class_values
        .iter()
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
        .copied()
        .unwrap_or((0.0, "class_rifleman"));

    let main_class_pct = if class_sum > 0.0 { max_val / class_sum } else { 0.0 };

    let main_class = MainClass {
        name: max_label.to_string(),
        pct: main_class_pct,
    };

    // ── Radar ──

    // Firepower: squared soft sat, k=3 kpm (elite at 7+ kpm → ~0.84, avg at 3 kpm → 0.50)
    let firepower = sharpen(overview.kills_per_min, 3.0);

    // Survivability: deaths per match (squared) + killstreaks + small KD nudge
    // k_dpm=30, k_bkp=10, k_kd=2
    let surv_death = 1.0 - sharpen(deaths_per_match, 30.0);
    let surv_streak = sharpen(bkp_per_match, 10.0);
    let surv_kd = sharpen(kd, 2.0);
    let survivability = (surv_death * 0.35 + surv_streak * 0.35 + surv_kd * 0.30).min(1.0).max(0.0);

    // Battle Impact: SPM (squared) + win rate
    let battle_impact = (sharpen(spm, 200.0) * 0.55 + win_rate * 0.45).min(1.0);

    // Vehicle Affinity: vehicle kill ratio + vehicle breadth + anti-vehicle
    // Use squared sat for intensity to spread infantry vs vehicle players
    let veh_ratio = veh_kills / total_kills;
    let veh_intensity = sharpen(veh_ratio * 10.0, 2.0);  // 20% veh kills → 0.50
    let veh_breadth = (veh_count / 12.0).min(1.0);
    let tank_kills_pm = stat(stats, "tank_kills") / matches_f;
    let at_vehicle = sharpen(tank_kills_pm, 1.5);
    let vehicle_affinity = (veh_intensity * 0.50 + veh_breadth * 0.25 + at_vehicle * 0.25).min(1.0);

    // Team Support: broader signal set, squared sat for sharper differentiation
    let rally_pm = stat(stats, "engineer_rally_point_usage") / matches_f;
    let build_pm = stat(stats, "engineer_building_usage") / matches_f;
    let fort_pm = stat(stats, "fortification_built") / matches_f;
    let assist_pm = assists / matches_f;
    let ms_pm = stat(stats, "owned_mobile_spawn_usage") / matches_f;
    let capture_pm = stat(stats, "points_captured") / matches_f;

    let team_support = (
        sharpen(rally_pm, 5.0) * 0.20
        + sharpen(build_pm, 8.0) * 0.15
        + sharpen(fort_pm, 5.0) * 0.10
        + sharpen(assist_pm, 6.0) * 0.20
        + sharpen(ms_pm, 3.0) * 0.20
        + sharpen(capture_pm, 2.0) * 0.15
    ).min(1.0);

    // Versatility: weapon diversity + class spread
    // weapon_div = min(weapons_used/80, 1) was too saturating for veteran players.
    // Use sharpen with k=20: 20 weapons → 0.50, 60 weapons → 0.90
    let weapon_div = sharpen(weapons_used, 20.0);
    // class_div = how evenly spread the player is across classes (1 - main_class_pct)
    let class_div = 1.0 - main_class_pct;
    // Top weapon concentration: if top weapon dominates, versatility drops
    let top_wep_kills = weapons.iter().map(|w| w.kills).max().unwrap_or(0) as f64;
    let top_wep_conc = if total_kills > 0.0 { top_wep_kills / total_kills } else { 0.0 };
    let conc_div = 1.0 - top_wep_conc;

    let versatility = (
        weapon_div * 0.30
        + class_div * 0.35
        + conc_div * 0.35
    ).min(1.0);

    let radar = RadarMetrics {
        firepower,
        survivability,
        battle_impact,
        vehicle_affinity,
        team_support,
        versatility,
    };

    // ── Spectrum ──

    let long_range_kills = stat(stats, "long_range_kills");
    let melee_kills = stat(stats, "melee_kills");
    let atk_kills = stat(stats, "kills_while_attacking_point");
    let def_kills = stat(stats, "kills_while_defending_point");
    let headshots = stat(stats, "headshots");

    // ── infantry_vehicle ──
    let infantry_vehicle = {
        let raw = veh_ratio;
        0.5 + (raw - 0.5) * 0.8
    };

    // ── close_long: weapon-range weighted average ──
    let close_long = {
        let total_wep_kills: f64 = weapons.iter().map(|w| w.kills as f64).sum();
        let weighted_sum: f64 = weapons
            .iter()
            .map(|w| w.kills as f64 * weapon_long_range_weight(&w.name))
            .sum();
        if total_wep_kills > 0.0 {
            weighted_sum / total_wep_kills
        } else {
            let denom = long_range_kills + melee_kills;
            if denom > 0.0 { long_range_kills / denom } else { 0.5 }
        }
    };

    // ── def_off: attacking vs defending kills ──
    let def_off = {
        let denom = atk_kills + def_kills;
        if denom > 0.0 { atk_kills / denom } else { 0.5 }
    };

    // ── cautious_reckless: aggression from atk ratio, melee, deaths, captures ──
    let cautious_reckless = {
        let atk_ratio = atk_kills / (atk_kills + def_kills + 1.0);
        let melee_rate = (melee_kills / total_kills * 10.0).min(1.0);
        let death_aggro = (deaths_per_match / 60.0).min(1.0);
        let cap_pm = stat(stats, "points_captured") / matches_f;
        let cap_aggro = (cap_pm / 2.0).min(1.0);

        (atk_ratio * 0.40 + melee_rate * 0.20 + death_aggro * 0.20 + cap_aggro * 0.20).min(1.0)
    };

    // ── solo_team ──
    let solo_team = (
        sharpen(assist_pm, 6.0) * 0.25
        + sharpen(rally_pm, 5.0) * 0.25
        + sharpen(build_pm, 8.0) * 0.15
        + sharpen(ms_pm, 3.0) * 0.20
        + sharpen(fort_pm, 5.0) * 0.15
    ).min(1.0);

    // ── precision_suppression: weapon mix (stretched) + headshot rate ──
    let precision_suppression = {
        let precision_kills = stat(stats, "rifle_kills")
            + stat(stats, "semiauto_kills")
            + stat(stats, "shotgun_kills")
            + stat(stats, "pistol_kills");
        let suppression_kills = stat(stats, "submachine_gun_kills")
            + stat(stats, "machine_gun_kills");

        // All gun kills (excludes weapons that can't headshot)
        let gun_kills = (total_kills
            - stat(stats, "artillery_kills")
            - stat(stats, "grenade_kills")
            - stat(stats, "melee_kills")
            - stat(stats, "launcher_kills")
            - stat(stats, "mortar_kills")
            - stat(stats, "flamethrower_kills")
            - veh_kills)
            .max(1.0);
        let raw_headshot_rate = (headshots / gun_kills).min(1.0);

        // Weapon mix bias — stretch toward 0/1 for sharper separation
        let raw_bias = if precision_kills + suppression_kills > 0.0 {
            suppression_kills / (precision_kills + suppression_kills)
        } else {
            0.5
        };
        // Stretch: amplify deviation from 0.5 by 1.5x
        let weapon_bias = ((raw_bias - 0.5) * 1.5 + 0.5).clamp(0.0, 1.0);

        // Headshot penalty: 20%+ headshot rate → fully precision
        let headshot_penalty = 1.0 - (raw_headshot_rate / 0.20).min(1.0);

        // Higher weapon_bias weight for sharper separation
        (weapon_bias * 0.65 + headshot_penalty * 0.35).min(1.0)
    };

    let spectrum = SpectrumMetrics {
        infantry_vehicle: infantry_vehicle.clamp(0.0, 1.0),
        close_long: close_long.clamp(0.0, 1.0),
        def_off: def_off.clamp(0.0, 1.0),
        cautious_reckless: cautious_reckless.clamp(0.0, 1.0),
        solo_team: solo_team.clamp(0.0, 1.0),
        precision_suppression: precision_suppression.clamp(0.0, 1.0),
    };

    // ── Top weapon ──
    let top = weapons.iter().max_by_key(|w| w.kills);
    let top_weapon_name = top.map(|w| w.name.clone()).unwrap_or_default();
    let top_weapon_kills = top.map(|w| w.kills).unwrap_or(0);

    // ── Top vehicle ──
    let top_veh = vehicles.iter().max_by_key(|v| v.kills);
    let top_vehicle_name = top_veh.map(|v| v.name.clone()).unwrap_or_default();
    let top_vehicle_kills = top_veh.map(|v| v.kills).unwrap_or(0);

    PlayerMetrics {
        radar,
        spectrum,
        main_class,
        top_weapon_name,
        top_weapon_kills,
        top_vehicle_name,
        top_vehicle_kills,
        win_rate,
    }
}