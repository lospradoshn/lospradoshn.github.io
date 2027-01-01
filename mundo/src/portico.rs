//! La entrada: pórtico, caseta, portones, trancas y las jardineras de la avenida.
//!
//! En el marco del pórtico, x va hacia el este y z hacia afuera (sur). Se entra por el este y se sale por el oeste.
//! Cada carril tiene un portón de dos hojas: la que va junto a la caseta queda cerrada y por la otra mitad se pasa.

use crate::casas::Copia;
use crate::lindero::Piezas;
use crate::malla::*;
use crate::mates::*;
use crate::rotulo;
use crate::trazado::*;

const CONCRETO: Pinta = pinta(0xc9c4b7, 0.9, Mat::Concreto);
const NEGRO: Pinta = pinta(0x1f2226, 0.45, Mat::Metal);
const GRIS: Pinta = pinta(0xa9aaa7, 0.85, Mat::Piedra);

/// Medias medidas de la caseta.
pub const CASETA: V2 = v2(1.5, 2.0);
/// Línea de los portones y de cada tranca: la tranca siempre va antes que el portón, según para dónde se maneja.
const Z_PORTON: f32 = -0.5;
const Z_TRANCA: [f32; 2] = [-2.6, 1.7];
/// Hoja junto a la caseta: de dónde a dónde cierra.
pub const HOJA: (f32, f32) = (1.58, 4.68);
/// Borde de la calzada del lado de afuera: ahí va la bisagra de la otra hoja.
pub const ORILLA: f32 = 8.1;

/// Reja de barrotes de `a` a `b` (en planta), con doble riel arriba y abajo.
fn reja(m: &mut Malla, a: V2, b: V2, h: f32) {
    let w = (b - a).len();
    let u = (b - a) / w;
    m.en(M4::coloca(a.y(0.0), (-u.y).atan2(u.x), 1.0), |m| {
        for y in [0.10, 0.34, h - 0.24, h - 0.03] {
            m.caja(v3(0.0, y - 0.03, -0.025), v3(w, y + 0.03, 0.025), NEGRO);
        }
        for x in [0.03, w - 0.03] {
            m.caja_caras(v3(x - 0.035, 0.07, -0.035), v3(x + 0.035, h, 0.035), NEGRO, 0b110111);
        }
        let n = (w / 0.155) as i32;
        for i in 1..n {
            let x = w * i as f32 / n as f32;
            m.caja_caras(v3(x - 0.017, 0.10, -0.017), v3(x + 0.017, h - 0.04, 0.017), NEGRO, 0b110011);
        }
    });
}

fn ventana(m: &mut Malla, c: V3, n: V3, w: f32, h: f32) {
    let u = V3::ARRIBA.cross(n);
    m.en(M4::ejes(u, V3::ARRIBA, n, c), |m| {
        let (a, b) = (w * 0.5, h * 0.5);
        m.quad(v3(-a, -b, 0.02), v3(a, -b, 0.02), v3(a, b, 0.02), v3(-a, b, 0.02), pinta(0xffdcae, 0.06, Mat::Vidrio).con_luz(170));
        for (p, q) in [
            (v3(-a - 0.06, -b - 0.06, 0.0), v3(-a, b + 0.06, 0.06)),
            (v3(a, -b - 0.06, 0.0), v3(a + 0.06, b + 0.06, 0.06)),
            (v3(-a, b, 0.0), v3(a, b + 0.06, 0.06)),
            (v3(-a, -b - 0.06, 0.0), v3(a, -b, 0.06)),
        ] {
            m.caja_caras(p, q, NEGRO, 0b011111);
        }
    });
}

