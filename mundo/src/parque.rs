//! Lo que hay en las áreas comunes: gradas, kioscos, juegos, columpios, bancas, letreros y alumbrado.
//! Cada parque lleva lo que tiene en la realidad, en su lugar.

use crate::arboles::hojarasca;
use crate::casas::Copia;
use crate::letreros;
use crate::lindero::{self, ALTO_CRUCETA, Piezas};
use crate::malla::*;
use crate::mates::*;
use crate::portico::{self, letrero, tumulo};
use crate::trazado::*;

const CONCRETO: Pinta = pinta(0xcfcabd, 0.9, Mat::Concreto);
const BLANCO: Pinta = pinta(0xf3f0e8, 0.8, Mat::Pintura);
const NEGRO: Pinta = pinta(0x23262a, 0.45, Mat::Metal);
/// Lámina roja de los dos kioscos y su remate.
const LAMINA: Pinta = pinta(0x8e2a31, 0.50, Mat::Lamina);
const ORILLA_ROJA: Pinta = pinta(0x7c2229, 0.5, Mat::Metal);
const CABALLETE: Pinta = pinta(0xb98183, 0.5, Mat::Metal);
const ROJO: Pinta = pinta(0xc0332c, 0.42, Mat::Mate);
const AMARILLO: Pinta = pinta(0xf3bd1d, 0.42, Mat::Mate);
const AZUL: Pinta = pinta(0x2a6fc0, 0.42, Mat::Mate);
const CELESTE: Pinta = pinta(0x58a5dc, 0.45, Mat::Mate);
const VERDE: Pinta = pinta(0x23834a, 0.42, Mat::Mate);
const TERRACOTA: Pinta = pinta(0xb8603c, 0.5, Mat::Mate);

fn suelo(p: V2) -> V3 {
    p.y(altura(p))
}

/// Gradas de la plaza: tres arcos anchos de concreto que al centro se tocan y hacia las puntas se abren. Lo que queda
/// entre uno y otro es césped a la altura del asiento, porque suben por una colina.
fn gradas(m: &mut Malla) {
    let n = 44;
    for (i, g) in GRADAS.iter().enumerate() {
        let a = |k: usize| g.ang * (2.0 * k as f32 / n as f32 - 1.0);
        let p = |k: usize, d: f32| de_gradas(g.frente(a(k).abs()) + d, a(k));
        let y = g.h;
        for k in 0..n {
            let (a, b, c, d) = (p(k, 0.0), p(k + 1, 0.0), p(k + 1, HUELLA), p(k, HUELLA));
            m.quad(a.y(y), b.y(y), c.y(y), d.y(y), CONCRETO.tono(1.1));
            // Frente y espalda: se oscurecen donde topan con el suelo. Van redondos, sin que se noten los pedazos.
            for (p, q, s) in [(a, b, -1.0f32), (c, d, 1.0)] {
                let y0 = (altura(p).min(altura(q)) - 0.1).min(y - 0.1);
                let n = |p: V2| ((p - PLAZA).norm() * s).y(0.0);
                let u = |p: V2| en_gradas(p).1 * g.r;
                let i = [(p, y0, 0.66), (q, y0, 0.66), (q, y, 1.0), (p, y, 1.0)].map(|(p, y, ao)| m.vert(p.y(y), n(p), v2(u(p), y), CONCRETO, ao));
                m.tri(i[0], i[1], i[2]);
                m.tri(i[0], i[2], i[3]);
            }
        }
        for (k, s) in [(0usize, 1.0f32), (n, -1.0)] {
            let (a, d) = (p(k, 0.0), p(k, HUELLA));
            let (a, d) = if s > 0.0 { (d, a) } else { (a, d) };
            m.quad(a.y(-0.1), d.y(-0.1), d.y(y), a.y(y), CONCRETO);
        }
        // Césped hasta la grada de arriba, a la altura de este asiento.
        if let Some(arriba) = GRADAS.get(i + 1) {
            let verde = pinta(0x5d6f36, 1.0, Mat::Cesped);
            let filas = 4;
            let q = |k: usize, j: usize| {
                let r = a(k).abs().min(g.ang - 0.002);
                let (r0, r1) = (g.frente(r) + HUELLA - 0.01, arriba.frente(r) + 0.02);
                let p = de_gradas(mezcla(r0, r1, j as f32 / filas as f32), a(k));
                p.y(asiento(de_gradas(mezcla(r0 + 0.03, r1 - 0.05, j as f32 / filas as f32), r * a(k).signum())).unwrap_or(y - 0.04))
            };
            for k in 0..n {
                if arriba.frente(a(k).abs().max(a(k + 1).abs())) - g.frente(a(k).abs().max(a(k + 1).abs())) - HUELLA < 0.04 {
                    continue;
                }
                for j in 0..filas {
                    m.quad(q(k, j), q(k + 1, j), q(k + 1, j + 1), q(k, j + 1), verde);
                }
            }
        }
    }
    // Escalones chicos a un lado del centro, para subir de una grada a la otra.
    for (c, h) in escalones() {
        let (r, a) = en_gradas(c);
        m.en(M4::coloca(c.y(0.0), 0.0, 1.0), |m| {
            let (u, t) = (eje_gradas().gira(a), eje_gradas().gira(a).perp());
            let e = |x: f32, z: f32| u * z + t * x;
            let base: Vec<V2> = [e(-0.62, -0.19), e(0.62, -0.19), e(0.62, 0.19), e(-0.62, 0.19)].to_vec();
            let giro: f32 = (0..4).map(|i| base[i].cruz(base[(i + 1) % 4])).sum();
            let base: Vec<V2> = if giro > 0.0 { base.into_iter().rev().collect() } else { base };
            m.prisma(&base, h - 0.45, h, CONCRETO, CONCRETO.tono(1.1));
        });
        debug_assert!(r > 5.0);
    }
}

/// Escalones chicos delante de cada grada: centro y altura, a medio camino entre una huella y la siguiente.
pub fn escalones() -> [(V2, f32); 3] {
    const A: f32 = -0.30;
    std::array::from_fn(|i| {
        let abajo = if i == 0 { 0.0 } else { GRADAS[i - 1].h };
        (de_gradas(GRADAS[i].frente(A.abs()) - 0.19, A), (abajo + GRADAS[i].h) * 0.5)
    })
}

// ---------------------------------------------------------------- kioscos

/// Kiosco de ocho lados: postes negros delgados sobre dados de concreto y techo de lámina roja.
fn kiosco(m: &mut Malla) {
    let c = KIOSCO.y(0.0);
    let vert = |i: usize, r: f32| {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        KIOSCO + v2(a.cos(), a.sin()) * r
    };
    let base: Vec<V2> = (0..8).map(|i| vert(7 - i, 5.25)).collect();
    m.prisma(&base, -0.1, 0.09, CONCRETO, pinta(0xbdb8ac, 0.8, Mat::Concreto));
    let (y0, y1) = (2.78f32, 4.62f32);
    let punta = c + v3(0.0, y1, 0.0);
    let sombra = pinta(0x34373b, 0.7, Mat::Mate);
    for i in 0..8 {
        let p = vert(i, 4.6);
        m.caja_caras(p.y(0.0) - v3(0.17, 0.0, 0.17), p.y(0.40) + v3(0.17, 0.0, 0.17), CONCRETO.tono(1.05), 0b110111);
        m.caja_caras(p.y(0.40) - v3(0.075, 0.0, 0.075), p.y(y0) + v3(0.075, 0.0, 0.075), NEGRO, 0b110011);
        // Viga negra que une los postes.
        let q = vert((i + 1) % 8, 4.6);
        let d = (q - p).norm().perp() * 0.06;
        m.quad((p + d).y(y0 - 0.32), (q + d).y(y0 - 0.32), (q + d).y(y0 - 0.02), (p + d).y(y0 - 0.02), NEGRO);
        m.quad((q - d).y(y0 - 0.32), (p - d).y(y0 - 0.32), (p - d).y(y0 - 0.02), (q - d).y(y0 - 0.02), NEGRO);
        m.quad((q - d).y(y0 - 0.32), (q + d).y(y0 - 0.32), (p + d).y(y0 - 0.32), (p - d).y(y0 - 0.32), NEGRO);
        // Techo, su cara de abajo, la canaleta y el caballete de cada arista.
        let (p, q) = (vert(i, 5.55), vert(i + 1, 5.55));
        m.triangulo(q.y(y0), p.y(y0), punta, LAMINA);
        m.triangulo(p.y(y0 - 0.05), q.y(y0 - 0.05), punta - v3(0.0, 0.16, 0.0), sombra);
        m.quad(q.y(y0 - 0.14), p.y(y0 - 0.14), p.y(y0 + 0.02), q.y(y0 + 0.02), ORILLA_ROJA);
        m.tubo(&[p.y(y0 + 0.01), punta], &[0.055, 0.045], 5, CABALLETE, false);
    }
    m.esfera(c + v3(0.0, y0 - 0.25, 0.0), v3(0.13, 0.08, 0.13), 8, pinta(0xffdca8, 0.3, Mat::Luz).con_luz(255));
}

/// Alto del capitel, donde nacen los arcos, y medio grueso de la viga que va de columna a columna.
const CAPITEL: f32 = 2.46;
const VIGA: f32 = 0.17;

/// Columna blanca del kiosco grande: pedestal ancho con moldura, fuste, capitel y el trozo de viga que le cae encima.
fn columna(m: &mut Malla, x: f32, z: f32, alto: f32) {
    for (r, y0, y1) in [(0.25f32, 0.0f32, 1.05f32), (0.30, 1.05, 1.14), (0.18, 1.14, 2.26), (0.24, 2.26, 2.34), (0.21, 2.34, CAPITEL)] {
        m.caja_caras(v3(x - r, y0, z - r), v3(x + r, y1, z + r), BLANCO, if y0 == 0.0 { 0b110011 } else { 0b111111 });
    }
    m.caja_caras(v3(x - VIGA, CAPITEL, z - VIGA), v3(x + VIGA, alto, z + VIGA), BLANCO, 0b110011);
}

/// Viga con arco rebajado entre dos columnas. `a` y `b` son los ejes de las columnas; los arcos nacen sobre el capitel.
fn arco(m: &mut Malla, a: V2, b: V2, alto: f32) {
    let u = (b - a).norm();
    let n = u.perp() * VIGA;
    let (p, q) = (a + u * VIGA, b - u * VIGA);
    let k = 16;
    let y = |i: usize| {
        let t = 2.0 * i as f32 / k as f32 - 1.0;
        CAPITEL + 0.40 * (1.0 - t * t).max(0.0).powf(0.55)
    };
    let e = |i: usize| p.lerp(q, i as f32 / k as f32);
    for i in 0..k {
        let (c, d) = (e(i), e(i + 1));
        m.quad((c + n).y(y(i)), (d + n).y(y(i + 1)), (d + n).y(alto), (c + n).y(alto), BLANCO);
        m.quad((d - n).y(y(i + 1)), (c - n).y(y(i)), (c - n).y(alto), (d - n).y(alto), BLANCO);
        m.quad((c - n).y(y(i)), (c + n).y(y(i)), (d + n).y(y(i + 1)), (d - n).y(y(i + 1)), BLANCO.tono(0.96));
    }
}

