//! La pelota de la cancha: rueda, rebota en los postes y en las paredes, y sabe cuándo entra en una portería.

use crate::malla::*;
use crate::mates::*;
use crate::parque::{PORTERIAS, tubos_de_porteria};
use crate::trazado::altura;
use crate::vida::{Terreno, piso};

/// Más grande que una de verdad, para que se vea desde lejos y le quede a Praditos.
pub const RADIO: f32 = 0.18;
const PESO: f32 = 9.8;
/// Cuántos goles hacen falta para que cambie de color.
const TRIPLETE: usize = 3;
/// Segundos entre el gol y el saque.
const SAQUE: f32 = 4.2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Suceso {
    Nada,
    /// Praditos la pateó, a tantos metros por segundo.
    Patada(f32),
    /// Pegó en un tubo de la portería.
    Poste,
    /// Entró: en cuál portería.
    Gol(usize),
}

pub struct Pelota {
    pub p: V3,
    pub v: V3,
    giro: M4,
    /// Segundos para poder patearla otra vez y para que vuelva al centro.
    espera: f32,
    saque: f32,
    /// Cuánto lleva lejos de la cancha y de Praditos.
    perdida: f32,
    pub goles: usize,
    tubos: Vec<(V3, V3, f32)>,
}

/// El centro de la cancha.
pub fn centro() -> V2 {
    (PORTERIAS[0].0 + PORTERIAS[1].0) * 0.5
}

/// Del mundo al marco de una portería: x a lo ancho, y hacia arriba, z hacia la cancha.
fn en_porteria(i: usize, p: V3) -> V3 {
    let (c, d) = PORTERIAS[i];
    let q = p - c.y(altura(c));
    let x = V3::ARRIBA.cross(d.y(0.0));
    v3(q.dot(x), q.y, q.xz().dot(d))
}

impl Default for Pelota {
    fn default() -> Self {
        let c = centro();
        let tubos = PORTERIAS
            .iter()
            .flat_map(|(c, d)| {
                let m = M4::coloca(c.y(altura(*c)), d.x.atan2(d.y), 1.0);
                tubos_de_porteria().map(|(a, b, r)| (m.punto(a), m.punto(b), r))
            })
            .collect();
        Pelota { p: c.y(piso(c) + RADIO), v: V3::CERO, giro: M4::ID, espera: 0.0, saque: 0.0, perdida: 0.0, goles: 0, tubos }
    }
}

impl Pelota {
    /// Cae del cielo en el centro de la cancha.
    fn saca(&mut self) {
        let c = centro();
        self.p = c.y(piso(c) + 5.0);
        self.v = V3::CERO;
        self.saque = 0.0;
        self.perdida = 0.0;
    }

    /// Dónde va y de qué color: de oro después del triplete.
    pub fn copia(&self) -> (M4, [f32; 3]) {
        (M4::mueve(self.p) * self.giro, if self.goles >= TRIPLETE { [1.0, 0.70, 0.16] } else { [1.0; 3] })
    }

    /// Avanza un cuadro. `pies` y `vel` son los de Praditos.
    pub fn cuadro(&mut self, dt: f32, pies: V3, vel: V3, terreno: &Terreno, avance: f32) -> Suceso {
        let dt = dt.clamp(0.0, 0.05);
        let mut pasa = Suceso::Nada;
        self.espera -= dt;
        if self.saque > 0.0 {
            self.saque -= dt;
            if self.saque <= 0.0 {
                self.saca();
            }
        }
        // Si se fue de la cancha y Praditos la dejó, regresa sola.
        let lejos = (self.p.xz() - centro()).len() > 45.0 && (self.p - pies).len() > 22.0;
        self.perdida = if lejos { self.perdida + dt } else { 0.0 };
        if self.perdida > 6.0 {
            self.saca();
        }
        if let Some(f) = self.patada(pies, vel) {
            pasa = Suceso::Patada(f);
        }
        // En pasos más cortos que su radio, para que no se salte un poste.
        let n = (self.v.len() * dt / 0.07).ceil().max(1.0);
        for _ in 0..n as usize {
            let antes = self.p;
            if self.avanza(dt / n, terreno, avance) && pasa == Suceso::Nada {
                pasa = Suceso::Poste;
            }
            if self.saque <= 0.0
                && let Some(i) = self.entro(antes)
            {
                self.goles += 1;
                self.saque = SAQUE;
                self.v = self.v * 0.45;
                pasa = Suceso::Gol(i);
            }
        }
        pasa
    }

