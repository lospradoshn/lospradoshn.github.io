//! Lo que hay en las áreas comunes: gradas, juegos, kiosco, pabellón, bancas, alumbrado y el pórtico.

use crate::casas::Copia;
use crate::malla::*;
use crate::mates::*;
use crate::rotulo;
use crate::trazado::*;

const CONCRETO: Pinta = pinta(0xcfcabd, 0.9, Mat::Concreto);
const BLANCO: Pinta = pinta(0xf3f0e8, 0.8, Mat::Pintura);
const NEGRO: Pinta = pinta(0x23262a, 0.45, Mat::Metal);
const TEJA_ROJA: Pinta = pinta(0x9e3b33, 0.75, Mat::Teja);
const ROJO: Pinta = pinta(0xc9342b, 0.4, Mat::Metal);
const AMARILLO: Pinta = pinta(0xf0b323, 0.4, Mat::Metal);
const AZUL: Pinta = pinta(0x2464b4, 0.4, Mat::Metal);
const VERDE: Pinta = pinta(0x2f8f4e, 0.4, Mat::Metal);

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

/// Kiosco hexagonal de techo rojo.
fn kiosco(m: &mut Malla) {
    let c = KIOSCO.y(0.0);
    let vert = |i: usize, r: f32| {
        let a = i as f32 / 6.0 * TAU + 0.3;
        KIOSCO + v2(a.cos(), a.sin()) * r
    };
    let base: Vec<V2> = (0..6).map(|i| vert(5 - i, 4.1)).collect();
    m.prisma(&base, -0.1, 0.22, CONCRETO, pinta(0xc9a58a, 0.8, Mat::Piedra));
    for i in 0..6 {
        let p = vert(i, 3.6);
        m.caja_caras(p.y(0.2) - v3(0.13, 0.0, 0.13), p.y(2.75) + v3(0.13, 0.0, 0.13), BLANCO, 0b110011);
        let q = vert(i + 1, 3.6);
        // Viga perimetral y baranda.
        for (y0, y1, g) in [(2.55, 2.8, 0.09)] {
            let d = (q - p).norm().perp() * g;
            m.quad((p + d).y(y0), (q + d).y(y0), (q + d).y(y1), (p + d).y(y1), BLANCO);
            m.quad((q - d).y(y0), (p - d).y(y0), (p - d).y(y1), (q - d).y(y1), BLANCO);
        }
    }
    let y0 = 2.72;
    let y1 = 4.7;
    for i in 0..6 {
        let (p, q) = (vert(i, 4.7), vert(i + 1, 4.7));
        m.triangulo(q.y(y0), p.y(y0), c + v3(0.0, y1, 0.0), TEJA_ROJA);
        m.triangulo(p.y(y0 - 0.06), q.y(y0 - 0.06), c + v3(0.0, y1 - 0.2, 0.0), BLANCO);
        m.quad(q.y(y0 - 0.16), p.y(y0 - 0.16), p.y(y0), q.y(y0), BLANCO);
    }
    m.esfera(c + v3(0.0, y1 + 0.08, 0.0), v3(0.2, 0.26, 0.2), 10, BLANCO);
    // Mesa de adentro.
    m.torno(c + v3(0.0, 0.2, 0.0), &[(0.16, 0.0), (0.12, 0.7), (0.85, 0.72), (0.85, 0.8), (0.0, 0.8)], 18, CONCRETO);
    m.esfera(c + v3(0.0, 2.6, 0.0), v3(0.12, 0.09, 0.12), 8, pinta(0xffdca8, 0.3, Mat::Luz).con_luz(255));
}

