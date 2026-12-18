use dioxus::prelude::*;

#[component]
pub fn LevelSelect(mut selected_level: Signal<u8>) -> Element {
    rsx!{
        label {
                "Level"
                select {
                    class: "ml-3 text-black",
                    value: selected_level().to_string(),
                    onchange: move |event| {
                        if let Ok(level) = event.value().parse::<u8>() {
                            selected_level.set(level);
                        }
                    },
                    for level in 1..=7 {
                        option {
                            selected: level == selected_level(),
                            value: "{level}", "{level}",
                        }
                    }
                }
            }
    }
}