//! La escena: arma la maqueta por pasos y la dibuja en cada cuadro.

use crate::aviso;
use crate::gl::*;
use mundo::arboles::{self, Arbol};
use mundo::casas::{self, Copia};
use mundo::cielo::{Ambiente, Clima};
use mundo::malla::*;
use mundo::mates::*;
use mundo::praditos::{self, Animacion, Gesto};
use mundo::{letreros, lindero, paisaje, parque, pelota, portico, relieve, rotulo, texturas, trazado, vida};
use wasm_bindgen::prelude::*;
use web_sys::{WebGlBuffer, WebGlFramebuffer, WebGlTexture};

macro_rules! glsl {
    ($n:literal) => {
        include_str!(concat!("shaders/", $n))
    };
}

/// Cuánto dibujar según el equipo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calidad {
    pub hojas: f32,
    pub sombra: i32,
    pub muestras: i32,
    pub mapa: i32,
    /// Millones de puntos como máximo.
    pub puntos: f32,
    /// Briznas de césped por lado de la rejilla.
    pub pasto: i32,
    /// Capas de pelo de Praditos cuando está cerca.
    pub pelo: usize,
}

impl Calidad {
    pub const ALTA: Calidad = Calidad { hojas: 1.0, sombra: 2048, muestras: 4, mapa: 2048, puntos: 2.6, pasto: 200, pelo: 14 };
    pub const MEDIA: Calidad = Calidad { hojas: 0.6, sombra: 1536, muestras: 4, mapa: 2048, puntos: 1.3, pasto: 120, pelo: 9 };
    pub const BAJA: Calidad = Calidad { hojas: 0.38, sombra: 1024, muestras: 2, mapa: 1024, puntos: 0.75, pasto: 0, pelo: 6 };
}

#[derive(Clone, Copy, Debug)]
pub struct Camara {
    pub ojo: V3,
    pub mira: V3,
    pub fov: f32,
    /// Corrimiento del centro de la imagen, para dejarle lugar al texto.
    pub corre: V2,
    /// Franja nítida del efecto maqueta: centro, medio ancho y fuerza.
    pub foco: [f32; 3],
}

/// Praditos: dónde está y qué hace.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub p: V3,
    pub giro: f32,
    pub gesto: Gesto,
    pub paso: f32,
    pub fuerza: f32,
    pub tam: f32,
}

/// Lo que cambia de un cuadro a otro.
pub struct Momento<'a> {
    pub cam: &'a Camara,
    pub luz: &'a Ambiente,
    pub clima: &'a Clima,
    pub t: f32,
    pub dt: f32,
    /// Qué tan construida está la residencial, de 0 a 1.
    pub avance: f32,
    /// Lugar del rótulo en la pantalla (x0, y0, x1, y1 de −1 a 1) y su opacidad.
    pub titulo: Option<([f32; 4], f32)>,
}

macro_rules! programas {
    ($($n:ident),+) => {
        struct Programas { $($n: Programa),+ }
        impl Programas { fn todos(&self) -> Vec<&Programa> { vec![$(&self.$n),+] } }
    };
}
programas!(objeto, objeto_s, pelo, suelo, hoja, hoja_s, pasto, cielo, monte, titulo, hilo, tela, gota, luciernaga, mapa, alturas, alturas_h, baja, sube, rayos, fin);

struct Sombra {
    tex: WebGlTexture,
    fbo: [WebGlFramebuffer; 2],
    res: i32,
    vistas: [M4; 2],
    dir: [V3; 2],
    texel: f32,
    avance: f32,
}

struct Planta {
    m: Copia16,
    c: V3,
    r: f32,
}

/// Plantas iguales repartidas por el terreno: comparten geometría y cada una se simplifica según su distancia.
struct Grupo {
    tronco: Option<Capa>,
    hojas: Option<Capa>,
    plantas: Vec<Planta>,
    bufer: WebGlBuffer,
    color: [f32; 3],
    /// Copias por nivel en la pasada actual.
    n: [i32; 3],
}

/// Desde dónde y cómo se mira en una pasada.
struct Pasada {
    planos: [[f32; 4]; 6],
    ojo: V3,
    foco: f32,
    /// Detalle parejo para todas, sin importar la distancia (sombra lejana).
    fijo: Option<f32>,
}

/// Filas del bloque del plano, las mismas que dice `plano.glsl`.
const PLANO: usize = 640;

