use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

use web_sys::Event;

pub fn event_input_element(event: &Event) -> Option<HtmlInputElement> {
    event
        .target()
        .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
}
