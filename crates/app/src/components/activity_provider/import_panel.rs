use exercise_domain::ActivityEntry;
use exercise_import::{
    ImportEntryOutcome, ImportEvent, ParseOptions, ZipImportStream, parse_activity_file,
};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Event, File, HtmlDialogElement, HtmlInputElement};

use crate::utils::sleep_ms;

const MAX_UPLOAD_BYTES: u64 = 256 * 1024 * 1024;

/// The file formats the importer accepts, shown as format stamps.
#[derive(Clone, Copy, PartialEq)]
enum FileKind {
    Gpx,
    Fit,
    Zip,
}

fn file_kind(name: &str) -> FileKind {
    let lower = name.to_lowercase();
    if lower.ends_with(".zip") {
        FileKind::Zip
    } else if lower.ends_with(".fit") || lower.ends_with(".fit.gz") {
        FileKind::Fit
    } else {
        FileKind::Gpx
    }
}

/// One selected file and its import progress.
#[derive(Clone)]
struct FileRow {
    id: usize,
    name: String,
    kind: FileKind,
    /// Activities parsed so far and the expected total; the total is only
    /// known once a ZIP stream reports it.
    progress: RwSignal<(usize, usize)>,
    error: RwSignal<Option<String>>,
}

#[derive(Clone)]
struct ImportUi {
    is_importing: RwSignal<bool>,
    files: RwSignal<Vec<FileRow>>,
    imported: RwSignal<usize>,
    next_id: RwSignal<usize>,
    on_activity: Callback<ActivityEntry>,
}