    /// Si Praditos la alcanza, sale hacia donde él corre. Mientras más rápido viene, más fuerte y más alta.
    fn patada(&mut self, pies: V3, vel: V3) -> Option<f32> {
        let d = self.p - pies;
        let (lado, alcance) = (d.xz(), RADIO + 0.30);
        if lado.len() > alcance || !(-0.3..1.25).contains(&d.y) {
            return None;
        }
        let corre = vel.xz();
        let rapidez = corre.len();
        let n = if lado.len() > 1e-3 { lado.norm() } else { v2(0.0, 1.0) };
        // Nunca queda metida en sus pies.
        let q = pies.xz() + n * alcance;
        (self.p.x, self.p.z) = (q.x, q.y);
        let choque = (corre - self.v.xz()).dot(n);
        if choque <= 0.0 {
            return None;
        }
        if rapidez < 0.5 || self.espera > 0.0 {
            // Parado, solo la detiene.
            let e = n * (choque * 1.2);
            self.v += v3(e.x, 0.0, e.y);
            return None;
        }
        let u = self.apunta((n * 0.20 + corre / rapidez * 0.80).norm());
        let f = rapidez * 1.42 + 1.2;
        let alto = if pies.y > piso(pies.xz()) + 0.25 {
            5.2
        } else if rapidez > 7.2 {
            2.2 + (rapidez - 7.2) * 0.45
        } else {
            0.4 + rapidez * 0.12
        };
        self.v = (u * f).y(alto);
        self.espera = 0.16;
        Some(f)
    }

    /// Una ayudita: si el tiro ya va casi hacia una portería, se endereza un poco.
    fn apunta(&self, u: V2) -> V2 {
        for (i, (c, _)) in PORTERIAS.iter().enumerate() {
            let d = *c - self.p.xz();
            if d.len() < 34.0 && en_porteria(i, self.p).z > 0.6 && u.dot(d.norm()) > 0.87 {
                return u.lerp(d.norm(), 0.75).norm();
            }
        }
        u
    }

    /// Un paso corto. Devuelve si sonó un tubo de la portería.
    fn avanza(&mut self, h: f32, terreno: &Terreno, avance: f32) -> bool {
        let aqui = self.p.xz();
        let suelo = piso(aqui) + RADIO;
        let rueda = self.p.y < suelo + 0.02 && self.v.y <= 0.0;
        if rueda {
            let e = 0.3;
            let cuesta = v2(altura(aqui + v2(e, 0.0)) - altura(aqui - v2(e, 0.0)), altura(aqui + v2(0.0, e)) - altura(aqui - v2(0.0, e))) / (2.0 * e);
            let v = self.v.xz() - cuesta * (PESO * 0.6 * h);
            let (r, freno) = (v.len(), (0.55 * v.len() + 0.9) * h);
            // En el césped se para, aunque haya un poco de cuesta.
            let v = if r <= freno || (r < 0.12 && cuesta.len() < 0.14) { v2(0.0, 0.0) } else { v * (1.0 - freno / r) };
            self.v = v.y(0.0);
        } else {
            self.v.y -= PESO * h;
        }
        let mut q = self.p + self.v * h;
        let suena = self.pega_en_tubos(&mut q);
        // Árboles, bancas, casas y muros.
        let libre = terreno.libera(q.xz(), RADIO, avance);
        let e = libre - q.xz();
        if e.len() > 1e-4 {
            let n = e.norm();
            let c = self.v.xz().dot(n).min(0.0) * 1.55;
            self.v -= (n * c).y(0.0);
            (q.x, q.z) = (libre.x, libre.y);
        }
        let s = piso(q.xz()) + RADIO;
        if s - suelo > 0.12 && q.y < s - 0.06 {
            // Un escalón: no lo sube.
            (q.x, q.z) = (aqui.x, aqui.y);
            (self.v.x, self.v.z) = (self.v.x * -0.45, self.v.z * -0.45);
            q.y = q.y.max(suelo);
        } else if q.y < s || (rueda && q.y < s + 0.04) {
            q.y = s;
            if self.v.y < -0.9 {
                self.v = v3(self.v.x * 0.88, self.v.y * -0.56, self.v.z * 0.88);
            } else {
                self.v.y = 0.0;
            }
        }
        // Gira lo que avanza.
        let d = (q - self.p).xz();
        if d.len() > 1e-5 {
            let g = M4::gira(v3(d.y, 0.0, -d.x).norm(), d.len() / RADIO) * self.giro;
            let (x, y) = (g.dir(v3(1.0, 0.0, 0.0)).norm(), g.dir(V3::ARRIBA));
            let z = x.cross(y).norm();
            self.giro = M4::ejes(x, z.cross(x), z, V3::CERO);
        }
        self.p = q;
        suena
    }