/// Pabellón de techo rojo y columnas blancas.
fn pabellon(m: &mut Malla) {
    let giro = 0.30;
    m.en(M4::coloca(PABELLON.y(0.0), giro, 1.0), |m| {
        let (a, b) = (6.6, 4.6);
        m.caja_caras(v3(-a, -0.1, -b), v3(a, 0.2, b), CONCRETO, 0b110111);
        m.quad(v3(-a + 0.2, 0.21, b - 0.2), v3(a - 0.2, 0.21, b - 0.2), v3(a - 0.2, 0.21, -b + 0.2), v3(-a + 0.2, 0.21, -b + 0.2), pinta(0xd9d2c2, 0.35, Mat::Piedra));
        for i in 0..5 {
            for z in [-b + 0.45, b - 0.45] {
                let x = mezcla(-a + 0.45, a - 0.45, i as f32 / 4.0);
                m.torno(v3(x, 0.2, z), &[(0.26, 0.0), (0.26, 0.18), (0.17, 0.24), (0.15, 2.55), (0.24, 2.68), (0.24, 2.8)], 12, BLANCO);
            }
        }
        for z in [-b + 0.45, b - 0.45] {
            m.caja(v3(-a + 0.2, 2.95, z - 0.14), v3(a - 0.2, 3.3, z + 0.14), BLANCO);
        }
        for x in [-a + 0.45, a - 0.45] {
            m.caja(v3(x - 0.14, 2.95, -b + 0.3), v3(x + 0.14, 3.3, b - 0.3), BLANCO);
        }
        m.techo_4(v2(-a, -b), v2(a, b), 3.32, 0.40, 0.55, TEJA_ROJA, BLANCO);
        for x in [-3.0f32, 0.0, 3.0] {
            m.esfera(v3(x, 3.1, 0.0), v3(0.13, 0.09, 0.13), 8, pinta(0xffdca8, 0.3, Mat::Luz).con_luz(255));
            // Mesas con bancas.
            m.caja(v3(x - 0.8, 0.9, -0.42), v3(x + 0.8, 0.98, 0.42), pinta(0xb98b5a, 0.6, Mat::Madera));
            m.caja_caras(v3(x - 0.08, 0.2, -0.3), v3(x + 0.08, 0.9, 0.3), NEGRO, 0b110011);
            for z in [-0.82f32, 0.82] {
                m.caja(v3(x - 0.8, 0.58, z - 0.16), v3(x + 0.8, 0.64, z + 0.16), pinta(0xb98b5a, 0.6, Mat::Madera));
                m.caja_caras(v3(x - 0.06, 0.2, z - 0.1), v3(x + 0.06, 0.58, z + 0.1), NEGRO, 0b110011);
            }
        }
        // Casita de servicio al lado.
        let (c0, c1) = (v2(-a - 5.6, -3.4), v2(-a - 1.6, 0.6));
        m.caja_caras(v3(c0.x, 0.0, c0.y), v3(c1.x, 2.6, c1.y), BLANCO, 0b110011);
        m.techo_4(c0, c1, 2.62, 0.4, 0.4, TEJA_ROJA, BLANCO);
        m.quad(
            v3(c0.x + 0.7, 0.05, c1.y + 0.03),
            v3(c0.x + 1.6, 0.05, c1.y + 0.03),
            v3(c0.x + 1.6, 2.1, c1.y + 0.03),
            v3(c0.x + 0.7, 2.1, c1.y + 0.03),
            pinta(0x6b4a33, 0.6, Mat::Madera),
        );
        m.quad(
            v3(c0.x + 2.3, 0.05, c1.y + 0.03),
            v3(c0.x + 3.2, 0.05, c1.y + 0.03),
            v3(c0.x + 3.2, 2.1, c1.y + 0.03),
            v3(c0.x + 2.3, 2.1, c1.y + 0.03),
            pinta(0x6b4a33, 0.6, Mat::Madera),
        );
    });
}

