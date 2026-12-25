use serde::{Deserialize, Serialize};
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
pub struct RouteFlags { pub mercy_actions: u32, pub hostile_actions: u32, pub events: Vec<String> }
impl RouteFlags { pub fn record_event(&mut self, id: impl Into<String>) { let id = id.into(); if !self.events.contains(&id) { self.events.push(id); } } }
