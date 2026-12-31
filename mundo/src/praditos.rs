//! Praditos, la ardilla de la residencial: se esculpe con campos de distancia y se anima por partes.
//! Mide poco más de un metro, mira hacia +z y pisa en y = 0.

use crate::malla::*;
use crate::mates::*;

pub const PARTES: usize = 9;
/// Orden de las partes en `modelo` y `pose`.
pub const TORSO: usize = 0;
pub const CABEZA: usize = 1;
pub const COLA: usize = 2;
pub const BRAZO_D: usize = 3;
pub const BRAZO_I: usize = 4;
pub const PIERNA_D: usize = 5;
pub const PIERNA_I: usize = 6;
pub const OJOS: usize = 7;
pub const PARPADO: usize = 8;

pub const ALTO: f32 = 1.14;

const PELO: u32 = 0xb06a38;
const LOMO: u32 = 0x84482a;
const CARA: u32 = 0xe3ad74;
const PANZA: u32 = 0xf0d8ae;
const CHALECO: u32 = 0x3f6b36;
const PANUELO: u32 = 0x5f9640;
const GORRA: u32 = 0x7d5e40;
const VISERA: u32 = 0x4c7340;
const HOJA: u32 = 0x62a83e;

// Articulaciones.
const CUELLO: V3 = v3(0.0, 0.60, 0.0);
const HOMBRO: V3 = v3(0.150, 0.505, 0.015);
const CADERA: V3 = v3(0.120, 0.190, 0.0);
const RABO: V3 = v3(0.0, 0.200, -0.130);
const OJO: V3 = v3(0.080, 0.826, 0.140);

fn elip(p: V3, c: V3, r: V3) -> f32 {
    let q = p - c;
    let k0 = v3(q.x / r.x, q.y / r.y, q.z / r.z).len();
    let k1 = v3(q.x / (r.x * r.x), q.y / (r.y * r.y), q.z / (r.z * r.z)).len();
    if k1 < 1e-6 { -r.x.min(r.y).min(r.z) } else { k0 * (k0 - 1.0) / k1 }
}

/// Cono redondeado entre dos puntos.
fn cono(p: V3, a: V3, b: V3, ra: f32, rb: f32) -> f32 {
    let ba = b - a;
    let t = sat((p - a).dot(ba) / ba.len2());
    (p - a - ba * t).len() - mezcla(ra, rb, t)
}

/// Mezcla suave que también mezcla el color.
#[derive(Clone, Copy)]
struct F {
    d: f32,
    c: V3,
}
fn f(d: f32, c: u32) -> F {
    let h = hex(c);
    F { d, c: v3(h[0] as f32, h[1] as f32, h[2] as f32) }
}
impl F {
    fn une(self, o: F, k: f32) -> F {
        let h = sat(0.5 + 0.5 * (o.d - self.d) / k);
        F { d: mezcla(o.d, self.d, h) - k * h * (1.0 - h), c: o.c.lerp(self.c, h) }
    }
    /// Une con borde marcado: el color no se mezcla.
    fn pega(self, o: F) -> F {
        if o.d < self.d { o } else { self }
    }
    fn tine(self, c: u32, t: f32) -> F {
        F { c: self.c.lerp(f(0.0, c).c, sat(t)), ..self }
    }
}