/// Mostrador del lado este, entre dos columnas: base color vino, tapa clara, la parrilla y el lavamanos.
/// Es lo único que hay bajo el techo; el resto del piso queda libre.
fn mostrador(m: &mut Malla) {
    let vino = pinta(0x4f1f23, 0.55, Mat::Pintura);
    let tapa = pinta(0xd8d5cc, 0.35, Mat::Concreto);
    let hierro = pinta(0x232527, 0.6, Mat::Metal);
    let acero = pinta(0xc3c9cb, 0.22, Mat::Metal);
    let (x0, x1, z0, z1, y) = (5.92f32, 6.62f32, 0.28f32, 3.22f32, 1.00f32);
    m.caja_caras(v3(x0 + 0.06, 0.16, z0), v3(x1 - 0.05, y - 0.06, z1), vino, 0b110011);
    m.caja(v3(x0, y - 0.06, z0), v3(x1, y, z1), tapa);
    // Parrilla: cajón de hierro con brasas, varillas a lo ancho y respaldo.
    let (gx0, gx1, gz0, gz1) = (6.02f32, 6.52f32, 0.52f32, 1.62f32);
    for (p, q) in [
        (v3(gx0, y, gz0), v3(gx0 + 0.03, y + 0.20, gz1)),
        (v3(gx1 - 0.03, y, gz0), v3(gx1, y + 0.42, gz1)),
        (v3(gx0 + 0.03, y, gz0), v3(gx1 - 0.03, y + 0.20, gz0 + 0.03)),
        (v3(gx0 + 0.03, y, gz1 - 0.03), v3(gx1 - 0.03, y + 0.20, gz1)),
    ] {
        m.caja_caras(p, q, hierro, 0b110111);
    }
    m.quad(v3(gx0, y + 0.07, gz1), v3(gx1, y + 0.07, gz1), v3(gx1, y + 0.07, gz0), v3(gx0, y + 0.07, gz0), pinta(0x3a322c, 1.0, Mat::Tierra));
    let n = 16;
    for i in 0..n {
        let z = mezcla(gz0 + 0.06, gz1 - 0.06, i as f32 / (n - 1) as f32);
        m.caja(v3(gx0 + 0.02, y + 0.165, z - 0.009), v3(gx1 - 0.02, y + 0.183, z + 0.009), pinta(0x6d7174, 0.4, Mat::Metal));
    }
    // Lavamanos: pila de acero a ras de la tapa, con su llave.
    let (px0, px1, pz0, pz1) = (6.04f32, 6.46f32, 2.14f32, 2.72f32);
    for (p, q) in [
        (v3(px0 - 0.03, y, pz0 - 0.03), v3(px0, y + 0.018, pz1 + 0.03)),
        (v3(px1, y, pz0 - 0.03), v3(px1 + 0.03, y + 0.018, pz1 + 0.03)),
        (v3(px0, y, pz0 - 0.03), v3(px1, y + 0.018, pz0)),
        (v3(px0, y, pz1), v3(px1, y + 0.018, pz1 + 0.03)),
    ] {
        m.caja_caras(p, q, acero, 0b110111);
    }
    m.quad(v3(px0, y + 0.004, pz1), v3(px1, y + 0.004, pz1), v3(px1, y + 0.004, pz0), v3(px0, y + 0.004, pz0), pinta(0x6f7779, 0.25, Mat::Metal));
    m.cilindro(v3(6.24, y + 0.005, 2.43), v3(6.24, y + 0.012, 2.43), 0.03, 0.03, 10, hierro);
    let z = 2.43;
    m.tubo(&[v3(6.53, y, z), v3(6.53, y + 0.26, z), v3(6.49, y + 0.32, z), v3(6.40, y + 0.33, z), v3(6.33, y + 0.29, z)], &[0.016; 5], 8, acero, true);
    m.cilindro(v3(6.53, y + 0.10, z), v3(6.53, y + 0.10, z + 0.09), 0.012, 0.012, 6, acero);
}

/// El kiosco grande: tres arcos por lado y dos en cada punta, piso oscuro, techo de lámina roja y un mostrador en la
/// punta del este. El baño es otro edificio, al norte.
fn pabellon(m: &mut Malla) {
    m.en(M4::coloca(PABELLON.y(0.0), PABELLON_GIRO, 1.0), |m| {
        let (a, b) = (PABELLON_M.x, PABELLON_M.y);
        m.caja_caras(v3(-a, -0.1, -b), v3(a, 0.16, b), CONCRETO.tono(1.08), 0b110111);
        let (ai, bi) = (a - 0.55, b - 0.55);
        m.quad(v3(-ai, 0.17, bi), v3(ai, 0.17, bi), v3(ai, 0.17, -bi), v3(-ai, 0.17, -bi), pinta(0x53575b, 0.30, Mat::Piedra));
        let xs = [-6.6f32, -2.2, 2.2, 6.6];
        let (zn, zs) = (-3.5f32, 3.5f32);
        // La viga llega hasta el cielo del techo, para que no quede luz entre los dos.
        let alto = 3.16;
        m.en(M4::mueve(v3(0.0, 0.16, 0.0)), |m| {
            for x in xs {
                columna(m, x, zn, alto);
                columna(m, x, zs, alto);
            }
            columna(m, xs[0], 0.0, alto);
            columna(m, xs[3], 0.0, alto);
            for w in xs.windows(2) {
                arco(m, v2(w[0], zn), v2(w[1], zn), alto);
                arco(m, v2(w[0], zs), v2(w[1], zs), alto);
            }
            for x in [xs[0], xs[3]] {
                arco(m, v2(x, zn), v2(x, 0.0), alto);
                arco(m, v2(x, 0.0), v2(x, zs), alto);
            }
        });
        // Techo a cuatro aguas con cielo blanco, canaleta roja y caballetes claros.
        let (l, h, y) = (v2(-6.75, -3.65), v2(6.75, 3.65), 3.30f32);
        let alero = 0.95;
        let y1 = m.techo_4(l, h, y, 0.34, alero, LAMINA, BLANCO);
        let (x, z) = (h.x + alero, h.y + alero);
        for (p, q) in [
            (v3(-x - 0.05, y - 0.13, z), v3(x + 0.05, y + 0.02, z + 0.06)),
            (v3(-x - 0.05, y - 0.13, -z - 0.06), v3(x + 0.05, y + 0.02, -z)),
            (v3(x, y - 0.13, -z), v3(x + 0.06, y + 0.02, z)),
            (v3(-x - 0.06, y - 0.13, -z), v3(-x, y + 0.02, z)),
        ] {
            m.caja(p, q, ORILLA_ROJA);
        }
        let (c0, c1) = (v3(-x + z, y1 + 0.02, 0.0), v3(x - z, y1 + 0.02, 0.0));
        for (p, q) in [(c0, c1), (v3(-x, y, -z), c0), (v3(-x, y, z), c0), (v3(x, y, -z), c1), (v3(x, y, z), c1)] {
            m.tubo(&[p, q], &[0.055, 0.055], 5, CABALLETE, false);
        }
        for x in [-4.4f32, 0.0, 4.4] {
            m.esfera(v3(x, 3.02, 0.0), v3(0.13, 0.08, 0.13), 8, pinta(0xffdca8, 0.3, Mat::Luz).con_luz(255));
        }
        mostrador(m);
        bano(m);
        // Pilar blanco de los medidores, en la esquina del noroeste.
        m.caja_caras(v3(-5.75, 0.0, -5.05), v3(-5.25, 1.95, -4.75), BLANCO, 0b110111);
        for y in [1.15f32, 1.5] {
            m.caja(v3(-5.83, y, -5.0), v3(-5.75, y + 0.26, -4.8), pinta(0x9aa0a3, 0.5, Mat::Metal));
        }
        m.cilindro(v3(-5.5, 1.95, -4.9), v3(-5.5, 3.1, -4.9), 0.03, 0.03, 6, pinta(0xb5babb, 0.5, Mat::Metal));
    });
}

/// Baño: cuarto blanco de techo bajo, con la entrada metida del lado oeste y respiraderos hacia el kiosco.
fn bano(m: &mut Malla) {
    let (c, h) = BANO;
    let (x0, x1, z0, z1) = (c.x - h.x, c.x + h.x, c.y - h.y, c.y + h.y);
    let (hn, hs) = (2.62f32, 2.34f32);
    let y = |z: f32| hn + (z - z0) * (hs - hn) / (z1 - z0);
    let xm = x0 + 0.85;
    let (za, zb) = (z0 + 1.1, z0 + 3.0);
    let ao = [0.62, 0.62, 1.0, 1.0];
    // Norte, este y sur.
    m.quad_ao(v3(x1, 0.0, z0), v3(x0, 0.0, z0), v3(x0, hn, z0), v3(x1, hn, z0), BLANCO, ao);
    m.quad_ao(v3(x1, 0.0, z1), v3(x1, 0.0, z0), v3(x1, hn, z0), v3(x1, hs, z1), BLANCO, ao);
    m.quad_ao(v3(x0, 0.0, z1), v3(x1, 0.0, z1), v3(x1, hs, z1), v3(x0, hs, z1), BLANCO, ao);
    // Oeste: dos paños al frente y la entrada adentro.
    for (p, q, x) in [(z0, za, x0), (za, zb, xm), (zb, z1, x0)] {
        m.quad_ao(v3(x, 0.0, p), v3(x, 0.0, q), v3(x, y(q), q), v3(x, y(p), p), BLANCO, ao);
    }
    m.quad_ao(v3(x0, 0.0, za), v3(xm, 0.0, za), v3(xm, y(za), za), v3(x0, y(za), za), BLANCO, ao);
    m.quad_ao(v3(xm, 0.0, zb), v3(x0, 0.0, zb), v3(x0, y(zb), zb), v3(xm, y(zb), zb), BLANCO, ao);
    m.quad(
        v3(xm - 0.03, 0.03, za + 0.08),
        v3(xm - 0.03, 0.03, za + 1.0),
        v3(xm - 0.03, 2.02, za + 1.0),
        v3(xm - 0.03, 2.02, za + 0.08),
        pinta(0x1b1d20, 0.4, Mat::Metal),
    );
    for i in 0..3 {
        let x = c.x - 1.2 + i as f32 * 1.35;
        m.caja_caras(v3(x - 0.14, 1.88, z1), v3(x + 0.14, 2.12, z1 + 0.03), pinta(0x2a2d30, 0.6, Mat::Mate), 0b011111);
    }
    let e = 0.28;
    let g = 0.10;
    let (l, r, n, s) = (x0 - e, x1 + e, z0 - e, z1 + e);
    m.quad(v3(l, y(s) + g, s), v3(r, y(s) + g, s), v3(r, y(n) + g, n), v3(l, y(n) + g, n), LAMINA);
    m.quad(v3(l, y(n), n), v3(r, y(n), n), v3(r, y(s), s), v3(l, y(s), s), BLANCO);
    for (p, q) in [((l, s), (r, s)), ((r, s), (r, n)), ((r, n), (l, n)), ((l, n), (l, s))] {
        m.quad(v3(p.0, y(p.1), p.1), v3(q.0, y(q.1), q.1), v3(q.0, y(q.1) + g, q.1), v3(p.0, y(p.1) + g, p.1), BLANCO);
    }
}

