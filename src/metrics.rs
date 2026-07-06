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

    // ── LMGs / MGs → medium-long ──
    if n.contains("machine gun") || n.contains("lmg") || n.contains("机关枪")
        || n.contains("机枪") || n.contains("dp-") || n.contains("bar ")
        || n.contains("bren") || n.contains("m1919") || n.contains("m1918")
        || n.contains("m1941") || n.contains("mg34") || n.contains("mg42")
        || n.contains("mg 34") || n.contains("mg 42")
        || n.contains("maschinengewehr") || n.contains("mg ")
        || n.contains("type 11") || n.contains("type 96") || n.contains("type 99")
    {
        return 0.65;
    }

    // ── Assault / auto rifles → short-medium ──
    if n.contains("assault") || n.contains("stg") || n.contains("sturmgewehr")
        || n.contains("突") || n.contains("fg42") || n.contains("fg 42")
        || n.contains("m2 carbine") || n.contains("avt") || n.contains("自动")
        || n.contains("m1918")
    {
        return 0.25;
    }

    // ── Standard rifles (semi-auto / bolt-action) → medium ──
    if n.contains("rifle") || n.contains("garand") || n.contains("m1 ")
        || n.contains("kar") || n.contains("mauser") || n.contains("mosin")
        || n.contains("enfield") || n.contains("springfield") || n.contains("gew")
        || n.contains("步枪") || n.contains("carcano") || n.contains("arisk")
        || n.contains("vz.") || n.contains("mannlicher") || n.contains("svt")
        || n.contains("g43") || n.contains("g 43") || n.contains("mas ")
        || n.contains("lebel") || n.contains("berthier") || n.contains("fucile")
        || n.contains("m38") || n.contains("mas-") || n.contains("type 38")
        || n.contains("有坂") || n.contains("ross") || n.contains("krag")
    {
        return 0.55;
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
    let headshots = stat(stats, "headshots");

    // ── infantry_vehicle: compress toward 0.5 so mixed players sit near the middle ──
    let infantry_vehicle = {
        let raw = veh_kills / total_kills;
        0.5 + (raw - 0.5) * 0.5
    };

    // ── close_long: classify weapons by name into range categories, weighted by kills ──
    let close_long = {
        let total_wep_kills: f64 = weapons.iter().map(|w| w.kills as f64).sum();
        let weighted_sum: f64 = weapons
            .iter()
            .map(|w| w.kills as f64 * weapon_long_range_weight(&w.name))
            .sum();
        if total_wep_kills > 0.0 {
            weighted_sum / total_wep_kills
        } else {
            // Fall back to old method if no weapon data
            let denom = long_range_kills + melee_kills;
            if denom > 0.0 { long_range_kills / denom } else { 0.5 }
        }
    };

    let def_off = {
        let denom = atk_kills + def_kills;
        if denom > 0.0 { atk_kills / denom } else { 0.5 }
    };
    // K/D: 0→reckless(1.0), 2.5→balanced(0.5), 5+→cautious(0.0)
    let cautious_reckless = (1.0 - (kd / 5.0).min(1.0)).max(0.0);

    let assist_norm = (assist_rate / 0.25).min(1.0);
    let spawn_norm = (spawns_pm / 20.0).min(1.0);
    let solo_team = (assist_norm + spawn_norm) / 2.0;

    // ── precision_suppression: pure gun-kill headshot rate, weighted by weapon type ──
    let precision_suppression = {
        // Non-gun kills: vehicles + artillery + grenades + MG emplacements + melee
        let non_gun = veh_kills
            + stat(stats, "artillery_kills")
            + stat(stats, "grenade_kills")
            + stat(stats, "machine_gun_kills")
            + stat(stats, "melee_kills");
        let gun_kills = (total_kills - non_gun).max(1.0);
        let raw_headshot_rate = (headshots / gun_kills).min(1.0);

        // Adjust: rifles headshots → more precision weight; SMGs → less
        // We derive a "precision weapon usage" factor from the weapon list
        let total_wep_kills: f64 = weapons.iter().map(|w| w.kills as f64).sum();
        let precision_adjust = if total_wep_kills > 0.0 {
            // Average weapon range-weight: higher = more rifles/snipers = precision
            let avg_range: f64 = weapons
                .iter()
                .map(|w| w.kills as f64 * weapon_long_range_weight(&w.name))
                .sum::<f64>() / total_wep_kills;
            // Map: avg_range=0.55+ (rifle-heavy) → slight precision bonus (lower = more precision)
            //       avg_range=0.10  (SMG-heavy) → precision penalty (higher = less precision)
            0.8 + avg_range * 0.4
        } else {
            1.0
        };

        let effective_headshot_rate = (raw_headshot_rate * precision_adjust).min(1.0);
        // 0% headshot → 1.0 (suppression), ~40%+ headshot → 0.0 (precision)
        1.0 - (effective_headshot_rate * 2.5).min(1.0)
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