/// Convierte un campo de distancia en malla (surface nets).
fn esculpe(lo: V3, hi: V3, celda: f32, pinta0: Pinta, campo: &dyn Fn(V3) -> F) -> Malla {
    let n = |a: f32, b: f32| ((b - a) / celda).ceil() as usize + 1;
    let (nx, ny, nz) = (n(lo.x, hi.x), n(lo.y, hi.y), n(lo.z, hi.z));
    let en = |i: usize, j: usize, k: usize| lo + v3(i as f32, j as f32, k as f32) * celda;
    let idx = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i;
    let mut d = vec![0.0f32; nx * ny * nz];
    for k in 0..nz {
        for j in 0..ny {
            for i in 0..nx {
                d[idx(i, j, k)] = campo(en(i, j, k)).d;
            }
        }
    }
    let mut m = Malla::new();
    let mut id = vec![u32::MAX; nx * ny * nz];
    const E: [(usize, usize); 12] = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)];
    for k in 0..nz - 1 {
        for j in 0..ny - 1 {
            for i in 0..nx - 1 {
                let v: [f32; 8] = std::array::from_fn(|q| d[idx(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]);
                let dentro = v.iter().filter(|x| **x < 0.0).count();
                if dentro == 0 || dentro == 8 {
                    continue;
                }
                let (mut s, mut c) = (V3::CERO, 0.0);
                for (a, b) in E {
                    if (v[a] < 0.0) != (v[b] < 0.0) {
                        let t = v[a] / (v[a] - v[b]);
                        let p = |q: usize| v3((q & 1) as f32, (q >> 1 & 1) as f32, (q >> 2) as f32);
                        s += p(a).lerp(p(b), t);
                        c += 1.0;
                    }
                }
                let mut p = en(i, j, k) + s * (celda / c);
                // Un paso de Newton para asentar el punto sobre la superficie.
                let h = celda * 0.5;
                let g = |p: V3| {
                    v3(
                        campo(p + v3(h, 0.0, 0.0)).d - campo(p - v3(h, 0.0, 0.0)).d,
                        campo(p + v3(0.0, h, 0.0)).d - campo(p - v3(0.0, h, 0.0)).d,
                        campo(p + v3(0.0, 0.0, h)).d - campo(p - v3(0.0, 0.0, h)).d,
                    )
                };
                p -= g(p).norm() * campo(p).d.clamp(-h, h);
                let n = g(p).norm();
                let col = campo(p).c;
                let q = Pinta { color: [col.x as u8, col.y as u8, col.z as u8], ..pinta0 };
                id[idx(i, j, k)] = m.vert(p, n, v2(p.x + p.z, p.y), q, 1.0);
            }
        }
    }
    let mut cara = |a: u32, b: u32, c: u32, e: u32, al_reves: bool| {
        if [a, b, c, e].contains(&u32::MAX) {
            return;
        }
        if al_reves {
            m.tri(a, c, b);
            m.tri(a, e, c);
        } else {
            m.tri(a, b, c);
            m.tri(a, c, e);
        }
    };
    for k in 1..nz - 1 {
        for j in 1..ny - 1 {
            for i in 1..nx - 1 {
                let o = d[idx(i, j, k)] < 0.0;
                if o != (d[idx(i + 1, j, k)] < 0.0) {
                    cara(id[idx(i, j - 1, k - 1)], id[idx(i, j, k - 1)], id[idx(i, j, k)], id[idx(i, j - 1, k)], !o);
                }
                if o != (d[idx(i, j + 1, k)] < 0.0) {
                    cara(id[idx(i - 1, j, k - 1)], id[idx(i - 1, j, k)], id[idx(i, j, k)], id[idx(i, j, k - 1)], !o);
                }
                if o != (d[idx(i, j, k + 1)] < 0.0) {
                    cara(id[idx(i - 1, j - 1, k)], id[idx(i, j - 1, k)], id[idx(i, j, k)], id[idx(i - 1, j, k)], !o);
                }
            }
        }
    }
    m
}

// ---------------------------------------------------------------- partes

