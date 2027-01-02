//! Lo que se mueve: vehículos, aves, la lluvia de peces y el paseo de Praditos.
//! Solo cálculo: la escena recibe posiciones y las dibuja.

use crate::casas::{self, Copia};
use crate::lindero;
use crate::mates::*;
use crate::parque;
use crate::portico::{CASETA, HOJA, ORILLA};
use crate::praditos::Gesto;
use crate::trazado::*;

// ---------------------------------------------------------------- pisos y obstáculos

/// Altura donde se puede estar parado: terreno, gradas, kioscos, aceras del pórtico y jardineras.
pub fn piso(p: V2) -> f32 {
    let mut h = altura(p);
    if let Some(y) = asiento(p) {
        h = h.max(y);
        let t = eje_gradas().gira(en_gradas(p).1);
        for (c, y) in parque::escalones() {
            let d = p - c;
            if d.dot(t).abs() < 0.19 && d.cruz(t).abs() < 0.62 {
                h = h.max(y);
            }
        }
    }
    if (p - KIOSCO).len() < 5.1 {
        h = h.max(0.09);
    }
    let l = en_pabellon(p);
    if l.x.abs() < PABELLON_M.x && l.y.abs() < PABELLON_M.y {
        h = h.max(0.17);
    }
    let l = (p - PORTICO).y(0.0).gira_y(-PORTICO_GIRO);
    if l.x.abs() > ORILLA && l.x.abs() < PORTICO_M.x && l.z.abs() < PORTICO_M.y + 1.6 {
        h = h.max(0.14);
    }
    for (a, b, w) in JARDINERAS_AVENIDA {
        if dist_seg(p, a, b) < w {
            h = h.max(0.2);
        }
    }
    if (p - REDONDEL.0).len() < REDONDEL.1 + 0.22 {
        h = h.max(0.2);
    }
    h
}

/// Obstáculos redondos: centro y radio.
fn redondos() -> Vec<(V2, f32)> {
    let mut v = vec![(ARBOL, 2.5), (REDONDEL.0, 1.9)];
    v.extend(ARBOLES.iter().map(|(p, r)| (*p, r * 0.10)));
    v.extend(postes().iter().map(|p| (p.p, 0.2)));
    v.extend(faroles().iter().map(|p| (*p, 0.35)));
    v.extend(parque::obstaculos());
    v
}

/// Muros por donde no se pasa: dos puntos y medio grueso. El perimetral, los muritos y lo fijo del pórtico.
fn muros() -> Vec<(V2, V2, f32)> {
    let n = CONTORNO.len();
    let mut v: Vec<(V2, V2, f32)> = (0..n).filter(|i| *i != HUECO).map(|i| (CONTORNO[i], CONTORNO[(i + 1) % n], 0.10)).collect();
    for (p, _) in lindero::bardas() {
        v.extend(p.windows(2).map(|w| (w[0], w[1], 0.09)));
    }
    let mut pon = |ax: f32, az: f32, bx: f32, bz: f32, m: f32| v.push((del_portico(v2(ax, az)), del_portico(v2(bx, bz)), m));
    pon(0.0, -0.5, 0.0, 0.5, CASETA.x);
    for s in [-1.0f32, 1.0] {
        pon(s * 10.8, -4.5, s * 10.8, 4.5, 0.35);
        pon(s * 1.5, -0.5, s * HOJA.1, -0.5, 0.06);
        pon(s * ORILLA, -0.5, s * 10.6, -0.5, 0.06);
        pon(s * ORILLA, -0.5, s * (ORILLA + 0.22), -0.5 - s * 3.1, 0.05);
    }
    // Bodega blanca junto al pórtico.
    pon(13.0, -3.6, 14.5, -3.6, 1.9);
    v
}

/// Terreno por donde camina Praditos, con sus tropiezos.
pub struct Terreno {
    redondos: Vec<(V2, f32)>,
    muros: Vec<(V2, V2, f32)>,
    casas: Vec<Parcela>,
}

impl Default for Terreno {
    fn default() -> Self {
        let mut casas = parcelas().to_vec();
        casas.retain(casas::habitable);
        Terreno { redondos: redondos(), muros: muros(), casas }
    }
}

impl Terreno {
    /// Saca el punto de los obstáculos. `avance` dice qué casas existen.
    pub fn libera(&self, mut p: V2, r: f32, avance: f32) -> V2 {
        for (c, rr) in &self.redondos {
            let d = p - *c;
            let m = rr + r;
            if d.len2() < m * m {
                p = *c + if d.len() > 1e-3 { d.norm() } else { v2(1.0, 0.0) } * m;
            }
        }
        for c in &self.casas {
            if c.orden > avance {
                continue;
            }
            let q = p - c.marco();
            if q.len2() > 200.0 {
                continue;
            }
            // Caja de la casa, sin el jardín del frente. En las parcelas cortas la casa también lo es.
            let (l, k) = (c.frente.perp(), c.corto());
            let (x, z) = (q.dot(l), q.dot(c.frente) + 2.2 * k);
            let (mx, mz) = (5.3 + r, 6.4 * k + r);
            if x.abs() < mx && z.abs() < mz {
                let (dx, dz) = (mx - x.abs(), mz - z.abs());
                p += if dx < dz { l * (dx * x.signum()) } else { c.frente * (dz * z.signum()) };
            }
        }
        // Los muros van al final: nada debe empujar hacia el otro lado.
        for _ in 0..2 {
            for (a, b, m) in &self.muros {
                let (pa, ba) = (p - *a, *b - *a);
                let c = *a + ba * sat(pa.dot(ba) / ba.len2());
                let d = p - c;
                let m = m + r;
                if d.len2() < m * m {
                    p = c + if d.len() > 1e-3 { d.norm() } else { ba.norm().perp() } * m;
                }
            }
        }
        // Por el pórtico se puede salir, pero no más allá de la entrada.
        if !dentro(p, &CONTORNO) {
            let (c, m) = ANTESALA;
            p.x = p.x.clamp(c.x - m.x, c.x + m.x);
            p.y = p.y.min(c.y + m.y - 2.0);
        }
        p
    }

