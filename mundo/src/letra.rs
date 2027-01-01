//! La letra de los títulos: mayúsculas y versalitas dibujadas a partir del rótulo del pórtico.
//! `fuente()` devuelve un archivo TrueType completo, armado aquí mismo.

use crate::mates::*;

#[derive(Clone, Copy, Debug)]
struct P {
    x: f32,
    y: f32,
    en: bool,
}

#[derive(Clone, Default)]
struct Glifo {
    cont: Vec<Vec<P>>,
    ancho: f32,
}

/// Medidas de un tamaño de letra: `k` escala el ancho y el alto; `s` es el grueso del asta y `t` el del trazo fino.
#[derive(Clone, Copy)]
struct Medida {
    k: f32,
    s: f32,
    t: f32,
}

struct Dibujo {
    m: Medida,
    g: Glifo,
}

/// Alto de mayúscula en unidades de dibujo.
const H: f32 = 101.0;

impl Dibujo {
    fn new(k: f32) -> Dibujo {
        let g = k.powf(0.45);
        Dibujo { m: Medida { k, s: 12.8 * g, t: 6.7 * g }, g: Glifo::default() }
    }

    /// Agrega un contorno. Los sólidos van a favor del reloj y los huecos en contra.
    fn contorno(&mut self, mut v: Vec<P>, hueco: bool) {
        let a: f32 = (0..v.len())
            .map(|i| {
                let (p, q) = (v[i], v[(i + 1) % v.len()]);
                p.x * q.y - q.x * p.y
            })
            .sum();
        if (a > 0.0) != hueco {
            v.reverse();
        }
        self.g.cont.push(v);
    }

    /// Trazo con instrucciones SVG absolutas (M L Q C Z), en unidades de mayúscula sin escalar.
    fn traza(&mut self, d: &str, hueco: bool) {
        let k = self.m.k;
        let mut v: Vec<P> = Vec::new();
        let mut ord = ' ';
        let mut n: Vec<f32> = Vec::new();
        let fichas = d.replace(['M', 'L', 'Q', 'C', 'Z'], " ");
        let letras: Vec<(usize, char)> = d.char_indices().filter(|(_, c)| "MLQCZ".contains(*c)).collect();
        for (j, (i, c)) in letras.iter().enumerate() {
            let fin = letras.get(j + 1).map(|x| x.0).unwrap_or(d.len());
            n.clear();
            n.extend(fichas[i + 1..fin].split_whitespace().map(|x| x.parse::<f32>().unwrap() * k));
            ord = *c;
            match ord {
                'M' | 'L' => v.extend(n.chunks(2).map(|q| P { x: q[0], y: q[1], en: true })),
                'Q' => v.extend(n.chunks(4).flat_map(|q| [P { x: q[0], y: q[1], en: false }, P { x: q[2], y: q[3], en: true }])),
                'C' => {
                    for q in n.chunks(6) {
                        let a = *v.last().unwrap();
                        cubica(&mut v, v2(a.x, a.y), v2(q[0], q[1]), v2(q[2], q[3]), v2(q[4], q[5]));
                    }
                }
                _ => {}
            }
        }
        let _ = ord;
        self.contorno(v, hueco);
    }

    fn poli(&mut self, p: &[(f32, f32)]) {
        self.contorno(p.iter().map(|(x, y)| P { x: *x, y: *y, en: true }).collect(), false);
    }

    /// Asta vertical con remates abocinados. `r`: 1 pie izq., 2 pie der., 4 cabeza izq., 8 cabeza der.
    fn asta(&mut self, x: f32, y0: f32, y1: f32, w: f32, r: u8) {
        let k = self.m.k;
        let (x, y0, y1) = (x * k, y0 * k, y1 * k);
        let e = 4.2 * k;
        let (g, b) = (1.1, 9.0 * k);
        let mut v: Vec<P> = Vec::new();
        let on = |x: f32, y: f32| P { x, y, en: true };
        let of = |x: f32, y: f32| P { x, y, en: false };
        // Sube por la izquierda y baja por la derecha.
        if r & 1 != 0 {
            v.extend([on(x - e, y0), on(x - e, y0 + g), of(x, y0 + g + 0.8), on(x, y0 + b)])
        } else {
            v.push(on(x, y0))
        }
        if r & 4 != 0 {
            v.extend([on(x, y1 - b), of(x, y1 - g - 0.8), on(x - e, y1 - g), on(x - e, y1)])
        } else {
            v.push(on(x, y1))
        }
        let d = x + w;
        if r & 8 != 0 {
            v.extend([on(d + e, y1), on(d + e, y1 - g), of(d, y1 - g - 0.8), on(d, y1 - b)])
        } else {
            v.push(on(d, y1))
        }
        if r & 2 != 0 {
            v.extend([on(d, y0 + b), of(d, y0 + g + 0.8), on(d + e, y0 + g), on(d + e, y0)])
        } else {
            v.push(on(d, y0))
        }
        self.contorno(v, false);
    }

    /// Brazo horizontal que termina abocinado. `y` es el borde exterior; `hacia` = −1 baja (brazo de arriba), 1 sube, 0 los dos lados.
    fn brazo(&mut self, x0: f32, x1: f32, y: f32, hacia: f32, largo: f32) {
        let k = self.m.k;
        let t = self.m.t;
        let (x0, x1, y, f) = (x0 * k, x1 * k, y * k, largo * k);
        let on = |x: f32, y: f32| P { x, y, en: true };
        let of = |x: f32, y: f32| P { x, y, en: false };
        if hacia == 0.0 {
            let (a, b) = (y - t * 0.46, y + t * 0.46);
            self.contorno(
                vec![
                    on(x0, a),
                    on(x1 - 7.0 * k, a),
                    of(x1 - 0.8 * k, a),
                    on(x1, a - f),
                    on(x1 + 1.2, a - f),
                    on(x1 + 1.2, b + f),
                    on(x1, b + f),
                    of(x1 - 0.8 * k, b),
                    on(x1 - 7.0 * k, b),
                    on(x0, b),
                ],
                false,
            );
            return;
        }
        let s = hacia;
        self.contorno(
            vec![
                on(x0, y),
                on(x1, y),
                on(x1 + 1.6 * k, y + s * f),
                on(x1 - 0.2, y + s * f),
                of(x1 - 2.2 * k, y + s * t),
                on(x1 - 13.0 * k, y + s * t),
                on(x0, y + s * t),
            ],
            false,
        );
    }