fn torso(p: V3) -> F {
    let q = v3(p.x.abs(), p.y, p.z);
    let cuerpo = elip(p, v3(0.0, 0.295, 0.0), v3(0.190, 0.205, 0.165));
    let pecho = elip(p, v3(0.0, 0.47, 0.0), v3(0.142, 0.155, 0.125));
    let base = f(cuerpo, PELO).une(f(pecho, PELO), 0.09);
    // Panza clara al frente.
    let panza = suave(0.02, 0.10, p.z) * suave(0.155, 0.095, p.x.abs() * (1.0 + (p.y - 0.32).abs() * 0.9)) * suave(0.10, 0.17, p.y);
    let base = base.tine(LOMO, suave(0.02, -0.12, p.z) * 0.75).tine(PANZA, panza);
    // Chaleco: una capa sobre el pecho, abierta adelante y con aberturas para los brazos.
    let abre = 0.052 + sat((0.56 - p.y) * 1.5) * 0.075;
    let frente = if p.z > 0.0 { abre - p.x.abs() } else { -1.0 };
    let sisa = 0.070 - (q - HOMBRO).len();
    let capa = (base.d - 0.017).max(0.245 - p.y + p.z * 0.10).max(p.y - 0.575).max(frente).max(sisa * 0.9);
    let orilla = suave(0.016, 0.006, frente.abs()).max(suave(0.018, 0.008, (0.245 - p.y + p.z * 0.10).abs()));
    let r = base.pega(f(capa, CHALECO).tine(0x5a3b22, orilla * 0.9));
    // Pañuelo de hojas.
    let aro = {
        let a = v2(v2(p.x, p.z).len() - 0.098, (p.y - 0.578) * 0.9);
        a.len() - 0.034
    };
    let nudo = elip(p, v3(0.0, 0.545, 0.128), v3(0.030, 0.026, 0.024));
    let punta = |s: f32| {
        let a = v3(0.012 * s, 0.535, 0.132);
        let b = v3(0.062 * s, 0.420, 0.158);
        let t = sat((p - a).dot(b - a) / (b - a).len2());
        let c = a.lerp(b, t);
        let w = 0.040 * (t * PI * 0.92 + 0.25).sin().max(0.05);
        let e = p - c;
        v2(v2(e.x, e.y * 0.4).len() - w, e.z.abs() - 0.008).max(v2(0.0, 0.0)).len() - 0.005
    };
    let vena = suave(0.006, 0.002, p.x.abs()) * 0.25;
    r.pega(f(aro.min(nudo).min(punta(1.0)).min(punta(-1.0)), PANUELO).tine(0x3f7f2a, vena + 0.35 * suave(0.55, 0.42, p.y)))
}

