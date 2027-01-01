//! Los letreros de la maqueta: estacionamiento de visitas, alto, velocidad y el aviso de la primera jardinera.
//! Todos caben en una textura de un solo canal; cada pieza toma su parte.

use crate::letra;
use crate::mates::*;
use crate::rotulo;

pub const ANCHO: usize = 1024;
pub const ALTO: usize = 512;

/// Partes de la textura (x0, y0, x1, y1 de 0 a 1; y hacia arriba) y la proporción de cada letrero.
pub const VISITAS: [f32; 4] = [0.0, 0.0, 0.5, 0.5];
pub const AVISO: [f32; 4] = [0.5, 0.0, 1.0, 0.72];
pub const PARE: [f32; 4] = [0.0, 0.52, 0.25, 0.77];
pub const VEINTE: [f32; 4] = [0.26, 0.52, 0.385, 0.77];

struct Hoja {
    img: Vec<f32>,
}

impl Hoja {
    /// Rellena polígonos dentro de un rectángulo de puntos. `a` y `b` son las esquinas en las unidades del dibujo.
    fn rellena(&mut self, lazos: &[Vec<V2>], de: (V2, V2), en: [f32; 4]) {
        let (x0, y0, x1, y1) = (en[0] * ANCHO as f32, en[1] * ALTO as f32, en[2] * ANCHO as f32, en[3] * ALTO as f32);
        let f = |p: V2| v2(x0 + (p.x - de.0.x) / (de.1.x - de.0.x) * (x1 - x0), y0 + (p.y - de.0.y) / (de.1.y - de.0.y) * (y1 - y0));
        let lazos: Vec<Vec<V2>> = lazos.iter().map(|l| l.iter().map(|p| f(*p)).collect()).collect();
        const N: usize = 4;
        for y in y0.max(0.0) as usize..(y1.ceil() as usize).min(ALTO) {
            for s in 0..N {
                let v = y as f32 + (s as f32 + 0.5) / N as f32;
                let mut cruces: Vec<(f32, i32)> = Vec::new();
                for l in &lazos {
                    for i in 0..l.len() {
                        let (a, b) = (l[i], l[(i + 1) % l.len()]);
                        if (a.y > v) != (b.y > v) {
                            cruces.push((a.x + (b.x - a.x) * (v - a.y) / (b.y - a.y), if b.y > a.y { 1 } else { -1 }));
                        }
                    }
                }
                cruces.sort_by(|a, b| a.0.total_cmp(&b.0));
                let mut giro = 0;
                for w in cruces.windows(2) {
                    giro += w[0].1;
                    if giro == 0 {
                        continue;
                    }
                    let (a, b) = (w[0].0, w[1].0);
                    let mut x = a.max(0.0) as usize;
                    while (x as f32) < b && x < ANCHO {
                        let cubre = (b.min(x as f32 + 1.0) - a.max(x as f32)).max(0.0);
                        let i = y * ANCHO + x;
                        self.img[i] = (self.img[i] + cubre / N as f32).min(1.0);
                        x += 1;
                    }
                }
            }
        }
    }

    /// Línea de texto con la letra de la casa, centrada en `c` (fracción de la parte) y con `alto` de mayúscula.
    fn titulo(&mut self, parte: [f32; 4], forma: f32, texto: &str, c: V2, alto: f32) {
        let (l, largo) = letra::contornos(texto);
        let k = 101.0 / alto;
        // En unidades de letra, la parte mide k de alto y k × forma de ancho.
        let (w, h) = (k * forma, k);
        let o = v2(largo * 0.5 - c.x * w, 50.0 - c.y * h);
        self.rellena(&l, (o, o + v2(w, h)), parte);
    }

    /// Línea de texto con letras de palo seco, como las señales de tránsito.
    fn palo(&mut self, parte: [f32; 4], forma: f32, texto: &str, c: V2, alto: f32, grueso: f32) {
        let segs: Vec<(V2, V2)> =
            texto.chars().enumerate().flat_map(|(i, c)| trazos(c).iter().map(move |(a, b, c, d)| (v2(a + i as f32 * 8.6, *b), v2(c + i as f32 * 8.6, *d)))).collect();
        let largo = texto.chars().count() as f32 * 8.6 - 2.6;
        let k = 10.0 / alto;
        let (w, h) = (k * forma, k);
        let o = v2(largo * 0.5 - c.x * w, 5.0 - c.y * h);
        let (x0, y0) = (parte[0] * ANCHO as f32, parte[1] * ALTO as f32);
        let (pw, ph) = ((parte[2] - parte[0]) * ANCHO as f32, (parte[3] - parte[1]) * ALTO as f32);
        for y in 0..ph as usize {
            let v = o.y + (y as f32 + 0.5) / ph * h;
            if v < -grueso - 1.0 || v > 11.0 + grueso {
                continue;
            }
            for x in 0..pw as usize {
                let p = v2(o.x + (x as f32 + 0.5) / pw * w, v);
                if p.x < -grueso - 1.0 || p.x > largo + grueso + 1.0 {
                    continue;
                }
                let d = segs.iter().fold(9.0f32, |d, (a, b)| d.min(dist_seg(p, *a, *b)));
                let i = (y0 as usize + y) * ANCHO + x0 as usize + x;
                self.img[i] = self.img[i].max(sat((grueso - d) / (w / pw) + 0.5));
            }
        }
    }