    /// Qué parte del camino de `a` a `b` queda libre de casas y del muro, de 0 a 1. Así la cámara no se mete en ellos.
    fn despeja(&self, a: V3, b: V3, avance: f32) -> f32 {
        let (p, q, d) = (a.xz(), b.xz(), b - a);
        let mut k = 1.0f32;
        for c in self.casas.iter().filter(|c| c.orden <= avance) {
            let m = c.marco();
            if dist_seg(m, p, q) > 10.0 {
                continue;
            }
            // En el marco de la casa es una caja derecha: se busca por dónde entra el camino.
            let (l, e) = (c.frente.perp(), c.corto());
            let en = |v: V2| v2(v.dot(l), v.dot(c.frente));
            let (o, r) = (en(p - m) + v2(0.0, 2.2 * e), en(q - p));
            let (mut t0, mut t1) = (0.0f32, 1.0f32);
            for (o, r, h) in [(o.x, r.x, 5.55), (o.y, r.y, 6.4 * e + 0.25)] {
                if r.abs() < 1e-4 {
                    if o.abs() > h {
                        t1 = -1.0;
                    }
                    continue;
                }
                let (u, v) = ((-h - o) / r, (h - o) / r);
                t0 = t0.max(u.min(v));
                t1 = t1.min(u.max(v));
            }
            if t0 < t1 && a.y + d.y * t0 < ALTO_CASA {
                k = k.min(t0);
            }
        }
        // El muro perimetral, hasta donde empieza la cerca.
        for (c, e, _) in &self.muros[..CONTORNO.len() - 1] {
            let (r, s) = (q - p, *e - *c);
            let n = r.cruz(s);
            if n.abs() < 1e-5 {
                continue;
            }
            let (t, u) = ((*c - p).cruz(s) / n, (*c - p).cruz(r) / n);
            if (0.0..1.0).contains(&t) && (0.0..=1.0).contains(&u) && a.y + d.y * t < lindero::MURO + 0.5 {
                k = k.min(t);
            }
        }
        k
    }
}

/// Hasta qué altura una casa tapa la vista.
const ALTO_CASA: f32 = 6.6;

// ---------------------------------------------------------------- paseo

