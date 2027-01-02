//! La maqueta en el navegador: arranque, eventos y ciclo de dibujo.

mod app;
mod aviso;
mod clima;
mod dom;
mod escena;
mod gl;
mod postal;
mod sonido;

use app::*;
use dom::*;
use escena::*;
use mundo::mates::*;
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use web_sys::{Event, HtmlCanvasElement, HtmlDialogElement, HtmlElement, KeyboardEvent, PointerEvent, UrlSearchParams};

thread_local! {
    static CICLO: RefCell<Option<Closure<dyn FnMut(f64)>>> = const { RefCell::new(None) };
}

fn sin_maqueta(por: &str) {
    falla(&format!("La maqueta 3D no se pudo mostrar: {por}"));
    clase(&cuerpo(), "lista", false);
    clase(&cuerpo(), "sin-maqueta", true);
}

#[wasm_bindgen(start)]
pub fn arranca() {
    std::panic::set_hook(Box::new(|i| sin_maqueta(&i.to_string())));
    if let Err(e) = prepara() {
        sin_maqueta(&e.as_string().unwrap_or_else(|| format!("{e:?}")));
    }
    copia_correo();
    formulario();
}

fn parametros() -> UrlSearchParams {
    UrlSearchParams::new_with_str(&ventana().location().search().unwrap_or_default()).unwrap_throw()
}

/// Escoge cuánto detalle dibujar según el equipo. Después la fluidez real ajusta la resolución.
fn calidad(gl: &gl::Gl) -> Calidad {
    match parametros().get("calidad").as_deref() {
        Some("alta") => return Calidad::ALTA,
        Some("media") => return Calidad::MEDIA,
        Some("baja") => return Calidad::BAJA,
        _ => {}
    }
    let nav = ventana().navigator();
    let num = |k: &str| js_sys::Reflect::get(&nav, &k.into()).ok().and_then(|v| v.as_f64());
    let (nucleos, memoria) = (num("hardwareConcurrency").unwrap_or(4.0), num("deviceMemory").unwrap_or(6.0));
    let tarjeta = gl
        .get_extension("WEBGL_debug_renderer_info")
        .ok()
        .flatten()
        .and_then(|_| gl.get_parameter(0x9246).ok())
        .and_then(|v| v.as_string())
        .unwrap_or_default()
        .to_lowercase();
    if ["swiftshader", "llvmpipe", "basic render"].iter().any(|s| tarjeta.contains(s)) {
        return Calidad { puntos: 0.35, ..Calidad::BAJA };
    }
    if cumple("(pointer: coarse)") {
        return if nucleos <= 6.0 || memoria <= 4.0 { Calidad::BAJA } else { Calidad { puntos: 1.1, pasto: 90, ..Calidad::MEDIA } };
    }
    if tarjeta.contains("intel") || nucleos <= 4.0 { Calidad::MEDIA } else { Calidad::ALTA }
}

fn prepara() -> Result<(), JsValue> {
    let lienzo: HtmlCanvasElement = id("maqueta").dyn_into()?;
    let op = js_sys::Object::new();
    for k in ["antialias", "alpha", "depth", "stencil"] {
        js_sys::Reflect::set(&op, &k.into(), &false.into())?;
    }
    js_sys::Reflect::set(&op, &"powerPreference".into(), &"high-performance".into())?;
    let gl: gl::Gl = lienzo.get_context_with_context_options("webgl2", &op)?.ok_or("el navegador no tiene WebGL2")?.dyn_into()?;
    let q = calidad(&gl);
    // El tamaño final desde el principio: cambiarlo después, con la tarjeta ocupada, detiene la página.
    if let Some((w, h)) = medidas(&lienzo, &q, 1.0) {
        lienzo.set_width(w as u32);
        lienzo.set_height(h as u32);
    }
    let escena = Escena::new(gl, q)?;
    escucha(&lienzo, "webglcontextlost", |e: Event| {
        e.prevent_default();
        APP.with(|a| a.replace(None));
        sin_maqueta("se perdió la tarjeta gráfica");
    });
    paso(escena, lienzo, 0);
    Ok(())
}

