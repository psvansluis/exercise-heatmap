use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};

mod components;
pub mod colors;
pub mod filter;
pub mod format;
mod pages;
pub(crate) mod selection;
pub(crate) mod utils;

use crate::pages::home::Home;
use crate::pages::not_found::NotFound;

// Read the router base path from Trunk's injected `<base href="...">` tag,
// keeping `Trunk.toml`'s `public_url` as the single source of truth.
pub(crate) fn router_base() -> &'static str {
    static BASE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BASE.get_or_init(|| {
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|doc| doc.query_selector("base[href]").ok().flatten())
            .and_then(|el| el.get_attribute("href"))
            .map(|href| href.trim_end_matches('/').to_owned())
            .unwrap_or_default()
    })
    .as_str()
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme="light" />
        <Title text="Exercise heatmap" />
        <Meta charset="UTF-8" />
        <Meta name="viewport" content="width=device-width, initial-scale=1.0" />

        <Router base=router_base()>
            <Routes fallback=NotFound>
                <Route path=path!("/") view=Home />
            </Routes>
        </Router>
    }
}