/// Las semillas escondidas y lo que cuenta cada una.
pub const SEMILLAS: [(V2, &str); 7] = [
    (v2(183.0, -23.0), "Este es el árbol del logo de Los Prados. Las gradas miran a la plaza redonda."),
    (v2(190.4, -65.0), "Un sendero redondo rodea los juegos. Al lado queda la cancha."),
    (v2(154.6, -45.5), "El kiosco tiene ocho lados y techo rojo."),
    (v2(160.4, -118.2), "El kiosco grande queda al final de la calle norte. Tiene arcos blancos, parrilla y lavamanos."),
    (v2(19.2, 110.6), "Este árbol tiene su propio anillo de concreto, con bancas alrededor."),
    (v2(-60.6, 84.0), "Este parque va de una calle a la otra y tiene estacionamiento para visitas."),
    (v2(-87.0, -207.0), "Junto al muro norte también hay columpios y bancas."),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Mandos {
    /// Hacia dónde empuja la persona, relativo a la cámara: x derecha, y adelante. Largo máximo 1.
    pub empuje: V2,
    pub salta: bool,
    /// Va a toda prisa.
    pub corre: bool,
}

pub struct Paseo {
    pub p: V3,
    pub vel: V3,
    pub giro: f32,
    pub paso: f32,
    pub rapidez: f32,
    pub en_suelo: bool,
    pub tiempo_quieto: f32,
    /// Rumbo de la cámara y su inclinación.
    pub yaw: f32,
    pub pitch: f32,
    pub halladas: [bool; 7],
    pub ojo: V3,
    pub mira: V3,
    /// Qué tanto va a toda prisa, de 0 a 1.
    pub prisa: f32,
    /// Distancia de la cámara (1 = la normal), la que se pidió, y qué parte cabe sin meterse en una casa.
    lejos: f32,
    lejos_meta: f32,
    libre: f32,
    /// Bajada en la hoja, cuando el paseo empieza desde el aire.
    baja: Option<Bajada>,
    /// Segundos que le quedan de festejar.
    festeja: f32,
}

/// De dónde a dónde baja y cuánto va del camino, de 0 a 1.
struct Bajada {
    de: V3,
    a: V3,
    t: f32,
    dura: f32,
}

pub const CORRE: f32 = 6.4;

/// Metros que avanza en cada ciclo de patas.
const ZANCADA: f32 = 2.7;

/// A toda prisa corre esto más rápido.
const PRISA: f32 = 0.75;
/// Qué tanto se puede acercar y alejar la cámara: de lejos se alcanza a ver un poste entero, pero no el árbol grande.
const LEJOS: (f32, f32) = (0.55, 3.6);
/// Distancia normal de la cámara.
const DETRAS: f32 = 4.3;

impl Paseo {
    pub fn new() -> Paseo {
        let p = v2(172.0, -52.0);
        let mut s = Paseo {
            p: p.y(piso(p)),
            vel: V3::CERO,
            giro: 1.9,
            paso: 0.0,
            rapidez: 0.0,
            en_suelo: true,
            tiempo_quieto: 0.0,
            yaw: 1.9,
            pitch: 0.20,
            halladas: [false; 7],
            ojo: V3::CERO,
            mira: V3::CERO,
            prisa: 0.0,
            lejos: 1.0,
            lejos_meta: 1.0,
            libre: 1.0,
            baja: None,
            festeja: 0.0,
        };
        s.camara(1.0, 1.6);
        s
    }

    /// Acerca o aleja la cámara: multiplica la distancia por `k`.
    pub fn acerca(&mut self, k: f32) {
        self.lejos_meta = (self.lejos_meta * k).clamp(LEJOS.0, LEJOS.1);
    }

    /// Empieza donde está Praditos, con la cámara mirando hacia `yaw`. Si va por el aire, primero baja en su hoja hasta `suelo`.
    pub fn desde(p: V3, giro: f32, yaw: f32, suelo: V2, terreno: &Terreno, avance: f32) -> Paseo {
        let mut s = Paseo::new();
        let vuela = p.y > piso(p.xz()) + 3.0;
        let q = terreno.libera(if vuela { suelo } else { p.xz() }, 0.34, avance);
        s.p = q.y(piso(q));
        s.giro = giro;
        s.yaw = yaw;
        if vuela {
            let d = q - p.xz();
            s.yaw = d.x.atan2(d.y);
            s.giro = s.yaw;
            s.baja = Some(Bajada { de: p, a: s.p, t: 0.0, dura: ((p - s.p).len() / 62.0).clamp(2.4, 4.6) });
            s.p = p;
            s.pitch = 0.42;
        }
        s.camara(1.0, 1.6);
        s
    }

    /// ¿Todavía viene bajando?
    pub fn vuela(&self) -> bool {
        self.baja.is_some()
    }

    /// Un cuadro de la bajada: rápido al principio y suave al tocar el suelo.
    fn desciende(&mut self, dt: f32) -> bool {
        let Some(b) = &mut self.baja else { return false };
        b.t = (b.t + dt / b.dura).min(1.0);
        let u = 1.0 - b.t;
        let k = 1.0 - u * u * u;
        // Avanza primero y cae después, con un balanceo que se apaga.
        let h = 1.0 - u * u;
        let lado = (b.a - b.de).xz().norm().perp() * ((b.t * 7.0).sin() * 1.4 * u);
        let antes = self.p;
        self.p = v3(mezcla(b.de.x, b.a.x, k) + lado.x, mezcla(b.de.y, b.a.y, h * (2.0 - h)), mezcla(b.de.z, b.a.z, k) + lado.y);
        self.vel = if dt > 0.0 { (self.p - antes) / dt } else { V3::CERO };
        let (t, a) = (b.t, b.a);
        self.pitch = mezcla(0.42, 0.20, suave(0.6, 1.0, t));
        if t >= 1.0 {
            self.p = a;
            self.vel = V3::CERO;
            self.baja = None;
        }
        self.rapidez = 0.0;
        self.camara(1.0 - (-dt * 9.0).exp(), mezcla(2.2, 1.0, suave(0.5, 1.0, t)));
        true
    }

    /// Metió gol: brinca un rato, de cara a la cámara si no lo están moviendo.
    pub fn gol(&mut self) {
        self.festeja = 3.8;
    }

    pub fn cuantas(&self) -> usize {
        self.halladas.iter().filter(|h| **h).count()
    }

    /// La semilla que falta más cerca.
    pub fn siguiente(&self) -> Option<(usize, V2)> {
        SEMILLAS
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.halladas[*i])
            .map(|(i, s)| (i, s.0))
            .min_by(|a, b| (a.1 - self.p.xz()).len().total_cmp(&(b.1 - self.p.xz()).len()))
    }

    /// Avanza un cuadro. Devuelve la semilla encontrada, si la hubo.
    pub fn cuadro(&mut self, m: &Mandos, dt: f32, terreno: &Terreno, avance: f32) -> Option<usize> {
        let dt = dt.min(0.05);
        if self.desciende(dt) {
            return None;
        }
        let e = m.empuje;
        let fuerza = e.len().min(1.0);
        // Adelante de la cámara en el plano.
        let ade = v2(self.yaw.sin(), self.yaw.cos());
        let der = v2(-ade.y, ade.x);
        let prisa = if m.corre && fuerza > 0.05 { 1.0 } else { 0.0 };
        self.prisa += (prisa - self.prisa) * (1.0 - (-dt * 4.5).exp());
        let quiere = (ade * e.y + der * e.x) * (CORRE * (1.0 + PRISA * self.prisa));
        let k = 1.0 - (-dt * if fuerza > 0.05 { 7.0 } else { 9.0 }).exp();
        self.vel.x += (quiere.x - self.vel.x) * k;
        self.vel.z += (quiere.y - self.vel.z) * k;
        if m.salta && self.en_suelo {
            self.vel.y = 5.4;
            self.en_suelo = false;
        }
        // Avanza en pasos cortos: aunque vaya rápido, no alcanza a saltarse una pared.
        let avanza = v2(self.vel.x, self.vel.z) * dt;
        let pasos = (avanza.len() / 0.22).ceil().max(1.0);
        for _ in 0..pasos as usize {
            let q = terreno.libera(self.p.xz() + avanza / pasos, 0.34, avance);
            // Sube solo los escalones bajos; los demás, saltando.
            let aqui = if self.en_suelo { self.p.y.max(piso(self.p.xz())) } else { self.p.y };
            if piso(q) - aqui > 0.50 {
                self.vel.x *= 0.2;
                self.vel.z *= 0.2;
                break;
            }
            self.p.x = q.x;
            self.p.z = q.y;
        }
        let h = piso(self.p.xz());
        if self.en_suelo {
            if self.p.y - h > 0.25 {
                self.en_suelo = false;
            } else {
                self.p.y += (h - self.p.y) * (1.0 - (-dt * 18.0).exp());
            }
        } else {
            self.vel.y -= 15.5 * dt;
            self.p.y += self.vel.y * dt;
            if self.p.y <= h {
                self.p.y = h;
                self.vel.y = 0.0;
                self.en_suelo = true;
            }
        }
        self.rapidez = v2(self.vel.x, self.vel.z).len();
        self.festeja = (self.festeja - dt).max(0.0);
        let posa = self.festeja > 0.0 && self.rapidez < 0.5;
        if self.rapidez > 0.25 || posa {
            let meta = if posa { self.yaw + PI } else { self.vel.x.atan2(self.vel.z) };
            let mut d = (meta - self.giro).rem_euclid(TAU);
            if d > PI {
                d -= TAU;
            }
            self.giro += d * (1.0 - (-dt * 9.0).exp());
            self.tiempo_quieto = 0.0;
        } else {
            self.tiempo_quieto += dt;
        }
        // A toda prisa la zancada es más larga, no solo más seguida.
        self.paso += self.rapidez * dt / (ZANCADA * (1.0 + 0.35 * self.prisa));
        // La cámara se acomoda detrás mientras corre hacia adelante.
        if fuerza > 0.2 && e.y > -0.3 {
            self.yaw -= e.x * dt * 1.5;
        }
        self.lejos += (self.lejos_meta - self.lejos) * (1.0 - (-dt * 7.0).exp());
        let (foco, ojo) = self.detras(self.lejos);
        let libre = (terreno.despeja(foco, ojo, avance) * 0.97).max(1.1 / (DETRAS * self.lejos)).min(1.0);
        // Se acerca de inmediato y se aleja con calma.
        self.libre += (libre - self.libre) * (1.0 - (-dt * if libre < self.libre { 18.0 } else { 2.6 }).exp());
        self.camara(1.0 - (-dt * 7.0).exp(), 1.0);
        let hallo = SEMILLAS.iter().enumerate().find(|(i, s)| !self.halladas[*i] && (s.0 - self.p.xz()).len() < 1.35).map(|x| x.0);
        if let Some(i) = hallo {
            self.halladas[i] = true;
        }
        hallo
    }

    /// La cabeza de Praditos y dónde va la cámara a `lejos` veces la distancia normal.
    fn detras(&self, lejos: f32) -> (V3, V3) {
        let d = DETRAS * lejos;
        let (s, c) = self.pitch.sin_cos();
        let foco = self.p + v3(0.0, 1.30, 0.0);
        (foco, foco - v3(self.yaw.sin(), 0.0, self.yaw.cos()) * (d * c) + v3(0.0, d * s, 0.0))
    }

    fn camara(&mut self, k: f32, lejos: f32) {
        let lejos = lejos * self.lejos * self.libre;
        let (_, meta) = self.detras(lejos);
        // De lejos mira un poco más arriba, para que quepan los postes.
        let sube = 0.95 + 0.50 * (lejos - 1.0).max(0.0);
        let mira = self.p + v3(0.0, sube, 0.0) + v3(self.yaw.sin(), 0.0, self.yaw.cos()) * 0.9;
        if k >= 1.0 {
            self.ojo = meta;
            self.mira = mira;
        } else {
            self.ojo = self.ojo.lerp(meta, k);
            self.mira = self.mira.lerp(mira, (k * 1.6).min(1.0));
        }
        let h = piso(self.ojo.xz()) + 0.35;
        self.ojo.y = self.ojo.y.max(h);
    }

    pub fn gesto(&self) -> Gesto {
        if self.vuela() {
            Gesto::Vuela
        } else if !self.en_suelo {
            Gesto::Salta
        } else if self.rapidez > 0.5 {
            Gesto::Corre
        } else if self.festeja > 0.0 {
            Gesto::Celebra
        } else if self.tiempo_quieto > 14.0 {
            Gesto::Sentado
        } else {
            Gesto::Quieto
        }
    }
}