/// Arma la maqueta un paso por cuadro, para que la página siga respondiendo.
fn paso(mut e: Escena, lienzo: HtmlCanvasElement, i: usize) {
    let total = PASOS.len();
    let avance = |n: usize, s: &str| {
        texto(&id("carga-dice"), s);
        id("avance").unchecked_into::<web_sys::HtmlProgressElement>().set_value(n as f64 / total as f64 * 100.0);
    };
    let espera = if i < total { 0 } else { 16 };
    // El último paso ya dibuja: antes hay que esperar a que la tarjeta termine de compilar.
    if i == total - 1 && !e.compilada() {
        avance(i, "Puliendo la luz");
        return luego(60, move || paso(e, lienzo, i));
    }
    if i == total - 1
        && let Err(x) = e.revisa()
    {
        return sin_maqueta(&x);
    }
    if i < total {
        PASOS[i].1(&mut e);
        avance(i + 1, PASOS.get(i + 1).map_or("Lista", |p| p.0));
        return luego(espera, move || paso(e, lienzo, i + 1));
    }
    lista(e, lienzo);
}

fn lista(e: Escena, lienzo: HtmlCanvasElement) {
    let mut a = App::new(e, lienzo);
    let fijo = direccion(&mut a);
    if fijo > 0 {
        a.e.paso_aviso();
    }
    APP.with(|x| x.replace(Some(a)));
    if fijo == 0 {
        luego(2500, || {
            con(|a| a.e.paso_aviso());
        });
    }
    eventos();
    llega_con_seccion();
    pide_clima();
    let mut n = 0;
    CICLO.with(|c| {
        c.replace(Some(Closure::new(move |t: f64| {
            if con(|a| a.toca(t)) == Some(false) {
                return siguiente();
            }
            con(|a| a.cuadro(t));
            n += 1;
            if n == 2 {
                clase(&cuerpo(), "lista", true);
                for n in ["mandos", "pasea", "ojo"] {
                    id(n).set_hidden(false);
                }
            }
            if fijo > 0 && n >= fijo {
                anota("cuadro listo");
                return;
            }
            siguiente();
        })))
    });
    siguiente();
}

fn siguiente() {
    CICLO.with(|c| {
        if let Some(f) = c.borrow().as_ref() {
            let _ = ventana().request_animation_frame(f.as_ref().unchecked_ref());
        }
    });
}

/// La dirección puede traer una vista: ?toma=3&hora=18.2&clima=3. Con `fijo` se detiene, para hacer capturas.
fn direccion(a: &mut App) -> u32 {
    let q = parametros();
    let num = |k: &str| q.get(k).and_then(|v| v.parse::<f32>().ok());
    if let Some(h) = num("hora") {
        a.hora = Some(h.clamp(0.0, 23.99));
        entrada("hora").set_value(&h.to_string());
    }
    if let Some(c) = num("clima") {
        a.modo_clima = (c as u8).min(3);
        if let Ok(Some(r)) = doc().query_selector(&format!("input[name=clima][value=\"{}\"]", a.modo_clima)) {
            r.unchecked_into::<web_sys::HtmlInputElement>().set_checked(true);
        }
    }
    if let Some(c) = num("casas") {
        a.avance_meta = sat(c / 100.0);
        entrada("casas").set_value(&c.to_string());
    }
    let cam: Vec<f32> = q.get("cam").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    if let [x, y, z, a1, b1, c1, f] = cam[..] {
        a.fija = Some(Camara {
            ojo: v3(x, y, z),
            mira: v3(a1, b1, c1),
            fov: f.to_radians(),
            corre: v2(num("cx").unwrap_or(0.0), num("cy").unwrap_or(0.0)),
            foco: [0.5, 0.15, num("foco").unwrap_or(0.0)],
        });
    }
    a.p_fijo = num("toma");
    // Praditos en un gesto y girado, para revisarlo por todos lados.
    if num("gesto").or(num("gira")).is_some() {
        a.posa = Some((num("gesto").and_then(|g| mundo::praditos::GESTOS.get(g as usize).copied()), num("gira").unwrap_or(0.0)));
    }
    if let Some(k) = num("escala") {
        a.escala_fija(k.clamp(0.2, 2.0));
    }
    let fijo = num("fijo").map_or(0, |v| (v as u32).max(3));
    if fijo > 0 {
        a.asienta();
        a.t = num("t").unwrap_or(2.0);
    }
    let medir = num("medir").unwrap_or(0.0) as usize;
    if medir > 0 {
        mide(a, medir, &q.get("omite").unwrap_or_default());
    }
    // ?paseo=1 empieza donde está Praditos; ?paseo=x,z,rumbo, en ese punto.
    let sale: Vec<f32> = q.get("paseo").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    if !sale.is_empty() {
        luego(300, move || {
            con(|a| {
                a.empieza_paseo();
                if let ([x, z, g], Some(p)) = (&sale[..], &mut a.paseo) {
                    (p.p, p.yaw, p.giro) = (v2(*x, *z).y(mundo::vida::piso(v2(*x, *z))), *g, *g);
                }
            });
        });
    }
    fijo
}