/// Un paso del armado: lo que se le dice a la persona y lo que se hace.
pub type Paso = (&'static str, fn(&mut Escena));

pub const PASOS: [Paso; 13] = [
    ("Mezclando colores", Escena::paso_texturas),
    ("Trazando las calles", Escena::paso_suelo),
    ("Levantando la montaña", Escena::paso_montes),
    ("Creciendo el árbol grande", Escena::paso_arbol),
    ("Sembrando árboles", Escena::paso_arboles),
    ("Plantando jardines", Escena::paso_jardines),
    ("Construyendo casas", Escena::paso_casas),
    ("Armando los parques", Escena::paso_parque),
    ("Levantando el muro", Escena::paso_muro),
    ("Despertando a Praditos", Escena::paso_praditos),
    ("Poniéndole la gorra", Escena::paso_praditos),
    ("Peinándole la cola", Escena::paso_praditos),
    ("Encendiendo las luces", Escena::paso_mapa),
];

pub struct Escena {
    pub gl: Gl,
    pub calidad: Calidad,
    p: Programas,
    bloque: Bloque,
    sombra: Sombra,
    objetos: Vec<Dibujo>,
    grupos: Vec<Grupo>,
    suelo: Option<Dibujo>,
    montes: Option<Dibujo>,
    plumas: Option<Dibujo>,
    /// Lo que se dibuja con transparencia: cables y alambres.
    hilos: Option<Hilos>,
    telas: Option<Dibujo>,
    /// Hilos de los parques que esperan a que se junten con los del muro.
    sueltos: Vec<lindero::Hilo>,
    velos: Malla,
    autos: Vec<Dibujo>,
    peces: Option<Dibujo>,
    aves: Option<Dibujo>,
    /// Praditos: cada pieza con la parte del cuerpo que sigue, si va a ras y si lleva capas de pelo.
    praditos: Vec<(usize, bool, bool, Dibujo)>,
    /// Cuántas tandas suyas van.
    tandas: usize,
    /// Cuántas capas de pelo se dibujan en este cuadro.
    capas: usize,
    anima: Animacion,
    /// Cuánto se dobla la cola en este cuadro.
    cola: [f32; 2],
    hoja_vuelo: Option<Dibujo>,
    semilla: Option<Dibujo>,
    balon: Option<Dibujo>,
    papel: Option<Dibujo>,
    muestras: Option<Muestras>,
    hdr: Option<Lienzo>,
    cadena: Vec<Lienzo>,
    rayos: Option<Lienzo>,
    texturas: Vec<WebGlTexture>,
    vacio: web_sys::WebGlVertexArrayObject,
    pub ancho: i32,
    pub alto: i32,
    anis: f32,
    avisa: bool,
    pub vp: M4,
    nubes_m: f32,
    tiempo: f32,
    cuadros: u32,
    barrio: Option<casas::Barrio>,
    pub actor: Option<Actor>,
    /// Vehículos en marcha: lugar, rumbo y color por tipo.
    pub en_marcha: [Vec<Copia16>; 3],
    /// Qué tan levantada está cada tranca: salida y entrada.
    pub pluma: [f32; 2],
    pub cardumen: Vec<Copia16>,
    pub bandada: Vec<Copia16>,
    pub semillas: Vec<Copia16>,
    pub pelota: Option<Copia16>,
    pub confeti: Vec<Copia16>,
    /// Para medir: 1 sombras, 2 hojas en sombra, 4 objetos, 8 suelo, 16 césped, 32 hojas, 64 cielo, 128 cables, 256 montes, 512 pelo.
    pub omite: u32,
}

fn copias(v: &[Copia]) -> Vec<Copia16> {
    v.iter().map(|c| copia(&M4::coloca(c.p, c.giro, c.tam), c.tinte, c.orden)).collect()
}

fn planos(m: &M4) -> [[f32; 4]; 6] {
    let m = &m.0;
    let f = |i: usize| [m[i], m[4 + i], m[8 + i], m[12 + i]];
    let w = f(3);
    std::array::from_fn(|k| {
        let (a, s) = (f(k / 2), if k % 2 == 0 { 1.0 } else { -1.0 });
        let p = [w[0] + s * a[0], w[1] + s * a[1], w[2] + s * a[2], w[3] + s * a[3]];
        let l = v3(p[0], p[1], p[2]).len().max(1e-9);
        p.map(|x| x / l)
    })
}

fn toca(p: &[[f32; 4]; 6], c: V3, r: f32) -> bool {
    r > 1e8 || p.iter().all(|p| p[0] * c.x + p[1] * c.y + p[2] * c.z + p[3] > -r)
}

impl Grupo {
    fn new(gl: &Gl, tronco: Option<Capa>, hojas: Option<Capa>, copias: &[Copia], alto: f32, radio: f32, color: [f32; 3]) -> Grupo {
        let plantas = copias
            .iter()
            .map(|c| Planta {
                m: copia(&M4::coloca(c.p, c.giro, c.tam), c.tinte, c.orden),
                c: c.p + v3(0.0, alto * 0.5 * c.tam, 0.0),
                r: (alto * 0.5).max(radio) * 1.12 * c.tam,
            })
            .collect();
        Grupo { tronco, hojas, plantas, bufer: gl.create_buffer().unwrap_throw(), color, n: [0; 3] }
    }

    /// Escoge las plantas visibles, decide el detalle de cada una y sube la lista.
    fn elige(&mut self, gl: &Gl, p: &Pasada, lista: &mut [Vec<Copia16>; 3]) {
        for l in lista.iter_mut() {
            l.clear();
        }
        for q in &self.plantas {
            if !toca(&p.planos, q.c, q.r) {
                continue;
            }
            let f = match p.fijo {
                Some(f) => {
                    if q.r < 1.2 {
                        continue;
                    }
                    f
                }
                None => {
                    let s = q.r / (q.c - p.ojo).len().max(0.1) * p.foco;
                    if s < 0.004 {
                        continue;
                    }
                    (s * 2.0).clamp(0.05, 1.0)
                }
            };
            let mut m = q.m;
            m[15] += 2.0 * (f * 64.0).round().max(1.0);
            lista[if f > 0.5 {
                0
            } else if f > 0.2 {
                1
            } else {
                2
            }]
            .push(m);
        }
        self.n = [0, 1, 2].map(|i| lista[i].len() as i32);
        let (a, b) = lista.split_at_mut(1);
        a[0].append(&mut b[0]);
        a[0].append(&mut b[1]);
        if !a[0].is_empty() {
            sube_copias(gl, &self.bufer, &a[0]);
        }
    }

    fn pinta(&self, gl: &Gl, c: &Capa) {
        let mut desde = 0;
        for (i, n) in self.n.into_iter().enumerate() {
            if n > 0 {
                c.pinta(gl, &self.bufer, i, desde, n);
            }
            desde += n;
        }
    }
}

impl Escena {
    pub fn new(gl: Gl, calidad: Calidad) -> Result<Escena, String> {
        let mut color = false;
        for e in ["EXT_color_buffer_float", "EXT_color_buffer_half_float"] {
            color |= matches!(gl.get_extension(e), Ok(Some(_)));
        }
        if !color {
            return Err("esta tarjeta gráfica no permite dibujar con color de alta precisión".into());
        }
        let _ = gl.get_extension("OES_texture_float_linear");
        let avisa = matches!(gl.get_extension("KHR_parallel_shader_compile"), Ok(Some(_)));
        let anis = match gl.get_extension("EXT_texture_filter_anisotropic") {
            Ok(Some(_)) => gl.get_parameter(0x84FF).ok().and_then(|v| v.as_f64()).unwrap_or(1.0).min(8.0) as f32,
            _ => 1.0,
        };
        let c = glsl!("comun.glsl");
        let l = glsl!("luz.glsl");
        let pl = glsl!("plano.glsl");
        let vo = [c, glsl!("objeto.vert")];
        let vh = [c, glsl!("hoja.vert")];
        let vl = [c, "#define VERTICE\n#define LUZ\n", l, glsl!("hoja.vert")];
        let vq = [c, glsl!("pantalla.vert")];
        let p = Programas {
            objeto: Programa::new(&gl, "objeto", &vo, &[c, l, glsl!("objeto.frag")]),
            objeto_s: Programa::new(&gl, "objeto_s", &vo, &[c, glsl!("sombra.frag")]),
            pelo: Programa::new(&gl, "pelo", &[c, "#define VERTICE\n", l, glsl!("pelo.vert")], &[c, l, glsl!("pelo.frag")]),
            suelo: Programa::new(&gl, "suelo", &[c, glsl!("suelo.vert")], &[c, l, pl, glsl!("cesped.glsl"), glsl!("suelo.frag")]),
            hoja: Programa::new(&gl, "hoja", &vl, &[c, glsl!("hoja.frag")]),
            hoja_s: Programa::new(&gl, "hoja_s", &vh, &[c, glsl!("sombra_hoja.frag")]),
            pasto: Programa::new(&gl, "pasto", &[c, "#define VERTICE\n", l, pl, glsl!("cesped.glsl"), glsl!("pasto.vert")], &[c, glsl!("pasto.frag")]),
            cielo: Programa::new(&gl, "cielo", &[c, glsl!("cielo.vert")], &[c, glsl!("cielo.frag")]),
            monte: Programa::new(&gl, "monte", &[c, glsl!("monte.vert")], &[c, l, glsl!("monte.frag")]),
            titulo: Programa::new(&gl, "titulo", &[c, glsl!("titulo.vert")], &[c, glsl!("titulo.frag")]),
            hilo: Programa::new(&gl, "hilo", &[c, glsl!("hilo.vert")], &[c, glsl!("hilo.frag")]),
            tela: Programa::new(&gl, "tela", &vo, &[c, glsl!("tela.frag")]),
            gota: Programa::new(&gl, "gota", &[c, glsl!("gota.vert")], &[c, glsl!("gota.frag")]),
            luciernaga: Programa::new(&gl, "luciernaga", &[c, glsl!("luciernaga.vert")], &[c, glsl!("luciernaga.frag")]),
            mapa: Programa::new(&gl, "mapa", &vq, &[c, pl, glsl!("mapa.frag")]),
            alturas: Programa::new(&gl, "alturas", &vo, &[c, glsl!("alturas.frag")]),
            alturas_h: Programa::new(&gl, "alturas_h", &vh, &[c, glsl!("alturas_hoja.frag")]),
            baja: Programa::new(&gl, "baja", &vq, &[c, glsl!("baja.frag")]),
            sube: Programa::new(&gl, "sube", &vq, &[c, glsl!("sube.frag")]),
            rayos: Programa::new(&gl, "rayos", &vq, &[c, glsl!("rayos.frag")]),
            fin: Programa::new(&gl, "fin", &vq, &[c, glsl!("final.frag")]),
        };
        let sombra = Escena::crea_sombra(&gl, calidad.sombra);
        let bloque = Bloque::new(&gl, 132, 0);
        // El plano no cambia: se sube una vez y lo leen el mapa, el suelo y el césped.
        Bloque::new(&gl, PLANO * 4, 1).pon(&gl, &Escena::plano());
        let vacio = gl.create_vertex_array().unwrap_throw();
        gl.enable(Gl::DEPTH_TEST);
        gl.depth_func(Gl::LEQUAL);
        Ok(Escena {
            gl,
            calidad,
            p,
            bloque,
            sombra,
            objetos: Vec::new(),
            grupos: Vec::new(),
            suelo: None,
            montes: None,
            plumas: None,
            hilos: None,
            telas: None,
            sueltos: Vec::new(),
            velos: Malla::new(),
            autos: Vec::new(),
            peces: None,
            aves: None,
            praditos: Vec::new(),
            tandas: 0,
            capas: 0,
            anima: Animacion::default(),
            cola: [0.0; 2],
            hoja_vuelo: None,
            semilla: None,
            balon: None,
            papel: None,
            muestras: None,
            hdr: None,
            cadena: Vec::new(),
            rayos: None,
            texturas: Vec::new(),
            vacio,
            ancho: 0,
            alto: 0,
            anis,
            avisa,
            vp: M4::ID,
            nubes_m: 0.0,
            tiempo: 0.0,
            cuadros: 0,
            barrio: None,
            actor: None,
            en_marcha: Default::default(),
            pluma: [0.0; 2],
            cardumen: Vec::new(),
            bandada: Vec::new(),
            semillas: Vec::new(),
            pelota: None,
            confeti: Vec::new(),
            omite: 0,
        })
    }

    fn crea_sombra(gl: &Gl, res: i32) -> Sombra {
        let tex = gl.create_texture().unwrap_throw();
        gl.active_texture(Gl::TEXTURE3);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&tex));
        gl.tex_storage_3d(Gl::TEXTURE_2D_ARRAY, 1, Gl::DEPTH_COMPONENT24, res, res, 2);
        ajusta(gl, Gl::TEXTURE_2D_ARRAY, Gl::LINEAR, Gl::LINEAR, Gl::CLAMP_TO_EDGE);
        gl.tex_parameteri(Gl::TEXTURE_2D_ARRAY, Gl::TEXTURE_COMPARE_MODE, Gl::COMPARE_REF_TO_TEXTURE as i32);
        gl.tex_parameteri(Gl::TEXTURE_2D_ARRAY, Gl::TEXTURE_COMPARE_FUNC, Gl::LEQUAL as i32);
        let fbo = [0, 1].map(|c| {
            let f = gl.create_framebuffer().unwrap_throw();
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&f));
            gl.framebuffer_texture_layer(Gl::FRAMEBUFFER, Gl::DEPTH_ATTACHMENT, Some(&tex), 0, c);
            gl.draw_buffers(&js_sys::Array::of1(&JsValue::from(Gl::NONE)));
            gl.read_buffer(Gl::NONE);
            f
        });
        Sombra { tex, fbo, res, vistas: [M4::ID; 2], dir: [V3::CERO; 2], texel: 0.05, avance: -1.0 }
    }

    /// ¿Terminaron de compilarse los sombreadores? Permite esperar sin congelar la página.
    pub fn compilada(&self) -> bool {
        self.p.todos().iter().all(|p| p.lista(&self.gl, self.avisa))
    }

    pub fn revisa(&self) -> Result<(), String> {
        self.p.todos().iter().try_for_each(|p| p.revisa(&self.gl))
    }

    // ------------------------------------------------------------ armado por pasos

    fn paso_texturas(&mut self) {
        let gl = &self.gl;
        let n = 256;
        self.texturas.push(textura_8(gl, 0, n, n, Gl::RGBA, Gl::RGBA, &texturas::ruido(n as usize), Gl::REPEAT, self.anis.min(4.0)));
        let n = 512;
        self.texturas.push(textura_8(gl, 4, n, n, Gl::RGBA, Gl::RGBA, &texturas::hojas(n as usize), Gl::CLAMP_TO_EDGE, 1.0));
        let (w, h) = (2048, 432);
        self.texturas.push(textura_8(gl, 5, w, h, Gl::R8, Gl::RED, &rotulo::textura(w as usize, h as usize), Gl::CLAMP_TO_EDGE, self.anis));
        let (w, h) = (letreros::ANCHO as i32, letreros::ALTO as i32);
        self.texturas.push(textura_8(gl, 11, w, h, Gl::R8, Gl::RED, &letreros::textura(), Gl::CLAMP_TO_EDGE, self.anis));
        // El aviso de la jardinera solo se lee de cerca: se escribe cuando la página ya está lista.
        self.texturas.push(textura_8(gl, 12, 1, 1, Gl::R8, Gl::RED, &[0], Gl::CLAMP_TO_EDGE, 1.0));
    }

    pub fn paso_aviso(&mut self) {
        let t = aviso::textura(&self.gl, 12, self.anis);
        self.texturas.push(t);
    }

    fn paso_suelo(&mut self) {
        let mut m = Malla::new();
        let k = pinta(0, 1.0, Mat::Tierra);
        let c = trazado::PLAZA;
        // Parche fino donde está la colina del árbol grande; alrededor, cuadros grandes.
        let (px, pz, lado) = (((c.x / 8.0).round() - 6.0) * 8.0, ((c.y / 8.0).round() - 6.0) * 8.0, 96.0f32);
        // Los parches finos van primero y apenas encima: así lo que tapan no se calcula dos veces.
        const ENCIMA: f32 = 0.004;
        let mut rejilla = |x0: f32, z0: f32, x1: f32, z1: f32, nx: usize, nz: usize, sube: f32, hueco: Option<[f32; 4]>| {
            let b = m.v.len() as u32;
            for j in 0..=nz {
                for i in 0..=nx {
                    let p = v2(mezcla(x0, x1, i as f32 / nx as f32), mezcla(z0, z1, j as f32 / nz as f32));
                    let h = trazado::altura;
                    let e = 0.25;
                    let n = v3(h(p - v2(e, 0.0)) - h(p + v2(e, 0.0)), 2.0 * e, h(p - v2(0.0, e)) - h(p + v2(0.0, e))).norm();
                    m.vert(p.y(h(p) + sube), n, p, k, 1.0);
                }
            }
            let (dx, dz) = ((x1 - x0) / nx as f32, (z1 - z0) / nz as f32);
            for j in 0..nz as u32 {
                for i in 0..nx as u32 {
                    let (x, z) = (x0 + dx * i as f32, z0 + dz * j as f32);
                    if hueco.is_some_and(|h| x >= h[0] && z >= h[1] && x + dx <= h[2] && z + dz <= h[3]) {
                        continue;
                    }
                    let a = b + j * (nx as u32 + 1) + i;
                    let f = nx as u32 + 1;
                    m.tri(a, a + f, a + f + 1);
                    m.tri(a, a + f + 1, a + 1);
                }
            }
        };
        // El más fino, en las terrazas de las gradas; otro en el parque que sube hacia el muro norte.
        let r = 17.0;
        rejilla(c.x - r, c.y - r, c.x + r, c.y + r, 170, 170, ENCIMA, None);
        rejilla(-150.0, -238.0, -52.0, -182.0, 98, 56, ENCIMA, None);
        let r = r - 0.5;
        rejilla(px, pz, px + lado, pz + lado, 192, 192, 0.0, Some([c.x - r, c.y - r, c.x + r, c.y + r]));
        let g = 9000.0;
        rejilla(-g, -g, g, pz, 24, 14, 0.0, None);
        rejilla(-g, pz + lado, g, g, 24, 14, 0.0, None);
        rejilla(-g, pz, px, pz + lado, 14, 2, 0.0, None);
        rejilla(px + lado, pz, g, pz + lado, 14, 2, 0.0, None);
        self.suelo = Some(sube_malla(&self.gl, &m, &[]));
    }

    fn paso_montes(&mut self) {
        self.montes = Some(sube_malla(&self.gl, &relieve::montes(if self.calidad.hojas > 0.5 { 1.0 } else { 0.7 }), &[]));
    }

    fn siembra(&mut self, a: &Arbol, c: &[Copia], color: [f32; 3]) {
        if c.is_empty() {
            return;
        }
        let gl = &self.gl;
        let (t, h) = (Capa::malla(gl, &a.tronco, a.cortes), Capa::hojas(gl, &a.hojas));
        self.grupos.push(Grupo::new(gl, Some(t), Some(h), c, a.alto, a.radio, color));
    }

    fn paso_arbol(&mut self) {
        let a = arboles::arbol_grande(self.calidad.hojas);
        let p = trazado::ARBOL;
        let (p, giro) = (p.y(trazado::altura(p) - 0.12), 2.1);
        self.siembra(&a, &[Copia { p, giro, tam: 1.0, tinte: [1.0; 3], orden: 0.0 }], [0.086, 0.136, 0.036]);
        let mut o = lindero::Piezas::new();
        o.en(M4::coloca(p, giro, 1.0), |o| o.pon(arboles::guirnalda(&a)));
        self.objetos.push(sube_malla(&self.gl, &o.m, &[]));
        self.sueltos.extend(o.hilos);
    }

    fn paso_arboles(&mut self) {
        let q = self.calidad.hojas;
        let planta = |i: usize, tam: f32| {
            let (p, _) = trazado::ARBOLES[i];
            Copia { p: p.y(-0.1), giro: i as f32 * 1.9, tam, tinte: [1.0; 3], orden: 0.0 }
        };
        // El de la esquina sur y el del redondel tienen su propia forma; los demás comparten una, girada y de otro tamaño.
        let c: Vec<Copia> = (0..trazado::ARBOLES.len()).filter(|i| *i != 1 && *i != 4).map(|i| planta(i, trazado::ARBOLES[i].1 / 11.8)).collect();
        self.siembra(&arboles::arbol_mayor(11, q), &c, [0.090, 0.136, 0.038]);
        self.siembra(&arboles::arbol_ralo(q), &[planta(1, 1.0)], [0.108, 0.128, 0.040]);
        self.siembra(&arboles::arbol_redondel(q), &[Copia { p: trazado::REDONDEL.0.y(0.05), ..planta(4, 1.0) }], [0.090, 0.138, 0.036]);
        let b = paisaje::bosque();
        for k in 0..3usize {
            let c: Vec<Copia> = b.iter().skip(k).step_by(3).copied().collect();
            self.siembra(&arboles::arbol_bosque(70 + k as u64), &c, [0.060, 0.102, 0.029]);
        }
    }

    fn paso_jardines(&mut self) {
        let q = self.calidad.hojas;
        let barrio = casas::barrio();
        let mut jardin = paisaje::siembra();
        jardin.extend(&barrio.arboles);
        for k in 0..3usize {
            let c: Vec<Copia> = jardin.iter().skip(k).step_by(3).copied().collect();
            self.siembra(&arboles::arbol_jardin(5 + k as u64 * 3, q.max(0.55)), &c, [0.092, 0.146, 0.040]);
        }
        // Setos, matas de jardín y flores.
        let (mut verdes, mut flores) = parque::arbustos();
        verdes.extend(&barrio.matas);
        flores.extend(&barrio.flores);
        let gl = self.gl.clone();
        let mut mata = |semilla: u64, n: usize, figura: u8, tam: f32, c: &[Copia], color: [f32; 3]| {
            let h = Capa::hojas(&gl, &arboles::arbusto(semilla, n, figura, tam));
            self.grupos.push(Grupo::new(&gl, None, Some(h), c, 0.9, 0.5, color));
        };
        mata(3, 90, 1, 0.27, &verdes, [0.082, 0.128, 0.034]);
        let base: Vec<Copia> = flores.iter().map(|c| Copia { tinte: [1.0; 3], ..*c }).collect();
        mata(5, 56, 1, 0.27, &base, [0.078, 0.124, 0.036]);
        mata(8, 30, 2, 0.20, &flores, [0.60, 0.60, 0.60]);
        let (t, h) = arboles::palmera(4);
        let mut palmas = portico::palmeras();
        palmas.extend(&barrio.palmeras);
        let c = copias(&palmas);
        self.objetos.push(sube_malla(&self.gl, &t, &c));
        self.objetos.push(sube_malla(&self.gl, &h, &c));
        self.barrio = Some(barrio);
    }

    fn paso_casas(&mut self) {
        let b = self.barrio.take().unwrap_or_else(casas::barrio);
        for z in &b.zonas {
            self.objetos.push(sube_malla(&self.gl, z, &[]));
        }
        for t in 0..3usize {
            let c = copias(&b.autos.iter().skip(t).step_by(3).copied().collect::<Vec<_>>());
            let m = parque::auto(t);
            if !c.is_empty() {
                self.objetos.push(sube_malla(&self.gl, &m, &c));
            }
            self.autos.push(sube_malla(&self.gl, &m, &[copia(&M4::ID, [1.0; 3], 0.0); 4]));
        }
    }

    fn paso_parque(&mut self) {
        let gl = &self.gl;
        for o in parque::areas().into_iter().chain([portico::portico(), portico::jardineras()]) {
            self.objetos.push(sube_malla(gl, &o.m, &[]));
            self.sueltos.extend(o.hilos);
            self.velos.junta(&o.telas);
        }
        let mira = |d: V2| d.x.atan2(d.y);
        let c: Vec<Copia16> = trazado::postes().iter().map(|p| copia(&M4::coloca(p.p.y(0.0), mira(p.hacia), 1.0), [1.0; 3], 0.0)).collect();
        self.objetos.push(sube_malla(gl, &parque::poste(), &c));
        let c: Vec<Copia16> = trazado::faroles().iter().map(|p| copia(&M4::coloca(p.y(trazado::altura(*p)), 0.0, 1.0), [1.0; 3], 0.0)).collect();
        self.objetos.push(sube_malla(gl, &parque::farol(), &c));

        let c: Vec<Copia16> = trazado::altos().iter().map(|(p, d)| copia(&M4::coloca(p.y(0.0), mira(*d), 1.0), [1.0; 3], 0.0)).collect();
        self.objetos.push(sube_malla(gl, &parque::alto(), &c));
        let c: Vec<Copia16> = parque::veintes().iter().map(|(p, g)| copia(&M4::coloca(p.y(0.0), *g, 1.0), [1.0; 3], 0.0)).collect();
        self.objetos.push(sube_malla(gl, &parque::veinte(), &c));
        let (base, brazo) = portico::pluma();
        let c: Vec<Copia16> = portico::plumas().iter().map(|(p, g)| copia(&M4::coloca(*p, *g, 1.0), [1.0; 3], 0.0)).collect();
        self.objetos.push(sube_malla(gl, &base, &c));
        self.plumas = Some(sube_malla(gl, &brazo, &c));
        self.peces = Some(sube_malla(gl, &parque::pez(), &[copia(&M4::ID, [1.0; 3], 0.0); 160]));
        self.aves = Some(sube_malla(gl, &parque::ave(), &[copia(&M4::ID, [1.0; 3], 0.0); 24]));
    }

    /// El muro perimetral con su cerca, y los cables de la calle.
    fn paso_muro(&mut self) {
        let gl = &self.gl;
        let mut hilos = std::mem::take(&mut self.sueltos);
        let mut velos = std::mem::take(&mut self.velos);
        for o in lindero::muro() {
            self.objetos.push(sube_malla(gl, &o.m, &[]));
            hilos.extend(o.hilos);
            velos.junta(&o.telas);
        }
        hilos.extend(lindero::cables());
        self.hilos = Some(Hilos::new(gl, &hilos));
        self.telas = Some(sube_malla(gl, &velos, &[]));
    }

    fn paso_praditos(&mut self) {
        let una = [copia(&M4::ID, [1.0; 3], 0.0)];
        for p in praditos::tanda(self.tandas, if self.calidad.hojas > 0.5 { 1.0 } else { 0.7 }) {
            let copias = vec![una[0]; if p.pelo { self.calidad.pelo + 1 } else { 1 }];
            self.praditos.push((p.parte, p.piel, p.pelo, sube_malla(&self.gl, &p.m, &copias)));
        }
        self.tandas += 1;
        if self.tandas < praditos::TANDAS {
            return;
        }
        self.hoja_vuelo = Some(sube_malla(&self.gl, &vida::paracaidas(), &una));
        self.semilla = Some(sube_malla(&self.gl, &vida::semilla(), &[una[0]; 7]));
        self.balon = Some(sube_malla(&self.gl, &pelota::balon(), &una));
        self.papel = Some(sube_malla(&self.gl, &pelota::papel(), &[una[0]; pelota::PAPELES]));
    }

    /// Mapa del suelo: distancias, luz de los postes y sombra de contacto. Se dibuja una vez en la tarjeta.
    fn paso_mapa(&mut self) {
        let gl = self.gl.clone();
        let l = trazado::MAPA_LADO;
        let (x0, z0) = (trazado::MAPA_X, trazado::MAPA_Z);
        let mut d = [0.0f32; 132];
        d[64 + 11 * 4 + 3] = 0.52;
        self.bloque.pon(&gl, &d);
        let n = self.calidad.mapa;
        let alt = Lienzo::new(&gl, n, n);
        let prof = gl.create_renderbuffer().unwrap_throw();
        gl.bind_renderbuffer(Gl::RENDERBUFFER, Some(&prof));
        gl.renderbuffer_storage(Gl::RENDERBUFFER, Gl::DEPTH_COMPONENT16, n, n);
        gl.framebuffer_renderbuffer(Gl::FRAMEBUFFER, Gl::DEPTH_ATTACHMENT, Gl::RENDERBUFFER, Some(&prof));
        alt.dibuja(&gl);
        gl.disable(Gl::CULL_FACE);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        let v = M4([2.0 / l, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0 / 30.0, 0.0, 0.0, 2.0 / l, 0.0, 0.0, -2.0 * x0 / l - 1.0, -2.0 * z0 / l - 1.0, 1.0 - 5.0 / 30.0, 1.0]);
        let mut lista = Default::default();
        for g in &mut self.grupos {
            g.elige(&gl, &Pasada { planos: planos(&v), ojo: V3::CERO, foco: 1.0, fijo: Some(0.5) }, &mut lista);
        }
        self.p.alturas.usa(&gl);
        self.p.alturas.m4(&gl, "uProy", &v.0);
        self.p.alturas.v4(&gl, "uOpc", [0.0; 4]);
        for o in &self.objetos {
            o.pinta(&gl);
        }
        self.p.alturas_h.usa(&gl);
        self.p.alturas_h.m4(&gl, "uProy", &v.0);
        self.p.alturas_h.v4(&gl, "uCaraD", [1.0, 0.0, 0.0, 0.0]);
        self.p.alturas_h.v4(&gl, "uCaraA", [0.0, 0.0, 1.0, 0.0]);
        for g in &self.grupos {
            if let Some(h) = &g.hojas {
                self.p.alturas_h.f(&gl, "uTotal", h.total);
                g.pinta(&gl, h);
            }
        }
        alt.lee(&gl, 9);
        // La sombra de contacto se saca de una copia a la mitad: con menos puntos basta y va más rápido.
        gl.generate_mipmap(Gl::TEXTURE_2D);
        gl.tex_parameteri(Gl::TEXTURE_2D, Gl::TEXTURE_MIN_FILTER, Gl::LINEAR_MIPMAP_NEAREST as i32);

        // Los dos mapas en una sola pasada.
        let n = self.calidad.mapa;
        let ta = textura_16(&gl, 1, n, n, (Gl::RGBA16F, Gl::RGBA));
        let tb = textura_16(&gl, 2, n, n, (Gl::RGBA16F, Gl::RGBA));
        let f = gl.create_framebuffer().unwrap_throw();
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&f));
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::COLOR_ATTACHMENT0, Gl::TEXTURE_2D, Some(&ta), 0);
        gl.framebuffer_texture_2d(Gl::FRAMEBUFFER, Gl::COLOR_ATTACHMENT1, Gl::TEXTURE_2D, Some(&tb), 0);
        gl.draw_buffers(&js_sys::Array::of2(&Gl::COLOR_ATTACHMENT0.into(), &Gl::COLOR_ATTACHMENT1.into()));
        gl.viewport(0, 0, n, n);
        let p = &self.p.mapa;
        p.usa(&gl);

        gl.disable(Gl::DEPTH_TEST);
        // Por franjas, para que ningún dibujo tome demasiado tiempo en tarjetas lentas.
        gl.enable(Gl::SCISSOR_TEST);
        for i in 0..4 {
            gl.scissor(0, n * i / 4, n, n / 4);
            self.pantalla();
        }
        gl.disable(Gl::SCISSOR_TEST);
        gl.enable(Gl::DEPTH_TEST);
        gl.delete_framebuffer(Some(&f));
        gl.delete_renderbuffer(Some(&prof));
        alt.borra(&gl);
        self.texturas.extend([ta, tb]);
    }

    /// El plano como lo lee `plano.glsl`: las filas que dicen dónde empieza y cuánto mide cada lista, y las listas.
    fn plano() -> Vec<f32> {
        use trazado::*;
        let mut v = vec![[0.0f32; 4]; 11];
        let tramo = |a: V2, b: V2, m: f32| [[a.x, a.y, b.x, b.y], [m, 0.0, 0.0, 0.0]];
        let calles: Vec<[f32; 4]> = CALLES
            .iter()
            .enumerate()
            .flat_map(|(i, s)| {
                // Las de corte recto se alargan en el mapa; el sombreador las corta donde es.
                let b = if s.corte { s.b + s.u() * 14.0 } else { s.b };
                let [e0, e1] = [0, 1].map(|k| encuentro(i, k).map_or([0.0, 0.0, 0.0, 0.0], |e| [e.p.x, e.p.y, e.n.x, e.n.y]));
                [[s.a.x, s.a.y, b.x, b.y], [s.m, s.rango, if s.corte { s.largo() } else { 1e4 }, 0.0], e0, e1]
            })
            .collect();
        let vias: Vec<[f32; 4]> = VIAS.iter().flat_map(|s| tramo(s.a, s.b, s.m)).collect();
        let tierra: Vec<[f32; 4]> = TERRACERIA.iter().flat_map(|(a, b, m)| tramo(*a, *b, *m)).collect();
        let grava: Vec<[f32; 4]> = GRAVA.iter().map(|(c, r, e)| [c.x, c.y, *r, *e]).collect();
        let contorno: Vec<[f32; 4]> = CONTORNO.iter().map(|p| [p.x, p.y, 0.0, 0.0]).collect();

        let mut luces: Vec<[f32; 4]> = postes()
            .iter()
            .map(|p| {
                let q = p.p + p.hacia * 2.0;
                [q.x, q.y, 6.6, 1.0]
            })
            .collect();
        luces.extend(faroles().iter().map(|p| [p.x, p.y, 5.6, 0.95]));
        for x in [-6.0f32, 6.0] {
            luces.push([PORTICO.x + x, PORTICO.y, 5.4, 1.0]);
        }
        luces.push([KIOSCO.x, KIOSCO.y, 3.8, 0.9]);
        // Debajo del árbol grande, la luz de sus bombillos.
        luces.push([ARBOL.x, ARBOL.y, 9.6, 0.95]);
        for x in [-4.4f32, 0.0, 4.4] {
            let p = PABELLON + v2(x, 0.0).y(0.0).gira_y(PABELLON_GIRO).xz();
            luces.push([p.x, p.y, 3.6, 0.7]);
        }
        let anillos: Vec<[f32; 4]> = REDONDOS.iter().map(|(c, r, m)| [c.x, c.y, *r, *m]).collect();
        for (i, l, de) in [(0, calles, 4), (1, vias, 2), (2, contorno, 1), (4, luces, 1), (5, anillos, 1), (9, grava, 1), (10, tierra, 2)] {
            v[i] = [v.len() as f32, (l.len() / de) as f32, 0.0, 0.0];
            v.extend(l);
        }
        // Los senderos: primero la ficha de cada uno y después las piezas de todos.
        v[3] = [v.len() as f32, senderos().len() as f32, 0.0, 0.0];
        let mut fila = v.len() + senderos().len() * 2;
        for s in senderos() {
            let fin = fila + s.piezas.len() * 2;
            v.push([s.centro.x, s.centro.y, s.radio, s.m]);
            v.push([fila as f32, fin as f32, s.losas() / (s.visto.1 - s.visto.0), s.visto.0]);
            fila = fin;
        }
        v.extend(senderos().iter().flat_map(|s| &s.piezas).flat_map(|z| [[z.a.x, z.a.y, z.b.x, z.b.y], [z.c.x, z.c.y, z.r, z.s]]));
        v[6] = [MAPA_X, MAPA_Z, MAPA_LADO, BOCA.2];
        v[7] = [ANTESALA.0.x, ANTESALA.0.y, ANTESALA.1.x, ANTESALA.1.y];
        v[8] = [BOCA.0.x, BOCA.0.y, BOCA.1.x, BOCA.1.y];
        assert!(v.len() <= PLANO, "el plano no cabe en el bloque: {}", v.len());
        v.into_flattened()
    }

    fn pantalla(&self) {
        self.gl.bind_vertex_array(Some(&self.vacio));
        self.gl.draw_arrays(Gl::TRIANGLES, 0, 3);
    }

    // ------------------------------------------------------------ tamaño

    pub fn tamano(&mut self, w: i32, h: i32) {
        if (w, h) == (self.ancho, self.alto) || w < 1 || h < 1 {
            return;
        }
        let gl = &self.gl;
        if let Some(m) = self.muestras.take() {
            m.borra(gl);
        }
        for l in self.cadena.drain(..).chain(self.hdr.take()).chain(self.rayos.take()) {
            l.borra(gl);
        }
        self.muestras = Some(Muestras::new(gl, w, h, self.calidad.muestras));
        self.hdr = Some(Lienzo::new(gl, w, h));
        self.rayos = Some(Lienzo::new(gl, w / 4, h / 4));
        let (mut a, mut b) = (w / 2, h / 2);
        for _ in 0..6 {
            self.cadena.push(Lienzo::new(gl, a, b));
            a /= 2;
            b /= 2;
            if a < 4 || b < 4 {
                break;
            }
        }
        self.ancho = w;
        self.alto = h;
    }

    // ------------------------------------------------------------ cuadro

    fn vista_sombra(dir: V3, centro: V3, radio: f32, res: f32) -> M4 {
        let z = dir;
        let (x, y) = z.base();
        // Ancla el centro a la rejilla de la sombra para que no tiemble al mover la cámara.
        let t = 2.0 * radio / res;
        let q = |a: V3| (centro.dot(a) / t).round() * t;
        let fondo = radio.max(60.0) * 2.2 + 60.0;
        let c = x * q(x) + y * q(y) + z * centro.dot(z);
        let v = M4([x.x, y.x, z.x, 0.0, x.y, y.y, z.y, 0.0, x.z, y.z, z.z, 0.0, -x.dot(c), -y.dot(c), -z.dot(c), 1.0]);
        M4::orto(radio, radio, -fondo, fondo) * v
    }

    /// Lo que se mueve por su cuenta: vehículos, plumas, semillas, peces y aves.
    fn pinta_vivos(&self, p: &Programa) {
        let gl = &self.gl;
        for (d, c) in self.autos.iter().zip(&self.en_marcha) {
            if !c.is_empty() {
                d.pinta_n(gl, c.len() as i32);
            }
        }
        if let Some(d) = &self.plumas {
            d.pinta(gl);
        }
        if let Some(d) = self.hoja_vuelo.as_ref().filter(|_| self.actor.is_some_and(|a| a.gesto == Gesto::Vuela)) {
            d.pinta(gl);
        }
        if let Some(d) = self.semilla.as_ref().filter(|_| !self.semillas.is_empty()) {
            d.pinta_n(gl, self.semillas.len() as i32);
        }
        if let Some(d) = self.balon.as_ref().filter(|_| self.pelota.is_some()) {
            d.pinta(gl);
        }
        if let Some(d) = self.papel.as_ref().filter(|_| !self.confeti.is_empty()) {
            d.pinta_n(gl, self.confeti.len() as i32);
        }
        if let Some(d) = self.peces.as_ref().filter(|_| !self.cardumen.is_empty()) {
            d.pinta_n(gl, self.cardumen.len() as i32);
        }
        if let Some(d) = self.aves.as_ref().filter(|_| !self.bandada.is_empty()) {
            p.v4(gl, "uOpc", [0.0, 0.0, 0.0, 1.0]);
            d.pinta_n(gl, self.bandada.len() as i32);
            p.v4(gl, "uOpc", [0.0; 4]);
        }
    }

    /// Praditos, con sus capas de pelo o sin ellas (para la sombra basta la piel).
    fn pinta_praditos(&self, p: &Programa, pl: &[[f32; 4]; 6], capas: usize) {
        let gl = &self.gl;
        if !self.actor.is_some_and(|a| toca(pl, a.p + v3(0.0, 0.5, 0.0), 1.2 * a.tam)) {
            return;
        }
        for (parte, piel, pelo, d) in &self.praditos {
            let n = *piel as usize + if *pelo { capas } else { 0 };
            if n > 0 {
                let c = if *parte == praditos::COLA { self.cola } else { [0.0; 2] };
                p.v4(gl, "uOpc", [0.0, c[0], c[1], 0.0]);
                d.pinta_n(gl, n as i32);
            }
        }
        p.v4(gl, "uOpc", [0.0; 4]);
    }

    /// Cuántas capas de pelo valen la pena según cuántos puntos mide un metro de Praditos en la pantalla.
    fn cuantas_capas(&self, cam: &Camara) -> usize {
        let Some(a) = self.actor else { return 0 };
        let metro = self.alto as f32 / (2.0 * (a.p + v3(0.0, 0.6, 0.0) - cam.ojo).len().max(0.3) * (cam.fov * 0.5).tan());
        (self.calidad.pelo as f32 * suave(18.0, 260.0, metro)).round() as usize
    }

    pub fn cuadro(&mut self, mo: &Momento) {
        let gl = self.gl.clone();
        let (cam, a, clima) = (mo.cam, mo.luz, mo.clima);
        let (w, h) = (self.ancho, self.alto);
        if w == 0 {
            return;
        }
        let om = self.omite;
        self.cuadros += 1;
        self.tiempo = mo.t;
        let dir = (cam.mira - cam.ojo).norm();
        let der = dir.cross(V3::ARRIBA).norm();
        let arr = der.cross(dir);
        let cerca = (cam.ojo.y * 0.12).clamp(0.12, 6.0);
        let proy = M4::perspectiva(cam.fov, w as f32 / h as f32, cerca, 24_000.0, cam.corre.x, cam.corre.y);
        self.vp = proy * M4::mira(cam.ojo, cam.mira, V3::ARRIBA);
        let vp = self.vp;
        let viento = v2(-(clima.rumbo.to_radians()).sin(), clima.rumbo.to_radians().cos());
        self.nubes_m += mo.dt * (4.0 + clima.viento * 2.2);

        // Dos sombras: una nítida alrededor de lo que se mira y otra que cubre toda la residencial.
        // La grande solo se repite cuando el sol se mueve; la cercana, un cuadro sí y otro no.
        let res = self.sombra.res as f32;
        let gira = |i: usize| self.sombra.dir[i].dot(a.luz_dir) < 0.999_998;
        let vivo = self.actor.is_some_and(|a| matches!(a.gesto, Gesto::Corre | Gesto::Salta | Gesto::Celebra));
        let hace_lejos = gira(1) || (mo.avance - self.sombra.avance).abs() > 0.004;
        let hace_cerca = vivo || self.cuadros % 2 == 1 || self.sombra.dir[0].dot(a.luz_dir) < 0.999;
        let dist = (cam.mira - cam.ojo).len();
        if hace_cerca {
            let r0 = (dist * 0.95).clamp(24.0, 150.0);
            let foco = cam.ojo.lerp(cam.mira, if dist < 60.0 { 0.75 } else { 0.92 });
            self.sombra.vistas[0] = Self::vista_sombra(a.luz_dir, v3(foco.x, 2.0, foco.z), r0, res);
            self.sombra.dir[0] = a.luz_dir;
            self.sombra.texel = 2.0 * r0 / res;
        }
        if hace_lejos {
            self.sombra.vistas[1] = Self::vista_sombra(a.luz_dir, v3(40.0, 0.0, -10.0), 300.0, res);
            self.sombra.dir[1] = a.luz_dir;
            self.sombra.avance = mo.avance;
        }

        let mut d = [0.0f32; 132];
        for (i, m) in [&vp, &vp.inversa(), &self.sombra.vistas[0], &self.sombra.vistas[1]].into_iter().enumerate() {
            d[i * 16..i * 16 + 16].copy_from_slice(&m.0);
        }
        let sol = a.sol.alto > -2.2;
        let astro = if sol { a.sol.dir } else { a.luna.dir };
        let v = |p: V3, w: f32| [p.x, p.y, p.z, w];
        let tan = (cam.fov * 0.5).tan();
        let filas: [[f32; 4]; 17] = [
            v(cam.ojo, mo.t),
            v(der, tan * w as f32 / h as f32),
            v(arr, tan),
            v(a.luz_dir, a.sombra),
            v(a.luz, a.noche),
            v(astro, if sol { 1.0 } else { 0.0 }),
            v(a.luna.dir, a.fase),
            v(a.cenit, clima.nubes),
            v(a.horizonte, a.niebla),
            v(a.horizonte_sol, clima.lluvia),
            v(a.cielo, clima.mojado),
            v(a.suelo, mo.avance),
            v(a.halo, a.exposicion),
            [viento.x, viento.y, (clima.viento * 0.28).min(2.6), self.nubes_m],
            [trazado::MAPA_X, trazado::MAPA_Z, 1.0 / trazado::MAPA_LADO, self.sombra.texel],
            [w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32],
            [cam.corre.x, cam.corre.y, 0.0, 0.0],
        ];
        for (i, f) in filas.iter().enumerate() {
            d[64 + i * 4..68 + i * 4].copy_from_slice(f);
        }
        self.bloque.pon(&gl, &d);

        // Posiciones de lo que se mueve.
        if let Some(a) = self.actor {
            let base = M4::coloca(a.p, a.giro, a.tam);
            let (partes, cola) = self.anima.cuadro(a.gesto, mo.t, mo.dt, a.paso, a.fuerza, a.giro);
            self.cola = cola;
            self.capas = if om & 512 > 0 { 0 } else { self.cuantas_capas(cam) };
            for (parte, piel, pelo, d) in &self.praditos {
                let m = base * partes[*parte];
                let n = if *pelo { self.capas } else { 0 };
                let copias: Vec<Copia16> = (!*piel as usize..=n).map(|i| copia(&m, [i as f32 / n.max(1) as f32, 0.0, 0.0], 0.0)).collect();
                d.mueve(&gl, &copias);
            }
            if let Some(d) = self.hoja_vuelo.as_ref().filter(|_| a.gesto == Gesto::Vuela) {
                let m = base * M4::gira(v3(1.0, 0.0, 0.0), 0.06 * (mo.t * 1.1).sin() - 0.08) * M4::gira(v3(0.0, 0.0, 1.0), 0.10 * (mo.t * 0.9).sin());
                d.mueve(&gl, &[copia(&m, [1.0; 3], 0.0)]);
            }
        }
        if let Some(d) = self.semilla.as_ref().filter(|_| !self.semillas.is_empty()) {
            d.mueve(&gl, &self.semillas[..self.semillas.len().min(7)]);
        }
        if let (Some(d), Some(c)) = (&self.balon, &self.pelota) {
            d.mueve(&gl, std::slice::from_ref(c));
        }
        if let Some(d) = self.papel.as_ref().filter(|_| !self.confeti.is_empty()) {
            d.mueve(&gl, &self.confeti[..self.confeti.len().min(pelota::PAPELES)]);
        }
        for (d, c) in self.autos.iter().zip(&self.en_marcha) {
            if !c.is_empty() {
                d.mueve(&gl, &c[..c.len().min(4)]);
            }
        }
        if let Some(d) = &self.plumas {
            let c: Vec<Copia16> = portico::plumas()
                .iter()
                .zip(self.pluma)
                .map(|((p, g), k)| copia(&(M4::coloca(*p + v3(0.0, portico::EJE, 0.0), *g, 1.0) * M4::gira(v3(0.0, 0.0, 1.0), k * 1.42)), [1.0; 3], 0.0))
                .collect();
            d.mueve(&gl, &c);
        }
        if let Some(d) = self.peces.as_ref().filter(|_| !self.cardumen.is_empty()) {
            d.mueve(&gl, &self.cardumen[..self.cardumen.len().min(160)]);
        }
        if let Some(d) = self.aves.as_ref().filter(|_| !self.bandada.is_empty()) {
            d.mueve(&gl, &self.bandada[..self.bandada.len().min(24)]);
        }

        // ---- sombras
        let foco = 1.0 / (cam.fov * 0.5).tan();
        let mut lista = Default::default();
        gl.active_texture(Gl::TEXTURE3);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, None);
        gl.disable(Gl::CULL_FACE);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(1.6, 3.0);
        let (lx, ly) = a.luz_dir.base();
        for c in 0..2 {
            if om & 1 > 0 || !(if c == 0 { hace_cerca } else { hace_lejos }) {
                continue;
            }
            let m = self.sombra.vistas[c];
            let pl = planos(&m);
            let pasada = Pasada { planos: pl, ojo: cam.ojo, foco: foco * 0.38, fijo: if c == 1 { Some(0.19) } else { None } };
            for g in &mut self.grupos {
                g.elige(&gl, &pasada, &mut lista);
            }
            gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.sombra.fbo[c]));
            gl.viewport(0, 0, self.sombra.res, self.sombra.res);
            gl.clear(Gl::DEPTH_BUFFER_BIT);
            let p = &self.p.objeto_s;
            p.usa(&gl);
            p.m4(&gl, "uProy", &m.0);
            p.v4(&gl, "uOpc", [0.0; 4]);
            for o in self.objetos.iter().filter(|o| toca(&pl, o.centro, o.radio)) {
                o.pinta(&gl);
            }
            if c == 0 {
                self.pinta_vivos(p);
                self.pinta_praditos(p, &pl, 0);
            }
            for g in &self.grupos {
                if let Some(t) = &g.tronco {
                    g.pinta(&gl, t);
                }
            }
            let p = &self.p.hoja_s;
            p.usa(&gl);
            p.m4(&gl, "uProy", &m.0);
            p.v4(&gl, "uCaraD", v(lx, 0.0));
            p.v4(&gl, "uCaraA", v(ly, 0.0));
            for g in self.grupos.iter().filter(|_| om & 2 == 0) {
                if let Some(t) = &g.hojas {
                    p.f(&gl, "uTotal", t.total);
                    g.pinta(&gl, t);
                }
            }
        }
        gl.disable(Gl::POLYGON_OFFSET_FILL);
        gl.active_texture(Gl::TEXTURE3);
        gl.bind_texture(Gl::TEXTURE_2D_ARRAY, Some(&self.sombra.tex));

        // ---- escena
        let pl = planos(&vp);
        for g in &mut self.grupos {
            g.elige(&gl, &Pasada { planos: pl, ojo: cam.ojo, foco, fijo: None }, &mut lista);
        }
        let (Some(ms), Some(hdr), Some(ry)) = (&self.muestras, &self.hdr, &self.rayos) else { return };
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&ms.fbo));
        gl.viewport(0, 0, w, h);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        let p = &self.p.objeto;
        p.usa(&gl);
        p.m4(&gl, "uProy", &vp.0);
        p.v4(&gl, "uOpc", [0.0; 4]);
        for o in self.objetos.iter().filter(|o| om & 4 == 0 && toca(&pl, o.centro, o.radio)) {
            o.pinta(&gl);
        }
        self.pinta_vivos(p);
        gl.enable(Gl::CULL_FACE);
        for g in &self.grupos {
            if let Some(t) = &g.tronco {
                g.pinta(&gl, t);
            }
        }
        gl.disable(Gl::CULL_FACE);
        // Césped de cerca: una rejilla tupida y otra más abierta alrededor.
        if self.calidad.pasto > 0 && cam.ojo.y < 14.0 && om & 16 == 0 {
            let p = &self.p.pasto;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);
            gl.bind_vertex_array(Some(&self.vacio));
            let n = self.calidad.pasto;
            let ade = v2(dir.x, dir.z).norm();
            for (sep, hueco, ancho, alto) in [(0.085f32, 0.0f32, 0.0062f32, 0.088f32), (0.21, 8.0, 0.0145, 0.105)] {
                let c = v2(cam.ojo.x, cam.ojo.z) + ade * (sep * n as f32 * 0.36);
                p.v4(&gl, "uPasto", [c.x, c.y, sep, n as f32]);
                p.v4(&gl, "uPasto2", [hueco, ancho, alto, 0.0]);
                gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 5, n * n);
            }
        }
        let varias = self.calidad.muestras > 1;
        if varias {
            gl.enable(Gl::SAMPLE_ALPHA_TO_COVERAGE);
        }
        let p = &self.p.pelo;
        p.usa(&gl);
        p.m4(&gl, "uProy", &vp.0);
        p.v4(&gl, "uPelo", [self.capas as f32 / self.calidad.pelo as f32, if varias { 1.0 } else { 0.0 }, 0.0, 0.0]);
        self.pinta_praditos(p, &pl, self.capas);
        let p = &self.p.hoja;
        p.usa(&gl);
        p.m4(&gl, "uProy", &vp.0);
        p.v4(&gl, "uCaraD", v(der, 0.0));
        p.v4(&gl, "uCaraA", v(arr, 0.0));
        for g in self.grupos.iter().filter(|_| om & 32 == 0) {
            if let Some(t) = &g.hojas {
                p.f(&gl, "uTotal", t.total);
                p.v4(&gl, "uVerde", [g.color[0], g.color[1], g.color[2], if varias { 1.0 } else { 0.0 }]);
                g.pinta(&gl, t);
            }
        }
        gl.disable(Gl::SAMPLE_ALPHA_TO_COVERAGE);
        // El suelo, la montaña y el cielo al final: así solo se calculan donde nada los tapa.
        if let Some(s) = self.suelo.as_ref().filter(|_| om & 8 == 0) {
            let p = &self.p.suelo;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);

            s.pinta(&gl);
        }
        if let Some(s) = self.montes.as_ref().filter(|_| om & 256 == 0) {
            let p = &self.p.monte;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);
            s.pinta(&gl);
        }
        gl.depth_mask(false);
        if om & 64 == 0 {
            self.p.cielo.usa(&gl);
            self.pantalla();
        }
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE_MINUS_SRC_ALPHA);
        if let Some((q, k)) = mo.titulo.filter(|t| t.1 > 0.004) {
            let p = &self.p.titulo;
            p.usa(&gl);
            p.v4(&gl, "uRect", q);
            p.v2(&gl, "uLejos", [130.0, k]);
            gl.bind_vertex_array(Some(&self.vacio));
            gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        }
        // Alambres y cables, encima de todo lo sólido.
        if let Some(t) = self.telas.as_ref().filter(|_| om & 128 == 0) {
            let p = &self.p.tela;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);
            p.v4(&gl, "uOpc", [0.0; 4]);
            t.pinta(&gl);
        }
        if let Some(h) = self.hilos.as_ref().filter(|_| om & 128 == 0) {
            let p = &self.p.hilo;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);
            h.pinta(&gl);
        }
        if a.noche > 0.5 && clima.lluvia < 0.9 {
            let p = &self.p.luciernaga;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);
            gl.bind_vertex_array(Some(&self.vacio));
            gl.draw_arrays_instanced(Gl::POINTS, 0, 1, 130);
        }
        if clima.lluvia > 0.02 {
            let p = &self.p.gota;
            p.usa(&gl);
            p.m4(&gl, "uProy", &vp.0);
            gl.bind_vertex_array(Some(&self.vacio));
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, (clima.lluvia.min(1.0) * 4200.0) as i32);
        }
        gl.disable(Gl::BLEND);
        gl.depth_mask(true);

        // ---- a la pantalla
        gl.bind_framebuffer(Gl::READ_FRAMEBUFFER, Some(&ms.fbo));
        gl.bind_framebuffer(Gl::DRAW_FRAMEBUFFER, Some(&hdr.fbo));
        gl.blit_framebuffer(0, 0, w, h, 0, 0, w, h, Gl::COLOR_BUFFER_BIT, Gl::NEAREST);
        gl.disable(Gl::DEPTH_TEST);
        let p = &self.p.baja;
        p.usa(&gl);
        let mut de = hdr;
        for (i, l) in self.cadena.iter().enumerate() {
            l.dibuja(&gl);
            de.lee(&gl, 6);
            p.v4(&gl, "uTx", [1.0 / de.w as f32, 1.0 / de.h as f32, if i == 0 { 1.0 } else { 0.0 }, 0.0]);
            self.pantalla();
            de = l;
        }
        // Rayos de sol, si queda en cuadro.
        let (q, qw) = vp.proyecta(cam.ojo + astro * 5000.0);
        let en = (1.0 - suave(0.95, 1.7, q.x.abs().max(q.y.abs()))) * if qw > 0.0 { 1.0 } else { 0.0 };
        let rayos =
            en * if sol { 0.85 * suave(-2.0, 3.0, a.sol.alto) * (1.0 - 0.6 * suave(18.0, 45.0, a.sol.alto)) * (1.0 - suave(0.55, 0.9, clima.nubes)) } else { 0.0 };
        let astro_p = [q.x * 0.5 + 0.5, q.y * 0.5 + 0.5, rayos, 0.0];
        if rayos > 0.01 {
            ry.dibuja(&gl);
            self.cadena[1.min(self.cadena.len() - 1)].lee(&gl, 6);
            self.p.rayos.usa(&gl);
            self.p.rayos.v4(&gl, "uAstroP", astro_p);
            self.pantalla();
        }
        // El segundo nivel, ya reducido, sirve de imagen borrosa; los demás suman el resplandor hacia arriba.
        let p = &self.p.sube;
        p.usa(&gl);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::ONE, Gl::ONE);
        for i in (3..self.cadena.len()).rev() {
            let (a, b) = (&self.cadena[i], &self.cadena[i - 1]);
            b.dibuja(&gl);
            a.lee(&gl, 6);
            p.v4(&gl, "uTx", [1.0 / a.w as f32, 1.0 / a.h as f32, 0.0, 0.9]);
            self.pantalla();
        }
        gl.disable(Gl::BLEND);
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        gl.viewport(0, 0, w, h);
        hdr.lee(&gl, 6);
        self.cadena[1.min(self.cadena.len() - 1)].lee(&gl, 7);
        self.cadena[2.min(self.cadena.len() - 1)].lee(&gl, 8);
        ry.lee(&gl, 10);
        let p = &self.p.fin;
        p.usa(&gl);
        p.v4(&gl, "uFoco", [cam.foco[0], cam.foco[1], cam.foco[2], 0.42]);
        p.v4(&gl, "uAstroP", astro_p);
        self.pantalla();
        gl.enable(Gl::DEPTH_TEST);
    }
}