fn cabeza(p: V3) -> F {
    let q = v3(p.x.abs(), p.y, p.z);
    let craneo = elip(p, v3(0.0, 0.812, 0.0), v3(0.205, 0.180, 0.178));
    let cachete = elip(q, v3(0.098, 0.738, 0.085), v3(0.098, 0.086, 0.098));
    let hocico = elip(p, v3(0.0, 0.752, 0.165), v3(0.078, 0.056, 0.070));
    let quijada = elip(p, v3(0.0, 0.692, 0.118), v3(0.078, 0.040, 0.075));
    let mut r = f(craneo, PELO).une(f(cachete, CARA), 0.060).une(f(hocico, CARA), 0.050).une(f(quijada, CARA), 0.045);
    // Claro alrededor de los ojos y mejillas; más oscuro atrás.
    let ojera = suave(0.115, 0.070, (q - v3(0.086, 0.825, 0.135)).len());
    r = r.tine(CARA, ojera * 0.85).tine(LOMO, suave(0.02, -0.14, p.z) * 0.8);
    // Sonrisa abierta: hueco con lengua y dientes.
    let curva = p.y - 0.722 - p.x * p.x * 4.6;
    let boca = (elip(p, v3(0.0, 0.728, 0.205), v3(0.064, 0.040, 0.066))).max(curva);
    if -boca > r.d {
        r = F { d: -boca, c: f(0.0, 0x6e1f22).c };
    }
    let lengua = elip(p, v3(0.0, 0.690, 0.178), v3(0.034, 0.013, 0.036));
    r = r.pega(f(lengua, 0xe2747a));
    let diente = {
        let e = v3(q.x - 0.0095, p.y - 0.7165, p.z - 0.214);
        v3((e.x.abs() - 0.0052).max(0.0), (e.y.abs() - 0.0085).max(0.0), (e.z.abs() - 0.002).max(0.0)).len() - 0.0045
    };
    r = r.pega(f(diente, 0xfffbee));
    let nariz = elip(p, v3(0.0, 0.787, 0.232), v3(0.033, 0.023, 0.022));
    r = r.pega(f(nariz, 0x4b2a1f));
    // Orejas con copete, saliendo a los lados de la gorra.
    let (o0, o1, o2) = (v3(0.150, 0.905, -0.015), v3(0.186, 1.005, -0.020), v3(0.205, 1.098, -0.026));
    let oreja = cono(q, o0, o1, 0.058, 0.044).min(cono(q, o1, o2, 0.040, 0.007));
    let adentro = suave(0.040, 0.016, dist_eje(q, o0, o1.lerp(o2, 0.35))) * suave(0.004, 0.020, q.z + 0.005);
    r = r.une(f(oreja, LOMO).tine(0xd98a62, adentro), 0.020);
    // Cejas.
    let ceja = cono(q, v3(0.050, 0.915, 0.150), v3(0.106, 0.908, 0.130), 0.009, 0.006);
    r = r.pega(f(ceja, LOMO));
    // Gorra: copa de gajos y visera.
    let g = v3(p.x, (p.y - 0.914) + p.z * -0.13, p.z);
    let copa = elip(g, v3(0.0, 0.0, -0.004), v3(0.206, 0.136, 0.190)).max(-g.y - 0.004);
    let gajo = (p.x.atan2(p.z) * 3.0).sin().abs();
    let frente = p.x.abs() < 0.105 && p.z > 0.0;
    let mut gorra = f(copa, if frente { VISERA } else { GORRA }).tine(0x55402b, suave(0.10, 0.02, gajo) * 0.5);
    let v = v3(p.x, g.y - 0.004 - (p.z - 0.15).max(0.0) * 0.10 + p.x * p.x * 0.9, p.z - 0.150);
    let visera = elip(v, V3::CERO, v3(0.142, 0.0155, 0.128)).max(0.03 - p.z);
    gorra = gorra.pega(f(visera, VISERA).tine(0x2f5426, suave(0.003, -0.012, v.y) * 0.6));
    let boton = elip(g, v3(0.0, 0.138, -0.004), v3(0.018, 0.010, 0.018));
    gorra = gorra.pega(f(boton, VISERA));
    // Tres hojas al frente.
    for (a, l) in [(0.0f32, 0.062f32), (0.95, 0.050), (-0.95, 0.050)] {
        let b = v3(0.0, 0.034, 0.182);
        let e = g - b;
        let u = v2(a.sin(), a.cos());
        let (s, t) = (e.x * u.x + e.y * u.y, e.x * u.y - e.y * u.x);
        let w = 0.021 * (sat(s / l) * PI).sin().max(0.0).powf(0.8);
        let sup = v2((s - l * 0.5).abs() - l * 0.5, t.abs() - w).max(v2(0.0, 0.0)).len();
        // Sigue la curva de la copa.
        let z = (copa.abs() - 0.006).max(0.0);
        if p.z > 0.05 {
            gorra = gorra.pega(f(v2(sup, z).len() - 0.003, HOJA).tine(0x2f7a22, suave(0.004, 0.001, t.abs()) * 0.8));
        }
    }
    r.pega(gorra)
}

fn dist_eje(p: V3, a: V3, b: V3) -> f32 {
    let ba = b - a;
    (p - a - ba * sat((p - a).dot(ba) / ba.len2())).len()
}