/// Tiempo de la tarjeta gráfica por cuadro, con y sin cada parte. Intercala los casos para que el calor no los distorsione.
fn mide(a: &mut App, n: usize, omite: &str) {
    use gl::Gl;
    const TIEMPO: u32 = 0x88BF;
    let casos: Vec<u32> = std::iter::once(0).chain(omite.split(',').filter_map(|x| x.parse().ok())).collect();
    let gl = a.e.gl.clone();
    let hay = matches!(gl.get_extension("EXT_disjoint_timer_query_webgl2"), Ok(Some(_)));
    let mut punto = [0u8; 4];
    let (mut cpu, mut qs) = (Vec::new(), Vec::new());
    a.asienta();
    for i in 0..n {
        for (k, c) in casos.iter().enumerate() {
            a.e.omite = *c;
            let q = gl.create_query();
            if let Some(q) = q.as_ref().filter(|_| hay) {
                gl.begin_query(TIEMPO, q);
            }
            let t = reloj();
            a.cuadro(t);
            let gasto = reloj() - t;
            if hay {
                gl.end_query(TIEMPO);
            }
            if i > 2 {
                cpu.push(gasto);
                qs.push((k, q));
            }
        }
        // Leer un punto obliga a terminar lo pendiente.
        let _ = gl.read_pixels_with_opt_u8_array(0, 0, 1, 1, Gl::RGBA, Gl::UNSIGNED_BYTE, Some(&mut punto));
    }
    a.e.omite = 0;
    let donde = format!("medida {}x{} hojas {}", a.e.ancho, a.e.alto, a.e.calidad.hojas);
    cpu.sort_by(f64::total_cmp);
    anota(&format!("{donde} procesador {:.1} ms{}", cpu[cpu.len() / 2], if hay { "" } else { " (sin reloj de tarjeta)" }));
    luego(900, move || {
        for (k, c) in casos.iter().enumerate() {
            let mut t: Vec<f64> = qs
                .iter()
                .filter(|q| q.0 == k)
                .filter_map(|q| q.1.as_ref())
                .filter_map(|q| gl.get_query_parameter(q, Gl::QUERY_RESULT).as_f64())
                .map(|v| v / 1e6)
                .collect();
            t.sort_by(f64::total_cmp);
            if !t.is_empty() {
                anota(&format!("{donde} tarjeta, omite {c}: {:.1} ms", t[t.len() / 2]));
            }
        }
        anota("medida fin");
    });
}

fn pide_clima() {
    wasm_bindgen_futures::spawn_local(async {
        // Si el servicio no responde, la maqueta sigue con un día típico.
        if let Ok(d) = clima::trae().await {
            con(|a| {
                let primera = a.dato.is_none();
                a.dato = Some(d);
                if primera && a.modo_clima == 0 && a.t < 4.0 {
                    a.asienta();
                }
            });
        }
    });
    luego(15 * 60_000, pide_clima);
}

