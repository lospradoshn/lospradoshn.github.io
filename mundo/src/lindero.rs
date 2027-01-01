//! Lo que separa: el muro perimetral con su cerca, los muritos de los parques, la malla, las cadenas y los cables.
//!
//! El muro sigue el contorno de la residencial y se dibuja igual en todo su largo.

use crate::malla::*;
use crate::mates::*;
use crate::trazado::*;

/// Alto del muro perimetral, sin la cerca.
pub const MURO: f32 = 2.45;
/// Alto de los muritos de los parques.
pub const BARDA: f32 = 0.86;

const BLOQUE: Pinta = pinta(0xb1afa8, 1.0, Mat::Bloque);
const SOLERA: Pinta = pinta(0xbebbb2, 0.95, Mat::Concreto);
const ALAMBRE: Pinta = pinta(0x9aa0a2, 0.5, Mat::Ciclon);

/// Algo tan delgado que de lejos mide menos que un punto: cable, alambre o cadena. El dibujo le da al menos un punto
/// de ancho y lo vuelve transparente en la misma proporción, para que no tiemble.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Hilo {
    pub a: [f32; 3],
    pub ancho: f32,
    pub b: [f32; 3],
    /// 0 negro, 1 blanco.
    pub tono: f32,
}

/// Una obra con sus tres formas de dibujarse: piezas sólidas, hilos y telas de alambre.
#[derive(Default)]
pub struct Piezas {
    pub m: Malla,
    pub hilos: Vec<Hilo>,
    pub telas: Malla,
}

impl Piezas {
    pub fn new() -> Piezas {
        Piezas::default()
    }

    /// Trabaja dentro de otro marco.
    pub fn en(&mut self, t: M4, f: impl FnOnce(&mut Piezas)) {
        let antes = (self.m.m, self.telas.m);
        self.m.m = antes.0 * t;
        self.telas.m = antes.1 * t;
        f(self);
        (self.m.m, self.telas.m) = antes;
    }

    pub fn hilo(&mut self, a: V3, b: V3, ancho: f32, tono: f32) {
        let (a, b) = (self.m.m.punto(a), self.m.m.punto(b));
        self.hilos.push(Hilo { a: a.arr(), ancho, b: b.arr(), tono });
    }

    /// Hilo que cuelga entre dos puntos: `baja` es cuánto se hunde al centro.
    pub fn cuelga(&mut self, a: V3, b: V3, baja: f32, n: usize, ancho: f32, tono: f32) {
        let p = |i: usize| {
            let t = i as f32 / n as f32;
            a.lerp(b, t) - v3(0.0, baja * 4.0 * t * (1.0 - t), 0.0)
        };
        for i in 0..n {
            self.hilo(p(i), p(i + 1), ancho, tono);
        }
    }

    /// Cuadro de alambre tejido, visible por los dos lados.
    fn tela(&mut self, a: V3, b: V3, alto: f32, k: Pinta) {
        let n = (b - a).cross(V3::ARRIBA).norm();
        let h = v3(0.0, alto, 0.0);
        let l = (b - a).len();
        let t = &mut self.telas;
        let i = [t.vert(a, n, v2(0.0, 0.0), k, 1.0), t.vert(b, n, v2(l, 0.0), k, 1.0), t.vert(b + h, n, v2(l, alto), k, 1.0), t.vert(a + h, n, v2(0.0, alto), k, 1.0)];
        t.tri(i[0], i[1], i[2]);
        t.tri(i[0], i[2], i[3]);
    }

    /// Agrega otra obra en el marco actual.
    pub fn pon(&mut self, o: Piezas) {
        self.m.junta(&o.m);
        self.telas.junta(&o.telas);
        for h in o.hilos {
            let p = |a: [f32; 3]| v3(a[0], a[1], a[2]);
            self.hilo(p(h.a), p(h.b), h.ancho, h.tono);
        }
    }
}