/// Camino de la cola: (punto, radio).
const RABO_CURVA: [(V3, f32); 8] = [
    (v3(0.0, 0.200, -0.120), 0.050),
    (v3(0.0, 0.190, -0.235), 0.092),
    (v3(0.0, 0.310, -0.335), 0.128),
    (v3(0.0, 0.500, -0.350), 0.150),
    (v3(0.0, 0.700, -0.325), 0.158),
    (v3(0.0, 0.880, -0.345), 0.138),
    (v3(0.0, 0.965, -0.440), 0.100),
    (v3(0.0, 0.905, -0.525), 0.048),
];

fn cola(p: V3) -> F {
    let mut d = 1e3f32;
    let mut t = 0.0;
    let mut mejor = 1e3f32;
    for i in 0..RABO_CURVA.len() - 1 {
        let ((a, ra), (b, rb)) = (RABO_CURVA[i], RABO_CURVA[i + 1]);
        let e = cono(p, a, b, ra, rb);
        d = smin(d, e, 0.05);
        if e < mejor {
            mejor = e;
            t = (i as f32 + sat((p - a).dot(b - a) / (b - a).len2())) / 7.0;
        }
    }
    // Mechones: ondas que siguen la cola.
    let onda = ((p.y * 46.0 + p.z * 30.0).sin() * (p.x * 38.0 + p.y * 9.0).sin()) * 0.0065 * suave(0.1, 0.4, t);
    let claro = suave(0.62, 1.0, t) * 0.65 + suave(-0.3, -0.42, p.z) * 0.25;
    f(d + onda, PELO).tine(LOMO, suave(0.10, 0.0, p.x.abs()) * 0.45 * (1.0 - claro)).tine(0xe0954f, claro)
}

fn brazo(p: V3) -> F {
    let c = v3(0.030, -0.120, 0.018);
    let m = v3(0.034, -0.205, 0.040);
    let mut r = f(cono(p, V3::CERO, c, 0.050, 0.040), PELO).une(f(cono(p, c, m, 0.040, 0.034), PELO), 0.02);
    r = r.une(f(elip(p, m + v3(0.0, -0.018, 0.006), v3(0.038, 0.040, 0.030)), LOMO), 0.02);
    for i in 0..4 {
        let a = -0.55 + i as f32 * 0.37;
        let b = m + v3(a * 0.050, -0.040, 0.008);
        r = r.une(f(cono(p, b, b + v3(a * 0.030, -0.030, 0.006), 0.0125, 0.0095), LOMO), 0.008);
    }
    r.une(f(cono(p, m + v3(-0.028, -0.010, 0.012), m + v3(-0.052, -0.030, 0.022), 0.0125, 0.010), LOMO), 0.008)
}

fn pierna(p: V3) -> F {
    let muslo = elip(p, v3(0.012, -0.035, 0.012), v3(0.090, 0.120, 0.105));
    let tobillo = cono(p, v3(0.012, -0.08, 0.0), v3(0.012, -0.145, 0.010), 0.050, 0.044);
    let pie = elip(p, v3(0.014, -0.152, 0.062), v3(0.066, 0.038, 0.118));
    let mut r = f(muslo, PELO).une(f(tobillo, PELO), 0.03).une(f(pie, LOMO), 0.03);
    for i in 0..3 {
        let x = -0.030 + i as f32 * 0.036 + 0.010;
        r = r.une(f(elip(p, v3(x, -0.158, 0.158), v3(0.022, 0.025, 0.036)), LOMO), 0.012);
    }
    r.d = r.d.max(-(p.y + 0.188));
    r
}

