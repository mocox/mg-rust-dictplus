use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Practise a collection in order. Changing the collection starts a new session.
#[component]
pub fn WritingPractice(characters: String) -> Element {
    let chars = characters.clone();

    rsx! {
        div {
            p {
                "characters: {characters.clone().len()}"
            }
            PracticeSession { characters: chars }
        }
    }
}

#[component]
fn PracticeSession(characters: String) -> Element {
    let id = use_hook(|| format!("writing-practice-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let target_id = id.clone();

    use_effect(move || {
        let source = format!(
            "const id = {};\nconst characterText = {};\n{}",
            serde_json::to_string(&target_id).expect("Failed to serialize writing practice ID"),
            serde_json::to_string(&characters)
                .expect("Failed to serialize writing practice characters"),
            include_str!("writing_practice.js"),
        );
        spawn(async move {
            if let Err(error) = document::eval(&source).await {
                eprintln!("Writing practice JavaScript failed: {error}");
            }
        });
    });

    rsx! {
        div
        {
            class: "border border-yellow-300 rounded p-4 my-4",
            id: "{id}",
            "Loading writing practice… ",
        }
    }
}
