use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

use web_sys::Event;

pub fn event_element<T: JsCast>(event: &Event) -> Option<T> {
    event
        .target()
        .and_then(|target| target.dyn_into::<T>().ok())
}

pub fn event_input_element(event: &Event) -> Option<HtmlInputElement> {
    event_element::<HtmlInputElement>(event)
}
