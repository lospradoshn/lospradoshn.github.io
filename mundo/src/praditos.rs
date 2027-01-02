//! Praditos, la ardilla de la residencial, como en su retrato: gorra con hojas, chaleco, pañuelo y una cola enorme.
//! Se esculpe con campos de distancia, lleva pelo de verdad (capas que arma el sombreador) y se anima por partes.
//! Mide poco más de un metro, mira hacia +z y pisa en y = 0.

use crate::malla::*;
use crate::mates::*;

pub const PARTES: usize = 9;
/// Orden de las partes en `pose`. Cada pieza de `modelo` dice a cuál pertenece.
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
/// El pelo más largo, en metros. Cada vértice guarda en `luz` qué parte de esto mide el suyo (igual que en `pelo.vert`).
pub const PELO_MAX: f32 = 0.06;
/// Hasta dónde sube la cola desde su base: de ahí para arriba se dobla completa (igual que en los sombreadores).
pub const ALTO_COLA: f32 = 0.75;

const PELO: u32 = 0x9f5023;
const LOMO: u32 = 0x713417;
const CARA: u32 = 0xdda468;
const PANZA: u32 = 0xedd3a4;
const MANO: u32 = 0x7d3e1e;
const CHALECO: u32 = 0x2f4d24;
const RIBETE: u32 = 0x59391f;
const PANUELO: u32 = 0x427a25;
const HOJA: u32 = 0x5f9f31;
const GORRA: u32 = 0x735438;
const VISERA: u32 = 0x385523;

// Articulaciones.
const CUELLO: V3 = v3(0.0, 0.575, 0.0);
const HOMBRO: V3 = v3(0.158, 0.492, 0.008);
const CADERA: V3 = v3(0.122, 0.190, 0.0);
const RABO: V3 = v3(0.0, 0.190, -0.130);
const OJO: V3 = v3(0.099, 0.806, 0.140);
/// Medidas del ojo.
const GLOBO: V3 = v3(0.066, 0.078, 0.060);
/// Cuánto más grande que el ojo es el párpado.
const TAPA: f32 = 1.12;
const NARIZ: V3 = v3(0.0, 0.754, 0.262);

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

fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

fn espejo(p: V3) -> V3 {
    v3(p.x.abs(), p.y, p.z)
}

/// Un campo con color y largo de pelo. La mezcla suave también los mezcla.
#[derive(Clone, Copy)]
struct F {
    d: f32,
    c: V3,
    l: f32,
}
fn f(d: f32, c: u32) -> F {
    let h = hex(c);
    F { d, c: v3(h[0] as f32, h[1] as f32, h[2] as f32), l: 0.0 }
}
impl F {
    fn largo(self, l: f32) -> F {
        F { l, ..self }
    }
    fn une(self, o: F, k: f32) -> F {
        let h = sat(0.5 + 0.5 * (o.d - self.d) / k);
        F { d: mezcla(o.d, self.d, h) - k * h * (1.0 - h), c: o.c.lerp(self.c, h), l: mezcla(o.l, self.l, h) }
    }
    /// Une con borde marcado: el color no se mezcla.
    fn pega(self, o: F) -> F {
        if o.d < self.d { o } else { self }
    }
    fn tine(self, c: u32, t: f32) -> F {
        F { c: self.c.lerp(f(0.0, c).c, sat(t)), ..self }
    }
}

/// Lo que se esculpe: la caja que lo contiene, el tamaño de la celda, el campo y hacia dónde va peinado.
struct Talla<'a> {
    lo: V3,
    hi: V3,
    celda: f32,
    rug: f32,
    campo: &'a dyn Fn(V3) -> F,
    peina: &'a dyn Fn(V3) -> V3,
}

/// Lado de los bloques que se descartan enteros cuando la superficie les queda lejos.
const BLOQUE: usize = 4;