/// Glorieta de madera con techo negro de dos pisos y cortinas recogidas.
fn glorieta(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        let madera = pinta(0x6e4526, 0.7, Mat::Madera);
        let negro = pinta(0x2e3135, 0.5, Mat::Lamina);
        let r = 1.55;
        m.caja_caras(v3(-r - 0.2, -0.05, -r - 0.2), v3(r + 0.2, 0.06, r + 0.2), CONCRETO, 0b110111);
        for (x, z) in [(-r, -r), (r, -r), (r, r), (-r, r)] {
            m.caja_caras(v3(x - 0.14, 0.05, z - 0.14), v3(x + 0.14, 0.24, z + 0.14), CONCRETO.tono(1.1), 0b110111);
            m.caja_caras(v3(x - 0.08, 0.24, z - 0.08), v3(x + 0.08, 2.35, z + 0.08), madera, 0b110011);
            m.torno(v3(x * 0.90, 0.28, z * 0.90), &[(0.13, 0.0), (0.12, 0.62), (0.055, 0.80), (0.13, 1.0), (0.20, 1.95)], 9, pinta(0xbfb5a2, 0.95, Mat::Mate));
        }
        let anillo = |m: &mut Malla, r0: f32, y0: f32, r1: f32, y1: f32, k: Pinta| {
            let e = |r: f32, y: f32| [v3(-r, y, r), v3(r, y, r), v3(r, y, -r), v3(-r, y, -r)];
            let (a, b) = (e(r0, y0), e(r1, y1));
            for i in 0..4 {
                let j = (i + 1) % 4;
                m.quad(a[i], a[j], b[j], b[i], k);
                m.quad(a[j] - v3(0.0, 0.04, 0.0), a[i] - v3(0.0, 0.04, 0.0), b[i] - v3(0.0, 0.04, 0.0), b[j] - v3(0.0, 0.04, 0.0), k.tono(0.8));
            }
        };
        anillo(m, r + 0.10, 2.22, r + 0.10, 2.40, madera);
        anillo(m, r + 0.42, 2.38, 0.55, 2.98, negro);
        anillo(m, 0.78, 3.06, 0.02, 3.36, negro);
    });
}

// ---------------------------------------------------------------- juegos

/// Techo de sombrilla de los juegos: seis paños, orilla de otro color y una punta encima.
fn sombrilla(m: &mut Malla, c: V3, r: f32, h: f32, k: Pinta, orilla: Pinta, punta: Pinta) {
    let p = |i: usize, r: f32, y: f32| {
        let a = i as f32 / 6.0 * TAU + 0.3;
        c + v3(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..6 {
        let j = i + 1;
        m.quad(p(j, r, 0.0), p(i, r, 0.0), p(i, r * 0.25, h), p(j, r * 0.25, h), if i % 2 == 0 { k } else { k.tono(0.93) });
        m.quad(p(i, r, -0.03), p(j, r, -0.03), p(j, r * 0.25, h - 0.05), p(i, r * 0.25, h - 0.05), k.tono(0.6));
        m.quad(p(j, r, -0.10), p(i, r, -0.10), p(i, r, 0.01), p(j, r, 0.01), orilla);
        m.triangulo(p(j, r * 0.34, h - 0.03), p(i, r * 0.34, h - 0.03), c + v3(0.0, h + r * 0.34, 0.0), punta);
    }
}

/// Torre de juegos: cuatro postes, plataforma a `h` metros y barandas en los lados que pida `lados` (+x, −x, +z, −z).
#[allow(clippy::too_many_arguments)]
fn torre(m: &mut Malla, x: f32, z: f32, h: f32, postes: Pinta, panel: Pinta, techo: [Pinta; 3], lados: u8) {
    let r = 0.68;
    for (dx, dz) in [(-r, -r), (r, -r), (r, r), (-r, r)] {
        m.cilindro(v3(x + dx, 0.0, z + dz), v3(x + dx, h + 1.95, z + dz), 0.055, 0.055, 7, postes);
    }
    m.caja(v3(x - r - 0.08, h - 0.07, z - r - 0.08), v3(x + r + 0.08, h, z + r + 0.08), pinta(0xb9bcbc, 0.6, Mat::Metal));
    for (bit, a, b) in [
        (1u8, v3(r, 0.12, -r), v3(r + 0.03, 0.78, r)),
        (2, v3(-r - 0.03, 0.12, -r), v3(-r, 0.78, r)),
        (4, v3(-r, 0.12, r), v3(r, 0.78, r + 0.03)),
        (8, v3(-r, 0.12, -r - 0.03), v3(r, 0.78, -r)),
    ] {
        if lados & bit > 0 {
            let o = v3(x, h, z);
            // Baranda de barrotes.
            let (a, b) = (a + o, b + o);
            m.caja(v3(a.x, b.y - 0.05, a.z), v3(b.x, b.y, b.z), panel);
            m.caja(v3(a.x, a.y, a.z), v3(b.x, a.y + 0.05, b.z), panel);
            let largo = if bit < 4 { b.z - a.z } else { b.x - a.x };
            for i in 0..=8 {
                let t = largo * i as f32 / 8.0;
                let q = if bit < 4 { v3((a.x + b.x) * 0.5, a.y, a.z + t) } else { v3(a.x + t, a.y, (a.z + b.z) * 0.5) };
                m.caja_caras(q - v3(0.016, 0.0, 0.016), v3(q.x + 0.016, b.y, q.z + 0.016), panel, 0b110011);
            }
        }
    }
    sombrilla(m, v3(x, h + 1.92, z), 1.12, 0.55, techo[0], techo[1], techo[2]);
}

/// Resbaladero de canal. `onda` le da los dos saltos de los resbaladeros largos.
fn resbaladero(m: &mut Malla, o: V3, d: V3, h: f32, largo: f32, onda: f32, k: Pinta) {
    let l = d.cross(V3::ARRIBA);
    let n = 14;
    let p = |i: usize| {
        let t = i as f32 / n as f32;
        let baja = 1.0 - mezcla(t, suave(0.0, 1.0, t), 0.55);
        o + d * (largo * t) + v3(0.0, h * baja + 0.14 * (1.0 - t) + 0.10 + onda * (t * TAU * 1.5).sin() * (1.0 - t) * 0.6, 0.0)
    };
    for i in 0..n {
        let (a, b) = (p(i), p(i + 1));
        let w = l * 0.27;
        m.quad(a - w, a + w, b + w, b - w, k);
        m.quad(a + w, a - w, b - w, b + w, k.tono(0.7));
        for s in [-1.0f32, 1.0] {
            let (a, b) = (a + w * s, b + w * s);
            let u = v3(0.0, 0.17, 0.0);
            m.quad(a, b, b + u, a + u, k);
            m.quad(b, a, a + u, b + u, k);
        }
    }
}

/// Resbaladero de caracol.
fn caracol(m: &mut Malla, c: V3, h: f32, k: Pinta) {
    let n = 22;
    let p = |i: usize, r: f32| {
        let t = i as f32 / n as f32;
        let a = PI - t * TAU * 1.05;
        c + v3(a.cos() * r, h * (1.0 - t) + 0.16, a.sin() * r)
    };
    for i in 0..n {
        let (a, b, d, e) = (p(i, 0.32), p(i, 0.92), p(i + 1, 0.92), p(i + 1, 0.32));
        m.quad(a, b, d, e, k);
        m.quad(b, a, e, d, k.tono(0.7));
        let u = v3(0.0, 0.26, 0.0);
        m.quad(b, d, d + u, b + u, k);
        m.quad(d, b, b + u, d + u, k.tono(0.9));
    }
    m.cilindro(c, c + v3(0.0, h + 0.6, 0.0), 0.06, 0.06, 7, k.tono(0.8));
}

fn tunel(m: &mut Malla, a: V3, b: V3, k: Pinta) {
    let p: Vec<V3> = (0..=5).map(|i| a.lerp(b, i as f32 / 5.0)).collect();
    m.tubo(&p, &[0.43; 6], 14, k, false);
}

fn escalera(m: &mut Malla, o: V3, d: V3, h: f32, k: Pinta) {
    let l = d.cross(V3::ARRIBA) * 0.36;
    let n = 5;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32;
        let c = o + d * ((1.0 - t) * h * 0.85) + v3(0.0, h * t, 0.0);
        let (a, b) = (c - l - d * 0.11, c + l + d * 0.11);
        m.caja(a.min(b) - v3(0.0, 0.03, 0.0), a.max(b) + v3(0.0, 0.03, 0.0), pinta(0xc9cbc8, 0.6, Mat::Metal));
    }
    for s in [-1.0f32, 1.0] {
        m.cilindro(o + d * (h * 0.85) + l * s, o + l * s + v3(0.0, h, 0.0), 0.03, 0.03, 5, k);
    }
}

/// Los juegos del centro del sendero redondo: cuatro torres, túnel, resbaladeros y caracol.
fn juegos(m: &mut Malla) {
    m.en(M4::coloca((CIRCULO + v2(-1.2, -2.6)).y(0.0), 0.06, 1.0), |m| {
        torre(m, -3.5, 0.3, 1.15, VERDE, AMARILLO, [TERRACOTA, AMARILLO, VERDE], 0b1000);
        torre(m, -1.5, -1.9, 1.15, AZUL, ROJO, [AMARILLO, AMARILLO, CELESTE], 0b1011);
        torre(m, 0.7, 0.2, 1.15, AMARILLO, AMARILLO, [VERDE, ROJO, AMARILLO], 0b1000);
        torre(m, 3.2, -0.4, 1.45, ROJO, AMARILLO, [CELESTE, AZUL, ROJO], 0b1100);
        tunel(m, v3(-2.85, 1.66, 0.3), v3(0.05, 1.66, 0.2), AZUL);
        m.caja(v3(-2.9, 1.08, -1.9), v3(-1.9, 1.15, -0.4), pinta(0xb9bcbc, 0.6, Mat::Metal));
        m.caja(v3(1.35, 1.10, -0.5), v3(2.55, 1.30, 0.4), pinta(0xb9bcbc, 0.6, Mat::Metal));
        resbaladero(m, v3(-4.2, 0.0, 0.3), v3(-1.0, 0.0, 0.12).norm(), 1.15, 2.1, 0.0, CELESTE);
        resbaladero(m, v3(-3.3, 0.0, 1.0), v3(0.35, 0.0, 1.0).norm(), 1.15, 2.7, 0.10, AMARILLO);
        escalera(m, v3(2.5, 0.0, 0.5), v3(-0.35, 0.0, 1.0).norm(), 1.42, ROJO);
        caracol(m, v3(4.85, 0.0, -0.4), 1.45, ROJO);
    });
}

/// Juego de dos torres del parque del norte.
fn juego_doble(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(p.y(0.0), giro, 1.0), |m| {
        torre(m, -2.1, 0.0, 1.25, AZUL, AZUL, [VERDE, AMARILLO, VERDE], 0b1010);
        torre(m, 2.0, 0.0, 1.25, VERDE, VERDE, [AMARILLO, AMARILLO, VERDE], 0b1000);
        tunel(m, v3(-1.42, 1.76, 0.0), v3(1.32, 1.76, 0.0), AZUL);
        resbaladero(m, v3(2.7, 0.0, 0.0), v3(1.0, 0.0, 0.0), 1.25, 2.3, 0.0, VERDE);
        resbaladero(m, v3(-2.1, 0.0, 0.7), v3(0.0, 0.0, 1.0), 1.25, 2.6, 0.09, AMARILLO);
        escalera(m, v3(2.0, 0.0, 0.72), v3(0.0, 0.0, 1.0), 1.22, VERDE);
    });
}

