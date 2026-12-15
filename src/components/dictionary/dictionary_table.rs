use dioxus::prelude::*;

use crate::models::dictionary_model::DictionaryModel;

const TABLE_HEADER_CELL: &str = "border border-black p-3 text-left";
const TABLE_CELL: &str = "border border-gray-300 p-3";

#[component]
pub fn DictionaryTable(items: Vec<DictionaryModel>) -> Element {
    rsx! {
        div {
            table {
                class: "table-fixed mx-auto border-collapse border border-white w-[800px] mb-14",
                thead {
                    tr {
                        class: "bg-zinc-300 text-black",
                        th { class: "{TABLE_HEADER_CELL} w-16", "Index" }
                        th { class: "{TABLE_HEADER_CELL} w-24", "Simplified" }
                        th { class: "{TABLE_HEADER_CELL} w-28", "Traditional" }
                        th { class: "{TABLE_HEADER_CELL} w-48", "Pinyin" }
                        th { class: "{TABLE_HEADER_CELL} w-[200px]", "Meaning" }
                        th { class: "{TABLE_HEADER_CELL} w-24", "Strokes" }
                    }
                }
                tbody {
                    class: "inline-block overflow-y-scroll w-[800px] h-[500px] mb-1",
                    for item in items {
                        DictionaryTableRow {
                            item
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DictionaryTableRow(item: DictionaryModel) -> Element {
    rsx! {
        tr {
            td { class: "{TABLE_CELL} w-16", "{item.id}" }
            td { class: "{TABLE_CELL} w-24", "{item.simplified.as_deref().unwrap_or(\"\")}" }
            td { class: "{TABLE_CELL} w-30 wrap-anywhere", "{item.traditional}" }
            td { class: "{TABLE_CELL} w-50", "{item.true_pinyin}" }
            td { class: "{TABLE_CELL} w-[210px] wrap-anywhere", "{item.meaning}" }
            td { class: "{TABLE_CELL} w-24 text-center", "{item.strokes}" }
        }
    }
}