impl Default for Paseo {
    fn default() -> Self {
        Paseo::new()
    }
}

// ---------------------------------------------------------------- vehículos

/// Recorrido cerrado por las calles. Cada punto es un cruce de ejes y a cuántos metros a la derecha del eje se va
/// desde ahí hasta el siguiente.
fn ruta(vueltas: &[(V2, f32)]) -> Vec<V2> {
    // Desplaza cada tramo a su carril y une las esquinas con arcos.
    let n = vueltas.len();
    let mut v = Vec::new();
    for i in 0..n {
        let ((a, da), (b, db), (c, _)) = (vueltas[(i + n - 1) % n], vueltas[i], vueltas[(i + 1) % n]);
        let (u, w) = ((b - a).norm(), (c - b).norm());
        // En Honduras se maneja por la derecha.
        let (du, dw) = (v2(-u.y, u.x) * da, v2(-w.y, w.x) * db);
        let r = 7.5f32.min((b - a).len() * 0.4).min((c - b).len() * 0.4);
        let (p, q) = (b - u * r + du, b + w * r + dw);
        // La curva se dobla hacia donde se cruzan los dos carriles.
        let k = u.cruz(w);
        let m = if k.abs() < 0.12 { b + (du + dw) * 0.5 } else { (b + du + u * ((dw - du).cruz(w) / k)).lerp(b, 0.3 * (1.0 - suave(3.0, 6.0, da.max(db)))) };
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            v.push(p.lerp(m, t).lerp(m.lerp(q, t), t));
        }
    }
    v
}

