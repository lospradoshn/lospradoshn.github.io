//! El logotipo: las letras del rótulo del pórtico, redibujadas en curvas.
//! Sirve para la página (SVG) y para el letrero de la maqueta (textura).

use crate::mates::*;

/// Trazos en unidades de letra: alto de mayúscula 100, y hacia arriba.
pub const LETRAS: [&str; 8] = [
    // L
    "M-198 98.5L-181.5 98.5L-181.5 97.5C-182.5 95 -182.5 92 -182.5 88L-181.5 9C-181.5 6 -180.5 4.8 -177.5 4.8L-118 4.8C-109 4.8 -103 9.5 -96 16.5L-92 13.5L-104 -1.5L-206 -1.5L-206 -0.3C-199 1.2 -195.5 3.5 -195.5 11L-196 88C-196 93 -196.6 95.5 -198 97.5Z",
    // O pequeña, metida en la L
    "M-132 98.5C-109 98.5 -91 80.5 -91 57.5C-91 34.5 -109 16 -132 16C-155 16 -173 34.5 -173 57.5C-173 80.5 -155 98.5 -132 98.5ZM-132.5 92.6C-151 92.6 -165.8 77.5 -165.8 57C-165.8 37 -151 21.6 -131.8 21.6C-113 21.6 -98.2 37 -98.2 57.5C-98.2 77.5 -113 92.6 -132.5 92.6Z",
    // S
    "M-50 102.5C-57 100.8 -63 99.8 -69 97.8C-80.5 94 -88 86.5 -88 75.5C-88 63 -79.5 53 -68 44C-57 35.3 -47.8 28.5 -47.8 18.5C-47.8 10 -53.5 5.8 -62 5.8C-69.5 5.8 -76.5 8.5 -83 12.8L-90 3C-82.5 -1.5 -75 -4 -66 -4C-49 -4 -37 5.5 -37 21C-37 34.5 -44.5 42.8 -54.5 50.8C-66 60 -77 66.5 -77 77C-77 86.5 -71.5 91.6 -62 92C-56 92.2 -51 91.2 -45 89Z",
    // P
    "M-1 101L22 101C42.5 101 54.5 90.5 54.5 73.5C54.5 54.8 41 42.5 21 42.5L16 42.5L16 9C16 4.5 17 2.4 20 1L20 0L-1 0L-1 1C2.3 2.5 3.4 5 3.4 10L3.4 90C3.4 95.5 2 98.3 -1 99.8ZM16 94.3L22 94.3C34 94.3 41 86.5 41 72C41 57 32.8 48.6 20.8 48.6L16 48.6Z",
    // R y A enlazadas
    "M150.5 103.5L107.6 22.6C101 29.2 96.6 37.5 95 46.6C107.5 51 116 61 116 75C116 91.8 101.5 101 80 101L57 101L57 99.8C60.6 98.2 62 95.5 62 90L62 10C62 5 60.8 2.5 57 1L57 0L83 0L83 1C77 2 75 4.5 75 10L75 43.4L82.2 43.4C84.6 31.5 91.6 21 102 12.4C114 2.5 130 -3 148 -3C162.5 -3 173.5 -0.4 182 5.6L180.2 8.4C170 5 160 4 149.5 4C134 4 121.5 8.4 113.2 16.8L117 19.6L133.6 53.8L164 53.8L176.8 27C178.6 22.8 178 20.4 174.4 19.2L174.4 18L204 18L204 19.2C196.4 21 191.8 24.4 188.6 30.6ZM150 85.5L161.4 60.2L137.8 60.2ZM75 94.3L79.5 94.3C94.5 94.3 103 86.5 103 71C103 57 94.4 49.8 80 49.8L75 49.8Z",
    // D
    "M189 101L222 101C262 101 288 81.5 288 51C288 19.5 262 0 222 0L189 0L189 1.2C198 2.4 203 5 203 13L203 88C203 95.5 198 98.6 189 99.8ZM216 94.4L224 94.4C254 94.4 272 78 272 51C272 23 254 6.6 224 6.6L221.5 6.6C217.6 6.6 216 8 216 11.5Z",
    // O
    "M344.5 104.5C374 104.5 398 81 398 51C398 21 374 -2.5 344.5 -2.5C315 -2.5 291 21 291 51C291 81 315 104.5 344.5 104.5ZM343.6 97.2C319.4 97.2 300.4 77 300.4 50.4C300.4 24.6 320 4.8 345.2 4.8C369.6 4.8 388.6 25 388.6 51.6C388.6 77.4 369 97.2 343.6 97.2Z",
    // S final
    "M440 102.5C433 100.8 427 99.8 421 97.8C409.5 94 402 86.5 402 75.5C402 63 410.5 53 422 44C433 35.3 442.2 28.5 442.2 18.5C442.2 10 436.5 5.8 428 5.8C420.5 5.8 413.5 8.5 407 12.8L400 3C407.5 -1.5 415 -4 424 -4C441 -4 453 5.5 453 21C453 34.5 445.5 42.8 435.5 50.8C424 60 413 66.5 413 77C413 86.5 418.5 91.6 428 92C434 92.2 439 91.2 445 89Z",
];

