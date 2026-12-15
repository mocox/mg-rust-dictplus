use backend::radicals::radicals_apis::get_radicals;
use crate::components::radical::{radical_select::RadicalSelect, radical_table::RadicalTable};
use crate::library::page_title::PageTitle;
use crate::models::radical::Radical;
use dioxus::prelude::*;
use crate::backend;

#[component]
pub fn RadicalView() -> Element {

    let selected_strokes = use_signal(|| 1_i32);
    let radicals = use_server_future(get_radicals)?;

    rsx! {
        div {
            class: "p-3 mt-12",
            PageTitle { title: "Radical Explorer" }
            div {
                class: "p-3",
                RadicalSelect { selected_strokes }
                match &*radicals.read() {
                    None => rsx! { p { "Loading radicals..." } },
                    Some(Err(_)) => rsx! { p { "Unable to load radicals. Please try again later." } },
                    Some(Ok(radicals)) if radicals_for_strokes(radicals, selected_strokes()).next().is_none() => rsx! { p { "No radicals found." } },
                    Some(Ok(radicals)) => rsx! {
                        RadicalTable {
                            radicals: radicals_for_strokes(radicals, selected_strokes()).cloned().collect(),
                        }
                    },
                }
            }
        }
    }
}

fn radicals_for_strokes(radicals: &[Radical], strokes: i32) -> impl Iterator<Item = &Radical> {
    radicals.iter().filter(move |radical| radical.strokes == strokes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_radicals_for_each_selection() {
        let radicals = vec![
            Radical { index: 1, simplified: None, traditional: "一".into(), pinyin: "yi".into(), strokes: 1 },
            Radical { index: 2, simplified: None, traditional: "二".into(), pinyin: "er".into(), strokes: 2 },
        ];

        assert_eq!(radicals_for_strokes(&radicals, 1).map(|r| r.index).collect::<Vec<_>>(), vec![1]);
        assert_eq!(radicals_for_strokes(&radicals, 2).map(|r| r.index).collect::<Vec<_>>(), vec![2]);
        assert_eq!(radicals_for_strokes(&radicals, 17).count(), 0);
    }
}