    /// Diagonal de grueso horizontal `w`, con cortes a nivel.
    fn diag(&mut self, a: (f32, f32), b: (f32, f32), w: f32) {
        let k = self.m.k;
        let (a, b) = ((a.0 * k, a.1 * k), (b.0 * k, b.1 * k));
        self.poli(&[(a.0, a.1), (b.0, b.1), (b.0 + w, b.1), (a.0 + w, a.1)]);
    }

    /// Remate chico y plano en la punta de una diagonal. `w` es el grueso de la diagonal ahí.
    fn remate(&mut self, x: f32, y: f32, w: f32, arriba: bool) {
        let k = self.m.k;
        let (x, y) = (x * k, y * k);
        let s = if arriba { -1.0 } else { 1.0 };
        let e = 5.4 * k;
        self.poli(&[(x - e, y), (x + w + e, y), (x + w + e, y + s * 1.1), (x + w + 0.8, y + s * 4.0), (x - 0.8, y + s * 4.0), (x - e, y + s * 1.1)]);
    }

    fn elipse(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) -> Vec<P> {
        let n = ((a1 - a0).abs() / 0.40).ceil().max(1.0) as usize;
        let d = (a1 - a0) / n as f32;
        let c = 1.0 / (d * 0.5).cos();
        let mut v = vec![P { x: cx + rx * a0.cos(), y: cy + ry * a0.sin(), en: true }];
        for i in 0..n {
            let (m, f) = (a0 + d * (i as f32 + 0.5), a0 + d * (i as f32 + 1.0));
            v.push(P { x: cx + rx * m.cos() * c, y: cy + ry * m.sin() * c, en: false });
            v.push(P { x: cx + rx * f.cos(), y: cy + ry * f.sin(), en: true });
        }
        v
    }

    /// Letra redonda completa: dos elipses.
    fn anillo(&mut self, cx: f32, cy: f32, rx: f32, ry: f32) {
        let Medida { k, s, t } = self.m;
        let mut a = Self::elipse(cx * k, cy * k, rx * k, ry * k, 0.0, TAU);
        a.pop();
        self.contorno(a, false);
        let mut b = Self::elipse(cx * k, cy * k, rx * k - s * 0.80, ry * k - t * 1.05, 0.0, TAU);
        b.pop();
        self.contorno(b, true);
    }

    /// Arco abierto entre dos ángulos en grados, con el grueso de una letra redonda.
    #[allow(clippy::too_many_arguments)]
    fn arco(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, fx: f32, corte: f32) {
        let Medida { k, s, t } = self.m;
        let g = f32::to_radians;
        let mut v = Self::elipse(cx * k, cy * k, rx * k, ry * k, g(a0), g(a1));
        v.extend(Self::elipse(cx * k, cy * k, rx * k - s * fx, ry * k - t * 1.05, g(a1 - corte), g(a0 + corte)));
        self.contorno(v, false);
    }

    /// Panza pegada a un asta: media letra redonda de `y0` a `y1` que llega hasta `xr`.
    fn panza(&mut self, x0: f32, y0: f32, y1: f32, xr: f32, grueso: f32) {
        let Medida { k, s, t } = self.m;
        let (x0, y0, y1, xr) = (x0 * k, y0 * k, y1 * k, xr * k);
        let yc = (y0 + y1) * 0.5;
        let r = (y1 - y0) * 0.5;
        let xa = (xr - r * 1.06).max(x0 + (xr - x0) * 0.12);
        let afuera = Self::elipse(xa, yc, xr - xa, r, -PI * 0.5, PI * 0.5);
        let w = s * grueso;
        let adentro = Self::elipse(xa, yc, xr - xa - w, r - t * 0.98, PI * 0.5, -PI * 0.5);
        let mut v = vec![P { x: x0, y: y0, en: true }];
        v.extend(afuera);
        v.extend([P { x: x0, y: y1, en: true }, P { x: x0, y: y1 - t * 0.98, en: true }]);
        v.extend(adentro);
        v.push(P { x: x0, y: y0 + t * 0.98, en: true });
        self.contorno(v, false);
    }

    fn punto(&mut self, x: f32, y: f32) {
        let k = self.m.k;
        let r = self.m.s * 0.62;
        let mut a = Self::elipse(x * k, (y * k).max(r - 1.0), r, r, 0.0, TAU);
        a.pop();
        self.contorno(a, false);
    }

    fn ancho(mut self, a: f32) -> Glifo {
        self.g.ancho = a * self.m.k;
        self.g
    }
}

/// Convierte una curva cúbica en dos cuadráticas.
fn cubica(v: &mut Vec<P>, a: V2, b: V2, c: V2, d: V2) {
    let e = |t: f32| {
        let u = 1.0 - t;
        a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t)
    };
    let g = |t: f32| {
        let u = 1.0 - t;
        (b - a) * (3.0 * u * u) + (c - b) * (6.0 * u * t) + (d - c) * (3.0 * t * t)
    };
    let n = 3;
    for i in 0..n {
        let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        let (p, q, dp, dq) = (e(t0), e(t1), g(t0), g(t1));
        let den = dp.cruz(dq);
        let m = if den.abs() < 1e-3 { p.lerp(q, 0.5) } else { p + dp * ((q - p).cruz(dq) / den) };
        v.push(P { x: m.x, y: m.y, en: false });
        v.push(P { x: q.x, y: q.y, en: true });
    }
}

