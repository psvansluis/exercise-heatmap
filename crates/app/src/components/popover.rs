use leptos::ev::keydown;
use leptos::prelude::*;

/// A small anchored panel that opens from a trigger button and closes on
/// outside clicks (via an invisible full-screen backdrop) and Escape. The
/// panel drops below the trigger, so it needs an ancestor with room beneath
/// it. Open state is owned by the parent, so callers can open it
/// programmatically, e.g. when the feature it tunes is enabled.
#[component]
pub fn Popover(
    /// Whether the panel is shown. The trigger toggles it; the parent may
    /// also set it directly.
    open: RwSignal<bool>,
    /// The trigger button's content. The button itself, its click behavior,
    /// and its `aria-expanded` state are owned by this component.
    trigger: ChildrenFn,
    /// Body of the panel.
    children: ChildrenFn,
    /// Disables the trigger button, keeping its space, so callers can make
    /// a popover's size independent of its feature being available.
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Accessible name of the trigger button; needed when the trigger
    /// content is only a glyph, like a bare caret.
    #[prop(optional, into)]
    trigger_label: String,
    /// Accessible name of the panel.
    #[prop(optional, into)]
    panel_label: String,
) -> impl IntoView {
    // Escape closes the popover from anywhere, open or not. The listener
    // handle is deliberately leaked: dropping it would remove the listener,
    // and the scoped-closure alternative cannot cross Leptos's `Send`
    // cleanup bounds. One cheap keydown listener per popover instance.
    {
        std::mem::forget(window_event_listener(keydown, move |event| {
            if event.key() == "Escape" {
                open.set(false);
            }
        }));
    }

    // Slot content is rendered once; anything reactive inside it stays live
    // in the reactive graph, so a static view is sufficient here. The panel
    // stays mounted and toggles via `hidden`, so its state (e.g. slider
    // positions) survives close/reopen.
    let trigger_view = trigger();
    let panel_view = children();

    view! {
        <div class="popover">
            <button
                type="button"
                class="popover-trigger"
                aria-haspopup="true"
                aria-expanded=move || open.get().to_string()
                aria-label=trigger_label.clone()
                disabled=move || disabled.get()
                on:click=move |_| open.update(|open| *open = !*open)
            >
                {trigger_view}
            </button>
            <div
                class="popover-backdrop"
                hidden=move || !open.get()
                on:click=move |_| open.set(false)
            ></div>
            <div
                class="popover-panel"
                role="group"
                aria-label=panel_label
                hidden=move || !open.get()
            >
                {panel_view}
            </div>
        </div>
    }
}
