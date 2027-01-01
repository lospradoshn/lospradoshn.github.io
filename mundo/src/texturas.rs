//! Texturas generadas: ruido que se repite sin costura y ramilletes de hojas.

use crate::mates::*;

/// Ruido de 4 canales: dos de azar puro, uno de nubes (varias octavas) y uno de celdas. Se repite en los bordes.
pub fn ruido(n: usize) -> Vec<u8> {
    let mut az = Azar::new(41);
    let mut red = |m: usize| -> Vec<f32> { (0..m * m).map(|_| az.f()).collect() };
    let octavas: Vec<(usize, Vec<f32>)> = [4usize, 8, 16, 32, 64, 128].iter().map(|m| (*m, red(*m))).collect();
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let mut fbm = vec![0.0f32; n * n];
    let mut peso = 0.5;
    for (m, r) in &octavas {
        // En qué casilla cae cada renglón (o columna), la siguiente, y cuánto pesa: se calcula una sola vez.
        let eje: Vec<(usize, usize, f32)> = (0..n)
            .map(|x| {
                let u = x as f32 / n as f32 * *m as f32;
                let i = u as usize;
                (i % m, (i + 1) % m, s(u - i as f32))
            })
            .collect();
        for (fila, (j0, j1, b)) in fbm.chunks_exact_mut(n).zip(&eje) {
            let (r0, r1) = (&r[j0 * m..][..*m], &r[j1 * m..][..*m]);
            for (f, (i0, i1, a)) in fila.iter_mut().zip(&eje) {
                *f += peso * mezcla(mezcla(r0[*i0], r0[*i1], *a), mezcla(r1[*i0], r1[*i1], *a), *b);
            }
        }
        peso *= 0.5;
    }
    // Estira al rango completo para aprovechar los ocho bits.
    let (lo, hi) = fbm.iter().fold((1.0f32, 0.0f32), |(l, h), v| (l.min(*v), h.max(*v)));
    let k = 12i32;
    let centros: Vec<V2> = (0..k * k).map(|i| v2((i % k) as f32 + az.f(), (i / k) as f32 + az.f())).collect();
    // Con una orilla de casillas repetidas alrededor, para no dar la vuelta en cada punto.
    let o = k + 2;
    let centros: Vec<V2> = (0..o * o)
        .map(|q| {
            let (i, j) = (q % o - 1, q / o - 1);
            centros[(j.rem_euclid(k) * k + i.rem_euclid(k)) as usize] + v2(i.div_euclid(k) as f32, j.div_euclid(k) as f32) * k as f32
        })
        .collect();
    let mut img = Vec::with_capacity(n * n * 4);
    for y in 0..n {
        for x in 0..n {
            let p = v2((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32) * k as f32;
            let (ci, cj) = (p.x as i32, p.y as i32);
            let mut d = 9.0f32;
            for j in cj..=cj + 2 {
                for c in &centros[(j * o + ci) as usize..][..3] {
                    d = d.min((p - *c).len2());
                }
            }
            let b = |v: f32| (sat(v) * 255.0) as u8;
            img.extend([b(az.f()), b(az.f()), b((fbm[y * n + x] - lo) / (hi - lo)), b(d.sqrt() * 0.8)]);
        }
    }
    img
}

/// Seno de `x` vueltas, con una parábola afinada: se aparta menos de una milésima y es mucho más rápido.
fn onda(x: f32) -> f32 {
    let t = (x - x.floor()) * 2.0 - 1.0;
    let s = -4.0 * t * (1.0 - t.abs());
    s * (0.775 + 0.225 * s.abs())
}

/// Atlas de 2 × 2 figuras: ramillete de hoja grande, de hoja menuda, de flores y de hoja larga.
/// Rojo = luz de la hoja, verde = matiz por hoja, azul = de qué lado del nervio, alfa = forma.
pub fn hojas(n: usize) -> Vec<u8> {
    let mut az = Azar::new(9);
    let mut img = vec![0u8; n * n * 4];
    let m = n / 2;
    // Medio ancho de la hoja a lo largo de su nervio, en una tabla.
    const PASOS: usize = 2048;
    let perfil: Vec<f32> = (0..=PASOS + 1)
        .map(|i| {
            let u = (i as f32 / PASOS as f32).min(1.0);
            (u * PI).sin().max(0.0).sqrt() * (1.0 - 0.38 * u) * 0.60
        })
        .collect();
    // (hojas, largo mínimo, largo máximo, ancho relativo)
    let figuras = [(34, 0.27, 0.40, 0.58), (92, 0.19, 0.28, 0.64), (84, 0.16, 0.24, 1.10), (52, 0.40, 0.62, 0.24)];
    for (k, (cuantas, l0, l1, anc)) in figuras.into_iter().enumerate() {
        let (ox, oy) = ((k % 2) * m, (k / 2) * m);
        struct H {
            b: V2,
            u: V2,
            l: f32,
            w: f32,
            luz: f32,
            mat: f32,
            curva: f32,
        }
        let mut hs: Vec<H> = Vec::new();
        for i in 0..cuantas {
            let t = i as f32 / cuantas as f32;
            let a = i as f32 * 2.399_963 + az.en(-0.35, 0.35);
            // Las primeras quedan atrás y afuera; las últimas, adelante. Repartidas para que se vean huecos.
            let r = mezcla(0.98, 0.62, t) * az.f().sqrt();
            let l = az.en(l0, l1);
            let c = v2(a.cos(), a.sin());
            let u = (c * 0.75 + v2(az.en(-0.7, 0.7), az.en(-0.7, 0.7))).norm();
            // La punta no debe salirse de la figura.
            let b = c * (r * (0.96 - l * 0.62)) - u * (l * 0.38);
            hs.push(H { b, u, l, w: l * anc * az.en(0.85, 1.12), luz: mezcla(0.42, 1.0, t) * az.en(0.85, 1.1), mat: az.f(), curva: az.en(-0.25, 0.25) });
        }
        // Lienzo tres veces más grande. Las hojas de adelante tapan a las de atrás: se empieza por ellas y lo que ya está
        // pintado no se vuelve a calcular.
        let ss = 3;
        let g = m * ss;
        let mut capa = vec![[0u8; 4]; g * g];
        for h in hs.iter().rev() {
            let (a, b) = (h.b, h.b + h.u * h.l);
            let r = h.w * 0.85;
            let px = |v: f32| (((v + 1.0) * 0.5 * g as f32) as i32).clamp(0, g as i32 - 1) as usize;
            let (x0, x1) = (px(a.x.min(b.x) - r), px(a.x.max(b.x) + r));
            for y in px(a.y.min(b.y) - r)..=px(a.y.max(b.y) + r) {
                // De dónde a dónde puede haber hoja en este renglón: entre sus dos puntas y a lo más a 0.73 de su eje.
                let e = v2(-1.0, (y as f32 + 0.5) / g as f32 * 2.0 - 1.0) - h.b;
                let (mut lo, mut hi) = (x0 as f32, x1 as f32);
                for (n, u0, u1) in [(h.u / h.l, 0.0, 1.0), (h.u.perp() / h.w, -0.73, 0.73)] {
                    let (c, d) = (e.dot(n), n.x * 2.0 / g as f32);
                    if d.abs() > 1e-6 {
                        let (p, q) = ((u0 - c) / d, (u1 - c) / d);
                        (lo, hi) = (lo.max(p.min(q) - 2.0), hi.min(p.max(q) + 2.0));
                    }
                }
                for x in lo.max(0.0) as usize..(hi.max(-1.0) + 1.0) as usize {
                    if capa[y * g + x][3] > 0 {
                        continue;
                    }
                    let q = v2((x as f32 + 0.5) / g as f32 * 2.0 - 1.0, (y as f32 + 0.5) / g as f32 * 2.0 - 1.0) - h.b;
                    let u = q.dot(h.u) / h.l;
                    if !(0.0..=1.0).contains(&u) {
                        continue;
                    }
                    let v = q.dot(h.u.perp()) / h.w - h.curva * (u - 0.5) * (u - 0.5) * 2.0;
                    let i = u * PASOS as f32;
                    let k = i as usize;
                    if v.abs() < mezcla(perfil[k], perfil[k + 1], i - k as f32) {
                        let nervio = 1.0 - 0.30 * suave(0.07, 0.0, v.abs()) - 0.10 * (0.5 + 0.5 * onda(u * 9.0 - v.abs() * 5.0));
                        let c = sat(h.luz * nervio * mezcla(0.78, 1.06, u));
                        capa[y * g + x] = [(c * 255.0) as u8, (h.mat * 255.0) as u8, if v > 0.0 { 204 } else { 64 }, 255];
                    }
                }
            }
        }
        for y in 0..m {
            for x in 0..m {
                let mut suma = [0u32; 4];
                for s in 0..ss * ss {
                    let c = capa[(y * ss + s / ss) * g + x * ss + s % ss];
                    if c[3] > 0 {
                        for i in 0..4 {
                            suma[i] += c[i] as u32;
                        }
                    }
                }
                let i = ((oy + y) * n + ox + x) * 4;
                let llenas = suma[3] / 255;
                // Donde no hay hoja va un color medio, para que los bordes no salgan negros al reducir.
                let c = if llenas > 0 { [suma[0] / llenas, suma[1] / llenas, suma[2] / llenas] } else { [110, 128, 128] };
                img[i..i + 3].copy_from_slice(&c.map(|v| v as u8));
                img[i + 3] = (suma[3] / (ss * ss) as u32) as u8;
            }
        }
    }
    img
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_ruido_no_tiene_costura() {
        let n = 128;
        let r = ruido(n);
        let b = |x: usize, y: usize| r[(y * n + x) * 4 + 2] as f32;
        let salto = |a: Vec<f32>| a.iter().sum::<f32>() / a.len() as f32;
        let orilla = salto((0..n).map(|y| (b(0, y) - b(n - 1, y)).abs()).collect());
        let medio = salto((0..n).map(|y| (b(60, y) - b(61, y)).abs()).collect());
        assert!(orilla < medio * 2.0 + 2.0, "{orilla} {medio}");
    }

    #[test]
    fn hojas_con_forma() {
        let n = 128;
        let h = hojas(n);
        for (x, y) in [(0, 0), (64, 0), (0, 64), (64, 64)] {
            let c: usize = (0..64 * 64).filter(|i| h[((y + i / 64) * n + x + i % 64) * 4 + 3] > 128).count();
            let f = c as f32 / 4096.0;
            assert!((0.22..0.85).contains(&f), "figura {x},{y}: {f}");
        }
    }
}