/// Torre sola con uno o varios resbaladeros: (rumbo, color).
fn torrecita(m: &mut Malla, p: V2, giro: f32, h: f32, postes: Pinta, techo: [Pinta; 3], baja: &[(f32, Pinta)]) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        torre(m, 0.0, 0.0, h, postes, postes, techo, 0b1000);
        for (g, k) in baja {
            let d = v3(g.cos(), 0.0, g.sin());
            resbaladero(m, d * 0.7, d, h, h * 1.85, 0.05, *k);
        }
    });
}

/// Grueso de las cadenas de un columpio, y cuánto sale el asiento hacia cada lado al mecerse.
const CADENA: f32 = 0.014;
#[cfg(test)]
const VUELO: f32 = 1.5;

/// Columpio de dos asientos: en cada punta un arco de tubo doblado, unidos por la barra.
fn columpio(o: &mut Piezas, p: V2, giro: f32, arcos: Pinta, barra: Pinta) {
    o.en(M4::coloca(suelo(p), giro, 1.0), |o| {
        let (w, h) = (1.45f32, 2.28f32);
        for x in [-w, w] {
            let c = [v3(x, 0.0, -0.66), v3(x, 1.55, -0.66), v3(x, h, -0.27), v3(x, h, 0.27), v3(x, 1.55, 0.66), v3(x, 0.0, 0.66)];
            for q in c.windows(2) {
                o.m.cilindro(q[0], q[1], 0.05, 0.05, 7, arcos);
            }
        }
        o.m.cilindro(v3(-w, h, 0.0), v3(w, h, 0.0), 0.055, 0.055, 7, barra);
        for x in [-0.62f32, 0.62] {
            for dx in [-0.21f32, 0.21] {
                o.hilo(v3(x + dx, h, 0.0), v3(x + dx, 0.56, 0.0), CADENA, 0.55);
            }
            o.m.caja(v3(x - 0.25, 0.52, -0.11), v3(x + 0.25, 0.57, 0.11), NEGRO);
        }
    });
}

fn subibaja(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0) * M4::gira(v3(0.0, 0.0, 1.0), 0.13), |m| {
        m.caja(v3(-1.7, 0.50, -0.06), v3(1.7, 0.58, 0.06), AMARILLO);
        for s in [-1.0f32, 1.0] {
            m.caja(v3(s * 1.62 - 0.2, 0.58, -0.13), v3(s * 1.62 + 0.2, 0.62, 0.13), ROJO);
            m.cilindro(v3(s * 1.3, 0.58, -0.16), v3(s * 1.3, 0.84, -0.16), 0.02, 0.02, 5, NEGRO);
            m.cilindro(v3(s * 1.3, 0.58, 0.16), v3(s * 1.3, 0.84, 0.16), 0.02, 0.02, 5, NEGRO);
        }
    });
    for s in [-1.0f32, 1.0] {
        let q = suelo(p) + v3(0.0, 0.0, 0.28 * s).gira_y(giro);
        m.cilindro(q, suelo(p) + v3(0.0, 0.52, 0.0), 0.04, 0.04, 6, AZUL);
    }
}

// ---------------------------------------------------------------- bancas y demás

/// Banca verde con respaldo, sobre patas de concreto oscuro.
fn banca(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        let tabla = pinta(0x1f5a44, 0.5, Mat::Madera);
        for i in 0..3 {
            let z = -0.18 + i as f32 * 0.16;
            m.caja(v3(-0.78, 0.43, z), v3(0.78, 0.47, z + 0.13), tabla);
        }
        for i in 0..3 {
            let y = 0.55 + i as f32 * 0.14;
            m.caja(v3(-0.78, y, -0.28 - i as f32 * 0.028), v3(0.78, y + 0.11, -0.24 - i as f32 * 0.028), tabla);
        }
        for x in [-0.74f32, 0.74] {
            m.caja_caras(v3(x - 0.06, 0.0, -0.30), v3(x + 0.06, 0.43, -0.16), NEGRO, 0b110011);
            m.caja_caras(v3(x - 0.06, 0.0, 0.16), v3(x + 0.06, 0.58, 0.29), NEGRO, 0b110111);
            m.caja(v3(x - 0.05, 0.58, -0.28), v3(x + 0.05, 0.63, 0.30), tabla);
            m.caja_caras(v3(x - 0.04, 0.43, -0.34), v3(x + 0.04, 0.96, -0.28), NEGRO, 0b110111);
        }
    });
}

/// Banqueta negra sin respaldo.
fn banqueta(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        let k = pinta(0x26282b, 0.6, Mat::Madera);
        m.caja(v3(-0.80, 0.40, -0.20), v3(0.80, 0.47, -0.02), k);
        m.caja(v3(-0.80, 0.40, 0.02), v3(0.80, 0.47, 0.20), k);
        for x in [-0.66f32, 0.66] {
            m.caja_caras(v3(x - 0.06, 0.0, -0.17), v3(x + 0.06, 0.40, 0.17), k, 0b110011);
        }
    });
}

/// Basurero de malla negra sobre un poste.
fn basurero(m: &mut Malla, p: V2) {
    let c = suelo(p);
    m.cilindro(c, c + v3(0.0, 0.78, 0.0), 0.03, 0.03, 6, NEGRO);
    m.torno(c, &[(0.0, 0.76), (0.24, 0.76), (0.27, 1.36)], 12, pinta(0x1b1d1f, 0.8, Mat::Mate));
    m.torno(c, &[(0.25, 1.36), (0.22, 0.80), (0.0, 0.80)], 12, pinta(0x141517, 0.9, Mat::Mate));
    m.torno(c, &[(0.285, 1.33), (0.285, 1.38), (0.25, 1.38)], 12, NEGRO);
}

/// Poste blanco con brazo, para colgar la piñata.
fn pinatero(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        m.cilindro(v3(0.0, -0.05, 0.0), v3(0.0, 3.5, 0.0), 0.05, 0.05, 8, BLANCO);
        m.cilindro(v3(-0.05, 3.45, 0.0), v3(1.25, 3.40, 0.0), 0.04, 0.04, 7, BLANCO);
        m.cilindro(v3(0.0, 2.95, 0.0), v3(0.55, 3.42, 0.0), 0.03, 0.03, 6, BLANCO);
    });
}

/// Las dos porterías de la cancha: dónde están y hacia dónde miran.
pub const PORTERIAS: [(V2, V2); 2] = [(v2(212.6, -46.0), v2(0.339, -0.941)), (v2(232.4, -100.6), v2(-0.339, 0.941))];

/// Los tubos de una portería en su propio marco, con z hacia la cancha: puntas y radio.
pub fn tubos_de_porteria() -> [(V3, V3, f32); 8] {
    let p = |x: f32, y: f32, z: f32| v3(x, y, z);
    [
        (p(-1.5, 0.0, 0.0), p(-1.5, 2.0, 0.0), 0.05),
        (p(1.5, 0.0, 0.0), p(1.5, 2.0, 0.0), 0.05),
        (p(-1.5, 2.0, 0.0), p(1.5, 2.0, 0.0), 0.05),
        (p(-1.5, 0.05, -0.9), p(-1.5, 2.0, 0.0), 0.03),
        (p(1.5, 0.05, -0.9), p(1.5, 2.0, 0.0), 0.03),
        (p(-1.5, 0.05, -0.9), p(-1.5, 0.05, 0.0), 0.03),
        (p(1.5, 0.05, -0.9), p(1.5, 0.05, 0.0), 0.03),
        (p(-1.5, 0.05, -0.9), p(1.5, 0.05, -0.9), 0.03),
    ]
}

fn porteria(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        for (a, b, r) in tubos_de_porteria() {
            m.cilindro(a, b, r, r, if r > 0.04 { 8 } else { 6 }, BLANCO);
        }
    });
}

/// "Estacionamiento de visitas": tablero claro sobre un poste negro. Mira hacia `giro`.
fn visitas(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        m.caja_caras(v3(-0.035, 0.0, -0.035), v3(0.035, 1.6, 0.035), NEGRO, 0b110011);
        let (w, h) = (0.62f32, 0.62f32);
        letrero(m, v3(-w, 1.42, 0.052), 2.0 * w, h, letreros::VISITAS, pinta(0xe9ece2, 0.6, Mat::Letrero));
        m.caja_caras(v3(-w, 1.42, 0.02), v3(w, 1.42 + h, 0.05), pinta(0xd9dcd3, 0.6, Mat::Mate), 0b101111);
    });
}

/// Aro de concreto para un árbol.
fn jardinera(m: &mut Malla, c: V2, r: f32, k: Pinta, alto: f32) {
    let n = 40;
    let p = |i: usize, r: f32| {
        let a = i as f32 / n as f32 * TAU;
        c + v2(a.cos(), a.sin()) * r
    };
    let y0 = altura(c) - 0.1;
    let y = altura(c) + alto;
    for i in 0..n {
        let (a, b, d, e) = (p(i, r), p(i + 1, r), p(i + 1, r + 0.22), p(i, r + 0.22));
        m.quad(a.y(y), e.y(y), d.y(y), b.y(y), k);
        m.quad(d.y(y0), e.y(y0), e.y(y), d.y(y), k);
        m.quad(a.y(y0), b.y(y0), b.y(y), a.y(y), k);
    }
}

/// Redondel del árbol grande del este: jardinera redonda con bordillo amarillo, en medio de la calle.
fn redondel(m: &mut Malla) {
    let (c, r) = REDONDEL;
    let amarillo = pinta(0xe0aa22, 0.6, Mat::Pintura);
    jardinera(m, c, r, amarillo, 0.20);
    let n = 28;
    let disco: Vec<V2> = (0..n)
        .map(|i| {
            let a = -(i as f32) / n as f32 * TAU;
            c + v2(a.cos(), a.sin()) * (r + 0.01)
        })
        .collect();
    m.prisma(&disco, 0.0, 0.16, pinta(0x6d5a43, 1.0, Mat::Tierra), pinta(0x6d5a43, 1.0, Mat::Tierra));
}

// ---------------------------------------------------------------- detalles de la calle

/// Cable que sostiene un poste desde el suelo, con su funda amarilla.
fn retenida(o: &mut Piezas, p: V2, hacia: V2) {
    let b = p + hacia.norm() * 1.3;
    let (a, b) = (p.y(6.9), b.y(altura(b)));
    o.hilo(a, b, 0.015, 0.45);
    let f = |t: f32| a.lerp(b, t);
    o.m.cilindro(f(0.64), f(0.985), 0.036, 0.036, 8, pinta(0xe7b21e, 0.5, Mat::Mate));
    o.m.cilindro(f(0.47), f(0.50), 0.055, 0.055, 7, pinta(0x3a2a26, 0.3, Mat::Metal));
}

