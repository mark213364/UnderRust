use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings { pub target_fps: u32, pub screen_shake: bool }
impl Default for Settings { fn default() -> Self { Self { target_fps: 60, screen_shake: true } } }
