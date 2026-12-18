use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Practise a collection in order. Changing the collection starts a new session.
#[component]
pub fn WritingPractice(characters: Vec<char>) -> Element {
    let key: String = characters.iter().collect();
    rsx! { PracticeSession { key: "{key}", characters } }
}

#[component]
fn PracticeSession(characters: Vec<char>) -> Element {
    let id = use_hook(|| format!("writing-practice-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let target_id = id.clone();
    use_effect(move || {
        let eval = document::eval(include_str!("writing_practice.js"));
        let _ = eval.send((target_id.clone(), characters.clone()));
    });

    rsx! {
        div
        {
            class: "border border-yellow-300 rounded p-4",
            id: "{id}", class: "my-4", "Loading writing practice…"
        }
    }
}