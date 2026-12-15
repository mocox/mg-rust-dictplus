use dioxus::prelude::*;

#[component]
pub fn DictionarySearch(
    draft_query: Signal<String>,
    search_term: Signal<String>,
    total_items: usize,
    has_error: bool,
) -> Element {
    rsx! {
        div {
            class: "p-3 mx-auto w-[800px] flex items-center",
            label {
                class: "text-center",
                "Search by Meaning: "
                input {
                    class: "ml-2 text-white border border-white p-2 rounded-lg",
                    value: "{draft_query}",
                    oninput: move |event| {
                        draft_query.set(event.value().clone());
                    }
                }
                button {
                    class: "ml-2 bg-blue-500 text-white px-4 py-2 rounded",
                    onclick: move |_| {
                        search_term.set(draft_query());
                        draft_query.set(String::new());
                    },
                    "Search"
                }
            }
            if !has_error {
                    span {
                        class: "ml-2 right",
                        "Total: {total_items} items"
                    }
                }
        }
    }
}