/// Torre de juegos: dos plataformas con techo de colores, túnel y resbaladeros.
fn juegos(m: &mut Malla) {
    m.en(M4::coloca(CIRCULO.y(0.0) + v3(-1.0, 0.0, 0.5), -0.5, 1.0), |m| {
        for (x, h, techo, techo2) in [(-2.4f32, 1.5f32, AMARILLO, AZUL), (2.6, 1.2, ROJO, VERDE)] {
            for (dx, dz) in [(-0.75f32, -0.75f32), (0.75, -0.75), (0.75, 0.75), (-0.75, 0.75)] {
                m.cilindro(v3(x + dx, 0.0, dz), v3(x + dx, h + 2.0, dz), 0.06, 0.06, 8, if x < 0.0 { ROJO } else { AZUL });
            }
            m.caja(v3(x - 0.85, h - 0.08, -0.85), v3(x + 0.85, h, 0.85), pinta(0x8c8f92, 0.6, Mat::Metal));
            for (a, b) in [(v3(x - 0.75, h, -0.77), v3(x + 0.75, h + 0.75, -0.72)), (v3(x - 0.75, h, 0.72), v3(x - 0.3, h + 0.75, 0.77))] {
                m.caja(a, b, if x < 0.0 { AZUL } else { AMARILLO });
            }
            // Techo piramidal en dos colores.
            let (y0, y1, r) = (h + 1.95, h + 3.0, 1.1);
            let c = v3(x, y1, 0.0);
            let e = [v3(x - r, y0, r), v3(x + r, y0, r), v3(x + r, y0, -r), v3(x - r, y0, -r)];
            for i in 0..4 {
                m.triangulo(e[i], e[(i + 1) % 4], c, if i % 2 == 0 { techo } else { techo2 });
                m.triangulo(e[(i + 1) % 4] - v3(0.0, 0.03, 0.0), e[i] - v3(0.0, 0.03, 0.0), c - v3(0.0, 0.1, 0.0), techo.tono(0.7));
            }
        }
        // Túnel que une las torres.
        let n = 16;
        let tubo: Vec<V3> = (0..=6).map(|i| v3(mezcla(-1.55, 1.75, i as f32 / 6.0), mezcla(2.0, 1.75, i as f32 / 6.0), 0.0)).collect();
        m.tubo(&tubo, &[0.46; 7], n, AZUL, false);
        // Resbaladeros: canal curvo.
        for (o, d, h, k) in [(v3(-3.25, 0.0, 0.0), v3(-1.0, 0.0, 0.0), 1.5f32, ROJO), (v3(2.6, 0.0, 0.85), v3(0.0, 0.0, 1.0), 1.2, AMARILLO)] {
            let l = d.cross(V3::ARRIBA);
            let largo = h * 1.9;
            let p = |t: f32| o + d * (largo * t) + v3(0.0, h * (1.0 - suave(0.0, 1.0, t * 0.96)) + 0.12, 0.0);
            for i in 0..10 {
                let (a, b) = (p(i as f32 / 10.0), p((i + 1) as f32 / 10.0));
                let w = l * 0.32;
                m.quad(a - w, a + w, b + w, b - w, k);
                m.quad(a + w, a - w, b - w, b + w, k.tono(0.7));
                for s in [-1.0f32, 1.0] {
                    let (a, b) = (a + w * s, b + w * s);
                    let u = v3(0.0, 0.22, 0.0);
                    m.quad(a, b, b + u, a + u, k);
                    m.quad(b, a, a + u, b + u, k);
                }
            }
        }
        // Escalera.
        for i in 0..5 {
            let t = i as f32 / 5.0;
            m.caja(v3(-2.9, 0.18 + t * 1.3, -0.95 - (1.0 - t) * 1.0), v3(-1.9, 0.24 + t * 1.3, -0.72 - (1.0 - t) * 1.0), pinta(0x8c8f92, 0.6, Mat::Metal));
        }
    });
}

/// Columpios de dos asientos. `t` mueve los asientos; la escena los deja quietos.
fn columpio(m: &mut Malla, p: V2, giro: f32, k: Pinta, k2: Pinta) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        let (w, h) = (1.75, 2.35);
        for x in [-w, w] {
            for z in [-0.75f32, 0.75] {
                m.cilindro(v3(x, 0.0, z), v3(x * 0.96, h, z * 0.12), 0.055, 0.055, 8, k);
            }
        }
        m.cilindro(v3(-w - 0.05, h, 0.0), v3(w + 0.05, h, 0.0), 0.06, 0.06, 8, k2);
        for x in [-0.8f32, 0.8] {
            for dx in [-0.22f32, 0.22] {
                m.cilindro(v3(x + dx, 0.55, 0.0), v3(x + dx, h, 0.0), 0.012, 0.012, 4, NEGRO);
            }
            m.caja(v3(x - 0.27, 0.5, -0.12), v3(x + 0.27, 0.55, 0.12), NEGRO);
        }
    });
}