/// Tapa pintada de azul en la acera, junto a un poste.
fn tapa_azul(m: &mut Malla, p: V2, hacia: V2) {
    // `hacia` mira a la calzada.
    let (u, c) = (hacia.perp(), p - hacia * 0.95);
    let y = altura(c) + 0.03;
    let (a, b) = (u * 0.52, hacia * 0.36);
    m.quad((c - a + b).y(y), (c + a + b).y(y), (c + a - b).y(y), (c - a - b).y(y), pinta(0x4a86c5, 0.8, Mat::Pintura));
}

/// Parrilla de hierro del drenaje, a ras de la calle. `u` va a lo largo de la cuneta.
fn rejilla(m: &mut Malla, c: V2, u: V2) {
    m.en(M4::coloca(c.y(0.0), (-u.y).atan2(u.x), 1.0), |m| {
        let (a, b) = (0.56f32, 0.46f32);
        m.quad(v3(-a, 0.006, b), v3(a, 0.006, b), v3(a, 0.006, -b), v3(-a, 0.006, -b), pinta(0x0b0b0c, 1.0, Mat::Mate));
        let hierro = pinta(0x4a4b4c, 0.6, Mat::Metal);
        for i in 0..=6 {
            let x = mezcla(-a, a, i as f32 / 6.0);
            m.caja_caras(v3(x - 0.028, 0.0, -b), v3(x + 0.028, 0.016, b), hierro, 0b110111);
        }
        for i in 0..=4 {
            let z = mezcla(-b, b, i as f32 / 4.0);
            m.caja_caras(v3(-a, 0.0, z - 0.028), v3(a, 0.014, z + 0.028), hierro, 0b110111);
        }
    });
}

/// El poste más cercano a un punto.
fn poste_en(p: V2) -> Poste {
    postes().into_iter().min_by(|a, b| (a.p - p).len().total_cmp(&(b.p - p).len())).unwrap()
}

/// Dónde se apoya el puntal del poste de la esquina sur.
const PUNTAL: V2 = v2(20.4, 123.2);

/// Lo que se ve junto a los postes en los remates de línea y en los parques: cables de apoyo, tapas, drenajes y hojas.
fn detalles(o: &mut Piezas) {
    let (n, w) = (CALLES[4].u(), CALLES[3].u());
    // Final de la calle norte, final de la calle oeste y el parque del norte.
    for (p, hacia) in [(CALLES[4].b, n), (SALIDA.1, w), (v2(-94.1, -203.0), n.perp() * -0.5 - n)] {
        let q = poste_en(p);
        retenida(o, q.p, hacia);
        tapa_azul(&mut o.m, q.p, q.hacia);
    }
    let q = poste_en(v2(-94.1, -203.0));
    for d in [4.4f32, 5.8] {
        let c = q.p - n * d;
        rejilla(&mut o.m, c + q.hacia * (dist_calle(c) + 0.62), n);
    }
    // Puntal de tubo en el poste de la esquina sur.
    let q = poste_en(v2(12.9, 127.4));
    o.m.cilindro(q.p.y(7.9), PUNTAL.y(-0.1), 0.055, 0.055, 8, pinta(0x9aa0a2, 0.5, Mat::Metal));
    let tropiezos = obstaculos();
    for (i, (c, r, k)) in [(ANILLO.0, 17.0f32, 210usize), (REDONDEL.0, 13.0, 90), (ARBOL, 17.0, 130)].into_iter().enumerate() {
        hojarasca(&mut o.m, c, r, k, 40 + i as u64, |p| {
            let trepa = asiento(p);
            let adentro = (p - REDONDEL.0).len() < REDONDEL.1 + 0.3;
            let estorba = tropiezos.iter().any(|(c, r)| (*c - p).len() < r + 0.1) || (p - c).len() < 2.2;
            (!adentro && !estorba).then(|| trepa.unwrap_or_else(|| altura(p)))
        });
    }
}

// ---------------------------------------------------------------- cada parque

/// Las áreas comunes, una por una. Van separadas para no dibujar las que quedan fuera de la vista.
pub fn areas() -> Vec<Piezas> {
    let mira = |d: V2| d.x.atan2(d.y);
    let mut v = Vec::new();

    // Parque principal: el árbol, las gradas y la plaza.
    let mut o = Piezas::new();
    gradas(&mut o.m);
    basurero(&mut o.m, v2(194.2, -20.4));
    basurero(&mut o.m, v2(219.0, -33.0));
    v.push(o);

    // Kiosco de ocho lados con su juego chico y columpios.
    let mut o = Piezas::new();
    kiosco(&mut o.m);
    torrecita(&mut o.m, KIOSCO + v2(5.2, 7.2), 0.5, 0.85, TERRACOTA, [VERDE, AMARILLO, AMARILLO], &[(0.9, AMARILLO), (2.6, AZUL), (-0.5, ROJO)]);
    columpio(&mut o, v2(168.4, -33.6), 0.35, VERDE, VERDE);
    columpio(&mut o, v2(145.4, -41.6), 1.2, ROJO, AMARILLO);
    subibaja(&mut o.m, v2(147.6, -37.6), 0.5);
    banca(&mut o.m, v2(147.2, -56.0), mira(v2(0.25, 1.0)));
    banca(&mut o.m, v2(163.0, -52.6), mira(v2(-0.3, -1.0)));
    basurero(&mut o.m, v2(141.2, -49.4));
    v.push(o);

    // Kiosco grande, baño y piñatero.
    let mut o = Piezas::new();
    pabellon(&mut o.m);
    pinatero(&mut o.m, v2(175.4, -112.6), 0.4);
    basurero(&mut o.m, v2(166.0, -106.4));
    banca(&mut o.m, v2(166.6, -97.6), mira(v2(-0.8, -0.6)));
    banca(&mut o.m, v2(173.4, -97.4), mira(v2(-0.5, 0.85)));
    // Los dos letreros del parqueo, junto a la cadena del fondo.
    for t in [10.7, 15.6] {
        visitas(&mut o.m, del_parqueo(19.0, t), mira(-CALLES[4].u()));
    }
    v.push(o);

    // Juegos, columpios y bancas del sendero redondo.
    let mut o = Piezas::new();
    juegos(&mut o.m);
    columpio(&mut o, v2(180.4, -82.0), 0.5, AZUL, AZUL);
    columpio(&mut o, v2(196.6, -79.6), 1.0, ROJO, AMARILLO);
    columpio(&mut o, v2(181.6, -53.0), 0.2, AMARILLO, TERRACOTA);
    for (p, d) in [(v2(168.2, -84.6), v2(1.0, 0.5)), (v2(178.6, -93.0), v2(0.35, 1.0)), (v2(186.4, -93.4), v2(0.0, 1.0)), (v2(170.4, -66.0), v2(1.0, -0.3))] {
        banca(&mut o.m, p, mira(d));
    }
    // Hilera de banquetas entre el sendero y la cancha.
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let p = v2(205.0, -44.0).lerp(v2(219.6, -84.6), t);
        banqueta(&mut o.m, p, mira(v2(0.94, 0.34)));
    }
    basurero(&mut o.m, v2(201.4, -57.8));
    v.push(o);

    // Cancha de césped y la jardinera redonda de la esquina.
    let mut o = Piezas::new();
    for (p, d) in PORTERIAS {
        porteria(&mut o.m, p, mira(d));
    }
    jardinera(&mut o.m, JARDINERA, 4.6, CONCRETO.tono(1.12), 0.42);
    v.push(o);

    // Parque del árbol redondo, de calle a calle.
    let mut o = Piezas::new();
    let s = &SOLAR_ARBOL;
    columpio(&mut o, s.p(-5.4, 8.6), s.giro(0.2, 1.0), ROJO, AZUL);
    columpio(&mut o, s.p(5.6, -7.4), s.giro(0.1, 1.0), AZUL, AZUL);
    for (x, y, dx, dy) in [(-6.3, 1.6, 1.0, 0.0), (-3.0, 4.2, 0.0, -1.0), (-2.7, -3.2, 0.0, 1.0), (0.3, 1.8, -1.0, 0.1)] {
        banqueta(&mut o.m, s.p(x, y), s.giro(dx, dy));
    }
    pinatero(&mut o.m, s.p(-7.2, -6.2), s.giro(0.3, 1.0));
    visitas(&mut o.m, s.p(-4.6, 15.2), s.giro(0.0, 1.0));
    visitas(&mut o.m, s.p(4.6, -13.7), s.giro(0.0, -1.0));
    basurero(&mut o.m, s.p(7.6, 11.6));
    v.push(o);

    // Parque de las dos torres.
    let mut o = Piezas::new();
    let s = &SOLAR_TORRES;
    juego_doble(&mut o.m, s.p(-3.6, -0.6), s.giro(0.0, 1.0));
    columpio(&mut o, s.p(7.0, -4.6), s.giro(0.1, 1.0), VERDE, AMARILLO);
    columpio(&mut o, s.p(-6.6, -8.6), s.giro(0.2, 1.0), ROJO, AZUL);
    banqueta(&mut o.m, s.p(-6.6, 6.2), s.giro(0.1, -1.0));
    banqueta(&mut o.m, s.p(0.6, 6.0), s.giro(-0.1, -1.0));
    banqueta(&mut o.m, s.p(-1.4, -5.4), s.giro(0.0, 1.0));
    visitas(&mut o.m, s.p(-4.4, 13.9), s.giro(0.0, 1.0));
    visitas(&mut o.m, s.p(4.4, -14.5), s.giro(0.0, -1.0));
    basurero(&mut o.m, s.p(7.4, 9.6));
    v.push(o);

    // Esquina sur: bancas alrededor del árbol con anillo.
    let mut o = Piezas::new();
    let (c, r) = ANILLO;
    for g in [0.35f32, 1.35, 2.5, 4.9] {
        let d = v2(g.cos(), g.sin());
        banqueta(&mut o.m, c + d * (r - 1.5), mira(-d));
    }
    columpio(&mut o, v2(17.9, 118.6), 0.35, AMARILLO, TERRACOTA);
    columpio(&mut o, v2(16.9, 105.6), 1.1, AZUL, VERDE);
    banqueta(&mut o.m, v2(25.0, 125.4), mira(v2(-1.0, 0.3)));
    v.push(o);

    // Esquina del medio.
    let mut o = Piezas::new();
    // Paralelo al murito, con espacio para mecerse.
    columpio(&mut o, v2(19.6, 19.7), -0.6, AZUL, AZUL);
    columpio(&mut o, v2(20.2, 24.4), 0.5, ROJO, AZUL);
    for (p, d) in [(v2(11.0, 24.0), v2(1.0, 0.2)), (v2(10.9, 18.2), v2(1.0, 0.1)), (v2(16.8, 18.0), v2(-1.0, 0.1)), (v2(16.9, 28.6), v2(-0.6, 1.0))] {
        banqueta(&mut o.m, p, mira(d));
    }
    v.push(o);

    // Franja oeste: árbol, glorieta, columpios y tobogán.
    let mut o = Piezas::new();
    glorieta(&mut o.m, v2(-166.4, -18.4), 0.11);
    torrecita(&mut o.m, v2(-159.6, -48.6), 0.11, 1.15, AZUL, [AMARILLO, AMARILLO, ROJO], &[(0.2, pinta(0xe2702a, 0.4, Mat::Metal))]);
    columpio(&mut o, v2(-162.6, -40.6), 1.65, ROJO, ROJO);
    columpio(&mut o, v2(-153.4, -43.0), 0.15, AMARILLO, AMARILLO);
    subibaja(&mut o.m, v2(-154.6, -50.6), 0.9);
    banca(&mut o.m, v2(-166.6, -29.2), mira(v2(1.0, 0.1)));
    banca(&mut o.m, v2(-167.6, -9.6), mira(v2(1.0, -0.1)));
    banqueta(&mut o.m, v2(-160.0, 0.6), mira(v2(-1.0, -0.6)));
    visitas(&mut o.m, v2(-155.4, -15.6), mira(v2(1.0, 0.11)));
    v.push(o);

    // Franja norte.
    let mut o = Piezas::new();
    let n = v2(-0.318, 0.948);
    for p in [v2(-117.0, -217.4), v2(-112.6, -216.0)] {
        banqueta(&mut o.m, p, mira(n));
    }
    for p in [v2(-97.4, -213.9), v2(-91.8, -212.6)] {
        banca(&mut o.m, p, mira(n));
    }
    columpio(&mut o, v2(-82.0, -207.0), mira(n), VERDE, AMARILLO);
    for p in [v2(-76.4, -209.0), v2(-71.2, -207.8)] {
        banqueta(&mut o.m, p, mira(n));
    }
    columpio(&mut o, v2(-65.6, -201.6), mira(n) + 0.3, AMARILLO, AMARILLO);
    basurero(&mut o.m, v2(-61.6, -197.6));
    v.push(o);

    // Señales, túmulos, isla del árbol y lo que separa parques y lotes.
    let mut o = Piezas::new();
    redondel(&mut o.m);
    rampas_de_acera(&mut o.m);
    registros_de_calle(&mut o.m);
    detalles(&mut o);
    for (k, x) in
        [(8usize, SOLAR_ARBOL.p(-11.5, 0.0)), (9, SOLAR_ARBOL.p(11.5, 0.0)), (6, SOLAR_TORRES.p(-11.5, 0.0)), (5, SOLAR_TORRES.p(11.5, 0.0)), (4, v2(-52.0, -190.0))]
    {
        let s = CALLES[k];
        let u = (s.b - s.a).norm();
        let p = s.a + u * (x - s.a).dot(u);
        tumulo(&mut o.m, p - u.perp() * (s.m - 0.35), p + u.perp() * (s.m - 0.35));
    }
    for (p, malla) in lindero::bardas() {
        lindero::barda(&mut o, &p, malla);
    }
    for p in lindero::cadenas() {
        lindero::cadena(&mut o, &p);
    }
    v.push(o);
    v
}

