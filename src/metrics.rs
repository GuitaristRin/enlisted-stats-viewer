use crate::models::{PlayerOverview, StatEntry, VehicleEntry, WeaponEntry};

// ── Radar axes (0.0–1.0) ──

#[derive(Debug, Clone)]
pub struct RadarMetrics {
    pub kill_output: f64,
    pub survivability: f64,
    pub battle_impact: f64,
    pub vehicle_mastery: f64,
    pub team_support: f64,
    pub versatility: f64,
}

impl RadarMetrics {
    /// Values in clockwise order starting from top (axis 0).
    pub fn as_array(&self) -> [f64; 6] {
        [
            self.kill_output,
            self.survivability,
            self.battle_impact,
            self.vehicle_mastery,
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

fn stat(stats: &[StatEntry], key: &str) -> f64 {
    stats
        .iter()
        .find(|s| s.key == key)
        .map(|s| s.total as f64)
        .unwrap_or(0.0)
}

// ── Compute ──

pub fn compute_metrics(
    overview: &PlayerOverview,
    stats: &[StatEntry],
    weapons: &[WeaponEntry],
    vehicles: &[VehicleEntry],
) -> PlayerMetrics {
    let matches = overview.matches.max(1) as f64;
    let total_kills = overview.kills.max(1) as f64;
    let kd = overview.kd;
    let spm = overview.score_per_min;
    let win_rate = if overview.matches > 0 {
        overview.wins as f64 / overview.matches as f64
    } else {
        0.0
    };

    let kills_per_match = total_kills / matches;
    let veh_kills = overview.vehicle_kills as f64;
    let veh_count = vehicles.len() as f64;

    let assists = stat(stats, "assists");
    let assist_rate = assists / total_kills;

    let spawns_pm = stat(stats, "friendly_fire_squad_spawns") / matches;
    let eng_pm = (stat(stats, "engineer_building_usage") + stat(stats, "fortification_built")) / matches;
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
    let kill_output = (kills_per_match / 60.0).min(1.0);
    let survivability = (kd / 3.0).min(1.0);
    let battle_impact = (((spm / 400.0).min(1.0) * 0.6) + (win_rate * 0.4)).min(1.0);
    let vehicle_mastery = ((veh_kills / total_kills * 2.5) + (veh_count / 12.0 * 0.4)).min(1.0);
    let team_support = (((spawns_pm / 15.0).min(1.0) * 0.5)
        + ((assist_rate / 0.2).min(1.0) * 0.25)
        + ((eng_pm / 10.0).min(1.0) * 0.25))
        .min(1.0);
    let versatility = (((weapons_used / 80.0).min(1.0) * 0.6)
        + ((1.0 - main_class_pct) * 0.4))
        .min(1.0);

    let radar = RadarMetrics {
        kill_output,
        survivability,
        battle_impact,
        vehicle_mastery,
        team_support,
        versatility,
    };

    // ── Spectrum ──
    let long_range_kills = stat(stats, "long_range_kills");
    let melee_kills = stat(stats, "melee_kills");
    let atk_kills = stat(stats, "kills_while_attacking_point");
    let def_kills = stat(stats, "kills_while_defending_point");
    let deaths_per_match = stat(stats, "deaths") / matches;
    let headshots = stat(stats, "headshots");
    let area_kills = stat(stats, "artillery_kills")
        + stat(stats, "machine_gun_kills")
        + stat(stats, "grenade_kills");

    let infantry_vehicle = veh_kills / total_kills;
    let close_long = {
        let denom = long_range_kills + melee_kills;
        if denom > 0.0 { long_range_kills / denom } else { 0.5 }
    };
    let def_off = {
        let denom = atk_kills + def_kills;
        if denom > 0.0 { atk_kills / denom } else { 0.5 }
    };
    let cautious_reckless = (deaths_per_match / 35.0).min(1.0);

    let assist_norm = (assist_rate / 0.25).min(1.0);
    let spawn_norm = (spawns_pm / 20.0).min(1.0);
    let solo_team = (assist_norm + spawn_norm) / 2.0;

    let precision_suppression = {
        let denom = headshots + area_kills;
        if denom > 0.0 { area_kills / denom } else { 0.5 }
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