fn banca(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        let tabla = pinta(0x3c4a3e, 0.5, Mat::Metal);
        for i in 0..3 {
            let z = -0.16 + i as f32 * 0.15;
            m.caja(v3(-0.75, 0.43, z), v3(0.75, 0.47, z + 0.11), tabla);
        }
        for i in 0..3 {
            let y = 0.56 + i as f32 * 0.14;
            m.caja(v3(-0.75, y, -0.27 - i as f32 * 0.025), v3(0.75, y + 0.1, -0.24 - i as f32 * 0.025), tabla);
        }
        for x in [-0.62f32, 0.62] {
            m.caja(v3(x - 0.03, 0.0, -0.28), v3(x + 0.03, 0.44, -0.22), NEGRO);
            m.caja(v3(x - 0.03, 0.0, 0.2), v3(x + 0.03, 0.44, 0.26), NEGRO);
            m.caja(v3(x - 0.03, 0.40, -0.3), v3(x + 0.03, 0.44, 0.28), NEGRO);
            m.caja(v3(x - 0.03, 0.44, -0.33), v3(x + 0.03, 0.98, -0.27), NEGRO);
        }
    });
}

fn porteria(m: &mut Malla, p: V2, giro: f32) {
    m.en(M4::coloca(suelo(p), giro, 1.0), |m| {
        for x in [-1.3f32, 1.3] {
            m.cilindro(v3(x, 0.0, 0.0), v3(x, 1.5, 0.0), 0.05, 0.05, 8, BLANCO);
            m.cilindro(v3(x, 0.05, -0.9), v3(x, 1.5, 0.0), 0.03, 0.03, 6, BLANCO);
            m.cilindro(v3(x, 0.05, -0.9), v3(x, 0.05, 0.0), 0.03, 0.03, 6, BLANCO);
        }
        m.cilindro(v3(-1.3, 1.5, 0.0), v3(1.3, 1.5, 0.0), 0.05, 0.05, 8, BLANCO);
        m.cilindro(v3(-1.3, 0.05, -0.9), v3(1.3, 0.05, -0.9), 0.03, 0.03, 6, BLANCO);
    });
}

/// Aro de concreto con un arbolito.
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

/// Todo lo fijo del parque principal y los parques pequeños.
pub fn parque() -> Malla {
    let mut m = Malla::new();
    gradas(&mut m);
    kiosco(&mut m);
    pabellon(&mut m);
    juegos(&mut m);
    columpio(&mut m, CIRCULO + v2(-7.5, -6.0), 0.7, ROJO, AMARILLO);
    columpio(&mut m, CIRCULO + v2(7.0, 6.5), -0.9, AZUL, AZUL);
    columpio(&mut m, v2(183.5, -49.0), 0.4, AMARILLO, AMARILLO);
    columpio(&mut m, v2(31.0, 112.0), 0.2, AZUL, AMARILLO);
    columpio(&mut m, v2(-164.0, -26.0), 1.4, AMARILLO, AMARILLO);
    // Bancas alrededor del círculo, mirando al centro.
    for i in 0..7 {
        let a = i as f32 / 7.0 * TAU + 0.1;
        let d = v2(a.cos(), a.sin());
        banca(&mut m, CIRCULO + d * (CIRCULO_R + 2.7), (-d.x).atan2(-d.y));
    }
    banca(&mut m, v2(147.0, -39.0), 2.8);
    banca(&mut m, v2(18.0, 100.0), 0.4);
    banca(&mut m, v2(33.5, 101.6), -0.4);
    porteria(&mut m, v2(220.5, -50.0), -1.15);
    porteria(&mut m, v2(236.5, -84.0), 2.0);
    jardinera(&mut m, JARDINERA, 4.6, CONCRETO.tono(1.12), 0.42);
    jardinera(&mut m, v2(26.0, 97.5), 3.2, CONCRETO.tono(1.05), 0.32);
    jardinera(&mut m, v2(131.0, 125.0), 3.4, pinta(0xe0b02e, 0.6, Mat::Pintura), 0.25);
    // Letrero de piedra bajo del pabellón y basureros.
    for p in [v2(174.0, -58.5), v2(203.5, -45.5), v2(171.8, -104.0)] {
        m.torno(suelo(p), &[(0.0, 0.0), (0.22, 0.0), (0.26, 0.75), (0.24, 0.78), (0.0, 0.7)], 12, VERDE.tono(0.7));
    }
    m
}