    /// Renglón de texto chico: de lejos solo se ve una raya quebrada.
    fn renglon(&mut self, parte: [f32; 4], x0: f32, x1: f32, y: f32, az: &mut Azar) {
        let (px, py) = (parte[0] * ANCHO as f32, parte[1] * ALTO as f32);
        let (pw, ph) = ((parte[2] - parte[0]) * ANCHO as f32, (parte[3] - parte[1]) * ALTO as f32);
        let (mut x, fin) = (px + x0 * pw, px + x1 * pw);
        while x < fin {
            let w = az.en(6.0, 19.0);
            for j in 0..3 {
                for i in 0..w as usize {
                    let k = (py + y * ph) as usize + j;
                    let q = k * ANCHO + (x as usize + i).min(ANCHO - 1);
                    self.img[q] = self.img[q].max(0.62);
                }
            }
            x += w + 4.0;
        }
    }
}

/// Letras de trazo recto en una cuadrícula de 6 × 10.
fn trazos(c: char) -> &'static [(f32, f32, f32, f32)] {
    match c {
        'A' => &[(0.0, 0.0, 3.0, 10.0), (3.0, 10.0, 6.0, 0.0), (1.1, 3.2, 4.9, 3.2)],
        'L' => &[(0.0, 10.0, 0.0, 0.0), (0.0, 0.0, 5.4, 0.0)],
        'T' => &[(-0.2, 10.0, 6.2, 10.0), (3.0, 10.0, 3.0, 0.0)],
        'O' | '0' => &[
            (1.8, 0.0, 4.2, 0.0),
            (4.2, 0.0, 6.0, 1.9),
            (6.0, 1.9, 6.0, 8.1),
            (6.0, 8.1, 4.2, 10.0),
            (4.2, 10.0, 1.8, 10.0),
            (1.8, 10.0, 0.0, 8.1),
            (0.0, 8.1, 0.0, 1.9),
            (0.0, 1.9, 1.8, 0.0),
        ],
        '2' => &[(0.2, 8.0, 1.8, 10.0), (1.8, 10.0, 4.2, 10.0), (4.2, 10.0, 5.8, 8.2), (5.8, 8.2, 5.6, 6.0), (5.6, 6.0, 0.0, 0.0), (0.0, 0.0, 6.0, 0.0)],
        _ => &[],
    }
}

/// La textura completa, un byte por punto; la primera fila es la de abajo.
pub fn textura() -> Vec<u8> {
    let mut h = Hoja { img: vec![0.0; ANCHO * ALTO] };
    let mut az = Azar::new(31);
    h.titulo(VISITAS, 2.0, "ESTACIONAMIENTO", v2(0.5, 0.60), 0.132);
    h.titulo(VISITAS, 2.0, "DE VISITAS", v2(0.5, 0.34), 0.132);
    // Aviso de la primera jardinera: título, dos columnas de texto menudo y el logotipo.
    let f = 1.389;
    h.titulo(AVISO, f, "ESTIMADO VECINO", v2(0.5, 0.885), 0.088);
    h.titulo(AVISO, f, "Antes de construir", v2(0.5, 0.775), 0.056);
    for i in 0..9 {
        let y = 0.66 - i as f32 * 0.052;
        let (a, b) = (az.en(0.38, 0.47), az.en(0.84, 0.94));
        h.renglon(AVISO, 0.07, a, y, &mut az);
        h.renglon(AVISO, 0.53, b, y, &mut az);
    }
    let logo: Vec<Vec<V2>> = rotulo::LETRAS.iter().flat_map(|l| rotulo::poligonos(l, 6)).collect();
    let m = rotulo::MARCO;
    let (w, a) = (0.36f32, 0.36 / rotulo::ASPECTO * f);
    let (pw, ph) = (AVISO[2] - AVISO[0], AVISO[3] - AVISO[1]);
    h.par(
        &logo,
        (v2(m[0], m[1]), v2(m[2], m[3])),
        [AVISO[0] + pw * (0.5 - w * 0.5), AVISO[1] + ph * 0.055, AVISO[0] + pw * (0.5 + w * 0.5), AVISO[1] + ph * (0.055 + a)],
    );
    h.palo(PARE, 2.0, "ALTO", v2(0.5, 0.5), 0.62, 1.05);
    h.palo(VEINTE, 1.0, "20", v2(0.5, 0.5), 0.60, 0.95);
    h.img.iter().map(|v| (v * 255.0) as u8).collect()
}

impl Hoja {
    /// Relleno par e impar, para el logotipo: sus letras huecas traen el hueco como otro lazo.
    fn par(&mut self, lazos: &[Vec<V2>], de: (V2, V2), en: [f32; 4]) {
        let mut o = Hoja { img: vec![0.0; ANCHO * ALTO] };
        for l in lazos {
            let mut uno = Hoja { img: vec![0.0; ANCHO * ALTO] };
            uno.rellena(std::slice::from_ref(l), de, en);
            for (a, b) in o.img.iter_mut().zip(&uno.img) {
                *a = *a + b - 2.0 * *a * b;
            }
        }
        for (a, b) in self.img.iter_mut().zip(&o.img) {
            *a = a.max(*b);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_letrero_trae_sus_letras() {
        let t = textura();
        for (n, p, lo, hi) in [("visitas", VISITAS, 0.03, 0.35), ("aviso", AVISO, 0.05, 0.40), ("alto", PARE, 0.15, 0.6), ("20", VEINTE, 0.12, 0.6)] {
            let (x0, x1) = ((p[0] * ANCHO as f32) as usize, (p[2] * ANCHO as f32) as usize);
            let (y0, y1) = ((p[1] * ALTO as f32) as usize, (p[3] * ALTO as f32) as usize);
            let mut s = 0.0;
            for y in y0..y1 {
                for x in x0..x1 {
                    s += t[y * ANCHO + x] as f32 / 255.0;
                }
            }
            let lleno = s / ((x1 - x0) * (y1 - y0)) as f32;
            assert!((lo..hi).contains(&lleno), "{n}: {lleno}");
        }
    }
}
