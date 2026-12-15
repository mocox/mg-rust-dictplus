use dioxus::prelude::*;

#[component]
pub fn RadicalSelect(mut selected_strokes: Signal<i32>) -> Element {
    rsx! {
        div {
            class: "text-center mb-2",
            label {
                "Radicals Strokes"
                select {
                    class: "ml-3 text-black",
                    value: "{selected_strokes}",
                    onchange: move |event| {
                        if let Ok(strokes) = event.value().parse::<i32>() {
                            selected_strokes.set(strokes);
                        }
                    },
                    for strokes in 1..=17 {
                        option { value: "{strokes}", "{strokes}" }
                    }
                }
            }
        }
    }
}