/// Poste de concreto con base amarilla y brazo de lámpara hacia +z. La luminaria queda a 7.4 m.
pub fn poste() -> Malla {
    let mut m = Malla::new();
    m.tubo(&[v3(0.0, -0.1, 0.0), v3(0.0, 1.5, 0.0)], &[0.155, 0.145], 9, pinta(0xe2a92b, 0.7, Mat::Pintura), false);
    m.tubo(&[v3(0.0, 1.5, 0.0), v3(0.0, 8.6, 0.0)], &[0.145, 0.09], 9, pinta(0xbdb9ae, 0.9, Mat::Concreto), true);
    m.tubo(&[v3(0.0, 7.0, 0.05), v3(0.0, 7.45, 0.9), v3(0.0, 7.55, 1.8)], &[0.035, 0.032, 0.03], 6, pinta(0x9ea3a5, 0.4, Mat::Metal), false);
    m.caja(v3(-0.12, 7.5, 1.7), v3(0.12, 7.6, 2.35), pinta(0x8d9294, 0.4, Mat::Metal));
    m.quad(v3(-0.09, 7.49, 1.8), v3(0.09, 7.49, 1.8), v3(0.09, 7.49, 2.3), v3(-0.09, 7.49, 2.3), pinta(0xfff0d0, 0.2, Mat::Luz).con_luz(255));
    m
}

/// Farol bajo del parque.
pub fn farol() -> Malla {
    let mut m = Malla::new();
    m.torno(V3::CERO, &[(0.14, 0.0), (0.14, 0.12), (0.05, 0.2), (0.045, 2.7), (0.10, 2.78), (0.0, 2.8)], 10, NEGRO);
    m.torno(v3(0.0, 2.8, 0.0), &[(0.0, 0.0), (0.10, 0.02), (0.16, 0.16), (0.14, 0.30), (0.0, 0.32)], 12, pinta(0xffe3b4, 0.2, Mat::Luz).con_luz(255));
    m.torno(v3(0.0, 3.1, 0.0), &[(0.19, 0.0), (0.12, 0.09), (0.0, 0.13)], 12, NEGRO);
    m
}

/// Rampa azul de esquina.
pub fn rampa() -> Malla {
    let mut m = Malla::new();
    m.quad(v3(-0.75, 0.03, 0.7), v3(0.75, 0.03, 0.7), v3(0.75, 0.035, -0.7), v3(-0.75, 0.035, -0.7), pinta(0x2f7fd0, 0.8, Mat::Pintura));
    m
}

