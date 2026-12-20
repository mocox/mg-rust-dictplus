use dioxus::prelude::*;
use chrono::Utc;

use crate::components::writing_practice::WritingPractice;
use crate::library::page_title::PageTitle;

#[component]
pub fn WritingView() -> Element {
    let mut input = use_signal(String::new);
    let mut characters = use_signal(Vec::<char>::new);
    let mut session = use_signal(|| 0_u64);

    rsx! {
        div { class: "p-3 text-center",
            PageTitle { title: "Writing practice" }
            p { "Enter characters to practise, then draw them in stroke order." }
            textarea {
                class: "border border-gray-400 p-2 m-3",
                aria_label: "Characters to practise",
                value: "{input}",
                oninput: move |event| input.set(event.value()),
            }
            div {
                button {
                    class: "border rounded p-2",
                    onclick: move |_| {
                        characters.set(input().chars().filter(|c| !c.is_whitespace()).collect());
                        session.set(session() + 1);
                    },
                    "Start practice"
                }
            }
            div {
                "Sessions {session().to_string()}"
            }
            div {
                "Characters: {characters().iter().collect::<String>()} - {Utc::now().to_string()}"
            }
            WritingPractice {
                session: session(),
                characters: characters().iter().collect::<String>(),
            }
        }
    }
}