    fn pega_en_tubos(&mut self, q: &mut V3) -> bool {
        let mut suena = false;
        for (a, b, r) in &self.tubos {
            let ab = *b - *a;
            let c = *a + ab * sat((*q - *a).dot(ab) / ab.len2());
            let d = *q - c;
            let m = r + RADIO;
            if d.len2() >= m * m {
                continue;
            }
            let n = if d.len() > 1e-4 { d.norm() } else { V3::ARRIBA };
            *q = c + n * m;
            let k = self.v.dot(n);
            if k < 0.0 {
                self.v -= n * (k * 1.6);
                suena |= k < -1.2;
            }
        }
        suena
    }

    /// ¿Cruzó la raya entre los postes, de la cancha hacia adentro?
    fn entro(&self, antes: V3) -> Option<usize> {
        (0..PORTERIAS.len()).find(|i| {
            let (a, b) = (en_porteria(*i, antes), en_porteria(*i, self.p));
            if a.z <= 0.0 || b.z > 0.0 {
                return false;
            }
            let c = a.lerp(b, a.z / (a.z - b.z));
            c.x.abs() < 1.45 && c.y < 2.0
        })
    }
}

/// Pelota de gajos: doce pentágonos oscuros y veinte hexágonos blancos, con la costura hundida.
pub fn balon() -> Malla {
    let f = (1.0 + 5f32.sqrt()) * 0.5;
    let mut v: Vec<V3> = Vec::new();
    for a in [-1.0f32, 1.0] {
        for b in [-f, f] {
            v.extend([v3(0.0, a, b).norm(), v3(a, b, 0.0).norm(), v3(b, 0.0, a).norm()]);
        }
    }
    let vecinos = |i: usize, j: usize| i != j && (v[i] - v[j]).len() < 1.2;
    let mut m = Malla::new();
    let (blanco, oscuro) = (pinta(0xf7f6f1, 0.38, Mat::Metal), pinta(0x1b1f24, 0.38, Mat::Metal));
    let mut gajo = |p: &[V3], k: Pinta| {
        const N: usize = 5;
        let c = p.iter().fold(V3::CERO, |s, q| s + *q) / p.len() as f32;
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let base = m.v.len() as u32;
            for j in 0..=N {
                for l in 0..=j {
                    let t = j as f32 / N as f32;
                    let q = c.lerp(a.lerp(b, if j == 0 { 0.0 } else { l as f32 / j as f32 }), t).norm();
                    let r = RADIO * if j == N { 0.975 } else { 1.0 };
                    m.vert(q * r, q, v2(0.0, 0.0), if j == N { k.tono(0.5) } else { k }, 1.0);
                }
            }
            let id = |j: usize, l: usize| base + (j * (j + 1) / 2 + l) as u32;
            // Todas las caras miran hacia afuera.
            let afuera = (a - c).cross(b - c).dot(c) > 0.0;
            let mut tri = |a: u32, b: u32, c: u32| if afuera { m.tri(a, b, c) } else { m.tri(a, c, b) };
            for j in 0..N {
                for l in 0..=j {
                    tri(id(j, l), id(j + 1, l), id(j + 1, l + 1));
                    if l < j {
                        tri(id(j, l), id(j + 1, l + 1), id(j, l + 1));
                    }
                }
            }
        }
    };
    for i in 0..12 {
        // Alrededor de cada punta, sus cinco vecinos en orden.
        let (x, y) = v[i].base();
        let mut n: Vec<V3> = (0..12).filter(|j| vecinos(i, *j)).map(|j| v[j]).collect();
        n.sort_by(|a, b| a.dot(y).atan2(a.dot(x)).total_cmp(&b.dot(y).atan2(b.dot(x))));
        gajo(&n.iter().map(|q| v[i].lerp(*q, 1.0 / 3.0)).collect::<Vec<_>>(), oscuro);
        for j in i + 1..12 {
            for k in j + 1..12 {
                if vecinos(i, j) && vecinos(j, k) && vecinos(i, k) {
                    let (a, b, c) = (v[i], v[j], v[k]);
                    let t = 1.0 / 3.0;
                    gajo(&[a.lerp(b, t), b.lerp(a, t), b.lerp(c, t), c.lerp(b, t), c.lerp(a, t), a.lerp(c, t)], blanco);
                }
            }
        }
    }
    m
}

