//! Browser glue: file pickers, downloads and fatal error reporting.

use std::{cell::RefCell, collections::VecDeque};
use wasm_bindgen::{JsCast, closure::Closure};

/// What a picked file is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Open,
    Import,
}

pub struct Picked {
    pub purpose: Pick,
    pub name: String,
    pub contents: Result<String, String>,
}

thread_local! {
    static PICKED: RefCell<VecDeque<Picked>> = const { RefCell::new(VecDeque::new()) };
    static WAKER: RefCell<Option<Box<dyn Fn()>>> = const { RefCell::new(None) };
}

/// Registers how browser callbacks wake the event loop.
pub fn set_waker(waker: impl Fn() + 'static) {
    WAKER.set(Some(Box::new(waker)));
}

fn document() -> Option<web_sys::Document> {
    web_sys::window()?.document()
}

/// Shows a browser file picker; the file arrives later through [`take_picked`].
pub fn pick_file(purpose: Pick, accept: &str) {
    let Some(input) = document()
        .and_then(|d| d.create_element("input").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    input.set_type("file");
    input.set_accept(accept);
    let target = input.clone();
    let changed = Closure::once_into_js(move |_: web_sys::Event| {
        let Some(file) = target.files().and_then(|files| files.get(0)) else {
            return;
        };
        let name = file.name();
        wasm_bindgen_futures::spawn_local(async move {
            let contents = wasm_bindgen_futures::JsFuture::from(file.text())
                .await
                .ok()
                .and_then(|text| text.as_string())
                .ok_or_else(|| "Could not read the file".to_string());
            PICKED.with_borrow_mut(|picked| {
                picked.push_back(Picked {
                    purpose,
                    name,
                    contents,
                })
            });
            WAKER.with_borrow(|waker| waker.as_ref().map(|wake| wake()));
        });
    });
    input.set_onchange(Some(changed.unchecked_ref()));
    input.click();
}

pub fn take_picked() -> Option<Picked> {
    PICKED.with_borrow_mut(VecDeque::pop_front)
}

/// Saves `text` through the browser's download mechanism.
pub fn download(name: &str, text: &str) -> Result<(), String> {
    let fail = |_| format!("Could not download {name}");
    let parts = js_sys::Array::of1(&text.into());
    let options = web_sys::BlobPropertyBag::new();
    options.set_type("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &options).map_err(fail)?;
    let url = web_sys::Url::create_object_url_with_blob(&blob).map_err(fail)?;
    let anchor = document()
        .and_then(|d| d.create_element("a").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok())
        .ok_or_else(|| format!("Could not download {name}"))?;
    anchor.set_href(&url);
    anchor.set_download(name);
    anchor.click();
    web_sys::Url::revoke_object_url(&url).map_err(fail)
}

/// Replaces the page with an error message; the editor cannot continue.
pub fn fatal(message: &str) {
    web_sys::console::error_1(&format!("Patachon: {message}").into());
    if let Some(element) = document().and_then(|d| d.get_element_by_id("patachon-error")) {
        element.set_text_content(Some(&format!("Patachon could not start: {message}")));
        let _ = element.set_attribute("style", "display:block");
    }
}