/// El pórtico: losa oscura con el rótulo, caseta al centro y rejas abiertas. Mira al sur (+z).
pub fn portico() -> Malla {
    let mut m = Malla::new();
    let giro = -0.03;
    m.m = M4::coloca(PORTICO.y(0.0), giro, 1.0);
    let azul_noche = pinta(0x141b26, 0.32, Mat::Metal);
    let gris = pinta(0xa9aaa6, 0.9, Mat::Piedra);
    let (a, z0, z1) = (11.2, -3.6, 3.6);
    let (y0, y1) = (5.05, 6.55);
    // Losa: cielo claro por debajo, lámina por encima, fascia oscura.
    m.quad(v3(-a, y0, z0), v3(a, y0, z0), v3(a, y0, z1), v3(-a, y0, z1), pinta(0xece6d8, 0.85, Mat::Pintura));
    for i in 0..5 {
        for z in [-1.8f32, 1.8] {
            let x = -8.4 + i as f32 * 4.2;
            m.quad(
                v3(x - 0.14, y0 - 0.01, z - 0.14),
                v3(x + 0.14, y0 - 0.01, z - 0.14),
                v3(x + 0.14, y0 - 0.01, z + 0.14),
                v3(x - 0.14, y0 - 0.01, z + 0.14),
                pinta(0xfff1d6, 0.2, Mat::Luz).con_luz(255),
            );
        }
    }
    m.quad(
        v3(-a + 0.2, y1 - 0.35, z1 - 0.2),
        v3(a - 0.2, y1 - 0.35, z1 - 0.2),
        v3(a - 0.2, y1 - 0.12, z0 + 0.2),
        v3(-a + 0.2, y1 - 0.12, z0 + 0.2),
        pinta(0xc3c9cc, 0.4, Mat::Lamina),
    );
    for (p, q) in [
        (v3(-a, y0, z1 - 0.22), v3(a, y1, z1)),
        (v3(-a, y0, z0), v3(a, y1, z0 + 0.22)),
        (v3(-a, y0, z0 + 0.22), v3(-a + 0.22, y1, z1 - 0.22)),
        (v3(a - 0.22, y0, z0 + 0.22), v3(a, y1, z1 - 0.22)),
    ] {
        m.caja(p, q, azul_noche);
    }
    // Muros de los extremos.
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = if s < 0.0 { (-a + 0.1, -a + 0.75) } else { (a - 0.75, a - 0.1) };
        m.caja_caras(v3(x0, 0.0, z0 + 0.3), v3(x1, y0, z1 - 0.3), gris, 0b110011);
        // Puerta peatonal de reja.
        let xr = s * (a - 1.75);
        reja(&mut m, v3(xr, 0.0, 0.4), 1.9, 2.5, 0.0);
    }
    // Caseta.
    let (cx, cz) = (1.45, 1.9);
    m.caja_caras(v3(-cx, 0.0, -cz), v3(cx, 1.05, cz), gris.tono(1.08), 0b110111);
    for (x, z) in [(-cx, -cz), (cx - 0.3, -cz), (-cx, cz - 0.3), (cx - 0.3, cz - 0.3)] {
        m.caja_caras(v3(x, 1.05, z), v3(x + 0.3, 2.75, z + 0.3), gris.tono(1.08), 0b110011);
    }
    let vidrio = pinta(0xffdcae, 0.06, Mat::Vidrio).con_luz(150);
    m.caja_caras(v3(-cx + 0.1, 1.05, -cz + 0.1), v3(cx - 0.1, 2.75, cz - 0.1), vidrio, 0b110011);
    m.caja(v3(-cx - 0.05, 2.7, -cz - 0.05), v3(cx + 0.05, 2.9, cz + 0.05), NEGRO);
    m.caja_caras(v3(-cx - 0.03, 2.9, -cz - 0.03), v3(cx + 0.03, 3.75, cz + 0.03), pinta(0xb0633a, 0.6, Mat::Madera), 0b110011);
    m.caja(v3(-cx - 0.12, 3.75, -cz - 0.12), v3(cx + 0.12, 3.95, cz + 0.12), pinta(0xeae2d0, 0.8, Mat::Pintura));
    for (x, z) in [(-1.0f32, -1.4f32), (1.0, -1.4), (-1.0, 1.4), (1.0, 1.4)] {
        m.caja_caras(v3(x - 0.07, 3.95, z - 0.07), v3(x + 0.07, y0, z + 0.07), NEGRO, 0b110011);
    }
    // Isla de la caseta.
    let isla = [v2(-1.75, 2.6), v2(-1.2, 4.4), v2(0.0, 5.0), v2(1.2, 4.4), v2(1.75, 2.6), v2(1.75, -3.2), v2(-1.75, -3.2)];
    m.prisma(&isla, -0.05, 0.16, pinta(0xe0b02e, 0.7, Mat::Pintura), CONCRETO);
    // Rejas abiertas hacia adentro.
    for s in [-1.0f32, 1.0] {
        reja(&mut m, v3(s * 9.9, 0.0, -5.4), 3.7, 2.7, PI * 0.5);
        reja(&mut m, v3(s * 2.1, 0.0, -5.4), 3.7, 2.7, PI * 0.5);
    }
    // Rótulo. El sombreador recorta las letras de la textura del logotipo.
    let alto = 0.86;
    let ancho = alto * rotulo::ASPECTO;
    let (rx, ry, rz) = (-2.2, y0 + 0.32, z1 + 0.05);
    let k = pinta(0xffffff, 0.4, Mat::Rotulo).con_luz(210);
    letrero(&mut m, v3(rx, ry, rz), ancho, alto, [0.0, 0.0, 1.0, 0.8], k);
    letrero(&mut m, v3(-8.6, ry + 0.24, rz), 5.2, 5.2 / rotulo::ASPECTO_RESIDENCIAL, [0.0, 0.86, 1.0, 1.0], k);
    m
}

