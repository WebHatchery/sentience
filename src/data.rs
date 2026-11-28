//! Embedded campaign data and asset manifests.

use macroquad_toolkit::assets::TextureConfig;
use macroquad_toolkit::data_loader::load_embedded_json_labeled;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

const GAME_CONFIG_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/game_config.json");
const LEVELS_JSON: &str = macroquad_toolkit::include_json_str!("../assets/data/levels.json");
const TEXTURE_MANIFEST_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/texture_manifest.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub game_name: String,
    pub display_name: String,
    pub save_slot: String,
    pub version: String,
    pub player_speed: f32,
    pub crouch_speed: f32,
    pub jump_velocity: f32,
    pub gravity: f32,
    pub air_control: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChoiceDef {
    pub action: String,
    pub environment: String,
    pub enemy: String,
    pub result: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelDef {
    pub id: String,
    pub sector: String,
    pub title: String,
    pub puzzle: String,
    pub mechanic: String,
    pub tool: String,
    pub signal: String,
    pub savior: ChoiceDef,
    pub villain: ChoiceDef,
}

#[derive(Debug, Clone)]
pub struct GameData {
    pub config: GameConfig,
    pub levels: Vec<LevelDef>,
    pub texture_manifest: Vec<TextureConfig>,
}

impl GameData {
    pub fn load() -> Result<Self, String> {
        let config = load_embedded_json_labeled("game_config", GAME_CONFIG_JSON)?;
        let levels = load_embedded_json_labeled("levels", LEVELS_JSON)?;
        let texture_manifest =
            load_embedded_json_labeled("texture_manifest", TEXTURE_MANIFEST_JSON)?;

        let data = Self {
            config,
            levels,
            texture_manifest,
        };
        data.validate_catalogue_links()?;
        Ok(data)
    }

    fn validate_catalogue_links(&self) -> Result<(), String> {
        let mut texture_keys = HashSet::new();
        for (index, texture) in self.texture_manifest.iter().enumerate() {
            if texture.key.trim().is_empty() || !texture_keys.insert(texture.key.as_str()) {
                return Err(format!("assets/data/texture_manifest.json[{index}].key: empty or duplicate texture key {:?}", texture.key));
            }
        }

        let mut level_ids = HashSet::new();
        for (index, level) in self.levels.iter().enumerate() {
            if level.id.trim().is_empty() || !level_ids.insert(level.id.as_str()) {
                return Err(format!(
                    "assets/data/levels.json[{index}].id: empty or duplicate level ID {:?}",
                    level.id
                ));
            }
            let key = format!("map_{}", level.id);
            if !texture_keys.contains(key.as_str()) {
                return Err(format!("assets/data/levels.json[{index}].id: map texture {key:?} is missing from assets/data/texture_manifest.json"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