/// Caseta: cuerpo de porcelanato gris, tablilla de madera entre dos franjas negras y cornisa clara.
fn caseta(m: &mut Malla) {
    let (a, b) = (CASETA.x, CASETA.y);
    m.caja_caras(v3(-a, 0.0, -b), v3(a, 2.57, b), GRIS.tono(1.04), 0b110011);
    m.caja(v3(-a - 0.05, 2.57, -b - 0.05), v3(a + 0.05, 2.77, b + 0.05), NEGRO);
    // Tablilla: cada tabla sale un poco, para que se marque la sombra.
    for i in 0..8 {
        let y = 2.77 + i as f32 * 0.12;
        m.caja_caras(
            v3(-a - 0.03, y + 0.012, -b - 0.03),
            v3(a + 0.03, y + 0.112, b + 0.03),
            pinta(0xa4532f, 0.6, Mat::Madera).tono(if i % 2 == 0 { 1.0 } else { 1.07 }),
            0b110111,
        );
    }
    m.caja_caras(v3(-a, 2.77, -b), v3(a, 3.73, b), pinta(0x4a2413, 0.8, Mat::Madera), 0b110011);
    m.caja(v3(-a - 0.05, 3.73, -b - 0.05), v3(a + 0.05, 3.88, b + 0.05), NEGRO);
    m.caja(v3(-a - 0.13, 3.88, -b - 0.13), v3(a + 0.13, 4.05, b + 0.13), pinta(0xe9e1cf, 0.8, Mat::Pintura));
    for (x, z) in [(-1.1f32, -1.5f32), (1.1, -1.5), (-1.1, 1.5), (1.1, 1.5)] {
        m.caja_caras(v3(x - 0.07, 4.05, z - 0.07), v3(x + 0.07, ALTO_LOSA, z + 0.07), NEGRO, 0b110011);
    }
    // Del lado de adentro, la puerta y una ventana; a los costados y al frente, ventanas hacia los carriles.
    let adentro = v3(0.0, 0.0, -1.0);
    m.en(M4::ejes(v3(-1.0, 0.0, 0.0), V3::ARRIBA, adentro, v3(0.74, 0.16, -b)), |m| {
        m.quad(v3(-0.46, 0.0, 0.02), v3(0.46, 0.0, 0.02), v3(0.46, 2.02, 0.02), v3(-0.46, 2.02, 0.02), pinta(0x15181b, 0.25, Mat::Metal));
        for (p, q) in [(v3(-0.52, 0.0, 0.0), v3(-0.46, 2.08, 0.05)), (v3(0.46, 0.0, 0.0), v3(0.52, 2.08, 0.05)), (v3(-0.46, 2.02, 0.0), v3(0.46, 2.08, 0.05))] {
            m.caja_caras(p, q, NEGRO, 0b011111);
        }
    });
    ventana(m, v3(-0.62, 1.68, -b), adentro, 1.22, 1.0);
    ventana(m, v3(0.0, 1.68, b), v3(0.0, 0.0, 1.0), 1.9, 1.0);
    for s in [-1.0f32, 1.0] {
        ventana(m, v3(a * s, 1.62, 0.9), v3(s, 0.0, 0.0), 1.1, 1.1);
        ventana(m, v3(a * s, 1.62, -1.55), v3(s, 0.0, 0.0), 0.34, 1.5);
    }
}

/// Altura de la cara de abajo y de arriba de la losa.
pub const ALTO_LOSA: f32 = 4.75;
const LOSA_ARRIBA: f32 = 6.25;

/// Túmulo de hule negro y amarillo de `a` a `b`.
pub fn tumulo(m: &mut Malla, a: V2, b: V2) {
    let w = (b - a).len();
    let u = (b - a) / w;
    m.en(M4::coloca(a.y(0.0), (-u.y).atan2(u.x), 1.0), |m| {
        let n = (w / 0.25).round() as i32;
        for i in 0..n {
            let (x0, x1) = (w * i as f32 / n as f32, w * (i + 1) as f32 / n as f32);
            let k = if i % 2 == 0 { pinta(0x1c1c1d, 0.8, Mat::Mate) } else { pinta(0xe3ac1c, 0.7, Mat::Mate) };
            let (p, q) = (v3(x0, 0.0, 0.0), v3(x1, 0.0, 0.0));
            let d = |z: f32, y: f32| v3(0.0, y, z);
            // Lomo en tres caras.
            m.quad(p + d(0.19, 0.012), q + d(0.19, 0.012), q + d(0.08, 0.062), p + d(0.08, 0.062), k);
            m.quad(p + d(0.08, 0.062), q + d(0.08, 0.062), q + d(-0.08, 0.062), p + d(-0.08, 0.062), k);
            m.quad(p + d(-0.08, 0.062), q + d(-0.08, 0.062), q + d(-0.19, 0.012), p + d(-0.19, 0.012), k);
        }
    });
}