const ESE: &str = "M-50 102.5C-57 100.8 -63 99.8 -69 97.8C-80.5 94 -88 86.5 -88 75.5C-88 63 -79.5 53 -68 44C-57 35.3 -47.8 28.5 -47.8 18.5C-47.8 10 -53.5 5.8 -62 5.8C-69.5 5.8 -76.5 8.5 -83 12.8L-90 3C-82.5 -1.5 -75 -4 -66 -4C-49 -4 -37 5.5 -37 21C-37 34.5 -44.5 42.8 -54.5 50.8C-66 60 -77 66.5 -77 77C-77 86.5 -71.5 91.6 -62 92C-56 92.2 -51 91.2 -45 89Z";

/// Mueve un trazo en x.
fn corre(d: &str, dx: f32) -> String {
    let mut s = String::new();
    let mut es_x = true;
    for f in d.replace(['M', 'L', 'Q', 'C', 'Z'], " \u{1} ").split_whitespace() {
        if f == "\u{1}" {
            continue;
        }
        let v: f32 = f.parse().unwrap();
        s += &format!("{} ", if es_x { v + dx } else { v });
        es_x = !es_x;
    }
    let mut nums = s.split_whitespace();
    let mut r = String::new();
    for (i, c) in d.char_indices().filter(|(_, c)| "MLQCZ".contains(*c)) {
        let fin = d[i + 1..].find(['M', 'L', 'Q', 'C', 'Z']).map(|x| x + i + 1).unwrap_or(d.len());
        let n = d[i + 1..fin].split_whitespace().count();
        r.push(c);
        r += &nums.by_ref().take(n).collect::<Vec<_>>().join(" ");
    }
    r
}

