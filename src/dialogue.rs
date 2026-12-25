use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DialogueLine { pub speaker: String, pub text: String }
pub fn demo_dialogue() -> Vec<DialogueLine> {
    vec![DialogueLine { speaker: "Guide".into(), text: "A quiet place waits beyond the gate.".into() }]
}