/// Copia un texto. Sin conexión segura, como al probar el sitio por la red de la casa, el navegador no da el portapapeles
/// de ahora: ahí se usa el de antes.
async fn copia(s: String) -> bool {
    let nav = ventana().navigator();
    if js_sys::Reflect::get(&nav, &"clipboard".into()).is_ok_and(|v| !v.is_undefined()) {
        return wasm_bindgen_futures::JsFuture::from(nav.clipboard().write_text(&s)).await.is_ok();
    }
    let Ok(t) = doc().create_element("textarea") else { return false };
    let t: web_sys::HtmlTextAreaElement = t.unchecked_into();
    t.set_value(&s);
    for (k, v) in [("position", "fixed"), ("left", "0"), ("top", "0"), ("opacity", "0")] {
        estilo(&t, k, v);
    }
    let _ = cuerpo().append_child(&t);
    t.select();
    let bien = doc().unchecked_into::<web_sys::HtmlDocument>().exec_command("copy").unwrap_or(false);
    t.remove();
    bien
}

fn copia_correo() {
    let b = id("copia");
    let b2 = b.clone();
    escucha(&b, "click", move |_: Event| {
        let correo = b2.dataset().get("correo").unwrap_or_default();
        let b3 = b2.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let bien = copia(correo).await;
            texto(&b3, if bien { "Correo copiado" } else { "No se pudo copiar" });
            luego(2200, move || texto(&b3, "Copiar correo"));
        });
    });
}

/// Los datos de quien quiere ser vecino, como los leerá quien reciba el correo.
fn datos_de_interes() -> String {
    let v = |n: &str| entrada(n).value().trim().to_string();
    let busca = doc().query_selector("input[name=Busca]:checked").ok().flatten().map(|r| r.unchecked_into::<web_sys::HtmlInputElement>().value()).unwrap_or_default();
    let mensaje = id("i-mensaje").unchecked_into::<web_sys::HtmlTextAreaElement>().value();
    let mut s = format!("Me interesa ser parte de Residencial Los Prados.\n\nNombre: {}\nContacto: {}\nBusco: {busca}\n", v("i-nombre"), v("i-contacto"));
    if !mensaje.trim().is_empty() {
        s += &format!("Mensaje: {}\n", mensaje.trim());
    }
    s + "\nAcepto que compartan estos datos con residentes que quieren vender su casa o su lote."
}

/// El formulario no envía nada por su cuenta: prepara el correo en el programa de la persona, o copia los datos.
fn formulario() {
    let f = id("interes");
    let correo = f.dataset().get("correo").unwrap_or_default();
    let c2 = correo.clone();
    escucha(&f, "submit", move |e: Event| {
        e.prevent_default();
        let u = |s: &str| String::from(js_sys::encode_uri_component(s));
        let datos = datos_de_interes().replace('\n', "\r\n");
        let _ = ventana().location().set_href(&format!("mailto:{correo}?subject={}&body={}", u("Interés en Residencial Los Prados"), u(&datos)));
        texto(&id("interes-dice"), &format!("Revise su correo: el mensaje quedó escrito y falta enviarlo. Si no se abrió, copie los datos y mándelos a {correo}."));
    });
    escucha(&id("copia-datos"), "click", move |_: Event| {
        if !id("interes").unchecked_into::<web_sys::HtmlFormElement>().report_validity() {
            return;
        }
        let c = c2.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let bien = copia(datos_de_interes()).await;
            let s = if bien { format!("Datos copiados. Péguelos en un correo para {c}.") } else { "No se pudo copiar. Use el botón de enviar por correo.".into() };
            texto(&id("interes-dice"), &s);
        });
    });
}

/// Qué sección del recorrido nombra un enlace interno, como «#contacto».
fn seccion(nombre: &str) -> Option<usize> {
    let n = nombre.strip_prefix('#').filter(|n| !n.is_empty())?;
    let l = doc().query_selector_all("section.tramo").ok()?;
    (0..l.length()).find(|i| l.item(*i).is_some_and(|e| e.unchecked_into::<HtmlElement>().id() == n)).map(|i| i as usize)
}

