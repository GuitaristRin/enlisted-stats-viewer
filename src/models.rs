use serde::{Deserialize, Serialize};

// ── API response from /api/player/{name} ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerApiResponse {
    pub player: String,
    pub matches: Vec<MatchEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchEntry {
    pub mission_name: String,
    pub mode: String,
    pub start_timestamp: i64,
    pub session_id: String,
    pub name: String,
    pub team: i32,
    pub is_ai: i32,
    pub kills: i32,
    pub vehicle_kills: i32,
    pub self_kills: i32,
    pub headshots: i32,
    pub victims_human: i32,
    pub victims_bot_player: i32,
    pub deaths: i32,
    pub lives: i32,
    pub best_life_kills: i32,
    pub captures_credited: i32,
    pub stats: MatchStats,
    pub disconnected: i32,
    pub won: i32,
    pub party: Option<serde_json::Value>,
    pub faction: Option<String>,
    pub shots_fired: Option<i32>,
    pub classes: Option<String>,
    pub damage_taken: Option<i32>,
    pub times_wounded: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchStats {
    pub battle_score: Option<i32>,
    pub battle_time: Option<i32>,
    pub kills: Option<i32>,
    pub deaths: Option<i32>,
    pub headshots: Option<i32>,
    pub assists: Option<i32>,
    pub rifle_kills: Option<i32>,
    pub melee_kills: Option<i32>,
    pub artillery_kills: Option<i32>,
    pub grenade_kills: Option<i32>,
    pub launcher_kills: Option<i32>,
    pub vehicle_tnt_kills: Option<i32>,
    pub tank_kills: Option<i32>,
    pub apc_kills: Option<i32>,
    pub fortification_built: Option<i32>,
    pub fortification_destoyed: Option<i32>,
    pub engineer_rally_point_usage: Option<i32>,
    pub engineer_building_usage: Option<i32>,
    pub friendly_fire_squad_spawns: Option<i32>,
    pub squad_deaths: Option<i32>,
    pub infantry_squad_wipeout: Option<i32>,
    pub points_captured: Option<i32>,
    pub kills_by_player: Option<i32>,
    pub kills_while_attacking_point: Option<i32>,
    pub kills_while_defending_point: Option<i32>,
    pub kills_using_tank: Option<i32>,
    pub kills_by_rifle_kind: Option<i32>,
    pub kills_by_radioman_kind: Option<i32>,
    pub kills_by_anti_tank_kind: Option<i32>,
    pub kills_by_sniper_kind: Option<i32>,
    pub kills_by_engineer_kind: Option<i32>,
    pub kills_by_assault_kind: Option<i32>,
    pub kills_by_tanker_kind: Option<i32>,
    pub best_killstreak_rifle: Option<i32>,
    pub best_killstreak_artillery: Option<i32>,
    pub best_killstreak_melee: Option<i32>,
    pub best_killstreak_grenade: Option<i32>,
    pub best_possessed_infantry_killstreak: Option<i32>,
    pub best_possessed_infantry_killstreak_10: Option<i32>,
    pub long_range_kills: Option<i32>,
}

// ── Parsed HTML data ──

#[derive(Debug, Clone, Serialize)]
pub struct WeaponEntry {
    pub rank: i32,
    pub name: String,
    pub kills: i32,
    pub matches_played: i32,
    pub kills_per_match: f64,
    pub best_match: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct VehicleEntry {
    pub name: String,
    pub kills: i32,
    pub cannon_kills: i32,
    pub mg_kills: i32,
    pub bomb_kills: i32,
    pub rocket_kills: i32,
    pub sorties: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatEntry {
    pub key: String,
    pub matches_with: i32,
    pub total: i64,
    pub best_match: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayerOverview {
    pub name: String,
    pub platform: String,
    pub elo: i32,
    pub elo_tier: String,
    pub peak_elo: i32,
    pub matches: i32,
    pub kills: i32,
    pub kd: f64,
    pub kills_per_min: f64,
    pub score_per_min: f64,
    pub wins: i32,
    pub losses: i32,
    pub desertions: i32,
    pub vehicle_kills: i32,
    pub infantry_kills: i32,
    pub squad_deaths: i32,
}

// ── Final output ──

#[derive(Debug, Clone, Serialize)]
pub struct FullOutput {
    pub player: String,
    pub overview: Option<PlayerOverview>,
    pub matches: Option<Vec<MatchEntry>>,
    pub weapons: Option<Vec<WeaponEntry>>,
    pub vehicles: Option<Vec<VehicleEntry>>,
    pub stats: Option<Vec<StatEntry>>,
}