struct Marcha {
    puntos: Vec<V2>,
    largo: Vec<f32>,
    s: f32,
    tipo: usize,
    color: [f32; 3],
    rapidez: f32,
    /// Velocidad del momento: baja frente a la tranca y sube en el bulevar.
    v: f32,
}

pub struct Trafico {
    v: Vec<Marcha>,
    /// Qué tan levantada está cada tranca, de 0 a 1: salida y entrada.
    pub plumas: [f32; 2],
}

impl Default for Trafico {
    fn default() -> Self {
        // Entra por el carril este del pórtico, da la vuelta por la calle este, sale por el oeste y regresa por el bulevar.
        let eje = |z: f32, d: f32| (avenida(z), d);
        let entra = [
            eje(209.6, CARRIL),
            eje(160.0, 5.2),
            eje(142.0, 4.2),
            (v2(0.3, 35.0), 1.7),
            // Le da la vuelta al redondel por su derecha.
            (v2(128.2, 117.9), 0.0),
            (v2(131.3, 127.7), 0.0),
            (v2(135.6, 132.4), 0.0),
            (v2(137.4, 145.0), 1.7),
            (v2(128.5, 169.5), 1.7),
            (v2(5.1, 134.7), 4.9),
            eje(160.0, CARRIL),
            eje(209.6, 6.3),
            (v2(-70.0, 204.5), 6.3),
            (v2(8.0, 210.0), 6.3),
            (v2(66.0, 226.8), 6.3),
        ];
        let oeste = [(v2(-2.8, -27.3), 1.7), (v2(-134.0, -111.0), 1.7), (v2(-140.3, -51.8), 1.7), (v2(0.3, 36.6), 3.0)];
        let norte = [(v2(41.7, -153.0), 1.7), (v2(46.5, -58.3), 1.7), (v2(101.6, -23.3), 1.7), (v2(96.5, -134.9), 1.7)];
        let hace = |p: &[(V2, f32)], tipo, color, s: f32, rapidez| {
            let puntos = ruta(p);
            let mut largo = vec![0.0];
            for i in 0..puntos.len() {
                largo.push(largo[i] + (puntos[(i + 1) % puntos.len()] - puntos[i]).len());
            }
            let total = largo[puntos.len()];
            Marcha { puntos, largo, s: s * total, tipo, color, rapidez, v: rapidez }
        };
        Trafico {
            v: vec![hace(&entra, 2, [0.86, 0.87, 0.88], 0.985, 5.2), hace(&oeste, 0, [0.12, 0.20, 0.36], 0.3, 4.6), hace(&norte, 1, [0.55, 0.10, 0.09], 0.6, 4.2)],
            plumas: [0.0; 2],
        }
    }
}

impl Trafico {
    /// Mueve los vehículos y devuelve (tipo, lugar, rumbo, color) de cada uno.
    pub fn cuadro(&mut self, dt: f32) -> Vec<(usize, Copia)> {
        let dt = dt.min(0.1);
        let mut cerca = [false; 2];
        let r = self
            .v
            .iter_mut()
            .map(|m| {
                let total = *m.largo.last().unwrap();
                m.s = (m.s + m.v * dt) % total;
                let i = m.largo.partition_point(|l| *l <= m.s).saturating_sub(1).min(m.puntos.len() - 1);
                let (a, b) = (m.puntos[i], m.puntos[(i + 1) % m.puntos.len()]);
                let t = (m.s - m.largo[i]) / (m.largo[i + 1] - m.largo[i]).max(1e-4);
                let p = a.lerp(b, t);
                // El rumbo se toma un poco adelante para que gire suave.
                let c = m.puntos[(i + 2) % m.puntos.len()];
                let d = (b - a).norm().lerp((c - b).norm(), t * 0.5);
                // En el marco del pórtico, cada carril tiene su tranca antes del portón.
                let l = (p - PORTICO).y(0.0).gira_y(-PORTICO_GIRO);
                let mut meta = if dist_via(p) < 0.0 { 9.0 } else { m.rapidez };
                if l.x.abs() < 10.0 && l.z.abs() < 24.0 {
                    let k = (l.x > 0.0) as usize;
                    // Cuánto falta para la tranca; negativo cuando ya pasó.
                    let falta = if k == 1 { l.z - 1.7 } else { -2.6 - l.z };
                    cerca[k] |= falta > -5.5 && falta < 15.0;
                    if falta > 0.0 && falta < 13.0 {
                        meta = 2.4;
                    }
                }
                m.v += (meta - m.v) * (1.0 - (-dt * 1.6).exp());
                (m.tipo, Copia { p: p.y(0.02), giro: (-d.y).atan2(d.x), tam: 1.0, tinte: m.color, orden: 0.0 })
            })
            .collect();
        for (k, c) in cerca.into_iter().enumerate() {
            self.plumas[k] += (if c { 1.0 } else { 0.0 } - self.plumas[k]) * (1.0 - (-dt * 1.9).exp());
        }
        r
    }
}

// ---------------------------------------------------------------- aves