fn base(c: char, k: f32) -> Option<Glifo> {
    let mut d = Dibujo::new(k);
    let Medida { s, t, .. } = d.m;
    // Gruesos en unidades sin escalar, para colocar piezas.
    let (su, tu) = (s / k, t / k);
    Some(match c {
        ' ' => d.ancho(30.0),
        'A' => {
            d.diag((8.0, 0.0), (42.0, H + 1.5), t * 1.02);
            d.diag((71.0, 0.0), (37.6, H + 1.5), s * 1.06);
            d.poli(&[(21.0 * k, 32.0 * k), (70.0 * k, 32.0 * k), (70.0 * k, 32.0 * k + t * 0.92), (21.0 * k, 32.0 * k + t * 0.92)]);
            d.remate(8.0, 0.0, t, false);
            d.remate(71.0, 0.0, s, false);
            d.ancho(92.0)
        }
        'B' => {
            d.asta(7.0, 0.0, H, s, 1 | 4);
            d.panza(7.0 + su * 0.5, 51.0, H, 55.0, 0.96);
            d.panza(7.0 + su * 0.5, 0.0, 57.0, 62.0, 1.0);
            d.ancho(69.0)
        }
        'C' => {
            d.arco(56.0, 50.5, 52.0, 53.0, 44.0, 316.0, 0.82, 1.5);
            d.traza("M92.4 88.5L93.8 69L91.6 69C89.2 76.5 85.4 82 80 86.5Z", false);
            d.ancho(97.0)
        }
        'D' => {
            d.asta(7.0, 0.0, H, s, 1 | 4);
            d.panza(7.0 + su * 0.5, 0.0, H, 100.0, 1.12);
            d.ancho(107.0)
        }
        'E' | 'F' => {
            d.asta(7.0, 0.0, H, s, if c == 'E' { 1 | 4 } else { 1 | 2 | 4 });
            d.brazo(7.0 + su * 0.5, 55.0, H, -1.0, 15.0);
            d.brazo(7.0 + su * 0.5, 47.0, 53.0, 0.0, 6.0);
            if c == 'E' {
                d.brazo(7.0 + su * 0.5, 58.0, 0.0, 1.0, 17.0);
                d.ancho(64.0)
            } else {
                d.ancho(60.0)
            }
        }
        'G' => {
            d.arco(56.0, 50.5, 52.0, 53.0, 44.0, 318.0, 0.82, 1.5);
            d.traza("M92.4 88.5L93.8 69L91.6 69C89.2 76.5 85.4 82 80 86.5Z", false);
            d.asta(87.0, 10.0, 45.0, s, 4 | 8);
            d.ancho(107.0)
        }
        'H' => {
            d.asta(7.0, 0.0, H, s, 15);
            d.asta(72.0, 0.0, H, s, 15);
            d.poli(&[(10.0 * k, 50.0 * k), (76.0 * k, 50.0 * k), (76.0 * k, 50.0 * k + t * 0.94), (10.0 * k, 50.0 * k + t * 0.94)]);
            d.ancho(92.0)
        }
        'I' => {
            d.asta(8.0, 0.0, H, s, 15);
            d.ancho(29.0)
        }
        'J' => {
            d.asta(20.0, 14.0, H, s, 4 | 8);
            let x = 20.0 + su;
            d.traza(&format!("M{x} 16C{x} -4 16 -19 -4 -20L-4.6 -15.6C9 -13 20 -4 20 16Z"), false);
            d.ancho(41.0)
        }
        'K' => {
            d.asta(7.0, 0.0, H, s, 15);
            d.diag((19.0, 45.0), (66.0, H), t * 1.12);
            d.remate(66.0, H, t * 1.12, true);
            // La pierna se desliza como la de la R del rótulo.
            d.traza("M27 56C38 34 50 16 66 6C74 1 84 -2.5 96 -3L96.6 -0.4C84 2 75 8.5 66 19C56 31 47 45 40.5 60Z", false);
            d.ancho(91.0)
        }
        'L' => {
            d.asta(7.0, 0.0, H, s, 1 | 4 | 8);
            d.brazo(7.0 + su * 0.5, 56.0, 0.0, 1.0, 17.0);
            d.ancho(61.0)
        }
        'M' => {
            d.diag((7.0, 0.0), (17.0, H), t * 1.05);
            d.diag((57.0, -1.0), (17.0, H), s * 1.04);
            d.diag((56.5, -1.0), (96.0, H), t * 1.05);
            d.diag((106.0, 0.0), (95.0, H), s);
            d.remate(7.0, 0.0, t, false);
            d.remate(106.0, 0.0, s, false);
            d.ancho(127.0)
        }
        'N' => {
            d.asta(8.0, 0.0, H, t * 1.08, 1 | 2 | 4);
            d.diag((76.0, -2.0), (9.0, H), s * 1.12);
            d.asta(83.0, -2.0, H, t * 1.08, 4 | 8);
            d.ancho(98.0)
        }
        'O' => {
            d.anillo(57.5, 50.5, 53.5, 53.5);
            d.ancho(115.0)
        }
        'P' => {
            d.asta(7.0, 0.0, H, s, 1 | 2 | 4);
            d.panza(7.0 + su * 0.5, 43.0, H, 62.0, 1.02);
            d.ancho(68.0)
        }
        'Q' => {
            d.anillo(57.5, 50.5, 53.5, 53.5);
            d.traza("M56 8C70 1 84 -13 104 -17C112 -18.6 119 -17.6 124 -14.6L123 -12.2C108 -14 96 -6 84 2C76 7.5 67 11.6 58 12.6Z", false);
            d.ancho(116.0)
        }
        'R' => {
            d.asta(7.0, 0.0, H, s, 1 | 2 | 4);
            d.panza(7.0 + su * 0.5, 45.0, H, 61.0, 1.02);
            d.traza("M31 47C36 30 46 13 62 5C71 0.6 81 -2.6 95 -3L95.6 -0.2C82 2 73 7.5 64 17C54.6 27.4 48 38 44.5 49Z", false);
            d.ancho(88.0)
        }
        'S' => {
            d.traza(&corre(ESE, 97.0), false);
            d.ancho(66.0)
        }
        'T' => {
            d.asta(41.0 - su * 0.5, 0.0, H, s, 1 | 2);
            d.brazo(41.0, 79.0, H, -1.0, 15.0);
            let k2 = d.m.k;
            let y = H * k2;
            let tt = d.m.t;
            let f = |x: f32| x * k2;
            d.contorno(
                vec![
                    P { x: f(41.0), y, en: true },
                    P { x: f(3.0), y, en: true },
                    P { x: f(1.4), y: y - f(15.0), en: true },
                    P { x: f(3.0) + 0.2, y: y - f(15.0), en: true },
                    P { x: f(5.2), y: y - tt, en: false },
                    P { x: f(16.0), y: y - tt, en: true },
                    P { x: f(41.0), y: y - tt, en: true },
                ],
                false,
            );
            d.ancho(82.0)
        }
        'U' => {
            d.asta(7.0, 36.0, H, s, 4 | 8);
            d.asta(74.0, 36.0, H, t * 1.08, 4 | 8);
            let (xi, xd) = (7.0, 74.0 + tu * 1.08);
            let (a, b) = (7.0 + su, 74.0);
            let y = 2.5 + tu;
            d.traza(&format!("M{xi} 37C{xi} 11 21 -2.5 44.5 -2.5C67 -2.5 {xd} 11 {xd} 37L{b} 37C{b} 16 65 {y} 46.5 {y}C28 {y} {a} 16 {a} 37Z"), false);
            d.ancho(91.0)
        }
        'V' => {
            d.diag((36.0, -1.5), (3.0, H), s * 1.06);
            d.diag((38.0, -1.5), (74.0, H), t * 1.04);
            d.remate(3.0, H, s, true);
            d.remate(74.0, H, t, true);
            d.ancho(86.0)
        }
        'W' => {
            d.diag((31.0, -1.5), (3.0, H), s * 1.03);
            d.diag((33.5, -1.5), (62.0, H), t * 1.03);
            d.diag((86.0, -1.5), (57.0, H), s * 1.03);
            d.diag((88.5, -1.5), (118.0, H), t * 1.03);
            d.remate(3.0, H, s, true);
            d.remate(118.0, H, t, true);
            d.ancho(130.0)
        }
        'X' => {
            d.diag((64.0, 0.0), (8.0, H), s * 1.10);
            d.diag((8.0, 0.0), (66.0, H), t * 1.10);
            for (x, y, w, a) in [(64.0, 0.0, s, false), (8.0, H, s, true), (8.0, 0.0, t, false), (66.0, H, t, true)] {
                d.remate(x, y, w, a);
            }
            d.ancho(86.0)
        }
        'Y' => {
            d.asta(35.0, 0.0, 50.0, s, 1 | 2);
            d.diag((35.0, 44.0), (3.0, H), s * 1.06);
            d.diag((39.5, 44.0), (72.0, H), t * 1.10);
            d.remate(3.0, H, s, true);
            d.remate(72.0, H, t, true);
            d.ancho(83.0)
        }
        'Z' => {
            d.diag((4.0, 0.0), (58.0, H), s * 1.16);
            let k2 = d.m.k;
            d.brazo(5.0, 74.0, 0.0, 1.0, 16.0);
            let (y, tt) = (H * k2, d.m.t);
            let f = |x: f32| x * k2;
            d.contorno(
                vec![
                    P { x: f(72.0), y, en: true },
                    P { x: f(9.0), y, en: true },
                    P { x: f(7.4), y: y - f(15.0), en: true },
                    P { x: f(9.0) + 0.2, y: y - f(15.0), en: true },
                    P { x: f(11.0), y: y - tt, en: false },
                    P { x: f(22.0), y: y - tt, en: true },
                    P { x: f(72.0), y: y - tt, en: true },
                ],
                false,
            );
            d.ancho(81.0)
        }
        '0' => {
            d.anillo(36.0, 50.5, 32.0, 53.0);
            d.ancho(72.0)
        }
        '1' => {
            d.asta(19.0, 0.0, H, s, 1 | 2);
            d.traza("M19.5 101L3 91L4 88.4L22 92Z", false);
            d.ancho(46.0)
        }
        '2' => {
            d.traza("M5 80C9 95 20 103.5 34 103.5C51 103.5 62 93.5 62 77C62 61 51 47 36 31L16 9.5L6 0L4 0L4 4C22 22 48 52 48 75C48 88 41.5 95.5 31 95.5C20.5 95.5 12.5 89 8 78.5Z", false);
            d.brazo(4.0, 64.0, 0.0, 1.0, 16.0);
            d.ancho(70.0)
        }
        '3' => {
            d.traza("M8 88C14 98 23 103.5 34 103.5C49 103.5 58.5 94.5 58.5 81C58.5 69 51 60.5 40.5 56.5C54 53.5 63 43.5 63 29.5C63 10 48 -3.5 26 -3.5C17 -3.5 9.5 -1.5 4 2.5L6.6 11.5C11.5 7 18 4.2 25.5 4.2C39.5 4.2 49 13.5 49 28C49 42.5 39.5 50 23.5 50L20 50L20 56.6L23 56.6C37 57 45.5 65 45.5 78C45.5 89 39.5 95.6 30 95.6C22.5 95.6 16 92 11 85Z", false);
            d.ancho(69.0)
        }
        '4' => {
            d.asta(44.0, 0.0, H, s, 1 | 2);
            d.traza("M50 101L45 101L2 34L2 26L70 26L70 33L12.5 33L46 85.5Z", false);
            d.ancho(74.0)
        }
        '5' => {
            d.traza("M14 101L60 101L62 88L60.4 88C58.4 92.4 55 94 49 94L22.6 94L20.6 63C24.6 64.6 29 65.4 33.4 65.4C52 65.4 63.4 52.6 63.4 34C63.4 12 47.6 -3.5 25 -3.5C16.6 -3.5 9.4 -1.4 4 2.6L6.6 11.6C11.4 7 18 4.2 25 4.2C39.6 4.2 49.4 15.4 49.4 32.4C49.4 48.4 40.6 57.6 27 57.6C22 57.6 16.6 56.4 11.6 54Z", false);
            d.ancho(69.0)
        }
        '6' => {
            d.anillo(37.0, 32.0, 32.0, 35.0);
            d.traza("M5 34C5 66 26 94 60 104L61.6 100.6C38 89 21.4 66 18.6 40Z", false);
            d.ancho(74.0)
        }
        '7' => {
            d.traza("M4 101L64 101L64 95L31 0L16.4 0L51.6 93.6L16 93.6C10 93.6 7 91.4 4.6 85L3 85Z", false);
            d.ancho(66.0)
        }
        '8' => {
            d.anillo(35.0, 77.5, 26.0, 26.0);
            d.anillo(35.0, 26.5, 31.0, 30.0);
            d.ancho(70.0)
        }
        '9' => {
            d.anillo(37.0, 69.0, 32.0, 35.0);
            d.traza("M69 67C69 35 48 7 14 -3L12.4 0.4C36 12 52.6 35 55.4 61Z", false);
            d.ancho(74.0)
        }
        '.' => {
            d.punto(13.0, 0.0);
            d.ancho(26.0)
        }
        ',' => {
            d.punto(13.0, 0.0);
            d.traza("M20.5 8C21 -4 15 -14 6 -19L4.4 -16.4C9.6 -12 12 -6 11 0Z", false);
            d.ancho(27.0)
        }
        ':' => {
            d.punto(13.0, 0.0);
            d.punto(13.0, 56.0);
            d.ancho(26.0)
        }
        '-' | '\u{2013}' => {
            let l = if c == '-' { 34.0 } else { 56.0 };
            d.poli(&[(6.0 * k, 44.0 * k), (l * k, 44.0 * k), (l * k, 44.0 * k + t), (6.0 * k, 44.0 * k + t)]);
            d.ancho(l + 6.0)
        }
        '\u{b7}' => {
            d.punto(14.0, 50.0);
            d.ancho(28.0)
        }
        '!' => {
            d.punto(14.0, 0.0);
            d.traza("M7.4 101L20.6 101L16.4 28L11.6 28Z", false);
            d.ancho(28.0)
        }
        '\u{a1}' => {
            d.punto(14.0, 66.0);
            d.traza("M7.4 -29L20.6 -29L16.4 44L11.6 44Z", false);
            d.ancho(28.0)
        }
        '?' => {
            d.punto(27.0, 0.0);
            d.traza(
                "M4 90C10 99 19 103.5 29 103.5C44 103.5 54 94 54 80C54 60 31.5 54 31 28L24.4 28C24 56 41 62 41 79C41 89.4 35.6 95.6 26.6 95.6C19.4 95.6 12.4 92 7 86Z",
                false,
            );
            d.ancho(58.0)
        }
        '\u{bf}' => {
            d.punto(31.0, 66.0);
            d.traza("M54 -18C48 -27 39 -31.5 29 -31.5C14 -31.5 4 -22 4 -8C4 12 26.5 18 27 44L33.6 44C34 16 17 10 17 -7C17 -17.4 22.4 -23.6 31.4 -23.6C38.6 -23.6 45.6 -20 51 -14Z", false);
            d.ancho(58.0)
        }
        '&' => return base('Y', k),
        _ => return None,
    })
}

