//! La postal: una foto de la maqueta con su marco, lista para guardar o compartir.

use crate::dom::*;
use mundo::rotulo::{self, MARCO};
use wasm_bindgen::prelude::*;
use web_sys::{Blob, CanvasRenderingContext2d, File, FilePropertyBag, HtmlAnchorElement, HtmlCanvasElement, HtmlDialogElement, HtmlImageElement, Path2d, ShareData, Url};

/// Pega el lienzo de la maqueta sobre el papel y abre el visor.
pub fn enmarca(foto: &HtmlCanvasElement, cuando: &str) -> Result<(), JsValue> {
    let (w, h) = (foto.width() as f64, foto.height() as f64);
    let m = w * 0.035;
    let pie = w * 0.125;
    let c: HtmlCanvasElement = doc().create_element("canvas")?.dyn_into()?;
    c.set_width((w + m * 2.0) as u32);
    c.set_height((h + m + pie) as u32);
    let g: CanvasRenderingContext2d = c.get_context("2d")?.ok_or("sin lienzo 2D")?.dyn_into()?;
    let (cw, ch) = (c.width() as f64, c.height() as f64);
    g.set_fill_style_str("#fbfaf5");
    g.fill_rect(0.0, 0.0, cw, ch);
    g.draw_image_with_html_canvas_element(foto, m, m)?;
    // Tablilla de madera, como la de la caseta.
    let y = m + h;
    g.set_fill_style_str("#b5683f");
    g.fill_rect(m, y, w, w * 0.006);
    // Rótulo a la izquierda y saludo a la derecha.
    let alto = pie * 0.36;
    let k = alto / (MARCO[3] - MARCO[1]) as f64;
    g.save();
    g.translate(m - MARCO[0] as f64 * k, y + pie * 0.68)?;
    g.scale(k, -k)?;
    g.set_fill_style_str("#131a24");
    let p = Path2d::new_with_path_string(&rotulo::svg_trazos())?;
    g.fill_with_path_2d_and_winding(&p, web_sys::CanvasWindingRule::Evenodd);
    g.restore();
    g.set_fill_style_str("#131a24");
    g.set_text_align("right");
    g.set_font(&format!("{}px Prados, Georgia, serif", (pie * 0.20) as i32));
    g.fill_text("Saludos desde El Progreso, Yoro", cw - m, y + pie * 0.46)?;
    g.set_font(&format!("{}px \"Segoe UI\", Roboto, sans-serif", (pie * 0.13) as i32));
    g.set_fill_style_str("#55616c");
    g.fill_text(cuando, cw - m, y + pie * 0.72)?;

    let muestra = Closure::once_into_js(|b: JsValue| {
        if let Ok(b) = b.dyn_into::<Blob>() {
            let _ = abre(b);
        }
    });
    c.to_blob_with_type_and_encoder_options(muestra.unchecked_ref(), "image/jpeg", &0.92.into())
}

fn abre(b: Blob) -> Result<(), JsValue> {
    let url = Url::create_object_url_with_blob(&b)?;
    let foto: HtmlImageElement = id("foto").unchecked_into();
    let vieja = foto.src();
    if vieja.starts_with("blob:") {
        let _ = Url::revoke_object_url(&vieja);
    }
    foto.set_src(&url);
    id("guarda").unchecked_into::<HtmlAnchorElement>().set_href(&url);
    // Compartir solo aparece donde el sistema acepta archivos (casi todos los celulares).
    let op = FilePropertyBag::new();
    op.set_type("image/jpeg");
    let archivo = File::new_with_blob_sequence_and_options(&js_sys::Array::of1(&b), "postal-los-prados.jpg", &op)?;
    let d = ShareData::new();
    d.set_files(&js_sys::Array::of1(&archivo));
    d.set_title("Residencial Los Prados");
    let nav = ventana().navigator();
    let puede = js_sys::Reflect::has(&nav, &"canShare".into()).unwrap_or(false) && nav.can_share_with_data(&d);
    let boton = id("comparte");
    boton.set_hidden(!puede);
    if puede {
        let f = Closure::<dyn FnMut()>::new(move || {
            let _ = ventana().navigator().share_with_data(&d);
        });
        boton.set_onclick(Some(f.as_ref().unchecked_ref()));
        f.forget();
    }
    id("visor").unchecked_into::<HtmlDialogElement>().show_modal()
}