/// Marco del logotipo en unidades de letra: x0, y0, x1, y1.
pub const MARCO: [f32; 4] = [-208.0, -6.0, 455.0, 106.0];
pub const ASPECTO: f32 = (MARCO[2] - MARCO[0]) / (MARCO[3] - MARCO[1]);

/// "RESIDENCIAL" en letras sencillas, como va a la izquierda del rótulo. Trazos rectos en una cuadrícula de 6 × 10.
const PALO: [(char, &[(f32, f32, f32, f32)]); 9] = [
    (
        'R',
        &[(0.0, 0.0, 0.0, 10.0), (0.0, 10.0, 4.6, 10.0), (4.6, 10.0, 5.6, 9.0), (5.6, 9.0, 5.6, 6.4), (5.6, 6.4, 4.6, 5.2), (4.6, 5.2, 0.0, 5.2), (3.0, 5.2, 5.8, 0.0)],
    ),
    ('E', &[(0.0, 0.0, 0.0, 10.0), (0.0, 10.0, 5.2, 10.0), (0.0, 5.2, 4.6, 5.2), (0.0, 0.0, 5.2, 0.0)]),
    (
        'S',
        &[
            (5.4, 8.6, 4.4, 10.0),
            (4.4, 10.0, 1.2, 10.0),
            (1.2, 10.0, 0.0, 8.8),
            (0.0, 8.8, 0.0, 6.6),
            (0.0, 6.6, 1.2, 5.4),
            (1.2, 5.4, 4.4, 4.9),
            (4.4, 4.9, 5.6, 3.7),
            (5.6, 3.7, 5.6, 1.3),
            (5.6, 1.3, 4.4, 0.0),
            (4.4, 0.0, 1.1, 0.0),
            (1.1, 0.0, 0.0, 1.4),
        ],
    ),
    ('I', &[(0.0, 0.0, 0.0, 10.0)]),
    ('D', &[(0.0, 0.0, 0.0, 10.0), (0.0, 10.0, 4.0, 10.0), (4.0, 10.0, 6.0, 7.8), (6.0, 7.8, 6.0, 2.2), (6.0, 2.2, 4.0, 0.0), (4.0, 0.0, 0.0, 0.0)]),
    ('N', &[(0.0, 0.0, 0.0, 10.0), (0.0, 10.0, 6.0, 0.0), (6.0, 0.0, 6.0, 10.0)]),
    (
        'C',
        &[(5.8, 8.4, 4.4, 10.0), (4.4, 10.0, 1.8, 10.0), (1.8, 10.0, 0.0, 8.0), (0.0, 8.0, 0.0, 2.0), (0.0, 2.0, 1.8, 0.0), (1.8, 0.0, 4.4, 0.0), (4.4, 0.0, 5.8, 1.6)],
    ),
    ('A', &[(0.0, 0.0, 3.2, 10.0), (3.2, 10.0, 6.4, 0.0), (1.15, 3.4, 5.25, 3.4)]),
    ('L', &[(0.0, 10.0, 0.0, 0.0), (0.0, 0.0, 5.0, 0.0)]),
];
pub const ASPECTO_RESIDENCIAL: f32 = 11.4;

/// Pasa un trazo SVG (solo M, L, C, Z absolutos) a polígonos.
pub fn poligonos(d: &str, pasos: usize) -> Vec<Vec<V2>> {
    let mut lazos: Vec<Vec<V2>> = Vec::new();
    let mut nums: Vec<f32> = Vec::new();
    let mut orden = ' ';
    let cierra = |orden: char, nums: &mut Vec<f32>, lazos: &mut Vec<Vec<V2>>| {
        match orden {
            'M' => lazos.push(vec![v2(nums[0], nums[1])]),
            'L' => lazos.last_mut().unwrap().push(v2(nums[0], nums[1])),
            'C' => {
                let l = lazos.last_mut().unwrap();
                let a = *l.last().unwrap();
                let (b, c, d) = (v2(nums[0], nums[1]), v2(nums[2], nums[3]), v2(nums[4], nums[5]));
                for i in 1..=pasos {
                    let t = i as f32 / pasos as f32;
                    let u = 1.0 - t;
                    l.push(a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t));
                }
            }
            _ => {}
        }
        nums.clear();
    };
    let mut num = String::new();
    for c in d.chars().chain(std::iter::once('Z')) {
        if c.is_ascii_digit() || c == '.' || (c == '-' && num.is_empty()) {
            num.push(c);
            continue;
        }
        if !num.is_empty() {
            nums.push(num.parse().unwrap());
            num.clear();
        }
        if c == '-' {
            num.push(c);
        }
        if c.is_ascii_uppercase() {
            if !nums.is_empty() {
                cierra(orden, &mut nums, &mut lazos);
            }
            orden = c;
        }
    }
    lazos
}