/// Acentos y letras compuestas.
fn glifo(c: char, k: f32) -> Option<Glifo> {
    let (l, marca) = match c {
        'Á' => ('A', '´'),
        'É' => ('E', '´'),
        'Í' => ('I', '´'),
        'Ó' => ('O', '´'),
        'Ú' => ('U', '´'),
        'Ü' => ('U', '¨'),
        'Ñ' => ('N', '~'),
        _ => return base(c, k),
    };
    let mut g = base(l, k)?;
    let mut d = Dibujo::new(k);
    let x = g.ancho / k * 0.5 + if l == 'E' { -1.0 } else { 0.0 };
    match marca {
        '´' => d.traza(&format!("M{} 110L{} 130L{} 125L{} 109Z", x - 5.0, x + 8.0, x + 18.0, x + 0.4), false),
        '¨' => {
            d.punto(x - 15.0, 119.0);
            d.punto(x + 15.0, 119.0);
        }
        _ => {
            let a = |v: f32| x + v;
            d.traza(
                &format!(
                    "M{} 111C{} 124 {} 127 {} 122C{} 117 {} 117 {} 128L{} 127C{} 112 {} 109 {} 114C{} 119 {} 120 {} 110Z",
                    a(-25.0),
                    a(-21.0),
                    a(-11.0),
                    a(-1.0),
                    a(9.0),
                    a(16.0),
                    a(21.0),
                    a(25.0),
                    a(21.0),
                    a(11.0),
                    a(1.0),
                    a(-9.0),
                    a(-16.0),
                    a(-21.0)
                ),
                false,
            )
        }
    }
    g.cont.extend(d.g.cont);
    Some(g)
}

