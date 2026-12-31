//! Atajos para la página.

use wasm_bindgen::convert::FromWasmAbi;
use wasm_bindgen::prelude::*;
use web_sys::{Document, EventTarget, HtmlElement, Window};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = log)]
    pub fn anota(s: &str);
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    pub fn falla(s: &str);
}

pub fn ventana() -> Window {
    web_sys::window().unwrap_throw()
}
pub fn doc() -> Document {
    ventana().document().unwrap_throw()
}
pub fn cuerpo() -> HtmlElement {
    doc().body().unwrap_throw()
}
pub fn id(n: &str) -> HtmlElement {
    doc().get_element_by_id(n).unwrap_or_else(|| panic!("falta #{n} en la página")).unchecked_into()
}
pub fn entrada(n: &str) -> web_sys::HtmlInputElement {
    id(n).unchecked_into()
}
/// Milisegundos desde que abrió la página.
pub fn reloj() -> f64 {
    ventana().performance().unwrap_throw().now()
}
pub fn escucha<E: FromWasmAbi + 'static>(t: &EventTarget, tipo: &str, f: impl FnMut(E) + 'static) {
    let c = Closure::<dyn FnMut(E)>::new(f);
    t.add_event_listener_with_callback(tipo, c.as_ref().unchecked_ref()).unwrap_throw();
    c.forget();
}
/// Cambia el texto solo si es distinto, para no repintar sin necesidad.
pub fn texto(e: &HtmlElement, s: &str) {
    if e.text_content().as_deref() != Some(s) {
        e.set_text_content(Some(s));
    }
}
pub fn clase(e: &HtmlElement, n: &str, si: bool) {
    let _ = e.class_list().toggle_with_force(n, si);
}
pub fn estilo(e: &HtmlElement, n: &str, v: &str) {
    let _ = e.style().set_property(n, v);
}
pub fn cumple(consulta: &str) -> bool {
    ventana().match_media(consulta).ok().flatten().is_some_and(|m| m.matches())
}
pub fn luego(ms: i32, f: impl FnOnce() + 'static) {
    let c = Closure::once_into_js(f);
    let _ = ventana().set_timeout_with_callback_and_timeout_and_arguments_0(c.unchecked_ref(), ms);
}
