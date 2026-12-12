// Native <dialog> confirmation for clearing stored data, dressed as a
// field-desk memo. Confirming also resets the panel's file ledger, which
// describes the data being cleared.

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlDialogElement;

use super::FileRow;

#[component]
pub(super) fn ClearDialog(
    on_clear: Callback<()>,
    /// The panel's selected-file ledger, emptied on confirm.
    files: RwSignal<Vec<FileRow>>,
    /// Activities added by the last import, reset on confirm.
    imported: RwSignal<usize>,
) -> impl IntoView {
    view! {
        <dialog id="clear-dialog" class="clear-dialog" aria-labelledby="clear-dialog-title">
            <h3 id="clear-dialog-title">"Clear stored data?"</h3>
            <p>
                "All locally stored activities and their tracks will be deleted. This cannot be undone."
            </p>
            <div class="dialog-actions">
                <button type="button" class="dialog-cancel" on:click=|_| close_clear_dialog()>
                    "Cancel"
                </button>
                <button
                    type="button"
                    class="dialog-confirm"
                    on:click=move |_| {
                        on_clear.run(());
                        files.set(Vec::new());
                        imported.set(0);
                        close_clear_dialog();
                    }
                >
                    "Clear data"
                </button>
            </div>
        </dialog>
    }
}

pub(super) fn open_clear_dialog() {
    if let Some(dialog) = clear_dialog_element() {
        let _ = dialog.show_modal();
    }
}

fn close_clear_dialog() {
    if let Some(dialog) = clear_dialog_element() {
        dialog.close();
    }
}

fn clear_dialog_element() -> Option<HtmlDialogElement> {
    document()
        .get_element_by_id("clear-dialog")?
        .dyn_into::<HtmlDialogElement>()
        .ok()
}