fn letrero(m: &mut Malla, o: V3, w: f32, h: f32, uv: [f32; 4], k: Pinta) {
    let n = v3(0.0, 0.0, 1.0);
    let i = [
        m.vert(o, n, v2(uv[0], uv[1]), k, 1.0),
        m.vert(o + v3(w, 0.0, 0.0), n, v2(uv[2], uv[1]), k, 1.0),
        m.vert(o + v3(w, h, 0.0), n, v2(uv[2], uv[3]), k, 1.0),
        m.vert(o + v3(0.0, h, 0.0), n, v2(uv[0], uv[3]), k, 1.0),
    ];
    m.tri(i[0], i[1], i[2]);
    m.tri(i[0], i[2], i[3]);
}

fn reja(m: &mut Malla, c: V3, w: f32, h: f32, giro: f32) {
    m.en(M4::coloca(c, giro, 1.0), |m| {
        let a = w * 0.5;
        for y in [0.18, h * 0.5, h] {
            m.caja(v3(-a, y - 0.04, -0.03), v3(a, y + 0.04, 0.03), NEGRO);
        }
        let n = (w / 0.17) as i32;
        for i in 0..=n {
            let x = -a + w * i as f32 / n as f32;
            m.caja_caras(v3(x - 0.022, 0.1, -0.022), v3(x + 0.022, h + 0.05, 0.022), NEGRO, 0b110111);
        }
    });
}

/// Dónde van las plumas de la entrada y hacia dónde se extienden.
pub const PLUMAS: [(V3, f32); 2] = [(v3(PORTICO.x - 2.4, 0.0, PORTICO.y + 1.2), PI), (v3(PORTICO.x + 2.4, 0.0, PORTICO.y + 1.2), 0.0)];

/// Pluma de la entrada, acostada hacia +x desde su base. La escena la levanta cuando pasa un vehículo.
pub fn pluma() -> (Malla, Malla) {
    let mut base = Malla::new();
    base.caja_caras(v3(-0.17, 0.0, -0.2), v3(0.17, 1.05, 0.2), pinta(0xe8e6df, 0.5, Mat::Metal), 0b110111);
    let mut brazo = Malla::new();
    let n = 9;
    for i in 0..n {
        let k = if i % 2 == 0 { pinta(0xf4f2ec, 0.5, Mat::Metal) } else { ROJO };
        let w = 3.9 / n as f32;
        brazo.caja(v3(0.1 + i as f32 * w, -0.05, -0.04), v3(0.1 + (i + 1) as f32 * w, 0.05, 0.04), k);
    }
    (base, brazo)
}

/// Jardineras del bulevar de entrada: bordillo y tierra. Las plantas van en `arbustos`.
pub fn jardineras_avenida() -> Malla {
    let mut m = Malla::new();
    for (a, b, w) in JARDINERAS_AVENIDA {
        let u = (b - a).norm();
        let n = u.perp();
        let mut c = Vec::new();
        for i in 0..=8 {
            let t = PI * i as f32 / 8.0;
            c.push(b - n * (w * t.cos()) + u * (w * t.sin()));
        }
        for i in 0..=8 {
            let t = PI * i as f32 / 8.0;
            c.push(a + n * (w * t.cos()) - u * (w * t.sin()));
        }
        // Orden contrario al reloj visto desde arriba (z hacia el sur).
        let area: f32 = (0..c.len()).map(|i| c[i].cruz(c[(i + 1) % c.len()])).sum();
        if area > 0.0 {
            c.reverse();
        }
        m.prisma(&c, -0.05, 0.2, CONCRETO.tono(1.05), pinta(0x6d5a43, 1.0, Mat::Tierra));
    }
    m
}

