use leptos::prelude::*;
use leptos_router::components::A;

/// 404 Not Found Page — styled as a stamped field log entry.
#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <main class="page-shell not-found-page">
            <article class="not-found-card" aria-labelledby="not-found-title">
                <div class="not-found-header">
                    <h1 id="not-found-title">"You've wandered off-grid"</h1>
                    <span class="not-found-stamp" aria-label="Error 404, uncharted">
                        "404 · UNCHARTED"
                    </span>
                </div>
                <p class="not-found-copy">
                    "Even the best hikers miss a switchback. No GPS track exists for this page—your saved routes are safely back at camp."
                </p>
                <div class="not-found-footer">
                    <A href=format!("{}/", crate::router_base()) attr:class="not-found-action">
                        <i class="iconoir-compass" aria-hidden="true" />
                        <span>"Retrace steps to map"</span>
                    </A>
                </div>
            </article>
        </main>
    }
}
