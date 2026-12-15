use dioxus::prelude::*;

use crate::models::radical::Radical;

#[component]
pub fn RadicalTable(radicals: Vec<Radical>) -> Element {
    rsx! {
        table {
            class: "table-fixed mx-auto border-collapse border border-white w-[500px]",
            thead {
                tr {
                    class: "bg-white text-black",
                    th { class: "border border-gray-300 p-3 text-left", span { "Traditional" } }
                    th { class: "border border-gray-300 p-3 text-left", span { "Simplified" } }
                    th { class: "border border-gray-300 p-3 text-left", span { "Pinyin" } }
                    th { class: "border border-gray-300 p-3 text-left", span { "Strokes" } }
                }
            }
            tbody {
                for radical in radicals {
                    tr {
                        key: "{radical.index}",
                        td { class: "p-3", "{radical.traditional}" }
                        td { class: "p-3", "{radical.simplified.as_deref().unwrap_or(\"\")}" }
                        td { class: "p-3", "{radical.pinyin}" }
                        td { class: "p-3", "{radical.strokes}" }
                    }
                }
            }
        }
    }
}