/// Garzas que cruzan despacio sobre el parque.
pub fn aves(t: f32, noche: f32) -> Vec<Copia> {
    if noche > 0.6 {
        return Vec::new();
    }
    (0..11)
        .map(|i| {
            // Dos grupos en V que dan vueltas largas.
            let g = (i / 6) as f32;
            let k = (i % 6) as f32;
            let lado = if i % 2 == 0 { 1.0 } else { -1.0 };
            let w = 0.055 + g * 0.012;
            let a = -(t * w + g * 2.7) + k * 0.018;
            let r = 150.0 + g * 60.0 + lado * k * 1.7;
            let c = v2(120.0 - g * 70.0, -20.0);
            let p = c + v2(a.cos(), a.sin() * 0.8) * r;
            let d = v2(a.sin(), -a.cos() * 0.8);
            Copia { p: p.y(34.0 + g * 13.0 + k * 0.6 + 2.0 * (t * 0.3 + k).sin()), giro: (-d.y).atan2(d.x), tam: 1.15, tinte: [1.0; 3], orden: 0.0 }
        })
        .collect()
}

// ---------------------------------------------------------------- lluvia de peces

struct Pez {
    p: V3,
    v: V3,
    giro: V3,
    ang: f32,
    vida: f32,
    salta: f32,
}

/// En el departamento de Yoro se cuenta que llueven peces. Aquí también.
pub struct Cardumen {
    v: Vec<Pez>,
    az: Azar,
    faltan: usize,
    cada: f32,
}

impl Cardumen {
    pub fn new(cuantos: usize) -> Cardumen {
        Cardumen { v: Vec::new(), az: Azar::new(1856), faltan: cuantos, cada: 0.0 }
    }
    pub fn termino(&self) -> bool {
        self.faltan == 0 && self.v.is_empty()
    }

    /// Hace caer peces alrededor de `centro`, con rebotes y coletazos. Devuelve dónde va cada uno.
    pub fn cuadro(&mut self, dt: f32, centro: V2) -> Vec<M4> {
        let dt = dt.min(0.04);
        self.cada -= dt;
        while self.faltan > 0 && self.cada <= 0.0 && self.v.len() < 150 {
            self.cada += 0.035;
            self.faltan -= 1;
            let (a, r) = (self.az.en(0.0, TAU), 13.0 * self.az.f().sqrt());
            let p = centro + v2(a.cos(), a.sin()) * r;
            let y = self.az.en(11.0, 17.0);
            self.v.push(Pez {
                p: p.y(y),
                v: v3(self.az.en(-0.6, 0.6), -6.0, self.az.en(-0.6, 0.6)),
                giro: self.az.dir(),
                ang: self.az.en(0.0, TAU),
                vida: self.az.en(4.5, 8.0),
                salta: self.az.en(0.2, 0.9),
            });
        }
        self.cada = self.cada.max(-0.05);
        let az = &mut self.az;
        for f in &mut self.v {
            let h = piso(f.p.xz()) + 0.05;
            f.v.y -= 9.8 * dt;
            f.p += f.v * dt;
            f.ang += dt * if f.p.y > h + 0.3 { 5.0 } else { 1.5 };
            if f.p.y < h {
                f.p.y = h;
                if f.v.y < -2.2 {
                    f.v = v3(f.v.x + az.en(-1.0, 1.0), -f.v.y * 0.28, f.v.z + az.en(-1.0, 1.0));
                } else {
                    f.v = v3(0.0, 0.0, 0.0);
                    f.salta -= dt;
                    if f.salta < 0.0 {
                        // Coletazo.
                        f.salta = az.en(0.35, 1.3);
                        f.v = v3(az.en(-0.7, 0.7), az.en(1.0, 2.1), az.en(-0.7, 0.7));
                        f.giro = az.dir();
                    }
                }
                f.vida -= dt;
            }
        }
        self.v.retain(|f| f.vida > 0.0);
        self.v
            .iter()
            .map(|f| {
                let quieto = f.v.len2() < 0.01;
                let k = suave(0.0, 0.7, f.vida);
                // En el suelo quedan de lado.
                let g = if quieto { M4::gira_y(f.ang) * M4::gira(v3(1.0, 0.0, 0.0), PI * 0.5) } else { M4::gira(f.giro, f.ang) };
                M4::mueve(f.p) * g * M4::escala(v3(k, k, k) * 1.7)
            })
            .collect()
    }
}

/// Semilla dorada: gota con capuchón, como la bellota de una ardilla.
pub fn semilla() -> crate::malla::Malla {
    use crate::malla::*;
    let mut m = Malla::new();
    m.torno(V3::CERO, &[(0.0, -0.17), (0.035, -0.14), (0.085, -0.06), (0.105, 0.02), (0.098, 0.07), (0.0, 0.075)], 16, pinta(0xf2b533, 0.25, Mat::Metal).con_luz(90));
    m.torno(v3(0.0, 0.06, 0.0), &[(0.115, -0.012), (0.122, 0.02), (0.10, 0.062), (0.05, 0.088), (0.0, 0.094)], 16, pinta(0x8a5a30, 0.8, Mat::Pelo));
    m.cilindro(v3(0.0, 0.14, 0.0), v3(0.02, 0.205, 0.0), 0.012, 0.009, 6, pinta(0x6b4524, 0.8, Mat::Pelo));
    m
}

