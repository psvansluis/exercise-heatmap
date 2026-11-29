use leptos::{
    IntoView,
    attr::global::{ClassAttribute, GlobalAttributes},
    callback::{Callable, Callback},
    component,
    control_flow::Show,
    prelude::{CollectView, CustomAttribute, ElementChild, OnAttribute, Set, Update},
    reactive::{
        signal::RwSignal,
        traits::{Get, GetUntracked},
        wrappers::read::Signal,
    },
    view,
};

#[component]
pub fn MultiSelect<T>(
    placeholder: &'static str,
    options: Vec<(T, String)>,
    selected: Signal<Vec<T>>,
    on_toggle: Callback<(T, bool)>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let open = RwSignal::new(false);
    let display_options = options.clone();

    let display = move || {
        if selected.get().is_empty() {
            placeholder.to_string()
        } else {
            selected
                .get()
                .iter()
                .filter_map(|value| {
                    options
                        .iter()
                        .find(|(option, _)| option == value)
                        .map(|(_, label)| label.as_str())
                })
                .collect::<Vec<&str>>()
                .join(", ")
        }
    };

    view! {
        <div class="multi-select">
            <button
                type="button"
                class="multi-select-trigger"
                attr:aria-expanded=move || open.get()
                on:click=move |_| open.update(|open| *open = !*open)
            >
                <span class="multi-select-value" class:placeholder=move || selected.get().is_empty()>
                    {display}
                </span>
                <span class="caret" />
            </button>
            <Show when= {move || open.get()} >
                <div class="multi-select-backdrop" on:click=move |_| open.set(false) />
                <ul class="multi-select-menu" role="listbox">
                    {display_options.iter().map(|(value, label)| {
                        let selected_value = value.clone();
                        let is_selected =
                            Signal::derive(move || selected.get().contains(&selected_value));
                        view! {
                            <MultiSelectOption
                                value=value.clone()
                                label=label.clone()
                                selected=is_selected
                                on_toggle=on_toggle
                            />
                        }
                    }).collect_view()}
                </ul>
            </Show>
        </div>
    }
}

#[component]
fn MultiSelectOption<T>(
    value: T,
    label: String,
    selected: Signal<bool>,
    on_toggle: Callback<(T, bool)>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let on_click = move |_| {
        let now_included = !selected.get_untracked();
        on_toggle.run((value.clone(), now_included));
    };
    view! {
        <li
            role="option"
            class="multi-select-option"
            class:selected=selected
            attr:aria-selected=move || selected.get()
            on:click=on_click
        >
            <span class="multi-select-checkbox" aria-hidden="true">
                <span class="multi-select-checkmark" />
            </span>
            <span class="multi-select-option-label">{label}</span>
        </li>
    }
}