/// Convierte un campo de distancia en malla (surface nets).
fn esculpe(t: &Talla) -> Malla {
    let (lo, celda, campo) = (t.lo, t.celda, t.campo);
    let n = |a: f32, b: f32| ((b - a) / celda).ceil() as usize + 1;
    let (nx, ny, nz) = (n(lo.x, t.hi.x), n(lo.y, t.hi.y), n(lo.z, t.hi.z));
    let en = |i: usize, j: usize, k: usize| lo + v3(i as f32, j as f32, k as f32) * celda;
    let idx = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i;
    let mut d = vec![0.0f32; nx * ny * nz];
    // Lejos de la superficie basta una lectura por bloque. El margen cubre que los campos no son distancias exactas.
    let medio = (BLOQUE as f32 - 1.0) * 0.5;
    let lejos = medio * celda * 3f32.sqrt() * 2.2 + celda * 2.0;
    for k0 in (0..nz).step_by(BLOQUE) {
        for j0 in (0..ny).step_by(BLOQUE) {
            for i0 in (0..nx).step_by(BLOQUE) {
                let c = campo(en(i0, j0, k0) + v3(1.0, 1.0, 1.0) * (medio * celda)).d;
                for k in k0..(k0 + BLOQUE).min(nz) {
                    for j in j0..(j0 + BLOQUE).min(ny) {
                        for i in i0..(i0 + BLOQUE).min(nx) {
                            d[idx(i, j, k)] = if c.abs() > lejos { c } else { campo(en(i, j, k)).d };
                        }
                    }
                }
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
                p -= normal(campo, p, h) * campo(p).d.clamp(-h, h);
                let n = normal(campo, p, h);
                let a = campo(p);
                let q = Pinta { color: [a.c.x as u8, a.c.y as u8, a.c.z as u8], rug: t.rug, mat: Mat::Pelo, luz: (sat(a.l / PELO_MAX) * 255.0) as u8 };
                id[idx(i, j, k)] = m.vert(p, n, peinado(n, (t.peina)(p)), q, 1.0);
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

fn normal(campo: &dyn Fn(V3) -> F, p: V3, h: f32) -> V3 {
    let (x, y, z) = (v3(h, 0.0, 0.0), v3(0.0, h, 0.0), v3(0.0, 0.0, h));
    v3(campo(p + x).d - campo(p - x).d, campo(p + y).d - campo(p - y).d, campo(p + z).d - campo(p - z).d).norm()
}

/// Hacia dónde cae el pelo sobre la superficie, guardado en dos números: x y z, con 4 de más en x si y es negativa.
fn peinado(n: V3, hacia: V3) -> V2 {
    let c = hacia - n * hacia.dot(n);
    let c = if c.len2() < 1e-8 { n.base().0 } else { c.norm() };
    v2(c.x + if c.y < 0.0 { 4.0 } else { 0.0 }, c.z)
}

// ---------------------------------------------------------------- cuerpo

fn cuerpo(p: V3) -> F {
    let panza = elip(p, v3(0.0, 0.300, 0.004), v3(0.205, 0.205, 0.176));
    let pecho = elip(p, v3(0.0, 0.470, -0.004), v3(0.152, 0.155, 0.130));
    let claro = suave(0.01, 0.07, p.z) * suave(0.165, 0.110, p.x.abs() * (1.0 + (p.y - 0.32).abs() * 0.7)) * suave(0.10, 0.17, p.y);
    f(smin(panza, pecho, 0.09), PELO).largo(0.017).tine(LOMO, suave(0.02, -0.12, p.z) * 0.7).tine(PANZA, claro)
}

/// Chaleco abierto al frente, con las puntas redondas y un ribete en toda la orilla.
fn chaleco(p: V3) -> F {
    let b = cuerpo(p).d;
    let abre = 0.060 + sat((0.56 - p.y) * 1.4) * 0.150;
    let frente = if p.z > 0.0 { abre - p.x.abs() } else { -0.2 };
    let orilla = smax(smax(frente, 0.262 - p.y + p.z * 0.06, 0.05), 0.079 - (espejo(p) - HOMBRO).len(), 0.01).max(p.y - 0.575);
    let d = smax(b - 0.024, orilla, 0.014);
    f(d, CHALECO).tine(0x22391b, suave(0.10, -0.10, p.z) * 0.4).tine(RIBETE, suave(-0.019, -0.014, orilla))
}

/// Pañuelo enrollado al cuello, con su nudo.
fn panuelo(p: V3) -> F {
    let a = v2(v2(p.x * 0.94, p.z + 0.004).len() - 0.126, (p.y - 0.553 + p.z * 0.22) * 0.88);
    let g = p.x.atan2(p.z);
    let pliegue = (g * 5.0 + p.y * 130.0).sin();
    let aro = a.len() - 0.037 - 0.0035 * pliegue;
    let nudo = elip(p, v3(0.0, 0.512, 0.170), v3(0.033, 0.028, 0.026));
    f(smin(aro, nudo, 0.012), PANUELO).tine(0x2b5519, suave(0.2, -0.9, pliegue) * 0.55)
}

// ---------------------------------------------------------------- cabeza

fn cabeza(p: V3) -> F {
    let q = espejo(p);
    let craneo = f(elip(p, v3(0.0, 0.790, -0.005), v3(0.232, 0.205, 0.205)), PELO).largo(0.018);
    let cachete = f(elip(q, v3(0.130, 0.702, 0.076), v3(0.122, 0.103, 0.116)), CARA).largo(0.021);
    let hocico = f(elip(p, v3(0.0, 0.724, 0.190), v3(0.088, 0.056, 0.072)), CARA).largo(0.006);
    let quijada = f(elip(p, v3(0.0, 0.640, 0.134), v3(0.104, 0.054, 0.088)), CARA).largo(0.010);
    let mut r = craneo.une(cachete, 0.060).une(hocico, 0.050).une(quijada, 0.045);
    // Los cachetes se esponjan hacia los lados.
    r.l += 0.022 * suave(0.16, 0.25, q.x) * suave(0.86, 0.74, p.y);
    // Claro alrededor de los ojos; más oscuro atrás y en la raya de la frente.
    let ojera = suave(0.120, 0.080, (q - v3(0.100, 0.796, 0.150)).len());
    r = r.tine(CARA, ojera * 0.92).tine(LOMO, suave(0.02, -0.14, p.z) * 0.75);
    r = r.tine(LOMO, suave(0.030, 0.008, p.x.abs()) * suave(0.80, 0.86, p.y) * 0.45);
    // Cerca de los ojos, la nariz y la boca el pelo es corto.
    r.l *= suave(0.072, 0.115, (q - OJO).len()) * suave(0.030, 0.070, (p - NARIZ).len());
    // Sonrisa abierta, con las comisuras hacia arriba.
    let boca = smax(elip(p, v3(0.0, 0.690, 0.238), v3(0.088, 0.066, 0.090)), p.y - 0.692 - p.x * p.x * 4.2, 0.006);
    r.l *= suave(0.0, 0.030, boca);
    if -boca > r.d {
        r = F { d: -boca, c: f(0.0, 0x5d171b).c, l: 0.0 };
    }
    // Orejas anchas con copete, a los lados de la gorra.
    let (o0, o1, o2) = (v3(0.178, 0.895, -0.030), v3(0.216, 1.002, -0.038), v3(0.238, 1.104, -0.046));
    let e = v3(q.x, q.y, o1.z + (q.z - o1.z) * 1.6);
    let oreja = smin(cono(e, o0, o1, 0.064, 0.054), cono(e, o1, o2, 0.052, 0.006), 0.012) * 0.72;
    // Por delante son huecas y rojizas.
    let plano = |v: V3| v3(v.x, v.y, 0.0);
    let adentro = suave(0.036, 0.024, dist_eje(plano(q), plano(o0.lerp(o1, 0.3)), plano(o1.lerp(o2, 0.5)))) * suave(-0.006, 0.006, q.z - o1.z);
    let hoyo = elip(q, v3(0.214, 0.998, 0.006), v3(0.031, 0.072, 0.030));
    let oreja = f(smax(oreja, -hoyo, 0.014), PELO).largo(mezcla(0.008, 0.036, suave(1.03, 1.10, p.y)));
    let mut oreja = oreja.tine(LOMO, suave(1.02, 1.09, p.y)).tine(0x8f3520, adentro);
    oreja.l *= 1.0 - 0.7 * adentro;
    r.une(oreja, 0.022)
}

/// Marco de la gorra: va un poco echada hacia atrás.
fn en_gorra(p: V3) -> V3 {
    v3(p.x, p.y - 0.898 - p.z * 0.20, p.z + 0.006)
}

fn copa(g: V3) -> f32 {
    // La banda de abajo es apenas más gruesa.
    smax(elip(g, V3::CERO, v3(0.224, 0.172, 0.216)) - 0.004 * suave(0.030, 0.022, g.y), -g.y, 0.008)
}

fn gorra(p: V3) -> F {
    let g = en_gorra(p);
    // Café al frente y verde a los lados, con las costuras marcadas.
    let a = g.x.atan2(g.z);
    let costura = (a.abs() - 0.66).abs().min((a.abs() - 1.75).abs()).min(PI - a.abs()) * g.xz().len();
    let tela = if a.abs() < 0.66 { GORRA } else { VISERA };
    let r = f(copa(g), tela).tine(0x1f2a14, suave(0.007, 0.002, costura) * 0.6).tine(0x2a4019, suave(0.026, 0.022, g.y) * 0.6);
    let baja = (g.z - 0.160).max(0.0) * 0.30 + g.x * g.x * 2.0;
    let v = v3(g.x, g.y - 0.008 + baja, g.z - 0.196);
    let visera = smax(elip(v, V3::CERO, v3(0.172, 0.0165, 0.142)), 0.06 - g.z, 0.01);
    let canto = suave(0.90, 0.97, v2(v.x / 0.172, v.z / 0.142).len());
    let boton = elip(g, v3(0.0, 0.172, 0.0), v3(0.020, 0.012, 0.020));
    r.pega(f(visera, VISERA).tine(0x1e3014, suave(0.002, -0.006, v.y) * 0.7).tine(RIBETE, canto * 0.8)).pega(f(boton, VISERA))
}

fn dist_eje(p: V3, a: V3, b: V3) -> f32 {
    let ba = b - a;
    (p - a - ba * sat((p - a).dot(ba) / ba.len2())).len()
}

// ---------------------------------------------------------------- cola

/// Camino de la cola: (punto, radio). Sube por la espalda, se abre arriba y la punta cae.
const RABO_CURVA: [(V3, f32); 9] = [
    (v3(0.0, 0.190, -0.120), 0.055),
    (v3(0.0, 0.196, -0.258), 0.086),
    (v3(0.0, 0.300, -0.384), 0.130),
    (v3(0.0, 0.478, -0.450), 0.166),
    (v3(0.0, 0.680, -0.474), 0.180),
    (v3(0.0, 0.862, -0.512), 0.166),
    (v3(0.0, 0.968, -0.612), 0.130),
    (v3(0.0, 0.930, -0.724), 0.082),
    (v3(0.0, 0.838, -0.770), 0.030),
];

/// El tramo de la cola más cercano: distancia, cuánto va del camino (de 0 a 1) y su rumbo.
fn por_la_cola(p: V3) -> (f32, f32, V3) {
    let (mut d, mut mejor, mut t, mut u) = (1e3f32, 1e3f32, 0.0, V3::ARRIBA);
    let n = RABO_CURVA.len() - 1;
    for i in 0..n {
        let ((a, ra), (b, rb)) = (RABO_CURVA[i], RABO_CURVA[i + 1]);
        let e = cono(p, a, b, ra, rb);
        d = smin(d, e, 0.05);
        if e < mejor {
            mejor = e;
            let k = sat((p - a).dot(b - a) / (b - a).len2());
            t = (i as f32 + k) / n as f32;
            // En las uniones el rumbo pasa poco a poco al del tramo vecino.
            let vecino = if k < 0.5 { i.saturating_sub(1) } else { (i + 1).min(n - 1) };
            let w = (RABO_CURVA[vecino + 1].0 - RABO_CURVA[vecino].0).norm();
            u = (b - a).norm().lerp(w, (k - 0.5).abs()).norm();
        }
    }
    (d, t, u)
}

fn cola(p: V3) -> F {
    let (d, t, _) = por_la_cola(p);
    // Mechones gruesos que siguen la cola.
    let onda = (p.x * 34.0 + (p.y * 11.0).sin() * 1.4).sin() * (p.z * 27.0 - p.y * 8.0).sin() * 0.008 * suave(0.12, 0.4, t);
    let claro = suave(0.66, 1.0, t) * 0.75;
    let orilla = suave(0.05, 0.16, p.x.abs()) * 0.35;
    f(d + onda, PELO).largo(mezcla(0.020, 0.056, suave(0.05, 0.35, t))).tine(LOMO, suave(0.07, 0.0, p.x.abs()) * 0.55 * (1.0 - claro)).tine(0xc97a3e, claro.max(orilla))
}

// ---------------------------------------------------------------- brazos y piernas

fn brazo(p: V3) -> F {
    let codo = v3(0.046, -0.118, 0.010);
    let m = v3(0.056, -0.198, 0.038);
    let mut r = f(cono(p, V3::CERO, codo, 0.055, 0.045), PELO).une(f(cono(p, codo, m, 0.045, 0.036), PELO), 0.02).largo(0.014);
    r = r.une(f(elip(p, m + v3(0.0, -0.022, 0.006), v3(0.041, 0.043, 0.031)), MANO).largo(0.003), 0.022);
    // Cuatro dedos gorditos y el pulgar.
    for i in 0..4 {
        let a = -0.60 + i as f32 * 0.40;
        let b = m + v3(a * 0.050, -0.048, 0.009);
        r = r.une(f(cono(p, b, b + v3(a * 0.022, -0.030, 0.006), 0.0155, 0.0125), MANO), 0.007);
    }
    r.une(f(cono(p, m + v3(-0.030, -0.014, 0.014), m + v3(-0.056, -0.036, 0.024), 0.0155, 0.0125), MANO), 0.008)
}

fn pierna(p: V3) -> F {
    let muslo = f(elip(p, v3(0.010, -0.030, 0.014), v3(0.101, 0.128, 0.116)), PELO).largo(0.015);
    let tobillo = f(cono(p, v3(0.014, -0.08, 0.0), v3(0.016, -0.145, 0.012), 0.056, 0.049), PELO).largo(0.010);
    let pie = f(elip(p, v3(0.018, -0.150, 0.066), v3(0.071, 0.041, 0.120)), MANO).largo(0.004);
    let mut r = muslo.une(tobillo, 0.03).une(pie, 0.03);
    for i in 0..3 {
        let x = -0.022 + i as f32 * 0.041;
        let z = 0.166 - (i as f32 - 1.0).abs() * 0.010;
        r = r.une(f(elip(p, v3(x, -0.157, z), v3(0.0245, 0.028, 0.040)), MANO), 0.010);
    }
    r.d = smax(r.d, -(p.y + 0.188), 0.006);
    r
}

/// Todo el cuerpo de pie, para saber dónde se acumula la sombra: bajo la gorra, entre las piernas, tras el chaleco.
fn bulto(p: V3) -> f32 {
    let q = espejo(p);
    let d = [chaleco(p).d, cabeza(p).d, gorra(p).d, por_la_cola(p).0, brazo((q - HOMBRO).gira(v3(0.0, 0.0, 1.0), -0.2)).d, pierna(q - CADERA).d, cuerpo(p).d];
    d.into_iter().fold(1e3, f32::min)
}

/// Oscurece cada vértice según cuánto cuerpo tiene enfrente.
fn sombrea(m: &mut Malla, lugar: V3) {
    for v in &mut m.v {
        let p = v3(v.p[0], v.p[1], v.p[2]) + lugar;
        let n = v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32).norm();
        let tapa: f32 = [(0.018f32, 0.30f32), (0.05, 0.30), (0.12, 0.28)].into_iter().map(|(h, w)| w * sat(1.0 - bulto(p + n * h) / h)).sum();
        v.m[3] = (v.m[3] as f32 * (1.0 - tapa)) as u8;
    }
}

// ---------------------------------------------------------------- hojas, cara y ojos

/// Una hoja con su vena, de `base` a `punta` y con la cara hacia `cara`. `asienta` recibe cada punto y cuánto se levanta, y
/// dice dónde va: así la misma hoja cuelga suelta o va cosida sobre la ropa.
fn hoja(m: &mut Malla, base: V3, punta: V3, cara: V3, ancho: f32, color: u32, asienta: &dyn Fn(V3, f32) -> V3) {
    const N: usize = 10;
    const S: [f32; 7] = [-1.0, -0.55, -0.11, 0.0, 0.11, 0.55, 1.0];
    let largo = punta - base;
    let lado = largo.norm().cross(cara.norm()).norm();
    let p = |t: f32, s: f32| {
        let w = ancho * (PI * sat(t).powf(0.78)).sin().max(0.0).powf(0.85);
        let sube = ancho * (0.55 * s.abs() * (1.0 - 0.62 * s.abs())) + 0.10 * ancho * (t * PI).sin();
        asienta(base + largo * t + lado * (w * s), sube)
    };
    let k = pinta(color, 0.62, Mat::Pelo);
    let ini = m.v.len() as u32;
    for i in 0..=N {
        for s in S {
            let t = mezcla(0.02, 0.98, i as f32 / N as f32);
            let e = 0.02;
            let n = (p(t, s + e) - p(t, s - e)).cross(p(t + e, s) - p(t - e, s)).norm();
            let n = if n.dot(cara) < 0.0 { -n } else { n };
            let c = if s == 0.0 { k.tono(1.55) } else { k.tono(1.06 - 0.34 * s.abs()) };
            m.vert(p(t, s), n, v2(0.0, 0.0), c, 1.0);
        }
    }
    let fila = S.len() as u32;
    for i in 0..N as u32 {
        for j in 0..fila - 1 {
            let a = ini + i * fila + j;
            m.tri(a, a + fila + 1, a + fila);
            m.tri(a, a + 1, a + fila + 1);
        }
    }
}

/// Baja un punto hasta la superficie de un campo y lo deja a cierta altura sobre ella.
fn sobre(campo: &dyn Fn(V3) -> F, mut p: V3, alto: f32) -> V3 {
    for _ in 0..4 {
        p -= normal(campo, p, 0.004) * campo(p).d;
    }
    p + normal(campo, p, 0.004) * alto
}

/// La ropa del torso: chaleco con dos hojas bordadas a cada lado, y el pañuelo con las puntas de hoja.
fn ropa(e: f32) -> Malla {
    let quieto = |_: V3| V3::ARRIBA;
    let mut m = esculpe(&Talla { lo: v3(-0.27, 0.20, -0.24), hi: v3(0.27, 0.62, 0.25), celda: e * 0.80, rug: 0.92, campo: &chaleco, peina: &quieto });
    m.junta(&esculpe(&Talla { lo: v3(-0.20, 0.44, -0.20), hi: v3(0.20, 0.66, 0.22), celda: e * 0.80, rug: 0.88, campo: &panuelo, peina: &quieto }));
    for s in [-1.0f32, 1.0] {
        for (a, b) in [(v3(0.146, 0.366, 0.11), v3(0.128, 0.428, 0.11)), (v3(0.184, 0.284, 0.09), v3(0.170, 0.348, 0.10))] {
            let (a, b) = (v3(a.x * s, a.y, a.z), v3(b.x * s, b.y, b.z));
            hoja(&mut m, a, b, v3(0.9 * s, 0.1, 1.0), 0.019, HOJA, &|p, h| sobre(&cuerpo, p, 0.0265 + h * 0.5));
        }
    }
    // Cada punta cae y se curva con la panza.
    for (b, ancho, c) in [(v3(-0.088, 0.418, 0.200), 0.034, HOJA), (v3(0.088, 0.424, 0.200), 0.034, HOJA), (v3(0.004, 0.382, 0.222), 0.036, 0x5da033)] {
        let a = v3(b.x * 0.16, 0.512, 0.186);
        let cae = (a.y - b.y).max(0.01);
        hoja(&mut m, a, b, v3(b.x * 1.5, 0.25, 1.0), ancho, c, &|p, h| {
            let t = sat((a.y - p.y) / cae);
            p + v3(0.0, 0.0, h + 0.012 * (t * PI).sin())
        });
    }
    m
}

/// Lo que va sobre la cara: gorra con sus hojas, nariz, lengua, dientes, cejas y el contorno de los ojos.
fn cara(e: f32) -> Malla {
    let quieto = |_: V3| V3::ARRIBA;
    let mut m = esculpe(&Talla { lo: v3(-0.28, 0.84, -0.27), hi: v3(0.28, 1.12, 0.38), celda: e * 0.76, rug: 0.90, campo: &gorra, peina: &quieto });
    // Tres hojas al frente, apenas despegadas de la gorra.
    for (a, l, w) in [(1.05f32, 0.084f32, 0.027f32), (-1.05, 0.084, 0.027), (0.0, 0.098, 0.031)] {
        let b = v3(0.0, 0.966, 0.225);
        let p = b + v3(a.sin() * l, a.cos() * l, 0.0);
        hoja(&mut m, b, p, v3(0.0, 0.35, 1.0), w, HOJA, &|p, h| {
            let t = (p - b).len() / l;
            sobre(&gorra, p, 0.004 + h * 0.8 + 0.012 * t * t)
        });
    }
    m.esfera(NARIZ, v3(0.036, 0.026, 0.024), 20, pinta(0x3a1f17, 0.36, Mat::Pelo));
    // Del pie de la nariz a la boca.
    m.tubo(&[v3(0.0, 0.738, 0.264), v3(0.0, 0.716, 0.262), v3(0.0, 0.698, 0.250)], &[0.004, 0.0035, 0.003], 6, pinta(0x6e3a22, 0.9, Mat::Pelo), true);
    m.esfera(v3(0.0, 0.642, 0.196), v3(0.052, 0.020, 0.048), 16, pinta(0xd9626a, 0.45, Mat::Pelo));
    for s in [-1.0f32, 1.0] {
        m.esfera(v3(0.0165 * s, 0.682, 0.232), v3(0.0160, 0.0205, 0.0085), 12, pinta(0xfffaf0, 0.32, Mat::Pelo));
        // Cejas levantadas y la línea de arriba de los ojos.
        let ceja = |x: f32, y: f32| sobre(&cabeza, v3(x * s, y, 0.20), 0.005);
        m.tubo(&[ceja(0.064, 0.912), ceja(0.092, 0.919), ceja(0.122, 0.912), ceja(0.146, 0.894)], &[0.0050, 0.0080, 0.0075, 0.003], 8, pinta(0x54260f, 0.95, Mat::Pelo), true);
        let o = v3(OJO.x * s, OJO.y, OJO.z);
        let linea: Vec<V3> = (0..=12)
            .map(|i| {
                let a = mezcla(0.05, PI - 0.85, i as f32 / 12.0);
                sobre(&cabeza, o + v3(a.cos() * (GLOBO.x + 0.003) * s, a.sin() * (GLOBO.y + 0.002), 0.05), 0.0)
            })
            .collect();
        let g: Vec<f32> = (0..=12).map(|i| 0.0015 + 0.0050 * (i as f32 / 12.0 * PI).sin().max(0.0).powf(0.7)).collect();
        m.tubo(&linea, &g, 6, pinta(0x3a2015, 0.8, Mat::Pelo), true);
    }
    m
}

fn ojos() -> Malla {
    let mut m = Malla::new();
    for s in [-1.0f32, 1.0] {
        let c = v3(OJO.x * s, OJO.y, OJO.z) - CUELLO;
        let mira = v3(0.05 * s, 0.02, 1.0).norm();
        let base = m.v.len();
        m.esfera(c, GLOBO, 28, pinta(0xfffdf8, 0.05, Mat::Pelo).con_luz(40));
        for v in &mut m.v[base..] {
            // uv = (ángulo desde donde mira, arriba o abajo): el sombreador pinta pupila e iris.
            let d = v3((v.p[0] - c.x) / GLOBO.x, (v.p[1] - c.y) / GLOBO.y, (v.p[2] - c.z) / GLOBO.z).norm();
            v.uv = [d.dot(mira).clamp(-1.0, 1.0).acos(), d.y];
        }
        // Brillos: uno grande arriba y otro chico abajo. Salen apenas del ojo, para que el párpado los tape.
        m.esfera(c + v3(0.016, 0.026, GLOBO.z * 0.875), v3(0.0150, 0.0165, 0.0045), 12, pinta(0xffffff, 0.02, Mat::Pelo).con_luz(255));
        m.esfera(c + v3(-0.017, -0.021, GLOBO.z * 0.885), v3(0.0072, 0.0072, 0.0038), 8, pinta(0xffffff, 0.02, Mat::Pelo).con_luz(190));
    }
    m
}

fn parpados() -> Malla {
    let mut m = Malla::new();
    for s in [-1.0f32, 1.0] {
        let c = v3(OJO.x * s, OJO.y, OJO.z) - CUELLO;
        m.esfera(c, GLOBO * TAPA, 22, pinta(0xcf9457, 0.9, Mat::Pelo));
        // Pestaña del ojo cerrado.
        let n = 10;
        let pts: Vec<V3> = (0..=n)
            .map(|i| {
                let a = mezcla(-1.05, 1.05, i as f32 / n as f32);
                c + v3(a.sin() * GLOBO.x * 1.105, -0.016 - a.cos() * 0.014, a.cos() * GLOBO.z * 1.135)
            })
            .collect();
        m.tubo(&pts, &vec![0.0042; n + 1], 6, pinta(0x3a2015, 0.9, Mat::Pelo), true);
    }
    m
}

// ---------------------------------------------------------------- modelo

/// Una pieza: a qué parte del cuerpo pertenece y su malla, con la articulación en el origen.
pub struct Pieza {
    pub parte: usize,
    /// Se dibuja una vez, a ras: piel, ropa u ojos.
    pub piel: bool,
    /// Se repite en capas para hacer el pelo.
    pub pelo: bool,
    pub m: Malla,
}

/// Se esculpe en tres tandas (cuerpo, cabeza y cola), para no detener la página todo de una vez.
pub const TANDAS: usize = 3;

pub fn modelo(detalle: f32) -> Vec<Pieza> {
    (0..TANDAS).flat_map(|n| tanda(n, detalle)).collect()
}

fn corre(m: &mut Malla, d: V3) {
    for v in &mut m.v {
        v.p = (v3(v.p[0], v.p[1], v.p[2]) + d).arr();
    }
}

/// La misma pieza del otro lado.
fn reflejo(m: &Malla) -> Malla {
    let mut o = m.clone();
    for v in &mut o.v {
        v.p[0] = -v.p[0];
        v.n[0] = -v.n[0].max(-127);
        // También se voltea hacia dónde va peinado.
        let abajo = v.uv[0] > 2.0;
        v.uv[0] = if abajo { 8.0 - v.uv[0] } else { -v.uv[0] };
    }
    for t in o.i.chunks_mut(3) {
        t.swap(1, 2);
    }
    o
}

/// Las piezas de una tanda.
pub fn tanda(n: usize, detalle: f32) -> Vec<Pieza> {
    let e = 0.0125 / detalle;
    let pelo = |lo: V3, hi: V3, celda: f32, campo: &dyn Fn(V3) -> F, peina: &dyn Fn(V3) -> V3| esculpe(&Talla { lo, hi, celda, rug: 0.88, campo, peina });
    let abajo = |p: V3| v3(p.x * 1.2, -1.0, -0.25);
    match n {
        0 => {
            let mut t = pelo(v3(-0.25, 0.05, -0.22), v3(0.25, 0.67, 0.23), e * 1.6, &cuerpo, &abajo);
            let mut r = ropa(e);
            let mut b = pelo(v3(-0.09, -0.33, -0.09), v3(0.14, 0.08, 0.13), e * 0.76, &brazo, &abajo);
            let mut q = pelo(v3(-0.13, -0.22, -0.14), v3(0.15, 0.13, 0.25), e * 1.12, &pierna, &abajo);
            for (m, d) in [(&mut t, V3::CERO), (&mut r, V3::CERO), (&mut b, HOMBRO), (&mut q, CADERA)] {
                sombrea(m, d);
            }
            let (bi, qi) = (reflejo(&b), reflejo(&q));
            let p = |parte, pelo, m| Pieza { parte, piel: true, pelo, m };
            vec![
                p(TORSO, true, t),
                p(TORSO, false, r),
                p(BRAZO_D, true, b),
                p(BRAZO_I, true, bi),
                p(PIERNA_D, true, q),
                p(PIERNA_I, true, qi),
                p(OJOS, false, ojos()),
                p(PARPADO, false, parpados()),
            ]
        }
        1 => {
            // El pelo de la cara sale de la nariz hacia atrás.
            let atras = |p: V3| (p - v3(0.0, 0.740, 0.240)).norm() + v3(0.0, -0.25, -0.15);
            let (lo, hi) = (v3(-0.33, 0.55, -0.25), v3(0.33, 1.17, 0.31));
            // La piel lleva los ojos y la boca bien recortados; las capas de pelo no necesitan tanto.
            let piezas = [(true, false, pelo(lo, hi, e * 0.82, &cabeza, &atras)), (false, true, pelo(lo, hi, e * 1.5, &cabeza, &atras)), (true, false, cara(e))];
            piezas
                .into_iter()
                .map(|(piel, pelo, mut m)| {
                    sombrea(&mut m, V3::CERO);
                    corre(&mut m, -CUELLO);
                    Pieza { parte: CABEZA, piel, pelo, m }
                })
                .collect()
        }
        _ => {
            let mut c = pelo(v3(-0.23, 0.04, -0.87), v3(0.23, 1.13, -0.03), e * 1.9, &cola, &|p| por_la_cola(p).2);
            sombrea(&mut c, V3::CERO);
            corre(&mut c, -RABO);
            vec![Pieza { parte: COLA, piel: true, pelo: true, m: c }]
        }
    }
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
    Celebra,
}
pub const GESTOS: [Gesto; 8] = [Gesto::Quieto, Gesto::Saluda, Gesto::Corre, Gesto::Salta, Gesto::Sentado, Gesto::Duerme, Gesto::Vuela, Gesto::Celebra];

/// Ángulos de las articulaciones en un instante. Como son solo números, dos posturas se pueden mezclar.
#[derive(Clone, Copy, Debug)]
pub struct Postura {
    /// Cuánto sube el cuerpo, cuánto se inclina al frente y de lado, y cuánto se estira al respirar.
    sube: f32,
    frente: f32,
    lado: f32,
    respira: f32,
    /// Cabeza: cabecea, mira a los lados y ladea.
    cuello: [f32; 3],
    /// Brazos y piernas: derecho e izquierdo.
    brazos: [[f32; 2]; 2],
    piernas: [f32; 2],
    /// Cola: inclinación (negativa = hacia atrás, lejos de la cabeza), giro y cuánto se dobla la punta (de lado, atrás).
    cola: [f32; 2],
    dobla: [f32; 2],
    ojos: f32,
}

impl Postura {
    const CERO: Postura = Postura {
        sube: 0.0,
        frente: 0.0,
        lado: 0.0,
        respira: 0.0,
        cuello: [0.0; 3],
        brazos: [[0.0; 2]; 2],
        piernas: [0.0; 2],
        cola: [0.0; 2],
        dobla: [0.0; 2],
        ojos: 0.0,
    };

    /// Suma otra postura con un peso.
    fn suma(&mut self, o: &Postura, k: f32) {
        self.sube += o.sube * k;
        self.frente += o.frente * k;
        self.lado += o.lado * k;
        self.respira += o.respira * k;
        for i in 0..3 {
            self.cuello[i] += o.cuello[i] * k;
        }
        for i in 0..2 {
            for j in 0..2 {
                self.brazos[i][j] += o.brazos[i][j] * k;
            }
            self.piernas[i] += o.piernas[i] * k;
            self.cola[i] += o.cola[i] * k;
            self.dobla[i] += o.dobla[i] * k;
        }
        self.ojos += o.ojos * k;
    }

    /// Dónde va cada parte.
    fn partes(&self) -> [M4; PARTES] {
        let x = v3(1.0, 0.0, 0.0);
        let z = v3(0.0, 0.0, 1.0);
        let r = self.respira;
        let cuerpo =
            M4::mueve(v3(0.0, self.sube, 0.0)) * M4::gira(z, self.lado) * M4::gira(x, self.frente) * M4::escala(v3(1.0 - 0.006 * r, 1.0 + 0.010 * r, 1.0 - 0.006 * r));
        let espejo = |v: V3| v3(-v.x, v.y, v.z);
        let [cx, cy, cz] = self.cuello;
        let cabeza = cuerpo * M4::mueve(CUELLO) * M4::gira_y(cy) * M4::gira(x, cx) * M4::gira(z, cz);
        let brazo = |h: V3, [adelante, lado]: [f32; 2], s: f32| cuerpo * M4::mueve(h) * M4::gira(x, adelante) * M4::gira(z, lado * s);
        let pierna = |c: V3, a: f32| cuerpo * M4::mueve(c) * M4::gira(x, -a);
        let abierto = if self.ojos > 0.5 { 0.0 } else { 1.0 };
        [
            cuerpo,
            cabeza,
            cuerpo * M4::mueve(RABO) * M4::gira_y(self.cola[1]) * M4::gira(x, self.cola[0]),
            brazo(HOMBRO, self.brazos[0], 1.0),
            brazo(espejo(HOMBRO), self.brazos[1], -1.0),
            pierna(CADERA, self.piernas[0]),
            pierna(espejo(CADERA), self.piernas[1]),
            cabeza,
            cabeza * M4::escala(v3(1.0, 1.0, 1.0) * mezcla(1.0, 0.0001, abierto)),
        ]
    }
}

/// La postura de un gesto. `t` en segundos, `paso` es la fase de la carrera (1 = un ciclo), `fuerza` de 0 a 1.
fn postura(g: Gesto, t: f32, paso: f32, fuerza: f32) -> Postura {
    let respira = (t * 2.1).sin();
    let parpadea = (t * 0.31).fract() < 0.035 || ((t * 0.31 + 0.045).fract() < 0.03 && (t * 0.11).fract() < 0.4);
    let reposo = Postura {
        respira,
        cuello: [0.02 * respira, 0.16 * (t * 0.43).sin() * (t * 0.17).cos(), 0.05 * (t * 0.61).sin()],
        brazos: [[0.12 + 0.03 * respira, 0.22]; 2],
        cola: [-0.05 - 0.04 * (t * 1.3).sin(), 0.42 + 0.10 * (t * 0.9).sin()],
        dobla: [0.050 * (t * 1.9).sin() + 0.018 * (t * 3.1).sin(), -0.018 - 0.016 * (t * 1.4).cos()],
        ojos: if parpadea { 1.0 } else { 0.0 },
        ..Postura::CERO
    };
    match g {
        Gesto::Quieto => reposo,
        Gesto::Saluda => {
            let s = (t * 7.2).sin();
            Postura { lado: 0.035 * (t * 2.1).sin(), brazos: [[-0.30, 2.05 + 0.27 * s], reposo.brazos[1]], cuello: [reposo.cuello[0], 0.0, -0.12 + 0.03 * s], ..reposo }
        }
        Gesto::Corre => {
            // Galope de ardilla: ondas suaves, sin topes. El cuerpo va inclinado, la cabeza se mantiene nivelada y
            // la cola fluye hacia atrás, un poco después que el cuerpo.
            let a = paso * TAU;
            let onda = (a + 0.9).sin();
            let salto = 0.5 - 0.5 * (a - 0.5).cos();
            let frente = (0.27 + 0.065 * onda) * fuerza;
            Postura {
                sube: 0.055 * salto * fuerza,
                frente,
                lado: 0.018 * (a * 0.5).sin() * fuerza,
                cuello: [-0.86 * frente + 0.02 * (a + 1.6).sin() * fuerza, 0.0, -0.014 * (a * 0.5).sin() * fuerza],
                brazos: [[(-0.30 - 0.78 * (a + 2.5).sin()) * fuerza, 0.13], [(-0.30 - 0.78 * (a + 1.9).sin()) * fuerza, 0.13]],
                piernas: [(0.10 + 0.80 * a.sin()) * fuerza, (0.10 + 0.80 * (a - 0.65).sin()) * fuerza],
                cola: [-(0.50 + 0.10 * (a - 1.1).sin()) * fuerza, 0.05 * (a * 0.5 - 0.6).sin()],
                dobla: [0.035 * (a * 0.5 - 1.2).sin() * fuerza, -(0.085 + 0.060 * (a - 2.3).sin()) * fuerza],
                ..reposo
            }
        }
        Gesto::Salta => Postura {
            frente: 0.20 * fuerza,
            cuello: [-0.15, 0.0, 0.0],
            brazos: [[-1.45, 0.70]; 2],
            piernas: [0.70, 0.45],
            cola: [-0.62, 0.0],
            dobla: [0.0, -0.10],
            ..reposo
        },
        Gesto::Sentado => Postura { sube: -0.105, brazos: [[-0.70 + 0.03 * respira, -0.12]; 2], piernas: [-1.25; 2], ..reposo },
        Gesto::Duerme => Postura {
            sube: -0.105 + 0.008 * (t * 1.1).sin(),
            frente: 0.16,
            respira: 0.0,
            cuello: [0.20 + 0.02 * (t * 1.1).sin(), 0.0, 0.20],
            brazos: [[-0.95, -0.25]; 2],
            piernas: [-1.25; 2],
            cola: [-0.20, 0.15],
            dobla: [0.01 * (t * 1.1).sin(), -0.02],
            ojos: 1.0,
            ..reposo
        },
        // Colgado de una hoja: brazos arriba y patas al viento.
        Gesto::Vuela => Postura {
            frente: 0.10 + 0.08 * (t * 1.4).sin(),
            lado: 0.10 * (t * 0.9).sin(),
            brazos: [[-0.12, 2.12]; 2],
            piernas: [0.35 + 0.22 * (t * 1.7).sin(), 0.30 + 0.22 * (t * 1.7 + 1.1).sin()],
            cola: [-0.48 - 0.12 * (t * 1.9).sin(), 0.10 * (t * 0.8).sin()],
            dobla: [0.05 * (t * 1.6).sin(), -0.07 - 0.03 * (t * 2.1).cos()],
            ..reposo
        },
        // Brinquitos con los brazos arriba, de un pie al otro.
        Gesto::Celebra => {
            let a = t * 1.7 * TAU;
            let salto = 0.5 - 0.5 * a.cos();
            let lado = (a * 0.5).sin();
            Postura {
                sube: 0.17 * salto,
                frente: -0.07 * salto,
                lado: 0.075 * lado,
                cuello: [-0.12 * salto, 0.0, -0.10 * lado],
                brazos: [[-0.25, 2.02 + 0.24 * (a + 0.6).sin()], [-0.25, 2.02 - 0.24 * (a + 0.6).sin()]],
                piernas: [0.34 * salto * (1.0 + lado), 0.34 * salto * (1.0 - lado)],
                cola: [-0.22 - 0.10 * (a - 0.9).sin(), 0.30 * (a * 0.5 - 0.5).sin()],
                dobla: [0.07 * (a * 0.5 - 1.1).sin(), -0.05 - 0.04 * (a - 1.6).cos()],
                ojos: 0.0,
                ..reposo
            }
        }
    }
}

/// Las partes de un gesto puro, sin transición.
pub fn pose(g: Gesto, t: f32, paso: f32, fuerza: f32) -> [M4; PARTES] {
    postura(g, t, paso, fuerza).partes()
}

/// Un resorte amortiguado: persigue su meta con un poco de atraso y de inercia.
#[derive(Clone, Copy, Debug, Default)]
struct Resorte {
    x: f32,
    v: f32,
}
impl Resorte {
    fn cuadro(&mut self, meta: f32, dureza: f32, freno: f32, dt: f32) -> f32 {
        // En pasos cortos, para que no se dispare si un cuadro tarda.
        let n = (dt / 0.008).ceil().max(1.0);
        let h = dt / n;
        for _ in 0..n as usize {
            self.v += ((meta - self.x) * dureza - self.v * freno) * h;
            self.x += self.v * h;
        }
        self.x
    }
}

/// Lleva a Praditos de un gesto a otro sin brincos: cada gesto tiene un peso que sube o baja poco a poco, y la cola
/// sigue al cuerpo con resortes.
#[derive(Clone, Debug)]
pub struct Animacion {
    pesos: [Resorte; 8],
    cola: [Resorte; 4],
    /// Inclinación de lado en las curvas.
    curva: Resorte,
    giro: f32,
    nueva: bool,
}

impl Default for Animacion {
    fn default() -> Self {
        Animacion { pesos: [Resorte::default(); 8], cola: [Resorte::default(); 4], curva: Resorte::default(), giro: 0.0, nueva: true }
    }
}

/// Hasta dónde puede inclinarse la cola hacia la cabeza sin tocarla.
const TOPE_COLA: f32 = 0.0;

impl Animacion {
    /// Dónde va cada parte y cuánto se dobla la cola. `giro` es el rumbo del cuerpo: al doblar se inclina y la cola se abre.
    pub fn cuadro(&mut self, g: Gesto, t: f32, dt: f32, paso: f32, fuerza: f32, giro: f32) -> ([M4; PARTES], [f32; 2]) {
        let dt = dt.clamp(0.0, 0.1);
        // Los pesos arrancan y terminan suave. Saltar pide un cambio más rápido que sentarse.
        let w = if g == Gesto::Salta { 17.0 } else { 12.0 };
        let mut total = 0.0;
        for (p, o) in self.pesos.iter_mut().zip(GESTOS) {
            let meta = if o == g { 1.0 } else { 0.0 };
            if self.nueva {
                *p = Resorte { x: meta, v: 0.0 };
            }
            total += p.cuadro(meta, w * w, 2.0 * w, dt).max(0.0);
        }
        let mut q = Postura::CERO;
        for (p, o) in self.pesos.iter().zip(GESTOS) {
            if p.x > 1e-3 {
                q.suma(&postura(o, t, paso, fuerza), p.x / total);
            }
        }
        // Qué tan rápido está doblando.
        let mut d = (giro - self.giro).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        let vira = if self.nueva || dt < 1e-4 { 0.0 } else { (d / dt).clamp(-7.0, 7.0) };
        self.giro = giro;
        let metas = [q.cola[0], q.cola[1] - vira * 0.075, q.dobla[0] - vira * 0.018, q.dobla[1]];
        if self.nueva {
            for (r, m) in self.cola.iter_mut().zip(metas) {
                *r = Resorte { x: m, v: 0.0 };
            }
            self.nueva = false;
        }
        let corre = self.pesos[2].x;
        q.cola[0] = self.cola[0].cuadro(metas[0], 150.0, 19.0, dt).clamp(-1.05, TOPE_COLA);
        q.cola[1] = self.cola[1].cuadro(metas[1], 90.0, 13.0, dt).clamp(-0.75, 0.75);
        q.dobla[0] = self.cola[2].cuadro(metas[2], 110.0, 13.0, dt).clamp(-0.16, 0.16);
        q.dobla[1] = self.cola[3].cuadro(metas[3], 150.0, 17.0, dt).clamp(-0.22, 0.0);
        q.lado += self.curva.cuadro(-vira * 0.045 * corre, 70.0, 15.0, dt).clamp(-0.2, 0.2);
        (q.partes(), q.dobla)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_esculpe_completo_y_cerrado() {
        let m = modelo(1.0);
        let (mut total, mut peludo) = (0, 0);
        for p in &m {
            assert!(p.m.v.len() > 100, "parte {}: {} vértices", p.parte, p.m.v.len());
            assert!(p.m.v.iter().all(|v| v.p.iter().chain(&v.uv).all(|c| c.is_finite())));
            total += p.m.i.len() / 3;
            peludo += if p.pelo { p.m.i.len() / 3 } else { 0 };
            println!("  parte {} {}: {} triángulos", p.parte, if p.pelo { "con pelo" } else { "lisa" }, p.m.i.len() / 3);
            if !p.pelo {
                continue;
            }
            // En una malla cerrada cada arista aparece dos veces.
            let mut a: std::collections::HashMap<(u32, u32), i32> = Default::default();
            for t in p.m.i.chunks(3) {
                for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *a.entry((p.min(q), p.max(q))).or_default() += if p < q { 1 } else { -1 };
                }
            }
            assert!(a.values().all(|v| *v == 0), "la parte {} tiene huecos", p.parte);
        }
        println!("Praditos: {total} triángulos, {peludo} con pelo");
        assert!((0..PARTES).all(|k| m.iter().any(|p| p.parte == k)));
        assert!(peludo < 32_000, "{peludo}: cada capa de pelo los repite");
    }

    /// Saltarse los bloques lejanos no le quita nada a la figura: cerca de cada vértice el campo vale cero, y no falta ninguno.
    #[test]
    fn los_bloques_no_se_comen_nada() {
        let quieto = |_: V3| V3::ARRIBA;
        let campos: [(&str, &dyn Fn(V3) -> F); 7] =
            [("cuerpo", &cuerpo), ("chaleco", &chaleco), ("pañuelo", &panuelo), ("cabeza", &cabeza), ("gorra", &gorra), ("cola", &cola), ("brazo", &brazo)];
        for (n, campo) in campos {
            let (lo, hi, e) = (v3(-0.36, -0.36, -0.90), v3(0.36, 1.20, 0.42), 0.024);
            let m = esculpe(&Talla { lo, hi, celda: e, rug: 0.9, campo, peina: &quieto });
            // Cuenta a mano las celdas por donde pasa la superficie.
            let c = |a: f32, b: f32| ((b - a) / e).ceil() as usize;
            let (nx, ny, nz) = (c(lo.x, hi.x), c(lo.y, hi.y), c(lo.z, hi.z));
            let idx = |i: usize, j: usize, k: usize| (k * (ny + 1) + j) * (nx + 1) + i;
            let v: Vec<bool> = (0..(nx + 1) * (ny + 1) * (nz + 1))
                .map(|q| campo(lo + v3((q % (nx + 1)) as f32, (q / (nx + 1) % (ny + 1)) as f32, (q / (nx + 1) / (ny + 1)) as f32) * e).d < 0.0)
                .collect();
            let mut cuantas = 0;
            for k in 0..nz {
                for j in 0..ny {
                    for i in 0..nx {
                        let d = (0..8).filter(|q| v[idx(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]).count();
                        cuantas += (d != 0 && d != 8) as usize;
                    }
                }
            }
            assert_eq!(m.v.len(), cuantas, "{n}");
        }
    }

    #[test]
    fn mide_lo_que_debe_y_mira_al_frente() {
        let q = pose(Gesto::Quieto, 0.0, 0.0, 0.0);
        let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
        for p in modelo(0.6) {
            for v in &p.m.v {
                let w = q[p.parte].punto(v3(v.p[0], v.p[1], v.p[2]));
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
        for g in GESTOS {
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

    /// Con los ojos cerrados, ni el ojo ni sus brillos se asoman por el párpado.
    #[test]
    fn el_parpado_tapa_el_ojo() {
        let m = ojos();
        for v in &m.v {
            let p = v3(v.p[0], v.p[1], v.p[2]) + CUELLO;
            let q = espejo(p) - OJO;
            let k = v3(q.x / GLOBO.x, q.y / GLOBO.y, q.z / GLOBO.z).len();
            // El párpado tiene pocos lados: entre uno y otro se hunde un uno por ciento.
            assert!(k < TAPA * 0.99, "se asoma en {p:?}: {k}");
        }
    }

    /// Cuánto entra un punto en la cabeza, la gorra o el cuello: negativo si no los toca.
    fn dentro_de_la_cabeza(p: V3) -> f32 {
        // `p` viene en el marco de la cabeza, con el cuello en el origen.
        -cabeza(p + CUELLO).d.min(gorra(p + CUELLO).d)
    }

    /// La cola no atraviesa la cabeza en ningún gesto, ni al pasar de uno a otro, ni al doblar corriendo.
    #[test]
    fn la_cola_no_toca_la_cabeza() {
        let m = tanda(2, 0.45).remove(0).m;
        let cola: Vec<(V3, f32)> = m.v.iter().step_by(3).map(|v| (v3(v.p[0], v.p[1], v.p[2]), sat(v.p[1] / ALTO_COLA))).collect();
        let mut a = Animacion::default();
        let (mut peor, mut donde) = (-9.0f32, String::new());
        let mut az = Azar::new(4);
        let (mut g, mut giro, mut vira, mut paso) = (Gesto::Quieto, 0.0f32, 0.0f32, 0.0f32);
        for i in 0..1500 {
            let t = i as f32 / 60.0;
            if i % 75 == 0 {
                g = GESTOS[(i / 75) % 8];
                if i > 600 {
                    g = az.de(&[Gesto::Corre, Gesto::Corre, Gesto::Salta, Gesto::Quieto]);
                }
                vira = az.en(-4.0, 4.0);
            }
            giro += vira / 60.0;
            paso += 6.4 / 2.7 / 60.0;
            let (q, d) = a.cuadro(g, t, 1.0 / 60.0, paso, 1.0, giro);
            if i % 3 != 0 {
                continue;
            }
            let inv = q[CABEZA].inversa();
            for (p, s) in &cola {
                // El mismo doblez que hace el sombreador.
                let p = *p + v3(d[0], 0.0, d[1]) * (s * s);
                let e = dentro_de_la_cabeza(inv.punto(q[COLA].punto(p)));
                if e > peor {
                    peor = e;
                    donde = format!("{g:?} en t = {t:.2}");
                }
            }
        }
        println!("la cola pasa a {:.3} m de la cabeza, {donde}", -peor);
        assert!(peor < -0.02, "la cola entra {peor:.3} m en la cabeza: {donde}");
        // Y la prueba sí lo notaría: inclinada hacia adelante, como estaba antes, la atraviesa.
        let q = Postura { frente: 0.4, cuello: [-0.34, 0.0, 0.0], cola: [0.5, 0.0], ..Postura::CERO }.partes();
        let inv = q[CABEZA].inversa();
        assert!(cola.iter().any(|(p, _)| dentro_de_la_cabeza(inv.punto(q[COLA].punto(*p))) > 0.05));
    }

    /// De un cuadro al siguiente nada brinca, ni al cambiar de gesto.
    #[test]
    fn el_movimiento_es_continuo() {
        let mut a = Animacion::default();
        let puntas = [(CABEZA, v3(0.0, 0.4, 0.1)), (COLA, v3(0.0, 0.7, -0.4)), (BRAZO_D, v3(0.03, -0.25, 0.04)), (PIERNA_I, v3(0.0, -0.17, 0.12))];
        let mut antes: Option<Vec<V3>> = None;
        let (mut g, mut paso) = (Gesto::Quieto, 0.0);
        for i in 0..1400 {
            if i % 50 == 0 {
                g = GESTOS[(i / 50 * 3) % 8];
            }
            paso += if g == Gesto::Corre { 6.4 / 2.7 / 60.0 } else { 0.0 };
            let (q, _) = a.cuadro(g, i as f32 / 60.0, 1.0 / 60.0, paso, 1.0, 0.0);
            let p: Vec<V3> = puntas.iter().map(|(k, p)| q[*k].punto(*p)).collect();
            if let Some(v) = &antes {
                for (x, y) in p.iter().zip(v) {
                    assert!((*x - *y).len() < 0.075, "brinca {:.3} m en un cuadro ({g:?}, cuadro {i})", (*x - *y).len());
                }
            }
            antes = Some(p);
        }
    }
}
