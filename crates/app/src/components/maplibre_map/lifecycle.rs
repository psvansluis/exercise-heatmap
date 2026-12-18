use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use leptos::prelude::*;
use send_wrapper::SendWrapper;
use wasm_bindgen::{JsValue, closure::Closure};

use super::{
    adapter::{Map, Viewport, timeout_future},
    status::{MSG_TILES, MapStatus},
};

/// The component's two pieces of mutable shared state: whether the component
/// was torn down, and the live map handed over by the renderer.
#[derive(Clone)]
pub(crate) struct MapHandle {
    cancelled: SendWrapper<Rc<Cell<bool>>>,
    map_instance: SendWrapper<Rc<RefCell<Option<Map>>>>,
    /// Keeps the viewport callback alive for the map's lifetime; dropping
    /// it (on dispose) releases the Rust half of the JS→Rust channel.
    viewport_callback: SharedCallback,
}

type SharedCallback = SendWrapper<Rc<RefCell<Option<Closure<dyn FnMut(JsValue)>>>>>;

impl MapHandle {
    pub(crate) fn new() -> Self {
        Self {
            cancelled: SendWrapper::new(Rc::new(Cell::new(false))),
            map_instance: SendWrapper::new(Rc::new(RefCell::new(None))),
            viewport_callback: SendWrapper::new(Rc::new(RefCell::new(None))),
        }
    }

    /// Records the live map handed over by the renderer.
    pub(crate) fn store(&self, map: Map) {
        *self.map_instance.borrow_mut() = Some(map);
    }

    /// Returns the live map instance, if one has been stored.
    pub(crate) fn get_map(&self) -> Option<Map> {
        self.map_instance.borrow().clone()
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancelled.get()
    }

    /// Runs `f` with the live map, but only once the map is `Ready`.
    ///
    /// Must be called from inside an `Effect` body: reading `status` here is
    /// what makes the effect re-run when the map becomes (or stops being)
    /// ready.
    pub(crate) fn with_ready_map(&self, status: RwSignal<MapStatus>, f: impl FnOnce(&Map)) {
        if status.with(|s| *s == MapStatus::Ready)
            && let Some(map) = self.get_map()
        {
            f(&map);
        }
    }

    /// Registers `on_viewport` with the renderer so every map `moveend`
    /// reports the viewport into Rust — the bridge's only JS→Rust channel.
    /// The payload arrives as a `JsValue` and is deserialized here, at the
    /// bridge edge; a malformed report is logged, not panicked on. The
    /// closure is kept alive until `dispose`.
    pub(crate) fn watch_viewport(&self, map: &Map, on_viewport: impl FnMut(Viewport) + 'static) {
        let on_viewport = RefCell::new(on_viewport);
        let closure = Closure::wrap(Box::new(move |value: JsValue| {
            match serde_wasm_bindgen::from_value::<Viewport>(value) {
                Ok(viewport) => on_viewport.borrow_mut()(viewport),
                Err(error) => log::error!("viewport report rejected: {error}"),
            }
        }) as Box<dyn FnMut(JsValue)>);
        map.on_viewport_change(&closure);
        *self.viewport_callback.borrow_mut() = Some(closure);
    }

    /// Cancels pending work and drops the stored map through the adapter.
    pub(crate) fn dispose(&self) {
        self.cancelled.set(true);
        self.viewport_callback.borrow_mut().take();
        self.remove();
    }

    /// Drops the stored map (if any) through the adapter.
    pub(crate) fn remove(&self) {
        if let Some(map) = self.map_instance.borrow_mut().take() {
            map.remove();
        }
    }
}

impl Default for MapHandle {
    fn default() -> Self {
        Self::new()
    }
}

/// Resolves the status to `Ready` once the renderer fires "load"; a watchdog
/// turns a hung load into an error and tears the map down.
pub(crate) fn watch_map_load(
    map: Map,
    status: RwSignal<MapStatus>,
    handle: MapHandle,
    timeout_ms: u32,
) {
    let loaded = SendWrapper::new(Rc::new(Cell::new(false)));
    let timed_out = SendWrapper::new(Rc::new(Cell::new(false)));

    leptos::task::spawn_local({
        let loaded = loaded.clone();
        let timed_out = timed_out.clone();
        let handle = handle.clone();

        async move {
            let _ = timeout_future(timeout_ms).await;
            if !loaded.get() && !handle.is_cancelled() {
                timed_out.set(true);
                status.set(MapStatus::Unavailable(MSG_TILES.to_string()));
                handle.remove();
            }
        }
    });

    leptos::task::spawn_local({
        let loaded = loaded.clone();
        let timed_out = timed_out.clone();
        let handle = handle.clone();
        let map = map;

        async move {
            match map.loaded().await {
                Ok(_) => {
                    loaded.set(true);
                    status.set(MapStatus::Ready);
                }
                Err(_) if !handle.is_cancelled() && !loaded.get() && !timed_out.get() => {
                    status.set(MapStatus::Unavailable(MSG_TILES.to_string()));
                    map.remove();
                }
                Err(_) => {}
            }
        }
    });
}
