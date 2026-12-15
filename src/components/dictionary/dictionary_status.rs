use dioxus::prelude::*;

#[component]
pub fn DictionaryStatus(
    has_error: bool,
    is_empty: bool,
    is_loading: bool,
) -> Element {
    rsx! {
        if has_error {
            p {
                class: "text-center",
                "Unable to load dictionary items. Please try again later." }
        } else if is_empty && is_loading {
            p {
                class: "text-center",
                "Loading dictionary items..." }
        } else if is_empty {
            p {
                class: "text-center",
                "No dictionary items found."
            }
        }
    }
}