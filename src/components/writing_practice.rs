use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Practise a collection in order. Changing the collection starts a new session.
#[component]
pub fn WritingPractice(session: u64, characters: String) -> Element {

    rsx! {
        div {
            p {
                "characters: {characters.clone().len()}"
            }
            PracticeSession { session: session, characters: characters }
        }
    }
}

#[component]
fn PracticeSession(session: u64, characters: String) -> Element {

    let id = use_hook(|| format!("writing-practice-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let target_id = id.clone();

    use_effect(use_reactive!(|characters, session| {
        let p = Params {
            id: target_id.clone(),
            characters: characters.clone(),
        };
        let eval = document::eval(include_str!("writing_practice.js"));
        let _ = eval.send(p);

        document::eval(&format!(
            r#"console.log("writing practice effect called for session {session}");"#
        ));
    }));

    rsx! {
        div
        {
            class: "border border-yellow-300 rounded p-4 my-4",
            id: "{id}",
            "Loading writing practice… ",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Params{
    pub id: String,
    pub characters: String,
}