/// Pared de bloque entre dos puntos del suelo, con su remate. Devuelve los puntos donde van pilastras.
fn pared(m: &mut Malla, a: V2, b: V2, alto: f32, grueso: f32, cada: f32) -> Vec<V2> {
    let u = (b - a).norm();
    let n = u.perp() * (grueso * 0.5);
    let y = alto - 0.14;
    for s in [1.0f32, -1.0] {
        let (p, q) = if s > 0.0 { (a + n, b + n) } else { (b - n, a - n) };
        m.quad_ao(p.y(-0.1), q.y(-0.1), q.y(y), p.y(y), BLOQUE, [0.58, 0.58, 1.0, 1.0]);
        // Remate un poco más ancho.
        let e = n * 1.22;
        let (p, q) = if s > 0.0 { (a + e, b + e) } else { (b - e, a - e) };
        m.quad(p.y(y), q.y(y), q.y(alto), p.y(alto), SOLERA);
    }
    let e = n * 1.22;
    m.quad((a + e).y(alto), (b + e).y(alto), (b - e).y(alto), (a - e).y(alto), SOLERA.tono(1.06));
    let largo = (b - a).len();
    let k = (largo / cada).round().max(1.0) as usize;
    (0..=k).map(|i| a + u * (largo * i as f32 / k as f32)).collect()
}

fn pilastra(m: &mut Malla, p: V2, u: V2, alto: f32, w: f32) {
    m.en(M4::coloca(p.y(0.0), (-u.y).atan2(u.x), 1.0), |m| {
        m.caja_caras(v3(-w, -0.1, -w * 1.15), v3(w, alto, w * 1.15), SOLERA.tono(0.97), 0b110111);
    });
}

/// Portón de la salida secundaria: dos hojas de lámina verde entre pilares blancos. Arriba sigue la misma cerca del muro.
fn salida(o: &mut Piezas) {
    let (lado, c, m) = SALIDA;
    let u = (CONTORNO[lado + 1] - CONTORNO[lado]).norm();
    let verde = pinta(0x1f4437, 0.45, Mat::Lamina);
    let marco = pinta(0x1a392e, 0.45, Mat::Metal);
    let blanco = pinta(0xe9e8e2, 0.85, Mat::Pintura);
    // En este marco, x sigue el muro y z mira hacia adentro o hacia afuera.
    o.en(M4::coloca(c.y(0.0), (-u.y).atan2(u.x), 1.0), |o| {
        let g = &mut o.m;
        for s in [-1.0f32, 1.0] {
            let x = s * (m + 0.17);
            g.caja_caras(v3(x - 0.17, -0.1, -0.20), v3(x + 0.17, MURO + 0.06, 0.20), blanco, 0b110111);
            // Hoja: lámina por las dos caras, con marco y una luz al centro.
            let (x0, x1) = if s < 0.0 { (-m + 0.05, -0.035) } else { (0.035, m - 0.05) };
            let (y0, y1) = (0.07, MURO - 0.05);
            g.quad(v3(x0, y0, 0.03), v3(x1, y0, 0.03), v3(x1, y1, 0.03), v3(x0, y1, 0.03), verde);
            g.quad(v3(x1, y0, -0.03), v3(x0, y0, -0.03), v3(x0, y1, -0.03), v3(x1, y1, -0.03), verde);
            for (p, q) in [
                (v3(x0, y0, -0.045), v3(x1, y0 + 0.07, 0.045)),
                (v3(x0, y1 - 0.07, -0.045), v3(x1, y1, 0.045)),
                (v3(x0, y0 + 0.07, -0.045), v3(x0 + 0.06, y1 - 0.07, 0.045)),
                (v3(x1 - 0.06, y0 + 0.07, -0.045), v3(x1, y1 - 0.07, 0.045)),
            ] {
                g.caja(p, q, marco);
            }
            for y in [0.45f32, 1.25, 2.05] {
                g.cilindro(v3(s * (m - 0.01), y - 0.09, 0.05), v3(s * (m - 0.01), y + 0.09, 0.05), 0.035, 0.035, 8, marco);
            }
        }
    });
}

