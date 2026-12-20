use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Practise a collection in order. Changing the collection starts a new session.
#[component]
pub fn WritingPractice(session: u64, characters: String) -> Element {
    rsx! {
        div {
            p {
                "Characters: {characters.chars().count()}"
            }
            if characters.is_empty() {
                p {
                    "No characters to practice."
                }
            }
            else {
                PracticeSession { session, characters }
            }
        }
    }
}

#[component]
fn PracticeSession(session: u64, characters: String) -> Element {
    let canvas_id = use_hook(|| {
        format!(
            "writing-practice-canvas-{}",
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let target_canvas_id = canvas_id.clone();
    let mut progress = use_signal(String::new);
    let mut status = use_signal(|| "Enter characters and start practice.".to_string());
    let mut ready = use_signal(|| false);
    let mut completed = use_signal(|| false);
    let mut failed = use_signal(|| false);
    let mut can_next = use_signal(|| false);
    let mut eval_handle = use_signal(|| None::<Eval>);
    let mut generation = use_signal(|| 0_u64);

    use_drop(move || {
        if let Some(eval) = *eval_handle.peek() {
            let _ = eval.send("dispose");
        }
    });

    use_effect(use_reactive!(|characters, session| {
        if let Some(previous_eval) = *eval_handle.peek() {
            let _ = previous_eval.send("dispose");
        }

        let current_generation = generation.peek().wrapping_add(1);
        generation.set(current_generation);
        progress.set(String::new());
        status.set("Starting writing practice…".to_string());
        ready.set(false);
        completed.set(false);
        failed.set(false);
        can_next.set(false);

        let eval = document::eval(include_str!("writing_practice.js"));
        if let Err(error) = eval.send(Params {
            canvas_id: target_canvas_id.clone(),
            characters: characters.clone(),
        }) {
            status.set(format!("Could not start writing practice: {error}"));
            return;
        }
        eval_handle.set(Some(eval));

        let mut eval = eval;
        let mut progress = progress;
        let mut status = status;
        let mut ready = ready;
        let mut completed = completed;
        let mut failed = failed;
        let mut can_next = can_next;
        let generation = generation;
        spawn(async move {
            loop {
                let update = match eval.recv::<PracticeUpdate>().await {
                    Ok(update) => update,
                    Err(_) => break,
                };

                if *generation.peek() != current_generation {
                    break;
                }

                progress.set(update.progress);
                status.set(update.status);
                ready.set(update.ready);
                completed.set(update.completed);
                failed.set(update.failed);
                can_next.set(update.can_next);
            }
        });

        let _ = session;
    }));

    let send_action = move |action: &'static str| {
        if let Some(eval) = *eval_handle.peek() {
            let _ = eval.send(action);
        }
    };

    rsx! {
        div {
            class: "border border-yellow-300 rounded p-4 my-4",
            p { "{progress}" }
            p {
                role: "status",
                aria_live: "polite",
                "{status}"
            }
            div {
                id: "{canvas_id}",
                class: "mx-auto my-4 border border-gray-500",
                style: "width: 250px; height: 250px; touch-action: none;",
            }
            div { class: "flex justify-center flex-wrap gap-2",
                button {
                    class: "border rounded p-2",
                    disabled: !ready() || completed(),
                    onclick: move |_| send_action("hint"),
                    "Stroke hint"
                }
                button {
                    class: "border rounded p-2",
                    disabled: !ready(),
                    onclick: move |_| send_action("play"),
                    "Play character"
                }
                button {
                    class: "border rounded p-2",
                    disabled: !ready() && !failed(),
                    onclick: move |_| send_action("retry"),
                    "Try again"
                }
                button {
                    class: "border rounded p-2",
                    disabled: !can_next(),
                    onclick: move |_| send_action("next"),
                    "Next character"
                }
            }
        }
    }
}

#[derive(Serialize)]
struct Params {
    canvas_id: String,
    characters: String,
}

#[derive(Deserialize)]
struct PracticeUpdate {
    progress: String,
    status: String,
    ready: bool,
    completed: bool,
    failed: bool,
    can_next: bool,
}
