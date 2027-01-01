//! Lo que hay en las áreas comunes: gradas, kioscos, juegos, columpios, bancas, letreros y alumbrado.
//! Cada parque lleva lo que tiene en la realidad, en su lugar.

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

/// Gradas del anfiteatro: tres arcos que suben de la plazoleta al árbol.
fn gradas(m: &mut Malla) {
    let e = eje_gradas();
    let a0 = e.y.atan2(e.x);
    let n = 34;
    for (r, h) in GRADAS {
        let (r0, r1) = (r, r + 0.62);
        let p = |i: usize, r: f32| {
            let a = a0 - GRADAS_ABRE + 2.0 * GRADAS_ABRE * i as f32 / n as f32;
            PLAZOLETA + v2(a.cos(), a.sin()) * r
        };
        let y = h;
        for i in 0..n {
            let (a, b, c, d) = (p(i, r0), p(i + 1, r0), p(i + 1, r1), p(i, r1));
            m.quad(a.y(y), d.y(y), c.y(y), b.y(y), CONCRETO.tono(1.1));
            m.quad(b.y(-0.1), a.y(-0.1), a.y(y), b.y(y), CONCRETO);
            m.quad(d.y(-0.1), c.y(-0.1), c.y(y), d.y(y), CONCRETO);
        }
        for (i, s) in [(0usize, 1.0f32), (n, -1.0)] {
            let (a, d) = (p(i, r0), p(i, r1));
            if s > 0.0 {
                m.quad(a.y(-0.1), d.y(-0.1), d.y(y), a.y(y), CONCRETO);
            } else {
                m.quad(d.y(-0.1), a.y(-0.1), a.y(y), d.y(y), CONCRETO);
            }
        }
    }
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

/// Columna blanca del kiosco grande: pedestal ancho con moldura, fuste y capitel.
fn columna(m: &mut Malla, x: f32, z: f32) {
    for (r, y0, y1) in [(0.25f32, 0.0f32, 1.08f32), (0.30, 1.08, 1.17), (0.18, 1.17, 2.26), (0.24, 2.26, 2.34), (0.21, 2.34, 2.46)] {
        m.caja_caras(v3(x - r, y0, z - r), v3(x + r, y1, z + r), BLANCO, if y0 == 0.0 { 0b110011 } else { 0b111111 });
    }
}

/// Muro con arco rebajado entre dos columnas. `a` y `b` son los ejes de las columnas.
fn arco(m: &mut Malla, a: V2, b: V2, alto: f32) {
    let u = (b - a).norm();
    let n = u.perp() * 0.13;
    let (p, q) = (a + u * 0.15, b - u * 0.15);
    let k = 14;
    let y = |i: usize| {
        let t = 2.0 * i as f32 / k as f32 - 1.0;
        2.40 + 0.44 * (1.0 - t * t).max(0.0).powf(0.55)
    };
    let e = |i: usize| p.lerp(q, i as f32 / k as f32);
    for i in 0..k {
        let (c, d) = (e(i), e(i + 1));
        m.quad((c + n).y(y(i)), (d + n).y(y(i + 1)), (d + n).y(alto), (c + n).y(alto), BLANCO);
        m.quad((d - n).y(y(i + 1)), (c - n).y(y(i)), (c - n).y(alto), (d - n).y(alto), BLANCO);
        m.quad((c - n).y(y(i)), (c + n).y(y(i)), (d + n).y(y(i + 1)), (d - n).y(y(i + 1)), BLANCO.tono(0.96));
    }
}

/// El kiosco grande: tres arcos por lado y dos en cada punta, piso oscuro, techo de lámina roja y la barra de ladrillo
/// en la esquina del sureste. El baño es otro edificio, al norte.
fn pabellon(m: &mut Malla) {
    m.en(M4::coloca(PABELLON.y(0.0), PABELLON_GIRO, 1.0), |m| {
        let (a, b) = (PABELLON_M.x, PABELLON_M.y);
        m.caja_caras(v3(-a, -0.1, -b), v3(a, 0.16, b), CONCRETO.tono(1.08), 0b110111);
        let (ai, bi) = (a - 0.55, b - 0.55);
        m.quad(v3(-ai, 0.17, bi), v3(ai, 0.17, bi), v3(ai, 0.17, -bi), v3(-ai, 0.17, -bi), pinta(0x53575b, 0.30, Mat::Piedra));
        let xs = [-6.6f32, -2.2, 2.2, 6.6];
        let (zn, zs) = (-3.5f32, 3.5f32);
        let alto = 3.06;
        m.en(M4::mueve(v3(0.0, 0.16, 0.0)), |m| {
            for x in xs {
                columna(m, x, zn);
                columna(m, x, zs);
            }
            columna(m, xs[0], 0.0);
            columna(m, xs[3], 0.0);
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
        // Barra: muro de ladrillo entre las dos columnas de la punta este y mostrador por dentro.
        let ladrillo = pinta(0x7d3b2c, 0.9, Mat::Ladrillo);
        let tapa = pinta(0xd8d5cc, 0.35, Mat::Piedra);
        m.caja_caras(v3(6.50, 0.16, 0.22), v3(6.70, 1.14, 3.28), ladrillo, 0b110011);
        m.caja(v3(6.42, 1.14, 0.20), v3(6.78, 1.20, 3.30), tapa);
        m.caja_caras(v3(4.55, 0.16, 0.30), v3(4.95, 1.08, 3.30), ladrillo, 0b110011);
        m.caja(v3(4.42, 1.08, 0.22), v3(5.08, 1.15, 3.38), tapa);
        m.caja_caras(v3(5.95, 0.16, 0.9), v3(6.48, 1.02, 2.7), BLANCO, 0b110111);
        m.caja_caras(v3(6.0, 1.02, 1.3), v3(6.44, 1.34, 2.3), pinta(0x2b2d2f, 0.6, Mat::Metal), 0b110111);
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
                o.hilo(v3(x + dx, h, 0.0), v3(x + dx, 0.56, 0.0), 0.014, 0.55);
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

fn porteria(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        for x in [-1.5f32, 1.5] {
            m.cilindro(v3(x, 0.0, 0.0), v3(x, 2.0, 0.0), 0.05, 0.05, 8, BLANCO);
            m.cilindro(v3(x, 0.05, -0.9), v3(x, 2.0, 0.0), 0.03, 0.03, 6, BLANCO);
            m.cilindro(v3(x, 0.05, -0.9), v3(x, 0.05, 0.0), 0.03, 0.03, 6, BLANCO);
        }
        m.cilindro(v3(-1.5, 2.0, 0.0), v3(1.5, 2.0, 0.0), 0.05, 0.05, 8, BLANCO);
        m.cilindro(v3(-1.5, 0.05, -0.9), v3(1.5, 0.05, -0.9), 0.03, 0.03, 6, BLANCO);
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

/// Isla redonda del árbol de la esquina este, con bordillo amarillo.
fn isla_arbol(m: &mut Malla) {
    let (c, r) = ISLA_ARBOL;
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

// ---------------------------------------------------------------- cada parque

/// Las áreas comunes, una por una. Van separadas para no dibujar las que quedan fuera de la vista.
pub fn areas() -> Vec<Piezas> {
    let mira = |d: V2| d.x.atan2(d.y);
    let mut v = Vec::new();

    // Parque principal: el árbol, las gradas y la plazoleta.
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
    v.push(o);

    // Juegos, columpios y bancas del sendero redondo.
    let mut o = Piezas::new();
    juegos(&mut o.m);
    columpio(&mut o, v2(180.4, -82.0), 0.5, AZUL, AZUL);
    columpio(&mut o, v2(196.6, -79.6), 1.0, ROJO, AMARILLO);
    columpio(&mut o, v2(181.6, -53.0), 0.2, AMARILLO, TERRACOTA);
    for (p, d) in [(v2(168.2, -84.6), v2(1.0, 0.5)), (v2(178.6, -93.0), v2(0.35, 1.0)), (v2(186.4, -93.4), v2(0.0, 1.0)), (v2(171.6, -61.6), v2(1.0, -0.6))] {
        banca(&mut o.m, p, mira(d));
    }
    // Hilera de banquetas entre el sendero y la cancha.
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let p = v2(205.0, -44.0).lerp(v2(219.6, -84.6), t);
        banqueta(&mut o.m, p, mira(v2(0.94, 0.34)));
    }
    basurero(&mut o.m, v2(199.6, -59.4));
    v.push(o);

    // Cancha de césped y la jardinera redonda de la esquina.
    let mut o = Piezas::new();
    let eje = v2(-0.339, 0.941);
    porteria(&mut o.m, v2(212.6, -46.0), mira(-eje));
    porteria(&mut o.m, v2(232.4, -100.6), mira(eje));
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
    banqueta(&mut o.m, s.p(0.4, -7.0), s.giro(0.0, 1.0));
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
    columpio(&mut o, v2(19.4, 118.4), 0.35, AMARILLO, TERRACOTA);
    columpio(&mut o, v2(16.9, 105.6), 1.1, AZUL, VERDE);
    banqueta(&mut o.m, v2(25.0, 125.4), mira(v2(-1.0, 0.3)));
    v.push(o);

    // Esquina del medio.
    let mut o = Piezas::new();
    columpio(&mut o, v2(15.0, 14.4), 0.7, AZUL, AZUL);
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
    isla_arbol(&mut o.m);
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
    let mut v = vec![(JARDINERA, 4.85), (ISLA_ARBOL.0, 1.1)];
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
    // Barra y baño, como hileras de círculos.
    for i in 0..5 {
        v.push((w(4.75, 0.5 + i as f32 * 0.7), 0.36));
        v.push((w(6.3, 0.5 + i as f32 * 0.7), 0.42));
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

/// Reflector de los parques: poste negro alto sobre un disco de concreto, con panel solar y lámpara.
pub fn farol() -> Malla {
    let mut m = Malla::new();
    m.torno(V3::CERO, &[(0.40, -0.05), (0.40, 0.16), (0.34, 0.20), (0.0, 0.20)], 12, pinta(0x3a3c3e, 0.9, Mat::Concreto));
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

/// Rampa azul de esquina, con el bordillo amarillo a los lados. Mira a la calle (+z).
pub fn rampa() -> Malla {
    let mut m = Malla::new();
    m.quad(v3(-0.78, 0.030, 0.60), v3(0.78, 0.030, 0.60), v3(0.78, 0.035, -0.62), v3(-0.78, 0.035, -0.62), pinta(0x2f7fd0, 0.8, Mat::Pintura));
    for s in [-1.0f32, 1.0] {
        let (a, b) = if s < 0.0 { (-1.95, -0.80) } else { (0.80, 1.95) };
        m.quad(v3(a, 0.032, 0.60), v3(b, 0.032, 0.60), v3(b, 0.034, 0.41), v3(a, 0.034, 0.41), pinta(0xeab02a, 0.8, Mat::Pintura));
    }
    m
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
    for p in [v2(12.0, 30.4), v2(15.4, 27.4), v2(12.6, 21.8), v2(17.4, 21.4), v2(17.6, 121.6), v2(-152.6, -35.4), v2(-154.6, 2.4), v2(205.4, -72.6), v2(180.0, -67.6)] {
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
            ("rampa", rampa()),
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
        let isla = ISLA_ARBOL;
        for (i, o) in areas().iter().enumerate() {
            for v in &o.m.v {
                let p = v2(v.p[0], v.p[2]);
                if v.p[1] < 0.3 || (p - isla.0).len() < isla.1 + 0.4 {
                    continue;
                }
                assert!(dist_calle(p) > ACERA - 0.5, "área {i}: {:?} a {} de la calle", v.p, dist_calle(p));
                assert!(dist_poli(p, &CONTORNO) < 0.3, "área {i}: {:?} fuera del muro", v.p);
            }
        }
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
    }
}
