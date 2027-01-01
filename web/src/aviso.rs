//! El aviso a los vecinos que está en la primera jardinera, con el mismo texto del letrero real.
//! Se escribe en un lienzo aparte y de ahí pasa a una textura de un solo canal: blanco donde va tinta.

use crate::dom::doc;
use crate::gl::{Gl, ajusta};
use mundo::rotulo::{self, MARCO};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, Path2d, WebGlTexture};

/// Proporción del tablero: la misma que le da `portico::jardineras`.
const ANCHO: f64 = 1280.0;
const ALTO: f64 = ANCHO / mundo::portico::AVISO_FORMA as f64;
const LETRA: &str = "Montserrat, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial, sans-serif";

const IZQUIERDA: [&str; 9] = [
    "Verificar con exactitud la ubicación de su lote.",
    "Tener permiso Municipal de construcción.",
    "Permiso y conexión legal de SANAA.",
    "Permiso y conexión legal de ENEE.",
    "Conocer el patronato de la residencial y cumplir con sus regulaciones.",
    "Tener al día su cuota de seguridad y mantenimiento.",
    "No obstaculizar las áreas de circulación pública.",
    "Instalación de baño provisional para personal de construcción.",
    "Instruir a su personal al respeto de la velocidad máxima exigida en la residencial.",
];
const DERECHA: [&str; 7] = [
    "Mantener limpia la zona de construcción y alrededor durante y después de la obra.",
    "NO DESCARGAR AGUAS LLUVIAS NI PISCINAS EN ALCANTARILLADO SANITARIO.",
    "No ocasionar daños a bordillos y no obstaculizar la acera.",
    "No utilizar lotes vecinos sin la respectiva autorización.",
    "No tirar basura al sistema de agua pluvial.",
    "Respetar las normativas establecidas en el reglamento interno.",
    "En caso de comprar a un vecino su lote o casa verificar que no tenga deudas con la Asociación de Vecinos.",
];

/// Una columna de puntos numerados, con los renglones cortados al ancho.
fn columna(g: &CanvasRenderingContext2d, x: f64, y0: f64, ancho: f64, desde: usize, puntos: &[&str]) -> Result<(), JsValue> {
    let (tam, renglon) = (24.0, 30.0);
    let mut y = y0;
    for (i, p) in puntos.iter().enumerate() {
        let fuerte = p.starts_with("NO ");
        g.set_font(&format!("700 {tam}px {LETRA}"));
        g.fill_text(&(desde + i).to_string(), x, y)?;
        g.set_font(&format!("{} {tam}px {LETRA}", if fuerte { 700 } else { 500 }));
        let sangria = 37.0;
        let mut linea = String::new();
        for palabra in p.split(' ') {
            let prueba = if linea.is_empty() { palabra.to_string() } else { format!("{linea} {palabra}") };
            if g.measure_text(&prueba)?.width() > ancho - sangria && !linea.is_empty() {
                g.fill_text(&linea, x + sangria, y)?;
                y += renglon;
                linea = palabra.to_string();
            } else {
                linea = prueba;
            }
        }
        g.fill_text(&linea, x + sangria, y)?;
        y += renglon + 7.5;
    }
    Ok(())
}

fn dibuja() -> Result<HtmlCanvasElement, JsValue> {
    let c: HtmlCanvasElement = doc().create_element("canvas")?.dyn_into()?;
    c.set_width(ANCHO as u32);
    c.set_height(ALTO as u32);
    // Se va a leer una sola vez: que no pase por la tarjeta gráfica, que obliga a esperarla.
    let op = js_sys::Object::new();
    js_sys::Reflect::set(&op, &"willReadFrequently".into(), &true.into())?;
    let g: CanvasRenderingContext2d = c.get_context_with_context_options("2d", &op)?.ok_or("sin lienzo 2D")?.dyn_into()?;
    g.set_fill_style_str("#000");
    g.fill_rect(0.0, 0.0, ANCHO, ALTO);
    g.set_fill_style_str("#fff");
    g.set_text_align("center");
    g.set_font(&format!("800 76px {LETRA}"));
    g.fill_text("ESTIMADO VECINO", ANCHO * 0.5, 104.0)?;
    g.set_font(&format!("600 47px {LETRA}"));
    g.fill_text("ANTES DE CONSTRUIR", ANCHO * 0.5, 166.0)?;
    g.set_text_align("left");
    columna(&g, ANCHO * 0.055, 240.0, ANCHO * 0.455, 1, &IZQUIERDA)?;
    columna(&g, ANCHO * 0.530, 230.0, ANCHO * 0.435, 10, &DERECHA)?;
    // Logotipo abajo a la izquierda.
    let w = ANCHO * 0.30;
    let k = w / (MARCO[2] - MARCO[0]) as f64;
    g.save();
    g.translate(ANCHO * 0.13 - MARCO[0] as f64 * k, ALTO * 0.935)?;
    g.scale(k, -k)?;
    g.fill_with_path_2d_and_winding(&Path2d::new_with_path_string(&rotulo::svg_trazos())?, web_sys::CanvasWindingRule::Evenodd);
    g.restore();
    g.set_text_align("center");
    g.set_font(&format!("500 17px {LETRA}"));
    g.fill_text("R E S I D E N C I A L", ANCHO * 0.13 + w * 0.5, ALTO * 0.97)?;
    Ok(c)
}

/// Sube el aviso a la unidad `unidad`. Si el navegador no deja dibujar en 2D, el tablero queda en blanco.
pub fn textura(gl: &Gl, unidad: u32, anis: f32) -> WebGlTexture {
    let t = gl.create_texture().unwrap_throw();
    gl.active_texture(Gl::TEXTURE0 + unidad);
    gl.bind_texture(Gl::TEXTURE_2D, Some(&t));
    gl.pixel_storei(Gl::UNPACK_ALIGNMENT, 1);
    let subio = dibuja().and_then(|c| {
        gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 1);
        let r = gl.tex_image_2d_with_u32_and_u32_and_html_canvas_element(Gl::TEXTURE_2D, 0, Gl::R8 as i32, Gl::RED, Gl::UNSIGNED_BYTE, &c);
        gl.pixel_storei(Gl::UNPACK_FLIP_Y_WEBGL, 0);
        r
    });
    if subio.is_err() {
        let _ = gl.tex_image_2d_with_i32_and_i32_and_i32_and_format_and_type_and_opt_u8_array(
            Gl::TEXTURE_2D,
            0,
            Gl::R8 as i32,
            1,
            1,
            0,
            Gl::RED,
            Gl::UNSIGNED_BYTE,
            Some(&[0]),
        );
    }
    gl.generate_mipmap(Gl::TEXTURE_2D);
    ajusta(gl, Gl::TEXTURE_2D, Gl::LINEAR_MIPMAP_LINEAR, Gl::LINEAR, Gl::CLAMP_TO_EDGE);
    if anis > 1.0 {
        gl.tex_parameterf(Gl::TEXTURE_2D, 0x84FE, anis);
    }
    t
}
