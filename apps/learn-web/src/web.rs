//! The app on the page: its canvas, the page's address, and the zuujis.com desktop when it is framed there.

use eframe::egui;
use learn_ui::LearnApp;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

/// The only page that may frame this one and set its theme.
const HUB: &str = "https://zuujis.com";

/// The app, kept in step with the part of the address after `#`, so lessons can be linked and Back works.
struct Page {
    app: LearnApp,
    /// The address last seen or written.
    seen: String,
}

fn hash() -> String {
    let hash = web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default();
    hash.trim_start_matches('#').trim_start_matches('/').to_owned()
}

fn listen<T: ?Sized + wasm_bindgen::closure::WasmClosure>(event: &str, listener: Closure<T>) {
    if let Some(window) = web_sys::window() {
        let _ = window.add_event_listener_with_callback(event, listener.as_ref().unchecked_ref());
        // It lives as long as the page.
        listener.forget();
    }
}

fn field(object: &JsValue, name: &str) -> JsValue {
    js_sys::Reflect::get(object, &JsValue::from_str(name)).unwrap_or(JsValue::UNDEFINED)
}

/// Inside a window of the zuujis.com desktop, says hello and takes the desktop's light or dark theme.
fn join_desktop(ctx: egui::Context) {
    let Some(window) = web_sys::window() else { return };
    let Ok(Some(parent)) = window.parent() else { return };
    if JsValue::from(parent.clone()) == JsValue::from(window) {
        return;
    }
    let from = parent.clone();
    listen(
        "message",
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            let ours = event.origin() == HUB
                && event.source().is_some_and(|s| JsValue::from(s) == JsValue::from(from.clone()));
            let data = event.data();
            if !ours || !data.is_object() || field(&data, "type").as_string().as_deref() != Some("zuujis.theme") {
                return;
            }
            if let Some(dark) = field(&data, "dark").as_bool() {
                ctx.set_theme(if dark { egui::Theme::Dark } else { egui::Theme::Light });
                ctx.request_repaint();
            }
        }),
    );
    let hello = js_sys::Object::new();
    for (name, value) in [
        ("type", JsValue::from_str("zuujis.hello")),
        ("version", JsValue::from(1)),
        ("panels", js_sys::Array::new().into()),
    ] {
        let _ = js_sys::Reflect::set(&hello, &JsValue::from_str(name), &value);
    }
    let _ = parent.post_message(&hello, HUB);
}

impl Page {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = cc.egui_ctx.clone();
        listen("hashchange", Closure::<dyn FnMut()>::new(move || ctx.request_repaint()));
        join_desktop(cc.egui_ctx.clone());
        Self { app: LearnApp::new(cc), seen: String::new() }
    }
}

impl eframe::App for Page {
    fn logic(&mut self, _ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let hash = hash();
        if hash != self.seen {
            // Followed a link, or went back.
            self.app.open(&hash);
            self.seen = hash;
        } else if self.app.address() != self.seen {
            self.seen = self.app.address();
            if let Some(window) = web_sys::window() {
                let _ = window.location().set_hash(&self.seen);
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        eframe::App::ui(&mut self.app, ui, frame);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::App::save(&mut self.app, storage);
    }
}

async fn run() -> Result<(), JsValue> {
    let document = web_sys::window().and_then(|w| w.document()).ok_or("no page")?;
    let canvas: web_sys::HtmlCanvasElement =
        document.get_element_by_id("learn_canvas").ok_or("no canvas")?.dyn_into()?;
    let started = eframe::WebRunner::new()
        .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(Page::new(cc)))))
        .await;
    if let Some(loading) = document.get_element_by_id("learn_loading") {
        match &started {
            Ok(()) => loading.remove(),
            Err(_) => loading.set_text_content(Some("This browser could not start Zuujis Learn.")),
        }
    }
    started
}

pub fn start() {
    wasm_bindgen_futures::spawn_local(async {
        if let Err(e) = run().await {
            web_sys::console::error_1(&e);
        }
    });
}