/// Tropiezos de las áreas comunes para quien camina: centro y radio.
pub fn obstaculos() -> Vec<(V2, f32)> {
    let mut v = vec![(JARDINERA, 4.85), (PUNTAL, 0.12)];
    for i in 0..8 {
        let a = (i as f32 + 0.5) / 8.0 * TAU;
        v.push((KIOSCO + v2(a.cos(), a.sin()) * 4.6, 0.22));
    }
    let w = |x: f32, z: f32| PABELLON + v2(x, z).y(0.0).gira_y(PABELLON_GIRO).xz();
    for x in [-6.6f32, -2.2, 2.2, 6.6] {
        v.push((w(x, -3.5), 0.34));
        v.push((w(x, 3.5), 0.34));
    }
    v.extend([(w(-6.6, 0.0), 0.34), (w(6.6, 0.0), 0.34), (w(-5.5, -4.9), 0.32)]);
    // Mostrador y baño, como hileras de círculos.
    for i in 0..5 {
        v.push((w(6.3, 0.45 + i as f32 * 0.65), 0.40));
    }
    for (x, z, r) in [(-1.4f32, -0.9f32, 1.45f32), (1.4, -0.9, 1.45), (-1.4, 0.9, 1.45), (1.4, 0.9, 1.45), (0.0, 0.0, 2.3)] {
        v.push((w(BANO.0.x + x, BANO.0.y + z), r));
    }
    let juegos = CIRCULO + v2(-1.2, -2.6);
    for (x, z) in [(-3.5f32, 0.3f32), (-1.5, -1.9), (0.7, 0.2), (3.2, -0.4), (4.85, -0.4)] {
        v.push((juegos + v2(x, z), 1.05));
    }
    v.push((KIOSCO + v2(5.2, 7.2), 1.0));
    v.push((SOLAR_TORRES.p(-5.7, -0.6), 1.05));
    v.push((SOLAR_TORRES.p(-1.6, -0.6), 1.05));
    v.push((v2(-159.6, -48.6), 1.0));
    for (x, z) in [(-1.55f32, -1.55f32), (1.55, -1.55), (-1.55, 1.55), (1.55, 1.55)] {
        v.push((v2(-166.4, -18.4) + v2(x, z), 0.25));
    }
    // Los postes de las porterías, más delgados que el tubo: así la pelota pega primero en el tubo, que es el que suena.
    for (p, d) in PORTERIAS {
        v.extend([-1.5f32, 1.5].map(|x| (p + d.perp() * x, 0.02)));
    }
    v
}

// ---------------------------------------------------------------- alumbrado y señales

/// Poste de concreto con base amarilla, cruceta con tres aisladores y brazo de lámpara hacia +z.
pub fn poste() -> Malla {
    let mut m = Malla::new();
    m.tubo(&[v3(0.0, -0.1, 0.0), v3(0.0, 1.5, 0.0)], &[0.155, 0.145], 9, pinta(0xe2a92b, 0.7, Mat::Pintura), false);
    m.tubo(&[v3(0.0, 1.5, 0.0), v3(0.0, ALTO_CRUCETA + 0.3, 0.0)], &[0.145, 0.09], 9, pinta(0xbdb9ae, 0.9, Mat::Concreto), true);
    m.caja(v3(0.05, ALTO_CRUCETA - 0.06, -1.05), v3(0.15, ALTO_CRUCETA + 0.05, 1.05), pinta(0x6c6157, 0.8, Mat::Madera));
    for (y, z) in [(ALTO_CRUCETA + 0.05, -0.95f32), (ALTO_CRUCETA + 0.05, 0.95), (ALTO_CRUCETA + 0.30, 0.0)] {
        m.torno(v3(if z == 0.0 { 0.0 } else { 0.1 }, y, z), &[(0.03, 0.0), (0.075, 0.03), (0.045, 0.06), (0.07, 0.09), (0.0, 0.14)], 7, pinta(0x3b2c3a, 0.3, Mat::Metal));
    }
    m.tubo(&[v3(0.0, 6.9, 0.05), v3(0.0, 7.35, 0.9), v3(0.0, 7.45, 1.8)], &[0.035, 0.032, 0.03], 6, pinta(0x9ea3a5, 0.4, Mat::Metal), false);
    m.caja(v3(-0.12, 7.4, 1.7), v3(0.12, 7.5, 2.35), pinta(0x5d6265, 0.4, Mat::Metal));
    m.quad(v3(-0.09, 7.39, 1.8), v3(0.09, 7.39, 1.8), v3(0.09, 7.39, 2.3), v3(-0.09, 7.39, 2.3), pinta(0xfff0d0, 0.2, Mat::Luz).con_luz(255));
    m
}

/// Reflector de los parques: poste negro alto sembrado en una llanta, con panel solar y lámpara.
pub fn farol() -> Malla {
    let mut m = Malla::new();
    let llanta = pinta(0x1d1d1e, 0.9, Mat::Mate);
    m.torno(V3::CERO, &[(0.34, -0.05), (0.43, 0.02), (0.46, 0.09), (0.44, 0.17), (0.36, 0.21), (0.27, 0.20), (0.25, 0.12), (0.0, 0.12)], 18, llanta);
    m.tubo(&[v3(0.0, 0.18, 0.0), v3(0.0, 6.3, 0.0)], &[0.065, 0.045], 8, NEGRO, true);
    m.en(M4::mueve(v3(0.0, 6.35, 0.0)) * M4::gira(v3(1.0, 0.0, 0.0), 0.62), |m| {
        m.caja(v3(-0.42, 0.0, -0.36), v3(0.42, 0.04, 0.30), pinta(0x18202c, 0.15, Mat::Metal));
    });
    m.cilindro(v3(0.0, 6.15, 0.0), v3(0.0, 6.28, 0.62), 0.03, 0.03, 6, NEGRO);
    m.en(M4::mueve(v3(0.0, 6.24, 0.78)) * M4::gira(v3(1.0, 0.0, 0.0), -0.25), |m| {
        m.caja(v3(-0.22, 0.0, -0.20), v3(0.22, 0.07, 0.20), NEGRO);
        m.quad(v3(-0.19, -0.01, -0.17), v3(0.19, -0.01, -0.17), v3(0.19, -0.01, 0.17), v3(-0.19, -0.01, 0.17), pinta(0xfff3dd, 0.2, Mat::Luz).con_luz(255));
    });
    m
}

/// Las rampas de las esquinas: la parte azul baja de la acera a la calle y, a los lados, el bordillo va pintado de
/// amarillo. Todo sigue la orilla de la calzada, también en las curvas.
fn rampas_de_acera(m: &mut Malla) {
    let azul = pinta(0x2f7fd0, 0.8, Mat::Pintura);
    let amarillo = pinta(0xeab02a, 0.8, Mat::Pintura);
    for r in rampas() {
        let n = r.len() - 1;
        let largo = 2.0 * (RAMPA_M + RAMPA_LADO);
        let o = Orilla::cerca(r[0].0);
        // Cuatro rieles a lo largo de la orilla: borde de la calle, quiebre del bordillo, su espalda y el pie de la acera.
        let rieles: Vec<[V2; 4]> = r.iter().map(|q| [-0.02, 0.05, BORDILLO, FRANJA + 0.10].map(|d| o.desde(*q, d))).collect();
        for i in 0..n {
            // Distancia al centro de la rampa, a mitad de este pedazo.
            let s = ((i as f32 + 0.5) / n as f32 - 0.5) * largo;
            let mut faja = |a: usize, b: usize, ya: f32, yb: f32, k: Pinta| {
                m.quad(rieles[i][a].y(ya), rieles[i + 1][a].y(ya), rieles[i + 1][b].y(yb), rieles[i][b].y(yb), k);
            };
            if s.abs() < RAMPA_M {
                faja(0, 3, 0.018, 0.034, azul);
            } else {
                faja(0, 1, 0.012, 0.030, amarillo.tono(0.86));
                faja(1, 2, 0.030, 0.036, amarillo);
            }
        }
    }
}