/// Hoja grande de la que se cuelga Praditos para bajar volando.
pub fn paracaidas() -> crate::malla::Malla {
    use crate::malla::*;
    let mut m = Malla::new();
    let k = pinta(0x55802f, 0.6, Mat::Seto);
    let n = 12;
    let borde = |t: f32| (t * PI).sin().max(0.0).powf(0.7) * (1.0 - 0.32 * t) * 0.92;
    let p = |t: f32, s: f32| {
        let w = borde(t) * s;
        v3(w, 1.95 + 0.34 * (t * PI).sin() - 0.42 * s * s - 0.10 * s.abs(), -1.35 + 2.75 * t)
    };
    let base = m.v.len() as u32;
    for i in 0..=n {
        for j in 0..=8 {
            let (t, s) = (i as f32 / n as f32, j as f32 / 4.0 - 1.0);
            let e = 0.01;
            let nn = (p(t, s + e) - p(t, s - e)).cross(p((t + e).min(1.0), s) - p((t - e).max(0.0), s)).norm();
            let nn = if nn.y < 0.0 { -nn } else { nn };
            let nn = if nn.len2() < 0.5 { V3::ARRIBA } else { nn };
            m.vert(p(t, s), nn, v2(s, t), if j == 4 { pinta(0x9fb765, 0.6, Mat::Pelo) } else { k }, 1.0);
        }
    }
    for i in 0..n as u32 {
        for j in 0..8u32 {
            let a = base + i * 9 + j;
            m.tri(a, a + 9, a + 10);
            m.tri(a, a + 10, a + 1);
        }
    }
    let tallo = pinta(0x7c9a4a, 0.7, Mat::Pelo);
    for s in [-1.0f32, 1.0] {
        m.tubo(&[v3(0.325 * s, 0.60, 0.075), v3(0.345 * s, 1.20, 0.05), v3(0.42 * s, 1.92, 0.0)], &[0.013, 0.012, 0.009], 6, tallo, true);
    }
    m
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn los_vehiculos_van_por_la_calle_y_despacio() {
        let mut t = Trafico::default();
        let mut antes = t.cuadro(0.0);
        let mut paso = [false; 2];
        for i in 0..6000 {
            let v = t.cuadro(0.05);
            for (a, b) in antes.iter().zip(&v) {
                let p = b.1.p.xz();
                let d = (a.1.p - b.1.p).len() / 0.05;
                let afuera = dist_via(p) < 14.0 && !dentro(p, &CONTORNO);
                assert!(d < if afuera { 9.3 } else { 5.56 + 0.3 }, "va muy rápido en {p:?}: {d} m/s");
                // El centro del vehículo va siempre a 85 cm o más del borde.
                assert!(dist_calle(p) < -0.85 || dist_via(p) < 0.5, "paso {i}, tipo {}: {p:?} a {}", b.0, dist_calle(p));
                // Por el pórtico pasa por su carril, entre la hoja cerrada y la orilla: ni por la caseta ni por el portón.
                let l = (p - PORTICO).y(0.0).gira_y(-PORTICO_GIRO);
                if l.z.abs() < 6.0 && l.x.abs() < 12.0 {
                    assert!(l.x.abs() - 0.98 > HOJA.1 && l.x.abs() + 0.98 < ORILLA, "atraviesa la caseta o el portón: {l:?}");
                    let k = (l.x > 0.0) as usize;
                    paso[k] = true;
                    // Entra por el este y sale por el oeste, con la tranca arriba.
                    assert_eq!(b.1.p.z < a.1.p.z, k == 1, "va en contra en {p:?}");
                    let falta = if k == 1 { l.z - 1.7 } else { -2.6 - l.z };
                    if falta.abs() < 2.4 {
                        assert!(t.plumas[k] > 0.85, "la tranca {k} está a {} con el vehículo a {falta}", t.plumas[k]);
                    }
                }
                for (a, b, w) in JARDINERAS_AVENIDA {
                    assert!(dist_seg(p, a, b) > w + 0.95, "pisa una jardinera en {p:?}");
                }
                assert!((p - REDONDEL.0).len() > REDONDEL.1 + 0.95, "pisa el redondel del árbol en {p:?}");
            }
            antes = v;
        }
        assert_eq!(paso, [true; 2], "el vehículo debe entrar y salir");
    }

    #[test]
    fn praditos_no_atraviesa_nada() {
        let t = Terreno::default();
        let mut az = Azar::new(5);
        for (inicio, n) in [(v2(172.0, -52.0), 9000), (v2(20.0, 120.0), 6000), (v2(-100.0, -204.0), 6000), (v2(12.0, 150.0), 6000)] {
            let mut s = Paseo::desde(inicio.y(0.0), 0.0, 0.0, inicio, &t, 0.5);
            for i in 0..n {
                if i % 240 == 0 {
                    s.yaw = az.en(0.0, TAU);
                }
                // La mitad del tiempo va a toda prisa, y a ratos en un equipo lento.
                let m = Mandos { empuje: v2(az.en(-0.2, 0.2), 1.0), salta: az.si(0.01), corre: (i / 480) % 2 == 1 };
                let antes = s.p.xz();
                s.cuadro(&m, if (i / 720) % 3 == 2 { 0.05 } else { 1.0 / 60.0 }, &t, 0.5);
                let p = s.p.xz();
                assert!(s.p.y.is_finite() && s.p.y > -0.2 && s.p.y < 5.0, "{:?}", s.p);
                assert!((p - ARBOL).len() > 2.4);
                for (a, b, _) in &t.muros {
                    // No cambia de lado de ningún muro.
                    let (u, l) = ((*b - *a).norm(), (*b - *a).len());
                    let lado = |q: V2| (q - *a).cruz(u);
                    let x = (p - *a).dot(u);
                    assert!(lado(antes) * lado(p) > 0.0 || x < 0.0 || x > l || (antes - p).len() > 2.0, "atravesó el muro {a:?}-{b:?} en {p:?}");
                }
                let (c, m) = ANTESALA;
                assert!(dentro(p, &CONTORNO) || ((p.x - c.x).abs() <= m.x + 0.01 && p.y > 160.0 && p.y <= c.y + m.y), "se salió: {p:?}");
            }
        }
    }

    /// Desde el aire baja en la hoja, toca el suelo y sigue caminando.
    #[test]
    fn baja_volando_y_camina() {
        let t = Terreno::default();
        let de = v3(40.0, 300.0, 200.0);
        let mut s = Paseo::desde(de, 0.0, 0.0, v2(18.0, 112.0), &t, 0.5);
        assert!(s.vuela() && s.gesto() == Gesto::Vuela);
        let mut alto = s.p.y;
        let mut n = 0;
        while s.vuela() {
            s.cuadro(&Mandos::default(), 1.0 / 60.0, &t, 0.5);
            assert!(s.p.y <= alto + 1e-3 && s.ojo.y > piso(s.ojo.xz()) + 0.3, "{:?}", s.p);
            alto = s.p.y;
            n += 1;
            assert!(n < 400, "no termina de bajar");
        }
        assert!((s.p.y - piso(s.p.xz())).abs() < 0.01);
        assert!((s.p.xz() - v2(18.0, 112.0)).len() < 2.0);
        for _ in 0..60 {
            s.cuadro(&ADELANTE, 1.0 / 60.0, &t, 0.5);
        }
        assert_eq!(s.gesto(), Gesto::Corre);
    }

    const ADELANTE: Mandos = Mandos { empuje: v2(0.0, 1.0), salta: false, corre: false };

    /// A toda prisa corre más, y la cámara se acerca y se aleja sin meterse en las casas.
    #[test]
    fn la_prisa_y_la_camara() {
        let t = Terreno::default();
        // Por la avenida, hacia el norte.
        let inicio = v2(4.6, 120.0);
        let corre = |prisa: bool| {
            let mut s = Paseo::desde(inicio.y(0.0), PI, PI, inicio, &t, 1.0);
            let mut max = 0.0f32;
            for _ in 0..200 {
                s.cuadro(&Mandos { corre: prisa, ..ADELANTE }, 1.0 / 60.0, &t, 1.0);
                max = max.max(s.rapidez);
            }
            max
        };
        let (normal, prisa) = (corre(false), corre(true));
        assert!((normal - CORRE).abs() < 0.2 && prisa > normal * 1.6 && prisa < normal * 1.9, "{normal} {prisa}");
        let mut s = Paseo::desde(inicio.y(0.0), PI, PI, inicio, &t, 1.0);
        let dist = |s: &mut Paseo, k: f32| {
            s.acerca(k);
            for _ in 0..240 {
                s.cuadro(&Mandos::default(), 1.0 / 60.0, &t, 1.0);
            }
            (s.ojo - s.p).len()
        };
        let (cerca, lejos) = (dist(&mut s, 0.01), dist(&mut s, 1e4));
        assert!(cerca < 3.2 && lejos > 13.0 && lejos < 18.0, "de {cerca} a {lejos} m");
        // Pegado al frente de una casa, de espaldas a ella, la cámara no queda adentro.
        for c in t.casas.iter().step_by(7) {
            let p = t.libera(c.centro + c.frente * (c.fondo * 0.5 + 0.6), 0.34, 1.0);
            let yaw = c.frente.x.atan2(c.frente.y);
            let mut s = Paseo::desde(p.y(0.0), yaw, yaw, p, &t, 1.0);
            s.acerca(1e4);
            for _ in 0..240 {
                s.cuadro(&Mandos::default(), 1.0 / 60.0, &t, 1.0);
            }
            let q = s.ojo.xz();
            assert!(s.ojo.y > ALTO_CASA - 0.5 || (t.libera(q, 0.05, 1.0) - q).len() < 0.05, "la cámara quedó dentro de una casa: {:?}", s.ojo);
        }
    }

    #[test]
    fn todas_las_semillas_se_alcanzan() {
        let t = Terreno::default();
        for (i, (p, _)) in SEMILLAS.iter().enumerate() {
            let q = t.libera(*p, 0.34, 1.0);
            assert!((q - *p).len() < 1.0, "la semilla {i} queda dentro de algo: {p:?} -> {q:?}");
            assert!(piso(*p) < 1.4);
        }
        // Caminando en línea recta hacia una semilla, se recoge.
        let mut s = Paseo::new();
        let mut hallo = None;
        for _ in 0..1200 {
            let d = SEMILLAS[1].0 - s.p.xz();
            s.yaw = d.x.atan2(d.y);
            hallo = hallo.or(s.cuadro(&ADELANTE, 1.0 / 60.0, &t, 0.5));
        }
        assert_eq!(hallo, Some(1));
        assert_eq!(s.cuantas(), 1);
    }

    #[test]
    fn llueven_peces_y_se_van() {
        let mut c = Cardumen::new(90);
        let mut max = 0;
        for _ in 0..60 * 25 {
            max = max.max(c.cuadro(1.0 / 60.0, v2(196.0, -30.0)).len());
        }
        assert!(max > 50, "{max}");
        assert!(c.termino());
    }

    #[test]
    fn piezas_sanas() {
        for m in [semilla(), paracaidas()] {
            assert!(!m.v.is_empty() && m.i.iter().all(|i| (*i as usize) < m.v.len()));
            assert!(m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite())));
        }
        assert_eq!(aves(3.0, 0.0).len(), 11);
        assert!(aves(3.0, 1.0).is_empty());
    }
}
