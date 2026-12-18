use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterModel {
    pub simplified: Option<String>,
    pub traditional: String,
    pub pinyin: String,
    pub meaning: String,
    pub level: i32,
}