/// Si la dirección ya trae una sección, la página termina de acomodarse en ella, salvo que la persona ya haya bajado.
fn llega_con_seccion() {
    let Some(i) = ventana().location().hash().ok().and_then(|h| seccion(&h)) else { return };
    con(|a| {
        let alto = ventana().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0) as f32;
        if (ventana().scroll_y().unwrap_or(0.0) as f32 - a.parada(i)).abs() < alto * 0.5 {
            a.ve_a(i);
        }
    });
}

/// Los enlaces a las secciones se detienen donde la losa y la cámara descansan, no donde empieza la sección.
fn enlaces() {
    escucha(&doc(), "click", |e: web_sys::MouseEvent| {
        if e.default_prevented() || e.button() != 0 || e.ctrl_key() || e.meta_key() || e.shift_key() || e.alt_key() {
            return;
        }
        let enlace = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest("a[href^='#']").ok().flatten());
        let Some(nombre) = enlace.and_then(|a| a.get_attribute("href")) else { return };
        let Some(i) = seccion(&nombre) else { return };
        e.prevent_default();
        if let Ok(h) = ventana().history() {
            let _ = h.push_state_with_url(&JsValue::NULL, "", Some(&nombre));
        }
        con(|a| a.ve_a(i));
        // El teclado y el lector de pantalla siguen desde la sección.
        let s = id(&nombre[1..]);
        s.set_tab_index(-1);
        let op = web_sys::FocusOptions::new();
        op.set_prevent_scroll(true);
        let _ = s.focus_with_options(&op);
    });
}

fn tecla(e: &KeyboardEvent) -> u8 {
    match e.code().as_str() {
        "ArrowUp" | "KeyW" => 1,
        "ArrowDown" | "KeyS" => 2,
        "ArrowLeft" | "KeyA" => 4,
        "ArrowRight" | "KeyD" => 8,
        _ => 0,
    }
}