const VERSALITA: f32 = 0.80;
const ESPACIO: f32 = 5.0;
/// Unidades de fuente por unidad de dibujo: la mayúscula mide 700 de 1000.
const E: f32 = 700.0 / H;

/// Pares que necesitan acercarse (en unidades de dibujo).
const PARES: [(&str, &str, f32); 20] = [
    ("A", "VWYTÚUOQCG", -9.0),
    ("LT", "A", -9.0),
    ("L", "TVWYO", -13.0),
    ("V", "AOCGQ", -9.0),
    ("W", "AOC", -6.0),
    ("Y", "AOCGE", -11.0),
    ("T", "AOCGEI", -8.0),
    ("P", "A.,", -15.0),
    ("F", "A.,O", -11.0),
    ("R", "TVWYOCGU", -5.0),
    ("R", "EIADLPBNH", 3.0),
    ("K", "OCGQE", -7.0),
    ("D", "AVYT", -6.0),
    ("O", "AVYTX", -6.0),
    ("B", "VY", -4.0),
    ("Q", "U", -3.0),
    ("7", ".,4", -10.0),
    ("U", "A", -4.0),
    ("C", "AO", -3.0),
    ("G", "Y", -4.0),
];

fn sin_acento(c: char) -> char {
    match c {
        'Á' => 'A',
        'É' => 'E',
        'Í' => 'I',
        'Ó' => 'O',
        'Ú' | 'Ü' => 'U',
        'Ñ' => 'N',
        c => c,
    }
}

/// Contornos de una línea de texto, ya aplanados, y su largo. Mayúscula de 101 unidades de alto, hacia arriba.
/// Se rellenan con la regla de giro distinto de cero, porque algunos trazos se enciman.
pub fn contornos(texto: &str) -> (Vec<Vec<V2>>, f32) {
    let mut v = Vec::new();
    let mut x = 0.0;
    for c in texto.chars() {
        let (c, k) = if c.is_lowercase() { (c.to_uppercase().next().unwrap_or(c), VERSALITA) } else { (c, 1.0) };
        let Some(g) = glifo(c, k) else { continue };
        for lazo in &g.cont {
            let n = lazo.len();
            let mut l: Vec<V2> = Vec::new();
            let q = |i: usize| v2(lazo[i % n].x + x, lazo[i % n].y);
            for i in 0..n {
                if lazo[i].en {
                    l.push(q(i));
                    continue;
                }
                // Punto de control: curva cuadrática entre los puntos medios o los vecinos que sí están en el trazo.
                let (ant, sig) = (lazo[(i + n - 1) % n], lazo[(i + 1) % n]);
                let a = if ant.en { q(i + n - 1) } else { (q(i + n - 1) + q(i)) * 0.5 };
                let b = if sig.en { q(i + 1) } else { (q(i) + q(i + 1)) * 0.5 };
                for k in 1..=5 {
                    let t = k as f32 / 6.0;
                    l.push(a.lerp(q(i), t).lerp(q(i).lerp(b, t), t));
                }
                if !sig.en {
                    l.push(b);
                }
            }
            v.push(l);
        }
        x += g.ancho + ESPACIO;
    }
    (v, (x - ESPACIO).max(1.0))
}

struct Bytes(Vec<u8>);
impl Bytes {
    fn u16(&mut self, v: u16) -> &mut Self {
        self.0.extend(v.to_be_bytes());
        self
    }
    fn i16(&mut self, v: i16) -> &mut Self {
        self.u16(v as u16)
    }
    fn u32(&mut self, v: u32) -> &mut Self {
        self.0.extend(v.to_be_bytes());
        self
    }
}

