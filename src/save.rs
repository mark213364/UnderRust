use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveData { pub player_x: f32, pub player_y: f32, pub room_id: String }
impl Default for SaveData { fn default() -> Self { Self { player_x: 0.0, player_y: 0.0, room_id: "starting_room".into() } } }
pub fn save_json(path: impl AsRef<Path>, data: &SaveData) -> Result<(), String> {
    let text = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    if let Some(parent) = path.as_ref().parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    fs::write(path, text).map_err(|e| e.to_string())
}
pub fn load_json(path: impl AsRef<Path>) -> Result<SaveData, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}
