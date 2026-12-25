use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContentCatalog { pub rooms: Vec<RoomEntry>, pub items: Vec<ItemEntry> }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RoomEntry { pub id: String, pub title: String }
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ItemEntry { pub id: String, pub name: String, pub description: String }
