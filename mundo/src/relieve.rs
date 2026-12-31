//! Las montañas al este y los cerros lejanos del oeste.

use crate::malla::*;
use crate::mates::*;

/// Altura de la sierra. Inspirada en la silueta que se ve desde la residencial; no es un dato topográfico.
pub fn sierra(p: V2) -> f32 {
    let r = p.len();
    let rumbo = p.x.atan2(-p.y).to_degrees();
    let lados = suave(-28.0, 28.0, rumbo) * (1.0 - suave(150.0, 205.0, rumbo));
    if lados <= 0.0 || r < 1000.0 {
        return 0.0;
    }
    let q = p * (1.0 / 1500.0);
    let cresta = |q: V2| 1.0 - (fbm2(q, 4) * 2.0 - 1.0).abs() * 1.6;
    let a = cresta(q * 0.62 + v2(3.1, 8.0)).max(0.0);
    let b = cresta(q * 1.45 + v2(9.7, 2.3)).max(0.0);
    let c = fbm2(q * 4.3, 4);
    let sube = suave(1300.0, 4300.0, r) * (1.0 - 0.35 * suave(5200.0, 7600.0, r));
    let falda = suave(1050.0, 2300.0, r) * 70.0 * fbm2(q * 2.2 + v2(5.0, 1.0), 3);
    let picos = 0.42 + 0.58 * fbm2(v2(rumbo / 21.0 + 4.0, 2.0), 2) * 1.5;
    lados * (falda + sube * (a * a * 640.0 + b * b * 330.0 + c * 170.0) * picos)
}

fn cerros(p: V2) -> f32 {
    let rumbo = p.x.atan2(-p.y).to_degrees();
    let r = p.len();
    let k = fbm2(v2(rumbo / 11.0 + 40.0, 1.0), 4);
    let sube = suave(12_000.0, 16_000.0, r);
    sube * (k * k * 1500.0 + 90.0 * fbm2(p * (1.0 / 900.0), 4)) * if rumbo > 0.0 { suave(188.0, 150.0, rumbo) * 0.0 + suave(150.0, 188.0, rumbo) } else { 1.0 }
}

fn franja(m: &mut Malla, az: (f32, f32), radio: (f32, f32), n: usize, k: usize, h: impl Fn(V2) -> f32) {
    let base = m.v.len() as u32;
    let gris = pinta(0x808080, 1.0, Mat::Mate);
    for i in 0..=k {
        let t = i as f32 / k as f32;
        let r = mezcla(radio.0, radio.1, t.powf(1.25));
        for j in 0..=n {
            let a = mezcla(az.0, az.1, j as f32 / n as f32).to_radians();
            let p = v2(a.sin(), -a.cos()) * r;
            let e = r * 0.011;
            let y = h(p);
            let nn = v3(h(p - v2(e, 0.0)) - h(p + v2(e, 0.0)), 2.0 * e, h(p - v2(0.0, e)) - h(p + v2(0.0, e))).norm();
            // Valles más oscuros que las crestas.
            let vecinos = (h(p + v2(e * 3.0, 0.0)) + h(p - v2(e * 3.0, 0.0)) + h(p + v2(0.0, e * 3.0)) + h(p - v2(0.0, e * 3.0))) * 0.25;
            let ao = sat(0.72 + (y - vecinos) / (e * 1.4));
            m.vert(p.y(y - 2.0), nn, p, Pinta { rug: ao, ..gris }, 1.0);
        }
    }
    let f = n as u32 + 1;
    for i in 0..k as u32 {
        for j in 0..n as u32 {
            let a = base + i * f + j;
            m.tri(a, a + 1, a + f + 1);
            m.tri(a, a + f + 1, a + f);
        }
    }
}

pub fn montes(calidad: f32) -> Malla {
    let mut m = Malla::new();
    let n = (230.0 * calidad) as usize;
    franja(&mut m, (-30.0, 206.0), (1000.0, 7800.0), n, (46.0 * calidad) as usize, sierra);
    franja(&mut m, (150.0, 392.0), (11_800.0, 17_500.0), (150.0 * calidad) as usize, 10, cerros);
    m
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_sierra_queda_al_este_y_a_buena_altura() {
        let alto = |rumbo: f32| (10..78).map(|i| sierra(v2(rumbo.to_radians().sin(), -rumbo.to_radians().cos()) * (i as f32 * 100.0))).fold(0.0f32, f32::max);
        let este: Vec<f32> = (6..14).map(|i| alto(i as f32 * 10.0)).collect();
        assert!(este.iter().all(|h| (250.0..1300.0).contains(h)), "{este:?}");
        assert_eq!(alto(270.0), 0.0);
        assert_eq!(sierra(v2(200.0, 0.0)), 0.0);
    }

    #[test]
    fn malla_de_montes_mira_hacia_arriba() {
        let m = montes(0.4);
        assert!(m.v.iter().all(|v| v.n[1] >= 0));
        assert!(m.v.len() < 9000, "{}", m.v.len());
        let t = &m.i[0..3];
        let p = |i: u32| {
            let q = m.v[i as usize].p;
            v3(q[0], q[1], q[2])
        };
        assert!((p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).y > 0.0);
    }
}