// ---------------------------------------------------------------- confeti

struct Papel {
    p: V3,
    v: V3,
    eje: V3,
    ang: f32,
    gira: f32,
    vida: f32,
    color: [f32; 3],
}

/// Papelitos que salen de la portería y bajan despacio, dando vueltas.
pub struct Confeti {
    v: Vec<Papel>,
    t: f32,
}

pub const PAPELES: usize = 160;

impl Confeti {
    /// Sale de la portería `i` hacia la cancha.
    pub fn new(i: usize, semilla: u64) -> Confeti {
        let (c, d) = PORTERIAS[i];
        let mut az = Azar::new(semilla);
        let x = V3::ARRIBA.cross(d.y(0.0));
        let colores = [[0.30, 0.62, 0.14], [0.55, 0.80, 0.22], [1.0, 0.72, 0.12], [0.95, 0.36, 0.10], [0.98, 0.98, 0.94], [0.10, 0.42, 0.85]];
        let v = (0..PAPELES)
            .map(|k| {
                // La mitad de cada poste.
                let lado = if k % 2 == 0 { -1.5 } else { 1.5 };
                Papel {
                    p: c.y(altura(c) + 0.3) + x * lado,
                    v: d.y(0.0) * az.en(0.5, 5.5) + V3::ARRIBA * az.en(6.0, 12.5) + x * (az.en(-2.6, 2.6) - lado * 0.5),
                    eje: az.dir(),
                    ang: az.en(0.0, TAU),
                    gira: az.en(5.0, 13.0),
                    vida: az.en(4.0, 6.5),
                    color: az.de(&colores),
                }
            })
            .collect();
        Confeti { v, t: 0.0 }
    }

    pub fn termino(&self) -> bool {
        self.v.is_empty()
    }

    pub fn cuadro(&mut self, dt: f32) -> Vec<(M4, [f32; 3])> {
        let dt = dt.min(0.05);
        self.t += dt;
        for p in &mut self.v {
            // El aire los frena: suben de golpe y caen flotando.
            let vaiven = v3((self.t * 2.3 + p.ang * 0.2).sin(), 0.0, (self.t * 1.9 + p.gira).cos()) * 1.4;
            p.v += (v3(0.0, -PESO * 0.62, 0.0) + (vaiven - p.v) * 2.1) * dt * if p.v.y > 0.0 { 1.0 } else { 1.6 };
            p.p += p.v * dt;
            let h = piso(p.p.xz()) + 0.03;
            if p.p.y < h {
                p.p.y = h;
                p.v = V3::CERO;
            } else {
                p.ang += p.gira * dt;
            }
            p.vida -= dt;
        }
        self.v.retain(|p| p.vida > 0.0);
        self.v.iter().map(|p| (M4::mueve(p.p) * M4::gira(p.eje, p.ang) * M4::escala(v3(1.0, 1.0, 1.0) * suave(0.0, 0.5, p.vida)), p.color)).collect()
    }
}