#[component]
pub fn ImportPanel(
    on_activity: Callback<ActivityEntry>,
    on_clear: Callback<()>,
    can_clear: Signal<bool>,
) -> impl IntoView {
    let ui = ImportUi {
        is_importing: RwSignal::new(false),
        files: RwSignal::new(Vec::new()),
        imported: RwSignal::new(0),
        next_id: RwSignal::new(0),
        on_activity,
    };

    let is_importing = ui.is_importing;
    let files = ui.files;
    let imported = ui.imported;

    let has_files = move || !files.get().is_empty();
    let is_finished = move || !is_importing.get() && has_files();

    let status = move || {
        if is_importing.get() {
            format!("{} activities added…", imported.get())
        } else if has_files() {
            format!("{} activities added", imported.get())
        } else {
            "Your activity details remain on this device.".to_string()
        }
    };

    view! {
        <section
            class="import-panel"
            class:compact=is_finished
            aria-labelledby="import-title"
        >
            <div class="import-heading">
                <div>
                    <h2 id="import-title">"Import activities"</h2>
                    <p class="import-copy">"Processed in this browser — nothing is uploaded."</p>
                </div>
                <div class="format-stamps" role="img" aria-label="Accepted formats: GPX, FIT, ZIP">
                    <span class="format-stamp">{file_type_icon(FileKind::Gpx)}<span>"GPX"</span></span>
                    <span class="format-stamp">{file_type_icon(FileKind::Fit)}<span>"FIT"</span></span>
                    <span class="format-stamp">{file_type_icon(FileKind::Zip)}<span>"ZIP"</span></span>
                </div>
            </div>

            <Show when=has_files fallback=|| ()>
                <ul class="import-files">
                    <For
                        each=move || files.get()
                        key=|row| row.id
                        children=move |row| render_file_row(row)
                    />
                </ul>
            </Show>

            <div class="import-foot">
                <p class="import-status" aria-live="polite">{status}</p>
                <div class="import-controls" role="group" aria-label="Import controls">
                    <label class="import-trigger">
                        {import_icon()}
                        <span>"Import files"</span>
                        <input
                            type="file"
                            multiple
                            accept=".gpx,.fit,.fit.gz,.zip,application/zip"
                            aria-label="Choose activity files or ZIP archives"
                            on:change=move |event| handle_file_change(event, ui.clone())
                            disabled=move || is_importing.get()
                        />
                    </label>
                    <button
                        type="button"
                        class="clear-trigger"
                        disabled=move || is_importing.get() || !can_clear.get()
                        on:click=|_| open_clear_dialog()
                    >
                        {trash_icon()}
                        <span>"Clear"</span>
                    </button>
                </div>
            </div>
        </section>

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
                        // The panel's ledger describes the data being cleared.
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

fn render_file_row(row: FileRow) -> impl IntoView {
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

fn clear_dialog_element() -> Option<HtmlDialogElement> {
    document()
        .get_element_by_id("clear-dialog")?
        .dyn_into::<HtmlDialogElement>()
        .ok()
}

fn open_clear_dialog() {
    if let Some(dialog) = clear_dialog_element() {
        let _ = dialog.show_modal();
    }
}

fn close_clear_dialog() {
    if let Some(dialog) = clear_dialog_element() {
        dialog.close();
    }
}

fn handle_file_change(event: Event, ui: ImportUi) {
    let Some(files) = selected_files(event) else {
        return;
    };
    if files.is_empty() {
        return;
    }

    let rows: Vec<FileRow> = files
        .iter()
        .map(|file| {
            let id = ui.next_id.get_untracked();
            ui.next_id.set(id + 1);
            let name = file.name();
            let total = if file_kind(&name) == FileKind::Zip { 0 } else { 1 };
            FileRow {
                id,
                name,
                kind: file_kind(&file.name()),
                progress: RwSignal::new((0, total)),
                error: RwSignal::new(None),
            }
        })
        .collect();

    ui.files.set(rows.clone());
    ui.imported.set(0);
    ui.is_importing.set(true);
    leptos::task::spawn_local(process_files(files, rows, ui));
}

fn selected_files(event: Event) -> Option<Vec<File>> {
    let input = event
        .target()
        .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())?;
    let files = input.files()?;
    let selected = (0..files.length())
        .filter_map(|index| files.get(index))
        .collect();
    input.set_value("");
    Some(selected)
}

async fn process_files(files: Vec<File>, rows: Vec<FileRow>, ui: ImportUi) {
    let options = ParseOptions::default();

    for (file, row) in files.into_iter().zip(rows) {
        process_file(file, row, &options, &ui).await;
        sleep_ms(0).await;
    }

    ui.is_importing.set(false);
}

async fn process_file(file: File, row: FileRow, options: &ParseOptions, ui: &ImportUi) {
    let file_name = file.name();
    if file.size() > MAX_UPLOAD_BYTES as f64 {
        row.error.set(Some(format!(
            "{file_name} exceeds the 256 MB import limit."
        )));
        return;
    }

    match read_file_bytes(&file).await {
        Ok(bytes) if file_kind(&file_name) == FileKind::Zip => {
            process_zip(&file_name, &bytes, options, row, ui).await;
        }
        Ok(bytes) => {
            let outcome = parse_activity_file(&file_name, &bytes, options);
            emit_activity(outcome, ui, &row);
            row.progress.set((1, 1));
            sleep_ms(0).await;
        }
        Err(message) => row.error.set(Some(message)),
    }
}

async fn read_file_bytes(file: &File) -> Result<Vec<u8>, String> {
    JsFuture::from(file.array_buffer())
        .await
        .map(|buffer| js_sys::Uint8Array::new(&buffer).to_vec())
        .map_err(|_| format!("{} could not be read.", file.name()))
}

async fn process_zip(
    file_name: &str,
    bytes: &[u8],
    options: &ParseOptions,
    row: FileRow,
    ui: &ImportUi,
) {
    match ZipImportStream::new(bytes, options.clone()) {
        Ok(mut stream) => process_zip_events(file_name, &mut stream, row, ui).await,
        Err(parse_error) => row.error.set(Some(parse_error.to_string())),
    }
}

async fn process_zip_events(
    file_name: &str,
    stream: &mut ZipImportStream<'_>,
    row: FileRow,
    ui: &ImportUi,
) {
    loop {
        let event = match stream.next_event() {
            Ok(Some(event)) => event,
            Ok(None) => break,
            Err(parse_error) => {
                row.error.set(Some(parse_error.to_string()));
                break;
            }
        };

        match event {
            ImportEvent::Entry(outcome) => {
                emit_activity(outcome, ui, &row);
                sleep_ms(0).await;
            }
            ImportEvent::Progress { completed, total } => {
                row.progress.set((completed, total));
                sleep_ms(0).await;
            }
            ImportEvent::Warning(warning) => {
                let path = warning
                    .path
                    .unwrap_or_else(|| file_name.to_string());
                log::warn!("import warning in {path}: {}", warning.message);
                sleep_ms(0).await;
            }
            ImportEvent::Complete => {
                let (_, total) = row.progress.get_untracked();
                if total > 0 {
                    row.progress.set((total, total));
                }
                break;
            }
        }
    }
}

fn emit_activity(outcome: ImportEntryOutcome, ui: &ImportUi, row: &FileRow) {
    match outcome {
        ImportEntryOutcome::Reconciled { activity, track }
        | ImportEntryOutcome::TrackOnly { activity, track } => {
            ui.on_activity.run(ActivityEntry::new(activity, Some(track)));
            ui.imported.update(|count| *count += 1);
        }
        ImportEntryOutcome::MetadataOnly { activity, .. } => {
            ui.on_activity.run(ActivityEntry::new(activity, None));
            ui.imported.update(|count| *count += 1);
        }
        ImportEntryOutcome::Duplicate { path } => {
            row.error.set(Some(format!("Duplicate activity at {path}.")));
        }
        ImportEntryOutcome::Malformed { path, reason } => {
            row.error.set(Some(format!("{path}: {reason}")));
        }
    }
}

// ── Icons ────────────────────────────────────────────────────────────────
// One authored set: 16×16, 1.5 stroke, round caps, currentColor.

fn icon(path: &'static str) -> impl IntoView {
    view! {
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor"
            stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"
            aria-hidden="true">
            <path d=path />
        </svg>
    }
}

fn file_type_icon(kind: FileKind) -> impl IntoView {
    match kind {
        FileKind::Gpx => icon("M3 13 C 6 13 6 8 9 8 S 12 3 13 3 M3 13 h.01 M13 3 h.01"),
        FileKind::Fit => icon("M6 4.5 V2.5 h4 v2 M6 11.5 v2 h4 v-2 M4 4.5 h8 v7 H4 Z M8 6.8 v1.8 h1.6"),
        FileKind::Zip => icon("M2.5 3 h11 v3 h-11 Z M3.5 6 v6.5 a1 1 0 0 0 1 1 h7 a1 1 0 0 0 1-1 V6 M6.5 8.5 h3"),
    }
}

fn import_icon() -> impl IntoView {
    icon("M8 2.5 v6.5 M5 6.5 l3 3 3-3 M2.5 11 v1.5 a1 1 0 0 0 1 1 h9 a1 1 0 0 0 1-1 V11")
}

fn trash_icon() -> impl IntoView {
    icon("M3 4.5 h10 M6 4.5 V3.5 a1 1 0 0 1 1-1 h2 a1 1 0 0 1 1 1 v1 M4.5 4.5 l.7 8.5 a1 1 0 0 0 1 .9 h3.6 a1 1 0 0 0 1-.9 l.7-8.5 M6.7 7.5 v3.5 M9.3 7.5 v3.5")
}

fn check_icon() -> impl IntoView {
    icon("M3.5 8.5 l3 3 6-7")
}

fn alert_icon() -> impl IntoView {
    icon("M8 2.8 l6.2 10.2 a.7.7 0 0 1-.6 1.1 H2.4 a.7.7 0 0 1-.6-1.1 Z M8 6.5 v3 M8 11.4 v.01")
}