/// Tapas de registro: una losa en rombo al centro de la calle, con su tapa redonda.
fn registros_de_calle(m: &mut Malla) {
    let losa = pinta(0xa7a198, 0.9, Mat::Concreto);
    let junta = pinta(0x3c3a36, 0.95, Mat::Mate);
    for (c, u) in registros() {
        m.en(M4::coloca(c.y(0.0), (-u.y).atan2(u.x), 1.0), |m| {
            let q = [v2(-0.72, 0.0), v2(0.0, 1.02), v2(0.72, 0.0), v2(0.0, -1.02)];
            let y = 0.006;
            m.quad(q[0].y(y), q[1].y(y), q[2].y(y), q[3].y(y), losa);
            for i in 0..4 {
                let (a, b) = (q[i], q[(i + 1) % 4]);
                let n = (b - a).norm().perp() * 0.016;
                m.quad((a - n).y(y + 0.002), (a + n).y(y + 0.002), (b + n).y(y + 0.002), (b - n).y(y + 0.002), junta);
            }
            m.torno(V3::CERO, &[(0.37, 0.0), (0.37, y + 0.003), (0.0, y + 0.003)], 28, junta);
            m.torno(V3::CERO, &[(0.335, 0.0), (0.335, y + 0.007), (0.0, y + 0.007)], 28, losa.tono(0.93));
            m.caja(v3(-0.06, y, -0.014), v3(0.06, y + 0.011, 0.014), junta);
        });
    }
}

/// Señal de alto, de frente a +z.
pub fn alto() -> Malla {
    let mut m = Malla::new();
    let gris = pinta(0x9aa0a2, 0.5, Mat::Metal);
    m.caja_caras(v3(-0.03, 0.0, -0.03), v3(0.03, 2.55, 0.03), gris, 0b110111);
    let octagono = |m: &mut Malla, r: f32, z: f32, k: Pinta, atras: bool| {
        let p = |i: usize| {
            let a = (i as f32 + 0.5) / 8.0 * TAU;
            v3(a.cos() * r, 2.25 + a.sin() * r, z)
        };
        for i in 1..7 {
            if atras { m.triangulo(p(0), p(i + 1), p(i), k) } else { m.triangulo(p(0), p(i), p(i + 1), k) }
        }
    };
    octagono(&mut m, 0.36, 0.045, BLANCO, false);
    octagono(&mut m, 0.335, 0.050, pinta(0xb3191f, 0.5, Mat::Mate), false);
    octagono(&mut m, 0.36, 0.035, gris, true);
    letrero(&mut m, v3(-0.27, 2.115, 0.055), 0.54, 0.27, letreros::PARE, pinta(0xb3191f, 0.5, Mat::Letrero).con_luz(255));
    m
}

/// Señal redonda de velocidad máxima, de frente a +z.
pub fn veinte() -> Malla {
    let mut m = Malla::new();
    let gris = pinta(0x9aa0a2, 0.5, Mat::Metal);
    m.caja_caras(v3(-0.03, 0.0, -0.03), v3(0.03, 2.5, 0.03), gris, 0b110111);
    let disco = |m: &mut Malla, r: f32, z: f32, k: Pinta, atras: bool| {
        let n = 24;
        let p = |i: usize| {
            let a = i as f32 / n as f32 * TAU;
            v3(a.cos() * r, 2.2 + a.sin() * r, z)
        };
        for i in 1..n - 1 {
            if atras { m.triangulo(p(0), p(i + 1), p(i), k) } else { m.triangulo(p(0), p(i), p(i + 1), k) }
        }
    };
    disco(&mut m, 0.32, 0.045, pinta(0xb3191f, 0.5, Mat::Mate), false);
    disco(&mut m, 0.255, 0.050, BLANCO, false);
    disco(&mut m, 0.32, 0.035, gris, true);
    letrero(&mut m, v3(-0.19, 2.01, 0.055), 0.38, 0.38, letreros::VEINTE, pinta(0xf3f0e8, 0.8, Mat::Letrero));
    m
}

/// Dónde van las señales de velocidad: junto a la entrada y a media avenida.
pub fn veintes() -> Vec<(V2, f32)> {
    // A la derecha de quien entra, en la franja verde.
    [153.0f32, 62.0]
        .into_iter()
        .filter_map(|z| {
            let x = avenida(z).x;
            (0..90).map(|i| v2(x + 5.0 + i as f32 * 0.1, z)).find(|p| dist_calle(*p) > 0.6).map(|p| (p, 0.0))
        })
        .collect()
}

/// Setos, matas y flores de las áreas comunes: (verdes, flores). El tamaño es el ancho en metros.
pub fn arbustos() -> (Vec<Copia>, Vec<Copia>) {
    let mut az = Azar::new(77);
    let (mut v, mut f) = (Vec::new(), Vec::new());
    portico::setos(&mut v, &mut f, &mut az);
    let mut mata = |az: &mut Azar, p: V2, tam: f32, t: [f32; 3]| {
        let k = az.en(0.85, 1.15);
        v.push(Copia { p: p.y(altura(p) - 0.04), giro: az.en(0.0, TAU), tam, tinte: [t[0] * k, t[1] * k, t[2] * k], orden: 0.0 });
    };
    // Plantitas recién sembradas al pie del muro norte.
    let (a, b) = (v2(-144.0, -227.2), v2(-57.0, -206.2));
    for i in 0..21 {
        let p = a.lerp(b, i as f32 / 20.0);
        let d = dist_poli(p, &CONTORNO);
        let p = p + v2(-0.3, 0.95) * (1.2 + d).max(0.0);
        let e = az.en(0.55, 0.95);
        mata(&mut az, p, e, [0.95, 1.1, 0.7]);
    }
    // Monte que crece pegado a la espalda de la última grada.
    for i in 0..70 {
        let a = mezcla(-1.08, 1.08, i as f32 / 69.0) + az.en(-0.02, 0.02);
        let p = de_gradas(GRADAS[2].frente(a.abs()) + HUELLA + az.en(0.08, 0.75), a);
        let e = az.en(0.16, 0.44);
        mata(&mut az, p, e, [1.15, 1.2, 0.6]);
    }
    // Matas a la entrada de los senderos.
    for (s, l) in [(&SOLAR_ARBOL, [(4.4, 17.8), (8.4, 17.0), (-4.4, -16.4), (-8.5, -15.6)]), (&SOLAR_TORRES, [(4.5, 16.6), (8.5, 15.8), (-4.5, -17.0), (-8.5, -16.2)])] {
        for (x, y) in l {
            for _ in 0..3 {
                let p = s.p(x + az.en(-0.5, 0.5), y + az.en(-0.5, 0.5));
                let e = az.en(0.7, 1.0);
                mata(&mut az, p, e, [1.1, 1.12, 0.62]);
            }
        }
    }
    for p in [v2(13.6, 33.0), v2(16.7, 26.2), v2(12.2, 21.8), v2(23.8, 21.9), v2(17.6, 121.6), v2(-152.6, -35.4), v2(-154.6, 2.4), v2(205.4, -72.6), v2(180.0, -67.6)] {
        for _ in 0..3 {
            let q = p + v2(az.en(-0.5, 0.5), az.en(-0.5, 0.5));
            let e = az.en(0.6, 1.0);
            mata(&mut az, q, e, [1.05, 1.1, 0.66]);
        }
    }
    (v, f)
}

/// Vehículo mirando a +x. Color base blanco: el tinte lo da cada copia.
pub fn auto(tipo: usize) -> Malla {
    let mut m = Malla::new();
    let lata = pinta(0xffffff, 0.22, Mat::Metal);
    let vidrio = pinta(0x20262b, 0.05, Mat::Metal);
    let llanta = pinta(0x1d1d1e, 0.9, Mat::Mate);
    let rin = pinta(0xaeb3b6, 0.3, Mat::Mate);
    // Perfil lateral (x, y): carrocería y cabina por secciones.
    let (cuerpo, cabina, w): (&[(f32, f32)], [(f32, f32); 4], f32) = match tipo {
        0 => (
            &[(-2.2, 0.42), (-2.25, 0.86), (-1.5, 0.95), (1.0, 0.95), (2.05, 0.80), (2.2, 0.62), (2.18, 0.36)],
            [(-1.75, 0.94), (-1.15, 1.42), (0.25, 1.44), (1.05, 0.93)],
            0.88,
        ),
        1 => (
            &[(-2.3, 0.50), (-2.35, 1.02), (-1.6, 1.06), (1.1, 1.06), (2.1, 0.98), (2.3, 0.72), (2.28, 0.42)],
            [(-2.25, 1.04), (-1.95, 1.72), (0.35, 1.74), (1.2, 1.05)],
            0.94,
        ),
        _ => (
            &[(-2.65, 0.55), (-2.68, 1.05), (-1.0, 1.05), (1.2, 1.05), (2.3, 0.99), (2.55, 0.74), (2.52, 0.46)],
            [(-0.95, 1.04), (-0.75, 1.72), (0.45, 1.74), (1.3, 1.04)],
            0.95,
        ),
    };
    let n = cuerpo.len();
    let piso = 0.32;
    // Costados con una cintura apenas metida, para que la luz marque la lámina.
    for s in [-1.0f32, 1.0] {
        for i in 1..n - 1 {
            let (a, b) = (cuerpo[i], cuerpo[i + 1]);
            let p = |x: f32, y: f32, d: f32| v3(x, y, s * (w - d));
            let (a0, b0) = (p(a.0, piso, 0.05), p(b.0, piso, 0.05));
            let (am, bm) = (p(a.0, a.1 * 0.72, 0.0), p(b.0, b.1 * 0.72, 0.0));
            let (a1, b1) = (p(a.0, a.1, 0.07), p(b.0, b.1, 0.07));
            for (q0, q1, q2, q3) in [(a0, b0, bm, am), (am, bm, b1, a1)] {
                if s > 0.0 { m.quad(q0, q1, q2, q3, lata) } else { m.quad(q1, q0, q3, q2, lata) }
            }
        }
    }
    for i in 0..n - 1 {
        let (a, b) = (cuerpo[i], cuerpo[i + 1]);
        let w2 = w - 0.06;
        m.quad(v3(a.0, a.1, w2), v3(b.0, b.1, w2), v3(b.0, b.1, -w2), v3(a.0, a.1, -w2), lata);
    }
    if tipo == 2 {
        // Palangana del pick-up.
        m.quad(v3(-2.55, 1.06, 0.78), v3(-1.05, 1.06, 0.78), v3(-1.05, 1.06, -0.78), v3(-2.55, 1.06, -0.78), pinta(0x26282a, 0.8, Mat::Mate));
    }
    let wt = w - 0.22;
    let wb = w - 0.09;
    let [c0, c1, c2, c3] = cabina;
    m.quad(v3(c1.0, c1.1, wt), v3(c2.0, c2.1, wt), v3(c2.0, c2.1, -wt), v3(c1.0, c1.1, -wt), lata);
    m.quad(v3(c2.0, c2.1, wt), v3(c3.0, c3.1, wb), v3(c3.0, c3.1, -wb), v3(c2.0, c2.1, -wt), vidrio);
    m.quad(v3(c0.0, c0.1, wb), v3(c1.0, c1.1, wt), v3(c1.0, c1.1, -wt), v3(c0.0, c0.1, -wb), vidrio);
    m.quad(v3(c0.0, c0.1, wb), v3(c3.0, c3.1, wb), v3(c2.0, c2.1, wt), v3(c1.0, c1.1, wt), vidrio);
    m.quad(v3(c3.0, c3.1, -wb), v3(c0.0, c0.1, -wb), v3(c1.0, c1.1, -wt), v3(c2.0, c2.1, -wt), vidrio);
    let xm = mezcla(c1.0, c2.0, 0.42);
    for s in [-1.0f32, 1.0] {
        m.cilindro(v3(xm, c0.1, s * (wb + 0.005)), v3(xm, c1.1, s * (wt + 0.005)), 0.035, 0.03, 4, lata);
    }
    let r = if tipo == 0 { 0.32 } else { 0.38 };
    let e = if tipo == 2 { 1.62 } else { 1.38 };
    for x in [-e, e] {
        for s in [-1.0f32, 1.0] {
            m.cilindro(v3(x, r, s * (w - 0.18)), v3(x, r, s * (w + 0.02)), r, r, 16, llanta);
            m.cilindro(v3(x, r, s * (w + 0.02)), v3(x, r, s * (w + 0.03)), r * 0.62, r * 0.56, 12, rin);
        }
    }
    let (xf, xt) = (cuerpo[n - 1].0 + 0.01, cuerpo[1].0 - 0.0);
    for s in [-1.0f32, 1.0] {
        m.caja(v3(xf - 0.06, 0.58, s * (w - 0.12)), v3(xf + 0.03, 0.72, s * (w - 0.42)), pinta(0xfff6e0, 0.2, Mat::Luz).con_luz(255));
        m.caja(v3(xt - 0.02, 0.70, s * (w - 0.10)), v3(xt + 0.05, 0.86, s * (w - 0.34)), pinta(0xd01a12, 0.2, Mat::Luz).con_luz(120));
    }
    m
}