/// Setos y flores de las áreas comunes: (verdes, flores). El tamaño es el ancho en metros.
pub fn arbustos() -> (Vec<Copia>, Vec<Copia>) {
    let mut az = Azar::new(77);
    let (mut v, mut f) = (Vec::new(), Vec::new());
    let mut pon = |az: &mut Azar, p: V3, tam: f32, t: [f32; 3]| {
        let k = az.en(0.85, 1.15);
        v.push(Copia { p, giro: az.en(0.0, TAU), tam, tinte: [t[0] * k, t[1] * k, t[2] * k], orden: 0.0 });
    };
    let flor = |az: &mut Azar| az.de(&[[1.0, 0.22, 0.10], [1.0, 0.46, 0.06], [1.0, 0.72, 0.12], [0.95, 0.16, 0.34], [0.98, 0.95, 0.90], [0.72, 0.38, 0.90]]);
    for (a, b, w) in JARDINERAS_AVENIDA {
        let u = (b - a).norm();
        let n = u.perp();
        let largo = (b - a).len();
        let mut t = 0.0;
        while t < largo {
            for s in [-1.0f32, 1.0] {
                let e = az.en(0.62, 0.82);
                pon(&mut az, (a + u * t + n * (s * (w - 0.40))).y(0.12), e, [1.25, 1.15, 0.55]);
            }
            t += 0.42;
        }
        let mut t = 0.5;
        while t < largo - 0.3 {
            for s in [-1.0f32, 0.0, 1.0] {
                if w > 1.5 || s == 0.0 {
                    let p = (a + u * t + n * (s * (w - 1.05).max(0.0) * 0.8)).y(0.12);
                    let c = flor(&mut az);
                    f.push(Copia { p, giro: az.en(0.0, TAU), tam: az.en(0.5, 0.72), tinte: c, orden: 0.0 });
                }
            }
            t += az.en(0.5, 0.8);
        }
    }
    // Setos a los lados del pórtico en lugar de muros: la maqueta no muestra cómo está cerrado el terreno.
    for s in [-1.0f32, 1.0] {
        for i in 0..26 {
            let x = s * (12.0 + i as f32 * 0.78);
            let e = az.en(1.5, 1.9);
            pon(&mut az, PORTICO.y(-0.1) + v3(x, 0.0, 0.5 - i as f32 * 0.05), e, [0.78, 0.92, 0.70]);
        }
    }
    for i in 0..5 {
        let c = flor(&mut az);
        f.push(Copia { p: PORTICO.y(0.1) + v3(-0.8 + i as f32 * 0.4, 0.0, 3.75), giro: i as f32, tam: 0.6, tinte: c, orden: 0.0 });
    }
    // Macizos alrededor del kiosco, el pabellón y la plazoleta.
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU + 0.12;
        let p = KIOSCO + v2(a.cos(), a.sin()) * 5.0;
        if dist_sendero(p) > 0.7 {
            let e = az.en(0.7, 1.0);
            pon(&mut az, p.y(-0.05), e, [0.95, 1.0, 0.75]);
        }
    }
    for i in 0..26 {
        let a = i as f32 / 26.0 * TAU;
        let p = PLAZOLETA + v2(a.cos(), a.sin()) * (PLAZOLETA_R + 1.0);
        let d = p - PLAZOLETA;
        if dist_sendero(p) > 0.5 && d.norm().dot(eje_gradas()) < 0.42 {
            let c = flor(&mut az);
            f.push(Copia { p: suelo(p), giro: a, tam: az.en(0.5, 0.8), tinte: c, orden: 0.0 });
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
        let (b, br) = pluma();
        for (n, m) in [
            ("parque", parque()),
            ("poste", poste()),
            ("farol", farol()),
            ("portico", portico()),
            ("jardineras", jardineras_avenida()),
            ("base", b),
            ("brazo", br),
            ("auto0", auto(0)),
            ("auto1", auto(1)),
            ("auto2", auto(2)),
            ("rampa", rampa()),
            ("pez", pez()),
            ("ave", ave()),
        ] {
            println!("{n}: {} vértices, {} triángulos", m.v.len(), m.i.len() / 3);
            assert!(!m.v.is_empty());
            assert!(m.i.iter().all(|i| (*i as usize) < m.v.len()));
            assert!(m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite())));
        }
    }
}
