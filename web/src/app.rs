//! La aplicación: une la página con la maqueta en cada cuadro.

use crate::clima::Dato;
use crate::dom::*;
use crate::escena::*;
use crate::gl::{Copia16, copia};
use crate::postal;
use crate::sonido::Sonido;
use mundo::cielo::{self, Clima};
use mundo::mates::*;
use mundo::pelota::{Confeti, Pelota, Suceso};
use mundo::praditos::{ALTO, Gesto};
use mundo::tomas::{self, TOMAS};
use mundo::vida::{self, Cardumen, Mandos, Paseo, SEMILLAS, Terreno, Trafico, piso};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, HtmlElement};

thread_local! {
    pub static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Usa la aplicación si ya está lista. Si está ocupada (un evento dentro de otro), no hace nada.
pub fn con<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

/// Partes de la página que se actualizan seguido.
struct Partes {
    cuerpo: HtmlElement,
    titular: HtmlElement,
    globo: HtmlElement,
    dice: HtmlElement,
    ahora: HtmlElement,
    hora_dice: HtmlElement,
    casas_dice: HtmlElement,
    cuenta: HtmlElement,
    distancia: HtmlElement,
    flecha: HtmlElement,
    losas: Vec<HtmlElement>,
}

/// La cámara que se deja atrás: se mezcla con la nueva mientras dura el cambio.
struct Enlace {
    de: Camara,
    /// Cuánto falta, de 1 a 0, y cuántos segundos toma.
    falta: f32,
    dura: f32,
    /// Cuánto sube a medio camino, para pasar por encima de las casas.
    arco: f32,
}

/// Vigila la fluidez y baja la resolución antes de que se note lento.
struct Ritmo {
    escala: f32,
    /// Hasta dónde volver a subir. Baja cuando algo va lento y se recupera con el tiempo.
    techo: f32,
    tiempos: Vec<f64>,
    buenos: u32,
    saltar: u32,
    fijo: bool,
}

pub struct App {
    pub e: Escena,
    lienzo: HtmlCanvasElement,
    partes: Partes,
    antes: f64,
    /// Cada cuánto late la pantalla, en milisegundos, y cuándo fue el último latido.
    late: f64,
    latido: f64,
    /// La última vez que la persona movió, tocó o bajó algo.
    activa: f64,
    pub t: f32,
    /// Posición de scroll en que cada sección queda centrada, y en la que la dejan los enlaces.
    anclas: Vec<f32>,
    paradas: Vec<f32>,
    p: f32,
    raton: V2,
    pub raton_meta: V2,
    /// Hora elegida; None = la de este momento.
    pub hora: Option<f32>,
    ms: f64,
    pub modo_clima: u8,
    pub dato: Option<Dato>,
    clima: Clima,
    avance: f32,
    pub avance_meta: f32,
    trafico: Trafico,
    pub cardumen: Option<Cardumen>,
    pelota: Pelota,
    confeti: Option<Confeti>,
    pub paseo: Option<Paseo>,
    terreno: Option<Terreno>,
    /// Teclas: 1 adelante, 2 atrás, 4 izquierda, 8 derecha.
    pub teclas: u8,
    pub palanca: V2,
    pub salta: bool,
    pub corre: bool,
    /// Lo que hace la rueda del ratón durante el paseo. Solo se conecta mientras dura.
    pub rueda: Option<js_sys::Function>,
    pub sonido: Option<Sonido>,
    ritmo: Ritmo,
    sereno: bool,
    /// Al entrar y salir del paseo, y al saltar a una sección.
    enlace: Option<Enlace>,
    cam: Camara,
    /// El ratón está sobre Praditos.
    encima: bool,
    toma_dicha: usize,
    segundo: f64,
    aviso: u32,
    /// La página está apagada y solo se ve la maqueta. Guarda la altura del scroll: al bajar de ahí, vuelve.
    pub sola: Option<f64>,
    /// Qué tan apagada está, de 0 a 1, para que la vista se acomode con calma.
    sola_k: f32,
    /// Cuánto se corre la escena en la pantalla por eso. El rótulo se corre igual.
    centra: f32,
    /// Cuándo fue la última vez que la persona movió o tocó algo.
    toque: f32,
    /// Para pruebas y capturas: cámara fija o toma fija.
    pub fija: Option<Camara>,
    pub p_fijo: Option<f32>,
    pub posa: Option<(Option<Gesto>, f32)>,
}

/// 13.5 → "1:30 p. m."
pub fn dice_hora(h: f32) -> String {
    let m = (h * 60.0).round() as i32 % 1440;
    let (h, m) = (m / 60, m % 60);
    let h12 = if h % 12 == 0 { 12 } else { h % 12 };
    format!("{h12}:{m:02}\u{a0}{}\u{a0}m.", if h < 12 { "a." } else { "p." })
}

/// Cuántos puntos dibujar según la pantalla, la calidad y la fluidez.
pub fn medidas(lienzo: &HtmlCanvasElement, calidad: &Calidad, escala: f32) -> Option<(i32, i32)> {
    let (w, h) = (lienzo.client_width() as f32, lienzo.client_height() as f32);
    if w < 1.0 || h < 1.0 {
        return None;
    }
    let dpr = (ventana().device_pixel_ratio() as f32).min(2.0);
    let k = dpr.min((calidad.puntos * 1.0e6 / (w * h)).sqrt()) * escala;
    Some(((w * k) as i32, (h * k) as i32))
}

impl App {
    pub fn new(e: Escena, lienzo: HtmlCanvasElement) -> App {
        let partes = Partes {
            cuerpo: cuerpo(),
            titular: doc().query_selector("#titular .visual").unwrap_throw().unwrap_throw().unchecked_into(),
            globo: id("globo"),
            dice: id("dice"),
            ahora: id("ahora"),
            hora_dice: id("hora-dice"),
            casas_dice: id("casas-dice"),
            cuenta: id("cuenta"),
            distancia: id("distancia"),
            flecha: id("flecha"),
            losas: {
                let l = doc().query_selector_all("section.tramo > .losa").unwrap_throw();
                (0..l.length()).filter_map(|i| l.item(i)).map(|n| n.unchecked_into()).collect()
            },
        };
        let v = tomas::camino(0.0);
        let mut a = App {
            e,
            lienzo,
            partes,
            antes: reloj(),
            late: 16.7,
            latido: reloj(),
            activa: reloj(),
            t: 0.0,
            anclas: Vec::new(),
            paradas: Vec::new(),
            p: 0.0,
            raton: V2::default(),
            raton_meta: V2::default(),
            hora: None,
            ms: js_sys::Date::now(),
            modo_clima: 0,
            dato: None,
            clima: Clima::default(),
            avance: 0.52,
            avance_meta: 0.52,
            trafico: Trafico::default(),
            cardumen: None,
            pelota: Pelota::default(),
            confeti: None,
            paseo: None,
            terreno: None,
            teclas: 0,
            palanca: V2::default(),
            salta: false,
            corre: false,
            rueda: None,
            sonido: None,
            ritmo: Ritmo { escala: 1.0, techo: 1.0, tiempos: Vec::new(), buenos: 0, saltar: 90, fijo: false },
            sereno: cumple("(prefers-reduced-motion: reduce)"),
            enlace: None,
            cam: Camara { ojo: v.ojo, mira: v.mira, fov: v.fov.to_radians(), corre: V2::default(), foco: [0.5, 0.2, 0.0] },
            encima: false,
            toma_dicha: usize::MAX,
            segundo: 0.0,
            aviso: 0,
            sola: None,
            sola_k: 0.0,
            centra: 0.0,
            toque: 0.0,
            fija: None,
            p_fijo: None,
            posa: None,
        };
        a.mide();
        a.p = a.p_meta();
        a
    }

    /// Dónde cae cada sección en el scroll.
    pub fn mide(&mut self) {
        let l = doc().query_selector_all("section.tramo").unwrap_throw();
        let alto = ventana().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0) as f32;
        let y = ventana().scroll_y().unwrap_or(0.0) as f32;
        let fondo = cuerpo().scroll_height() as f32 - alto;
        self.anclas = (0..l.length())
            .map(|i| {
                let r = l.item(i).unwrap_throw().unchecked_into::<HtmlElement>().get_bounding_client_rect();
                if i == 0 { 0.0 } else { (r.top() as f32 + y + r.height() as f32 * 0.5 - alto * 0.5).clamp(0.0, fondo.max(1.0)) }
            })
            .collect();
        // Casi siempre es la misma. Donde la losa corre con la página (el formulario en pantallas chicas), el enlace la
        // deja completa debajo de la cabecera.
        let quieta = |l: &HtmlElement| {
            let estilo = ventana().get_computed_style(l).ok().flatten();
            estilo.and_then(|s| s.get_property_value("position").ok()).is_none_or(|p| p == "sticky")
        };
        self.paradas = self
            .anclas
            .iter()
            .zip(&self.partes.losas)
            .map(|(a, l)| if quieta(l) { *a } else { (l.get_bounding_client_rect().top() as f32 + y - 84.0).clamp(*a, fondo.max(*a)) })
            .collect();
    }

    /// Lleva la página a una sección, justo a la altura en que el recorrido descansa, y la cámara vuela directo hasta ahí.
    pub fn ve_a(&mut self, i: usize) {
        self.mide();
        let Some(y) = self.paradas.get(i) else { return };
        ventana().scroll_to_with_x_and_y(0.0, *y as f64);
        if self.paseo.is_some() || self.fija.is_some() || self.p_fijo.is_some() || (self.p - i as f32).abs() < 0.3 {
            return;
        }
        if !self.sereno {
            let d = (tomas::camino(i as f32).ojo - self.cam.ojo).len();
            self.enlace = Some(Enlace { de: self.cam, falta: 1.0, dura: (0.9 + d / 260.0).min(2.0), arco: (d * 0.20).min(70.0) });
        }
        self.p = i as f32;
    }

    /// Dónde deja la página un enlace a la sección.
    pub fn parada(&self, i: usize) -> f32 {
        self.paradas.get(i).copied().unwrap_or(0.0)
    }

    fn p_meta(&self) -> f32 {
        if let Some(p) = self.p_fijo {
            return p;
        }
        let y = ventana().scroll_y().unwrap_or(0.0) as f32;
        let a = &self.anclas;
        if a.len() < 2 {
            return 0.0;
        }
        let i = a.partition_point(|v| *v <= y).clamp(1, a.len() - 1) - 1;
        i as f32 + sat((y - a[i]) / (a[i + 1] - a[i]).max(1.0))
    }

    pub fn avisa(&mut self, s: &str) {
        let e = id("aviso");
        texto(&e, s);
        clase(&e, "sale", true);
        self.aviso += 1;
        let n = self.aviso;
        luego(1400 + s.len() as i32 * 52, move || {
            con(|a| {
                if a.aviso == n {
                    clase(&id("aviso"), "sale", false);
                }
            });
        });
    }

    // ------------------------------------------------------------ la maqueta sola

    /// Apaga la página y deja solo la maqueta, o la vuelve a encender.
    pub fn a_solas(&mut self, si: bool) {
        if si == self.sola.is_some() {
            return;
        }
        self.sola = si.then(|| ventana().scroll_y().unwrap_or(0.0));
        clase(&self.partes.cuerpo, "solo", si);
        let b = id("ojo");
        for k in ["aria-label", "title"] {
            let _ = b.set_attribute(k, if si { "Mostrar la página" } else { "Ver solo la maqueta" });
        }
        self.despierta();
    }

    /// La persona movió o tocó algo: el ojo se vuelve a ver.
    pub fn despierta(&mut self) {
        self.toque = self.t;
        clase(&self.partes.cuerpo, "quieto", false);
    }

    /// Con la página apagada, basta bajar un poco para que vuelva. Mientras tanto, el ojo se esconde si nadie lo busca.
    fn vigila(&mut self, y: f64) {
        let Some(desde) = self.sola else { return };
        if y > desde + 24.0 {
            self.a_solas(false);
        } else {
            self.sola = Some(desde.min(y));
            clase(&self.partes.cuerpo, "quieto", self.t - self.toque > 3.5);
        }
    }

    // ------------------------------------------------------------ paseo

    /// ¿El punto de la pantalla (en píxeles) cae sobre Praditos?
    pub fn toca_a_praditos(&self, x: f32, y: f32) -> bool {
        let (Some(a), None) = (self.e.actor, &self.paseo) else { return false };
        // En el aire cuenta también la hoja de la que cuelga.
        let (alto, r) = if a.gesto == Gesto::Vuela { (1.0, 1.35) } else { (0.55, 0.72) };
        let (q, w) = self.e.vp.proyecta(a.p + v3(0.0, alto, 0.0));
        if w <= 0.0 {
            return false;
        }
        let (pw, ph) = (self.lienzo.client_width() as f32, self.lienzo.client_height() as f32);
        let c = v2((q.x * 0.5 + 0.5) * pw, (0.5 - q.y * 0.5) * ph);
        // Con margen para el dedo.
        let radio = (r * ph * 0.5 / ((self.cam.fov * 0.5).tan() * w)).max(18.0) + 8.0;
        (c - v2(x, y)).len() < radio
    }

    /// El ratón pasó por encima: Praditos saluda y el cursor avisa que se le puede dar clic.
    pub fn senala(&mut self, x: f32, y: f32) {
        let si = self.toca_a_praditos(x, y);
        if si != self.encima {
            self.encima = si;
            clase(&self.partes.cuerpo, "toca", si);
        }
    }

    /// Empieza el paseo donde está Praditos en ese momento. Si va volando, primero baja en su hoja.
    pub fn empieza_paseo(&mut self) {
        if self.paseo.is_some() {
            return;
        }
        self.a_solas(false);
        self.enlace = Some(Enlace { de: self.cam, falta: 1.0, dura: 1.1, arco: 0.0 });
        let terreno = self.terreno.get_or_insert_with(Terreno::default);
        let i = (self.p.round() as usize).min(TOMAS.len() - 1);
        self.paseo = Some(match self.e.actor {
            // La cámara se acerca por donde ya estaba mirando, así no da la vuelta.
            Some(a) => {
                let d = (a.p - self.cam.ojo).xz();
                Paseo::desde(a.p, a.giro, d.x.atan2(d.y), TOMAS[i].amigo.suelo, terreno, self.avance)
            }
            None => Paseo::new(),
        });
        self.pelota = Pelota::default();
        self.encima = false;
        clase(&self.partes.cuerpo, "toca", false);
        self.teclas = 0;
        self.corre = false;
        if let Some(f) = &self.rueda {
            let _ = self.lienzo.add_event_listener_with_callback("wheel", f);
        }
        clase(&self.partes.cuerpo, "paseando", true);
        id("hud").set_hidden(false);
        let tactil = cumple("(pointer: coarse)");
        texto(
            &id("ayuda"),
            if tactil {
                "Mueva la palanca para correr y arrastre la pantalla para mirar."
            } else {
                "Flechas o WASD para correr, espacio para saltar. Arrastre para mirar."
            },
        );
        clase(&self.partes.globo, "habla", false);
        self.dice_cuenta();
        let _ = id("salir").focus();
        self.avisa("Hay siete semillas doradas en los parques. Encuéntrelas todas y verá algo muy de Yoro.");
    }

    pub fn termina_paseo(&mut self) {
        if self.paseo.take().is_none() {
            return;
        }
        self.enlace = Some(Enlace { de: self.cam, falta: 1.0, dura: 1.1, arco: 0.0 });
        self.palanca = V2::default();
        if let Some(f) = &self.rueda {
            let _ = self.lienzo.remove_event_listener_with_callback("wheel", f);
        }
        clase(&self.partes.cuerpo, "paseando", false);
        id("hud").set_hidden(true);
        self.toma_dicha = usize::MAX;
        // El foco vuelve sin mover la página: el recorrido sigue donde estaba.
        let op = web_sys::FocusOptions::new();
        op.set_prevent_scroll(true);
        let _ = id("abre-mandos").focus_with_options(&op);
    }

    fn dice_cuenta(&self) {
        if let Some(p) = &self.paseo {
            texto(&self.partes.cuenta, &format!("Semillas: {} de {}", p.cuantas(), SEMILLAS.len()));
        }
    }

    pub fn llueven_peces(&mut self) {
        self.cardumen = Some(Cardumen::new(260));
        self.avisa("Lluvia de peces. En el departamento de Yoro se cuenta que pasa cada año, con los primeros aguaceros.");
    }

    // ------------------------------------------------------------ cuadro

    /// Ajusta el lienzo si cambió la pantalla o la fluidez.
    fn tamano(&mut self) {
        let Some((nw, nh)) = medidas(&self.lienzo, &self.e.calidad, self.ritmo.escala) else { return };
        // En celulares la barra del navegador cambia la altura a cada rato: se ignoran cambios chicos.
        if (nw - self.e.ancho).abs() > 2 || (nh - self.e.alto).abs() > (nh / 40).max(2) {
            if (self.lienzo.width(), self.lienzo.height()) != (nw as u32, nh as u32) {
                self.lienzo.set_width(nw as u32);
                self.lienzo.set_height(nh as u32);
            }
            self.e.tamano(nw, nh);
        }
    }

    /// Fija la resolución (para medir).
    pub fn escala_fija(&mut self, k: f32) {
        self.ritmo.escala = k;
        self.ritmo.fijo = true;
    }

    fn mide_ritmo(&mut self, dt: f64) {
        let r = &mut self.ritmo;
        if r.fijo {
            return;
        }
        if r.saltar > 0 {
            r.saltar -= 1;
            return;
        }
        r.tiempos.push(dt);
        if r.tiempos.len() < 45 {
            return;
        }
        // La mediana ignora tropiezos sueltos del navegador; solo cuenta lo que se siente seguido.
        r.tiempos.sort_by(f64::total_cmp);
        let medio = r.tiempos[r.tiempos.len() / 2];
        r.tiempos.clear();
        r.techo = (r.techo + 0.006).min(1.0);
        if medio > 21.0 {
            r.buenos = 0;
            if r.escala > 0.56 {
                r.techo = r.escala * 0.97;
                r.escala = (r.escala * if medio > 34.0 { 0.76 } else { 0.88 }).max(0.55);
                r.saltar = 12;
            } else if medio > 30.0 && self.e.calidad.pasto > 0 {
                self.e.calidad.pasto = 0;
                r.saltar = 12;
            }
        } else if medio < 18.0 && r.escala < r.techo - 0.02 {
            r.buenos += 1;
            if r.buenos > 3 {
                r.buenos = 0;
                r.escala = (r.escala * 1.12).min(r.techo);
                r.saltar = 12;
            }
        }
    }

    fn clima_meta(&self) -> Clima {
        match self.modo_clima {
            1 => Clima { nubes: 0.20, viento: 2.2, rumbo: 25.0, ..Default::default() },
            2 => Clima { nubes: 0.80, viento: 3.2, rumbo: 25.0, ..Default::default() },
            3 => Clima { nubes: 1.0, lluvia: 0.85, viento: 4.5, rumbo: 20.0, mojado: 1.0, ..Default::default() },
            _ => self.dato.as_ref().map(|d| d.clima).unwrap_or_default(),
        }
    }

    /// Fija de una vez la hora y el clima, sin transición (para capturas).
    pub fn asienta(&mut self) {
        self.clima = self.clima_meta();
        self.ms = self.ms_meta();
        self.avance = self.avance_meta;
        self.p = self.p_meta();
    }

    fn ms_meta(&self) -> f64 {
        let hoy = js_sys::Date::now();
        self.hora.map_or(hoy, |h| cielo::a_la_hora(hoy, h))
    }

    /// Cámara del recorrido según el scroll y la forma de la pantalla.
    fn camara(&mut self, dt: f32) -> Camara {
        let meta = self.p_meta();
        if self.sereno {
            self.p = meta.round();
        } else {
            self.p += (meta - self.p) * (1.0 - (-dt * 6.5).exp());
        }
        let v = tomas::camino(self.p);
        let (w, h) = (self.e.ancho.max(1) as f32, self.e.alto.max(1) as f32);
        let asp = w / h;
        // En vertical se abre el lente para que quepa el ancho de la escena.
        let abre = (1.34 / asp).clamp(1.0, 1.72);
        let fov = 2.0 * ((v.fov.to_radians() * 0.5).tan() * abre).atan();
        let ancho = suave(0.85, 1.35, asp);
        let texto_x = -v.lado * 0.30 * ancho;
        // En la portada el árbol queda a la derecha del texto; en vertical, la escena sube para dejar la losa abajo.
        let inicio = 1.0 - suave(0.0, 0.5, self.p);
        let corre = v2(texto_x + 0.13 * inicio * ancho, mezcla(0.26, 0.0, ancho) - 0.15 * inicio * ancho);
        // Sin la página encima no hay a qué dejarle lugar: la escena se va al centro.
        self.sola_k += (if self.sola.is_some() { 1.0 } else { 0.0 } - self.sola_k) * if self.sereno { 1.0 } else { 1.0 - (-dt * 3.0).exp() };
        self.centra = (-0.04 - corre.y) * self.sola_k;
        let corre = corre + v2(0.0, self.centra);
        self.raton = self.raton.lerp(self.raton_meta, 1.0 - (-dt * 3.0).exp());
        let dir = (v.mira - v.ojo).norm();
        let der = dir.cross(V3::ARRIBA).norm();
        let k = (v.mira - v.ojo).len() * 0.012;
        let vaiven = if self.sereno { 0.0 } else { k };
        // Con la maqueta sola pesa menos el ratón, que se quedó en la esquina del ojo, y más el vaivén propio.
        let raton = self.raton * (1.0 - 0.75 * self.sola_k);
        let (x, y) = (raton.x + (0.35 + 0.75 * self.sola_k) * (self.t * 0.21).sin(), raton.y * 0.6 + 0.25 * (self.t * 0.17).cos());
        let ojo = v.ojo + der * (x * vaiven) + V3::ARRIBA * (y * vaiven);
        let ojo = v3(ojo.x, ojo.y.max(piso(ojo.xz()) + 0.7), ojo.z);
        Camara { ojo, mira: v.mira, fov, corre, foco: [0.5 + corre.y * 0.5, 0.15, v.maqueta] }
    }

    fn actor(&mut self, cam: &Camara) -> Actor {
        if let Some(p) = &self.paseo {
            return Actor { p: p.p, giro: p.giro, gesto: p.gesto(), paso: p.paso, fuerza: sat(p.rapidez / vida::CORRE + 0.15), tam: 1.0 };
        }
        let i = (self.p.round() as usize).min(TOMAS.len() - 1);
        let a = &TOMAS[i].amigo;
        let mut p = TOMAS[i].lugar(self.e.ancho < self.e.alto);
        let hacia = cam.ojo - p;
        let mut gesto = a.gesto;
        // De noche, en las gradas y al final del recorrido, se duerme.
        let noche = self.e_noche();
        if noche > 0.85 && matches!(gesto, Gesto::Sentado) {
            gesto = Gesto::Duerme;
        }
        // Saluda un rato y luego descansa. Si le ponen el ratón encima, saluda otra vez.
        if gesto == Gesto::Saluda && (self.t % 11.0) > 6.0 {
            gesto = Gesto::Quieto;
        }
        if self.encima && gesto == Gesto::Quieto {
            gesto = Gesto::Saluda;
        }
        if gesto != Gesto::Vuela {
            p.y = piso(p.xz());
        }
        if gesto == Gesto::Vuela {
            p.y += 0.35 * (self.t * 0.8).sin();
            p.x += 0.4 * (self.t * 0.5).sin();
        }
        let (posa, gira) = self.posa.unwrap_or_default();
        gesto = posa.unwrap_or(gesto);
        Actor { p, giro: gira + a.giro.unwrap_or(hacia.x.atan2(hacia.z) + if gesto == Gesto::Vuela { 0.5 } else { 0.0 }), gesto, paso: 0.0, fuerza: 1.0, tam: 1.0 }
    }

    fn e_noche(&self) -> f32 {
        1.0 - suave(-6.5, 1.5, cielo::sol(self.ms).alto)
    }

    /// La persona hizo algo: la maqueta se dibuja con toda la fluidez.
    pub fn despabila(&mut self) {
        self.activa = reloj();
    }

    /// ¿Toca dibujar en este latido de la pantalla? Si nadie mueve nada, bastan treinta cuadros por segundo: el viento y
    /// las nubes se ven igual y el equipo gasta la mitad. Y en pantallas muy rápidas, uno de cada dos latidos.
    pub fn toca(&mut self, ahora: f64) -> bool {
        self.late += ((ahora - self.latido).clamp(4.0, 34.0) - self.late) * 0.05;
        self.latido = ahora;
        let quieta = self.paseo.is_none() && self.enlace.is_none() && self.cardumen.is_none() && self.sola.is_none() && (self.p_meta() - self.p).abs() < 0.002;
        let cada = if quieta && ahora - self.activa > 2500.0 { 33.3 } else { 13.3 };
        self.fija.is_some() || self.p_fijo.is_some() || ahora - self.antes > cada - self.late * 0.5
    }

    pub fn cuadro(&mut self, ahora: f64) {
        let real = ahora - self.antes;
        self.antes = ahora;
        let dt = (real * 0.001).clamp(0.0, 0.1) as f32;
        self.t += dt;
        // En reposo los cuadros van despacio a propósito: no dicen nada de la fluidez.
        if self.fija.is_none() && self.p_fijo.is_none() && (ahora - self.activa < 2000.0 || self.paseo.is_some()) {
            self.mide_ritmo(real);
        }
        self.tamano();

        // Hora y clima se acercan suave a lo elegido.
        let meta = self.ms_meta();
        let d = meta - self.ms;
        self.ms = if d.abs() < 90_000.0 { meta } else { self.ms + d * (1.0 - (-dt as f64 * 4.5).exp()) };
        let cm = self.clima_meta();
        let k = 1.0 - (-dt * 1.3).exp();
        let mojado = self.clima.mojado + (cm.mojado - self.clima.mojado) * (1.0 - (-dt * if cm.mojado > self.clima.mojado { 0.9 } else { 0.35 }).exp());
        self.clima = Clima { mojado, ..self.clima.mezcla(&cm, k) };
        self.avance += (self.avance_meta - self.avance) * (1.0 - (-dt * 2.6).exp());

        // Paseo
        if self.paseo.is_some() {
            let (t, m) = (self.teclas, self.palanca);
            let b = |n: u8| if t & n > 0 { 1.0f32 } else { 0.0 };
            let mut empuje = v2(b(8) - b(4), b(1) - b(2)) + m;
            if empuje.len() > 1.0 {
                empuje = empuje.norm();
            }
            let salta = std::mem::take(&mut self.salta);
            let (avance, corre) = (self.avance, self.corre);
            let hallo = match (&mut self.paseo, &self.terreno) {
                (Some(p), Some(t)) => p.cuadro(&Mandos { empuje, salta, corre }, dt, t, avance),
                _ => None,
            };
            if let Some(i) = hallo {
                if let Some(s) = &self.sonido {
                    s.premio();
                }
                self.dice_cuenta();
                if self.paseo.as_ref().is_some_and(|p| p.cuantas() == SEMILLAS.len()) {
                    self.llueven_peces();
                } else {
                    self.avisa(SEMILLAS[i].1);
                }
            }
        }

        self.juega(dt);

        let mut cam = match (&self.fija, &self.paseo) {
            (Some(c), _) => *c,
            (None, Some(p)) => {
                let fov = if self.e.ancho < self.e.alto { 1.18 } else { 0.96 };
                Camara { ojo: p.ojo, mira: p.mira, fov: fov + if self.sereno { 0.0 } else { 0.09 * p.prisa }, corre: V2::default(), foco: [0.5, 0.2, 0.0] }
            }
            _ => self.camara(dt),
        };
        if let Some(e) = &mut self.enlace {
            e.falta -= dt / e.dura;
            let (a, k) = (&e.de, sat(e.falta));
            let k = k * k * (3.0 - 2.0 * k);
            cam = Camara {
                ojo: cam.ojo.lerp(a.ojo, k) + v3(0.0, 4.0 * k * (1.0 - k) * e.arco, 0.0),
                mira: cam.mira.lerp(a.mira, k),
                fov: mezcla(cam.fov, a.fov, k),
                corre: cam.corre.lerp(a.corre, k),
                foco: cam.foco,
            };
            if e.falta <= 0.0 {
                self.enlace = None;
            }
        }
        self.cam = cam;

        // Vida
        let luz = cielo::ambiente(self.ms, &self.clima);
        for v in &mut self.e.en_marcha {
            v.clear();
        }
        for (tipo, c) in self.trafico.cuadro(dt) {
            self.e.en_marcha[tipo].push(copia(&M4::coloca(c.p, c.giro, c.tam), c.tinte, 0.0));
        }
        self.e.pluma = self.trafico.plumas;
        self.e.bandada = if self.clima.lluvia > 0.4 {
            Vec::new()
        } else {
            vida::aves(self.t, luz.noche).iter().map(|c| copia(&M4::coloca(c.p, c.giro, c.tam), c.tinte, 0.0)).collect()
        };
        self.e.actor = Some(self.actor(&cam));
        self.e.semillas = self
            .paseo
            .as_ref()
            .map(|p| {
                let t = self.t;
                SEMILLAS
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !p.halladas[*i])
                    .map(|(i, s)| copia(&M4::coloca(s.0.y(piso(s.0) + 0.62 + 0.09 * (t * 2.2 + i as f32).sin()), t * 1.6 + i as f32, 1.9), [1.0; 3], 0.0))
                    .collect()
            })
            .unwrap_or_default();
        if let Some(c) = &mut self.cardumen {
            let centro = self.paseo.as_ref().map(|p| p.p.xz()).unwrap_or_else(|| cam.ojo.lerp(cam.mira, 0.45).xz());
            self.e.cardumen = c.cuadro(dt, centro).iter().map(|m| copia(m, [1.0; 3], 0.0)).collect::<Vec<Copia16>>();
            if c.termino() {
                self.cardumen = None;
                self.e.cardumen.clear();
            }
        }
        if let Some(s) = &mut self.sonido {
            s.cuadro(dt, luz.noche, &self.clima, self.t);
        }

        let titulo = self.titulo();
        self.e.cuadro(&Momento { cam: &cam, luz: &luz, clima: &self.clima, t: self.t, dt, avance: self.avance, titulo });
        self.pagina(ahora, &cam);
    }

    /// La pelota de la cancha y lo que pasa cuando entra.
    fn juega(&mut self, dt: f32) {
        let pasa = match (&self.paseo, &self.terreno) {
            (Some(p), Some(t)) if !p.vuela() => self.pelota.cuadro(dt, p.p, p.vel, t, self.avance),
            _ => Suceso::Nada,
        };
        if let Some(s) = &self.sonido {
            match pasa {
                Suceso::Patada(f) => s.patada(f),
                Suceso::Poste => s.poste(),
                Suceso::Gol(_) => s.gol(),
                Suceso::Nada => {}
            }
        }
        if let Suceso::Gol(i) = pasa {
            self.confeti = Some(Confeti::new(i, self.pelota.goles as u64));
            if let Some(p) = &mut self.paseo {
                p.gol();
            }
            match self.pelota.goles {
                1 => self.avisa("¡Goooool de Praditos!"),
                2 => self.avisa("¡Otro golazo! Uno más y es triplete."),
                3 => self.avisa("¡Triplete de Praditos! Se ganó la pelota de oro."),
                n => self.avisa(&format!("¡Gol! Ya van {n}.")),
            }
        }
        let (m, tinte) = self.pelota.copia();
        self.e.pelota = Some(copia(&m, tinte, 0.0));
        self.e.confeti.clear();
        if let Some(c) = &mut self.confeti {
            self.e.confeti.extend(c.cuadro(dt).iter().map(|(m, k)| copia(m, *k, 0.0)));
            if c.termino() {
                self.confeti = None;
            }
        }
    }

    /// El rótulo del paisaje ocupa el lugar que la página le reserva.
    fn titulo(&self) -> Option<([f32; 4], f32)> {
        if self.paseo.is_some() || self.fija.is_some() || self.p > 0.9 {
            return None;
        }
        let r = self.partes.titular.get_bounding_client_rect();
        let (w, h) = (self.lienzo.client_width() as f64, self.lienzo.client_height() as f64);
        let x = |v: f64| (v / w * 2.0 - 1.0) as f32;
        let y = |v: f64| (1.0 - v / h * 2.0) as f32 + self.centra;
        Some(([x(r.left()), y(r.bottom()), x(r.right()), y(r.top())], 1.0 - suave(0.25, 0.7, self.p)))
    }

    // ------------------------------------------------------------ página

    fn pagina(&mut self, ahora: f64, cam: &Camara) {
        let y = ventana().scroll_y().unwrap_or(0.0);
        let alto = self.lienzo.client_height() as f64;
        clase(&self.partes.cuerpo, "bajo", y > alto * 0.45);
        self.vigila(y);
        // En la última sección hay un formulario: en celular se le deja libre la esquina.
        clase(&self.partes.cuerpo, "llenando", self.p > TOMAS.len() as f32 - 1.6);
        self.globo(cam);
        if let Some(p) = &self.paseo {
            if let Some((_, s)) = p.siguiente() {
                let d = s - p.p.xz();
                let ade = v2(p.yaw.sin(), p.yaw.cos());
                let giro = d.dot(v2(-ade.y, ade.x)).atan2(d.dot(ade));
                estilo(&self.partes.flecha, "transform", &format!("rotate({giro:.2}rad)"));
                texto(&self.partes.distancia, &format!("La más cercana está a {} m", d.len().round()));
            } else {
                estilo(&self.partes.flecha, "transform", "scale(0)");
                texto(&self.partes.distancia, "¡Las encontró todas!");
            }
        }
        if ahora - self.segundo < 250.0 {
            return;
        }
        self.segundo = ahora;
        let h = cielo::hora_local(self.ms);
        texto(&self.partes.hora_dice, &dice_hora(h));
        texto(&self.partes.casas_dice, &format!("{}\u{a0}%", (self.avance_meta * 100.0).round()));
        let dice = if self.hora.is_none() && self.modo_clima == 0 {
            match &self.dato {
                Some(d) => format!("Ahora en El Progreso: {}, {}\u{a0}°C y {}. Así se ve la maqueta.", dice_hora(h), d.grados.round(), d.dice),
                None => format!("Ahora en El Progreso: {}. La maqueta lleva la misma luz.", dice_hora(h)),
            }
        } else {
            let c = ["", ", con cielo claro", ", con nubes", ", con lluvia"][self.modo_clima as usize & 3];
            // «a. m.» ya trae su punto.
            format!("La maqueta muestra las {}{c}{}", dice_hora(h), if c.is_empty() { "" } else { "." }).replace("las 1:", "la 1:")
        };
        texto(&self.partes.ahora, &dice);
    }

    /// Coloca lo que dice Praditos junto a su cabeza, cuando la cámara descansa.
    fn globo(&mut self, cam: &Camara) {
        let g = &self.partes.globo;
        let i = self.p.round() as usize;
        let quieta = (self.p - i as f32).abs() < 0.17 && self.paseo.is_none() && self.enlace.is_none() && self.fija.is_none() && self.sola.is_none();
        let Some(a) = self.e.actor.filter(|_| quieta) else {
            clase(g, "habla", false);
            return;
        };
        if self.toma_dicha != i {
            self.toma_dicha = i;
            texto(&self.partes.dice, if a.gesto == Gesto::Duerme { "Zzz…" } else { TOMAS[i].dice });
        }
        let cab = a.p + v3(0.0, if matches!(a.gesto, Gesto::Sentado | Gesto::Duerme) { ALTO - 0.05 } else { ALTO + 0.05 }, 0.0);
        let cab = if a.gesto == Gesto::Vuela { a.p + v3(0.0, 0.55, 0.0) } else { cab };
        let (q, w) = self.e.vp.proyecta(cab);
        let (pw, ph) = (self.lienzo.client_width() as f32, self.lienzo.client_height() as f32);
        let (x, y) = ((q.x * 0.5 + 0.5) * pw, (0.5 - q.y * 0.5) * ph);
        let (gw, gh) = (g.offset_width() as f32, g.offset_height() as f32);
        // Un poco a la derecha de la cabeza, sin salirse de la pantalla.
        let lado = (ph / (cab - cam.ojo).len().max(0.5) * 0.20).clamp(8.0, 70.0);
        let gx = (x + lado).min(pw - gw - 14.0).max(14.0);
        let gy = y - gh - 4.0;
        // Tampoco debe tapar el texto de la sección.
        let libre = self.partes.losas.get(i).is_none_or(|l| {
            let r = l.get_bounding_client_rect();
            let (a, b, c, d) = (r.left() as f32 - 8.0, r.top() as f32 - 6.0, r.right() as f32 + 8.0, r.bottom() as f32);
            gx + gw < a || gx > c || gy + gh < b || gy > d
        });
        let cabe = libre && w > 0.0 && x > 8.0 && x < pw - 8.0 && gy > 62.0 && y < ph - 40.0;
        clase(g, "habla", cabe);
        if cabe {
            estilo(g, "transform", &format!("translate({gx:.1}px,{gy:.1}px)"));
        }
    }

    /// Dibuja la vista actual en grande, sin textos, y la enmarca.
    pub fn postal(&mut self) -> Result<(), JsValue> {
        let (w, h) = (self.e.ancho, self.e.alto);
        let (fw, fh) = if w >= h { (1600, 1000) } else { (1080, 1350) };
        self.lienzo.set_width(fw as u32);
        self.lienzo.set_height(fh as u32);
        self.e.tamano(fw, fh);
        let luz = cielo::ambiente(self.ms, &self.clima);
        let cam = Camara { corre: V2::default(), ..self.cam };
        self.e.cuadro(&Momento { cam: &cam, luz: &luz, clima: &self.clima, t: self.t, dt: 0.0, avance: self.avance, titulo: None });
        let op = js_sys::Object::new();
        for (k, v) in [("day", "numeric"), ("month", "long"), ("year", "numeric"), ("timeZone", "America/Tegucigalpa")] {
            js_sys::Reflect::set(&op, &k.into(), &v.into())?;
        }
        let fecha: String = js_sys::Date::new(&self.ms.into()).to_locale_date_string("es-HN", &op).into();
        let r = postal::enmarca(&self.lienzo, &format!("{fecha}, {}", dice_hora(cielo::hora_local(self.ms))));
        // El siguiente cuadro vuelve al tamaño normal.
        self.lienzo.set_width(w as u32);
        self.lienzo.set_height(h as u32);
        self.e.tamano(w, h);
        self.ritmo.saltar = 20;
        r
    }
}