fn ojos() -> Malla {
    let mut m = Malla::new();
    for s in [-1.0f32, 1.0] {
        let c = v3(OJO.x * s, OJO.y, OJO.z) - CUELLO;
        let r = 0.0630;
        let mira = v3(-0.12 * s, 0.05, 1.0).norm();
        let base = m.v.len();
        m.esfera(c, v3(r * 0.93, r * 1.08, r * 0.86), 26, pinta(0xfffdf8, 0.05, Mat::Pelo).con_luz(40));
        for v in &mut m.v[base..] {
            // uv = (ángulo desde donde mira, arriba o abajo): el sombreador pinta pupila e iris.
            let d = (v3(v.p[0], v.p[1], v.p[2]) - c).norm();
            v.uv = [d.dot(mira).clamp(-1.0, 1.0).acos(), d.y];
        }
        // Brillo.
        m.esfera(c + v3(0.016, 0.026, r * 0.84), v3(0.0125, 0.0135, 0.006), 10, pinta(0xffffff, 0.02, Mat::Pelo).con_luz(255));
        m.esfera(c + v3(-0.016, -0.018, r * 0.84), v3(0.006, 0.006, 0.004), 8, pinta(0xffffff, 0.02, Mat::Pelo).con_luz(200));
    }
    m
}

fn parpados() -> Malla {
    let mut m = Malla::new();
    for s in [-1.0f32, 1.0] {
        let c = v3(OJO.x * s, OJO.y, OJO.z) - CUELLO;
        m.esfera(c, v3(0.0625, 0.0715, 0.0580), 20, pinta(0xd49a60, 0.9, Mat::Pelo));
        // Pestaña del ojo cerrado.
        let n = 8;
        let pts: Vec<V3> = (0..=n)
            .map(|i| {
                let a = mezcla(-0.95, 0.95, i as f32 / n as f32);
                c + v3(a.sin() * 0.056, -0.012 - a.cos() * 0.010, a.cos() * 0.0585)
            })
            .collect();
        m.tubo(&pts, &vec![0.0035; n + 1], 5, pinta(0x4b2a1f, 0.9, Mat::Pelo), true);
    }
    m
}

/// Mallas de cada parte, cada una con su articulación en el origen.
pub fn modelo(detalle: f32) -> [Malla; PARTES] {
    let k = pinta(PELO, 0.88, Mat::Pelo);
    let e = 0.0125 / detalle;
    let hacia = |c: V3, g: fn(V3) -> F| move |p: V3| g(p + c);
    let espejo = |m: &Malla| {
        let mut o = m.clone();
        for v in &mut o.v {
            v.p[0] = -v.p[0];
            v.n[0] = -v.n[0].max(-127);
        }
        for t in o.i.chunks_mut(3) {
            t.swap(1, 2);
        }
        o
    };
    let t = esculpe(v3(-0.25, 0.05, -0.22), v3(0.25, 0.66, 0.24), e, k, &torso);
    let c = esculpe(v3(-0.29, 0.62, -0.24) - CUELLO, v3(0.29, 1.13, 0.34) - CUELLO, e * 0.80, k, &hacia(CUELLO, cabeza));
    let mut r = esculpe(v3(-0.22, 0.05, -0.62) - RABO, v3(0.22, 1.10, 0.0) - RABO, e * 1.15, k, &hacia(RABO, cola));
    // La cola guarda qué tan lejos está cada punto de la base, para doblarla.
    for v in &mut r.v {
        v.uv[0] = sat(v.p[1] / 0.75);
        v.uv[1] = 9.0;
    }
    let b = esculpe(v3(-0.09, -0.31, -0.08), v3(0.11, 0.07, 0.12), e * 0.72, k, &brazo);
    let q = esculpe(v3(-0.11, -0.21, -0.12), v3(0.13, 0.11, 0.22), e, k, &pierna);
    let (bi, qi) = (espejo(&b), espejo(&q));
    [t, c, r, b, bi, q, qi, ojos(), parpados()]
}

// ---------------------------------------------------------------- movimiento

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gesto {
    Quieto,
    Saluda,
    Corre,
    Salta,
    Sentado,
    Duerme,
    Vuela,
}