/// Un pez plateado, de cabeza hacia +x. En Yoro llueven peces.
pub fn pez() -> Malla {
    let mut m = Malla::new();
    let plata = pinta(0xc9d6dc, 0.18, Mat::Metal);
    let n = 10;
    let camino: Vec<V3> = (0..=n).map(|i| v3(mezcla(-0.13, 0.15, i as f32 / n as f32), 0.0, 0.0)).collect();
    let radio: Vec<f32> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            0.004 + 0.046 * (t * PI).sin().max(0.0).powf(0.75) * (0.55 + 0.45 * t)
        })
        .collect();
    m.tubo(&camino, &radio, 9, plata, true);
    for v in &mut m.v {
        v.p[2] *= 0.55;
        if v.p[1] > 0.012 {
            v.c = [0x5f, 0x7d, 0x86, 60];
        }
    }
    for s in [-1.0f32, 1.0] {
        let (a, b, c) = (v3(-0.12, 0.0, 0.0), v3(-0.215, 0.062, 0.004 * s), v3(-0.19, -0.004, 0.004 * s));
        let d = v3(-0.215, -0.058, 0.004 * s);
        if s > 0.0 {
            m.triangulo(a, b, c, plata);
            m.triangulo(a, c, d, plata);
        } else {
            m.triangulo(a, c, b, plata);
            m.triangulo(a, d, c, plata);
        }
        m.esfera(v3(0.112, 0.012, 0.0165 * s), v3(0.0075, 0.0075, 0.005), 6, pinta(0x111417, 0.1, Mat::Mate));
    }
    m
}

/// Un ave de alas largas mirando a +x. Las alas (uv.y = 7) las mueve el sombreador.
pub fn ave() -> Malla {
    let mut m = Malla::new();
    let k = pinta(0xf4f3ee, 0.8, Mat::Mate);
    let camino: Vec<V3> = (0..=6).map(|i| v3(mezcla(-0.32, 0.42, i as f32 / 6.0), if i > 4 { 0.02 } else { 0.0 }, 0.0)).collect();
    m.tubo(&camino, &[0.012, 0.05, 0.075, 0.075, 0.05, 0.032, 0.008], 6, k, true);
    for s in [-1.0f32, 1.0] {
        let p = [v3(0.13, 0.02, 0.05 * s), v3(0.10, 0.03, 0.42 * s), v3(-0.05, 0.02, 0.86 * s), v3(-0.10, 0.02, 0.40 * s), v3(-0.12, 0.02, 0.05 * s)];
        let base = m.v.len() as u32;
        for q in p {
            m.vert(q, V3::ARRIBA, v2(q.z, 7.0), k, 1.0);
        }
        for t in [(0, 1, 4), (1, 3, 4), (1, 2, 3)] {
            if s > 0.0 { m.tri(base + t.0, base + t.2, base + t.1) } else { m.tri(base + t.0, base + t.1, base + t.2) }
        }
    }
    m
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn piezas_sanas() {
        for (n, m) in [
            ("poste", poste()),
            ("farol", farol()),
            ("auto0", auto(0)),
            ("auto1", auto(1)),
            ("auto2", auto(2)),
            ("alto", alto()),
            ("veinte", veinte()),
            ("pez", pez()),
            ("ave", ave()),
        ]
        .into_iter()
        .chain(areas().into_iter().map(|o| ("área", o.m)))
        {
            println!("{n}: {} vértices, {} triángulos", m.v.len(), m.i.len() / 3);
            assert!(!m.v.is_empty());
            assert!(m.i.iter().all(|i| (*i as usize) < m.v.len()));
            assert!(m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite())));
        }
    }

    /// Nada de lo que hay en los parques estorba en una calle ni se sale del muro.
    #[test]
    fn los_parques_no_invaden_calles() {
        let isla = (REDONDEL.0, REDONDEL.1);
        let todas = areas();
        for (i, o) in todas.iter().enumerate() {
            // En la última van los detalles de la calle: pueden estar en la franja verde, pero no sobre la calzada.
            let libre = if i + 1 == todas.len() { 0.2 } else { ACERA - 0.5 };
            for v in &o.m.v {
                let p = v2(v.p[0], v.p[2]);
                if v.p[1] < 0.3 || (p - isla.0).len() < isla.1 + 0.4 {
                    continue;
                }
                assert!(dist_calle(p) > libre, "área {i}: {:?} a {} de la calle", v.p, dist_calle(p));
                assert!(dist_poli(p, &CONTORNO) < 0.3, "área {i}: {:?} fuera del muro", v.p);
            }
        }
    }

    /// Las caras de las gradas miran hacia afuera: si no, se hacen sombra a sí mismas.
    #[test]
    fn las_gradas_miran_hacia_la_plaza() {
        let mut m = Malla::new();
        gradas(&mut m);
        let (mut frente, mut espalda) = (0, 0);
        for v in &m.v {
            let (p, n) = (v2(v.p[0], v.p[2]), v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32).norm());
            assert!(n.y > -0.1, "una cara mira hacia abajo en {:?}", v.p);
            let (r, a) = en_gradas(p);
            let hacia = n.xz().dot((p - PLAZA).norm());
            if n.y.abs() < 0.1 && hacia.abs() > 0.9 {
                let es_frente = GRADAS.iter().any(|g| (r - g.frente(a.abs())).abs() < 0.02 && a.abs() < g.ang + 0.01);
                let es_espalda = GRADAS.iter().any(|g| (r - g.frente(a.abs()) - HUELLA).abs() < 0.02);
                if es_frente && !es_espalda {
                    assert!(hacia < 0.0);
                    frente += 1;
                } else if es_espalda && !es_frente {
                    assert!(hacia > 0.0);
                    espalda += 1;
                }
            }
        }
        assert!(frente > 50 && espalda > 50, "{frente} {espalda}");
    }

    #[test]
    fn las_senales_de_velocidad_van_en_la_franja_verde() {
        assert_eq!(veintes().len(), 2);
        assert!(veintes().iter().all(|(p, _)| (0.55..1.05).contains(&dist_calle(*p))));
    }

    /// Las bancas, columpios y juegos dejan libres los senderos.
    #[test]
    fn los_senderos_quedan_libres() {
        for (c, r) in obstaculos() {
            assert!(dist_sendero(c) > r - 0.35 || (c - PABELLON).len() < 9.0, "{c:?} estorba en un sendero");
        }
        // Lo mismo con todo lo que se dibuja de la altura de un tobillo a la de una persona.
        let mut estorban: Vec<V2> = Vec::new();
        for o in areas() {
            for v in o.m.v.iter().filter(|v| (0.16..1.9).contains(&(v.p[1] - altura(v2(v.p[0], v.p[2]))))) {
                let p = v2(v.p[0], v.p[2]);
                if dist_sendero(p) < -0.05 && dist_calle(p) > ACERA && (p - PABELLON).len() > 9.0 && estorban.iter().all(|q| (*q - p).len() > 1.5) {
                    estorban.push(p);
                }
            }
        }
        assert!(estorban.is_empty(), "sobre un sendero: {estorban:?}");
    }

    /// Nada de los parques atraviesa un murito ni el muro, y los columpios se mecen sin topar con paredes ni matas.
    #[test]
    fn nada_atraviesa_los_muritos() {
        let n = CONTORNO.len();
        let mut muros: Vec<(V2, V2)> = (0..n).filter(|i| *i != HUECO).map(|i| (CONTORNO[i], CONTORNO[(i + 1) % n])).collect();
        muros.extend(lindero::bardas().iter().flat_map(|(p, _)| p.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()));
        let cruza = |p: V2, q: V2| muros.iter().any(|(a, b)| (*b - *a).cruz(p - *a) * (*b - *a).cruz(q - *a) < 0.0 && (q - p).cruz(*a - p) * (q - p).cruz(*b - p) < 0.0);
        let mut mal: Vec<(usize, V2)> = Vec::new();
        let mut anota = |i: usize, p: V2| {
            if mal.iter().all(|(j, q)| i != *j || (*q - p).len() > 3.0) {
                mal.push((i, p));
            }
        };
        // Lo que crece: centro y medio ancho.
        let verdes: Vec<(V2, f32)> = arbustos().0.iter().map(|c| (c.p.xz(), c.tam * 0.5)).chain(crate::paisaje::siembra().iter().map(|c| (c.p.xz(), 0.3))).collect();
        let (mut todas, mut columpios) = (areas(), 0);
        // En la última van los propios muritos.
        todas.pop();
        for (i, o) in todas.iter().enumerate() {
            for t in o.m.i.chunks(3) {
                let p = [0, 1, 2].map(|k| v2(o.m.v[t[k] as usize].p[0], o.m.v[t[k] as usize].p[2]));
                if (0..3).any(|k| cruza(p[k], p[(k + 1) % 3]) || muros.iter().any(|(a, b)| dist_seg(p[k], *a, *b) < 0.12)) {
                    anota(i, p[0]);
                }
            }
            // Las cuatro cadenas de cada columpio, de punta a punta.
            let cadenas: Vec<V2> = o.hilos.iter().filter(|h| h.ancho == CADENA).map(|h| v2(h.b[0], h.b[2])).collect();
            for c in cadenas.chunks(4) {
                columpios += 1;
                let vuelo = (c[3] - c[0]).norm().perp() * VUELO;
                for p in c {
                    if cruza(*p - vuelo, *p + vuelo) || verdes.iter().any(|(q, r)| dist_seg(*q, *p - vuelo, *p + vuelo) < *r) {
                        anota(i, *p);
                    }
                }
            }
        }
        assert_eq!(columpios, 17);
        assert!(mal.is_empty(), "atraviesa un murito o no tiene espacio: {mal:?}");
    }
}
