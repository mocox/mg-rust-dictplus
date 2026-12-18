use rusqlite::{Error, Row};
use crate::backend::data_connection;
use crate::models::character::CharacterModel;

pub fn get_entries(criteria: u8) -> Result<Vec<CharacterModel>, Box<dyn std::error::Error>> {
    let conn = data_connection::connect_to_db()?;

    let mut stmt = conn.prepare("SELECT Simplified, Traditional, Pinyin, Meaning, Level FROM HSK3 WHERE Level = ?")?;
    let dict_iter = stmt.query_map([criteria], |row| build_dict_from_row(row))?;

    dict_iter
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}

fn build_dict_from_row(row: &Row) -> Result<CharacterModel, Error> {
    Ok(CharacterModel {
        simplified: row.get(0)?,
        traditional: row.get(1)?,
        pinyin: row.get(2)?,
        meaning: row.get(3)?,
        level: row.get(4)?,
    })
}