/// Arma el archivo TrueType con todas sus tablas.
pub fn fuente(nombre: &str) -> Vec<u8> {
    let caracteres: Vec<char> = " ABCDEFGHIJKLMNÑOPQRSTUVWXYZÁÉÍÓÚÜ0123456789.,:-\u{2013}\u{b7}!\u{a1}?\u{bf}".chars().collect();
    // (glifo, código, letra base, escala)
    let mut lista: Vec<(Glifo, u32, char, f32)> = Vec::new();
    for c in &caracteres {
        if let Some(g) = glifo(*c, 1.0) {
            lista.push((g, *c as u32, *c, 1.0));
        }
    }
    for c in caracteres.iter().filter(|c| c.is_alphabetic()) {
        if let Some(g) = glifo(*c, VERSALITA) {
            let m = c.to_lowercase().next().unwrap();
            lista.push((g, m as u32, *c, VERSALITA));
        }
    }
    lista.sort_by_key(|g| g.1);

    // .notdef: un recuadro.
    let caja = |a: f32, b: f32, h: f32| vec![P { x: a, y: 0.0, en: true }, P { x: a, y: h, en: true }, P { x: b, y: h, en: true }, P { x: b, y: 0.0, en: true }];
    let mut glifos = vec![(Glifo { cont: vec![caja(5.0, 50.0, 100.0)], ancho: 55.0 }, 0u32, '\0', 1.0f32)];
    glifos.extend(lista);

    let (mut glyf, mut loca, mut hmtx) = (Bytes(vec![]), Bytes(vec![]), Bytes(vec![]));
    let (mut xmin, mut ymin, mut xmax, mut ymax) = (i16::MAX, i16::MAX, i16::MIN, i16::MIN);
    let (mut max_p, mut max_c, mut max_av) = (0u16, 0u16, 0u16);
    for (g, ..) in &glifos {
        loca.u32(glyf.0.len() as u32);
        let q = |v: f32| (v * E).round() as i16;
        let av = ((g.ancho + ESPACIO) * E).round() as u16;
        max_av = max_av.max(av);
        let pts: Vec<Vec<(i16, i16, bool)>> = g.cont.iter().map(|c| c.iter().map(|p| (q(p.x + ESPACIO * 0.5), q(p.y), p.en)).collect()).collect();
        let todos: Vec<(i16, i16, bool)> = pts.iter().flatten().copied().collect();
        if todos.is_empty() {
            hmtx.u16(av).i16(0);
            continue;
        }
        let r = todos.iter().fold((i16::MAX, i16::MAX, i16::MIN, i16::MIN), |r, p| (r.0.min(p.0), r.1.min(p.1), r.2.max(p.0), r.3.max(p.1)));
        hmtx.u16(av).i16(r.0);
        (xmin, ymin, xmax, ymax) = (xmin.min(r.0), ymin.min(r.1), xmax.max(r.2), ymax.max(r.3));
        max_p = max_p.max(todos.len() as u16);
        max_c = max_c.max(pts.len() as u16);
        glyf.i16(pts.len() as i16).i16(r.0).i16(r.1).i16(r.2).i16(r.3);
        let mut fin = 0u16;
        for c in &pts {
            fin += c.len() as u16;
            glyf.u16(fin - 1);
        }
        glyf.u16(0);
        // El bit 0x40 del primer punto avisa que hay contornos encimados.
        for (i, p) in todos.iter().enumerate() {
            glyf.0.push(p.2 as u8 | if i == 0 { 0x40 } else { 0 });
        }
        let mut a = 0i16;
        for p in &todos {
            glyf.i16(p.0 - a);
            a = p.0;
        }
        a = 0;
        for p in &todos {
            glyf.i16(p.1 - a);
            a = p.1;
        }
        while glyf.0.len() % 4 != 0 {
            glyf.0.push(0);
        }
    }
    loca.u32(glyf.0.len() as u32);
    let n = glifos.len() as u16;

    // cmap formato 4: un segmento por carácter.
    let mut cmap = Bytes(vec![]);
    let seg = n; // glifos con código + el cierre 0xFFFF
    let pot = 1u16 << seg.ilog2();
    cmap.u16(0).u16(1).u16(3).u16(1).u32(12);
    cmap.u16(4).u16(16 + seg * 8).u16(0).u16(seg * 2).u16(pot * 2).u16(seg.ilog2() as u16).u16((seg - pot) * 2);
    let cod: Vec<u16> = glifos.iter().skip(1).map(|g| g.1 as u16).chain(std::iter::once(0xFFFF)).collect();
    cod.iter().for_each(|c| {
        cmap.u16(*c);
    });
    cmap.u16(0);
    cod.iter().for_each(|c| {
        cmap.u16(*c);
    });
    for (i, c) in cod.iter().enumerate() {
        cmap.u16(if *c == 0xFFFF { 1 } else { (i as u16 + 1).wrapping_sub(*c) });
    }
    cod.iter().for_each(|_| {
        cmap.u16(0);
    });

    // Ajuste entre pares, también para versalitas.
    let mut kern: Vec<(u16, u16, i16)> = Vec::new();
    for (i, a) in glifos.iter().enumerate().skip(1) {
        for (j, b) in glifos.iter().enumerate().skip(1) {
            let v: f32 = PARES.iter().filter(|(p, q, _)| p.contains(sin_acento(a.2)) && q.contains(sin_acento(b.2))).map(|p| p.2).sum();
            let mut v = v * a.3.min(b.3);
            // Mayúscula seguida de versalita: la versalita cabe bajo los brazos.
            if a.3 == 1.0 && b.3 < 1.0 && "TVWYFP".contains(a.2) {
                v -= 4.0;
            }
            if v != 0.0 {
                kern.push((i as u16, j as u16, (v * E) as i16));
            }
        }
    }
    let mut kt = Bytes(vec![]);
    let nk = kern.len() as u16;
    let pk = 1u16 << nk.ilog2();
    kt.u16(0).u16(1).u16(0).u16((14 + kern.len() * 6) as u16).u16(1).u16(nk).u16(pk.wrapping_mul(6)).u16(nk.ilog2() as u16).u16((nk - pk).wrapping_mul(6));
    for k in &kern {
        kt.u16(k.0).u16(k.1).i16(k.2);
    }

    let mut head = Bytes(vec![]);
    head.u32(0x10000)
        .u32(0x10000)
        .u32(0)
        .u32(0x5F0F_3CF5)
        .u16(0b1011)
        .u16(1000)
        .u32(0)
        .u32(0)
        .u32(0)
        .u32(0)
        .i16(xmin)
        .i16(ymin)
        .i16(xmax)
        .i16(ymax)
        .u16(0)
        .u16(8)
        .i16(2)
        .i16(1)
        .i16(0);
    let mut hhea = Bytes(vec![]);
    hhea.u32(0x10000).i16(930).i16(-240).i16(0).u16(max_av).i16(xmin).i16(0).i16(xmax).i16(1).i16(0).i16(0).i16(0).i16(0).i16(0).i16(0).i16(0).u16(n);
    let mut maxp = Bytes(vec![]);
    maxp.u32(0x10000).u16(n).u16(max_p).u16(max_c).u16(0).u16(0).u16(2).u16(0).u16(0).u16(0).u16(0).u16(0).u16(0).u16(0).u16(0);
    let mut os2 = Bytes(vec![]);
    os2.u16(4).i16(560).u16(400).u16(5).u16(0);
    for v in [650i16, 600, 0, 75, 650, 600, 0, 350, 50, 300, 0] {
        os2.i16(v);
    }
    os2.0.extend([0u8; 10]);
    os2.u32(0x0000_0003).u32(0).u32(0).u32(0);
    os2.0.extend(*b"PRDS");
    os2.u16(0x40).u16(0x20).u16(0x2013).i16(930).i16(-240).i16(0).u16(930).u16(240).u32(1).u32(0).i16(560).i16(700).u16(0).u16(32).u16(2);
    let mut name = Bytes(vec![]);
    let version = "Version 1.0".to_string();
    let textos = [(1u16, nombre.to_string()), (2, "Regular".into()), (3, format!("{nombre} 1.0")), (4, nombre.to_string()), (5, version), (6, nombre.replace(' ', ""))];
    let mut datos = Bytes(vec![]);
    name.u16(0).u16(textos.len() as u16).u16(6 + 12 * textos.len() as u16);
    for (id, t) in &textos {
        let u: Vec<u16> = t.encode_utf16().collect();
        name.u16(3).u16(1).u16(0x409).u16(*id).u16(u.len() as u16 * 2).u16(datos.0.len() as u16);
        for c in u {
            datos.u16(c);
        }
    }
    name.0.extend(datos.0);
    let mut post = Bytes(vec![]);
    post.u32(0x30000).u32(0).i16(-75).i16(50).u32(0).u32(0).u32(0).u32(0).u32(0);

    let mut tablas = vec![
        (*b"OS/2", os2.0),
        (*b"cmap", cmap.0),
        (*b"glyf", glyf.0),
        (*b"head", head.0),
        (*b"hhea", hhea.0),
        (*b"hmtx", hmtx.0),
        (*b"kern", kt.0),
        (*b"loca", loca.0),
        (*b"maxp", maxp.0),
        (*b"name", name.0),
        (*b"post", post.0),
    ];
    tablas.sort_by_key(|t| t.0);
    let nt = tablas.len() as u16;
    let pt = 1u16 << nt.ilog2();
    let mut f = Bytes(vec![]);
    f.u32(0x10000).u16(nt).u16(pt * 16).u16(nt.ilog2() as u16).u16((nt - pt) * 16);
    let mut pos = 12 + 16 * tablas.len();
    let suma = |b: &[u8]| {
        b.chunks(4).fold(0u32, |s, c| {
            let mut w = [0u8; 4];
            w[..c.len()].copy_from_slice(c);
            s.wrapping_add(u32::from_be_bytes(w))
        })
    };
    let mut donde_head = 0;
    for (id, b) in &tablas {
        f.0.extend(id);
        f.u32(suma(b)).u32(pos as u32).u32(b.len() as u32);
        if id == b"head" {
            donde_head = pos;
        }
        pos += b.len().div_ceil(4) * 4;
    }
    for (_, b) in &tablas {
        f.0.extend(b);
        while f.0.len() % 4 != 0 {
            f.0.push(0);
        }
    }
    let ajuste = 0xB1B0_AFBAu32.wrapping_sub(suma(&f.0));
    f.0[donde_head + 8..donde_head + 12].copy_from_slice(&ajuste.to_be_bytes());
    f.0
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn todas_las_letras_del_espanol() {
        for c in "ABCDEFGHIJKLMNÑOPQRSTUVWXYZÁÉÍÓÚÜ0123456789.,:-¿?¡!".chars() {
            let g = glifo(c, 1.0).unwrap_or_else(|| panic!("falta {c}"));
            assert!(!g.cont.is_empty() && g.ancho > 15.0, "{c}");
            for p in g.cont.iter().flatten() {
                assert!(p.x > -12.0 && p.x < 135.0 && p.y > -36.0 && p.y < 135.0, "{c}: {p:?}");
            }
        }
    }

    #[test]
    fn el_archivo_esta_bien_formado() {
        let f = fuente("Prados");
        let u = |i: usize| u32::from_be_bytes(f[i..i + 4].try_into().unwrap());
        assert_eq!(u(0), 0x10000);
        // La suma de todo el archivo debe dar la constante que exige el formato.
        let s = f.chunks(4).fold(0u32, |s, c| s.wrapping_add(u32::from_be_bytes(c.try_into().unwrap())));
        assert_eq!(s, 0xB1B0_AFBA);
        assert!(f.len() < 60_000, "{} bytes", f.len());
    }
}