/// El muro perimetral por tramos, para no dibujar los que quedan fuera de la vista.
pub fn muro() -> Vec<Piezas> {
    let mut v = Vec::new();
    let n = CONTORNO.len();
    for i in (0..n).filter(|i| *i != HUECO) {
        let (a, b) = (CONTORNO[i], CONTORNO[(i + 1) % n]);
        let partes = ((b - a).len() / 95.0).ceil() as usize;
        for k in 0..partes {
            let (p, q) = (a.lerp(b, k as f32 / partes as f32), a.lerp(b, (k + 1) as f32 / partes as f32));
            let mut o = Piezas::new();
            let u = (q - p).norm();
            // En la salida secundaria la pared se abre y va el portón; la cerca de arriba sigue completa.
            let mut postes = Vec::new();
            if i == SALIDA.0 {
                for (p, q) in [(p, SALIDA.1 - u * (SALIDA.2 + 0.3)), (SALIDA.1 + u * (SALIDA.2 + 0.3), q)] {
                    if (q - p).dot(u) > 0.5 {
                        postes.extend(pared(&mut o.m, p, q, MURO, 0.16, 3.4));
                    }
                }
                salida(&mut o);
                postes.push(SALIDA.1);
            } else {
                postes = pared(&mut o.m, p, q, MURO, 0.16, 3.4);
            }
            for (j, c) in postes.iter().enumerate() {
                if (j > 0 || k == 0) && (i != SALIDA.0 || (*c - SALIDA.1).len() > SALIDA.2 + 0.5) {
                    pilastra(&mut o.m, *c, u, MURO + 0.02, 0.13);
                }
                // Poste de la cerca, apenas inclinado hacia adentro.
                let dentro = u.perp() * 0.10;
                o.hilo(c.y(MURO), (*c + dentro).y(MURO + 0.98), 0.035, 0.34);
            }
            // Serpentina al pie de la cerca y seis hilos encima.
            o.tela(p.y(MURO + 0.01), q.y(MURO + 0.01), 0.40, pinta(0x8d9395, 0.4, Mat::Serpentina));
            let n = ((q - p).len() / 14.0).ceil();
            for j in 0..n as usize {
                let (c, d) = (p.lerp(q, j as f32 / n), p.lerp(q, (j + 1) as f32 / n));
                for h in 0..6 {
                    let y = 0.14 + h as f32 * 0.16;
                    let e = u.perp() * (0.10 * y / 0.98);
                    o.hilo((c + e).y(MURO + y), (d + e).y(MURO + y), 0.006, 0.62);
                }
            }
            v.push(o);
        }
    }
    v
}

/// Murito de bloque que sigue varios puntos. Con `malla`, lleva encima postes y malla ciclón.
pub fn barda(o: &mut Piezas, puntos: &[V2], malla: bool) {
    for w in puntos.windows(2) {
        let (a, b) = (w[0], w[1]);
        let u = (b - a).norm();
        pared(&mut o.m, a, b, BARDA, 0.15, 50.0);
        pilastra(&mut o.m, a, u, BARDA + 0.01, 0.10);
        pilastra(&mut o.m, b, u, BARDA + 0.01, 0.10);
        if malla {
            o.tela(a.y(BARDA), b.y(BARDA), 1.32, ALAMBRE);
            let n = ((b - a).len() / 2.8).round().max(1.0) as usize;
            for i in 0..=n {
                let p = a.lerp(b, i as f32 / n as f32);
                o.hilo(p.y(0.2), p.y(BARDA + 1.42), 0.052, 0.72);
            }
            o.hilo(a.y(BARDA + 1.32), b.y(BARDA + 1.32), 0.012, 0.6);
        }
    }
}

/// Muritos que separan los parques de las parcelas: puntos y si llevan malla.
pub fn bardas() -> Vec<(Vec<V2>, bool)> {
    let solar = |s: &Solar, x: f32| vec![s.p(x, s.v0 + 0.2), s.p(x, s.v1 - 0.2)];
    vec![
        // Entre el parque grande y los lotes de la calle que lo bordea por el sur.
        (vec![v2(121.4, -17.7), v2(140.6, -34.9), v2(179.6, -9.8), v2(179.7, -0.4), v2(189.5, 7.0), v2(182.4, 17.6)], true),
        // Entre el parque grande y los lotes del oeste.
        (vec![v2(107.2, -45.3), v2(128.9, -53.9), v2(125.9, -117.2)], true),
        // Final de los lotes del norte y del este.
        (vec![v2(137.2, -127.6), v2(143.8, -147.5)], true),
        (vec![v2(183.6, 35.7), v2(203.2, 39.6)], true),
        (solar(&SOLAR_ARBOL, -SOLAR_ARBOL.a), false),
        (solar(&SOLAR_ARBOL, SOLAR_ARBOL.a), false),
        (solar(&SOLAR_TORRES, -SOLAR_TORRES.a), false),
        (solar(&SOLAR_TORRES, SOLAR_TORRES.a), false),
        (ESQUINA_SUR[1..].to_vec(), false),
        (ESQUINA_MEDIO[1..].to_vec(), false),
        (vec![FRANJA_OESTE[0], FRANJA_OESTE[3]], false),
        (vec![FRANJA_OESTE[1], FRANJA_OESTE[2]], false),
        (vec![FRANJA_NORTE[3], FRANJA_NORTE[2]], false),
    ]
}

