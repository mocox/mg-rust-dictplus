use dioxus::prelude::*;

use crate::backend::dictionary::dictionary_apis::get_dict_items;
use crate::components::dictionary::{
    dictionary_search::DictionarySearch,
    dictionary_status::DictionaryStatus,
    dictionary_table::DictionaryTable,
};

use crate::library::page_title::PageTitle;
use crate::models::dictionary_model::DictionaryModel;

#[component]
pub fn DictionaryView() -> Element {
    let draft_query = use_signal(String::new);
    let search_term = use_signal(String::new);
    let mut cached_items = use_signal(Vec::<DictionaryModel>::new);

    let results = use_resource(move || {
        let term = search_term();

        async move {
            if term.trim().is_empty() {
                Ok(Vec::<DictionaryModel>::new())
            } else {
                get_dict_items(term).await
            }
        }
    });

    use_effect(move || {
        if let Some(Ok(items)) = &*results.read() {
            cached_items.set(items.clone());
        }
    });

    let is_loading = results.read().is_none();
    let has_error = matches!(&*results.read(), Some(Err(_)));
    let is_empty = cached_items.read().is_empty();
    let total_items = cached_items.read().len();

    rsx! {
        div {
            div {
                class: "p-3 text-center",
                PageTitle { title:"Dictionary View" }
                p { "Search Chinese entries by meaning." }
            }

            DictionarySearch {
                draft_query,
                search_term,
                total_items,
                has_error,
            }

            if is_empty || has_error {
                DictionaryStatus {
                    has_error,
                    is_empty,
                    is_loading,
                }
            } else {
                DictionaryTable {
                    items: cached_items.read().clone(),
                }
            }
        }
    }
}