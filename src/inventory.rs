use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item { pub id: String, pub name: String, pub description: String }
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct Inventory { pub items: Vec<Item> }
impl Inventory { pub fn add(&mut self, item: Item) { self.items.push(item); } pub fn remove(&mut self, id: &str) -> Option<Item> { self.items.iter().position(|x| x.id == id).map(|i| self.items.remove(i)) } }
