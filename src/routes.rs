

use dioxus::prelude::*;
pub use crate::components::layout::main_layout::MainLayout;
pub use crate::views::{
    home::Home, 
    radical_view::RadicalView, 
    dictionary_view::DictionaryView, 
    writing_view::WritingView,
    character_view::CharacterView,
};

#[derive(Routable, Clone, PartialEq)]
pub(crate) enum Route {
    #[layout(MainLayout)]
    #[route("/")]
    Home,

    #[route("/radicals")]
    RadicalView,

    #[route("/dictionary")]
    DictionaryView,

    #[route("/writing")]
    WritingView,
    
    #[route("/characters")]
    CharacterView,
}

#[cfg(test)]
mod tests {
    use super::Route;

    #[test]
    fn routes_match_their_paths() {
        assert!(matches!("/".parse::<Route>(), Ok(Route::Home)));
        assert!(matches!("/radicals".parse::<Route>(), Ok(Route::RadicalView)));
        assert!(matches!("/dictionary".parse::<Route>(), Ok(Route::DictionaryView)));
        assert!(matches!("/writing".parse::<Route>(), Ok(Route::WritingView)));
        assert!("/unknown".parse::<Route>().is_err());
    }
}