/// Cuadro plano con una parte de una textura. `o` es la esquina de abajo a la izquierda; mira a +z.
pub fn letrero(m: &mut Malla, o: V3, w: f32, h: f32, uv: [f32; 4], k: Pinta) {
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

/// El pórtico completo: losa oscura con el rótulo, muros de los extremos, caseta al centro y portones.
pub fn portico() -> Piezas {
    let mut o = Piezas::new();
    o.en(M4::coloca(PORTICO.y(0.0), PORTICO_GIRO, 1.0), |o| {
        let m = &mut o.m;
        let azul_noche = pinta(0x141b26, 0.32, Mat::Metal);
        let (a, z1) = (PORTICO_M.x, PORTICO_M.y);
        let z0 = -z1;
        let (y0, y1) = (ALTO_LOSA, LOSA_ARRIBA);
        // Losa: cielo claro por debajo, lámina por encima, fascia oscura.
        m.quad(v3(-a, y0, z0), v3(a, y0, z0), v3(a, y0, z1), v3(-a, y0, z1), pinta(0xece6d8, 0.85, Mat::Pintura));
        for i in 0..5 {
            for z in [-2.6f32, 2.6] {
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
        caseta(m);
        // Isla de la caseta, redondeada en las dos puntas.
        let mut isla = Vec::new();
        for (s, z) in [(1.0f32, 2.3f32), (-1.0, -2.3)] {
            for i in 0..=8 {
                let g = PI * i as f32 / 8.0;
                isla.push(v2(-1.72 * g.cos() * s, z + 1.5 * g.sin() * s));
            }
        }
        m.prisma(&isla, -0.05, 0.14, CONCRETO.tono(0.94), CONCRETO);
        for s in [-1.0f32, 1.0] {
            // Muro del extremo y acera peatonal al pie.
            let (x0, x1) = if s < 0.0 { (-a + 0.08, -a + 0.72) } else { (a - 0.72, a - 0.08) };
            m.caja_caras(v3(x0, 0.0, z0 + 0.25), v3(x1, y0, z1 - 0.25), pinta(0xa6a8a8, 0.9, Mat::Concreto), 0b110011);
            let (p, q) = (v3(s * (ORILLA + 0.02), -0.05, z0 - 1.6), v3(s * (a - 0.72), 0.14, z1 + 1.6));
            m.caja_caras(p.min(q), p.max(q), CONCRETO, 0b110111);
            // Portón: hoja cerrada junto a la caseta; la otra, abierta hacia donde se maneja.
            let va = -s;
            reja(m, v2(s * HOJA.0, Z_PORTON), v2(s * HOJA.1, Z_PORTON), 2.55);
            reja(m, v2(s * ORILLA, Z_PORTON), v2(s * (ORILLA + 0.22), Z_PORTON + va * 3.1), 2.55);
            // Puerta peatonal entre la calzada y el muro.
            reja(m, v2(s * (ORILLA + 0.16), Z_PORTON), v2(s * (a - 0.82), Z_PORTON), 2.50);
            for (x, h) in [(1.53f32, 2.62), (ORILLA, 2.7), (a - 0.79, 2.66)] {
                m.caja_caras(v3(s * x - 0.06, 0.0, Z_PORTON - 0.06), v3(s * x + 0.06, h, Z_PORTON + 0.06), NEGRO, 0b110111);
            }
            // Dos túmulos antes de cada tranca.
            for d in [3.4f32, 7.4] {
                let z = s * d;
                tumulo(m, v2(s * 2.0, z), v2(s * (ORILLA - 0.15), z));
            }
        }
        // Rótulo. El sombreador recorta las letras de la textura del logotipo.
        let alto = 0.86;
        let ancho = alto * rotulo::ASPECTO;
        let (rx, ry, rz) = (-2.2, y0 + 0.32, z1 + 0.05);
        let k = pinta(0xffffff, 0.4, Mat::Rotulo).con_luz(210);
        letrero(m, v3(rx, ry, rz), ancho, alto, [0.0, 0.0, 1.0, 0.8], k);
        letrero(m, v3(-8.6, ry + 0.24, rz), 5.2, 5.2 / rotulo::ASPECTO_RESIDENCIAL, [0.0, 0.86, 1.0, 1.0], k);
        bodega(m);
    });
    o
}

/// Cuartito blanco de techo inclinado, pegado al extremo este del pórtico.
fn bodega(m: &mut Malla) {
    let blanco = pinta(0xf0eee6, 0.85, Mat::Pintura);
    let (x0, x1, z0, z1) = (11.5f32, 16.0f32, -5.6f32, -1.6f32);
    let (h0, h1) = (3.05f32, 2.45f32);
    m.quad_ao(v3(x0, 0.0, z1), v3(x1, 0.0, z1), v3(x1, h1, z1), v3(x0, h0, z1), blanco, [0.62, 0.62, 1.0, 1.0]);
    m.quad_ao(v3(x1, 0.0, z0), v3(x0, 0.0, z0), v3(x0, h0, z0), v3(x1, h1, z0), blanco, [0.62, 0.62, 1.0, 1.0]);
    m.quad_ao(v3(x1, 0.0, z1), v3(x1, 0.0, z0), v3(x1, h1, z0), v3(x1, h1, z1), blanco, [0.62, 0.62, 1.0, 1.0]);
    m.quad_ao(v3(x0, 0.0, z0), v3(x0, 0.0, z1), v3(x0, h0, z1), v3(x0, h0, z0), blanco, [0.62, 0.62, 1.0, 1.0]);
    let (e, g) = (0.35, 0.1);
    let y = |x: f32| h0 + (x - x0) * (h1 - h0) / (x1 - x0);
    let (l, r, a, b) = (x0 - 0.1, x1 + e, z0 - e, z1 + e);
    let lam = pinta(0xbfc4c4, 0.45, Mat::Lamina);
    m.quad(v3(l, y(l) + g, b), v3(r, y(r) + g, b), v3(r, y(r) + g, a), v3(l, y(l) + g, a), lam);
    m.quad(v3(l, y(l), a), v3(r, y(r), a), v3(r, y(r), b), v3(l, y(l), b), blanco.tono(0.9));
    for (p, q) in [((l, b), (r, b)), ((r, b), (r, a)), ((r, a), (l, a)), ((l, a), (l, b))] {
        m.quad(v3(p.0, y(p.0), p.1), v3(q.0, y(q.0), q.1), v3(q.0, y(q.0) + g, q.1), v3(p.0, y(p.0) + g, p.1), blanco);
    }
    m.en(M4::ejes(v3(-1.0, 0.0, 0.0), V3::ARRIBA, v3(0.0, 0.0, -1.0), v3(13.1, 0.0, z0)), |m| {
        m.quad(v3(-0.45, 0.02, 0.02), v3(0.45, 0.02, 0.02), v3(0.45, 2.05, 0.02), v3(-0.45, 2.05, 0.02), pinta(0x5d6468, 0.5, Mat::Metal));
    });
    ventana(m, v3(14.9, 1.55, z0), v3(0.0, 0.0, -1.0), 1.0, 0.8);
}

/// Dónde van las trancas y hacia dónde se extienden: nacen del lado de afuera y apuntan a la caseta.
/// La primera es la de salida (oeste); la segunda, la de entrada (este).
pub fn plumas() -> [(V3, f32); 2] {
    [(v2(-ORILLA - 0.42, Z_TRANCA[0]), PORTICO_GIRO), (v2(ORILLA + 0.42, Z_TRANCA[1]), PORTICO_GIRO + PI)].map(|(p, g)| (del_portico(p).y(0.14), g))
}
/// Alto del eje de la tranca y largo del brazo: llega justo hasta la hoja cerrada.
pub const EJE: f32 = 0.88;
pub const BRAZO: f32 = ORILLA + 0.42 - HOJA.1;

/// Base y brazo de la tranca, acostado hacia +x. La escena lo levanta cuando pasa un vehículo.
pub fn pluma() -> (Malla, Malla) {
    let mut base = Malla::new();
    base.caja_caras(v3(-0.16, 0.0, -0.19), v3(0.16, 1.0, 0.19), pinta(0xeceae3, 0.5, Mat::Pintura), 0b110011);
    base.caja_caras(v3(-0.18, 1.0, -0.21), v3(0.18, 1.08, 0.21), NEGRO, 0b111111);
    let mut brazo = Malla::new();
    let n = 9;
    for i in 0..n {
        let k = if i % 2 == 0 { pinta(0xf4f2ec, 0.5, Mat::Mate) } else { pinta(0xc9342b, 0.5, Mat::Mate) };
        let w = (BRAZO - 0.16) / n as f32;
        brazo.caja(v3(0.16 + i as f32 * w, -0.045, -0.24), v3(0.16 + (i + 1) as f32 * w, 0.045, -0.20), k);
    }
    brazo.caja(v3(-0.1, -0.09, -0.25), v3(0.22, 0.09, -0.19), NEGRO);
    (base, brazo)
}

/// Contorno de una jardinera: rectángulo con las puntas redondas, en orden contrario al reloj visto desde arriba.
fn ovalo(a: V2, b: V2, w: f32) -> Vec<V2> {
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
    let area: f32 = (0..c.len()).map(|i| c[i].cruz(c[(i + 1) % c.len()])).sum();
    if area > 0.0 {
        c.reverse();
    }
    c
}

/// Ancho del aviso a los vecinos, y su ancho entre su alto.
pub const AVISO_ANCHO: f32 = 2.2;
pub const AVISO_FORMA: f32 = 1.45;

/// Jardineras de la avenida: bordillo y césped. En la primera, el aviso a los vecinos.
pub fn jardineras() -> Piezas {
    let mut o = Piezas::new();
    for (a, b, w) in JARDINERAS_AVENIDA {
        o.m.prisma(&ovalo(a, b, w), -0.05, 0.18, CONCRETO.tono(1.05), CONCRETO.tono(1.05));
        o.m.prisma(&ovalo(a, b, w - 0.16), 0.0, 0.20, CONCRETO, pinta(0x66763c, 1.0, Mat::Cesped));
    }
    let (a, b, _) = JARDINERAS_AVENIDA[0];
    let c = a.lerp(b, 0.42);
    o.en(M4::coloca(c.y(0.18), PORTICO_GIRO, 1.0), |o| {
        let tubo = pinta(0x8f9698, 0.45, Mat::Metal);
        let (w, h, y) = (AVISO_ANCHO * 0.5, AVISO_ANCHO / AVISO_FORMA, 1.42f32);
        for x in [-w + 0.05, w - 0.05] {
            o.m.caja_caras(v3(x - 0.03, 0.0, -0.05), v3(x + 0.03, y + h - 0.03, 0.0), tubo, 0b110111);
        }
        // Cara con letras hacia la entrada; el reverso, liso.
        letrero(&mut o.m, v3(-w, y, 0.025), 2.0 * w, h, [0.0, 0.0, 1.0, 1.0], pinta(0xe3e4e2, 0.55, Mat::Aviso));
        o.m.caja_caras(v3(-w, y, 0.0), v3(w, y + h, 0.02), pinta(0xb9bcbc, 0.6, Mat::Mate), 0b101111);
    });
    o
}

/// Setos y flores de las jardineras: un anillo de seto en la primera y macizos de flores en la de afuera.
pub fn setos(verdes: &mut Vec<Copia>, flores: &mut Vec<Copia>, az: &mut Azar) {
    for (i, (a, b, w)) in JARDINERAS_AVENIDA.into_iter().enumerate() {
        if i == 1 || i == 2 {
            continue;
        }
        let c = ovalo(a, b, w - 0.50);
        for k in 0..c.len() {
            let (p, q) = (c[k], c[(k + 1) % c.len()]);
            let n = ((q - p).len() / 0.36).ceil() as usize;
            for j in 0..n {
                // El de la entrada, de afuera, es bajito: no tapa la caseta.
                let e = if i == 0 { az.en(0.74, 0.92) } else { az.en(0.44, 0.54) };
                let t = az.en(0.92, 1.15);
                verdes.push(Copia { p: p.lerp(q, j as f32 / n as f32).y(0.14), giro: az.en(0.0, TAU), tam: e, tinte: [1.42 * t, 1.26 * t, 0.50], orden: 0.0 });
            }
        }
        if i == 3 {
            let mut t = 0.4;
            while t < (b - a).len() {
                let p = a + (b - a).norm() * t;
                let c = az.de(&[[1.0, 0.22, 0.10], [1.0, 0.46, 0.06], [1.0, 0.72, 0.12], [0.95, 0.16, 0.34]]);
                flores.push(Copia { p: p.y(0.14), giro: az.en(0.0, TAU), tam: az.en(0.42, 0.56), tinte: c, orden: 0.0 });
                t += 0.7;
            }
        }
    }
}

/// Palmeras chicas de las jardineras largas: un grupito en la punta del sur de cada una.
pub fn palmeras() -> Vec<Copia> {
    let mut az = Azar::new(6);
    JARDINERAS_AVENIDA[1..3]
        .iter()
        .flat_map(|(a, b, _)| [0.03f32, 0.13, 0.25, 0.78].map(|t| a.lerp(*b, t)))
        .map(|p| Copia { p: p.y(0.14), giro: az.en(0.0, TAU), tam: az.en(0.42, 0.52), tinte: [1.0; 3], orden: 0.0 })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Las dos trancas nacen afuera, apuntan a la caseta y dejan el mismo paso que el portón.
    #[test]
    fn las_trancas_van_de_afuera_hacia_la_caseta() {
        for (p, g) in plumas() {
            let punta = p + v3(g.cos(), 0.0, -g.sin()) * BRAZO;
            assert!((punta.xz() - PORTICO).len() < (p.xz() - PORTICO).len() - 3.0, "la tranca en {p:?} apunta hacia afuera");
            let x = (p.xz() - PORTICO).y(0.0).gira_y(-PORTICO_GIRO).x;
            let x2 = (punta.xz() - PORTICO).y(0.0).gira_y(-PORTICO_GIRO).x;
            assert!(x.abs() > ORILLA, "la base queda en la calzada");
            assert!((x2.abs() - HOJA.1).abs() < 0.05, "el brazo no llega a la hoja cerrada: {x2}");
        }
        // Un vehículo de dos metros pasa por la mitad abierta.
        assert!(CARRIL - 1.0 > HOJA.1 && CARRIL + 1.0 < ORILLA);
    }

    #[test]
    fn piezas_sanas() {
        let (b, br) = pluma();
        for (n, m) in [("portico", portico().m), ("jardineras", jardineras().m), ("base", b), ("brazo", br)] {
            println!("{n}: {} vértices, {} triángulos", m.v.len(), m.i.len() / 3);
            assert!(!m.v.is_empty() && m.i.iter().all(|i| (*i as usize) < m.v.len()));
            assert!(m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite())));
        }
        for (a, b, w) in JARDINERAS_AVENIDA {
            for p in [a, b] {
                assert!(dist_calle(p) < -w - 2.5, "jardinera en {p:?}: no deja carril");
            }
        }
    }
}