/// Un papelito con forma de hoja, apenas doblado.
pub fn papel() -> Malla {
    let mut m = Malla::new();
    let k = pinta(0xffffff, 0.42, Mat::Metal);
    let (l, w) = (0.085f32, 0.034f32);
    let (a, b, c, d) = (v3(-l, 0.0, 0.0), v3(0.0, 0.012, w), v3(l, 0.0, 0.0), v3(0.0, 0.012, -w));
    m.triangulo(a, b, c, k);
    m.triangulo(a, c, d, k);
    m
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::trazado::{CONTORNO, dist_poli, dist_sendero};
    use crate::vida::{Mandos, Paseo};

    const NADIE: V3 = v3(150.0, 0.0, -40.0);

    /// Del marco de una portería al mundo.
    fn desde(i: usize, x: f32, y: f32, z: f32) -> V3 {
        let (c, d) = PORTERIAS[i];
        c.y(altura(c) + y) + V3::ARRIBA.cross(d.y(0.0)) * x + d.y(0.0) * z
    }

    /// Lanza la pelota y cuenta lo que pasa en unos segundos.
    fn tira(p: V3, v: V3, segundos: f32) -> (usize, bool, Pelota) {
        let t = Terreno::default();
        let mut b = Pelota { p, v, ..Pelota::default() };
        let mut poste = false;
        for _ in 0..(segundos * 60.0) as usize {
            poste |= b.cuadro(1.0 / 60.0, NADIE, V3::CERO, &t, 1.0) == Suceso::Poste;
        }
        (b.goles, poste, b)
    }

    #[test]
    fn gol_solo_si_entra_por_delante_y_entre_los_postes() {
        for i in 0..2 {
            let a = PORTERIAS[i].1.y(0.0);
            let r = RADIO;
            assert_eq!(tira(desde(i, 0.0, r, 6.0), a * -9.0, 3.0).0, 1, "de frente, portería {i}");
            assert_eq!(tira(desde(i, -1.0, r, 5.0), a * -9.0 + V3::ARRIBA * 3.0, 3.0).0, 1, "por el aire, portería {i}");
            assert_eq!(tira(desde(i, 4.0, r, 6.0), a * -9.0, 3.0).0, 0, "por afuera, portería {i}");
            assert_eq!(tira(desde(i, 0.0, 2.6, 2.0), a * -12.0, 0.4).0, 0, "por arriba, portería {i}");
            assert_eq!(tira(desde(i, 0.0, r + 0.1, -3.0), a * 9.0, 3.0).0, 0, "por atrás, portería {i}");
            // Derecho al poste: suena y no entra.
            let (goles, poste, b) = tira(desde(i, 1.5, r, 5.0), a * -11.0, 1.2);
            assert!(goles == 0 && poste && en_porteria(i, b.p).z > 0.0, "al poste, portería {i}: {goles} {poste} {:?}", en_porteria(i, b.p));
        }
    }

    #[test]
    fn despues_del_gol_vuelve_al_centro() {
        let (goles, _, b) = tira(desde(0, 0.0, RADIO, 6.0), PORTERIAS[0].1.y(0.0) * -9.0, 12.0);
        assert_eq!(goles, 1);
        assert!((b.p.xz() - centro()).len() < 0.5 && b.v.len() < 0.01, "{:?}", b.p);
        assert!(dist_sendero(centro()) > 2.0);
    }

    /// Por más fuerte que la pateen, no se sale del muro, no se hunde y termina quieta.
    #[test]
    fn la_pelota_nunca_se_pierde() {
        let t = Terreno::default();
        let mut az = Azar::new(9);
        for k in 0..60 {
            let mut b = Pelota::default();
            let g = az.en(0.0, TAU);
            b.v = v3(g.cos(), 0.0, g.sin()) * az.en(4.0, 17.0) + V3::ARRIBA * az.en(0.0, 6.0);
            for i in 0..1100 {
                b.cuadro(1.0 / 60.0, b.p + v3(0.0, 0.0, 12.0), V3::CERO, &t, 1.0);
                assert!(b.p.x.is_finite() && b.p.y > piso(b.p.xz()) + RADIO - 0.08, "tiro {k}, cuadro {i}: {:?}", b.p);
                assert!(dist_poli(b.p.xz(), &CONTORNO) < 0.0, "tiro {k} se salió: {:?}", b.p);
            }
            assert!(b.v.len() < 0.05, "tiro {k} no se detiene: {:?} en {:?}", b.v, b.p);
        }
    }

    /// Se puede meter gol jugando: Praditos se pone detrás de la pelota y corre hacia la portería.
    #[test]
    fn praditos_mete_gol_jugando() {
        let t = Terreno::default();
        for (i, corre) in [(0usize, false), (1, false), (0, true), (1, true)] {
            let (mut p, mut b) = (Paseo::new(), Pelota::default());
            let meta = PORTERIAS[i].0;
            let mut tardo = None;
            for k in 0..60 * 60 {
                let u = (meta - b.p.xz()).norm();
                let yo = p.p.xz();
                let atras = b.p.xz() - u * 1.6;
                let detras = (b.p.xz() - yo).norm().dot(u) > 0.93;
                let d = if detras { b.p.xz() - yo } else { atras - yo };
                // El empuje va en el marco de la cámara.
                let (ade, d) = (v2(p.yaw.sin(), p.yaw.cos()), d.norm());
                let empuje = v2(d.dot(v2(-ade.y, ade.x)), d.dot(ade));
                p.cuadro(&Mandos { empuje, salta: false, corre }, 1.0 / 60.0, &t, 1.0);
                if let Suceso::Gol(j) = b.cuadro(1.0 / 60.0, p.p, p.vel, &t, 1.0) {
                    assert_eq!(i, j);
                    tardo = Some(k as f32 / 60.0);
                    break;
                }
            }
            println!("portería {i}, {}: gol en {tardo:?} s", if corre { "a toda prisa" } else { "corriendo" });
            assert!(tardo.is_some_and(|s| s < 40.0));
        }
    }

    #[test]
    fn el_balon_es_redondo_y_cerrado() {
        let m = balon();
        println!("balón: {} triángulos", m.i.len() / 3);
        for t in m.i.chunks(3) {
            let p = [0, 1, 2].map(|k| m.v[t[k] as usize].p).map(|p| v3(p[0], p[1], p[2]));
            assert!((p[1] - p[0]).cross(p[2] - p[0]).dot(p[0]) > 0.0, "una cara mira hacia adentro");
            assert!(p.iter().all(|p| (0.96..1.001).contains(&(p.len() / RADIO))));
        }
        // La suma de las caras da la esfera completa.
        let area: f32 = m.i.chunks(3).map(|t| [0, 1, 2].map(|k| m.v[t[k] as usize].p).map(|p| v3(p[0], p[1], p[2]))).map(|p| (p[1] - p[0]).cross(p[2] - p[0]).len() * 0.5).sum();
        assert!((0.94..1.03).contains(&(area / (4.0 * PI * RADIO * RADIO))), "{}", area / (4.0 * PI * RADIO * RADIO));
    }

    #[test]
    fn el_confeti_sube_cae_y_se_acaba() {
        let mut c = Confeti::new(0, 3);
        let mut alto = 0.0f32;
        for _ in 0..60 * 8 {
            for (m, _) in c.cuadro(1.0 / 60.0) {
                let p = m.punto(V3::CERO);
                assert!(p.x.is_finite() && p.y > piso(p.xz()));
                alto = alto.max(p.y);
            }
        }
        assert!((2.0..9.0).contains(&alto), "{alto}");
        assert!(c.termino());
    }
}
