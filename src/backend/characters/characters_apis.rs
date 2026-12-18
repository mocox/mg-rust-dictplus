use dioxus::prelude::*;
use crate::models::character::CharacterModel;


fn db_error(error: impl std::fmt::Display) -> ServerFnError {
    eprintln!("Failed to load dictionary items: {error}");
    ServerFnError::ServerError {
        message: "Failed to load character items from the database".to_string(),
        code: 500,
        details: None,
    }
}

#[get("/api/characters/:criteria")]
pub async fn get_char_items(criteria: u8) -> dioxus::Result<Vec<CharacterModel>, ServerFnError> {
    crate::backend::characters::characters_db::get_entries(criteria).map_err(db_error)
}