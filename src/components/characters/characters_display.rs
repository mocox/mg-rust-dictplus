use dioxus::prelude::*;
use crate::models::character::CharacterModel;

#[component]
pub fn DisplayCharacters(chs: Vec<CharacterModel>, level: Signal<u8>) -> Element {

    rsx!{
        p {
            "Displaying characters, Total {chs.len()}"
        }
        div {
            class: "flex flex-wrap gap-2",
            for ch in chs.iter() {
                CharacterItem { character: ch.clone() }
            }
        }
    }
}

#[component]
pub fn CharacterItem(character: CharacterModel) -> Element {
    let sim = character.simplified.unwrap();
    let meaning = character.meaning;

    rsx!{
        span {
            class: "hover:underline",
            title: "{meaning}  ({character.pinyin})",
            "{sim}"
        }
    }
}