fn eventos() {
    let w = ventana();
    enlaces();
    escucha(&w, "resize", |_: Event| {
        con(|a| a.mide());
    });
    // Las letras y la barra del navegador cambian las alturas después de cargar.
    luego(1200, || {
        con(|a| a.mide());
    });
    escucha(&w, "pointermove", |e: PointerEvent| {
        if e.pointer_type() == "mouse" {
            let (x, y) = (ventana().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1.0), ventana().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(1.0));
            con(|a| a.raton_meta = v2((e.client_x() as f64 / x * 2.0 - 1.0) as f32, (1.0 - e.client_y() as f64 / y * 2.0) as f32));
        }
    });

    // ---- el ojo de la esquina: la maqueta sola
    escucha(&id("ojo"), "click", |_: Event| {
        con(|a| a.a_solas(a.sola.is_none()));
    });
    for t in ["pointermove", "pointerdown", "keydown", "scroll", "input"] {
        escucha(&w, t, |_: Event| {
            con(|a| {
                a.despabila();
                if a.sola.is_some() {
                    a.despierta();
                }
            });
        });
    }

    // ---- hora y clima
    let abre = id("abre-mandos");
    escucha(&abre, "click", |_: Event| {
        let t = id("tablero");
        let ver = t.hidden();
        t.set_hidden(!ver);
        let b = id("abre-mandos");
        let _ = b.set_attribute("aria-expanded", if ver { "true" } else { "false" });
        texto(&b, if ver { "Cerrar" } else { "Hora y clima" });
    });
    escucha(&id("hora"), "input", |_: Event| {
        let h = entrada("hora").value_as_number() as f32;
        con(|a| a.hora = Some(h));
    });
    escucha(&id("casas"), "input", |_: Event| {
        let v = entrada("casas").value_as_number() as f32;
        con(|a| a.avance_meta = v / 100.0);
    });
    let radios = doc().query_selector_all("input[name=clima]").unwrap_throw();
    for i in 0..radios.length() {
        let r: web_sys::HtmlInputElement = radios.item(i).unwrap_throw().unchecked_into();
        let r2 = r.clone();
        escucha(&r, "change", move |_: Event| {
            let v = r2.value().parse().unwrap_or(0);
            con(|a| a.modo_clima = v);
            id("caja-peces").set_hidden(v != 3);
        });
    }
    escucha(&id("ahora-mismo"), "click", |_: Event| {
        con(|a| {
            a.hora = None;
            a.modo_clima = 0;
            entrada("hora").set_value(&format!("{:.1}", mundo::cielo::hora_local(js_sys::Date::now())));
        });
        if let Ok(Some(r)) = doc().query_selector("input[name=clima][value=\"0\"]") {
            r.unchecked_into::<web_sys::HtmlInputElement>().set_checked(true);
        }
        id("caja-peces").set_hidden(true);
    });
    entrada("hora").set_value(&format!("{:.1}", con(|a| a.hora).flatten().unwrap_or_else(|| mundo::cielo::hora_local(js_sys::Date::now()))));
    escucha(&id("peces"), "click", |_: Event| {
        con(|a| a.llueven_peces());
    });
    escucha(&id("sonido"), "click", |_: Event| {
        con(|a| {
            if a.sonido.is_none() {
                a.sonido = sonido::Sonido::new().ok();
            }
            if let Some(s) = &mut a.sonido {
                let si = !s.activo;
                s.enciende(si);
                let _ = id("sonido").set_attribute("aria-pressed", if si { "true" } else { "false" });
            }
        });
    });
    escucha(&id("postal"), "click", |_: Event| {
        if let Some(Err(e)) = con(|a| a.postal()) {
            falla(&format!("{e:?}"));
        }
    });
    escucha(&id("cierra"), "click", |_: Event| id("visor").unchecked_into::<HtmlDialogElement>().close());

    // ---- paseo: con los botones, o dándole clic a Praditos (o a lo que dice) en cualquier parte del recorrido
    for b in ["pasea", "pasea-aqui", "globo"] {
        escucha(&id(b), "click", |_: Event| {
            con(|a| a.empieza_paseo());
        });
    }
    escucha(&id("maqueta"), "click", |e: PointerEvent| {
        con(|a| {
            if a.toca_a_praditos(e.client_x() as f32, e.client_y() as f32) {
                a.empieza_paseo();
            }
        });
    });
    escucha(&id("maqueta"), "pointermove", |e: PointerEvent| {
        if e.pointer_type() == "mouse" {
            con(|a| a.senala(e.client_x() as f32, e.client_y() as f32));
        }
    });
    escucha(&id("maqueta"), "pointerleave", |_: Event| {
        con(|a| a.senala(-1e4, -1e4));
    });
    escucha(&id("salir"), "click", |_: Event| {
        con(|a| a.termina_paseo());
    });
    escucha(&w, "keydown", |e: KeyboardEvent| {
        con(|a| {
            if a.paseo.is_none() {
                if e.code() == "Escape" {
                    a.a_solas(false);
                }
                return;
            }
            let k = tecla(&e);
            a.teclas |= k;
            a.corre = e.shift_key();
            match e.code().as_str() {
                "Space" => {
                    // En un botón, la barra espaciadora debe seguir activándolo.
                    let en_boton = doc().active_element().is_some_and(|x| x.tag_name() == "BUTTON" && x.id() != "salir");
                    if !en_boton {
                        e.prevent_default();
                        a.salta = true;
                    }
                }
                "Escape" => a.termina_paseo(),
                _ if k > 0 => {
                    e.prevent_default();
                    // Al empezar a correr, el foco sale del botón de terminar.
                    if let Some(x) = doc().active_element() {
                        let _ = x.unchecked_into::<HtmlElement>().blur();
                    }
                }
                _ => {}
            }
        });
    });
    escucha(&w, "keyup", |e: KeyboardEvent| {
        con(|a| {
            a.teclas &= !tecla(&e);
            a.corre = e.shift_key();
        });
    });
    escucha(&w, "blur", |_: Event| {
        con(|a| (a.teclas, a.corre) = (0, false));
    });
    // Dedos (o ratón) sobre la maqueta: con uno se mira alrededor, con dos se acerca y se aleja.
    let lienzo = id("maqueta");
    let dedos: std::rc::Rc<RefCell<Vec<(i32, V2)>>> = Default::default();
    let punto = |e: &PointerEvent| v2(e.client_x() as f32, e.client_y() as f32);
    let d = dedos.clone();
    escucha(&lienzo, "pointerdown", move |e: PointerEvent| {
        let mut d = d.borrow_mut();
        d.retain(|x| x.0 != e.pointer_id());
        d.push((e.pointer_id(), punto(&e)));
    });
    let d = dedos.clone();
    escucha(&w, "pointermove", move |e: PointerEvent| {
        let mut d = d.borrow_mut();
        let Some(i) = d.iter().position(|x| x.0 == e.pointer_id()) else { return };
        let (antes, ahora) = (d[i].1, punto(&e));
        let otro = d.iter().find(|x| x.0 != e.pointer_id()).map(|x| x.1);
        d[i].1 = ahora;
        con(|a| {
            let Some(p) = &mut a.paseo else { return };
            match otro {
                Some(o) => p.acerca((antes - o).len().max(20.0) / (ahora - o).len().max(20.0)),
                None => {
                    p.yaw += (ahora.x - antes.x) * 0.0062;
                    p.pitch = (p.pitch + (ahora.y - antes.y) * 0.0042).clamp(-0.12, 1.05);
                }
            }
        });
    });
    for t in ["pointerup", "pointercancel"] {
        let d = dedos.clone();
        escucha(&w, t, move |e: PointerEvent| d.borrow_mut().retain(|x| x.0 != e.pointer_id()));
    }
    let rueda = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(|e: web_sys::WheelEvent| {
        e.prevent_default();
        // Unos navegadores cuentan en puntos y otros en renglones.
        let d = e.delta_y() as f32 * if e.delta_mode() == 0 { 1.0 } else { 30.0 };
        con(|a| {
            if let Some(p) = &mut a.paseo {
                p.acerca((d.clamp(-160.0, 160.0) * if e.ctrl_key() { 0.008 } else { 0.0016 }).exp());
            }
        });
    });
    con(|a| a.rueda = Some(rueda.into_js_value().unchecked_into()));
    // Palanca para el dedo.
    let palanca = id("palanca");
    let mueve = |e: &PointerEvent| {
        let p = id("palanca");
        let r = p.get_bounding_client_rect();
        let m = r.width() as f32 * 0.5;
        let mut d = v2(e.client_x() as f32 - r.left() as f32 - m, e.client_y() as f32 - r.top() as f32 - m) / m;
        if d.len() > 1.0 {
            d = d.norm();
        }
        if let Some(i) = p.first_element_child() {
            estilo(i.unchecked_ref(), "transform", &format!("translate({:.0}px,{:.0}px)", d.x * m * 0.6, d.y * m * 0.6));
        }
        con(|a| a.palanca = v2(d.x, -d.y));
    };
    escucha(&palanca, "pointerdown", move |e: PointerEvent| {
        let _ = id("palanca").set_pointer_capture(e.pointer_id());
        mueve(&e);
    });
    escucha(&palanca, "pointermove", move |e: PointerEvent| {
        if id("palanca").has_pointer_capture(e.pointer_id()) {
            mueve(&e);
        }
    });
    for t in ["pointerup", "pointercancel"] {
        escucha(&palanca, t, |_: Event| {
            if let Some(i) = id("palanca").first_element_child() {
                estilo(i.unchecked_ref(), "transform", "none");
            }
            con(|a| a.palanca = V2::default());
        });
    }
    escucha(&id("brinca"), "pointerdown", |_: Event| {
        con(|a| a.salta = true);
    });
}