/// Dónde va cada parte. `t` en segundos, `paso` es la fase de la carrera (1 = un ciclo), `fuerza` de 0 a 1.
pub fn pose(g: Gesto, t: f32, paso: f32, fuerza: f32) -> [M4; PARTES] {
    let x = v3(1.0, 0.0, 0.0);
    let z = v3(0.0, 0.0, 1.0);
    let respira = (t * 2.1).sin();
    let cuerpo;
    let (mut cuello_x, mut cuello_y, mut cuello_z) = (0.02 * respira, 0.16 * (t * 0.43).sin() * (t * 0.17).cos(), 0.05 * (t * 0.61).sin());
    let (mut bd, mut bi) = ((0.12 + 0.03 * respira, 0.22f32), (0.12 + 0.03 * respira, 0.22f32));
    let (mut pd, mut pi) = (0.0f32, 0.0f32);
    let mut rabo_x = 0.05 * (t * 1.3).sin();
    let mut rabo_y = 0.42 + 0.10 * (t * 0.9).sin();
    let mut cierra = if (t * 0.31).fract() < 0.035 || ((t * 0.31 + 0.045).fract() < 0.03 && (t * 0.11).fract() < 0.4) { 1.0 } else { 0.0 };
    match g {
        Gesto::Quieto => {
            cuerpo = M4::escala(v3(1.0 - 0.006 * respira, 1.0 + 0.010 * respira, 1.0 - 0.006 * respira));
        }
        Gesto::Saluda => {
            let s = (t * 8.5).sin();
            cuerpo = M4::gira(z, 0.035 * (t * 2.1).sin());
            bd = (-0.35, 2.45 + 0.30 * s);
            cuello_z = -0.12 + 0.03 * s;
            cuello_y = 0.0;
        }
        Gesto::Corre => {
            // Galope de ardilla: el cuerpo ondula y las patas van en pares.
            let a = paso * TAU;
            let s = a.sin();
            let salto = (a - 0.6).sin().max(0.0);
            cuerpo = M4::mueve(v3(0.0, 0.075 * salto * fuerza, 0.0)) * M4::gira(x, (0.40 + 0.14 * (a + 0.9).cos()) * fuerza);
            pd = (0.95 * s + 0.10) * fuerza;
            pi = (0.95 * (a - 0.7).sin() + 0.10) * fuerza;
            bd = ((-1.0 * (a + 2.6).sin() - 0.35) * fuerza, 0.12);
            bi = ((-1.0 * (a + 1.9).sin() - 0.35) * fuerza, 0.12);
            cuello_x = -0.34 * fuerza;
            cuello_y = 0.0;
            rabo_x = (-0.30 + 0.24 * (a - 1.2).sin()) * fuerza;
            rabo_y = 0.10 * (paso * TAU * 0.5).sin();
        }
        Gesto::Salta => {
            cuerpo = M4::gira(x, 0.22 * fuerza);
            pd = 0.75;
            pi = 0.45;
            bd = (-1.6, 0.75);
            bi = (-1.6, 0.75);
            rabo_x = 0.35;
            cuello_x = -0.15;
        }
        Gesto::Sentado => {
            cuerpo = M4::mueve(v3(0.0, -0.105, 0.0));
            pd = -1.25;
            pi = -1.25;
            bd = (-0.70 + 0.03 * respira, -0.12);
            bi = (-0.70 + 0.03 * respira, -0.12);
        }
        Gesto::Duerme => {
            cuerpo = M4::mueve(v3(0.0, -0.105 + 0.008 * (t * 1.1).sin(), 0.0)) * M4::gira(x, 0.16);
            pd = -1.25;
            pi = -1.25;
            bd = (-0.95, -0.25);
            bi = (-0.95, -0.25);
            cuello_x = 0.42 + 0.02 * (t * 1.1).sin();
            cuello_y = 0.0;
            cuello_z = 0.22;
            rabo_x = 0.32;
            rabo_y = 0.15;
            cierra = 1.0;
        }
        Gesto::Vuela => {
            // Colgado de una hoja: brazos arriba y patas al viento.
            cuerpo = M4::gira(x, 0.10 + 0.08 * (t * 1.4).sin()) * M4::gira(z, 0.10 * (t * 0.9).sin());
            bd = (-0.15, 2.72);
            bi = (-0.15, 2.72);
            pd = 0.35 + 0.22 * (t * 1.7).sin();
            pi = 0.30 + 0.22 * (t * 1.7 + 1.1).sin();
            rabo_x = 0.45 + 0.12 * (t * 1.9).sin();
        }
    }
    let espejo = |v: V3| v3(-v.x, v.y, v.z);
    let cabeza = cuerpo * M4::mueve(CUELLO) * M4::gira_y(cuello_y) * M4::gira(x, cuello_x) * M4::gira(z, cuello_z);
    let brazo = |h: V3, (adelante, lado): (f32, f32), s: f32| cuerpo * M4::mueve(h) * M4::gira(x, adelante) * M4::gira(z, lado * s);
    let pierna = |c: V3, a: f32| cuerpo * M4::mueve(c) * M4::gira(x, -a);
    let abierto = if cierra > 0.5 { 0.0 } else { 1.0 };
    [
        cuerpo,
        cabeza,
        cuerpo * M4::mueve(RABO) * M4::gira_y(rabo_y) * M4::gira(x, -rabo_x),
        brazo(HOMBRO, bd, 1.0),
        brazo(espejo(HOMBRO), bi, -1.0),
        pierna(CADERA, pd),
        pierna(espejo(CADERA), pi),
        cabeza * M4::escala(v3(1.0, 1.0, 1.0)),
        cabeza * M4::escala(v3(1.0, 1.0, 1.0) * mezcla(1.0, 0.0001, abierto)),
    ]
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_esculpe_completo_y_cerrado() {
        let m = modelo(0.6);
        let mut total = 0;
        for (i, p) in m.iter().enumerate() {
            assert!(p.v.len() > 100, "parte {i}: {} vértices", p.v.len());
            total += p.i.len() / 3;
        }
        println!("Praditos: {total} triángulos");
        // En una malla cerrada cada arista aparece dos veces.
        let mut a: std::collections::HashMap<(u32, u32), i32> = Default::default();
        for t in m[TORSO].i.chunks(3) {
            for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *a.entry((p.min(q), p.max(q))).or_default() += if p < q { 1 } else { -1 };
            }
        }
        assert!(a.values().all(|v| *v == 0), "el torso tiene huecos");
    }

    #[test]
    fn mide_lo_que_debe_y_mira_al_frente() {
        let m = modelo(0.6);
        let q = pose(Gesto::Quieto, 0.0, 0.0, 0.0);
        let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
        for (p, t) in m.iter().zip(q) {
            for v in &p.v {
                let w = t.punto(v3(v.p[0], v.p[1], v.p[2]));
                lo = lo.min(w);
                hi = hi.max(w);
            }
        }
        assert!(lo.y > -0.03 && lo.y < 0.03, "pies en {}", lo.y);
        assert!((ALTO - 0.06..ALTO + 0.06).contains(&hi.y), "alto {}", hi.y);
        assert!(lo.z < -0.5, "cola atrás {}", lo.z);
    }

    #[test]
    fn ningun_gesto_se_deforma() {
        for g in [Gesto::Quieto, Gesto::Saluda, Gesto::Corre, Gesto::Salta, Gesto::Sentado, Gesto::Duerme, Gesto::Vuela] {
            for i in 0..50 {
                for (k, m) in pose(g, i as f32 * 0.13, i as f32 * 0.07, 1.0).iter().enumerate() {
                    assert!(m.0.iter().all(|v| v.is_finite()));
                    if k != PARPADO {
                        assert!((m.dir(V3::ARRIBA).len() - 1.0).abs() < 0.05, "{g:?} parte {k}");
                    }
                }
            }
        }
    }
}