/// Postes cortos con cadena colgando entre ellos, a menos de dos metros uno del otro.
pub fn cadena(o: &mut Piezas, puntos: &[V2]) {
    let k = pinta(0xb9bec0, 0.45, Mat::Metal);
    let mut postes: Vec<V2> = Vec::new();
    for w in puntos.windows(2) {
        let n = ((w[1] - w[0]).len() / 1.9).round().max(1.0) as usize;
        for i in 0..=n {
            let p = w[0].lerp(w[1], i as f32 / n as f32);
            if postes.last().is_none_or(|q| (*q - p).len() > 0.1) {
                postes.push(p);
            }
        }
    }
    for p in &postes {
        o.m.torno(p.y(0.0), &[(0.045, -0.05), (0.045, 0.90)], 8, k);
        o.m.torno(p.y(0.88), &[(0.052, 0.0), (0.052, 0.05), (0.0, 0.065)], 8, pinta(0xf1f0ea, 0.6, Mat::Pintura));
    }
    for w in postes.windows(2) {
        o.cuelga(w[0].y(0.84), w[1].y(0.84), 0.24, 7, 0.022, 0.78);
    }
}

/// Dónde cuelgan cadenas: el frente de los parques con estacionamiento y el parqueo del parque principal.
pub fn cadenas() -> Vec<Vec<V2>> {
    let solar = |s: &Solar, p: [(f32, f32); 3]| p.map(|(x, y)| s.p(x, y)).to_vec();
    vec![
        solar(&SOLAR_ARBOL, [(-9.2, 14.7), (4.3, 14.7), (5.0, 19.2)]),
        solar(&SOLAR_ARBOL, [(9.2, -13.2), (-4.3, -13.2), (-5.0, -17.6)]),
        solar(&SOLAR_TORRES, [(-9.2, 13.4), (4.3, 13.4), (5.0, 17.9)]),
        solar(&SOLAR_TORRES, [(9.2, -14.0), (-2.4, -14.0), (-3.6, -18.4)]),
        vec![v2(-150.2, -27.6), v2(-156.0, -26.0), v2(-157.6, -6.6), v2(-152.6, -4.0)],
        // El parqueo del parque principal queda cerrado: la cadena sale del murito del norte, pasa frente al kiosco grande,
        // retrocede junto a su costado, baja hacia el sur y vuelve hasta el otro murito.
        [(3.95, -9.5), (12.5, -9.5), (12.5, 4.7), (19.5, 4.7), (19.5, 24.5), (4.97, 28.8)].map(|(s, t)| del_parqueo(s, t)).to_vec(),
    ]
}