/// Textura del letrero (un byte de cobertura por punto). Abajo el logotipo (80 % del alto); arriba, desde el 86 %,
/// "RESIDENCIAL". Entre los dos queda vacío, para que al reducirse no se contagien.
pub fn textura(ancho: usize, alto: usize) -> Vec<u8> {
    let mut img = vec![0u8; ancho * alto];
    let h1 = (alto as f32 * 0.8) as usize;
    let h2 = (alto as f32 * 0.86) as usize;
    let lados: Vec<(V2, V2)> =
        LETRAS.iter().flat_map(|l| poligonos(l, 14)).flat_map(|l| (0..l.len()).map(|i| (l[i], l[(i + 1) % l.len()])).collect::<Vec<_>>()).collect();
    // Relleno par-impar por renglones, con 5 × 5 muestras por punto.
    let n = 5;
    for y in 0..h1 {
        for sy in 0..n {
            let v = MARCO[1] + (MARCO[3] - MARCO[1]) * (y as f32 + (sy as f32 + 0.5) / n as f32) / h1 as f32;
            let mut cruces: Vec<f32> = lados.iter().filter(|(a, b)| (a.y > v) != (b.y > v)).map(|(a, b)| a.x + (b.x - a.x) * (v - a.y) / (b.y - a.y)).collect();
            cruces.sort_by(f32::total_cmp);
            for par in cruces.chunks_exact(2) {
                let px = |x: f32| (x - MARCO[0]) / (MARCO[2] - MARCO[0]) * ancho as f32;
                let (x0, x1) = (px(par[0]), px(par[1]));
                let mut x = x0.max(0.0) as usize;
                while (x as f32) < x1 && x < ancho {
                    let cubre = (x1.min(x as f32 + 1.0) - x0.max(x as f32)).max(0.0);
                    let i = y * ancho + x;
                    img[i] = (img[i] as f32 + cubre * 255.0 / n as f32).min(255.0) as u8;
                    x += 1;
                }
            }
        }
    }
    // RESIDENCIAL
    let texto = "RESIDENCIAL";
    let paso = 11.2;
    let largo: f32 = texto.len() as f32 * paso - 5.0;
    let alto2 = largo / ASPECTO_RESIDENCIAL;
    let mut segs: Vec<(V2, V2)> = Vec::new();
    for (i, c) in texto.chars().enumerate() {
        let x = i as f32 * paso + if c == 'I' { 2.8 } else { 0.0 };
        if let Some((_, s)) = PALO.iter().find(|p| p.0 == c) {
            segs.extend(s.iter().map(|(a, b, c, d)| (v2(a + x, *b), v2(c + x, *d))));
        }
    }
    let e = (largo + 2.0) / ancho as f32;
    for x in 0..ancho {
        let px = (x as f32 + 0.5) / ancho as f32 * (largo + 2.0) - 1.0;
        // Solo pintan los trazos que pasan cerca de esta columna.
        let cerca: Vec<(V2, V2)> = segs.iter().filter(|(a, b)| px > a.x.min(b.x) - 1.0 && px < a.x.max(b.x) + 1.0).copied().collect();
        if cerca.is_empty() {
            continue;
        }
        for y in h2..alto {
            let p = v2(px, (y as f32 + 0.5 - h2 as f32) / (alto - h2) as f32 * (alto2 + 1.0) - 0.5);
            let d = cerca.iter().fold(9.0f32, |d, (a, b)| d.min(dist_seg(p, *a, *b)));
            img[y * ancho + x] = (sat((0.85 - d) / e + 0.5) * 255.0) as u8;
        }
    }
    img
}

/// Símbolo SVG del logotipo, para la página.
pub fn svg_trazos() -> String {
    LETRAS.join("")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn letras_dentro_del_marco() {
        for l in LETRAS {
            for lazo in poligonos(l, 8) {
                assert!(lazo.len() > 2);
                for p in lazo {
                    assert!(p.x > MARCO[0] && p.x < MARCO[2] && p.y > MARCO[1] && p.y < MARCO[3], "{p:?}");
                }
            }
        }
    }

    #[test]
    fn textura_con_letras_y_huecos() {
        let (w, h) = (1024, 220);
        let t = textura(w, h);
        let lleno = t.iter().filter(|v| **v > 200).count() as f32 / t.len() as f32;
        assert!((0.08..0.40).contains(&lleno), "{lleno}");
        // El centro de la O grande está hueco y su borde lleno.
        let px = |x: f32, y: f32| {
            let i = ((x - MARCO[0]) / (MARCO[2] - MARCO[0]) * w as f32) as usize;
            let j = ((y - MARCO[1]) / (MARCO[3] - MARCO[1]) * h as f32 * 0.8) as usize;
            t[j * w + i]
        };
        assert_eq!(px(344.0, 51.0), 0);
        assert!(px(295.5, 51.0) > 200);
    }
}
