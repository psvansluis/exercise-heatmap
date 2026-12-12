// One ledger row per selected file: kind icon, filename overlaid on its
// progress bar, and a done/error marker on the right.

use leptos::prelude::*;

use super::icons::{alert_icon, check_icon, file_type_icon};
use super::FileRow;

#[component]
pub(super) fn FileRowView(row: FileRow) -> impl IntoView {
    let error = row.error;
    let percent = move || {
        let (done, total) = row.progress.get();
        if total == 0 {
            0
        } else {
            done * 100 / total
        }
    };
    view! {
        <li class="file-row" class:error=move || error.get().is_some() title=move || error.get()>
            <span class="file-kind">{file_type_icon(row.kind)}</span>
            <div
                class="file-progress"
                role="progressbar"
                aria-label=row.name.clone()
                aria-valuemin=0
                aria-valuemax=100
                aria-valuenow=percent
            >
                <div class="file-fill" style:width=move || format!("{}%", percent())></div>
                <span class="file-name">{row.name.clone()}</span>
            </div>
            {move || -> AnyView {
                match error.get() {
                    Some(_) => {
                        view! { <span class="file-count error">{alert_icon()}</span> }.into_any()
                    }
                    None => {
                        let (done, total) = row.progress.get();
                        if total > 0 && done >= total {
                            view! { <span class="file-count">{check_icon()}</span> }.into_any()
                        } else if total > 0 {
                            view! {
                                <span class="file-count">{format!("{done}/{total}")}</span>
                            }
                            .into_any()
                        } else {
                            view! { <span class="file-count"></span> }.into_any()
                        }
                    }
                }
            }}
        </li>
    }
}
