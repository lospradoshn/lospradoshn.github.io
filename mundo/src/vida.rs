//! Lo que se mueve: vehículos, aves, la lluvia de peces y el paseo de Praditos.
//! Solo cálculo: la escena recibe posiciones y las dibuja.

use crate::casas::Copia;
use crate::mates::*;
use crate::praditos::Gesto;
use crate::trazado::*;

// ---------------------------------------------------------------- pisos y obstáculos

/// Altura donde se puede estar parado: terreno, gradas, kiosco y pabellón.
pub fn piso(p: V2) -> f32 {
    let mut h = altura(p);
    let q = p - PLAZOLETA;
    let r = q.len();
    let e = eje_gradas();
    if q.cruz(e).atan2(q.dot(e)).abs() < GRADAS_ABRE {
        for (g, y) in GRADAS {
            if r > g && r < g + 0.95 {
                h = h.max(y);
            }
        }
    }
    if (p - KIOSCO).len() < 3.9 {
        h = h.max(0.22);
    }
    let l = (p - PABELLON).y(0.0).gira_y(-0.30);
    if l.x.abs() < 6.6 && l.z.abs() < 4.6 {
        h = h.max(0.21);
    }
    h
}

/// Obstáculos redondos: centro y radio.
fn redondos() -> Vec<(V2, f32)> {
    let mut v = vec![(ARBOL, 2.5), (KIOSCO, 0.75), (CIRCULO + v2(-3.4, -0.6), 1.1), (CIRCULO + v2(1.6, 1.6), 1.1)];
    v.extend(ARBOLES.iter().map(|(p, r)| (*p, r * 0.10)));
    v.extend(postes().iter().map(|p| (p.p, 0.2)));
    v.extend(faroles().iter().map(|p| (*p, 0.12)));
    for i in 0..6 {
        let a = i as f32 / 6.0 * TAU + 0.3;
        v.push((KIOSCO + v2(a.cos(), a.sin()) * 3.6, 0.2));
    }
    v.push((PORTICO + v2(0.0, 0.9), 1.9));
    v.push((PORTICO + v2(0.0, -0.9), 1.9));
    v
}

/// Terreno por donde camina Praditos, con sus tropiezos.
pub struct Terreno {
    redondos: Vec<(V2, f32)>,
    casas: Vec<Parcela>,
}

impl Default for Terreno {
    fn default() -> Self {
        let mut casas = parcelas();
        casas.retain(|p| ARBOLES.iter().all(|(c, _)| (*c - p.centro).len() > 9.0));
        Terreno { redondos: redondos(), casas }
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
            let q = p - c.centro;
            if q.len2() > 200.0 {
                continue;
            }
            // Caja de la casa, sin el jardín del frente.
            let l = c.frente.perp();
            let (x, z) = (q.dot(l), q.dot(c.frente) + 2.2);
            let (mx, mz) = (5.3 + r, 6.4 + r);
            if x.abs() < mx && z.abs() < mz {
                let (dx, dz) = (mx - x.abs(), mz - z.abs());
                p += if dx < dz { l * (dx * x.signum()) } else { c.frente * (dz * z.signum()) };
            }
        }
        // No se sale de la residencial ni de la calle de entrada.
        if !dentro(p, &CONTORNO) && dist_calle(p) > 0.0 {
            let c = v2(20.0, 0.0);
            for _ in 0..40 {
                p = p.lerp(c, 0.004);
                if dentro(p, &CONTORNO) {
                    break;
                }
            }
        }
        if p.y > 214.0 {
            p.y = 214.0;
        }
        p
    }
}

// ---------------------------------------------------------------- paseo

