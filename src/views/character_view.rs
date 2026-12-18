use dioxus::prelude::*;
use crate::backend::characters::characters_apis::get_char_items;
use crate::components::characters::characters_display::DisplayCharacters;
use crate::library::page_title::PageTitle;

#[component]
pub fn CharacterView() -> Element {
    let level = use_signal(|| 1);
    let results = use_server_future(move || get_char_items(level()))?;
    
    rsx! {
        PageTitle {
            title: "Character View"
        }

        match &*results.read() {
                    None => rsx! { p { "Loading characters..." } },
                    Some(Err(_)) => rsx! { p { "Unable to load characters. Please try again later." } },
                    Some(Ok(results)) => rsx! {
                            DisplayCharacters {
                            chs: results.clone(),
                            level: level
                        }
                    },
                }
    }
}