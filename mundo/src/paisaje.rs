//! Lo que rodea la residencial: bosque al norte, árboles de carretera y potreros. Todo repartido al azar.

use crate::casas::Copia;
use crate::mates::*;
use crate::trazado::*;

fn arbolito(az: &mut Azar, p: V2, tam: f32) -> Copia {
    let k = az.en(0.72, 1.12);
    Copia { p: p.y(-0.05), giro: az.en(0.0, TAU), tam, tinte: [k * az.en(0.86, 1.16), k, k * az.en(0.75, 1.05)], orden: 0.0 }
}

/// Árboles vistos de lejos.
pub fn bosque() -> Vec<Copia> {
    let mut az = Azar::new(2025);
    let mut v: Vec<Copia> = Vec::new();
    let libre = |p: V2, m: f32| dist_via(p) > m && !dentro(p, &CONTORNO) && dist_poli(p, &CONTORNO) > m && dist_calle(p) > m;
    // Bosque al norte: empieza pegado al muro y se abre hacia la quebrada.
    for w in CONTORNO[..4].windows(2) {
        let (a, b) = (w[0], w[1]);
        let u = (b - a).norm();
        let n = -u.perp();
        for _ in 0..((b - a).len() * 1.25) as usize {
            let p = a + u * az.en(-6.0, (b - a).len() + 6.0) + n * (3.6 + 80.0 * az.f().powf(1.7));
            if libre(p, 3.4) {
                let t = az.en(0.85, 1.55);
                v.push(arbolito(&mut az, p, t));
            }
        }
    }
    // Hileras junto a la carretera y al bulevar.
    for s in VIAS {
        let largo = (s.b - s.a).len();
        let u = (s.b - s.a) / largo;
        let mut t = az.en(0.0, 14.0);
        while t < largo {
            for lado in [-1.0f32, 1.0] {
                let p = s.a + u * t + u.perp() * (lado * (s.m + az.en(4.0, 13.0)));
                if az.si(if s.m < 6.0 { 0.62 } else { 0.22 }) && libre(p, 3.5) {
                    let e = az.en(0.7, 1.35);
                    v.push(arbolito(&mut az, p, e));
                }
            }
            t += az.en(9.0, 19.0);
        }
    }
    // Sueltos en los potreros, y cercas vivas más lejos.
    for _ in 0..150 {
        let g = az.en(0.0, TAU);
        let p = v2(40.0, 0.0) + v2(g.cos(), g.sin()) * az.en(230.0, 900.0);
        if libre(p, 12.0) {
            let e = az.en(0.8, 1.7);
            v.push(arbolito(&mut az, p, e));
        }
    }
    for _ in 0..34 {
        let g = az.en(0.0, TAU);
        let c = v2(g.cos(), g.sin()) * az.en(420.0, 1250.0);
        let d = v2(0.956, -0.292).gira(if az.si(0.5) { PI * 0.5 } else { 0.0 });
        for i in 0..az.n(9) + 8 {
            let p = c + d * (i as f32 * az.en(9.0, 14.0)) + v2(az.en(-3.0, 3.0), az.en(-3.0, 3.0));
            if libre(p, 14.0) {
                let e = az.en(1.0, 1.9);
                v.push(arbolito(&mut az, p, e));
            }
        }
    }
    v
}

/// Arbolitos sembrados dentro de las áreas verdes.
pub fn siembra() -> Vec<Copia> {
    let mut az = Azar::new(88);
    let mut v = Vec::new();
    // Hilera pegada al muro este, todo a lo largo del parque.
    let (a, b) = (v2(200.6, 35.0), v2(252.0, -106.0));
    for i in 0..27 {
        let p = a.lerp(b, i as f32 / 26.0) + v2(az.en(-0.7, 0.4), az.en(-0.8, 0.8));
        if (p - ARBOL).len() > 15.0 {
            let e = az.en(0.72, 1.05);
            v.push(arbolito(&mut az, p, e));
        }
    }
    for (p, e) in [
        (JARDINERA, 0.9),
        // Parque principal.
        (v2(150.0, -75.0), 0.7),
        (v2(163.4, -70.6), 0.55),
        (v2(178.0, -74.6), 0.62),
        (v2(202.0, -69.0), 0.66),
        (v2(197.4, -66.0), 0.5),
        (v2(141.6, -61.4), 0.8),
        (v2(222.8, -105.6), 0.8),
        (v2(203.0, -109.4), 0.85),
        (v2(188.0, -115.6), 0.9),
        (v2(145.6, -104.0), 0.7),
        // Un árbol solo que ya estaba entre los lotes del norte.
        (v2(88.0, -155.2), 1.55),
        // Parques entre calles.
        (v2(20.6, 126.0), 0.45),
        (v2(26.6, 117.6), 0.5),
        (v2(29.6, 109.4), 0.75),
        (v2(19.4, 31.6), 0.5),
        (v2(13.4, 11.4), 0.5),
        (v2(-170.0, 4.0), 0.9),
        (v2(-164.0, -53.0), 0.7),
        (v2(-136.0, -222.6), 0.8),
    ] {
        v.push(arbolito(&mut az, p, e));
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nada_crece_en_la_calle() {
        let (b, s) = (bosque(), siembra());
        println!("bosque {} siembra {}", b.len(), s.len());
        assert!((500..1300).contains(&b.len()));
        for c in b.iter().chain(&s) {
            assert!(dist_calle(c.p.xz()) > 2.0 && dist_via(c.p.xz()) > 1.0);
        }
        for c in &s {
            assert!(dist_sendero(c.p.xz()) > 0.5, "arbolito sobre un sendero: {:?}", c.p);
            assert!(dist_poli(c.p.xz(), &CONTORNO) < -1.0, "arbolito fuera del muro: {:?}", c.p);
        }
        assert!(b.iter().all(|c| dist_poli(c.p.xz(), &CONTORNO) > 3.0), "el bosque se mete al muro");
    }
}