/// Cables entre los postes de una misma línea: tres arriba, en la cruceta, y uno grueso más abajo.
pub fn cables() -> Vec<Hilo> {
    let mut o = Piezas::new();
    let p = postes();
    for w in p.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = b.p - a.p;
        if a.linea != b.linea || d.len() > 46.0 {
            continue;
        }
        for s in [-1.0f32, 0.0, 1.0] {
            let y = if s == 0.0 { ALTO_CRUCETA + 0.42 } else { ALTO_CRUCETA + 0.16 };
            o.cuelga((a.p + a.hacia * (s * 0.95)).y(y), (b.p + b.hacia * (s * 0.95)).y(y), d.len() * 0.014, 6, 0.013, 0.10);
        }
        o.cuelga((a.p + a.hacia * 0.12).y(6.35), (b.p + b.hacia * 0.12).y(6.35), d.len() * 0.018, 6, 0.032, 0.08);
    }
    o.hilos
}
/// Altura de la cruceta en los postes de luz.
pub const ALTO_CRUCETA: f32 = 8.35;

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_muro_cierra_todo_menos_la_entrada() {
        let v = muro();
        let largo: f32 = (0..CONTORNO.len()).filter(|i| *i != HUECO).map(|i| (CONTORNO[(i + 1) % CONTORNO.len()] - CONTORNO[i]).len()).sum();
        // La pared llega a los dos pilares del portón, y por el hueco no pasa nada más que el portón.
        let (_, c, m) = SALIDA;
        let cerca: Vec<f32> = v.iter().flat_map(|o| &o.m.v).filter(|v| v.m[0] == Mat::Bloque as u8).map(|v| (v2(v.p[0], v.p[2]) - c).len()).collect();
        let d = cerca.iter().copied().fold(1e6f32, f32::min);
        assert!((m..m + 0.5).contains(&d), "la pared empieza a {d} del centro del portón");
        let (mut vertices, mut hilos, mut alambre) = (0, 0, 0.0f32);
        for o in &v {
            vertices += o.m.v.len();
            hilos += o.hilos.len();
            // Los hilos de la cerca recorren cada tramo completo, seis veces.
            alambre += o.hilos.iter().filter(|h| h.ancho < 0.01).map(|h| (v3(h.a[0], h.a[1], h.a[2]) - v3(h.b[0], h.b[1], h.b[2])).len()).sum::<f32>();
        }
        println!("muro {largo:.0} m, {} tramos, {vertices} vértices, {hilos} hilos", v.len());
        assert!((1450.0..1650.0).contains(&largo));
        assert!((alambre / 6.0 - largo).abs() < 2.0, "la cerca mide {} de {largo}", alambre / 6.0);
        assert!(vertices < 20_000);
        // Hacia adentro y hacia afuera se ve la misma pared, con cada cara mirando para su lado.
        for o in &v {
            assert!(o.m.v.iter().all(|v| v.p.iter().all(|c| c.is_finite()) && v.p[1] < MURO + 0.1));
            for v in o.m.v.iter().filter(|v| v.m[0] == Mat::Bloque as u8) {
                let (p, n) = (v2(v.p[0], v.p[2]), v2(v.n[0] as f32, v.n[2] as f32).norm());
                assert!(
                    dist_poli(p + n * 0.05, &CONTORNO).abs() > dist_poli(p - n * 0.05, &CONTORNO).abs(),
                    "una cara del muro mira hacia adentro del bloque: {:?}",
                    v.p
                );
            }
        }
    }

    #[test]
    fn las_bardas_no_cortan_calles_ni_senderos() {
        for (p, _) in bardas() {
            for w in p.windows(2) {
                let n = ((w[1] - w[0]).len() / 0.5) as usize;
                for i in 0..=n {
                    let q = w[0].lerp(w[1], i as f32 / n as f32);
                    assert!(dist_calle(q) > ACERA - 0.3, "{q:?} a {} de la calle", dist_calle(q));
                    assert!(dist_sendero(q) > 0.2, "{q:?} sobre un sendero");
                }
            }
        }
        for c in cadenas() {
            for w in c.windows(2) {
                for i in 0..=20 {
                    let q = w[0].lerp(w[1], i as f32 / 20.0);
                    assert!(dist_calle(q) > ACERA - 0.3 && dist_sendero(q) > 0.0, "{q:?}");
                }
            }
        }
        assert!((800..4000).contains(&cables().len()), "{}", cables().len());
    }

    /// Del parqueo del parque principal no se sale sin topar con la cadena, con un murito o con la calle.
    #[test]
    fn la_cadena_encierra_el_parqueo() {
        let bardas = bardas();
        let mut tope: Vec<(V2, V2)> = bardas.iter().map(|b| &b.0).chain(&cadenas()).flat_map(|p| p.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()).collect();
        // La entrada: de la punta de un murito a la del otro.
        let punta = |p: V2| bardas.iter().flat_map(|b| [b.0[0], *b.0.last().unwrap()]).min_by(|a, b| (*a - p).len().total_cmp(&(*b - p).len())).unwrap();
        tope.push((punta(del_parqueo(3.0, -6.0)), punta(del_parqueo(-3.0, 7.0))));
        let (n, e) = (360usize, 0.25);
        let o = del_parqueo(8.0, 3.0) - v2(1.0, 1.0) * (n as f32 * 0.5 * e);
        let (mut visto, mut cola, mut area) = (vec![false; n * n], vec![(n / 2, n / 2)], 0);
        while let Some((i, j)) = cola.pop() {
            let p = o + v2(i as f32, j as f32) * e;
            if std::mem::replace(&mut visto[i * n + j], true) || tope.iter().any(|(a, b)| dist_seg(p, *a, *b) < 0.2) {
                continue;
            }
            area += 1;
            assert!((1..n - 1).contains(&i) && (1..n - 1).contains(&j), "se sale por {p:?}");
            cola.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
        }
        let area = area as f32 * e * e;
        println!("parqueo de {area:.0} m²");
        assert!((380.0..620.0).contains(&area), "{area}");
        // Y todo lo que tiene grava queda adentro.
        for (c, _, _) in &GRAVA[1..] {
            let q = (*c - o) / e;
            assert!(visto[q.x.round() as usize * n + q.y.round() as usize], "{c:?}");
        }
    }
}