/// Las semillas escondidas y lo que cuenta cada una.
pub const SEMILLAS: [(V2, &str); 7] = [
    (v2(179.5, -22.0), "Este es el árbol del logo de Los Prados. Las gradas miran a la plazoleta."),
    (v2(206.5, -27.5), "La plazoleta redonda también sale en el logo, al pie de las gradas."),
    (v2(190.0, -80.0), "Un sendero circular rodea los juegos. Las bancas miran hacia el centro."),
    (v2(157.5, -47.6), "El kiosco tiene seis lados y techo rojo."),
    (v2(164.0, -110.6), "El pabellón queda al final de la calle norte."),
    (v2(233.8, -101.0), "En esta jardinera crece un árbol joven. Algún día será grande."),
    (v2(26.0, 104.5), "Hay otros parques más pequeños entre las calles, con sus propios árboles."),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Mandos {
    /// Hacia dónde empuja la persona, relativo a la cámara: x derecha, y adelante. Largo máximo 1.
    pub empuje: V2,
    pub salta: bool,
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
}

pub const CORRE: f32 = 6.2;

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
        };
        s.camara(1.0, 1.6);
        s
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
        let e = m.empuje;
        let fuerza = e.len().min(1.0);
        // Adelante de la cámara en el plano.
        let ade = v2(self.yaw.sin(), self.yaw.cos());
        let der = v2(-ade.y, ade.x);
        let quiere = (ade * e.y + der * e.x) * CORRE;
        let k = 1.0 - (-dt * if fuerza > 0.05 { 7.0 } else { 9.0 }).exp();
        self.vel.x += (quiere.x - self.vel.x) * k;
        self.vel.z += (quiere.y - self.vel.z) * k;
        if m.salta && self.en_suelo {
            self.vel.y = 5.4;
            self.en_suelo = false;
        }
        let q = terreno.libera(v2(self.p.x + self.vel.x * dt, self.p.z + self.vel.z * dt), 0.34, avance);
        // Sube solo los escalones bajos; los demás, saltando.
        let (aqui, alla) = (self.p.y, piso(q));
        if alla - aqui > 0.50 {
            self.vel.x *= 0.2;
            self.vel.z *= 0.2;
        } else {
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
        if self.rapidez > 0.25 {
            let meta = self.vel.x.atan2(self.vel.z);
            let mut d = (meta - self.giro).rem_euclid(TAU);
            if d > PI {
                d -= TAU;
            }
            self.giro += d * (1.0 - (-dt * 11.0).exp());
            self.tiempo_quieto = 0.0;
        } else {
            self.tiempo_quieto += dt;
        }
        self.paso += self.rapidez * dt / 1.75;
        // La cámara se acomoda detrás mientras corre hacia adelante.
        if fuerza > 0.2 && e.y > -0.3 {
            self.yaw -= e.x * dt * 1.5;
        }
        self.camara(1.0 - (-dt * 7.0).exp(), 1.0);
        let hallo = SEMILLAS.iter().enumerate().find(|(i, s)| !self.halladas[*i] && (s.0 - self.p.xz()).len() < 1.35).map(|x| x.0);
        if let Some(i) = hallo {
            self.halladas[i] = true;
        }
        hallo
    }

    fn camara(&mut self, k: f32, lejos: f32) {
        let d = 4.3 * lejos;
        let (s, c) = self.pitch.sin_cos();
        let atras = v3(self.yaw.sin(), 0.0, self.yaw.cos());
        let meta = self.p + v3(0.0, 0.95, 0.0) - atras * (d * c) + v3(0.0, d * s + 0.35, 0.0);
        let mira = self.p + v3(0.0, 0.95, 0.0) + atras * 0.9;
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
        if !self.en_suelo {
            Gesto::Salta
        } else if self.rapidez > 0.5 {
            Gesto::Corre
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

/// Recorrido cerrado por las calles, en puntos del carril derecho.
fn ruta(vueltas: &[V2]) -> Vec<V2> {
    // Desplaza cada tramo a su carril y une las esquinas con arcos.
    let n = vueltas.len();
    let mut v = Vec::new();
    for i in 0..n {
        let (a, b, c) = (vueltas[(i + n - 1) % n], vueltas[i], vueltas[(i + 1) % n]);
        let (u, w) = ((b - a).norm(), (c - b).norm());
        // En Honduras se maneja por la derecha.
        let (du, dw) = (v2(-u.y, u.x) * 1.6, v2(-w.y, w.x) * 1.6);
        let r = 7.5f32.min((b - a).len() * 0.4).min((c - b).len() * 0.4);
        let (p, q) = (b - u * r + du, b + w * r + dw);
        // La curva se dobla hacia donde se cruzan los dos carriles.
        let k = u.cruz(w);
        let m = if k.abs() < 0.12 { b + (du + dw) * 0.5 } else { (b + du + u * ((dw - du).cruz(w) / k)).lerp(b, 0.3) };
        for k in 0..=6 {
            let t = k as f32 / 6.0;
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
}

pub struct Trafico {
    v: Vec<Marcha>,
    /// Qué tan levantada está la pluma, de 0 a 1.
    pub pluma: f32,
}

impl Default for Trafico {
    fn default() -> Self {
        // Entra por el pórtico, sube por la avenida y regresa por la calle este.
        let entra = [v2(8.5, 214.0), v2(1.8, 38.5), v2(141.5, 121.0), v2(122.5, 168.0), v2(4.8, 133.0)];
        let oeste = [v2(-4.5, -34.0), v2(-134.0, -106.0), v2(-140.3, -47.0), v2(-1.2, 28.5)];
        let norte = [v2(44.9, -151.0), v2(47.4, -57.5), v2(101.2, -25.1), v2(96.8, -134.9)];
        let hace = |p: &[V2], tipo, color, s: f32, rapidez| {
            let puntos = ruta(p);
            let mut largo = vec![0.0];
            for i in 0..puntos.len() {
                largo.push(largo[i] + (puntos[(i + 1) % puntos.len()] - puntos[i]).len());
            }
            let total = largo[puntos.len()];
            Marcha { puntos, largo, s: s * total, tipo, color, rapidez }
        };
        Trafico {
            v: vec![hace(&entra, 2, [0.86, 0.87, 0.88], 0.05, 5.2), hace(&oeste, 0, [0.12, 0.20, 0.36], 0.3, 4.6), hace(&norte, 1, [0.55, 0.10, 0.09], 0.6, 4.2)],
            pluma: 0.0,
        }
    }
}

impl Trafico {
    /// Mueve los vehículos y devuelve (tipo, lugar, rumbo, color) de cada uno.
    pub fn cuadro(&mut self, dt: f32) -> Vec<(usize, Copia)> {
        let dt = dt.min(0.1);
        let mut cerca = false;
        let r = self
            .v
            .iter_mut()
            .map(|m| {
                let total = *m.largo.last().unwrap();
                m.s = (m.s + m.rapidez * dt) % total;
                let i = m.largo.partition_point(|l| *l <= m.s).saturating_sub(1).min(m.puntos.len() - 1);
                let (a, b) = (m.puntos[i], m.puntos[(i + 1) % m.puntos.len()]);
                let t = (m.s - m.largo[i]) / (m.largo[i + 1] - m.largo[i]).max(1e-4);
                let p = a.lerp(b, t);
                // El rumbo se toma un poco adelante para que gire suave.
                let c = m.puntos[(i + 2) % m.puntos.len()];
                let d = (b - a).norm().lerp((c - b).norm(), t * 0.5);
                cerca |= (p - PORTICO).len() < 15.0;
                (m.tipo, Copia { p: p.y(0.02), giro: (-d.y).atan2(d.x), tam: 1.0, tinte: m.color, orden: 0.0 })
            })
            .collect();
        let meta = if cerca { 1.0 } else { 0.0 };
        self.pluma += (meta - self.pluma) * (1.0 - (-dt * 1.9).exp());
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
        m.tubo(&[v3(0.20 * s, 0.86, 0.06), v3(0.30 * s, 1.35, 0.05), v3(0.42 * s, 1.92, 0.0)], &[0.012, 0.011, 0.009], 5, tallo, true);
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
        for i in 0..9000 {
            let v = t.cuadro(0.05);
            for (a, b) in antes.iter().zip(&v) {
                let d = (a.1.p - b.1.p).len();
                assert!(d < 0.05 * 5.56 + 0.02, "pasa de 20 km/h: {} m/s", d / 0.05);
                let p = b.1.p.xz();
                // El centro del vehículo va siempre a 85 cm o más del borde.
                assert!(dist_calle(p) < -0.85 || dist_via(p) < 0.0, "paso {i}, tipo {}: {p:?} a {}", b.0, dist_calle(p));
            }
            antes = v;
        }
    }

    #[test]
    fn praditos_no_atraviesa_nada() {
        let t = Terreno::default();
        let mut az = Azar::new(5);
        let mut s = Paseo::new();
        for i in 0..20_000 {
            if i % 240 == 0 {
                s.yaw = az.en(0.0, TAU);
            }
            let m = Mandos { empuje: v2(az.en(-0.2, 0.2), 1.0), salta: az.si(0.01) };
            s.cuadro(&m, 1.0 / 60.0, &t, 0.5);
            assert!(s.p.y.is_finite() && s.p.y > -0.2 && s.p.y < 5.0, "{:?}", s.p);
            assert!((s.p.xz() - ARBOL).len() > 2.4);
            assert!(s.p.xz().len() < 340.0);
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
            let d = SEMILLAS[3].0 - s.p.xz();
            s.yaw = d.x.atan2(d.y);
            hallo = hallo.or(s.cuadro(&Mandos { empuje: v2(0.0, 1.0), salta: false }, 1.0 / 60.0, &t, 0.5));
        }
        assert_eq!(hallo, Some(3));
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
