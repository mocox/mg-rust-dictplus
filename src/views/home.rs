use dioxus::prelude::*;
use crate::library::page_title::PageTitle;

#[component]
pub fn Home() -> Element {

    let headerImg = asset!("/assets/images/header.svg");

    rsx! {
        div {
            class: "mt-12 p-3",
            PageTitle {
                title: "Home!!"
            }
            img {
                class: "mx-auto w-96 h-24",
                src: "{headerImg}"
            }
            p{
                class: "text-center",
                "Mo!! Dioxus is a Rust framework for building high-performance web, desktop and mobile applications."
            }
        }
    }
}