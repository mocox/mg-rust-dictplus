use dioxus::prelude::*;
use crate::backend::characters::characters_apis::get_char_items;
use crate::components::characters::characters_display::DisplayCharacters;
use crate::components::characters::level_select::LevelSelect;
use crate::library::page_title::PageTitle;

#[component]
pub fn CharacterView() -> Element {
    let selected_level = use_signal(|| 1_u8);
    let results = use_server_future(move || get_char_items(selected_level()))?;
    
    rsx! {
        PageTitle {
            title: "Character View"
        }
        div {
            class: "p-4",
            LevelSelect {
                selected_level
            }

            match &*results.read() {
                        None => rsx! { p { "Loading characters..." } },
                        Some(Err(_)) => rsx! { p { "Unable to load characters. Please try again later." } },
                        Some(Ok(results)) => rsx! {
                                DisplayCharacters {
                                chs: results.clone(),
                                level: selected_level
                            }
                        },
                    }
        }
    }
}